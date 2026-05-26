mod agent;
mod cli;
mod config;
mod providers;
mod skills;
mod task;
mod tools;

use crate::agent::looper::AgentLoop;
use crate::agent::types::{AgentStatus, Message};
use crate::config::Config;
use crate::providers::openai::OpenAIProvider;
use crate::providers::registry::ProviderRegistry;
use crate::skills::registry::SkillRegistry;
use crate::task::store::Task;
use crate::tools::registry::ToolRegistry;
use crate::tools::{bash::BashTool, edit::EditTool, read::ReadTool, skill::SkillTool};
use anyhow::{Context, Result};
use clap::Parser;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = crate::cli::Cli::parse();
    let log_level = if cli.debug { "debug" } else { "info" };

    let config = Config::load()?;
    let paths = config.resolve_paths()?;
    std::fs::create_dir_all(&paths.cache_dir)?;

    let log_file = paths.cache_dir.join("outsource.log");
    let log_writer = std::fs::File::create(&log_file)
        .with_context(|| format!("无法创建日志文件: {}", log_file.display()))?;

    tracing_subscriber::fmt()
        .with_env_filter(format!("outsource={}", log_level))
        .with_target(false)
        .with_writer(std::sync::Mutex::new(log_writer))
        .init();

    tracing::info!("日志文件: {}", log_file.display());

    let mut skill_registry = SkillRegistry::new();
    skill_registry.load_from_dir(&paths.skills_dir)?;
    let skill_registry = Arc::new(skill_registry);

    let skills_summary = skill_registry.skills_summary();

    let mut tool_registry = ToolRegistry::new();
    tool_registry.register(Box::new(BashTool));
    tool_registry.register(Box::new(ReadTool::new(std::env::current_dir()?)));
    tool_registry.register(Box::new(EditTool));
    tool_registry.register(Box::new(SkillTool::new(Arc::clone(&skill_registry))));
    let tool_registry = Arc::new(tool_registry);

    let provider_registry = ProviderRegistry::new(
        "openai",
        Box::new(OpenAIProvider::new(
            config.provider.base_url.clone(),
            config.provider.api_key.clone(),
            config.provider.model.clone(),
        )),
    );
    let provider = provider_registry.default();

    let prompt = cli.get_prompt()
        .context("未提供任务描述。通过命令行参数或管道传入。使用 --help 查看用法。")?;

    let agent = AgentLoop::new(
        provider,
        tool_registry,
        skills_summary,
        cli.step,
    );

    let tool_definitions = agent.tool_registry.tool_definitions();
    let system_prompt = agent.build_system_prompt(&tool_definitions);

    let task_id;
    let mut task = if let Some(ref id) = cli.task_id {
        task_id = id.clone();
        let mut task = Task::load_by_id(&paths.tasks_dir, id)
            .context(format!("任务 {} 不存在", id))?;
        task.iterations = 0;
        task.status = AgentStatus::Running;
        task.messages.push(Message::user(format!("任务: {}", prompt)));
        task
    } else {
        task_id = uuid::Uuid::new_v4().to_string();
        let mut task = Task::new(
            task_id.clone(),
            prompt.clone(),
            config.provider.model.clone(),
            config.agent.max_iterations,
        );
        task.messages = vec![
            Message::system(system_prompt),
            Message::user(format!("任务: {}", prompt)),
        ];
        task
    };

    match agent.run(&mut task).await {
        Ok(result) => {
            task.save(&paths.tasks_dir)?;
            if !cli.step {
                println!("{}", result);
            }
            println!("\n[Task: {}]", task_id);
        }
        Err(e) => {
            let err_msg = e.to_string();
            task.set_failed(err_msg);
            task.save(&paths.tasks_dir)?;
            println!("\n[Task: {}]", task_id);
            tracing::error!("{}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}

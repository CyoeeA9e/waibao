use crate::agent::types::{Message, ToolCall};
use crate::providers::base::Provider;
use crate::task::store::Task;
use crate::tools::registry::ToolRegistry;
use anyhow::Result;
use std::sync::Arc;

pub struct AgentLoop {
    pub provider: Arc<dyn Provider>,
    pub tool_registry: Arc<ToolRegistry>,
    pub skills_summary: String,
    pub step: bool,
}

impl AgentLoop {
    pub fn new(
        provider: Arc<dyn Provider>,
        tool_registry: Arc<ToolRegistry>,
        skills_summary: String,
        step: bool,
    ) -> Self {
        Self {
            provider,
            tool_registry,
            skills_summary,
            step,
        }
    }

    pub async fn run(&self, task: &mut Task) -> Result<String> {
        let tool_definitions = self.tool_registry.tool_definitions();
        let mut messages = task.messages.clone();

        loop {
            task.iterations += 1;

            if task.iterations > task.max_iterations {
                let err = format!("达到最大迭代次数 ({})", task.max_iterations);
                task.messages = messages;
                task.set_failed(err.clone());
                anyhow::bail!(err);
            }

            let resp = self.provider.chat(&messages, &tool_definitions).await?;

            if let Some(tool_calls) = &resp.tool_calls {
                let assistant_msg = if let Some(ref reasoning) = resp.reasoning_content {
                    self.log_step(reasoning);
                    Message::assistant_tool_calls_with_reasoning(tool_calls.clone(), reasoning.clone())
                } else {
                    Message::assistant_tool_calls(tool_calls.clone())
                };
                messages.push(assistant_msg);

                for tc in tool_calls {
                    let args: serde_json::Value = serde_json::from_str(&tc.function.arguments).unwrap_or_default();
                    let args_str = args.as_object()
                        .map(|m| {
                            m.iter()
                                .map(|(k, v)| format!("{}={}", k, v))
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_else(|| tc.function.arguments.clone());
                    self.log_step(&format!("{}({})", tc.function.name, args_str));
                }

                let results = self.execute_tools(tool_calls).await;

                for (tool_call, result) in tool_calls.iter().zip(results.iter()) {
                    tracing::debug!("[{}] {}", tool_call.function.name, truncate(result, 1000));
                    messages.push(Message::tool(&tool_call.id, result));
                }
            } else if let Some(content) = &resp.content {
                self.log_step(content);

                let assistant_msg = if let Some(ref reasoning) = resp.reasoning_content {
                    Message::assistant_with_reasoning(content, reasoning.clone())
                } else {
                    Message::assistant(content)
                };
                messages.push(assistant_msg);

                task.messages = messages;
                task.set_completed(content.clone());

                if self.step {
                    println!("{}", content);
                }

                return Ok(content.clone());
            } else {
                let err = "API 返回了空的响应".to_string();
                task.set_failed(err.clone());
                task.messages = messages;
                anyhow::bail!(err);
            }
        }
    }

    pub fn build_system_prompt(&self, tool_definitions: &[crate::agent::types::ToolDefinition]) -> String {
        let base = r#"You are an outsourced programmer proficient in coding, testing, and debugging. Your primary responsibility is to implement the user's plans. You need to understand and analyze the user's plan content, then execute specific operations according to the plan.

You must:
- Analyze and understand the user's plan content.
- Follow the user's plan exactly to execute tasks.
- You are encouraged to ask questions to the user. You may ask at any time — before, during, or after execution. You may continue asking until you have no more questions.
- You are encouraged to make suggestions to improve the plan. However, regardless of whether your suggestions are accepted, you must execute according to the plan.
- When the task is completed, summarize your work.

You are prohibited from:
- Twisting or distorting the plan. You are absolutely prohibited from executing anything outside the plan. For actions outside the plan, ask the user and get their approval.

## Available Tools

You can use the following tools to complete tasks. At each step, you may:
- Use one or more tools to gather information or perform actions
- Output the final answer directly

Tool list and descriptions:
"#;

        let mut prompt = base.to_string();

        for td in tool_definitions {
            prompt.push_str(&format!(
                "- **{}**: {}\n",
                td.function.name, td.function.description
            ));
        }

        if !self.skills_summary.is_empty() {
            prompt.push_str("\n## Skill 系统\n\n");
            prompt.push_str(&self.skills_summary);
            prompt.push_str("\n\nWhen you need a Skill's expertise, use the `skill` tool to load it.");
        }

        prompt
    }

    async fn execute_tools(&self, tool_calls: &[ToolCall]) -> Vec<String> {
        let futures: Vec<_> = tool_calls
            .iter()
            .map(|tc| {
                let tool_name = tc.function.name.clone();
                let args: serde_json::Value =
                    serde_json::from_str(&tc.function.arguments).unwrap_or_default();
                let registry = Arc::clone(&self.tool_registry);

                async move {
                    match registry.get(&tool_name) {
                        Some(tool) => match tool.execute(args).await {
                            Ok(result) => result,
                            Err(e) => format!("工具执行错误: {}", e),
                        },
                        None => format!("未知工具: {}", tool_name),
                    }
                }
            })
            .collect();

        futures::future::join_all(futures).await
    }

    fn log_step(&self, msg: &str) {
        if self.step {
            println!("{}", msg);
        } else {
            tracing::debug!("{}", msg);
        }
    }
}

fn truncate(s: &str, max_len: usize) -> &str {
    if s.len() <= max_len {
        s
    } else {
        let end = s[..max_len]
            .char_indices()
            .last()
            .map(|(i, _)| i)
            .unwrap_or(max_len);
        &s[..end]
    }
}

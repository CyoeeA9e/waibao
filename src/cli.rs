use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "outsource", about = "AI 编程助手 CLI")]
pub struct Cli {
    /// 启用 DEBUG 日志
    #[arg(short, long)]
    pub debug: bool,

    /// 打印每一步 Thinking 和 Tool call 的内容
    #[arg(long)]
    pub step: bool,

    /// 继续指定任务的上下文
    #[arg(short, long = "task")]
    pub task_id: Option<String>,

    /// 用户提示词
    #[arg(trailing_var_arg = true)]
    pub prompt: Vec<String>,
}

impl Cli {
    pub fn get_prompt(&self) -> anyhow::Result<String> {
        if !self.prompt.is_empty() {
            return Ok(self.prompt.join(" "));
        }

        if !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            let mut input = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)?;
            let input = input.trim().to_string();
            if input.is_empty() {
                anyhow::bail!("未提供任务描述。使用 --help 查看用法。");
            }
            return Ok(input);
        }

        anyhow::bail!("未提供任务描述。通过命令行参数或管道传入。使用 --help 查看用法。")
    }
}

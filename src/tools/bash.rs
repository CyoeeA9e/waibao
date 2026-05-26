use crate::tools::base::Tool;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;
use std::process::Command;

pub struct BashTool;

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &str {
        "bash"
    }

    fn description(&self) -> &str {
        "执行 Shell 命令。可以运行系统命令查看文件、安装依赖、构建项目等。"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "要执行的 Shell 命令"
                }
            },
            "required": ["command"]
        })
    }

    async fn execute(&self, args: serde_json::Value) -> Result<String> {
        let command = args["command"]
            .as_str()
            .context("缺少 command 参数")?;

        let output = Command::new("sh")
            .arg("-c")
            .arg(command)
            .output()
            .context("命令执行失败")?;

        let mut result = String::new();
        if !output.stdout.is_empty() {
            result.push_str(&String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            if !result.is_empty() {
                result.push('\n');
            }
            result.push_str("--- stderr ---\n");
            result.push_str(&String::from_utf8_lossy(&output.stderr));
        }
        if result.is_empty() {
            result = format!("命令执行成功 (退出码: {})", output.status.code().unwrap_or(-1));
        }

        Ok(result)
    }
}

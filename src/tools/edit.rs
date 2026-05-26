use crate::tools::base::Tool;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;

pub struct EditTool;

#[async_trait]
impl Tool for EditTool {
    fn name(&self) -> &str {
        "edit"
    }

    fn description(&self) -> &str {
        "精确替换文件中的字符串。提供要替换的原文本和新文本，工具会查找并替换文件中匹配的内容。"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "file_path": {
                    "type": "string",
                    "description": "要编辑的文件的绝对路径"
                },
                "old_string": {
                    "type": "string",
                    "description": "要被替换的原文本（需要唯一匹配）"
                },
                "new_string": {
                    "type": "string",
                    "description": "替换后的新文本"
                }
            },
            "required": ["file_path", "old_string", "new_string"]
        })
    }

    async fn execute(&self, args: serde_json::Value) -> Result<String> {
        let file_path = args["file_path"].as_str().context("缺少 file_path 参数")?;
        let old_string = args["old_string"].as_str().context("缺少 old_string 参数")?;
        let new_string = args["new_string"].as_str().context("缺少 new_string 参数")?;

        let content = std::fs::read_to_string(file_path)
            .with_context(|| format!("无法读取文件: {}", file_path))?;

        let count = content.matches(old_string).count();
        if count == 0 {
            anyhow::bail!("文件中未找到要替换的文本");
        }
        if count > 1 {
            anyhow::bail!("找到 {} 处匹配，请提供更多上下文以确保唯一匹配", count);
        }

        let new_content = content.replacen(old_string, new_string, 1);
        std::fs::write(file_path, new_content)
            .with_context(|| format!("无法写入文件: {}", file_path))?;

        Ok(format!("文件 {} 已修改", file_path))
    }
}

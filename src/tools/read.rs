use crate::tools::base::Tool;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;
use std::path::PathBuf;

pub struct ReadTool {
    workspace: PathBuf,
}

impl ReadTool {
    pub fn new(workspace: PathBuf) -> Self {
        Self { workspace }
    }
}

#[async_trait]
impl Tool for ReadTool {
    fn name(&self) -> &str {
        "read"
    }

    fn description(&self) -> &str {
        "读取文件内容。可以查看文件或目录结构。返回文件内容带行号。"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "file_path": {
                    "type": "string",
                    "description": "要读取的文件的绝对路径"
                }
            },
            "required": ["file_path"]
        })
    }

    async fn execute(&self, args: serde_json::Value) -> Result<String> {
        let file_path = args["file_path"]
            .as_str()
            .context("缺少 file_path 参数")?;

        let path = PathBuf::from(file_path);
        let path = if path.is_absolute() {
            path
        } else {
            self.workspace.join(path)
        };

        if path.is_dir() {
            let mut entries = Vec::new();
            for entry in std::fs::read_dir(&path)
                .with_context(|| format!("无法读取目录: {}", path.display()))?
            {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let suffix = if entry.file_type()?.is_dir() { "/" } else { "" };
                entries.push(format!("{}{}", name, suffix));
            }
            entries.sort();
            Ok(format!("目录 {} 的内容:\n{}", path.display(), entries.join("\n")))
        } else {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("无法读取文件: {}", path.display()))?;

            let lines: Vec<String> = content
                .lines()
                .enumerate()
                .map(|(i, line)| format!("{:>4}: {}", i + 1, line))
                .collect();

            Ok(format!("文件 {}:\n{}", path.display(), lines.join("\n")))
        }
    }
}

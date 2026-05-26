use crate::skills::registry::SkillRegistry;
use crate::tools::base::Tool;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;
use std::sync::Arc;

pub struct SkillTool {
    registry: Arc<SkillRegistry>,
}

impl SkillTool {
    pub fn new(registry: Arc<SkillRegistry>) -> Self {
        Self { registry }
    }
}

#[async_trait]
impl Tool for SkillTool {
    fn name(&self) -> &str {
        "skill"
    }

    fn description(&self) -> &str {
        "加载指定的 Skill 以获取领域专业知识。传入技能名称列表获取完整的 Skill prompt。"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "names": {
                    "type": "array",
                    "description": "要加载的技能名称列表",
                    "items": {
                        "type": "string"
                    }
                }
            },
            "required": ["names"]
        })
    }

    async fn execute(&self, args: serde_json::Value) -> Result<String> {
        let names: Vec<String> = args["names"]
            .as_array()
            .context("缺少 names 参数")?
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();

        if names.is_empty() {
            anyhow::bail!("names 参数不能为空");
        }

        let mut result = String::new();

        for name in &names {
            match self.registry.find(name) {
                Some(skill) => {
                    result.push_str(&format!(
                        "--- Skill: {} ---\n{}\n\n",
                        skill.name, skill.prompt
                    ));
                }
                None => {
                    result.push_str(&format!("!!! 找不到 Skill: {} !!!\n", name));
                }
            }
        }

        Ok(result)
    }
}

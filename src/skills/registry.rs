use crate::skills::loader::{self, Skill};
use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

pub struct SkillRegistry {
    skills: HashMap<String, Skill>,
}

impl SkillRegistry {
    pub fn new() -> Self {
        Self {
            skills: HashMap::new(),
        }
    }

    pub fn load_from_dir(&mut self, dir: &Path) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            if let Some(skill) = loader::load_skill(&path)? {
                tracing::debug!("加载 Skill: {}", skill.name);
                self.skills.insert(skill.name.clone(), skill);
            }
        }

        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&Skill> {
        self.skills.get(name)
    }

    #[allow(dead_code)]
    pub fn list_all(&self) -> Vec<&Skill> {
        self.skills.values().collect()
    }

    pub fn skills_summary(&self) -> String {
        if self.skills.is_empty() {
            return String::new();
        }

        let mut lines = vec!["可用 Skill:".to_string()];
        for skill in self.skills.values() {
            lines.push(format!(
                "- {}: {}",
                skill.name,
                if skill.description.is_empty() {
                    "(无描述)"
                } else {
                    &skill.description
                }
            ));
        }
        lines.join("\n")
    }
}

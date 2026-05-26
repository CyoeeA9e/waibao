use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
struct SkillMetadata {
    name: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub prompt: String,
}

pub fn load_skill(dir: &Path) -> Result<Option<Skill>> {
    let skill_md = dir.join("SKILL.md");

    if !skill_md.exists() {
        return Ok(None);
    }

    let content = std::fs::read_to_string(&skill_md)
        .with_context(|| format!("无法读取: {}", skill_md.display()))?;

    let (metadata, prompt) = parse_frontmatter(&content, &skill_md)?;

    Ok(Some(Skill {
        name: metadata.name,
        description: metadata.description,
        prompt,
    }))
}

fn parse_frontmatter(content: &str, path: &Path) -> Result<(SkillMetadata, String)> {
    let content = content.trim();

    if !content.starts_with("---") {
        return Ok((
            SkillMetadata {
                name: path
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                description: String::new(),
            },
            content.to_string(),
        ));
    }

    let rest = &content[3..];
    let end = rest.find("---").context("YAML frontmatter 未闭合")?;

    let yaml_str = &rest[..end].trim();
    let markdown = rest[end + 3..].trim().to_string();

    let metadata: SkillMetadata = serde_yaml::from_str(yaml_str)
        .with_context(|| format!("YAML frontmatter 解析失败: {}", path.display()))?;

    Ok((metadata, markdown))
}

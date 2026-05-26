use crate::agent::types::{AgentStatus, Message};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub prompt: String,
    pub model: String,
    pub status: AgentStatus,
    pub created_at: String,
    pub updated_at: String,
    pub iterations: u32,
    pub max_iterations: u32,
    pub messages: Vec<Message>,
    pub result: Option<String>,
    pub error: Option<String>,
}

impl Task {
    pub fn new(id: String, prompt: String, model: String, max_iterations: u32) -> Self {
        let now = chrono_now();
        Self {
            id,
            prompt,
            model,
            status: AgentStatus::Running,
            created_at: now.clone(),
            updated_at: now,
            iterations: 0,
            max_iterations,
            messages: Vec::new(),
            result: None,
            error: None,
        }
    }

    pub fn set_completed(&mut self, result: String) {
        self.status = AgentStatus::Completed;
        self.result = Some(result);
        self.updated_at = chrono_now();
    }

    pub fn set_failed(&mut self, error: String) {
        self.status = AgentStatus::Failed;
        self.error = Some(error);
        self.updated_at = chrono_now();
    }

    pub fn save(&self, tasks_dir: &Path) -> Result<PathBuf> {
        std::fs::create_dir_all(tasks_dir)
            .with_context(|| format!("无法创建目录: {}", tasks_dir.display()))?;

        let file_path = tasks_dir.join(format!("{}.json", self.id));
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&file_path, json)
            .with_context(|| format!("无法写入任务文件: {}", file_path.display()))?;

        Ok(file_path)
    }

    #[allow(dead_code)]
    pub fn load(file_path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(file_path)
            .with_context(|| format!("无法读取任务文件: {}", file_path.display()))?;
        let task: Task = serde_json::from_str(&json)
            .with_context(|| format!("任务文件格式错误: {}", file_path.display()))?;
        Ok(task)
    }

    #[allow(dead_code)]
    pub fn load_by_id(tasks_dir: &Path, id: &str) -> Result<Self> {
        let file_path = tasks_dir.join(format!("{}.json", id));
        Self::load(&file_path)
    }
}

fn chrono_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();

    let days_since_epoch = secs / 86400;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;
    let seconds = time_of_day % 60;

    let year = 1970 + (days_since_epoch / 365) as i64;
    let month = ((days_since_epoch % 365) / 30 + 1).min(12);
    let day = ((days_since_epoch % 365) % 30 + 1).min(31);

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hours, minutes, seconds
    )
}

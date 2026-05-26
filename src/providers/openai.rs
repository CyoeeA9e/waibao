use crate::agent::types::{Message, ProviderResponse, ToolCall, ToolDefinition};
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;

pub struct OpenAIProvider {
    pub client: reqwest::Client,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl OpenAIProvider {
    pub fn new(base_url: String, api_key: String, model: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            model,
        }
    }
}

#[async_trait]
impl crate::providers::base::Provider for OpenAIProvider {
    async fn chat(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> Result<ProviderResponse> {
        let url = format!("{}/chat/completions", self.base_url);

        let mut body = json!({
            "model": self.model,
            "messages": messages,
        });

        if !tools.is_empty() {
            body["tools"] = serde_json::to_value(tools)?;
            body["tool_choice"] = json!("auto");
        }

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("API 请求失败")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("API 返回错误 ({}): {}", status, text);
        }

        let resp_json: serde_json::Value = resp.json().await.context("解析 API 响应失败")?;

        let choice = &resp_json["choices"][0];
        let message = &choice["message"];

        let content = message["content"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());

        let reasoning_content = message["reasoning_content"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        let tool_calls: Option<Vec<ToolCall>> = if let Some(tc) = message["tool_calls"].as_array() {
            if tc.is_empty() {
                None
            } else {
                let parsed: Vec<ToolCall> = serde_json::from_value(serde_json::Value::Array(tc.clone()))?;
                Some(parsed)
            }
        } else {
            None
        };

        if content.is_none() && tool_calls.is_none() {
            let finish_reason = choice["finish_reason"].as_str().unwrap_or("unknown");
            anyhow::bail!("API 返回了空的响应 (finish_reason: {})", finish_reason);
        }

        Ok(ProviderResponse {
            content,
            reasoning_content,
            tool_calls,
        })
    }
}

use std::{sync::Arc, time::Duration};

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::error::AppError;

#[derive(Clone, Debug)]
pub struct LlmRuntimeConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Clone)]
pub struct LlmClient {
    http: Client,
    cfg: Arc<RwLock<LlmRuntimeConfig>>,
}

#[derive(Debug, Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    messages: Vec<LlmMessage<'a>>,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct LlmMessage<'a> {
    pub role: &'a str,
    pub content: &'a str,
}

#[derive(Debug, Deserialize)]
struct ChatResp {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Msg,
}

#[derive(Debug, Deserialize)]
struct Msg {
    content: Option<String>,
}

impl LlmClient {
    pub fn new(base_url: &str, api_key: &str, model: &str) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to build LLM HTTP client");

        Self {
            http,
            cfg: Arc::new(RwLock::new(LlmRuntimeConfig {
                base_url: base_url.trim_end_matches('/').to_string(),
                api_key: api_key.to_string(),
                model: model.to_string(),
            })),
        }
    }

    pub async fn current_config(&self) -> LlmRuntimeConfig {
        self.cfg.read().await.clone()
    }

    pub async fn has_api_key(&self) -> bool {
        !self.cfg.read().await.api_key.trim().is_empty()
    }

    pub async fn update_config(
        &self,
        base_url: Option<String>,
        api_key: Option<String>,
        model: Option<String>,
    ) -> LlmRuntimeConfig {
        let mut guard = self.cfg.write().await;
        if let Some(u) = base_url {
            let trimmed = u.trim().trim_end_matches('/').to_string();
            if !trimmed.is_empty() {
                guard.base_url = trimmed;
            }
        }
        if let Some(k) = api_key {
            let trimmed = k.trim().to_string();
            if !trimmed.is_empty() {
                guard.api_key = trimmed;
            }
        }
        if let Some(m) = model {
            let trimmed = m.trim().to_string();
            if !trimmed.is_empty() {
                guard.model = trimmed;
            }
        }
        guard.clone()
    }

    pub async fn complete(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        json_mode: bool,
    ) -> Result<String, AppError> {
        let cfg = self.cfg.read().await.clone();
        if cfg.api_key.trim().is_empty() {
            return Err(AppError::Internal("LLM_API_KEY is not configured".into()));
        }

        let url = format!("{}/chat/completions", cfg.base_url);
        let response_format = if json_mode {
            Some(serde_json::json!({ "type": "json_object" }))
        } else {
            None
        };

        let req = ChatReq {
            model: &cfg.model,
            messages: vec![
                LlmMessage {
                    role: "system",
                    content: system_prompt,
                },
                LlmMessage {
                    role: "user",
                    content: user_prompt,
                },
            ],
            temperature: 0.1,
            response_format,
        };

        let resp = self
            .http
            .post(&url)
            .bearer_auth(&cfg.api_key)
            .json(&req)
            .send()
            .await
            .map_err(|e| AppError::External(format!("LLM request failed: {e}")))?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AppError::External(format!("LLM error {status}: {body}")));
        }

        let parsed: ChatResp = resp
            .json()
            .await
            .map_err(|e| AppError::External(format!("LLM JSON parse failed: {e}")))?;

        Ok(parsed
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .unwrap_or_default())
    }
}

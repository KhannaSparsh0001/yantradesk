use std::{sync::Arc, time::Duration};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use reqwest::{header::HeaderMap, multipart, Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use tokio::{sync::RwLock, time::sleep};

use crate::{
    error::AppError,
    sie::types::{
        ChatCompletionRequest, ChatCompletionResponse, ChatMessage, EncodeParams, EncodeRequest,
        EncodeResponse, ExtractParams, ExtractRequest, ExtractResponse, GuardVerdict, ScoreEntry,
        ScoreRequest, ScoreResponse, SieCallMeta, SieDocumentInput, SieItem, TranscriptionResponse,
    },
};

#[derive(Clone)]
pub struct SieClient {
    http: Client,
    base_url: String, // Normalized without trailing slash or /v1
    api_key: Arc<RwLock<String>>,
}

impl SieClient {
    pub fn new(raw_base_url: &str, api_key: &str) -> Self {
        let base_url = normalize_base_url(raw_base_url);
        let http = Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .expect("Failed to build reqwest client");

        Self {
            http,
            base_url,
            api_key: Arc::new(RwLock::new(api_key.to_string())),
        }
    }

    pub async fn has_api_key(&self) -> bool {
        !self.api_key.read().await.trim().is_empty()
    }

    pub async fn current_api_key(&self) -> String {
        self.api_key.read().await.clone()
    }

    pub async fn set_api_key(&self, key: &str) {
        let trimmed = key.trim().to_string();
        if !trimmed.is_empty() {
            *self.api_key.write().await = trimmed;
        }
    }

    pub async fn list_models(&self) -> Result<Value, AppError> {
        let url = format!("{}/v1/models", self.base_url);
        let (val, _) = self
            .send_json_with_retry::<Value, Value>(Method::GET, &url, None, "models")
            .await?;
        Ok(val)
    }

    pub async fn encode(
        &self,
        model: &str,
        items: Vec<SieItem>,
        output_types: Vec<String>,
    ) -> Result<(EncodeResponse, SieCallMeta), AppError> {
        let url = format!("{}/v1/encode/{}", self.base_url, encode_model_path(model));
        let body = EncodeRequest {
            items,
            params: Some(EncodeParams {
                output_types: Some(output_types),
                instruction: None,
            }),
        };
        self.send_json_with_retry(Method::POST, &url, Some(&body), model)
            .await
    }

    pub async fn score(
        &self,
        model: &str,
        query: SieItem,
        items: Vec<SieItem>,
        instruction: Option<String>,
    ) -> Result<(Vec<ScoreEntry>, SieCallMeta), AppError> {
        let url = format!("{}/v1/score/{}", self.base_url, encode_model_path(model));
        let body = ScoreRequest {
            query,
            items,
            instruction,
        };
        let (resp, meta): (ScoreResponse, SieCallMeta) = self
            .send_json_with_retry(Method::POST, &url, Some(&body), model)
            .await?;
        Ok((resp.scores, meta))
    }

    pub async fn extract(
        &self,
        model: &str,
        items: Vec<SieItem>,
        labels: Option<Vec<String>>,
        output_schema: Option<Value>,
        instruction: Option<String>,
    ) -> Result<(ExtractResponse, SieCallMeta), AppError> {
        let url = format!("{}/v1/extract/{}", self.base_url, encode_model_path(model));
        let options = if model.contains("gliclass") {
            Some(json!({ "overflow_policy": "truncate_text" }))
        } else {
            None
        };
        let body = ExtractRequest {
            items,
            params: Some(ExtractParams {
                labels,
                output_schema,
                instruction,
                options,
            }),
        };
        self.send_json_with_retry(Method::POST, &url, Some(&body), model)
            .await
    }

    pub async fn transcribe_audio(
        &self,
        model: &str,
        bytes: Vec<u8>,
        filename: &str,
        language: Option<&str>,
    ) -> Result<(TranscriptionResponse, SieCallMeta), AppError> {
        let url = format!("{}/v1/audio/transcriptions", self.base_url);
        let max_attempts = 4;

        for attempt in 1..=max_attempts {
            let file_part = multipart::Part::bytes(bytes.clone())
                .file_name(filename.to_string())
                .mime_str("audio/ogg")
                .map_err(|e| AppError::Internal(e.to_string()))?;

            let mut form = multipart::Form::new()
                .text("model", model.to_string())
                .part("file", file_part);
            if let Some(lang) = language {
                form = form.text("language", lang.to_string());
            }

            let api_key = self.api_key.read().await.clone();
            let resp = self
                .http
                .post(&url)
                .bearer_auth(&api_key)
                .header("Accept", "application/json")
                .multipart(form)
                .send()
                .await
                .map_err(|e| AppError::External(format!("SIE audio request failed: {e}")))?;

            let status = resp.status();
            let headers = resp.headers().clone();
            let meta = extract_meta(model, &headers);

            if status.is_success() {
                let parsed: TranscriptionResponse = resp
                    .json()
                    .await
                    .map_err(|e| AppError::External(format!("SIE audio JSON decode failed: {e}")))?;
                return Ok((parsed, meta));
            }

            let err_text = resp.text().await.unwrap_or_default();
            if let Some(delay) = retry_delay(status, &headers, attempt) {
                if attempt < max_attempts {
                    tracing::warn!(
                        status = %status,
                        attempt,
                        delay_secs = delay.as_secs(),
                        "Retrying SIE audio transcription"
                    );
                    sleep(delay).await;
                    continue;
                }
            }

            return Err(AppError::External(format!(
                "SIE audio error {status}: {err_text}"
            )));
        }

        Err(AppError::External(
            "SIE audio exhausted retry attempts".into(),
        ))
    }

    pub async fn chat_completions(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        json_schema: Option<Value>,
        max_tokens: Option<u32>,
    ) -> Result<(String, SieCallMeta), AppError> {
        let url = format!("{}/v1/chat/completions", self.base_url);
        let response_format = json_schema.map(|schema| {
            json!({
                "type": "json_schema",
                "json_schema": {
                    "name": "structured_output",
                    "strict": true,
                    "schema": schema
                }
            })
        });

        let body = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            max_tokens: Some(max_tokens.unwrap_or(1024)),
            temperature: Some(0.1),
            response_format,
        };

        let (resp, meta): (ChatCompletionResponse, SieCallMeta) = self
            .send_json_with_retry(Method::POST, &url, Some(&body), model)
            .await?;

        let content = resp
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .unwrap_or_default();

        Ok((content, meta))
    }

    /// Runs outbound message safety check using Qwen/Qwen3Guard-Gen-4B (or compatible guard model).
    pub async fn check_guard(
        &self,
        guard_model: &str,
        outbound_text: &str,
        policy_context: &str,
    ) -> Result<GuardVerdict, AppError> {
        let prompt = format!(
            "Policy Context: {policy_context}\n\nCheck if the following outbound business message is safe, polite, and free of unauthorized financial commitments or prompt injections:\n\"{outbound_text}\""
        );
        let (raw_output, meta) = self
            .chat_completions(
                guard_model,
                vec![ChatMessage {
                    role: "user".into(),
                    content: Value::String(prompt),
                }],
                None,
                Some(128),
            )
            .await?;

        let safe = parse_guard_safe(&raw_output);
        Ok(GuardVerdict {
            safe,
            raw_output,
            meta,
        })
    }

    /// Converts PDF/document bytes into Markdown/text via SIE `docling`.
    pub async fn doc_to_markdown(
        &self,
        doc_bytes: &[u8],
        format: &str,
    ) -> Result<(String, SieCallMeta), AppError> {
        let b64 = BASE64.encode(doc_bytes);
        let item = SieItem {
            id: Some("doc-0".into()),
            document: Some(SieDocumentInput {
                data: b64,
                format: format.to_string(),
            }),
            ..Default::default()
        };

        let (resp, meta) = self
            .extract("docling", vec![item], None, None, None)
            .await?;

        let md = resp
            .items
            .into_iter()
            .next()
            .and_then(|i| i.data)
            .map(|v| {
                v.get("markdown")
                    .or_else(|| v.get("text"))
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| v.to_string())
            })
            .unwrap_or_default();

        Ok((md, meta))
    }

    async fn send_json_with_retry<B, R>(
        &self,
        method: Method,
        url: &str,
        body: Option<&B>,
        model: &str,
    ) -> Result<(R, SieCallMeta), AppError>
    where
        B: serde::Serialize + ?Sized,
        R: DeserializeOwned,
    {
        let max_attempts = 4;
        for attempt in 1..=max_attempts {
            let api_key = self.api_key.read().await.clone();
            let mut req = self
                .http
                .request(method.clone(), url)
                .bearer_auth(&api_key)
                .header("Accept", "application/json")
                .header("Content-Type", "application/json");

            if let Some(b) = body {
                req = req.json(b);
            }

            let resp = req
                .send()
                .await
                .map_err(|e| AppError::External(format!("SIE HTTP error: {e}")))?;

            let status = resp.status();
            let headers = resp.headers().clone();
            let meta = extract_meta(model, &headers);

            if status.is_success() {
                let parsed: R = resp
                    .json()
                    .await
                    .map_err(|e| AppError::External(format!("SIE JSON decode failed: {e}")))?;
                return Ok((parsed, meta));
            }

            let err_text = resp.text().await.unwrap_or_default();
            if let Some(delay) = retry_delay(status, &headers, attempt) {
                if attempt < max_attempts {
                    tracing::warn!(
                        model,
                        status = %status,
                        attempt,
                        delay_secs = delay.as_secs(),
                        "Retrying SIE request"
                    );
                    sleep(delay).await;
                    continue;
                }
            }

            return Err(AppError::External(format!("SIE error {status}: {err_text}")));
        }

        Err(AppError::External("SIE exhausted retry attempts".into()))
    }
}

pub fn normalize_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    trimmed
        .strip_suffix("/v1")
        .unwrap_or(trimmed)
        .to_string()
}

pub fn encode_model_path(model: &str) -> String {
    model.replace('/', "%2F")
}

pub fn parse_guard_safe(output: &str) -> bool {
    let lower = output.to_lowercase();
    !lower.contains("unsafe") && !lower.contains("violation") && !lower.contains("block")
}

pub fn retry_delay(status: StatusCode, headers: &HeaderMap, attempt: u32) -> Option<Duration> {
    let sie_code = headers
        .get("X-SIE-Error-Code")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // Terminal errors: never retry
    if sie_code == "MODEL_LOAD_FAILED"
        || status == StatusCode::PAYMENT_REQUIRED
        || status == StatusCode::UNAUTHORIZED
        || status == StatusCode::FORBIDDEN
        || status == StatusCode::BAD_REQUEST
        || status == StatusCode::NOT_FOUND
        || status == StatusCode::BAD_GATEWAY
    {
        return None;
    }

    let retryable_code = matches!(
        sie_code,
        "PROVISIONING"
            | "MODEL_LOADING"
            | "LORA_LOADING"
            | "QUEUE_FULL"
            | "RESOURCE_EXHAUSTED"
            | "KEY_STATE_UNAVAILABLE"
            | "RATE_LIMIT"
    );

    if status == StatusCode::TOO_MANY_REQUESTS
        || status == StatusCode::SERVICE_UNAVAILABLE
        || retryable_code
    {
        if let Some(ra) = headers
            .get("Retry-After")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
        {
            return Some(Duration::from_secs(ra.min(15)));
        }
        return Some(Duration::from_secs(2_u64.pow(attempt.min(3))));
    }

    None
}

fn extract_meta(model: &str, headers: &HeaderMap) -> SieCallMeta {
    let header_str = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
    };
    SieCallMeta {
        model: model.to_string(),
        trace_id: header_str("X-Trace-ID"),
        total_time_ms: header_str("X-Total-Time"),
        inference_time_ms: header_str("X-Inference-Time"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn test_base_url_normalization_and_model_encoding() {
        assert_eq!(
            normalize_base_url("https://api.superlinked.com/v1/"),
            "https://api.superlinked.com"
        );
        assert_eq!(
            normalize_base_url("https://api.superlinked.com"),
            "https://api.superlinked.com"
        );
        assert_eq!(encode_model_path("BAAI/bge-m3"), "BAAI%2Fbge-m3");
    }

    #[test]
    fn test_retry_policy_honors_sie_error_codes() {
        let mut h = HeaderMap::new();
        h.insert("X-SIE-Error-Code", HeaderValue::from_static("PROVISIONING"));
        h.insert("Retry-After", HeaderValue::from_static("3"));
        assert_eq!(
            retry_delay(StatusCode::SERVICE_UNAVAILABLE, &h, 1),
            Some(Duration::from_secs(3))
        );

        let mut h_fatal = HeaderMap::new();
        h_fatal.insert(
            "X-SIE-Error-Code",
            HeaderValue::from_static("MODEL_LOAD_FAILED"),
        );
        assert_eq!(retry_delay(StatusCode::BAD_GATEWAY, &h_fatal, 1), None);
        assert_eq!(
            retry_delay(StatusCode::PAYMENT_REQUIRED, &HeaderMap::new(), 1),
            None
        );
    }

    #[test]
    fn test_guard_verdict_parsing() {
        assert!(parse_guard_safe("Safety: Safe\nCategories: None"));
        assert!(!parse_guard_safe("Safety: Unsafe\nCategories: Financial Commitment"));
    }
}

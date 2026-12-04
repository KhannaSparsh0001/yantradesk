use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SieCallMeta {
    pub model: String,
    pub trace_id: Option<String>,
    pub total_time_ms: Option<String>,
    pub inference_time_ms: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SieItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<SieImageInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<SieDocumentInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieImageInput {
    pub data: String, // base64-encoded image bytes when sent over JSON
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieDocumentInput {
    pub data: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncodeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EncodeRequest {
    pub items: Vec<SieItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<EncodeParams>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EncodeResponse {
    pub model: Option<String>,
    pub items: Vec<EncodeResultItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EncodeResultItem {
    pub id: Option<String>,
    pub dense: Option<DenseVector>,
    pub sparse: Option<SparseVector>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DenseVector {
    pub dims: usize,
    pub values: Vec<f32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SparseVector {
    pub dims: usize,
    pub indices: Vec<u32>,
    pub values: Vec<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScoreRequest {
    pub query: SieItem,
    pub items: Vec<SieItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScoreResponse {
    pub model: Option<String>,
    pub scores: Vec<ScoreEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScoreEntry {
    pub item_id: Option<String>,
    pub score: f64,
    pub rank: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ExtractParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtractRequest {
    pub items: Vec<SieItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ExtractParams>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractResponse {
    pub model: Option<String>,
    pub items: Vec<ExtractResultItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractResultItem {
    pub id: Option<String>,
    #[serde(default)]
    pub entities: Vec<ExtractedEntity>,
    #[serde(default)]
    pub classifications: Vec<ExtractedClassification>,
    pub data: Option<Value>,
    pub error: Option<Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExtractedEntity {
    pub text: String,
    pub label: String,
    pub score: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExtractedClassification {
    pub label: String,
    pub score: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TranscriptionResponse {
    pub text: String,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: Value, // string or OpenAI multimodal content array
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatCompletionResponse {
    pub model: Option<String>,
    pub choices: Vec<ChatChoice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatChoice {
    pub message: ChatChoiceMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatChoiceMessage {
    pub content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardVerdict {
    pub safe: bool,
    pub raw_output: String,
    pub meta: SieCallMeta,
}

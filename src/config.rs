use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub sie_base_url: String,
    pub sie_api_key: String,
    pub sie_embed_model: String,
    pub sie_rerank_model: String,
    pub sie_ner_model: String,
    pub sie_audio_model: String,
    pub sie_ocr_model: String,
    pub sie_vision_model: String,
    pub sie_guard_model: String,
    pub llm_base_url: String,
    pub llm_api_key: String,
    pub llm_model: String,
    pub whatsapp_verify_token: String,
    pub whatsapp_app_secret: String,
    pub whatsapp_access_token: String,
    pub whatsapp_phone_number_id: String,
    pub whatsapp_bridge_url: String,
    pub whatsapp_bridge_secret: String,
    pub whatsapp_allowed_numbers: Vec<String>,
    pub media_storage_dir: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();

        Ok(Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .map_err(|_| "PORT must be a valid u16".to_string())?,
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://yantradesk.db?mode=rwc".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-insecure-secret-change-in-prod".to_string()),
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            sie_base_url: env::var("SIE_BASE_URL")
                .unwrap_or_else(|_| "https://api.superlinked.com".to_string()),
            sie_api_key: env::var("SIE_API_KEY").unwrap_or_default(),
            sie_embed_model: env::var("SIE_EMBED_MODEL")
                .unwrap_or_else(|_| "BAAI/bge-m3".to_string()),
            sie_rerank_model: env::var("SIE_RERANK_MODEL")
                .unwrap_or_else(|_| "Qwen/Qwen3-Reranker-0.6B".to_string()),
            sie_ner_model: env::var("SIE_NER_MODEL")
                .unwrap_or_else(|_| "urchade/gliner_multi-v2.1".to_string()),
            sie_audio_model: env::var("SIE_AUDIO_MODEL")
                .unwrap_or_else(|_| "openai/whisper-large-v3-turbo".to_string()),
            sie_ocr_model: env::var("SIE_OCR_MODEL")
                .unwrap_or_else(|_| "lightonai/LightOnOCR-3-4B:markdown".to_string()),
            sie_vision_model: env::var("SIE_VISION_MODEL")
                .unwrap_or_else(|_| "Qwen/Qwen3.5-4B".to_string()),
            sie_guard_model: env::var("SIE_GUARD_MODEL")
                .unwrap_or_else(|_| "Qwen/Qwen3Guard-Gen-4B".to_string()),
            llm_base_url: env::var("LLM_BASE_URL").unwrap_or_else(|_| {
                "https://generativelanguage.googleapis.com/v1beta/openai".to_string()
            }),
            llm_api_key: env::var("LLM_API_KEY").unwrap_or_default(),
            llm_model: env::var("LLM_MODEL").unwrap_or_else(|_| "gemini-2.5-flash".to_string()),
            whatsapp_verify_token: env::var("WHATSAPP_VERIFY_TOKEN")
                .unwrap_or_else(|_| "yantradesk-verify-token".to_string()),
            whatsapp_app_secret: env::var("WHATSAPP_APP_SECRET").unwrap_or_default(),
            whatsapp_access_token: env::var("WHATSAPP_ACCESS_TOKEN").unwrap_or_default(),
            whatsapp_phone_number_id: env::var("WHATSAPP_PHONE_NUMBER_ID").unwrap_or_default(),
            whatsapp_bridge_url: env::var("WHATSAPP_BRIDGE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:3001".to_string()),
            whatsapp_bridge_secret: env::var("WHATSAPP_BRIDGE_SECRET").unwrap_or_default(),
            whatsapp_allowed_numbers: env::var("WHATSAPP_ALLOWED_NUMBERS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            media_storage_dir: env::var("MEDIA_STORAGE_DIR")
                .unwrap_or_else(|_| "./storage/media".to_string()),
        })
    }
}

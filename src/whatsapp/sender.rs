use reqwest::Client;
use serde_json::json;

use crate::config::AppConfig;

/// Delivers a Guard-approved outbound message via either the local Baileys QR Bridge
/// (`WHATSAPP_BRIDGE_URL`) or Meta WhatsApp Cloud API (`WHATSAPP_ACCESS_TOKEN`).
pub async fn deliver_outbound(config: &AppConfig, to_phone: &str, text: &str) {
    // Safety lock: if WHATSAPP_ALLOWED_NUMBERS is empty or doesn't include `to_phone` (unless `*`),
    // skip live external delivery so seeded/test numbers never message real strangers.
    let allowed = config
        .whatsapp_allowed_numbers
        .iter()
        .any(|n| n == "*" || n == to_phone);
    if !allowed {
        tracing::info!(
            to = to_phone,
            "Safe-mode: skipped live WhatsApp send (add number to WHATSAPP_ALLOWED_NUMBERS in .env to enable)"
        );
        return;
    }

    let client = Client::new();

    if !config.whatsapp_bridge_url.trim().is_empty() {
        let url = format!("{}/send", config.whatsapp_bridge_url.trim_end_matches('/'));
        let mut req = client.post(&url).json(&json!({
            "to": to_phone,
            "text": text,
        }));
        if !config.whatsapp_bridge_secret.is_empty() {
            req = req.header("X-Bridge-Secret", &config.whatsapp_bridge_secret);
        }

        match req.send().await {
            Ok(resp) if resp.status().is_success() => {
                tracing::info!(to = to_phone, "Delivered outbound WhatsApp via Baileys bridge");
                return;
            }
            Ok(resp) => {
                tracing::warn!(status = %resp.status(), to = to_phone, "Baileys bridge returned non-2xx");
            }
            Err(e) => {
                tracing::debug!(error = %e, to = to_phone, "Baileys bridge unreachable (message saved in DB)");
            }
        }
    }

    if !config.whatsapp_access_token.is_empty() && !config.whatsapp_phone_number_id.is_empty() {
        let url = format!(
            "https://graph.facebook.com/v21.0/{}/messages",
            config.whatsapp_phone_number_id
        );
        let body = json!({
            "messaging_product": "whatsapp",
            "to": to_phone.trim_start_matches('+'),
            "type": "text",
            "text": { "body": text }
        });

        match client
            .post(&url)
            .bearer_auth(&config.whatsapp_access_token)
            .json(&body)
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                tracing::info!(to = to_phone, "Delivered outbound WhatsApp via Meta Cloud API");
            }
            Ok(resp) => {
                tracing::warn!(status = %resp.status(), to = to_phone, "Meta WhatsApp API error");
            }
            Err(e) => {
                tracing::warn!(error = %e, to = to_phone, "Meta WhatsApp API request failed");
            }
        }
    }
}

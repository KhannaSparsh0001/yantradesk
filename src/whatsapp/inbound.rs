use std::path::PathBuf;

use axum::{
    body::Bytes,
    extract::{Multipart, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    db::repo,
    error::AppError,
    orchestrator::{self, InboundEvent},
    AppState,
};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Deserialize)]
pub struct MetaVerifyQuery {
    #[serde(rename = "hub.mode")]
    pub mode: Option<String>,
    #[serde(rename = "hub.verify_token")]
    pub verify_token: Option<String>,
    #[serde(rename = "hub.challenge")]
    pub challenge: Option<String>,
}

/// Meta WhatsApp Cloud API webhook verification (`GET /webhooks/whatsapp`).
pub async fn verify_meta_webhook(
    State(state): State<AppState>,
    Query(q): Query<MetaVerifyQuery>,
) -> Result<(StatusCode, String), AppError> {
    if q.mode.as_deref() == Some("subscribe")
        && q.verify_token.as_deref() == Some(state.config.whatsapp_verify_token.as_str())
    {
        return Ok((StatusCode::OK, q.challenge.unwrap_or_default()));
    }
    Err(AppError::Forbidden("Webhook verification failed".into()))
}

/// Zero-account multipart inbound endpoint (`POST /whatsapp/inbound`) used by the Baileys bridge or local tests.
pub async fn handle_bridge_inbound(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<Value>, AppError> {
    let mut sender_phone = String::new();
    let mut wamid = String::new();
    let mut text: Option<String> = None;
    let mut media_type: Option<String> = None;
    let mut file_bytes: Option<(String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "sender_phone" => {
                sender_phone = field.text().await.unwrap_or_default();
            }
            "wamid" => {
                wamid = field.text().await.unwrap_or_default();
            }
            "text" => {
                let val = field.text().await.unwrap_or_default();
                if !val.trim().is_empty() {
                    text = Some(val);
                }
            }
            "media_type" => {
                let val = field.text().await.unwrap_or_default();
                if !val.trim().is_empty() {
                    media_type = Some(val);
                }
            }
            "file" => {
                let fname = field
                    .file_name()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "media.bin".to_string());
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("File read error: {e}")))?;
                if !bytes.is_empty() {
                    file_bytes = Some((fname, bytes.to_vec()));
                }
            }
            _ => {}
        }
    }

    if sender_phone.trim().is_empty() {
        return Err(AppError::BadRequest("sender_phone is required".into()));
    }

    if wamid.trim().is_empty() {
        wamid = format!("wa-{}", Uuid::new_v4());
    }

    if repo::wamid_exists(&state.db, &wamid).await? {
        return Ok(Json(json!({ "status": "duplicate_ignored", "wamid": wamid })));
    }

    let (media_path, media_sha256) = if let Some((fname, bytes)) = file_bytes {
        if media_type.as_deref() == Some("document") && image_content_type(&bytes).is_some() {
            media_type = Some("image".into());
        }
        let (path, sha) = save_media_bytes(&state.config.media_storage_dir, &wamid, &fname, &bytes).await?;
        (Some(path), Some(sha))
    } else {
        (None, None)
    };

    let event = InboundEvent {
        wamid: Some(wamid.clone()),
        sender_phone: normalize_phone(&sender_phone),
        text,
        media_type: media_type.or_else(|| Some("text".into())),
        media_path,
        media_sha256,
    };

    let st = state.clone();
    tokio::spawn(async move {
        if let Err(e) = orchestrator::handle_inbound(&st, event).await {
            tracing::error!(error = %e, "Background orchestrator error on inbound WhatsApp");
        }
    });

    Ok(Json(json!({ "status": "accepted", "wamid": wamid })))
}

/// Meta WhatsApp Cloud API inbound webhook (`POST /webhooks/whatsapp`).
pub async fn handle_meta_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, AppError> {
    if !state.config.whatsapp_app_secret.is_empty() {
        let sig = headers
            .get("X-Hub-Signature-256")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing X-Hub-Signature-256".into()))?;
        verify_hmac_sha256(&state.config.whatsapp_app_secret, &body, sig)?;
    }

    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("Invalid webhook JSON: {e}")))?;

    let msg = payload
        .pointer("/entry/0/changes/0/value/messages/0")
        .cloned();

    let Some(msg) = msg else {
        return Ok(StatusCode::OK);
    };

    let wamid = msg
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let from = msg
        .get("from")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mtype = msg
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("text")
        .to_string();

    if wamid.is_empty() || from.is_empty() {
        return Ok(StatusCode::OK);
    }
    if repo::wamid_exists(&state.db, &wamid).await? {
        return Ok(StatusCode::OK);
    }

    let text = msg
        .pointer("/text/body")
        .or_else(|| msg.pointer("/image/caption"))
        .or_else(|| msg.pointer("/document/caption"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let media_id = msg
        .pointer("/audio/id")
        .or_else(|| msg.pointer("/image/id"))
        .or_else(|| msg.pointer("/document/id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let st = state.clone();
    tokio::spawn(async move {
        let (media_path, media_sha256) = if let Some(mid) = media_id {
            match download_meta_media(&st, &wamid, &mid, &mtype).await {
                Ok((p, h)) => (Some(p), Some(h)),
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to download Meta WhatsApp media");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };

        let event = InboundEvent {
            wamid: Some(wamid),
            sender_phone: normalize_phone(&from),
            text,
            media_type: Some(mtype),
            media_path,
            media_sha256,
        };

        if let Err(e) = orchestrator::handle_inbound(&st, event).await {
            tracing::error!(error = %e, "Background orchestrator error on Meta webhook");
        }
    });

    Ok(StatusCode::OK)
}

async fn save_media_bytes(
    storage_dir: &str,
    wamid: &str,
    filename: &str,
    bytes: &[u8],
) -> Result<(String, String), AppError> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let sha_hex = hex::encode(hasher.finalize());

    let safe_name = filename.replace(['/', '\\', ':', ' '], "_");
    let safe_wamid = wamid.replace(['/', '\\', ':'], "_");
    let path = PathBuf::from(storage_dir).join(format!("{safe_wamid}_{safe_name}"));

    tokio::fs::write(&path, bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to write media file: {e}")))?;

    Ok((path.to_string_lossy().to_string(), sha_hex))
}

async fn download_meta_media(
    state: &AppState,
    wamid: &str,
    media_id: &str,
    mtype: &str,
) -> Result<(String, String), AppError> {
    if state.config.whatsapp_access_token.is_empty() {
        return Err(AppError::Internal("WHATSAPP_ACCESS_TOKEN not set".into()));
    }
    let client = reqwest::Client::new();
    let meta_url = format!("https://graph.facebook.com/v21.0/{media_id}");
    let info: Value = client
        .get(&meta_url)
        .bearer_auth(&state.config.whatsapp_access_token)
        .send()
        .await
        .map_err(|e| AppError::External(e.to_string()))?
        .json()
        .await
        .map_err(|e| AppError::External(e.to_string()))?;

    let download_url = info
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::External("Missing media URL from Meta".into()))?;

    let bytes = client
        .get(download_url)
        .bearer_auth(&state.config.whatsapp_access_token)
        .send()
        .await
        .map_err(|e| AppError::External(e.to_string()))?
        .bytes()
        .await
        .map_err(|e| AppError::External(e.to_string()))?;

    let ext = match mtype {
        "audio" => "ogg",
        "image" => "jpg",
        "document" => "pdf",
        _ => "bin",
    };
    save_media_bytes(&state.config.media_storage_dir, wamid, &format!("media.{ext}"), &bytes).await
}

pub fn verify_hmac_sha256(secret: &str, body: &[u8], header_sig: &str) -> Result<(), AppError> {
    let hex_sig = header_sig
        .strip_prefix("sha256=")
        .ok_or_else(|| AppError::Unauthorized("Malformed X-Hub-Signature-256".into()))?;
    let sig_bytes =
        hex::decode(hex_sig).map_err(|_| AppError::Unauthorized("Invalid signature hex".into()))?;

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| AppError::Internal("HMAC key error".into()))?;
    mac.update(body);
    mac.verify_slice(&sig_bytes)
        .map_err(|_| AppError::Unauthorized("HMAC signature mismatch".into()))
}

pub fn image_content_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

pub fn normalize_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        raw.trim().to_string()
    } else {
        format!("+{digits}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hmac_verification_and_phone_normalization() {
        let secret = "my-app-secret";
        let payload = br#"{"object":"whatsapp_business_account"}"#;
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(payload);
        let sig = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));

        assert!(verify_hmac_sha256(secret, payload, &sig).is_ok());
        assert!(verify_hmac_sha256(secret, payload, "sha256=deadbeef").is_err());

        assert_eq!(normalize_phone("919820011101@s.whatsapp.net"), "+919820011101");
        assert_eq!(normalize_phone("+91 98200-11101"), "+919820011101");
    }
}

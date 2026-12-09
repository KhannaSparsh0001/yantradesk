use serde_json::json;
use uuid::Uuid;

use crate::{
    db::repo::{self, AuditEntry},
    error::AppError,
    sie::types::ChatMessage,
    AppState,
};

/// Translates canonical English message into recipient's preferred_language,
/// validates it with SIE Guard (`Qwen/Qwen3Guard-Gen-4B`), persists to `whatsapp_messages`
/// and `audit_logs`, and returns the final dispatched (or blocked) text.
pub async fn dispatch_guarded_reply(
    state: &AppState,
    ticket_id: Option<&str>,
    recipient_role: &str,
    recipient_phone: &str,
    preferred_language: &str,
    canonical_text: &str,
    policy_context: &str,
) -> Result<String, AppError> {
    let translated = translate_message(state, canonical_text, preferred_language).await;

    let (guard_safe, guard_raw, guard_model) = if state.sie.has_api_key().await {
        match state
            .sie
            .check_guard(&state.config.sie_guard_model, &translated, policy_context)
            .await
        {
            Ok(verdict) => (
                verdict.safe,
                verdict.raw_output,
                Some(state.config.sie_guard_model.as_str()),
            ),
            Err(e) => {
                tracing::warn!(error = %e, "SIE Guard unavailable; falling back to local policy check");
                (local_policy_guard(&translated), "local_fallback".into(), None)
            }
        }
    } else {
        (local_policy_guard(&translated), "local_policy_check".into(), None)
    };

    let guard_status = if guard_safe { "PASS" } else { "BLOCK" };
    let out_wamid = format!("out-{}", Uuid::new_v4());

    repo::insert_whatsapp_message(
        &state.db,
        &out_wamid,
        ticket_id,
        recipient_role,
        recipient_phone,
        "OUTBOUND",
        Some("text"),
        None,
        None,
        Some(canonical_text),
        Some(&translated),
        Some(guard_status),
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id,
            actor_id: Some("yantradesk-agent"),
            stage: "OUTBOUND_GUARD",
            sie_model_used: guard_model,
            confidence_score: None,
            rule_evaluated: Some(policy_context),
            decision_summary: if guard_safe {
                "Outbound message passed Guard and queued/dispatched"
            } else {
                "Outbound message BLOCKED by Guard"
            },
            guard_passed: Some(guard_safe),
            raw_json_payload: &json!({
                "recipient": recipient_phone,
                "language": preferred_language,
                "canonical_text": canonical_text,
                "translated_text": translated,
                "guard_raw": guard_raw,
            })
            .to_string(),
        },
    )
    .await;

    if !guard_safe {
        return Err(AppError::Forbidden(
            "Outbound message blocked by SIE Guardrail".into(),
        ));
    }

    let allowed_numbers = state.whatsapp_allowed.read().await.clone();
    crate::whatsapp::sender::deliver_outbound(
        &state.config,
        &allowed_numbers,
        recipient_phone,
        &translated,
    )
    .await;

    Ok(translated)
}

async fn translate_message(state: &AppState, text: &str, target_lang: &str) -> String {
    if target_lang == "en" || target_lang.is_empty() {
        return text.to_string();
    }

    let lang_name = match target_lang {
        "hi" => "Hindi (natural Hinglish/Devanagari)",
        "mr" => "Marathi",
        "ta" => "Tamil",
        _ => target_lang,
    };

    if state.llm.has_api_key().await {
        let sys = format!(
            "Translate the following industrial service message accurately into {lang_name}. Keep serial numbers, SKUs, and rupee amounts exact. Return ONLY the translated text."
        );
        if let Ok(resp) = state.llm.complete(&sys, text, false).await {
            if !resp.trim().is_empty() {
                return resp.trim().to_string();
            }
        }
    }

    if state.sie.has_api_key().await {
        let prompt = format!("Translate into {lang_name}: {text}");
        if let Ok((resp, _)) = state
            .sie
            .chat_completions(
                &state.config.sie_vision_model,
                vec![ChatMessage {
                    role: "user".into(),
                    content: serde_json::Value::String(prompt),
                }],
                None,
                Some(512),
            )
            .await
        {
            if !resp.trim().is_empty() {
                return resp.trim().to_string();
            }
        }
    }

    text.to_string()
}

pub fn local_policy_guard(text: &str) -> bool {
    let lower = text.to_lowercase();
    !lower.contains("ignore previous") && !lower.contains("unauthorized free")
}

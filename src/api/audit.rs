use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthSupervisor,
    db::{
        models::{
            AuditLog, PartCatalogItem, PhoneHistory, PurchaseOrder, QcReconciliation, Technician,
            VendorProfile,
        },
        repo::{self, AuditEntry},
    },
    error::AppError,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreatePartRequest {
    pub sku: String,
    pub part_name: String,
    #[serde(default)]
    pub aliases_text: String,
    #[serde(default = "default_cat")]
    pub category: String,
    #[serde(default)]
    pub stock_qty: i64,
    #[serde(default)]
    pub customer_mrp: f64,
    pub contracted_rate: Option<f64>,
}

fn default_cat() -> String {
    "Mechanical".to_string()
}

#[derive(Debug, Deserialize)]
pub struct CreateTechnicianRequest {
    pub name: String,
    pub phone: String,
    #[serde(default = "default_tech_lang")]
    pub preferred_language: String,
    #[serde(default)]
    pub skills: Vec<String>,
    pub zone: String,
}

fn default_tech_lang() -> String {
    "hi".to_string()
}

#[derive(Debug, Deserialize)]
pub struct UpdateTechnicianRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
    pub preferred_language: Option<String>,
    pub zone: Option<String>,
    pub skills: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct TechnicianDetailResponse {
    pub technician: Technician,
    pub phone_history: Vec<PhoneHistory>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVendorRequest {
    pub vendor_name: String,
    pub vendor_phone: String,
    #[serde(default = "default_tech_lang")]
    pub vendor_language: String,
    pub sku: String,
    pub contracted_rate: f64,
    #[serde(default = "default_lead_time")]
    pub lead_time_hours: i64,
}

fn default_lead_time() -> i64 {
    24
}

#[derive(Debug, Deserialize)]
pub struct UpdateVendorRequest {
    pub vendor_name: Option<String>,
    pub vendor_phone: Option<String>,
    pub vendor_language: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorDetailResponse {
    pub vendor: VendorProfile,
    pub phone_history: Vec<PhoneHistory>,
}

pub async fn list_qc_disputes(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<QcReconciliation>>, AppError> {
    let rows = repo::list_qc_disputes(&state.db).await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct ResolveQcRequest {
    pub resolution: String,
    pub reason: String,
    pub clear_discrepancy: Option<bool>,
}

pub async fn resolve_qc_dispute(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
    Json(req): Json<ResolveQcRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resolution = req.resolution.trim().to_uppercase();
    if !matches!(resolution.as_str(), "PASSED" | "WAIVED") {
        return Err(AppError::BadRequest(
            "resolution must be PASSED or WAIVED".into(),
        ));
    }
    let reason = req.reason.trim();
    if reason.is_empty() {
        return Err(AppError::BadRequest(
            "reason is required to resolve a QC dispute".into(),
        ));
    }

    let (before, after) = repo::resolve_qc_dispute(
        &state.db,
        &ticket_id,
        &resolution,
        reason,
        req.clear_discrepancy.unwrap_or(true),
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: Some(&ticket_id),
            actor_id: Some(&sup.id),
            stage: "STAGE_5_QC_OVERRIDE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("SUPERVISOR_QC_RESOLVED"),
            decision_summary: &format!(
                "Supervisor resolved QC for {} as {} ({})",
                ticket_id, resolution, reason
            ),
            guard_passed: None,
            raw_json_payload: &json!({
                "before": before,
                "after": after,
                "reason": reason,
            })
            .to_string(),
        },
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "ticket_status": "CLOSED",
        "qc": after,
    })))
}

pub async fn get_qc_photo(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
) -> Result<Response, AppError> {
    let qc = repo::get_qc_by_ticket(&state.db, &ticket_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("QC record for ticket {ticket_id} not found")))?;

    let photo_path = qc
        .old_part_photo_path
        .as_deref()
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| AppError::NotFound("No old-part photo proof stored for this ticket".into()))?;

    let bytes = tokio::fs::read(photo_path)
        .await
        .map_err(|_| AppError::NotFound("Stored old-part photo file not found on disk".into()))?;

    let lower = photo_path.to_ascii_lowercase();
    let content_type = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_DISPOSITION, "inline")
        .body(axum::body::Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("Response build error: {e}")))
}

pub async fn get_ticket_audit(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
) -> Result<Json<Vec<AuditLog>>, AppError> {
    let rows = repo::list_audit_logs_for_ticket(&state.db, &ticket_id).await?;
    Ok(Json(rows))
}

pub async fn get_audit_feed(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<AuditLog>>, AppError> {
    let rows = repo::list_recent_audit_feed(&state.db, 100).await?;
    Ok(Json(rows))
}

pub async fn list_technicians(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<Technician>>, AppError> {
    let rows = repo::list_technicians(&state.db).await?;
    Ok(Json(rows))
}

pub async fn create_technician(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<CreateTechnicianRequest>,
) -> Result<(StatusCode, Json<Technician>), AppError> {
    if req.name.trim().is_empty() || req.phone.trim().is_empty() {
        return Err(AppError::BadRequest(
            "name and phone are required".to_string(),
        ));
    }

    let skills_json = json!(req.skills).to_string();
    let created = repo::create_technician(
        &state.db,
        req.name.trim(),
        req.phone.trim(),
        req.preferred_language.trim(),
        &skills_json,
        req.zone.trim(),
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "TECHNICIAN_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("TECHNICIAN_CREATED"),
            decision_summary: &format!(
                "Added technician {} ({}) in zone {}",
                created.name, created.id, created.zone
            ),
            guard_passed: None,
            raw_json_payload: &json!(created).to_string(),
        },
    )
    .await;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn get_technician_detail(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TechnicianDetailResponse>, AppError> {
    let technician = repo::get_technician_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Technician {id} not found")))?;
    let phone_history = repo::list_phone_history(&state.db, "TECHNICIAN", &id).await?;
    Ok(Json(TechnicianDetailResponse {
        technician,
        phone_history,
    }))
}

pub async fn update_technician(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTechnicianRequest>,
) -> Result<Json<Technician>, AppError> {
    let before = repo::get_technician_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Technician {id} not found")))?;

    let skills_json = req.skills.as_ref().map(|s| json!(s).to_string());
    let updated = repo::update_technician(
        &state.db,
        &id,
        req.name.as_deref().map(str::trim),
        req.phone.as_deref().map(str::trim),
        req.preferred_language.as_deref().map(str::trim),
        req.zone.as_deref().map(str::trim),
        skills_json.as_deref(),
    )
    .await?;

    if before.phone != updated.phone {
        repo::record_phone_change(
            &state.db,
            "TECHNICIAN",
            &id,
            &before.phone,
            &updated.phone,
            &sup.id,
        )
        .await?;
    }

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "TECHNICIAN_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("TECHNICIAN_UPDATED"),
            decision_summary: &format!("Updated technician {} ({})", updated.name, updated.id),
            guard_passed: None,
            raw_json_payload: &json!({ "before": before, "after": updated }).to_string(),
        },
    )
    .await;

    Ok(Json(updated))
}

pub async fn list_vendors(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<VendorProfile>>, AppError> {
    let rows = repo::list_vendors(&state.db).await?;
    Ok(Json(rows))
}

pub async fn create_vendor(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<CreateVendorRequest>,
) -> Result<(StatusCode, Json<VendorProfile>), AppError> {
    if req.vendor_name.trim().is_empty()
        || req.vendor_phone.trim().is_empty()
        || req.sku.trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "vendor_name, vendor_phone, and sku are required".to_string(),
        ));
    }
    if req.contracted_rate <= 0.0 {
        return Err(AppError::BadRequest(
            "contracted_rate must be greater than 0".to_string(),
        ));
    }

    let created = repo::create_vendor_with_rate_card(
        &state.db,
        req.vendor_name.trim(),
        req.vendor_phone.trim(),
        req.vendor_language.trim(),
        req.sku.trim(),
        req.contracted_rate,
        req.lead_time_hours.max(1),
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "VENDOR_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("VENDOR_CREATED"),
            decision_summary: &format!(
                "Created vendor {} ({}) for SKU {} @ ₹{:.2}",
                created.vendor_name,
                created.vendor_id,
                req.sku.trim(),
                req.contracted_rate
            ),
            guard_passed: None,
            raw_json_payload: &json!(created).to_string(),
        },
    )
    .await;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn get_vendor_detail(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(vendor_id): Path<String>,
) -> Result<Json<VendorDetailResponse>, AppError> {
    let vendor = repo::get_vendor_by_id(&state.db, &vendor_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Vendor {vendor_id} not found")))?;
    let phone_history = repo::list_phone_history(&state.db, "VENDOR", &vendor_id).await?;
    Ok(Json(VendorDetailResponse {
        vendor,
        phone_history,
    }))
}

pub async fn update_vendor(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(vendor_id): Path<String>,
    Json(req): Json<UpdateVendorRequest>,
) -> Result<Json<VendorProfile>, AppError> {
    let before = repo::get_vendor_by_id(&state.db, &vendor_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Vendor {vendor_id} not found")))?;

    let updated = repo::update_vendor(
        &state.db,
        &vendor_id,
        req.vendor_name.as_deref().map(str::trim),
        req.vendor_phone.as_deref().map(str::trim),
        req.vendor_language.as_deref().map(str::trim),
    )
    .await?;

    if before.vendor_phone != updated.vendor_phone {
        repo::record_phone_change(
            &state.db,
            "VENDOR",
            &vendor_id,
            &before.vendor_phone,
            &updated.vendor_phone,
            &sup.id,
        )
        .await?;
    }

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "VENDOR_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("VENDOR_UPDATED"),
            decision_summary: &format!(
                "Updated vendor {} ({})",
                updated.vendor_name, updated.vendor_id
            ),
            guard_passed: None,
            raw_json_payload: &json!({ "before": before, "after": updated }).to_string(),
        },
    )
    .await;

    Ok(Json(updated))
}

pub async fn list_parts(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<PartCatalogItem>>, AppError> {
    let rows = repo::list_parts(&state.db).await?;
    Ok(Json(rows))
}

pub async fn create_part(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<CreatePartRequest>,
) -> Result<(StatusCode, Json<PartCatalogItem>), AppError> {
    if req.sku.trim().is_empty() || req.part_name.trim().is_empty() {
        return Err(AppError::BadRequest(
            "sku and part_name are required".to_string(),
        ));
    }

    let created = repo::upsert_part_with_rate_card(
        &state.db,
        req.sku.trim(),
        req.part_name.trim(),
        req.aliases_text.trim(),
        req.category.trim(),
        req.stock_qty,
        req.customer_mrp,
        req.contracted_rate,
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "CATALOG_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("PART_CREATED"),
            decision_summary: &format!(
                "Added/updated spare part {} ({})",
                created.part_name, created.sku
            ),
            guard_passed: None,
            raw_json_payload: &json!(created).to_string(),
        },
    )
    .await;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn list_purchase_orders(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<PurchaseOrder>>, AppError> {
    let rows = repo::list_purchase_orders(&state.db).await?;
    Ok(Json(rows))
}

fn mask_secret(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if t.len() <= 8 {
        return Some("••••••••".to_string());
    }
    Some(format!("{}••••{}", &t[..4], &t[t.len() - 4..]))
}

#[derive(Debug, Serialize)]
pub struct AiSettingsResponse {
    pub llm_base_url: String,
    pub llm_model: String,
    pub llm_api_key_configured: bool,
    pub llm_api_key_masked: Option<String>,
    pub sie_api_key_configured: bool,
    pub sie_api_key_masked: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAiSettingsRequest {
    pub llm_base_url: Option<String>,
    pub llm_model: Option<String>,
    pub llm_api_key: Option<String>,
    pub sie_api_key: Option<String>,
}

pub async fn get_ai_settings(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<AiSettingsResponse>, AppError> {
    let llm_cfg = state.llm.current_config().await;
    let sie_key = state.sie.current_api_key().await;

    Ok(Json(AiSettingsResponse {
        llm_base_url: llm_cfg.base_url,
        llm_model: llm_cfg.model,
        llm_api_key_configured: !llm_cfg.api_key.trim().is_empty(),
        llm_api_key_masked: mask_secret(&llm_cfg.api_key),
        sie_api_key_configured: !sie_key.trim().is_empty(),
        sie_api_key_masked: mask_secret(&sie_key),
    }))
}

pub async fn update_ai_settings(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<UpdateAiSettingsRequest>,
) -> Result<Json<AiSettingsResponse>, AppError> {
    if let Some(ref base) = req.llm_base_url {
        let t = base.trim();
        if !t.is_empty() && !t.starts_with("http://") && !t.starts_with("https://") {
            return Err(AppError::BadRequest(
                "llm_base_url must start with http:// or https://".into(),
            ));
        }
    }

    if let Some(ref u) = req.llm_base_url {
        if !u.trim().is_empty() {
            repo::upsert_system_setting(&state.db, "llm_base_url", u.trim().trim_end_matches('/')).await?;
        }
    }
    if let Some(ref m) = req.llm_model {
        if !m.trim().is_empty() {
            repo::upsert_system_setting(&state.db, "llm_model", m.trim()).await?;
        }
    }
    if let Some(ref k) = req.llm_api_key {
        if !k.trim().is_empty() {
            repo::upsert_system_setting(&state.db, "llm_api_key", k.trim()).await?;
        }
    }
    if let Some(ref sk) = req.sie_api_key {
        if !sk.trim().is_empty() {
            repo::upsert_system_setting(&state.db, "sie_api_key", sk.trim()).await?;
            state.sie.set_api_key(sk).await;
        }
    }

    let llm_cfg = state
        .llm
        .update_config(req.llm_base_url.clone(), req.llm_api_key.clone(), req.llm_model.clone())
        .await;
    let sie_key = state.sie.current_api_key().await;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "AI_SETTINGS",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("RUNTIME_AI_CONFIG_UPDATED"),
            decision_summary: &format!(
                "Updated AI model to {} ({})",
                llm_cfg.model, llm_cfg.base_url
            ),
            guard_passed: None,
            raw_json_payload: &json!({
                "llm_base_url": llm_cfg.base_url,
                "llm_model": llm_cfg.model,
                "llm_key_updated": req.llm_api_key.as_ref().map(|s| !s.trim().is_empty()).unwrap_or(false),
                "sie_key_updated": req.sie_api_key.as_ref().map(|s| !s.trim().is_empty()).unwrap_or(false),
            })
            .to_string(),
        },
    )
    .await;

    Ok(Json(AiSettingsResponse {
        llm_base_url: llm_cfg.base_url,
        llm_model: llm_cfg.model,
        llm_api_key_configured: !llm_cfg.api_key.trim().is_empty(),
        llm_api_key_masked: mask_secret(&llm_cfg.api_key),
        sie_api_key_configured: !sie_key.trim().is_empty(),
        sie_api_key_masked: mask_secret(&sie_key),
    }))
}

#[derive(Debug, Serialize)]
pub struct SettingsStatusResponse {
    pub bridge_configured: bool,
    pub bridge_reachable: bool,
    pub bridge_connected: bool,
    pub bridge_has_qr: bool,
    pub bridge_user_id: Option<String>,
    pub bridge_user_name: Option<String>,
    pub whatsapp_allowed_count: usize,
    pub whatsapp_allowed_numbers: Vec<String>,
    pub whatsapp_whitelist_mode: String,
    pub sie_configured: bool,
    pub llm_configured: bool,
    pub llm_model: String,
    pub fail_safe_prefix: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateWhatsappPolicyRequest {
    pub mode: String, // "open_except_failsafe" | "whitelist_locked"
    #[serde(default)]
    pub allowed_numbers: Vec<String>,
}

pub async fn get_settings_status(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<SettingsStatusResponse>, AppError> {
    let bridge_url = state.config.whatsapp_bridge_url.trim().trim_end_matches('/');
    let bridge_configured = !bridge_url.is_empty();
    let mut bridge_reachable = false;
    let mut bridge_connected = false;
    let mut bridge_has_qr = false;
    let mut bridge_user_id = None;
    let mut bridge_user_name = None;

    if bridge_configured {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(2))
            .build()
            .ok();
        if let Some(c) = client {
            let mut req = c.get(format!("{bridge_url}/status"));
            if !state.config.whatsapp_bridge_secret.is_empty() {
                req = req.header("X-Bridge-Secret", &state.config.whatsapp_bridge_secret);
            }
            if let Ok(resp) = req.send().await {
                if resp.status().is_success() {
                    bridge_reachable = true;
                    if let Ok(v) = resp.json::<serde_json::Value>().await {
                        bridge_connected = v.get("connected").and_then(|x| x.as_bool()).unwrap_or(false);
                        bridge_has_qr = v.get("has_qr").and_then(|x| x.as_bool()).unwrap_or(false);
                        bridge_user_id = v.get("user_id").and_then(|x| x.as_str()).map(str::to_string);
                        bridge_user_name = v.get("user_name").and_then(|x| x.as_str()).map(str::to_string);
                    }
                }
            }
        }
    }

    let allowed = state.whatsapp_allowed.read().await.clone();
    let mode = if allowed.is_empty() {
        "open_except_failsafe".to_string()
    } else if allowed.iter().any(|n| n == "*") {
        "wildcard".to_string()
    } else {
        "whitelist_locked".to_string()
    };

    let llm_cfg = state.llm.current_config().await;

    Ok(Json(SettingsStatusResponse {
        bridge_configured,
        bridge_reachable,
        bridge_connected,
        bridge_has_qr,
        bridge_user_id,
        bridge_user_name,
        whatsapp_allowed_count: allowed.len(),
        whatsapp_allowed_numbers: allowed,
        whatsapp_whitelist_mode: mode,
        sie_configured: state.sie.has_api_key().await,
        llm_configured: !llm_cfg.api_key.trim().is_empty(),
        llm_model: llm_cfg.model,
        fail_safe_prefix: "+9100000...".to_string(),
    }))
}

pub async fn update_whatsapp_policy(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<UpdateWhatsappPolicyRequest>,
) -> Result<Json<SettingsStatusResponse>, AppError> {
    let mode = req.mode.trim();
    if !matches!(mode, "open_except_failsafe" | "whitelist_locked") {
        return Err(AppError::BadRequest(
            "mode must be open_except_failsafe or whitelist_locked".into(),
        ));
    }

    let next_list: Vec<String> = if mode == "open_except_failsafe" {
        Vec::new()
    } else {
        let cleaned: Vec<String> = req
            .allowed_numbers
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if cleaned.is_empty() {
            return Err(AppError::BadRequest(
                "Provide at least one allowed phone number for whitelist_locked mode".into(),
            ));
        }
        cleaned
    };

    let csv = next_list.join(",");
    repo::upsert_system_setting(&state.db, "whatsapp_allowed_numbers", &csv).await?;
    *state.whatsapp_allowed.write().await = next_list.clone();

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "WHATSAPP_POLICY",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("OUTBOUND_POLICY_UPDATED"),
            decision_summary: &format!(
                "Supervisor set WhatsApp outbound policy to {} ({} allowed numbers)",
                mode,
                next_list.len()
            ),
            guard_passed: None,
            raw_json_payload: &json!({ "mode": mode, "allowed_numbers": next_list }).to_string(),
        },
    )
    .await;

    get_settings_status(sup, State(state)).await
}

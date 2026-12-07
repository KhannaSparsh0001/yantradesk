use axum::{
    extract::{Path, State},
    http::StatusCode,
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

pub async fn list_purchase_orders(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<PurchaseOrder>>, AppError> {
    let rows = repo::list_purchase_orders(&state.db).await?;
    Ok(Json(rows))
}

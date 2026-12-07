use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    auth::AuthSupervisor,
    db::{
        models::{AuditLog, PartCatalogItem, PurchaseOrder, QcReconciliation, Technician},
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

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
        models::{Asset, Customer, PhoneHistory},
        repo::{self, AuditEntry, NewAsset, NewCustomer, UpdateCustomer},
    },
    error::AppError,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateCustomerRequest {
    pub name: String,
    pub company_name: String,
    pub phone: String,
    #[serde(default = "default_lang")]
    pub preferred_language: String,
    pub site_address: String,
    #[serde(default)]
    pub credit_limit: f64,
}

fn default_lang() -> String {
    "en".to_string()
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustomerRequest {
    pub name: Option<String>,
    pub company_name: Option<String>,
    pub phone: Option<String>,
    pub preferred_language: Option<String>,
    pub site_address: Option<String>,
    pub credit_limit: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAssetRequest {
    pub serial_no: String,
    pub model_code: String,
    pub equipment_type: String,
    pub install_date: String,
    pub amc_contract_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDetailResponse {
    pub customer: Customer,
    pub assets: Vec<Asset>,
    pub phone_history: Vec<PhoneHistory>,
}

pub async fn list_customers(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<Customer>>, AppError> {
    let rows = repo::list_customers(&state.db).await?;
    Ok(Json(rows))
}

pub async fn create_customer(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<CreateCustomerRequest>,
) -> Result<(StatusCode, Json<Customer>), AppError> {
    if req.name.trim().is_empty() || req.phone.trim().is_empty() {
        return Err(AppError::BadRequest(
            "name and phone are required".to_string(),
        ));
    }

    let created = repo::create_customer(
        &state.db,
        NewCustomer {
            name: req.name.trim(),
            company_name: req.company_name.trim(),
            phone: req.phone.trim(),
            preferred_language: req.preferred_language.trim(),
            site_address: req.site_address.trim(),
            credit_limit: req.credit_limit,
        },
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "CUSTOMER_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("CUSTOMER_CREATED"),
            decision_summary: &format!(
                "Created customer {} ({})",
                created.company_name, created.id
            ),
            guard_passed: None,
            raw_json_payload: &json!(created).to_string(),
        },
    )
    .await;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn get_customer(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<CustomerDetailResponse>, AppError> {
    let customer = repo::get_customer_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Customer {id} not found")))?;
    let assets = repo::list_assets_by_customer(&state.db, &id).await?;
    let phone_history = repo::list_phone_history(&state.db, "CUSTOMER", &id).await?;
    Ok(Json(CustomerDetailResponse {
        customer,
        assets,
        phone_history,
    }))
}

pub async fn update_customer(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCustomerRequest>,
) -> Result<Json<Customer>, AppError> {
    let before = repo::get_customer_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Customer {id} not found")))?;

    let updated = repo::update_customer(
        &state.db,
        &id,
        UpdateCustomer {
            name: req.name.as_deref(),
            company_name: req.company_name.as_deref(),
            phone: req.phone.as_deref().map(str::trim),
            preferred_language: req.preferred_language.as_deref(),
            site_address: req.site_address.as_deref(),
            credit_limit: req.credit_limit,
        },
    )
    .await?;

    if before.phone != updated.phone {
        repo::record_phone_change(
            &state.db,
            "CUSTOMER",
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
            stage: "CUSTOMER_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("CUSTOMER_UPDATED"),
            decision_summary: &format!("Updated customer profile {}", updated.id),
            guard_passed: None,
            raw_json_payload: &json!({ "before": before, "after": updated }).to_string(),
        },
    )
    .await;

    Ok(Json(updated))
}

pub async fn create_asset(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(customer_id): Path<String>,
    Json(req): Json<CreateAssetRequest>,
) -> Result<(StatusCode, Json<Asset>), AppError> {
    repo::get_customer_by_id(&state.db, &customer_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Customer {customer_id} not found")))?;

    if req.serial_no.trim().is_empty() || req.model_code.trim().is_empty() {
        return Err(AppError::BadRequest(
            "serial_no and model_code are required".to_string(),
        ));
    }

    let asset = repo::create_asset(
        &state.db,
        NewAsset {
            customer_id: &customer_id,
            serial_no: req.serial_no.trim(),
            model_code: req.model_code.trim(),
            equipment_type: req.equipment_type.trim(),
            install_date: req.install_date.trim(),
            amc_contract_id: req.amc_contract_id.as_deref(),
        },
    )
    .await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "ASSET_PROFILE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("ASSET_CREATED"),
            decision_summary: &format!(
                "Attached asset {} ({}) to customer {}",
                asset.serial_no, asset.id, customer_id
            ),
            guard_passed: None,
            raw_json_payload: &json!(asset).to_string(),
        },
    )
    .await;

    Ok((StatusCode::CREATED, Json(asset)))
}

#[derive(Debug, Deserialize)]
pub struct LogPmRequest {
    pub summary: Option<String>,
}

pub async fn list_pm_watchlist(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<repo::PmWatchlistItem>>, AppError> {
    let items = repo::list_pm_watchlist(&state.db).await?;
    Ok(Json(items))
}

pub async fn log_asset_pm(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(asset_id): Path<String>,
    Json(req): Json<LogPmRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let asset = repo::get_asset_by_id(&state.db, &asset_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {asset_id} not found")))?;

    let summary = req
        .summary
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Scheduled Preventive Maintenance completed and logged by supervisor");

    repo::record_asset_pm(&state.db, &asset_id, summary).await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "PM_COMPLIANCE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("PREVENTIVE_MAINTENANCE_LOGGED"),
            decision_summary: &format!(
                "Logged Preventive Maintenance for {} ({}): {}",
                asset.serial_no, asset.id, summary
            ),
            guard_passed: None,
            raw_json_payload: &json!({ "asset_id": asset.id, "serial_no": asset.serial_no, "summary": summary }).to_string(),
        },
    )
    .await;

    Ok(Json(json!({ "ok": true, "asset_id": asset.id })))
}

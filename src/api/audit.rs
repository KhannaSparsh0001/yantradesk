use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    auth::AuthSupervisor,
    db::{
        models::{AuditLog, PartCatalogItem, PurchaseOrder, QcReconciliation, Technician},
        repo,
    },
    error::AppError,
    AppState,
};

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

pub async fn list_parts(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<PartCatalogItem>>, AppError> {
    let rows = repo::list_parts(&state.db).await?;
    Ok(Json(rows))
}

pub async fn list_purchase_orders(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<PurchaseOrder>>, AppError> {
    let rows = repo::list_purchase_orders(&state.db).await?;
    Ok(Json(rows))
}

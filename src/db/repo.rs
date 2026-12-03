use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    db::models::{
        AmcClause, AmcContract, Asset, AuditLog, Customer, PartCatalogItem, ServiceHistory,
        ServiceTicket, Supervisor, Technician, VendorRateCard,
    },
    error::AppError,
};

#[derive(Debug, Clone)]
pub struct AuditEntry<'a> {
    pub ticket_id: Option<&'a str>,
    pub actor_id: Option<&'a str>,
    pub stage: &'a str,
    pub sie_model_used: Option<&'a str>,
    pub confidence_score: Option<f64>,
    pub rule_evaluated: Option<&'a str>,
    pub decision_summary: &'a str,
    pub guard_passed: Option<bool>,
    pub raw_json_payload: &'a str,
}

pub async fn append_audit_log(pool: &SqlitePool, entry: AuditEntry<'_>) -> Result<String, AppError> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let guard_int = entry.guard_passed.map(|b| if b { 1 } else { 0 });

    sqlx::query(
        r#"
        INSERT INTO audit_logs (
            id, ticket_id, actor_id, timestamp, stage, sie_model_used,
            confidence_score, rule_evaluated, decision_summary, guard_passed, raw_json_payload
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(entry.ticket_id)
    .bind(entry.actor_id)
    .bind(&now)
    .bind(entry.stage)
    .bind(entry.sie_model_used)
    .bind(entry.confidence_score)
    .bind(entry.rule_evaluated)
    .bind(entry.decision_summary)
    .bind(guard_int)
    .bind(entry.raw_json_payload)
    .execute(pool)
    .await?;

    Ok(id)
}

pub async fn find_supervisor_by_email(
    pool: &SqlitePool,
    email: &str,
) -> Result<Option<Supervisor>, AppError> {
    let row = sqlx::query_as::<_, Supervisor>("SELECT * FROM supervisors WHERE email = ?")
        .bind(email)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn find_customer_by_phone(
    pool: &SqlitePool,
    phone: &str,
) -> Result<Option<Customer>, AppError> {
    let row = sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE phone = ?")
        .bind(phone)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn find_technician_by_phone(
    pool: &SqlitePool,
    phone: &str,
) -> Result<Option<Technician>, AppError> {
    let row = sqlx::query_as::<_, Technician>("SELECT * FROM technicians WHERE phone = ?")
        .bind(phone)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn list_customers(pool: &SqlitePool) -> Result<Vec<Customer>, AppError> {
    let rows = sqlx::query_as::<_, Customer>("SELECT * FROM customers ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub async fn get_customer_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<Customer>, AppError> {
    let row = sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn list_assets_by_customer(
    pool: &SqlitePool,
    customer_id: &str,
) -> Result<Vec<Asset>, AppError> {
    let rows = sqlx::query_as::<_, Asset>(
        "SELECT * FROM assets WHERE customer_id = ? ORDER BY created_at DESC",
    )
    .bind(customer_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_asset_by_serial(
    pool: &SqlitePool,
    serial_no: &str,
) -> Result<Option<Asset>, AppError> {
    let row = sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE serial_no = ?")
        .bind(serial_no)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn get_amc_contract(
    pool: &SqlitePool,
    contract_id: &str,
) -> Result<Option<AmcContract>, AppError> {
    let row = sqlx::query_as::<_, AmcContract>("SELECT * FROM amc_contracts WHERE id = ?")
        .bind(contract_id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn list_amc_clauses(
    pool: &SqlitePool,
    contract_id: &str,
) -> Result<Vec<AmcClause>, AppError> {
    let rows =
        sqlx::query_as::<_, AmcClause>("SELECT * FROM amc_clauses WHERE amc_contract_id = ?")
            .bind(contract_id)
            .fetch_all(pool)
            .await?;
    Ok(rows)
}

pub async fn list_service_history(
    pool: &SqlitePool,
    asset_id: &str,
) -> Result<Vec<ServiceHistory>, AppError> {
    let rows = sqlx::query_as::<_, ServiceHistory>(
        "SELECT * FROM service_history WHERE asset_id = ? ORDER BY completed_at DESC",
    )
    .bind(asset_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_parts(pool: &SqlitePool) -> Result<Vec<PartCatalogItem>, AppError> {
    let rows = sqlx::query_as::<_, PartCatalogItem>("SELECT * FROM parts_catalog ORDER BY sku")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub async fn list_rate_cards_for_sku(
    pool: &SqlitePool,
    sku: &str,
) -> Result<Vec<VendorRateCard>, AppError> {
    let rows = sqlx::query_as::<_, VendorRateCard>(
        "SELECT * FROM vendor_rate_cards WHERE sku = ? ORDER BY contracted_rate ASC",
    )
    .bind(sku)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_technicians(pool: &SqlitePool) -> Result<Vec<Technician>, AppError> {
    let rows = sqlx::query_as::<_, Technician>("SELECT * FROM technicians ORDER BY name")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub async fn list_tickets(pool: &SqlitePool) -> Result<Vec<ServiceTicket>, AppError> {
    let rows =
        sqlx::query_as::<_, ServiceTicket>("SELECT * FROM service_tickets ORDER BY created_at DESC")
            .fetch_all(pool)
            .await?;
    Ok(rows)
}

pub async fn list_audit_logs_for_ticket(
    pool: &SqlitePool,
    ticket_id: &str,
) -> Result<Vec<AuditLog>, AppError> {
    let rows = sqlx::query_as::<_, AuditLog>(
        "SELECT * FROM audit_logs WHERE ticket_id = ? ORDER BY timestamp ASC",
    )
    .bind(ticket_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_recent_audit_feed(
    pool: &SqlitePool,
    limit: i64,
) -> Result<Vec<AuditLog>, AppError> {
    let rows = sqlx::query_as::<_, AuditLog>(
        "SELECT * FROM audit_logs ORDER BY timestamp DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

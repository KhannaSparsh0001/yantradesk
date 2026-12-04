use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    db::models::{
        AmcClause, AmcContract, Asset, AuditLog, Customer, EquipmentManual, PartCatalogItem,
        ServiceHistory, ServiceTicket, Supervisor, Technician, VendorRateCard,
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

#[derive(Debug, Clone)]
pub struct NewCustomer<'a> {
    pub name: &'a str,
    pub company_name: &'a str,
    pub phone: &'a str,
    pub preferred_language: &'a str,
    pub site_address: &'a str,
    pub credit_limit: f64,
}

pub async fn create_customer(
    pool: &SqlitePool,
    input: NewCustomer<'_>,
) -> Result<Customer, AppError> {
    let id = format!("cust-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO customers (
            id, name, company_name, phone, preferred_language,
            site_address, credit_limit, outstanding_balance, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, 0.0, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(input.name)
    .bind(input.company_name)
    .bind(input.phone)
    .bind(input.preferred_language)
    .bind(input.site_address)
    .bind(input.credit_limit)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    get_customer_by_id(pool, &id)
        .await?
        .ok_or_else(|| AppError::Internal("Created customer missing".into()))
}

#[derive(Debug, Clone)]
pub struct UpdateCustomer<'a> {
    pub name: Option<&'a str>,
    pub company_name: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub preferred_language: Option<&'a str>,
    pub site_address: Option<&'a str>,
    pub credit_limit: Option<f64>,
}

pub async fn update_customer(
    pool: &SqlitePool,
    id: &str,
    patch: UpdateCustomer<'_>,
) -> Result<Customer, AppError> {
    let existing = get_customer_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Customer {id} not found")))?;

    let now = Utc::now().to_rfc3339();
    let name = patch.name.unwrap_or(&existing.name);
    let company_name = patch.company_name.unwrap_or(&existing.company_name);
    let phone = patch.phone.unwrap_or(&existing.phone);
    let preferred_language = patch
        .preferred_language
        .unwrap_or(&existing.preferred_language);
    let site_address = patch.site_address.unwrap_or(&existing.site_address);
    let credit_limit = patch.credit_limit.unwrap_or(existing.credit_limit);

    sqlx::query(
        r#"
        UPDATE customers
        SET name = ?, company_name = ?, phone = ?, preferred_language = ?,
            site_address = ?, credit_limit = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(name)
    .bind(company_name)
    .bind(phone)
    .bind(preferred_language)
    .bind(site_address)
    .bind(credit_limit)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    get_customer_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("Updated customer missing".into()))
}

#[derive(Debug, Clone)]
pub struct NewAsset<'a> {
    pub customer_id: &'a str,
    pub serial_no: &'a str,
    pub model_code: &'a str,
    pub equipment_type: &'a str,
    pub install_date: &'a str,
    pub amc_contract_id: Option<&'a str>,
}

pub async fn create_asset(pool: &SqlitePool, input: NewAsset<'_>) -> Result<Asset, AppError> {
    let id = format!("ast-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO assets (
            id, customer_id, serial_no, model_code, equipment_type,
            install_date, amc_contract_id, created_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(input.customer_id)
    .bind(input.serial_no)
    .bind(input.model_code)
    .bind(input.equipment_type)
    .bind(input.install_date)
    .bind(input.amc_contract_id)
    .bind(&now)
    .execute(pool)
    .await?;

    let asset = sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE id = ?")
        .bind(&id)
        .fetch_one(pool)
        .await?;
    Ok(asset)
}

pub async fn list_amc_contracts(pool: &SqlitePool) -> Result<Vec<AmcContract>, AppError> {
    let rows =
        sqlx::query_as::<_, AmcContract>("SELECT * FROM amc_contracts ORDER BY created_at DESC")
            .fetch_all(pool)
            .await?;
    Ok(rows)
}

pub async fn insert_amc_clause(
    pool: &SqlitePool,
    amc_contract_id: &str,
    clause_type: &str,
    description: &str,
    embedding_json: Option<&str>,
) -> Result<AmcClause, AppError> {
    let id = format!("cl-{}", &Uuid::new_v4().to_string()[..8]);
    sqlx::query(
        "INSERT INTO amc_clauses (id, amc_contract_id, clause_type, description, embedding_json) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(amc_contract_id)
    .bind(clause_type)
    .bind(description)
    .bind(embedding_json)
    .execute(pool)
    .await?;

    Ok(AmcClause {
        id,
        amc_contract_id: amc_contract_id.to_string(),
        clause_type: clause_type.to_string(),
        description: description.to_string(),
        embedding_json: embedding_json.map(|s| s.to_string()),
    })
}

pub async fn insert_equipment_manual(
    pool: &SqlitePool,
    model_code: &str,
    section_title: &str,
    content_md: &str,
    embedding_json: Option<&str>,
) -> Result<EquipmentManual, AppError> {
    let id = format!("man-{}", &Uuid::new_v4().to_string()[..8]);
    sqlx::query(
        "INSERT INTO equipment_manuals (id, model_code, section_title, content_md, embedding_json) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(model_code)
    .bind(section_title)
    .bind(content_md)
    .bind(embedding_json)
    .execute(pool)
    .await?;

    Ok(EquipmentManual {
        id,
        model_code: model_code.to_string(),
        section_title: section_title.to_string(),
        content_md: content_md.to_string(),
        embedding_json: embedding_json.map(|s| s.to_string()),
    })
}

pub async fn list_manuals_by_model(
    pool: &SqlitePool,
    model_code: &str,
) -> Result<Vec<EquipmentManual>, AppError> {
    let rows = sqlx::query_as::<_, EquipmentManual>(
        "SELECT * FROM equipment_manuals WHERE model_code = ?",
    )
    .bind(model_code)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

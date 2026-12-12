use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    db::models::{
        AmcClause, AmcContract, Asset, AuditLog, Customer, EquipmentManual, PartCatalogItem,
        PhoneHistory, PurchaseOrder, QcReconciliation, ServiceHistory, ServiceTicket, Supervisor,
        Technician, VendorProfile, VendorRateCard, WhatsAppMessage,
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

pub async fn find_supervisor_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<Supervisor>, AppError> {
    let row = sqlx::query_as::<_, Supervisor>("SELECT * FROM supervisors WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn update_supervisor_password(
    pool: &SqlitePool,
    id: &str,
    password_hash: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE supervisors SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn find_customer_by_phone(
    pool: &SqlitePool,
    phone: &str,
) -> Result<Option<Customer>, AppError> {
    let row = sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE phone = ?")
        .bind(phone)
        .fetch_optional(pool)
        .await?;
    if row.is_some() {
        return Ok(row);
    }

    // Older customer records can contain spaces, parentheses, or a missing +.
    let mut matches = list_customers(pool).await?.into_iter().filter(|customer| {
        customer.phone.chars().all(|ch| {
            ch.is_ascii_digit() || ch.is_ascii_whitespace() || "+()-.".contains(ch)
        }) && crate::whatsapp::inbound::normalize_phone(&customer.phone) == phone
    });
    let customer = matches.next();
    Ok(customer.filter(|_| matches.next().is_none()))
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

pub async fn find_customer_status_ticket(
    pool: &SqlitePool,
    customer_id: &str,
    ticket_id: Option<&str>,
) -> Result<Option<ServiceTicket>, AppError> {
    let ticket = sqlx::query_as::<_, ServiceTicket>(
        "SELECT * FROM service_tickets
         WHERE customer_id = ? AND (? IS NULL OR id = ?)
         ORDER BY (status IN ('CLOSED', 'REJECTED')), created_at DESC, id DESC LIMIT 1",
    )
    .bind(customer_id)
    .bind(ticket_id)
    .bind(ticket_id)
    .fetch_optional(pool)
    .await?;
    Ok(ticket)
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

pub async fn create_amc_contract(
    pool: &SqlitePool,
    contract_no: &str,
    customer_id: &str,
    start_date: &str,
    end_date: &str,
    sla_response_hours: i64,
    sla_penalty_per_hr: f64,
    pm_interval_days: i64,
    raw_pdf_path: &str,
) -> Result<AmcContract, AppError> {
    let id = format!("amc-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO amc_contracts (
            id, contract_no, customer_id, start_date, end_date,
            sla_response_hours, sla_penalty_per_hr, pm_interval_days, raw_pdf_path, created_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(contract_no)
    .bind(customer_id)
    .bind(start_date)
    .bind(end_date)
    .bind(sla_response_hours)
    .bind(sla_penalty_per_hr)
    .bind(pm_interval_days)
    .bind(raw_pdf_path)
    .bind(&now)
    .execute(pool)
    .await?;

    get_amc_contract(pool, &id)
        .await?
        .ok_or_else(|| AppError::Internal("Created AMC contract missing".into()))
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

pub async fn find_vendor_by_phone(
    pool: &SqlitePool,
    phone: &str,
) -> Result<Option<VendorRateCard>, AppError> {
    let row = sqlx::query_as::<_, VendorRateCard>(
        "SELECT * FROM vendor_rate_cards WHERE vendor_phone = ? LIMIT 1",
    )
    .bind(phone)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn create_service_ticket(
    pool: &SqlitePool,
    customer_id: &str,
    asset_id: Option<&str>,
    status: &str,
    severity: &str,
    warranty_decision: Option<&str>,
    fault_summary: Option<&str>,
    approved_parts_json: &str,
    cost_split_json: &str,
    assigned_tech_id: Option<&str>,
) -> Result<ServiceTicket, AppError> {
    let id = format!("tkt-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    let mut transaction = pool.begin().await?;

    // Take the SQLite write lock before deciding whether to insert a ticket.
    let pending = sqlx::query_as::<_, ServiceTicket>(
        "UPDATE service_tickets
         SET asset_id = ?, status = ?, severity = ?, warranty_decision = ?,
             fault_summary = CASE WHEN ? IS NULL THEN COALESCE(fault_summary, ?)
                                  WHEN NULLIF(fault_summary, '') IS NULL THEN ?
                                  WHEN NULLIF(?, '') IS NULL THEN fault_summary
                                  ELSE fault_summary || char(10) || ? END,
             approved_parts_json = ?, cost_split_json = ?, assigned_tech_id = ?, updated_at = ?
         WHERE id = (
             SELECT id FROM service_tickets
             WHERE customer_id = ? AND status = 'NEEDS_CLARIFICATION' AND asset_id IS NULL
             ORDER BY created_at DESC, id DESC LIMIT 1
         )
         RETURNING *",
    )
    .bind(asset_id)
    .bind(status)
    .bind(severity)
    .bind(warranty_decision)
    .bind(asset_id)
    .bind(fault_summary)
    .bind(fault_summary)
    .bind(fault_summary)
    .bind(fault_summary)
    .bind(approved_parts_json)
    .bind(cost_split_json)
    .bind(assigned_tech_id)
    .bind(&now)
    .bind(customer_id)
    .fetch_optional(&mut *transaction)
    .await?;

    if let Some(ticket) = pending {
        transaction.commit().await?;
        return Ok(ticket);
    }

    sqlx::query(
        r#"
        INSERT INTO service_tickets (
            id, customer_id, asset_id, status, severity, warranty_decision,
            fault_summary, approved_parts_json, cost_split_json,
            assigned_tech_id, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(customer_id)
    .bind(asset_id)
    .bind(status)
    .bind(severity)
    .bind(warranty_decision)
    .bind(fault_summary)
    .bind(approved_parts_json)
    .bind(cost_split_json)
    .bind(assigned_tech_id)
    .bind(&now)
    .bind(&now)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;
    get_ticket_by_id(pool, &id)
        .await?
        .ok_or_else(|| AppError::Internal("Created ticket missing".into()))
}

pub async fn get_ticket_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<ServiceTicket>, AppError> {
    let row = sqlx::query_as::<_, ServiceTicket>("SELECT * FROM service_tickets WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn update_ticket_approval(
    pool: &SqlitePool,
    ticket_id: &str,
    new_status: &str,
    supervisor_id: &str,
) -> Result<ServiceTicket, AppError> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE service_tickets SET status = ?, human_approval_id = ?, updated_at = ? WHERE id = ?",
    )
    .bind(new_status)
    .bind(supervisor_id)
    .bind(&now)
    .bind(ticket_id)
    .execute(pool)
    .await?;

    get_ticket_by_id(pool, ticket_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Ticket {ticket_id} not found")))
}

pub async fn update_ticket_status(
    pool: &SqlitePool,
    ticket_id: &str,
    new_status: &str,
) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE service_tickets SET status = ?, updated_at = ? WHERE id = ?")
        .bind(new_status)
        .bind(&now)
        .bind(ticket_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn find_latest_ticket_for_tech(
    pool: &SqlitePool,
    tech_id: &str,
) -> Result<Option<ServiceTicket>, AppError> {
    let row = sqlx::query_as::<_, ServiceTicket>(
        "SELECT * FROM service_tickets WHERE assigned_tech_id = ? AND status IN ('DISPATCHED', 'QC_PENDING') ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(tech_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn find_latest_ticket_awaiting_vendor_qc(
    pool: &SqlitePool,
) -> Result<Option<ServiceTicket>, AppError> {
    let row = sqlx::query_as::<_, ServiceTicket>(
        "SELECT * FROM service_tickets WHERE status IN ('QC_PENDING', 'DISPATCHED') ORDER BY updated_at DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn create_purchase_order(
    pool: &SqlitePool,
    ticket_id: &str,
    vendor_id: &str,
    items_json: &str,
    total_amount: f64,
    status: &str,
) -> Result<PurchaseOrder, AppError> {
    let id = format!("po-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO purchase_orders (id, ticket_id, vendor_id, items_json, total_amount, status, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(ticket_id)
    .bind(vendor_id)
    .bind(items_json)
    .bind(total_amount)
    .bind(status)
    .bind(&now)
    .execute(pool)
    .await?;

    let po = sqlx::query_as::<_, PurchaseOrder>("SELECT * FROM purchase_orders WHERE id = ?")
        .bind(&id)
        .fetch_one(pool)
        .await?;
    Ok(po)
}

pub async fn list_purchase_orders(pool: &SqlitePool) -> Result<Vec<PurchaseOrder>, AppError> {
    let rows = sqlx::query_as::<_, PurchaseOrder>(
        "SELECT * FROM purchase_orders ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_qc_by_ticket(
    pool: &SqlitePool,
    ticket_id: &str,
) -> Result<Option<QcReconciliation>, AppError> {
    let row = sqlx::query_as::<_, QcReconciliation>(
        "SELECT * FROM qc_reconciliations WHERE ticket_id = ? LIMIT 1",
    )
    .bind(ticket_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn upsert_qc_reconciliation(
    pool: &SqlitePool,
    ticket_id: &str,
    tech_consumed_parts_json: &str,
    old_part_photo_path: Option<&str>,
    vendor_invoice_no: Option<&str>,
    vendor_billed_parts_json: &str,
    qc_status: &str,
    discrepancy_amount: f64,
    payment_hold_reason: Option<&str>,
) -> Result<QcReconciliation, AppError> {
    let now = Utc::now().to_rfc3339();
    if let Some(existing) = get_qc_by_ticket(pool, ticket_id).await? {
        sqlx::query(
            r#"
            UPDATE qc_reconciliations
            SET tech_consumed_parts_json = ?, old_part_photo_path = COALESCE(?, old_part_photo_path),
                vendor_invoice_no = COALESCE(?, vendor_invoice_no),
                vendor_billed_parts_json = ?, qc_status = ?, discrepancy_amount = ?,
                payment_hold_reason = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(tech_consumed_parts_json)
        .bind(old_part_photo_path)
        .bind(vendor_invoice_no)
        .bind(vendor_billed_parts_json)
        .bind(qc_status)
        .bind(discrepancy_amount)
        .bind(payment_hold_reason)
        .bind(&now)
        .bind(&existing.id)
        .execute(pool)
        .await?;

        return get_qc_by_ticket(pool, ticket_id)
            .await?
            .ok_or_else(|| AppError::Internal("Updated QC missing".into()));
    }

    let id = format!("qc-{}", &Uuid::new_v4().to_string()[..8]);
    sqlx::query(
        r#"
        INSERT INTO qc_reconciliations (
            id, ticket_id, tech_consumed_parts_json, old_part_photo_path,
            vendor_invoice_no, vendor_billed_parts_json, qc_status,
            discrepancy_amount, payment_hold_reason, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(ticket_id)
    .bind(tech_consumed_parts_json)
    .bind(old_part_photo_path)
    .bind(vendor_invoice_no)
    .bind(vendor_billed_parts_json)
    .bind(qc_status)
    .bind(discrepancy_amount)
    .bind(payment_hold_reason)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    get_qc_by_ticket(pool, ticket_id)
        .await?
        .ok_or_else(|| AppError::Internal("Created QC missing".into()))
}

pub async fn list_qc_disputes(pool: &SqlitePool) -> Result<Vec<QcReconciliation>, AppError> {
    let rows = sqlx::query_as::<_, QcReconciliation>(
        "SELECT * FROM qc_reconciliations WHERE qc_status != 'PASSED' ORDER BY updated_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn invoice_exists(pool: &SqlitePool, invoice_no: &str) -> Result<bool, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM qc_reconciliations WHERE vendor_invoice_no = ?",
    )
    .bind(invoice_no)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

pub async fn wamid_exists(pool: &SqlitePool, wamid: &str) -> Result<bool, AppError> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM whatsapp_messages WHERE wamid = ?")
        .bind(wamid)
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

pub async fn attach_inbound_message_to_ticket(
    pool: &SqlitePool,
    wamid: &str,
    ticket_id: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE whatsapp_messages SET ticket_id = ? WHERE wamid = ? AND direction = 'INBOUND' AND ticket_id IS NULL")
        .bind(ticket_id)
        .bind(wamid)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_whatsapp_message(
    pool: &SqlitePool,
    wamid: &str,
    ticket_id: Option<&str>,
    sender_role: &str,
    sender_phone: &str,
    direction: &str,
    media_type: Option<&str>,
    media_path: Option<&str>,
    media_sha256: Option<&str>,
    raw_text: Option<&str>,
    translated_text: Option<&str>,
    guard_status: Option<&str>,
) -> Result<WhatsAppMessage, AppError> {
    let id = format!("msg-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"
        INSERT INTO whatsapp_messages (
            id, wamid, ticket_id, sender_role, sender_phone, direction,
            media_type, media_path, media_sha256, raw_text, translated_text,
            guard_status, timestamp
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(wamid)
    .bind(ticket_id)
    .bind(sender_role)
    .bind(sender_phone)
    .bind(direction)
    .bind(media_type)
    .bind(media_path)
    .bind(media_sha256)
    .bind(raw_text)
    .bind(translated_text)
    .bind(guard_status)
    .bind(&now)
    .execute(pool)
    .await?;

    let msg = sqlx::query_as::<_, WhatsAppMessage>("SELECT * FROM whatsapp_messages WHERE id = ?")
        .bind(&id)
        .fetch_one(pool)
        .await?;
    Ok(msg)
}

pub async fn list_messages_for_ticket(
    pool: &SqlitePool,
    ticket_id: &str,
) -> Result<Vec<WhatsAppMessage>, AppError> {
    let rows = sqlx::query_as::<_, WhatsAppMessage>(
        "SELECT * FROM whatsapp_messages WHERE ticket_id = ? ORDER BY timestamp ASC",
    )
    .bind(ticket_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn record_ticket_closure(
    pool: &SqlitePool,
    asset_id: &str,
    ticket_id: &str,
    fault_summary: &str,
    parts_consumed_json: &str,
    parts_skus_qty: &[(&str, i64)],
    technician_id: Option<&str>,
) -> Result<(), AppError> {
    let id = format!("hist-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO service_history (
            id, asset_id, ticket_id, service_type, fault_summary,
            parts_replaced_json, technician_id, completed_at
        )
        VALUES (?, ?, ?, 'BREAKDOWN', ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(asset_id)
    .bind(ticket_id)
    .bind(fault_summary)
    .bind(parts_consumed_json)
    .bind(technician_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    for (sku, qty) in parts_skus_qty {
        sqlx::query(
            "UPDATE parts_catalog SET stock_qty = MAX(0, stock_qty - ?) WHERE sku = ?",
        )
        .bind(qty)
        .bind(sku)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

pub async fn upsert_part_with_rate_card(
    pool: &SqlitePool,
    sku: &str,
    part_name: &str,
    aliases_text: &str,
    category: &str,
    stock_qty: i64,
    customer_mrp: f64,
    contracted_rate: Option<f64>,
) -> Result<PartCatalogItem, AppError> {
    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO parts_catalog (sku, part_name, aliases_text, category, stock_qty, customer_mrp)
        VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(sku) DO UPDATE SET
            part_name = excluded.part_name,
            aliases_text = excluded.aliases_text,
            category = excluded.category,
            stock_qty = excluded.stock_qty,
            customer_mrp = excluded.customer_mrp
        "#,
    )
    .bind(sku)
    .bind(part_name)
    .bind(aliases_text)
    .bind(category)
    .bind(stock_qty)
    .bind(customer_mrp)
    .execute(&mut *tx)
    .await?;

    if let Some(rate) = contracted_rate {
        let rc_id = format!("rc-{}", &Uuid::new_v4().to_string()[..8]);
        sqlx::query(
            r#"
            INSERT INTO vendor_rate_cards (
                id, vendor_id, vendor_name, vendor_phone, vendor_language, sku, contracted_rate, lead_time_hours
            )
            VALUES (?, 'vend-001', 'Mahalaxmi Industrial Spares', '+919840011101', 'hi', ?, ?, 4)
            "#,
        )
        .bind(&rc_id)
        .bind(sku)
        .bind(rate)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let item = sqlx::query_as::<_, PartCatalogItem>("SELECT * FROM parts_catalog WHERE sku = ?")
        .bind(sku)
        .fetch_one(pool)
        .await?;
    Ok(item)
}

pub async fn create_technician(
    pool: &SqlitePool,
    name: &str,
    phone: &str,
    preferred_language: &str,
    skills_json: &str,
    zone: &str,
) -> Result<Technician, AppError> {
    let id = format!("tech-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO technicians (
            id, name, phone, preferred_language, skills_json, zone, active_slots_json, created_at
        )
        VALUES (?, ?, ?, ?, ?, ?, '[]', ?)
        "#,
    )
    .bind(&id)
    .bind(name)
    .bind(phone)
    .bind(preferred_language)
    .bind(skills_json)
    .bind(zone)
    .bind(&now)
    .execute(pool)
    .await?;

    let tech = sqlx::query_as::<_, Technician>("SELECT * FROM technicians WHERE id = ?")
        .bind(&id)
        .fetch_one(pool)
        .await?;
    Ok(tech)
}

pub async fn record_phone_change(
    pool: &SqlitePool,
    entity_type: &str,
    entity_id: &str,
    old_phone: &str,
    new_phone: &str,
    changed_by: &str,
) -> Result<(), AppError> {
    if old_phone == new_phone {
        return Ok(());
    }
    let id = format!("ph-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"
        INSERT INTO phone_history (id, entity_type, entity_id, old_phone, new_phone, changed_by, changed_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(old_phone)
    .bind(new_phone)
    .bind(changed_by)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_phone_history(
    pool: &SqlitePool,
    entity_type: &str,
    entity_id: &str,
) -> Result<Vec<PhoneHistory>, AppError> {
    let rows = sqlx::query_as::<_, PhoneHistory>(
        "SELECT * FROM phone_history WHERE entity_type = ? AND entity_id = ? ORDER BY changed_at DESC",
    )
    .bind(entity_type)
    .bind(entity_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_technician_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<Technician>, AppError> {
    let row = sqlx::query_as::<_, Technician>("SELECT * FROM technicians WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn update_technician(
    pool: &SqlitePool,
    id: &str,
    name: Option<&str>,
    phone: Option<&str>,
    preferred_language: Option<&str>,
    zone: Option<&str>,
    skills_json: Option<&str>,
) -> Result<Technician, AppError> {
    let existing = get_technician_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Technician {id} not found")))?;

    sqlx::query(
        r#"
        UPDATE technicians
        SET name = ?, phone = ?, preferred_language = ?, zone = ?, skills_json = ?
        WHERE id = ?
        "#,
    )
    .bind(name.unwrap_or(&existing.name))
    .bind(phone.unwrap_or(&existing.phone))
    .bind(preferred_language.unwrap_or(&existing.preferred_language))
    .bind(zone.unwrap_or(&existing.zone))
    .bind(skills_json.unwrap_or(&existing.skills_json))
    .bind(id)
    .execute(pool)
    .await?;

    get_technician_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("Updated technician missing".into()))
}

pub async fn list_vendors(pool: &SqlitePool) -> Result<Vec<VendorProfile>, AppError> {
    let rows = sqlx::query_as::<_, VendorProfile>(
        r#"
        SELECT vendor_id, MAX(vendor_name) AS vendor_name, MAX(vendor_phone) AS vendor_phone,
               MAX(vendor_language) AS vendor_language, COUNT(*) AS sku_count
        FROM vendor_rate_cards
        GROUP BY vendor_id
        ORDER BY vendor_name
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_vendor_by_id(
    pool: &SqlitePool,
    vendor_id: &str,
) -> Result<Option<VendorProfile>, AppError> {
    let row = sqlx::query_as::<_, VendorProfile>(
        r#"
        SELECT vendor_id, MAX(vendor_name) AS vendor_name, MAX(vendor_phone) AS vendor_phone,
               MAX(vendor_language) AS vendor_language, COUNT(*) AS sku_count
        FROM vendor_rate_cards
        WHERE vendor_id = ?
        GROUP BY vendor_id
        "#,
    )
    .bind(vendor_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn update_vendor(
    pool: &SqlitePool,
    vendor_id: &str,
    vendor_name: Option<&str>,
    vendor_phone: Option<&str>,
    vendor_language: Option<&str>,
) -> Result<VendorProfile, AppError> {
    let existing = get_vendor_by_id(pool, vendor_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Vendor {vendor_id} not found")))?;

    sqlx::query(
        r#"
        UPDATE vendor_rate_cards
        SET vendor_name = ?, vendor_phone = ?, vendor_language = ?
        WHERE vendor_id = ?
        "#,
    )
    .bind(vendor_name.unwrap_or(&existing.vendor_name))
    .bind(vendor_phone.unwrap_or(&existing.vendor_phone))
    .bind(vendor_language.unwrap_or(&existing.vendor_language))
    .bind(vendor_id)
    .execute(pool)
    .await?;

    get_vendor_by_id(pool, vendor_id)
        .await?
        .ok_or_else(|| AppError::Internal("Updated vendor missing".into()))
}

pub async fn create_vendor_with_rate_card(
    pool: &SqlitePool,
    vendor_name: &str,
    vendor_phone: &str,
    vendor_language: &str,
    sku: &str,
    contracted_rate: f64,
    lead_time_hours: i64,
) -> Result<VendorProfile, AppError> {
    let sku_exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM parts_catalog WHERE sku = ?")
        .bind(sku)
        .fetch_one(pool)
        .await?;
    if sku_exists == 0 {
        return Err(AppError::BadRequest(format!(
            "Part SKU '{sku}' does not exist in parts_catalog"
        )));
    }

    let vendor_id = format!("vend-{}", &Uuid::new_v4().to_string()[..8]);
    let rate_card_id = format!("rc-{}", &Uuid::new_v4().to_string()[..8]);

    sqlx::query(
        r#"
        INSERT INTO vendor_rate_cards (id, vendor_id, vendor_name, vendor_phone, vendor_language, sku, contracted_rate, lead_time_hours)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&rate_card_id)
    .bind(&vendor_id)
    .bind(vendor_name)
    .bind(vendor_phone)
    .bind(vendor_language)
    .bind(sku)
    .bind(contracted_rate)
    .bind(lead_time_hours)
    .execute(pool)
    .await?;

    get_vendor_by_id(pool, &vendor_id)
        .await?
        .ok_or_else(|| AppError::Internal("Created vendor missing".into()))
}

pub async fn get_system_setting(
    pool: &SqlitePool,
    key: &str,
) -> Result<Option<String>, AppError> {
    let val = sqlx::query_scalar::<_, String>("SELECT value FROM system_settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(val)
}

pub async fn upsert_system_setting(
    pool: &SqlitePool,
    key: &str,
    value: &str,
) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"
        INSERT INTO system_settings (key, value, updated_at)
        VALUES (?, ?, ?)
        ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
        "#,
    )
    .bind(key)
    .bind(value)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PmWatchlistItem {
    pub asset_id: String,
    pub serial_no: String,
    pub model_code: String,
    pub equipment_type: String,
    pub customer_id: String,
    pub company_name: String,
    pub contract_no: Option<String>,
    pub pm_interval_days: i64,
    pub last_pm_at: Option<String>,
    pub days_since_pm: i64,
    pub pm_overdue_days: i64,
    pub days_until_due: i64,
    pub pm_status: String,
}

#[derive(Debug, sqlx::FromRow)]
struct PmWatchlistSqlRow {
    asset_id: String,
    serial_no: String,
    model_code: String,
    equipment_type: String,
    install_date: String,
    customer_id: String,
    company_name: String,
    contract_no: Option<String>,
    pm_interval_days: Option<i64>,
    last_pm_at: Option<String>,
}

pub async fn list_pm_watchlist(pool: &SqlitePool) -> Result<Vec<PmWatchlistItem>, AppError> {
    let rows = sqlx::query_as::<_, PmWatchlistSqlRow>(
        r#"
        SELECT
            a.id AS asset_id,
            a.serial_no,
            a.model_code,
            a.equipment_type,
            a.install_date,
            a.customer_id,
            c.company_name,
            amc.contract_no,
            amc.pm_interval_days,
            (
                SELECT MAX(sh.completed_at)
                FROM service_history sh
                WHERE sh.asset_id = a.id AND sh.service_type IN ('PM', 'PREVENTIVE_MAINTENANCE')
            ) AS last_pm_at
        FROM assets a
        JOIN customers c ON c.id = a.customer_id
        LEFT JOIN amc_contracts amc ON amc.id = a.amc_contract_id
        ORDER BY a.serial_no ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let now = Utc::now();
    let mut items: Vec<PmWatchlistItem> = rows
        .into_iter()
        .map(|r| {
            let interval = r.pm_interval_days.unwrap_or(90);
            let ref_date_str = r.last_pm_at.as_deref().unwrap_or(&r.install_date);
            let days_since = chrono::DateTime::parse_from_rfc3339(ref_date_str)
                .map(|dt| (now - dt.with_timezone(&Utc)).num_days().max(0))
                .unwrap_or(0);
            let overdue = (days_since - interval).max(0);
            let until_due = (interval - days_since).max(0);
            let status = if overdue > 0 {
                "OVERDUE"
            } else if until_due <= 15 {
                "DUE_SOON"
            } else {
                "COMPLIANT"
            };
            PmWatchlistItem {
                asset_id: r.asset_id,
                serial_no: r.serial_no,
                model_code: r.model_code,
                equipment_type: r.equipment_type,
                customer_id: r.customer_id,
                company_name: r.company_name,
                contract_no: r.contract_no,
                pm_interval_days: interval,
                last_pm_at: r.last_pm_at,
                days_since_pm: days_since,
                pm_overdue_days: overdue,
                days_until_due: until_due,
                pm_status: status.to_string(),
            }
        })
        .collect();

    items.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "OVERDUE" => 0,
            "DUE_SOON" => 1,
            _ => 2,
        };
        rank(&a.pm_status)
            .cmp(&rank(&b.pm_status))
            .then_with(|| b.pm_overdue_days.cmp(&a.pm_overdue_days))
            .then_with(|| a.days_until_due.cmp(&b.days_until_due))
    });

    Ok(items)
}

pub async fn get_asset_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Asset>, AppError> {
    let row = sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn record_asset_pm(
    pool: &SqlitePool,
    asset_id: &str,
    summary: &str,
) -> Result<(), AppError> {
    let id = format!("hist-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"
        INSERT INTO service_history (id, asset_id, ticket_id, service_type, fault_summary, parts_replaced_json, technician_id, completed_at)
        VALUES (?, ?, NULL, 'PM', ?, '[]', NULL, ?)
        "#,
    )
    .bind(&id)
    .bind(asset_id)
    .bind(summary)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

/// Resolves a disputed QC reconciliation atomically inside a transaction,
/// updating `qc_reconciliations` to `PASSED` or `WAIVED` and closing the ticket.
pub async fn resolve_qc_dispute(
    pool: &SqlitePool,
    ticket_id: &str,
    resolution_status: &str,
    resolution_note: &str,
    clear_discrepancy: bool,
) -> Result<(QcReconciliation, QcReconciliation), AppError> {
    if !matches!(resolution_status, "PASSED" | "WAIVED") {
        return Err(AppError::BadRequest(
            "resolution must be PASSED or WAIVED".into(),
        ));
    }

    let before = get_qc_by_ticket(pool, ticket_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("No QC record found for ticket {ticket_id}")))?;

    if matches!(before.qc_status.as_str(), "PASSED" | "WAIVED") {
        return Err(AppError::BadRequest(format!(
            "QC for ticket {ticket_id} is already resolved ({})",
            before.qc_status
        )));
    }

    let now = Utc::now().to_rfc3339();
    let new_discrepancy = if clear_discrepancy {
        0.0
    } else {
        before.discrepancy_amount
    };

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE qc_reconciliations
        SET qc_status = ?, discrepancy_amount = ?, payment_hold_reason = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(resolution_status)
    .bind(new_discrepancy)
    .bind(resolution_note)
    .bind(&now)
    .bind(&before.id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE service_tickets SET status = 'CLOSED', updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(ticket_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let after = get_qc_by_ticket(pool, ticket_id)
        .await?
        .ok_or_else(|| AppError::Internal("Resolved QC record missing".into()))?;

    Ok((before, after))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, seed::seed_if_empty};

    #[tokio::test]
    async fn reuses_customer_clarification_ticket_until_equipment_is_identified() {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        seed_if_empty(&pool).await.unwrap();
        let first = create_service_ticket(
            &pool, "cust-001", None, "NEEDS_CLARIFICATION", "P2", None,
            Some("Relay failed"), "[]", "{}", None,
        ).await.unwrap();
        let follow_up = create_service_ticket(
            &pool, "cust-001", None, "NEEDS_CLARIFICATION", "P2", None,
            Some("Still waiting"), "[]", "{}", None,
        ).await.unwrap();
        let resolved = create_service_ticket(
            &pool, "cust-001", Some("ast-001"), "DISPATCHED", "P2", Some("COVERED"),
            Some("CH-9082"), "[]", "{}", Some("tech-001"),
        ).await.unwrap();
        assert_eq!(first.id, follow_up.id);
        assert_eq!(first.id, resolved.id);
        assert_eq!(resolved.status, "DISPATCHED");
        assert_eq!(resolved.fault_summary.as_deref(), Some("Relay failed\nCH-9082"));
    }

    #[tokio::test]
    async fn test_resolve_qc_dispute_closes_ticket() {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        seed_if_empty(&pool).await.unwrap();

        let ticket = create_service_ticket(
            &pool,
            "cust-001",
            Some("ast-001"),
            "BILL_DISPUTED",
            "P1_SLA_RISK",
            Some("COVERED"),
            Some("Relay failed"),
            r#"[{"sku":"SKU-RLY-440","qty":1}]"#,
            "{}",
            Some("tech-001"),
        )
        .await
        .unwrap();

        upsert_qc_reconciliation(
            &pool,
            &ticket.id,
            r#"[{"sku":"SKU-RLY-440","qty":1}]"#,
            Some("./storage/media/proof.jpg"),
            Some("INV-991"),
            r#"[{"sku":"SKU-RLY-440","qty":2,"unit_rate":4200.0}]"#,
            "QTY_MISMATCH",
            5300.0,
            Some("Vendor billed 2 vs 1"),
        )
        .await
        .unwrap();

        let (before, after) = resolve_qc_dispute(
            &pool,
            &ticket.id,
            "PASSED",
            "Credit note CN-2026-04 received",
            true,
        )
        .await
        .unwrap();

        assert_eq!(before.qc_status, "QTY_MISMATCH");
        assert_eq!(after.qc_status, "PASSED");
        assert_eq!(after.discrepancy_amount, 0.0);

        let updated_ticket = get_ticket_by_id(&pool, &ticket.id).await.unwrap().unwrap();
        assert_eq!(updated_ticket.status, "CLOSED");
    }

    #[tokio::test]
    async fn test_list_pm_watchlist_and_record_pm() {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        seed_if_empty(&pool).await.unwrap();

        let items = list_pm_watchlist(&pool).await.unwrap();
        assert!(!items.is_empty());
        let overdue = items.iter().find(|i| i.serial_no == "CH-4410").unwrap();
        assert_eq!(overdue.pm_status, "OVERDUE");

        record_asset_pm(&pool, &overdue.asset_id, "Quarterly PM completed")
            .await
            .unwrap();
        let updated = list_pm_watchlist(&pool).await.unwrap();
        let ch4410 = updated.iter().find(|i| i.serial_no == "CH-4410").unwrap();
        assert_eq!(ch4410.pm_status, "COMPLIANT");
    }
}

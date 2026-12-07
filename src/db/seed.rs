use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn seed_if_empty(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM customers")
        .fetch_one(pool)
        .await?;
    if existing > 0 {
        return Ok(());
    }

    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())
        .expect("Failed to encode Argon2 salt");
    let password_hash = Argon2::default()
        .hash_password(b"admin123", &salt)
        .expect("Failed to hash default supervisor password")
        .to_string();

    let mut tx = pool.begin().await?;

    // 1. Default Supervisor
    sqlx::query(
        "INSERT INTO supervisors (id, email, name, password_hash, role, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind("sup-001")
    .bind("admin@yantradesk.in")
    .bind("Vikram Deshmukh (Ops Supervisor)")
    .bind(&password_hash)
    .bind("ADMIN")
    .bind(&now_str)
    .execute(&mut *tx)
    .await?;

    // 2. Customers (hi, mr, en) - fail-safe non-routable demo numbers (+9100000...)
    let customers = [
        (
            "cust-001",
            "Rajesh Sharma",
            "Sahyadri Cold Storage Pvt Ltd",
            "+910000011101",
            "hi",
            "Plot 14, MIDC Taloja, Navi Mumbai",
            150000.0,
            12000.0,
        ),
        (
            "cust-002",
            "Sneha Kulkarni",
            "Deccan Precision Manufacturing",
            "+910000011102",
            "mr",
            "Sector 7, Bhosari MIDC, Pune",
            200000.0,
            0.0,
        ),
        (
            "cust-003",
            "Arjun Nair",
            "Apex Logistics Hub",
            "+910000011103",
            "en",
            "NH-48 Logistics Park, Bhiwandi",
            100000.0,
            45000.0,
        ),
    ];

    for (id, name, company, phone, lang, addr, limit, bal) in customers {
        sqlx::query(
            r#"
            INSERT INTO customers (id, name, company_name, phone, preferred_language, site_address, credit_limit, outstanding_balance, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(company)
        .bind(phone)
        .bind(lang)
        .bind(addr)
        .bind(limit)
        .bind(bal)
        .bind(&now_str)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;
    }

    // 3. AMC Contracts
    let start_date = (now - Duration::days(180)).to_rfc3339();
    let end_date = (now + Duration::days(185)).to_rfc3339();

    let contracts = [
        ("amc-001", "AMC-2026-SAH-01", "cust-001", 4, 5000.0, 90),
        ("amc-002", "AMC-2026-DEC-02", "cust-002", 8, 2500.0, 90),
        ("amc-003", "AMC-2026-APX-03", "cust-003", 4, 4000.0, 90),
    ];

    for (id, no, cid, sla_hrs, penalty, pm_days) in contracts {
        sqlx::query(
            r#"
            INSERT INTO amc_contracts (id, contract_no, customer_id, start_date, end_date, sla_response_hours, sla_penalty_per_hr, pm_interval_days, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(no)
        .bind(cid)
        .bind(&start_date)
        .bind(&end_date)
        .bind(sla_hrs)
        .bind(penalty)
        .bind(pm_days)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;
    }

    // 4. AMC Clauses
    let clauses = [
        ("cl-001", "amc-001", "COVERED", "Electrical relays, overload protectors, and compressor control PCBs are covered under Comprehensive AMC."),
        ("cl-002", "amc-001", "EXCLUDED", "Refrigerant gas top-up (R410A/R404A), air filters, and physical impact damage are excluded and billed to customer."),
        ("cl-003", "amc-001", "PM_CONDITION", "Coverage is void if quarterly Preventive Maintenance (90 days) is skipped by the client."),
        ("cl-004", "amc-003", "PM_CONDITION", "Quarterly Preventive Maintenance within 90 days is mandatory; overdue PM voids free spare-part replacement."),
        ("cl-005", "amc-003", "EXCLUDED", "Refrigerant gas refilling and consumable belts are excluded from AMC."),
    ];

    for (id, cid, ctype, desc) in clauses {
        sqlx::query(
            "INSERT INTO amc_clauses (id, amc_contract_id, clause_type, description) VALUES (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(cid)
        .bind(ctype)
        .bind(desc)
        .execute(&mut *tx)
        .await?;
    }

    // 5. Equipment Assets (includes 3 DG sets for cust-002 ambiguity test)
    let assets = [
        ("ast-001", "cust-001", "CH-9082", "VOLTAS-CH-50T", "Chiller", "amc-001"),
        ("ast-002", "cust-002", "DG-101", "KIRLOSKAR-250KVA", "DG_Set", "amc-002"),
        ("ast-003", "cust-002", "DG-102", "KIRLOSKAR-250KVA", "DG_Set", "amc-002"),
        ("ast-004", "cust-002", "DG-103", "KIRLOSKAR-500KVA", "DG_Set", "amc-002"),
        ("ast-005", "cust-003", "CH-4410", "BLUESTAR-CH-30T", "Chiller", "amc-003"),
    ];

    let install_date = (now - Duration::days(400)).to_rfc3339();
    for (id, cid, serial, model, eq_type, amc) in assets {
        sqlx::query(
            r#"
            INSERT INTO assets (id, customer_id, serial_no, model_code, equipment_type, install_date, amc_contract_id, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(cid)
        .bind(serial)
        .bind(model)
        .bind(eq_type)
        .bind(&install_date)
        .bind(amc)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;
    }

    // 6. Technicians (fail-safe non-routable demo numbers)
    let technicians = [
        ("tech-001", "Suresh Patil", "+910000022201", "mr", r#"["Chiller","HVAC"]"#, "Navi Mumbai"),
        ("tech-002", "Ramesh Yadav", "+910000022202", "hi", r#"["Chiller","DG_Set"]"#, "Pune"),
        ("tech-003", "Imran Shaikh", "+910000022203", "hi", r#"["Chiller","Compressor"]"#, "Bhiwandi"),
    ];

    for (id, name, phone, lang, skills, zone) in technicians {
        sqlx::query(
            r#"
            INSERT INTO technicians (id, name, phone, preferred_language, skills_json, zone, active_slots_json, created_at)
            VALUES (?, ?, ?, ?, ?, ?, '[]', ?)
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(phone)
        .bind(lang)
        .bind(skills)
        .bind(zone)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;
    }

    // 7. Parts Catalog
    let parts = [
        ("SKU-RLY-440", "Overload Relay 440V", "overload relay, chiller relay, outdoor relay, relay jal gaya", "Electrical", 6, 4200.0),
        ("SKU-CAP-220", "Start Capacitor 50uF", "capacitor, start cap, fan capacitor, capacitor phook gaya", "Electrical", 12, 1800.0),
        ("SKU-GAS-R410", "Refrigerant Gas R410A (10kg)", "gas topup, refrigerant, cooling gas, r410a", "Consumable", 4, 8500.0),
        ("SKU-FIL-105", "DG Oil Filter Heavy Duty", "oil filter, dg filter, diesel filter", "Consumable", 15, 1450.0),
    ];

    for (sku, name, aliases, cat, stock, mrp) in parts {
        sqlx::query(
            r#"
            INSERT INTO parts_catalog (sku, part_name, aliases_text, category, stock_qty, customer_mrp)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(sku)
        .bind(name)
        .bind(aliases)
        .bind(cat)
        .bind(stock)
        .bind(mrp)
        .execute(&mut *tx)
        .await?;
    }

    // 8. Vendor Rate Cards (fail-safe non-routable demo numbers)
    let rate_cards = [
        ("rc-001", "vend-001", "Mahalaxmi Industrial Spares", "+910000033301", "hi", "SKU-RLY-440", 3100.0, 4),
        ("rc-002", "vend-001", "Mahalaxmi Industrial Spares", "+910000033301", "hi", "SKU-CAP-220", 1100.0, 4),
        ("rc-003", "vend-001", "Mahalaxmi Industrial Spares", "+910000033301", "hi", "SKU-GAS-R410", 6500.0, 6),
        ("rc-004", "vend-002", "Pune Power Spares", "+910000033302", "mr", "SKU-FIL-105", 950.0, 6),
    ];

    for (id, vid, vname, vphone, vlang, sku, rate, lead) in rate_cards {
        sqlx::query(
            r#"
            INSERT INTO vendor_rate_cards (id, vendor_id, vendor_name, vendor_phone, vendor_language, sku, contracted_rate, lead_time_hours)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(vid)
        .bind(vname)
        .bind(vphone)
        .bind(vlang)
        .bind(sku)
        .bind(rate)
        .bind(lead)
        .execute(&mut *tx)
        .await?;
    }

    // 9. Service History (Current PM for CH-9082, Overdue PM for CH-4410, 14-day repeat fault on CH-9082 capacitor)
    let history = [
        (
            "hist-001",
            "ast-001",
            "PM",
            "Scheduled Q3 Preventive Maintenance completed; coil cleaned & amps nominal.",
            r#"[]"#,
            "tech-001",
            (now - Duration::days(35)).to_rfc3339(),
        ),
        (
            "hist-002",
            "ast-001",
            "BREAKDOWN",
            "Replaced burnt fan start capacitor SKU-CAP-220.",
            r#"[{"sku":"SKU-CAP-220","qty":1}]"#,
            "tech-001",
            (now - Duration::days(14)).to_rfc3339(),
        ),
        (
            "hist-003",
            "ast-005",
            "PM",
            "Scheduled Q2 Preventive Maintenance completed.",
            r#"[]"#,
            "tech-003",
            (now - Duration::days(132)).to_rfc3339(), // 42 days overdue past 90-day interval!
        ),
    ];

    for (id, aid, stype, summary, parts_json, tid, completed) in history {
        sqlx::query(
            r#"
            INSERT INTO service_history (id, asset_id, service_type, fault_summary, parts_replaced_json, technician_id, completed_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(aid)
        .bind(stype)
        .bind(summary)
        .bind(parts_json)
        .bind(tid)
        .bind(completed)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    tracing::info!("Seeded initial YantraDesk dataset successfully");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_pool;

    #[tokio::test]
    async fn test_seed_is_idempotent_and_valid() {
        let pool = init_pool("sqlite::memory:").await.expect("init_pool failed");
        seed_if_empty(&pool).await.expect("first seed failed");
        seed_if_empty(&pool).await.expect("second seed failed");

        let cust_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM customers")
            .fetch_one(&pool)
            .await
            .unwrap();
        let asset_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assets")
            .fetch_one(&pool)
            .await
            .unwrap();
        let part_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM parts_catalog")
            .fetch_one(&pool)
            .await
            .unwrap();

        assert_eq!(cust_count, 3);
        assert_eq!(asset_count, 5);
        assert_eq!(part_count, 4);
    }
}

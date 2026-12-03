-- BharatOps AMC: Initial 15-Table Schema (SQLite)
PRAGMA foreign_keys = ON;

-- 1. Supervisors / Admin Console Users
CREATE TABLE IF NOT EXISTS supervisors (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'SUPERVISOR', -- SUPERVISOR | ADMIN
    created_at TEXT NOT NULL
);

-- 2. Customers
CREATE TABLE IF NOT EXISTS customers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    company_name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    preferred_language TEXT NOT NULL DEFAULT 'en', -- en | hi | mr
    site_address TEXT NOT NULL,
    credit_limit REAL NOT NULL DEFAULT 0.0,
    outstanding_balance REAL NOT NULL DEFAULT 0.0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 3. AMC Contracts
CREATE TABLE IF NOT EXISTS amc_contracts (
    id TEXT PRIMARY KEY,
    contract_no TEXT NOT NULL UNIQUE,
    customer_id TEXT NOT NULL REFERENCES customers(id) ON DELETE CASCADE,
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL,
    sla_response_hours INTEGER NOT NULL DEFAULT 24,
    sla_penalty_per_hr REAL NOT NULL DEFAULT 0.0,
    pm_interval_days INTEGER NOT NULL DEFAULT 90,
    raw_pdf_path TEXT,
    created_at TEXT NOT NULL
);

-- 4. Equipment Assets
CREATE TABLE IF NOT EXISTS assets (
    id TEXT PRIMARY KEY,
    customer_id TEXT NOT NULL REFERENCES customers(id) ON DELETE CASCADE,
    serial_no TEXT NOT NULL UNIQUE,
    model_code TEXT NOT NULL,
    equipment_type TEXT NOT NULL, -- Chiller | DG_Set | Compressor | HVAC
    install_date TEXT NOT NULL,
    amc_contract_id TEXT REFERENCES amc_contracts(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL
);

-- 5. AMC Clauses (Extracted from PDFs)
CREATE TABLE IF NOT EXISTS amc_clauses (
    id TEXT PRIMARY KEY,
    amc_contract_id TEXT NOT NULL REFERENCES amc_contracts(id) ON DELETE CASCADE,
    clause_type TEXT NOT NULL, -- COVERED | EXCLUDED | PM_CONDITION | SLA
    description TEXT NOT NULL,
    embedding_json TEXT -- JSON float array from SIE embed
);

-- 6. Equipment Manuals (Ingested for Troubleshooting RAG)
CREATE TABLE IF NOT EXISTS equipment_manuals (
    id TEXT PRIMARY KEY,
    model_code TEXT NOT NULL,
    section_title TEXT NOT NULL,
    content_md TEXT NOT NULL,
    embedding_json TEXT
);

-- 7. Technicians
CREATE TABLE IF NOT EXISTS technicians (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    preferred_language TEXT NOT NULL DEFAULT 'hi',
    skills_json TEXT NOT NULL DEFAULT '[]', -- JSON array of equipment_types
    zone TEXT NOT NULL,
    active_slots_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL
);

-- 8. Parts Catalog
CREATE TABLE IF NOT EXISTS parts_catalog (
    sku TEXT PRIMARY KEY,
    part_name TEXT NOT NULL,
    aliases_text TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL,
    stock_qty INTEGER NOT NULL DEFAULT 0,
    customer_mrp REAL NOT NULL DEFAULT 0.0,
    embedding_json TEXT
);

-- 9. Vendor Rate Cards
CREATE TABLE IF NOT EXISTS vendor_rate_cards (
    id TEXT PRIMARY KEY,
    vendor_id TEXT NOT NULL,
    vendor_name TEXT NOT NULL,
    vendor_phone TEXT NOT NULL,
    vendor_language TEXT NOT NULL DEFAULT 'hi',
    sku TEXT NOT NULL REFERENCES parts_catalog(sku) ON DELETE CASCADE,
    contracted_rate REAL NOT NULL,
    lead_time_hours INTEGER NOT NULL DEFAULT 24
);

-- 10. Service Tickets
CREATE TABLE IF NOT EXISTS service_tickets (
    id TEXT PRIMARY KEY,
    customer_id TEXT NOT NULL REFERENCES customers(id),
    asset_id TEXT REFERENCES assets(id),
    status TEXT NOT NULL DEFAULT 'OPEN', -- OPEN | NEEDS_CLARIFICATION | AWAITING_APPROVAL | DISPATCHED | QC_PENDING | BILL_DISPUTED | CLOSED
    severity TEXT NOT NULL DEFAULT 'P2', -- P1_SLA_RISK | P2
    warranty_decision TEXT,              -- COVERED | PARTIAL_SPLIT | EXCLUDED | VOID_PM_SKIPPED | REPEAT_FAULT_CALLBACK
    fault_summary TEXT,
    approved_parts_json TEXT NOT NULL DEFAULT '[]',
    cost_split_json TEXT NOT NULL DEFAULT '{}', -- {oem_share, amc_share, customer_share}
    assigned_tech_id TEXT REFERENCES technicians(id),
    human_approval_id TEXT REFERENCES supervisors(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 11. Service History (PM + Breakdown logs)
CREATE TABLE IF NOT EXISTS service_history (
    id TEXT PRIMARY KEY,
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    ticket_id TEXT REFERENCES service_tickets(id),
    service_type TEXT NOT NULL, -- PM | BREAKDOWN
    fault_summary TEXT NOT NULL,
    parts_replaced_json TEXT NOT NULL DEFAULT '[]',
    technician_id TEXT REFERENCES technicians(id),
    completed_at TEXT NOT NULL
);

-- 12. Purchase Orders
CREATE TABLE IF NOT EXISTS purchase_orders (
    id TEXT PRIMARY KEY,
    ticket_id TEXT NOT NULL REFERENCES service_tickets(id) ON DELETE CASCADE,
    vendor_id TEXT NOT NULL,
    items_json TEXT NOT NULL DEFAULT '[]',
    total_amount REAL NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'DRAFT', -- DRAFT | APPROVED | SENT | INVOICED
    human_approval_id TEXT REFERENCES supervisors(id),
    created_at TEXT NOT NULL
);

-- 13. 3-Way Quality Control & Vendor Reconciliations
CREATE TABLE IF NOT EXISTS qc_reconciliations (
    id TEXT PRIMARY KEY,
    ticket_id TEXT NOT NULL REFERENCES service_tickets(id) ON DELETE CASCADE,
    po_id TEXT REFERENCES purchase_orders(id),
    tech_consumed_parts_json TEXT NOT NULL DEFAULT '[]',
    old_part_photo_path TEXT,
    vendor_invoice_no TEXT,
    vendor_billed_parts_json TEXT NOT NULL DEFAULT '[]',
    qc_status TEXT NOT NULL DEFAULT 'PENDING', -- PENDING | PASSED | QTY_MISMATCH | RATE_VARIANCE | MISSING_PROOF | DUPLICATE_INVOICE
    discrepancy_amount REAL NOT NULL DEFAULT 0.0,
    payment_hold_reason TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 14. WhatsApp Messages (Inbound & Outbound)
CREATE TABLE IF NOT EXISTS whatsapp_messages (
    id TEXT PRIMARY KEY,
    wamid TEXT NOT NULL UNIQUE,
    ticket_id TEXT REFERENCES service_tickets(id),
    sender_role TEXT NOT NULL, -- CUSTOMER | TECHNICIAN | VENDOR | SYSTEM | UNKNOWN
    sender_phone TEXT NOT NULL,
    direction TEXT NOT NULL,   -- INBOUND | OUTBOUND
    media_type TEXT,           -- text | audio | image | document | interactive
    media_path TEXT,
    media_sha256 TEXT,
    raw_text TEXT,
    translated_text TEXT,
    guard_status TEXT,         -- PASS | BLOCK | NOT_APPLICABLE
    timestamp TEXT NOT NULL
);

-- 15. Immutable Audit Logs
CREATE TABLE IF NOT EXISTS audit_logs (
    id TEXT PRIMARY KEY,
    ticket_id TEXT REFERENCES service_tickets(id),
    actor_id TEXT,
    timestamp TEXT NOT NULL,
    stage TEXT NOT NULL,
    sie_model_used TEXT,
    confidence_score REAL,
    rule_evaluated TEXT,
    decision_summary TEXT NOT NULL,
    guard_passed INTEGER, -- 0 | 1 | NULL
    raw_json_payload TEXT NOT NULL DEFAULT '{}'
);

CREATE INDEX IF NOT EXISTS idx_assets_customer ON assets(customer_id);
CREATE INDEX IF NOT EXISTS idx_tickets_status ON service_tickets(status);
CREATE INDEX IF NOT EXISTS idx_history_asset ON service_history(asset_id, completed_at);
CREATE INDEX IF NOT EXISTS idx_wa_wamid ON whatsapp_messages(wamid);
CREATE INDEX IF NOT EXISTS idx_audit_ticket ON audit_logs(ticket_id, timestamp);

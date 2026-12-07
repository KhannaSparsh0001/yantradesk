-- Track previous phone numbers for Customers, Technicians, and Vendors
CREATE TABLE IF NOT EXISTS phone_history (
    id TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL, -- CUSTOMER | TECHNICIAN | VENDOR
    entity_id TEXT NOT NULL,
    old_phone TEXT NOT NULL,
    new_phone TEXT NOT NULL,
    changed_by TEXT,
    changed_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_phone_history_entity ON phone_history(entity_type, entity_id, changed_at);

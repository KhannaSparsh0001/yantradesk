use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TicketStatus {
    Open,
    NeedsClarification,
    AwaitingApproval,
    Dispatched,
    QcPending,
    BillDisputed,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WarrantyDecision {
    Covered,
    PartialSplit,
    Excluded,
    VoidPmSkipped,
    RepeatFaultCallback,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QcStatus {
    Pending,
    Passed,
    QtyMismatch,
    RateVariance,
    MissingProof,
    DuplicateInvoice,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CostSplit {
    pub oem_share: f64,
    pub amc_share: f64,
    pub customer_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Supervisor {
    pub id: String,
    pub email: String,
    pub name: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub company_name: String,
    pub phone: String,
    pub preferred_language: String,
    pub site_address: String,
    pub credit_limit: f64,
    pub outstanding_balance: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AmcContract {
    pub id: String,
    pub contract_no: String,
    pub customer_id: String,
    pub start_date: String,
    pub end_date: String,
    pub sla_response_hours: i64,
    pub sla_penalty_per_hr: f64,
    pub pm_interval_days: i64,
    pub raw_pdf_path: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AmcClause {
    pub id: String,
    pub amc_contract_id: String,
    pub clause_type: String,
    pub description: String,
    pub embedding_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EquipmentManual {
    pub id: String,
    pub model_code: String,
    pub section_title: String,
    pub content_md: String,
    pub embedding_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Asset {
    pub id: String,
    pub customer_id: String,
    pub serial_no: String,
    pub model_code: String,
    pub equipment_type: String,
    pub install_date: String,
    pub amc_contract_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Technician {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub preferred_language: String,
    pub skills_json: String,
    pub zone: String,
    pub active_slots_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PartCatalogItem {
    pub sku: String,
    pub part_name: String,
    pub aliases_text: String,
    pub category: String,
    pub stock_qty: i64,
    pub customer_mrp: f64,
    pub embedding_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VendorRateCard {
    pub id: String,
    pub vendor_id: String,
    pub vendor_name: String,
    pub vendor_phone: String,
    pub vendor_language: String,
    pub sku: String,
    pub contracted_rate: f64,
    pub lead_time_hours: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ServiceTicket {
    pub id: String,
    pub customer_id: String,
    pub asset_id: Option<String>,
    pub status: String,
    pub severity: String,
    pub warranty_decision: Option<String>,
    pub fault_summary: Option<String>,
    pub approved_parts_json: String,
    pub cost_split_json: String,
    pub assigned_tech_id: Option<String>,
    pub human_approval_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ServiceHistory {
    pub id: String,
    pub asset_id: String,
    pub ticket_id: Option<String>,
    pub service_type: String,
    pub fault_summary: String,
    pub parts_replaced_json: String,
    pub technician_id: Option<String>,
    pub completed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PurchaseOrder {
    pub id: String,
    pub ticket_id: String,
    pub vendor_id: String,
    pub items_json: String,
    pub total_amount: f64,
    pub status: String,
    pub human_approval_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QcReconciliation {
    pub id: String,
    pub ticket_id: String,
    pub po_id: Option<String>,
    pub tech_consumed_parts_json: String,
    pub old_part_photo_path: Option<String>,
    pub vendor_invoice_no: Option<String>,
    pub vendor_billed_parts_json: String,
    pub qc_status: String,
    pub discrepancy_amount: f64,
    pub payment_hold_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WhatsAppMessage {
    pub id: String,
    pub wamid: String,
    pub ticket_id: Option<String>,
    pub sender_role: String,
    pub sender_phone: String,
    pub direction: String,
    pub media_type: Option<String>,
    pub media_path: Option<String>,
    pub media_sha256: Option<String>,
    pub raw_text: Option<String>,
    pub translated_text: Option<String>,
    pub guard_status: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: String,
    pub ticket_id: Option<String>,
    pub actor_id: Option<String>,
    pub timestamp: String,
    pub stage: String,
    pub sie_model_used: Option<String>,
    pub confidence_score: Option<f64>,
    pub rule_evaluated: Option<String>,
    pub decision_summary: String,
    pub guard_passed: Option<i64>,
    pub raw_json_payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PhoneHistory {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub old_phone: String,
    pub new_phone: String,
    pub changed_by: Option<String>,
    pub changed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VendorProfile {
    pub vendor_id: String,
    pub vendor_name: String,
    pub vendor_phone: String,
    pub vendor_language: String,
    pub sku_count: i64,
}

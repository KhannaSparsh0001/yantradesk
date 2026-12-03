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

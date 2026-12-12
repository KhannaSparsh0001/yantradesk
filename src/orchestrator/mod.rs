pub mod comms;
pub mod intake;
pub mod qc_flow;

use serde::{Deserialize, Serialize};

use crate::{db::repo, error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundEvent {
    pub wamid: Option<String>,
    pub sender_phone: String,
    pub text: Option<String>,
    pub media_type: Option<String>, // text | audio | image | document
    pub media_path: Option<String>,
    pub media_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestratorOutcome {
    pub role: String,
    pub ticket_id: Option<String>,
    pub status: String,
    pub decision_summary: String,
    pub outbound_messages: Vec<String>,
}

/// Main entry point for all inbound messages (from WhatsApp gateway or /orchestrator/inbound).
pub async fn handle_inbound(
    state: &AppState,
    event: InboundEvent,
) -> Result<OrchestratorOutcome, AppError> {
    let phone = event.sender_phone.trim();

    if let Some(customer) = repo::find_customer_by_phone(&state.db, phone).await? {
        return intake::process_customer_message(state, customer, event).await;
    }

    if let Some(tech) = repo::find_technician_by_phone(&state.db, phone).await? {
        return qc_flow::process_technician_message(state, tech, event).await;
    }

    if let Some(vendor) = repo::find_vendor_by_phone(&state.db, phone).await? {
        return qc_flow::process_vendor_message(state, vendor, event).await;
    }

    // Unknown sender -> Guarded onboarding reply
    let msg = comms::dispatch_guarded_reply(
        state,
        None,
        "UNKNOWN",
        phone,
        "en",
        "YantraDesk could not match this WhatsApp number to a customer. Please ask your supervisor to check that this number, including the country code, is saved on your customer record. Then send your equipment serial number and a short description of the problem.",
        "Onboarding prompt for unregistered phone number",
    )
    .await?;

    Ok(OrchestratorOutcome {
        role: "UNKNOWN".into(),
        ticket_id: None,
        status: "ONBOARDING_REQUIRED".into(),
        decision_summary: "Unregistered phone number; sent Guarded onboarding prompt".into(),
        outbound_messages: vec![msg],
    })
}

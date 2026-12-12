use axum::{
    extract::{Path, State},
    http::header,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthSupervisor,
    db::{
        models::{AuditLog, QcReconciliation, ServiceTicket, WhatsAppMessage},
        repo::{self, AuditEntry},
    },
    error::AppError,
    orchestrator::{self, comms, InboundEvent, OrchestratorOutcome},
    AppState,
};

#[derive(Debug, Serialize)]
pub struct TicketDetailResponse {
    pub ticket: ServiceTicket,
    pub qc: Option<QcReconciliation>,
    pub messages: Vec<WhatsAppMessage>,
    pub audit_logs: Vec<AuditLog>,
}

#[derive(Debug, Deserialize)]
pub struct ApproveTicketRequest {
    pub approved: bool,
    pub note: Option<String>,
}

pub async fn list_tickets(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<ServiceTicket>>, AppError> {
    let rows = repo::list_tickets(&state.db).await?;
    Ok(Json(rows))
}

pub async fn get_ticket_detail(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TicketDetailResponse>, AppError> {
    let ticket = repo::get_ticket_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Ticket {id} not found")))?;
    let qc = repo::get_qc_by_ticket(&state.db, &id).await?;
    let messages = repo::list_messages_for_ticket(&state.db, &id).await?;
    let audit_logs = repo::list_audit_logs_for_ticket(&state.db, &id).await?;

    Ok(Json(TicketDetailResponse {
        ticket,
        qc,
        messages,
        audit_logs,
    }))
}

pub async fn get_message_photo(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path((ticket_id, message_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    let path: Option<String> = sqlx::query_scalar(
        "SELECT media_path FROM whatsapp_messages
         WHERE ticket_id = ? AND id = ? AND direction = 'INBOUND' AND media_type = 'image'",
    )
    .bind(ticket_id)
    .bind(message_id)
    .fetch_optional(&state.db)
    .await?
    .flatten();
    let missing = || AppError::NotFound("Equipment photo not found".into());
    let root = tokio::fs::canonicalize(&state.config.media_storage_dir).await.map_err(|_| missing())?;
    let file = tokio::fs::canonicalize(path.ok_or_else(missing)?).await.map_err(|_| missing())?;
    if !file.starts_with(root) {
        return Err(missing());
    }
    let bytes = tokio::fs::read(file).await.map_err(|_| missing())?;
    let content_type = if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg"
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "image/webp"
    } else {
        return Err(AppError::BadRequest("Unsupported equipment photo format".into()));
    };
    Ok(([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "private, no-store")], bytes))
}

pub async fn approve_ticket(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ApproveTicketRequest>,
) -> Result<Json<ServiceTicket>, AppError> {
    let ticket = repo::get_ticket_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Ticket {id} not found")))?;

    if ticket.status != "AWAITING_APPROVAL" && ticket.status != "BILL_DISPUTED" {
        return Err(AppError::BadRequest(format!(
            "Ticket {} is in status {}, not AWAITING_APPROVAL or BILL_DISPUTED",
            id, ticket.status
        )));
    }

    let new_status = if !req.approved {
        "CLOSED"
    } else if ticket.status == "BILL_DISPUTED" {
        "CLOSED"
    } else {
        "DISPATCHED"
    };

    let updated = repo::update_ticket_approval(&state.db, &id, new_status, &sup.id).await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: Some(&id),
            actor_id: Some(&sup.id),
            stage: "HUMAN_APPROVAL_GATE",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some(if req.approved { "APPROVED" } else { "REJECTED" }),
            decision_summary: req
                .note
                .as_deref()
                .unwrap_or("Supervisor decision recorded"),
            guard_passed: None,
            raw_json_payload: &json!({
                "new_status": new_status,
                "supervisor_id": sup.id,
            })
            .to_string(),
        },
    )
    .await;

    if req.approved && new_status == "DISPATCHED" {
        if let Some(customer) = repo::get_customer_by_id(&state.db, &updated.customer_id).await? {
            let _ = comms::dispatch_guarded_reply(
                &state,
                Some(&id),
                "CUSTOMER",
                &customer.phone,
                &customer.preferred_language,
                &format!(
                    "Ticket {} has been approved by our supervisor. A technician is being dispatched to your site.",
                    id
                ),
                "Supervisor approved dispatch",
            )
            .await;
        }
    }

    Ok(Json(updated))
}

pub async fn trigger_inbound(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(event): Json<InboundEvent>,
) -> Result<Json<OrchestratorOutcome>, AppError> {
    let outcome = orchestrator::handle_inbound(&state, event).await?;
    Ok(Json(outcome))
}

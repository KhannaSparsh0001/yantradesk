use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthSupervisor,
    db::{
        models::{AmcClause, AmcContract},
        repo::{self, AuditEntry},
    },
    error::AppError,
    sie::types::SieItem,
    AppState,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IngestKind {
    AmcContract,
    EquipmentManual,
}

#[derive(Debug, Deserialize)]
pub struct IngestDocumentRequest {
    pub kind: IngestKind,
    /// Required when kind == amc_contract
    pub amc_contract_id: Option<String>,
    /// Required when kind == equipment_manual
    pub model_code: Option<String>,
    /// Optional base64-encoded PDF bytes (converted via SIE docling)
    pub pdf_base64: Option<String>,
    /// Optional raw text / markdown (bypasses PDF OCR when already text)
    pub raw_text: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IngestDocumentResponse {
    pub kind: String,
    pub items_indexed: usize,
    pub used_sie_docling: bool,
    pub used_sie_embeddings: bool,
    pub clauses_or_sections: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDigitalAmcRequest {
    pub contract_no: String,
    pub customer_id: String,
    pub start_date: String,
    pub end_date: String,
    #[serde(default = "default_sla_hrs")]
    pub sla_response_hours: i64,
    #[serde(default)]
    pub sla_penalty_per_hr: f64,
    #[serde(default = "default_pm_days")]
    pub pm_interval_days: i64,
    /// Required signed PDF hard copy encoded as base64
    pub pdf_base64: String,
}

fn default_sla_hrs() -> i64 {
    24
}

fn default_pm_days() -> i64 {
    90
}

#[derive(Debug, Serialize)]
pub struct CreateDigitalAmcResponse {
    pub contract: AmcContract,
    pub clauses_indexed: usize,
    pub used_sie_docling: bool,
    pub used_sie_embeddings: bool,
}

#[derive(Debug, Serialize)]
pub struct ContractWithClauses {
    pub contract: AmcContract,
    pub clauses: Vec<AmcClause>,
}

#[derive(Debug, Deserialize)]
struct LlmExtractedClause {
    clause_type: String,
    description: String,
}

pub async fn list_contracts(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
) -> Result<Json<Vec<ContractWithClauses>>, AppError> {
    let contracts = repo::list_amc_contracts(&state.db).await?;
    let mut out = Vec::with_capacity(contracts.len());
    for c in contracts {
        let clauses = repo::list_amc_clauses(&state.db, &c.id).await?;
        out.push(ContractWithClauses {
            contract: c,
            clauses,
        });
    }
    Ok(Json(out))
}

pub async fn get_contract_pdf(
    _sup: AuthSupervisor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    let contract = repo::get_amc_contract(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("AMC contract {id} not found")))?;

    let pdf_path = contract
        .raw_pdf_path
        .as_deref()
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| AppError::NotFound("No signed PDF stored for this AMC".into()))?;

    let bytes = tokio::fs::read(pdf_path)
        .await
        .map_err(|_| AppError::NotFound("Stored AMC PDF file not found on disk".into()))?;

    let filename = format!("{}.pdf", contract.contract_no.replace(['/', '\\', '"'], "_"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(
            header::CONTENT_DISPOSITION,
            format!("inline; filename=\"{filename}\""),
        )
        .body(axum::body::Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("Response build error: {e}")))
}

pub async fn create_digital_amc(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<CreateDigitalAmcRequest>,
) -> Result<(StatusCode, Json<CreateDigitalAmcResponse>), AppError> {
    if req.contract_no.trim().is_empty() || req.pdf_base64.trim().is_empty() {
        return Err(AppError::BadRequest(
            "contract_no and signed pdf_base64 hard copy are required".into(),
        ));
    }

    repo::get_customer_by_id(&state.db, req.customer_id.trim())
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Customer {} not found", req.customer_id)))?;

    let b64_clean = req
        .pdf_base64
        .trim()
        .split_once(',')
        .map(|(_, b)| b)
        .unwrap_or(req.pdf_base64.trim());
    let pdf_bytes = BASE64
        .decode(b64_clean)
        .map_err(|e| AppError::BadRequest(format!("Invalid pdf_base64: {e}")))?;

    if !pdf_bytes.starts_with(b"%PDF-") {
        return Err(AppError::BadRequest(
            "Uploaded file is not a valid PDF document (%PDF- header missing)".into(),
        ));
    }

    // Parse PDF via SIE docling
    let (markdown_text, used_sie_docling) = if state.sie.has_api_key().await {
        let (md, _) = state.sie.doc_to_markdown(&pdf_bytes, "pdf").await?;
        (md, true)
    } else {
        return Err(AppError::BadRequest(
            "SIE_API_KEY is required to parse uploaded AMC PDF via docling".into(),
        ));
    };

    if !looks_like_amc_document(&markdown_text) {
        return Err(AppError::BadRequest(
            "Uploaded PDF does not appear to be an AMC / maintenance contract (missing maintenance, warranty, SLA, or coverage terms)".into(),
        ));
    }

    // Persist signed hard copy to ./storage/contracts/
    let contracts_dir = std::path::Path::new("./storage/contracts");
    tokio::fs::create_dir_all(contracts_dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create contracts dir: {e}")))?;
    let safe_no = req
        .contract_no
        .trim()
        .replace(['/', '\\', ':', ' '], "_");
    let pdf_path = contracts_dir.join(format!("{safe_no}.pdf"));
    tokio::fs::write(&pdf_path, &pdf_bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save AMC PDF: {e}")))?;
    let pdf_path_str = pdf_path.to_string_lossy().to_string();

    let contract = repo::create_amc_contract(
        &state.db,
        req.contract_no.trim(),
        req.customer_id.trim(),
        req.start_date.trim(),
        req.end_date.trim(),
        req.sla_response_hours,
        req.sla_penalty_per_hr,
        req.pm_interval_days,
        &pdf_path_str,
    )
    .await?;

    let extracted = extract_amc_clauses(&state, &markdown_text).await;
    let embeddings = maybe_embed_texts(
        &state,
        &extracted.iter().map(|c| c.description.clone()).collect::<Vec<_>>(),
    )
    .await;
    let used_sie_embeddings = embeddings.iter().any(|e| e.is_some());

    let mut clauses_indexed = 0_usize;
    for (idx, clause) in extracted.into_iter().enumerate() {
        let emb_json = embeddings.get(idx).and_then(|e| e.as_deref());
        repo::insert_amc_clause(
            &state.db,
            &contract.id,
            &clause.clause_type,
            &clause.description,
            emb_json,
        )
        .await?;
        clauses_indexed += 1;
    }

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "AMC_DIGITAL_CREATED",
            sie_model_used: Some(if used_sie_embeddings {
                "docling+bge-m3"
            } else {
                "docling"
            }),
            confidence_score: None,
            rule_evaluated: Some("AMC_PDF_VALIDATED"),
            decision_summary: &format!(
                "Created digital AMC {} for customer {} with {} clauses (hard copy: {})",
                contract.contract_no, contract.customer_id, clauses_indexed, pdf_path_str
            ),
            guard_passed: None,
            raw_json_payload: &json!({
                "contract": contract,
                "clauses_indexed": clauses_indexed,
            })
            .to_string(),
        },
    )
    .await;

    Ok((
        StatusCode::CREATED,
        Json(CreateDigitalAmcResponse {
            contract,
            clauses_indexed,
            used_sie_docling,
            used_sie_embeddings,
        }),
    ))
}

pub fn looks_like_amc_document(text: &str) -> bool {
    let lower = text.to_lowercase();
    let keywords = [
        "amc",
        "annual maintenance",
        "maintenance",
        "warranty",
        "sla",
        "preventive",
        "covered",
        "excluded",
        "equipment",
        "chiller",
        "compressor",
        "contract",
    ];
    let hits = keywords.iter().filter(|k| lower.contains(*k)).count();
    hits >= 2
}

pub async fn ingest_document(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(req): Json<IngestDocumentRequest>,
) -> Result<(StatusCode, Json<IngestDocumentResponse>), AppError> {
    let mut used_sie_docling = false;
    let markdown_text = match (req.raw_text, req.pdf_base64) {
        (Some(txt), _) if !txt.trim().is_empty() => txt,
        (_, Some(b64)) if !b64.trim().is_empty() => {
            let pdf_bytes = BASE64
                .decode(b64.trim())
                .map_err(|e| AppError::BadRequest(format!("Invalid pdf_base64: {e}")))?;
            let (md, _meta) = state.sie.doc_to_markdown(&pdf_bytes, "pdf").await?;
            used_sie_docling = true;
            md
        }
        _ => {
            return Err(AppError::BadRequest(
                "Provide either raw_text or pdf_base64".into(),
            ))
        }
    };

    let mut used_sie_embeddings = false;
    let mut summaries = Vec::new();

    match req.kind {
        IngestKind::AmcContract => {
            let contract_id = req.amc_contract_id.as_deref().ok_or_else(|| {
                AppError::BadRequest("amc_contract_id is required for amc_contract".into())
            })?;
            repo::get_amc_contract(&state.db, contract_id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("AMC contract {contract_id} not found")))?;

            let extracted = extract_amc_clauses(&state, &markdown_text).await;
            let embeddings = maybe_embed_texts(
                &state,
                &extracted.iter().map(|c| c.description.clone()).collect::<Vec<_>>(),
            )
            .await;
            used_sie_embeddings = embeddings.iter().any(|e| e.is_some());

            for (idx, clause) in extracted.into_iter().enumerate() {
                let emb_json = embeddings.get(idx).and_then(|e| e.as_deref());
                repo::insert_amc_clause(
                    &state.db,
                    contract_id,
                    &clause.clause_type,
                    &clause.description,
                    emb_json,
                )
                .await?;
                summaries.push(format!("[{}] {}", clause.clause_type, clause.description));
            }

            let _ = repo::append_audit_log(
                &state.db,
                AuditEntry {
                    ticket_id: None,
                    actor_id: Some(&sup.id),
                    stage: "CONTRACTS_INGEST",
                    sie_model_used: Some(if used_sie_docling { "docling+bge-m3" } else { "bge-m3" }),
                    confidence_score: None,
                    rule_evaluated: Some("AMC_CLAUSES_INDEXED"),
                    decision_summary: &format!(
                        "Ingested {} AMC clauses for contract {}",
                        summaries.len(),
                        contract_id
                    ),
                    guard_passed: None,
                    raw_json_payload: &json!({ "clauses": summaries }).to_string(),
                },
            )
            .await;

            Ok((
                StatusCode::CREATED,
                Json(IngestDocumentResponse {
                    kind: "amc_contract".into(),
                    items_indexed: summaries.len(),
                    used_sie_docling,
                    used_sie_embeddings,
                    clauses_or_sections: summaries,
                }),
            ))
        }
        IngestKind::EquipmentManual => {
            let model_code = req.model_code.as_deref().ok_or_else(|| {
                AppError::BadRequest("model_code is required for equipment_manual".into())
            })?;

            let sections = split_markdown_sections(&markdown_text);
            let embeddings = maybe_embed_texts(
                &state,
                &sections
                    .iter()
                    .map(|(title, body)| format!("{title}\n{body}"))
                    .collect::<Vec<_>>(),
            )
            .await;
            used_sie_embeddings = embeddings.iter().any(|e| e.is_some());

            for (idx, (title, body)) in sections.into_iter().enumerate() {
                let emb_json = embeddings.get(idx).and_then(|e| e.as_deref());
                repo::insert_equipment_manual(&state.db, model_code, &title, &body, emb_json)
                    .await?;
                summaries.push(title);
            }

            let _ = repo::append_audit_log(
                &state.db,
                AuditEntry {
                    ticket_id: None,
                    actor_id: Some(&sup.id),
                    stage: "MANUAL_INGEST",
                    sie_model_used: Some(if used_sie_docling { "docling+bge-m3" } else { "bge-m3" }),
                    confidence_score: None,
                    rule_evaluated: Some("MANUAL_SECTIONS_INDEXED"),
                    decision_summary: &format!(
                        "Ingested {} manual sections for model {}",
                        summaries.len(),
                        model_code
                    ),
                    guard_passed: None,
                    raw_json_payload: &json!({ "sections": summaries }).to_string(),
                },
            )
            .await;

            Ok((
                StatusCode::CREATED,
                Json(IngestDocumentResponse {
                    kind: "equipment_manual".into(),
                    items_indexed: summaries.len(),
                    used_sie_docling,
                    used_sie_embeddings,
                    clauses_or_sections: summaries,
                }),
            ))
        }
    }
}

async fn extract_amc_clauses(state: &AppState, text: &str) -> Vec<LlmExtractedClause> {
    if state.llm.has_api_key().await {
        let sys = "Extract AMC clauses as a JSON array of objects with keys `clause_type` (one of COVERED, EXCLUDED, PM_CONDITION, SLA) and `description`. Return ONLY valid JSON.";
        if let Ok(raw) = state.llm.complete(sys, text, true).await {
            if let Ok(parsed) = serde_json::from_str::<Vec<LlmExtractedClause>>(&raw) {
                if !parsed.is_empty() {
                    return parsed;
                }
            }
        }
    }
    heuristic_extract_clauses(text)
}

async fn maybe_embed_texts(state: &AppState, texts: &[String]) -> Vec<Option<String>> {
    if !state.sie.has_api_key().await || texts.is_empty() {
        return vec![None; texts.len()];
    }

    let items: Vec<SieItem> = texts
        .iter()
        .enumerate()
        .map(|(i, t)| SieItem {
            id: Some(i.to_string()),
            text: Some(t.clone()),
            ..Default::default()
        })
        .collect();

    match state
        .sie
        .encode(&state.config.sie_embed_model, items, vec!["dense".into()])
        .await
    {
        Ok((resp, _)) => resp
            .items
            .into_iter()
            .map(|item| {
                item.dense
                    .and_then(|d| serde_json::to_string(&d.values).ok())
            })
            .collect(),
        Err(e) => {
            tracing::warn!(error = %e, "SIE embedding skipped during ingestion");
            vec![None; texts.len()]
        }
    }
}

pub fn heuristic_extract_clauses(text: &str) -> Vec<LlmExtractedClause> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.len() > 12)
        .map(|line| {
            let lower = line.to_lowercase();
            let ctype = if lower.contains("exclud") || lower.contains("not covered") || lower.contains("gas") {
                "EXCLUDED"
            } else if lower.contains("pm") || lower.contains("preventive") || lower.contains("void") {
                "PM_CONDITION"
            } else if lower.contains("sla") || lower.contains("penalty") || lower.contains("hours") {
                "SLA"
            } else {
                "COVERED"
            };
            LlmExtractedClause {
                clause_type: ctype.to_string(),
                description: line.trim_start_matches(['-', '*', '•', ' ']).to_string(),
            }
        })
        .collect()
}

pub fn split_markdown_sections(md: &str) -> Vec<(String, String)> {
    let mut sections = Vec::new();
    let mut current_title = "General".to_string();
    let mut current_body = Vec::new();

    for line in md.lines() {
        if let Some(heading) = line.strip_prefix('#') {
            if !current_body.is_empty() {
                sections.push((current_title.clone(), current_body.join("\n")));
                current_body.clear();
            }
            current_title = heading.trim_start_matches('#').trim().to_string();
        } else if !line.trim().is_empty() {
            current_body.push(line.to_string());
        }
    }

    if !current_body.is_empty() {
        sections.push((current_title, current_body.join("\n")));
    }

    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heuristic_clause_classification() {
        let sample = "- Compressors and overload relays are covered under AMC.\n- Refrigerant gas top-up is excluded.\n- Quarterly PM is mandatory or warranty is void.\n- SLA response time is 4 hours.";
        let clauses = heuristic_extract_clauses(sample);
        assert_eq!(clauses.len(), 4);
        assert_eq!(clauses[0].clause_type, "COVERED");
        assert_eq!(clauses[1].clause_type, "EXCLUDED");
        assert_eq!(clauses[2].clause_type, "PM_CONDITION");
        assert_eq!(clauses[3].clause_type, "SLA");
    }

    #[test]
    fn test_split_markdown_sections() {
        let md = "# Error E4\nOverload relay tripped.\n## Resolution\nCheck 440V coil.";
        let sections = split_markdown_sections(md);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].0, "Error E4");
        assert_eq!(sections[1].0, "Resolution");
    }
}

use axum::{extract::State, http::StatusCode, Json};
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
    if !state.config.llm_api_key.is_empty() {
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
    if state.config.sie_api_key.is_empty() || texts.is_empty() {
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

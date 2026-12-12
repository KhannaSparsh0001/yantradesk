use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    db::{
        models::{Asset, Customer, PartCatalogItem, WarrantyDecision},
        repo::{self, AuditEntry},
    },
    error::AppError,
    orchestrator::{comms, InboundEvent, OrchestratorOutcome},
    rules::{
        cost_split::{compute_cost_split, PartLine},
        forensics::evaluate_forensics,
    },
    sie::types::{ChatMessage, SieItem},
    AppState,
};

#[derive(Debug, Deserialize, Default)]
struct ExtractedIntake {
    serial_no: Option<String>,
    symptom: Option<String>,
    part_hint: Option<String>,
    ocr_confidence: Option<f64>,
    language: Option<String>,
}

pub async fn process_customer_message(
    state: &AppState,
    customer: Customer,
    event: InboundEvent,
) -> Result<OrchestratorOutcome, AppError> {
    if event.media_path.is_none() {
        if let Some(text) = event.text.as_deref().filter(|text| is_status_question(text)) {
            return reply_with_ticket_status(state, &customer, &event, text).await;
        }
    }

    let in_wamid = event
        .wamid
        .clone()
        .unwrap_or_else(|| format!("in-{}", Uuid::new_v4()));

    repo::insert_whatsapp_message(
        &state.db,
        &in_wamid,
        None,
        "CUSTOMER",
        &customer.phone,
        "INBOUND",
        event.media_type.as_deref(),
        event.media_path.as_deref(),
        event.media_sha256.as_deref(),
        event.text.as_deref(),
        None,
        Some("NOT_APPLICABLE"),
    )
    .await?;

    // STAGE 1: Multimodal Perception (Audio + Image + Text)
    let mut combined_text = event.text.clone().unwrap_or_default();
    let mut sie_models_used = Vec::new();

    if let (Some(mtype), Some(mpath)) = (event.media_type.as_deref(), event.media_path.as_deref()) {
        if let Ok(bytes) = tokio::fs::read(mpath).await {
            if mtype == "audio" && state.sie.has_api_key().await {
                if let Ok((tr, _)) = state
                    .sie
                    .transcribe_audio(&state.config.sie_audio_model, bytes.clone(), "voice.ogg", None)
                    .await
                {
                    sie_models_used.push(state.config.sie_audio_model.clone());
                    combined_text = format!("{combined_text}\n[Voice Transcript]: {}", tr.text);
                }
            } else if mtype == "image" && state.sie.has_api_key().await {
                let b64 = BASE64.encode(&bytes);
                let data_url = format!("data:image/jpeg;base64,{b64}");
                let prompt = "Read any equipment serial number (e.g. CH-9082, DG-101) and describe visible damage. Return JSON: {\"serial_no\": string|null, \"ocr_confidence\": number, \"visual_note\": string}";
                if let Ok((vis, _)) = state
                    .sie
                    .chat_completions(
                        &state.config.sie_vision_model,
                        vec![ChatMessage {
                            role: "user".into(),
                            content: json!([
                                { "type": "text", "text": prompt },
                                { "type": "image_url", "image_url": { "url": data_url } }
                            ]),
                        }],
                        None,
                        Some(256),
                    )
                    .await
                {
                    sie_models_used.push(state.config.sie_vision_model.clone());
                    combined_text = format!("{combined_text}\n[Image Vision]: {vis}");
                }
            } else if mtype == "document" && state.sie.has_api_key().await {
                if let Ok((md, _)) = state.sie.doc_to_markdown(&bytes, "pdf").await {
                    sie_models_used.push("docling".into());
                    combined_text = format!("{combined_text}\n[Document]: {md}");
                }
            }
        }
    }

    let extracted = extract_intake_fields(state, &combined_text).await;
    let language = customer_reply_language(
        &combined_text, extracted.language.as_deref(), &customer.preferred_language,
    );
    let assets = repo::list_assets_by_customer(&state.db, &customer.id).await?;

    // STAGE 2: Asset Resolution & No-Guessing Gate
    let resolved_asset = resolve_customer_asset(&assets, extracted.serial_no.as_deref(), extracted.ocr_confidence);
    let asset = match resolved_asset {
        Ok(a) => a,
        Err(clarification_reason) => {
            let ticket = repo::create_service_ticket(
                &state.db,
                &customer.id,
                None,
                "NEEDS_CLARIFICATION",
                "P2",
                None,
                Some(combined_text.trim()),
                "[]",
                "{}",
                None,
            )
            .await?;
            repo::attach_inbound_message_to_ticket(&state.db, &in_wamid, &ticket.id).await?;

            let _ = repo::append_audit_log(
                &state.db,
                AuditEntry {
                    ticket_id: Some(&ticket.id),
                    actor_id: Some("yantradesk-agent"),
                    stage: "STAGE_2_ASSET_CLARIFICATION",
                    sie_model_used: Some(&sie_models_used.join("+")),
                    confidence_score: extracted.ocr_confidence,
                    rule_evaluated: Some("CONFIDENCE_OR_MULTI_ASSET_GATE"),
                    decision_summary: &clarification_reason,
                    guard_passed: None,
                    raw_json_payload: &json!({ "combined_text": combined_text }).to_string(),
                },
            )
            .await;

            let received_photo = event.media_type.as_deref() == Some("image") && event.media_path.is_some();
            let clarification_message = if received_photo {
                let next_step = if assets.is_empty() {
                    "A supervisor can now review the photo and add the equipment to your account."
                } else {
                    "We could not match the equipment from the photo. Please type the serial number so we can identify it."
                };
                format!("We received your equipment photo and saved it to ticket {}. {next_step} If you haven't already, please tell us what went wrong.", ticket.id)
            } else {
                format!(
                    "Your request is saved as ticket {}. Please send a clear photo of the equipment label showing the serial number and a short note about what went wrong. If you cannot send a photo, type the serial number and equipment model. A supervisor can review your details in the dashboard.{}",
                    ticket.id,
                    if assets.is_empty() { " The supervisor will also need to add the equipment to your account." } else { "" }
                )
            };
            let reply = comms::dispatch_guarded_reply(
                state,
                Some(&ticket.id),
                "CUSTOMER",
                &customer.phone,
                language,
                &clarification_message,
                "Clarification request; no financial commitment",
            )
            .await?;

            return Ok(OrchestratorOutcome {
                role: "CUSTOMER".into(),
                ticket_id: Some(ticket.id),
                status: "NEEDS_CLARIFICATION".into(),
                decision_summary: clarification_reason,
                outbound_messages: vec![reply],
            });
        }
    };

    // STAGE 2B: Fuzzy Spare-Part SKU Matching (SIE Reranker + Alias Fallback)
    let parts = repo::list_parts(&state.db).await?;
    let query_hint = extracted
        .part_hint
        .as_deref()
        .or(extracted.symptom.as_deref())
        .unwrap_or(&combined_text);
    let (matched_part, sku_confidence) = match_part_with_confidence(state, query_hint, &parts).await;

    let target_skus: Vec<String> = matched_part
        .as_ref()
        .map(|p| vec![p.sku.clone()])
        .unwrap_or_default();

    // STAGE 3: Contract, PM Compliance, 30-Day Repeat-Fault & Cost Split
    let contract = match asset.amc_contract_id.as_deref() {
        Some(cid) => repo::get_amc_contract(&state.db, cid).await?,
        None => None,
    };
    let clauses = match contract.as_ref() {
        Some(c) => repo::list_amc_clauses(&state.db, &c.id).await?,
        None => vec![],
    };
    let history = repo::list_service_history(&state.db, &asset.id).await?;
    let forensics = evaluate_forensics(contract.as_ref(), &history, &target_skus, Utc::now());

    let initial_warranty = forensics
        .warranty_override
        .clone()
        .unwrap_or_else(|| {
            if contract.is_some() {
                WarrantyDecision::Covered
            } else {
                WarrantyDecision::Excluded
            }
        });

    let mut part_lines = Vec::new();
    let mut approved_parts = Vec::new();
    if let Some(part) = &matched_part {
        let rate_cards = repo::list_rate_cards_for_sku(&state.db, &part.sku).await?;
        let contracted_rate = rate_cards
            .first()
            .map(|r| r.contracted_rate)
            .unwrap_or(part.customer_mrp);
        let is_excluded = part.category == "Consumable"
            || clauses.iter().any(|c| {
                c.clause_type == "EXCLUDED"
                    && c.description
                        .to_lowercase()
                        .contains(&part.part_name.to_lowercase())
            });

        part_lines.push(PartLine {
            sku: part.sku.clone(),
            qty: 1,
            customer_mrp: part.customer_mrp,
            contracted_amc_rate: contracted_rate,
            is_excluded_by_amc: is_excluded,
        });
        approved_parts.push(json!({ "sku": part.sku, "qty": 1 }));
    }

    let cost_res = compute_cost_split(
        initial_warranty,
        &part_lines,
        customer.credit_limit,
        customer.outstanding_balance,
    );

    // Match qualified technician (prefer same zone + matching skill)
    let technicians = repo::list_technicians(&state.db).await?;
    let addr_lower = customer.site_address.to_lowercase();
    let chosen_tech = technicians
        .iter()
        .find(|t| {
            t.skills_json.contains(&asset.equipment_type)
                && addr_lower.contains(&t.zone.to_lowercase())
        })
        .or_else(|| {
            technicians
                .iter()
                .find(|t| t.skills_json.contains(&asset.equipment_type))
        })
        .or_else(|| technicians.first());

    let ticket_status = if cost_res.requires_human_approval {
        "AWAITING_APPROVAL"
    } else {
        "DISPATCHED"
    };

    let warranty_str = serde_json::to_value(&cost_res.final_warranty_decision)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.to_string()));

    let ticket = repo::create_service_ticket(
        &state.db,
        &customer.id,
        Some(&asset.id),
        ticket_status,
        &forensics.severity,
        warranty_str.as_deref(),
        Some(combined_text.trim()),
        &json!(approved_parts).to_string(),
        &json!(cost_res.cost_split).to_string(),
        chosen_tech.map(|t| t.id.as_str()),
    )
    .await?;
    repo::attach_inbound_message_to_ticket(&state.db, &in_wamid, &ticket.id).await?;

    let _ = repo::append_audit_log(
        &state.db,
        AuditEntry {
            ticket_id: Some(&ticket.id),
            actor_id: Some("yantradesk-agent"),
            stage: "STAGE_3_FORENSICS_AND_DISPATCH",
            sie_model_used: Some(&state.config.sie_rerank_model),
            confidence_score: Some(sku_confidence),
            rule_evaluated: warranty_str.as_deref(),
            decision_summary: &format!(
                "Asset {} | SKU {:?} (conf {:.2}) | Status {} | Reasons: {}",
                asset.serial_no,
                target_skus,
                sku_confidence,
                ticket_status,
                forensics.reasons.join("; ")
            ),
            guard_passed: None,
            raw_json_payload: &json!({
                "forensics": forensics,
                "cost_split": cost_res,
                "assigned_tech": chosen_tech.map(|t| &t.id),
            })
            .to_string(),
        },
    )
    .await;

    let mut outbound_messages = Vec::new();
    if cost_res.requires_human_approval {
        let msg = comms::dispatch_guarded_reply(
            state,
            Some(&ticket.id),
            "CUSTOMER",
            &customer.phone,
            language,
            &format!(
                "Ticket {} created for {} ({}). Estimated customer share is ₹{:.0} ({}). Our operations supervisor is reviewing and will send your approval quote shortly.",
                ticket.id,
                asset.serial_no,
                warranty_str.as_deref().unwrap_or("REVIEW"),
                cost_res.cost_split.customer_share,
                cost_res.notes.join(" ")
            ),
            "Ticket held in AWAITING_APPROVAL; no financial commitment made yet",
        )
        .await?;
        outbound_messages.push(msg);
    } else {
        let cust_msg = comms::dispatch_guarded_reply(
            state,
            Some(&ticket.id),
            "CUSTOMER",
            &customer.phone,
            language,
            &format!(
                "Ticket {} confirmed for {} ({}). Technician {} has been dispatched.",
                ticket.id,
                asset.serial_no,
                warranty_str.as_deref().unwrap_or("COVERED"),
                chosen_tech.map(|t| t.name.as_str()).unwrap_or("assigned")
            ),
            "Covered/Callback dispatch confirmation",
        )
        .await?;
        outbound_messages.push(cust_msg);

        if let Some(tech) = chosen_tech {
            let tech_msg = comms::dispatch_guarded_reply(
                state,
                Some(&ticket.id),
                "TECHNICIAN",
                &tech.phone,
                &tech.preferred_language,
                &format!(
                    "New Job {}: {} at {}. Asset {} ({}). Parts: {:?}. Send voice note + old-part photo upon completion.",
                    ticket.id,
                    customer.company_name,
                    customer.site_address,
                    asset.serial_no,
                    asset.model_code,
                    target_skus
                ),
                "Technician dispatch instruction",
            )
            .await?;
            outbound_messages.push(tech_msg);
        }
    }

    Ok(OrchestratorOutcome {
        role: "CUSTOMER".into(),
        ticket_id: Some(ticket.id),
        status: ticket_status.into(),
        decision_summary: forensics.reasons.join("; "),
        outbound_messages,
    })
}

fn is_status_question(text: &str) -> bool {
    let words: Vec<_> = text
        .split_whitespace()
        .map(|word| word.trim_matches(|ch: char| ch.is_ascii_punctuation()))
        .collect();
    let phrase = words.join(" ").to_lowercase();
    matches!(phrase.as_str(), "status" | "status please" | "any update" | "any updates")
        || (phrase.contains("tkt-") && words.iter().any(|word| word.eq_ignore_ascii_case("status")))
        || [
            "kab theek", "kab thik", "kab tak theek", "kab tak thik", "kab tak hoga",
            "kab aayega", "kab ayega", "kab aayenge", "kitna time lagega", "कब ठीक",
            "कब तक ठीक", "when will it be fixed", "when will the technician", "repair update",
            "ticket status", "status of", "status update", "how long will the repair take",
        ]
        .iter()
        .any(|query| phrase.contains(query))
}

#[test]
fn identifies_status_questions_without_matching_fault_reports() {
    assert!(is_status_question("Kab theek hoga?"));
    assert!(is_status_question("status tkt-939ab3ea"));
    assert!(is_status_question("कब तक ठीक होगा?"));
    assert!(!is_status_question("CH-9082 status light is blinking red"));
    assert!(!is_status_question("CH-9082 outdoor relay failed"));
}

async fn reply_with_ticket_status(
    state: &AppState,
    customer: &Customer,
    event: &InboundEvent,
    text: &str,
) -> Result<OrchestratorOutcome, AppError> {
    let normalized = text.to_ascii_lowercase();
    let requested_id = normalized
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-')
        .find(|word| word.starts_with("tkt-") && word.len() > 4);
    let ticket = repo::find_customer_status_ticket(&state.db, &customer.id, requested_id).await?;
    let ticket_id = ticket.as_ref().map(|ticket| ticket.id.as_str());
    let wamid = event.wamid.clone().unwrap_or_else(|| format!("in-{}", Uuid::new_v4()));
    repo::insert_whatsapp_message(
        &state.db, &wamid, ticket_id, "CUSTOMER", &customer.phone, "INBOUND",
        event.media_type.as_deref(), None, None, Some(text), None, Some("NOT_APPLICABLE"),
    )
    .await?;

    let message = if let Some(ticket) = &ticket {
        let update = match ticket.status.as_str() {
            "DISPATCHED" => "A technician has been assigned. We do not have a confirmed arrival or repair time yet.",
            "AWAITING_APPROVAL" => "The repair is awaiting supervisor approval. There is no confirmed repair time yet.",
            "NEEDS_CLARIFICATION" => "We need the equipment serial number or a clear photo of the serial plate before we can proceed.",
            "QC_PENDING" | "BILL_DISPUTED" => "The technician has reported the work. The service team is reviewing the job.",
            "CLOSED" => "This service ticket is closed.",
            "REJECTED" => "The supervisor declined the repair request.",
            _ => "The ticket is under review. We do not have a confirmed repair time yet.",
        };
        format!("Update for ticket {}. {update}", ticket.id)
    } else if let Some(id) = requested_id {
        format!("I could not find ticket {id} on your account. Please check the ticket number.")
    } else {
        "I could not find a service ticket for your account. If you need a repair, send the equipment serial number and describe the fault.".into()
    };

    let reply = comms::dispatch_guarded_reply(
        state, ticket_id, "CUSTOMER", &customer.phone,
        customer_reply_language(text, None, &customer.preferred_language), &message,
        "Customer ticket status update; do not invent a time or make a commitment",
    )
    .await?;
    Ok(OrchestratorOutcome {
        role: "CUSTOMER".into(),
        ticket_id: ticket_id.map(str::to_owned),
        status: ticket.as_ref().map_or("NO_TICKET", |ticket| ticket.status.as_str()).into(),
        decision_summary: "Answered customer status question from existing ticket records".into(),
        outbound_messages: vec![reply],
    })
}

fn resolve_customer_asset<'a>(
    assets: &'a [Asset],
    serial_hint: Option<&str>,
    ocr_confidence: Option<f64>,
) -> Result<&'a Asset, String> {
    if let Some(conf) = ocr_confidence {
        if conf < 0.70 {
            return Err(format!(
                "serial plate OCR confidence is too low ({conf:.2} < 0.70)"
            ));
        }
    }

    if let Some(serial) = serial_hint {
        if let Some(found) = assets
            .iter()
            .find(|a| a.serial_no.eq_ignore_ascii_case(serial.trim()))
        {
            return Ok(found);
        }
    }

    if assets.len() == 1 {
        return Ok(&assets[0]);
    }

    if assets.is_empty() {
        return Err("no equipment assets are registered on your account".into());
    }

    let serials: Vec<&str> = assets.iter().map(|a| a.serial_no.as_str()).collect();
    Err(format!(
        "you have {} assets on site ({}) and the serial number was unclear",
        assets.len(),
        serials.join(", ")
    ))
}

fn customer_reply_language<'a>(text: &str, detected: Option<&str>, preferred: &'a str) -> &'a str {
    match detected {
        Some("en") => return "en",
        Some("hi") => return "hi",
        Some("mr") => return "mr",
        Some("ta") => return "ta",
        _ => {}
    }
    if text.chars().any(|ch| ('\u{0b80}'..='\u{0bff}').contains(&ch)) {
        return "ta";
    }
    let lower = text.to_ascii_lowercase();
    if text.chars().any(|ch| ('\u{0900}'..='\u{097f}').contains(&ch)) {
        return if preferred == "mr" { "mr" } else { "hi" };
    }
    if lower.split(|ch: char| !ch.is_ascii_alphabetic()).any(|word| {
        matches!(word, "namaste" | "kab" | "hoga" | "nahi" | "hai" | "gaya" | "gayi" | "bhejo" | "theek")
    }) {
        return "hi";
    }
    if text.chars().any(|ch| ch.is_ascii_alphabetic()) { "en" } else { preferred }
}

async fn extract_intake_fields(state: &AppState, text: &str) -> ExtractedIntake {
    if state.llm.has_api_key().await {
        let sys = "Extract JSON from customer equipment breakdown message: {\"serial_no\": string|null, \"symptom\": string, \"part_hint\": string|null, \"ocr_confidence\": number|null, \"language\": \"en\"|\"hi\"|\"mr\"|\"ta\"|null}. Use the language of the customer's own message (hi for Hinglish). Ignore the language of generated image and document descriptions. Return ONLY valid JSON.";
        if let Ok(raw) = state.llm.complete(sys, text, true).await {
            if let Ok(parsed) = serde_json::from_str::<ExtractedIntake>(&raw) {
                return parsed;
            }
        }
    }

    // Deterministic regex-free fallback for offline testing
    let upper = text.to_uppercase();
    let serial_no = ["CH-9082", "CH-4410", "DG-101", "DG-102", "DG-103"]
        .into_iter()
        .find(|s| upper.contains(s))
        .map(|s| s.to_string());

    ExtractedIntake {
        serial_no,
        symptom: Some(text.to_string()),
        part_hint: Some(text.to_string()),
        ocr_confidence: None,
        language: None,
    }
}

async fn match_part_with_confidence(
    state: &AppState,
    query: &str,
    parts: &[PartCatalogItem],
) -> (Option<PartCatalogItem>, f64) {
    if parts.is_empty() {
        return (None, 0.0);
    }

    if state.sie.has_api_key().await {
        let items: Vec<SieItem> = parts
            .iter()
            .map(|p| SieItem {
                id: Some(p.sku.clone()),
                text: Some(format!("{} ({}) - {}", p.part_name, p.sku, p.aliases_text)),
                ..Default::default()
            })
            .collect();
        if let Ok((scores, _)) = state
            .sie
            .score(
                &state.config.sie_rerank_model,
                SieItem {
                    text: Some(query.to_string()),
                    ..Default::default()
                },
                items,
                None,
            )
            .await
        {
            if let Some(best) = scores.first() {
                if let Some(id) = &best.item_id {
                    if let Some(p) = parts.iter().find(|p| &p.sku == id) {
                        return (Some(p.clone()), best.score);
                    }
                }
            }
        }
    }

    // Local alias overlap fallback
    let q = query.to_lowercase();
    let mut best_part: Option<PartCatalogItem> = None;
    let mut best_score = 0.0_f64;

    for p in parts {
        let mut hits = 0_usize;
        for alias in p.aliases_text.split(',') {
            let a = alias.trim().to_lowercase();
            if !a.is_empty() && q.contains(&a) {
                hits += 1;
            }
        }
        if q.contains(&p.sku.to_lowercase()) || q.contains(&p.part_name.to_lowercase()) {
            hits += 2;
        }
        let score = (hits as f64 * 0.45).min(0.95);
        if score > best_score {
            best_score = score;
            best_part = Some(p.clone());
        }
    }

    (best_part, best_score)
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::db::models::{AmcContract, ServiceHistory, WarrantyDecision};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicsReport {
    pub severity: String,
    pub pm_overdue: bool,
    pub pm_overdue_days: i64,
    pub repeat_fault: bool,
    pub repeat_fault_history_id: Option<String>,
    pub warranty_override: Option<WarrantyDecision>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ReplacedPartRef {
    sku: String,
}

pub fn evaluate_forensics(
    contract: Option<&AmcContract>,
    history: &[ServiceHistory],
    target_skus: &[String],
    now: DateTime<Utc>,
) -> ForensicsReport {
    let mut reasons = Vec::new();
    let mut pm_overdue = false;
    let mut pm_overdue_days = 0_i64;
    let mut repeat_fault = false;
    let mut repeat_fault_history_id = None;
    let mut warranty_override = None;

    // 1. SLA Penalty Risk Escalation
    let severity = match contract {
        Some(c) if c.sla_response_hours <= 4 => {
            reasons.push(format!(
                "Escalated to P1_SLA_RISK (SLA {}h, penalty ₹{}/hr)",
                c.sla_response_hours, c.sla_penalty_per_hr
            ));
            "P1_SLA_RISK".to_string()
        }
        _ => "P2".to_string(),
    };

    // 2. 30-Day Repeat-Fault Forensics (takes precedence over PM voiding for rework)
    if !target_skus.is_empty() {
        for entry in history {
            if entry.service_type != "BREAKDOWN" {
                continue;
            }
            if let Ok(completed_at) = DateTime::parse_from_rfc3339(&entry.completed_at) {
                let age_days = (now - completed_at.with_timezone(&Utc)).num_days();
                if (0..=30).contains(&age_days) {
                    let replaced: Vec<ReplacedPartRef> =
                        serde_json::from_str(&entry.parts_replaced_json).unwrap_or_default();
                    let matched = replaced
                        .iter()
                        .any(|p| target_skus.iter().any(|t| t == &p.sku));
                    if matched {
                        repeat_fault = true;
                        repeat_fault_history_id = Some(entry.id.clone());
                        warranty_override = Some(WarrantyDecision::RepeatFaultCallback);
                        reasons.push(format!(
                            "Repeat fault detected: same SKU replaced {} days ago (history {})",
                            age_days, entry.id
                        ));
                        break;
                    }
                }
            }
        }
    }

    // 3. Preventive Maintenance (PM) Compliance Check
    if let Some(c) = contract {
        let latest_pm = history
            .iter()
            .filter(|h| h.service_type == "PM")
            .filter_map(|h| {
                DateTime::parse_from_rfc3339(&h.completed_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            })
            .max();

        match latest_pm {
            Some(last_pm) => {
                let days_since_pm = (now - last_pm).num_days();
                if days_since_pm > c.pm_interval_days {
                    pm_overdue = true;
                    pm_overdue_days = days_since_pm - c.pm_interval_days;
                    if warranty_override.is_none() {
                        warranty_override = Some(WarrantyDecision::VoidPmSkipped);
                    }
                    reasons.push(format!(
                        "PM overdue by {} days (last PM {} days ago, limit {} days)",
                        pm_overdue_days, days_since_pm, c.pm_interval_days
                    ));
                }
            }
            None => {
                pm_overdue = true;
                pm_overdue_days = c.pm_interval_days;
                if warranty_override.is_none() {
                    warranty_override = Some(WarrantyDecision::VoidPmSkipped);
                }
                reasons.push("No Preventive Maintenance (PM) record found on asset".to_string());
            }
        }
    }

    ForensicsReport {
        severity,
        pm_overdue,
        pm_overdue_days,
        repeat_fault,
        repeat_fault_history_id,
        warranty_override,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn sample_contract() -> AmcContract {
        let now = Utc::now();
        AmcContract {
            id: "amc-1".into(),
            contract_no: "AMC-01".into(),
            customer_id: "cust-1".into(),
            start_date: (now - Duration::days(100)).to_rfc3339(),
            end_date: (now + Duration::days(265)).to_rfc3339(),
            sla_response_hours: 4,
            sla_penalty_per_hr: 5000.0,
            pm_interval_days: 90,
            raw_pdf_path: None,
            created_at: now.to_rfc3339(),
        }
    }

    #[test]
    fn test_pm_overdue_voids_warranty() {
        let now = Utc::now();
        let contract = sample_contract();
        let history = vec![ServiceHistory {
            id: "h-1".into(),
            asset_id: "a-1".into(),
            ticket_id: None,
            service_type: "PM".into(),
            fault_summary: "Routine PM".into(),
            parts_replaced_json: "[]".into(),
            technician_id: None,
            completed_at: (now - Duration::days(132)).to_rfc3339(),
        }];

        let report = evaluate_forensics(Some(&contract), &history, &["SKU-RLY-440".into()], now);
        assert_eq!(report.severity, "P1_SLA_RISK");
        assert!(report.pm_overdue);
        assert_eq!(report.pm_overdue_days, 42);
        assert_eq!(report.warranty_override, Some(WarrantyDecision::VoidPmSkipped));
    }

    #[test]
    fn test_repeat_fault_within_30_days_triggers_callback() {
        let now = Utc::now();
        let contract = sample_contract();
        let history = vec![
            ServiceHistory {
                id: "h-pm".into(),
                asset_id: "a-1".into(),
                ticket_id: None,
                service_type: "PM".into(),
                fault_summary: "Routine PM".into(),
                parts_replaced_json: "[]".into(),
                technician_id: None,
                completed_at: (now - Duration::days(20)).to_rfc3339(),
            },
            ServiceHistory {
                id: "h-bd".into(),
                asset_id: "a-1".into(),
                ticket_id: None,
                service_type: "BREAKDOWN".into(),
                fault_summary: "Capacitor".into(),
                parts_replaced_json: r#"[{"sku":"SKU-CAP-220","qty":1}]"#.into(),
                technician_id: None,
                completed_at: (now - Duration::days(14)).to_rfc3339(),
            },
        ];

        let report = evaluate_forensics(Some(&contract), &history, &["SKU-CAP-220".into()], now);
        assert!(report.repeat_fault);
        assert!(!report.pm_overdue);
        assert_eq!(
            report.warranty_override,
            Some(WarrantyDecision::RepeatFaultCallback)
        );
    }
}

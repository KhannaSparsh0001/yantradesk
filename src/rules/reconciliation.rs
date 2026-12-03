use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::db::models::{QcStatus, VendorRateCard};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartQty {
    pub sku: String,
    pub qty: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorBilledPart {
    pub sku: String,
    pub qty: i64,
    pub unit_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconciliationReport {
    pub qc_status: QcStatus,
    pub discrepancy_amount: f64,
    pub payment_hold: bool,
    pub reasons: Vec<String>,
}

pub fn reconcile_three_way(
    approved: &[PartQty],
    tech_consumed: &[PartQty],
    old_part_photo_present: bool,
    vendor_billed: &[VendorBilledPart],
    rate_cards: &[VendorRateCard],
    is_duplicate_invoice: bool,
) -> ReconciliationReport {
    let mut reasons = Vec::new();
    let mut discrepancy_amount = 0.0_f64;

    if is_duplicate_invoice {
        return ReconciliationReport {
            qc_status: QcStatus::DuplicateInvoice,
            discrepancy_amount: vendor_billed
                .iter()
                .map(|b| (b.qty as f64) * b.unit_rate)
                .sum(),
            payment_hold: true,
            reasons: vec!["Duplicate vendor invoice number detected.".into()],
        };
    }

    if !tech_consumed.is_empty() && !old_part_photo_present {
        reasons.push("Missing mandatory old-part replacement photo proof from technician.".into());
        return ReconciliationReport {
            qc_status: QcStatus::MissingProof,
            discrepancy_amount: 0.0,
            payment_hold: true,
            reasons,
        };
    }

    let approved_map: HashMap<&str, i64> =
        approved.iter().map(|p| (p.sku.as_str(), p.qty)).collect();
    let consumed_map: HashMap<&str, i64> = tech_consumed
        .iter()
        .map(|p| (p.sku.as_str(), p.qty))
        .collect();
    let rate_map: HashMap<&str, f64> = rate_cards
        .iter()
        .map(|r| (r.sku.as_str(), r.contracted_rate))
        .collect();

    let mut has_qty_mismatch = false;
    let mut has_rate_variance = false;

    // Verify technician did not consume more than approved
    for (sku, &consumed_qty) in &consumed_map {
        let app_qty = *approved_map.get(sku).unwrap_or(&0);
        if consumed_qty > app_qty {
            has_qty_mismatch = true;
            reasons.push(format!(
                "Tech consumed {} x {} exceeds approved qty {}",
                consumed_qty, sku, app_qty
            ));
        }
    }

    // Verify vendor billed qty <= tech consumed qty AND unit_rate <= contracted_rate
    for billed in vendor_billed {
        let consumed_qty = *consumed_map.get(billed.sku.as_str()).unwrap_or(&0);
        let contracted_rate = rate_map.get(billed.sku.as_str()).copied();

        if billed.qty > consumed_qty {
            has_qty_mismatch = true;
            let extra_qty = billed.qty - consumed_qty;
            let overcharge = (extra_qty as f64) * billed.unit_rate;
            discrepancy_amount += overcharge;
            reasons.push(format!(
                "QTY_MISMATCH on {}: vendor billed {}, tech consumed {} (overcharge ₹{:.2})",
                billed.sku, billed.qty, consumed_qty, overcharge
            ));
        }

        match contracted_rate {
            Some(rate) if billed.unit_rate > rate => {
                has_rate_variance = true;
                let valid_qty = billed.qty.min(consumed_qty).max(0);
                let rate_diff = (billed.unit_rate - rate) * (valid_qty as f64);
                discrepancy_amount += rate_diff;
                reasons.push(format!(
                    "RATE_VARIANCE on {}: billed ₹{:.2}/unit vs contracted ₹{:.2}/unit (overcharge ₹{:.2})",
                    billed.sku, billed.unit_rate, rate, rate_diff
                ));
            }
            None => {
                has_rate_variance = true;
                let uncontracted = (billed.qty.min(consumed_qty).max(0) as f64) * billed.unit_rate;
                discrepancy_amount += uncontracted;
                reasons.push(format!(
                    "SKU {} not found on vendor contracted rate card",
                    billed.sku
                ));
            }
            _ => {}
        }
    }

    let qc_status = if has_qty_mismatch {
        QcStatus::QtyMismatch
    } else if has_rate_variance {
        QcStatus::RateVariance
    } else {
        QcStatus::Passed
    };

    let payment_hold = qc_status != QcStatus::Passed;

    ReconciliationReport {
        qc_status,
        discrepancy_amount,
        payment_hold,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rate_card() -> Vec<VendorRateCard> {
        vec![VendorRateCard {
            id: "rc-1".into(),
            vendor_id: "vend-001".into(),
            vendor_name: "Mahalaxmi Spares".into(),
            vendor_phone: "+919840011101".into(),
            vendor_language: "hi".into(),
            sku: "SKU-RLY-440".into(),
            contracted_rate: 3100.0,
            lead_time_hours: 4,
        }]
    }

    #[test]
    fn test_vendor_qty_mismatch_and_rate_variance_case_5() {
        // Case 5 from PRD: Approved 1 relay, Tech used 1 relay, Vendor billed 2 relays @ ₹4,200 (contracted ₹3,100)
        // Expected discrepancy = 1 * 4200 (extra qty) + 1 * (4200 - 3100) (rate variance) = ₹5,300
        let report = reconcile_three_way(
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            true,
            &[VendorBilledPart {
                sku: "SKU-RLY-440".into(),
                qty: 2,
                unit_rate: 4200.0,
            }],
            &sample_rate_card(),
            false,
        );

        assert!(report.payment_hold);
        assert_eq!(report.qc_status, QcStatus::QtyMismatch);
        assert_eq!(report.discrepancy_amount, 5300.0);
        assert_eq!(report.reasons.len(), 2);
    }

    #[test]
    fn test_missing_photo_proof_holds_payment() {
        let report = reconcile_three_way(
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            false,
            &[VendorBilledPart {
                sku: "SKU-RLY-440".into(),
                qty: 1,
                unit_rate: 3100.0,
            }],
            &sample_rate_card(),
            false,
        );

        assert!(report.payment_hold);
        assert_eq!(report.qc_status, QcStatus::MissingProof);
    }

    #[test]
    fn test_clean_three_way_match_passes() {
        let report = reconcile_three_way(
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            &[PartQty {
                sku: "SKU-RLY-440".into(),
                qty: 1,
            }],
            true,
            &[VendorBilledPart {
                sku: "SKU-RLY-440".into(),
                qty: 1,
                unit_rate: 3100.0,
            }],
            &sample_rate_card(),
            false,
        );

        assert!(!report.payment_hold);
        assert_eq!(report.qc_status, QcStatus::Passed);
        assert_eq!(report.discrepancy_amount, 0.0);
    }
}

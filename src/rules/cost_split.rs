use serde::{Deserialize, Serialize};

use crate::db::models::{CostSplit, WarrantyDecision};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartLine {
    pub sku: String,
    pub qty: i64,
    pub customer_mrp: f64,
    pub contracted_amc_rate: f64,
    pub is_excluded_by_amc: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostSplitResult {
    pub final_warranty_decision: WarrantyDecision,
    pub cost_split: CostSplit,
    pub requires_human_approval: bool,
    pub credit_limit_exceeded: bool,
    pub notes: Vec<String>,
}

pub fn compute_cost_split(
    initial_decision: WarrantyDecision,
    lines: &[PartLine],
    credit_limit: f64,
    outstanding_balance: f64,
) -> CostSplitResult {
    let mut split = CostSplit::default();
    let mut notes = Vec::new();
    let mut final_decision = initial_decision.clone();

    match initial_decision {
        WarrantyDecision::RepeatFaultCallback => {
            notes.push("Repeat fault within 30 days: ₹0 customer & vendor billing (rework).".into());
            return CostSplitResult {
                final_warranty_decision: WarrantyDecision::RepeatFaultCallback,
                cost_split: split,
                requires_human_approval: false,
                credit_limit_exceeded: false,
                notes,
            };
        }
        WarrantyDecision::VoidPmSkipped | WarrantyDecision::Excluded => {
            for line in lines {
                split.customer_share += (line.qty as f64) * line.customer_mrp;
            }
            notes.push(format!(
                "Warranty {:?}: full ₹{:.2} billed to customer.",
                initial_decision, split.customer_share
            ));
        }
        WarrantyDecision::Covered | WarrantyDecision::PartialSplit => {
            for line in lines {
                if line.is_excluded_by_amc {
                    split.customer_share += (line.qty as f64) * line.customer_mrp;
                    notes.push(format!(
                        "Excluded item {} billed to customer (₹{:.2}).",
                        line.sku,
                        (line.qty as f64) * line.customer_mrp
                    ));
                } else {
                    split.amc_share += (line.qty as f64) * line.contracted_amc_rate;
                }
            }
            if split.customer_share > 0.0 && split.amc_share > 0.0 {
                final_decision = WarrantyDecision::PartialSplit;
            } else if split.customer_share > 0.0 {
                final_decision = WarrantyDecision::Excluded;
            }
        }
    }

    let credit_limit_exceeded = (outstanding_balance + split.customer_share) > credit_limit;
    if credit_limit_exceeded {
        notes.push(format!(
            "Credit limit exceeded: balance ₹{:.2} + quote ₹{:.2} > limit ₹{:.2}.",
            outstanding_balance, split.customer_share, credit_limit
        ));
    }

    let requires_human_approval = split.customer_share > 0.0
        || matches!(
            final_decision,
            WarrantyDecision::VoidPmSkipped
                | WarrantyDecision::Excluded
                | WarrantyDecision::PartialSplit
        );

    CostSplitResult {
        final_warranty_decision: final_decision,
        cost_split: split,
        requires_human_approval,
        credit_limit_exceeded,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partial_split_covered_relay_plus_excluded_gas() {
        let lines = vec![
            PartLine {
                sku: "SKU-RLY-440".into(),
                qty: 1,
                customer_mrp: 4200.0,
                contracted_amc_rate: 3100.0,
                is_excluded_by_amc: false,
            },
            PartLine {
                sku: "SKU-GAS-R410".into(),
                qty: 1,
                customer_mrp: 8500.0,
                contracted_amc_rate: 6500.0,
                is_excluded_by_amc: true,
            },
        ];

        let res = compute_cost_split(WarrantyDecision::Covered, &lines, 100000.0, 10000.0);
        assert_eq!(res.final_warranty_decision, WarrantyDecision::PartialSplit);
        assert_eq!(res.cost_split.amc_share, 3100.0);
        assert_eq!(res.cost_split.customer_share, 8500.0);
        assert!(res.requires_human_approval);
        assert!(!res.credit_limit_exceeded);
    }

    #[test]
    fn test_repeat_fault_zero_billing() {
        let lines = vec![PartLine {
            sku: "SKU-CAP-220".into(),
            qty: 1,
            customer_mrp: 1800.0,
            contracted_amc_rate: 1100.0,
            is_excluded_by_amc: false,
        }];
        let res = compute_cost_split(
            WarrantyDecision::RepeatFaultCallback,
            &lines,
            5000.0,
            4000.0,
        );
        assert_eq!(res.cost_split.customer_share, 0.0);
        assert_eq!(res.cost_split.amc_share, 0.0);
        assert!(!res.requires_human_approval);
    }
}

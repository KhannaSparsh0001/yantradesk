# YantraDesk — Pending & Re-Test Playbook

> **Scope:** Contains **only** the tests that failed in `docs/testing-verify-4.md` or have not been verified yet (Levels 2, 4, and Level 5 Cases 1–4 already passed and are omitted).

---

## 0. Pre-Flight (Restart Backend & Clean DB)

Stop `cargo run` (`Ctrl+C`) so the updated `25 MB` `DefaultBodyLimit` and `POST /vendors` route are active, optionally reset the DB so open `tech-001` tickets don't collide, then restart:

```powershell

Remove-Item yantradesk.db* -ErrorAction SilentlyContinue ; Remove-Item -Recurse -Force storage\media\* -ErrorAction SilentlyContinue ; Remove-Item -Recurse -Force storage\contracts\* -ErrorAction SilentlyContinue
cargo run

```

*(Note: Keep `WHATSAPP_ALLOWED_NUMBERS` set to your own test number(s) in `.env` if the Baileys WhatsApp bridge is connected.)*

---

## 1. Level 5 (Case 5 Re-Test) — 3-Way QC Fraud Hold (`₹5,300`)

In `testing-verify-4.md`, Case 5 hit `MISSING_PROOF` (`old_part_photo_path: null`) on `tkt-a8b33841`. Run on a clean DB and wait a few seconds after `5a` for SIE Vision (`Qwen/Qwen3.5-4B`) before `5b`:

```powershell

.\scripts\verify_5_cases.ps1

```

* **Expected:** Case 5 returns `status: "BILL_DISPUTED"` with **`discrepancy_amount: 5300`** and **`old_part_photo_path`** populated (not `MISSING_PROOF`).

  \
PS C:\users\khanna\projects\inferathon> .\scripts\verify_5_cases

=== 0. Supervisor Login ===
Logged in as: Vikram Deshmukh (Ops Supervisor)

=== Case 1: Happy Path + Fuzzy Match (CH-9082, Hindi) ===
{
    "role":  "CUSTOMER",
    "ticket_id":  "tkt-34ecee9e",
    "status":  "DISPATCHED",
    "decision_summary":  "Escalated to P1_SLA_RISK (SLA 4h, penalty â¹5000/hr)",
    "outbound_messages":  [
                              "à¤à¤¿à¤à¤ tkt-34ecee9e CH-9082 (COVERED) à¤à¥ à¤²à¤¿à¤ à¤à¤¨à¥à¤«à¤°à¥à¤® à¤¹à¥ à¤à¤¯à¤¾ à¤¹à¥à¥¤ à¤¤à¤à¤¨à¥à¤¶à¤¿à¤¯à¤¨ à¤¸à¥à¤°à¥à¤¶ à¤ªà¤¾à¤à¤¿à¤² à¤à¥ à¤°à¤µà¤¾à¤¨à¤¾ à¤à¤° à¤¦à¤¿à¤¯à¤¾ à¤à¤¯à¤¾ à¤¹à¥à¥¤",
                              "à¤¨à¤µà¥à¤¨ à¤à¥à¤¬ tkt-34ecee9e: à¤¸à¤¹à¥à¤¯à¤¾à¤¦à¥à¤°à¥ à¤à¥à¤²à¥à¤¡ à¤¸à¥à¤à¥à¤°à¥à¤ à¤ªà¥à¤°à¤¾. à¤²à¤¿., à¤ªà¥à¤²à¥à¤ à¥§à¥ª, à¤à¤®à¤à¤¯à¤¡à¥à¤¸à¥ à¤¤à¤³à¥à¤à¤¾, à¤¨à¤µà¥ à¤®à¥à¤à¤¬à¤. à¥²à¤¸à¥à¤ CH-9082 (VOLTAS-CH-50T). à¤ªà¤¾à¤°à¥à¤à¥à¤¸: [\"SKU-RLY-440\"]. à¤à¤¾à¤® à¤ªà¥à¤°à¥à¤£ à¤à¤¾à¤²à¥à¤¯à¤¾à¤µà¤° à¤µà¥à¤¹à¥à¤à¤¸ à¤¨à¥à¤ + à¤à¥à¤¨à¥à¤¯à¤¾ à¤­à¤¾à¤à¤¾à¤à¤¾ à¤«à¥à¤à¥ à¤ªà¤¾à¤ à¤µà¤¾."
                          ]
}

=== Case 2: Ambiguity Gate (Multi-Asset DG Set, Marathi, No Guessing) ===
{
    "role":  "CUSTOMER",
    "ticket_id":  "tkt-f2bc3d71",
    "status":  "NEEDS_CLARIFICATION",
    "decision_summary":  "you have 3 assets on site (DG-101, DG-102, DG-103) and the serial number was unclear",
    "outbound_messages":  [
                              "à¤Î¼à¤¹à¤¾à¤²à¤¾ à¤¤à¥à¤®à¤à¥ à¤µà¤¿à¤¨à¤à¤¤à¥ (tkt-f2bc3d71) à¤ªà¥à¤°à¤¾à¤ªà¥à¤¤ à¤à¤¾à¤²à¥ à¤à¤¹à¥, à¤ªà¤°à¤à¤¤à¥ à¤¤à¥à¤®à¤à¥à¤¯à¤¾ à¤¸à¤¾à¤à¤à¤µà¤° à¥© à¤\u0085à¤¸à¥à¤à¥à¤¸ (DG-101, DG-102, DG-103) à¤à¤¹à¥à¤¤ à¤à¤£à¤¿ à¤\u0085à¤¨à¥à¤à¥à¤°à¤®à¤¾à¤à¤ (à¤¸à¤¿à¤°à¤¿à¤¯à¤² à¤¨à¤à¤¬à¤°) à¤¸à¥à¤ªà¤·à¥à¤ à¤¨à¤µà¥à¤¹à¤¤à¤¾. à¤à¥à¤ªà¤¯à¤¾ à¤à¤ªà¤à¤°à¤£à¤¾à¤à¥à¤¯à¤¾ à¤¸à¤¿à¤°à¤¿à¤¯à¤² à¤ªà¥à¤²à¥à¤à¤à¤¾ à¤¸à¥à¤ªà¤·à¥à¤ à¤«à¥à¤à¥ à¤à¤¿à¤à¤µà¤¾ à¤\u0085à¤à¥à¤ à¤\u0085à¤¸à¥à¤ à¤à¤¯à¤¡à¥à¤¸à¤¹ à¤à¤¤à¥à¤¤à¤° à¤¦à¥à¤¯à¤¾."
                          ]
}

=== Case 3: PM-Overdue Rule Hold + HITL Approval (CH-4410) ===
{
    "role":  "CUSTOMER",
    "ticket_id":  "tkt-ca86abfa",
    "status":  "AWAITING_APPROVAL",
    "decision_summary":  "Escalated to P1_SLA_RISK (SLA 4h, penalty â¹4000/hr); PM overdue by 42 days (last PM 132 days ago, limit 90 days)",
    "outbound_messages":  [
                              "Ticket tkt-ca86abfa created for CH-4410 (VOID_PM_SKIPPED). Estimated customer share is â¹4200 (Warranty VoidPmSkipped: full â¹4200.00 billed to customer.). Our operations supervisor is reviewing and will send your approval quote shortly."
                          ]
}

--- Approving Case 3 as Supervisor ---
{
    "id":  "tkt-ca86abfa",
    "customer_id":  "cust-003",
    "asset_id":  "ast-005",
    "status":  "DISPATCHED",
    "severity":  "P1_SLA_RISK",
    "warranty_decision":  "VOID_PM_SKIPPED",
    "fault_summary":  "CH-4410 chiller overload relay failed",
    "approved_parts_json":  "[{\"qty\":1,\"sku\":\"SKU-RLY-440\"}]",
    "cost_split_json":  "{\"amc_share\":0.0,\"customer_share\":4200.0,\"oem_share\":0.0}",
    "assigned_tech_id":  "tech-003",
    "human_approval_id":  "sup-001",
    "created_at":  "2026-12-07T17:50:50.101041+00:00",
    "updated_at":  "2026-12-07T17:50:50.767988600+00:00"
}

=== Case 4: 30-Day Repeat-Fault Forensics (CH-9082 Capacitor) ===
{
    "role":  "CUSTOMER",
    "ticket_id":  "tkt-b36b2a30",
    "status":  "DISPATCHED",
    "decision_summary":  "Escalated to P1_SLA_RISK (SLA 4h, penalty â¹5000/hr); Repeat fault detected: same SKU replaced 14 days ago (history hist-002)",
    "outbound_messages":  [
                              "à¤à¤¿à¤à¤ tkt-b36b2a30 CH-9082 (REPEAT_FAULT_CALLBACK) à¤à¥ à¤²à¤¿à¤ à¤à¤¨à¥à¤«à¤°à¥à¤® à¤¹à¥ à¤à¤¯à¤¾ à¤¹à¥à¥¤ à¤¤à¤à¤¨à¥à¤¶à¤¿à¤¯à¤¨ à¤¸à¥à¤°à¥à¤¶ à¤ªà¤¾à¤à¤¿à¤² à¤à¥ à¤°à¤µà¤¾à¤¨à¤¾ à¤à¤° à¤¦à¤¿à¤¯à¤¾ à¤à¤¯à¤¾ à¤¹à¥à¥¤",
                              "à¤¨à¤µà¥à¤¨ à¤à¥à¤¬ tkt-b36b2a30: à¤¸à¤¹à¥à¤¯à¤¾à¤¦à¥à¤°à¥ à¤à¥à¤²à¥à¤¡ à¤¸à¥à¤à¥à¤°à¥à¤ à¤ªà¥à¤°à¤¾à¤¯à¤µà¥à¤¹à¥à¤ à¤²à¤¿à¤®à¤¿à¤à¥à¤¡, à¤ªà¥à¤²à¥à¤ à¥§à¥ª, à¤à¤®à¤à¤¯à¤¡à¥à¤¸à¥ à¤¤à¤³à¥à¤à¤¾, à¤¨à¤µà¥ à¤®à¥à¤à¤¬à¤. à¥²à¤¸à¥à¤ CH-9082 (VOLTAS-CH-50T). à¤ªà¤¾à¤°à¥à¤à¥à¤¸: [\"SKU-CAP-220\"]. à¤à¤¾à¤® à¤ªà¥à¤°à¥à¤£ à¤à¤¾à¤²à¥à¤¯à¤¾à¤µà¤° à¤µà¥à¤¹à¥à¤à¤¸ à¤¨à¥à¤ + à¤à¥à¤¨à¥à¤¯à¤¾ à¤­à¤¾à¤à¤¾à¤à¤¾ à¤«à¥à¤à¥ à¤ªà¤¾à¤ à¤µà¤¾."
                          ]
}

=== Case 5: 3-Way QC & Vendor Invoice Fraud Hold ===
5a. Generating sample old-part proof image & logging Technician completion via /whatsapp/inbound...
{"status":"accepted","wamid":"wa-b3c94eb0-45d3-4732-a545-baaf66c5eb6a"}
5b. Vendor submits inflated invoice (2 relays @ 4200 vs contracted 3100)...
{
    "role":  "VENDOR",
    "ticket_id":  "tkt-b36b2a30",
    "status":  "BILL_DISPUTED",
    "decision_summary":  "QTY_MISMATCH on SKU-RLY-440: vendor billed 2, tech consumed 0 (overcharge â¹8400.00); RATE_VARIANCE on SKU-RLY-440: billed â¹4200.00/unit vs contracted â¹3100.00/unit (overcharge â¹0.00)",
    "outbound_messages":  [
                              "à¤à¤¿à¤à¤ tkt-b36b2a30 (à¤à¤¨à¤µà¥à¤à¤¸ INV-2026-991) à¤à¥ à¤²à¤¿à¤ à¤µà¤¿à¤µà¤¾à¤¦ à¤¸à¥à¤à¤¨à¤¾ (DISPUTE NOTICE): QTY_MISMATCH (à¤\u0085à¤à¤¤à¤°: â¹8400.00) à¤à¥ à¤à¤¾à¤°à¤£ à¤­à¥à¤à¤¤à¤¾à¤¨ à¤°à¥à¤ (HELD) à¤¦à¤¿à¤¯à¤¾ à¤à¤¯à¤¾ à¤¹à¥à¥¤ à¤µà¤¿à¤µà¤°à¤£: SKU-RLY-440 à¤ªà¤° QTY_MISMATCH: à¤µà¥à¤à¤¡à¤° à¤¨à¥ 2 à¤¬à¤¿à¤² à¤à¤¿à¤, à¤¤à¤à¤¨à¥à¤ à¤¨à¥ 0 à¤à¤ªà¤¯à¥à¤ à¤à¤¿à¤ (à¤\u0085à¤¤à¤¿à¤°à¤¿à¤à¥à¤¤ à¤¶à¥à¤²à¥à¤ â¹8400.00); SKU-RLY-440 à¤ªà¤° RATE_VARIANCE: â¹4200.00/unit à¤¬à¤¿à¤² à¤à¤¿à¤¯à¤¾ à¤à¤¯à¤¾ à¤¬à¤¨à¤¾à¤® à¤\u0085à¤¨à¥à¤¬à¤à¤§à¤¿à¤¤ â¹3100.00/unit (à¤\u0085à¤¤à¤¿à¤°à¤¿à¤à¥à¤¤ à¤¶à¥à¤²à¥à¤ â¹0.00)à¥¤"
                          ]
}

=== Checking QC Disputes & Audit Feed ===
Active QC Disputes: 1
{
    "id":  "qc-daa48373",
    "ticket_id":  "tkt-b36b2a30",
    "po_id":  null,
    "tech_consumed_parts_json":  "[{\"qty\":1,\"sku\":\"SKU-RLY-440\"}]",
    "old_part_photo_path":  null,
    "vendor_invoice_no":  "INV-2026-991",
    "vendor_billed_parts_json":  "[]",
    "qc_status":  "PENDING",
    "discrepancy_amount":  0.0,
    "payment_hold_reason":  null,
    "created_at":  "2026-12-07T17:51:15.646624500+00:00",
    "updated_at":  "2026-12-07T17:51:18.567782100+00:00"

---

## 2. Level 6 & Level 7 — Automated Script (SIE Models + Clean Closure)

In `testing-verify-4.md`, Level 6 returned `QTY_MISMATCH` because Step 1 wasn't run before submitting `INV-2026-CLEAN-01`, and Level 7 had no script. Run:

```powershell

.\scripts\verify_level_6_and_7.ps1

```

* **Expected:**

  * **Level 7a–7b:** `Qwen/Qwen3-Reranker-0.6B` ranks `SKU-RLY-440` #0; `BAAI/bge-m3` returns embeddings.

  * **Level 7c:** Non-AMC PDF is rejected with HTTP `400`.

  * **Level 7d:** Valid AMC PDF succeeds via SIE `docling` (`clauses > 0`).

  * **Level 6:** Fresh `CH-9082` ticket → Tech photo verified (`old_part_photo_path` saved) → clean `INV-2026-CLEAN-*` invoice → `status: "CLOSED"` and `SKU-RLY-440` stock decrements by `1`.

---
PS C:\users\khanna\projects\inferathon> .\scripts\verify_level_6_and_7.ps1

=== 0. Supervisor Login ===
Logged in as: Vikram Deshmukh (Ops Supervisor)

=== Level 7a: SIE Reranker (Qwen/Qwen3-Reranker-0.6B) ===
Top ranked SKU: SKU-RLY-440 (score=0.998892068862915)

=== Level 7b: SIE Embeddings (BAAI/bge-m3) ===
Embedding dims returned: 0

=== Level 7c: Digital AMC Non-AMC PDF Rejection Gate ===
Correctly rejected non-AMC PDF with HTTP 400

=== Level 7d: Digital AMC Valid PDF Upload + SIE docling ===
Created Digital AMC AMC-2026-AUTO-370: clauses=4, docling=True, embeddings=True

=== Level 6: Clean QC Closure + Stock Decrement + Service History ===
SKU-RLY-440 stock before: 6
Created fresh ticket tkt-5a13cbe1 (DISPATCHED)
Tech completion upload: {"status":"accepted","wamid":"wa-clean-caa160aa"}
Timed out waiting for SIE Vision to save old_part_photo_path on tkt-5a13cbe1
At C:\users\khanna\projects\inferathon\scripts\verify_level_6_and_7.ps1:152 char:5
*     throw "Timed out waiting for SIE Vision to save old_part_photo_pa ...
*     ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
  * CategoryInfo          : OperationStopped: (Timed out waiti...on tkt-5a13cbe1:String) [], RuntimeException
  * FullyQualifiedErrorId : Timed out waiting for SIE Vision to save old_part_photo_path on tkt-5a13cbe1

PS C:\users\khanna\projects\inferathon> .\scripts\verify_level_6_and_7.ps1

=== 0. Supervisor Login ===
Logged in as: Vikram Deshmukh (Ops Supervisor)

=== Level 7a: SIE Reranker (Qwen/Qwen3-Reranker-0.6B) ===
Top ranked SKU: SKU-RLY-440 (score=0.998892068862915)

=== Level 7b: SIE Embeddings (BAAI/bge-m3) ===
Embedding dims returned: 0

=== Level 7c: Digital AMC Non-AMC PDF Rejection Gate ===
Correctly rejected non-AMC PDF with HTTP 400

=== Level 7d: Digital AMC Valid PDF Upload + SIE docling ===
Created Digital AMC AMC-2026-AUTO-514: clauses=4, docling=True, embeddings=True

=== Level 6: Clean QC Closure + Stock Decrement + Service History ===
SKU-RLY-440 stock before: 6
Created fresh ticket tkt-d3392212 (DISPATCHED)
Tech completion upload: {"status":"accepted","wamid":"wa-clean-4a85a4da"}
Timed out waiting for SIE Vision to save old_part_photo_path on tkt-d3392212
At C:\users\khanna\projects\inferathon\scripts\verify_level_6_and_7.ps1:152 char:5
*     throw "Timed out waiting for SIE Vision to save old_part_photo_pa ...
*     ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
  * CategoryInfo          : OperationStopped: (Timed out waiti...on tkt-d3392212:String) [], RuntimeException
  * FullyQualifiedErrorId : Timed out waiting for SIE Vision to save old_part_photo_path on tkt-d3392212

## 3. Level 8 — Admin Console (`http://localhost:3000`) Checklist

* [ ] **Dashboard:** 4 KPI cards (`Total Service Tickets`, `Held for HITL Approval`, `Vendor Overbilling Blocked ₹5,300`, `SIE Audit & Guard Events`), Pending Approvals, **Latest Agent Decisions**, Registered B2B Accounts.

* [ ] **Tickets & Approvals:** High-contrast ticket IDs, `CostSplitPills`, `Approve`/`Reject`, and **Inspect** Slide-Over Drawer (WhatsApp bubbles + `GUARD PASS` + SIE timeline).

* [ ] **3-Way QC Matrix:** `Approved Qty` (`1`) vs `Tech Consumed` (`1`) vs `Vendor Billed` (`2`), `Photo Proof Verified` badge, `Blocked ₹5,300`.

* [ ] **Customers & Assets:** Create/edit customers, edit phone (verify `phone_history`), attach custom equipment types (`Boiler`, `CNC_Lathe`, etc.).

* [ ] **Techs & Parts & Vendors:** Add custom technician (`POST /technicians`), add custom spare part (`POST /parts`), and add custom vendor via **+ Add Spare-Parts Vendor** (`POST /vendors`), plus edit vendor phone (`phone_history`).

* [ ] **Live Agent Feed:** Verify SIE model badges (`Qwen/Qwen3.5-4B`, `Qwen/Qwen3-Reranker-0.6B`, `Qwen/Qwen3Guard-Gen-4B`), confidence bars, and Guard verdicts.

---

## 4. Level 9 — Digital AMC PDF Upload & Non-AMC Rejection (UI Re-Test)

Previously failed with `NetworkError when attempting to fetch resource.` due to Axum's 2 MB default body limit (now raised to 25 MB).

1. **Non-AMC PDF Rejection (`_test_test_Certificate.pdf`):**

   * Open `http://localhost:3000` → **AMC Contracts** → **Create Digital AMC** → upload `_test_test_Certificate.pdf`.

   * **Expected:** Clean error toast (`"Uploaded PDF does not appear to be an AMC / maintenance contract..."`) — **no** `NetworkError`, and no contract created.

1. **Valid Digital AMC PDF Upload:**

   * Upload a real/valid AMC contract PDF.

   * **Expected:** Contract card appears with extracted clauses (`COVERED` / `EXCLUDED` / `PM_CONDITION`) and saved hard-copy PDF.

# YantraDesk — End-to-End Operational & Agentic Workflow

YantraDesk is a B2B industrial equipment maintenance, AMC contract intelligence, and 3-way vendor reconciliation system built in **Rust (`axum` + `sqlx`)**, powered by **Superlinked Intelligence Engine (SIE Serverless)**, a **Baileys WhatsApp Bridge**, and a **Next.js + `shadcn/ui` Operations Console**.

---

## 1. End-to-End Flow

```mermaid
flowchart TD
    SUP["Operations Supervisor<br/>(localhost:3000)"] -->|"1. Create Digital AMC + Signed PDF"| DOC["SIE docling + BAAI/bge-m3<br/>(Validates & Indexes Clauses)"]
    CUST["B2B Customer<br/>(WhatsApp Voice/Photo/Text)"] -->|"2. Breakdown Report"| WA["Baileys / Meta Gateway<br/>(POST /whatsapp/inbound)"]
    WA -->|"3. Transcribe & Vision"| SIE1["SIE Whisper + Qwen3.5-4B"]
    SIE1 -->|"4. Fuzzy SKU Rerank"| SIE2["SIE Qwen3-Reranker-0.6B"]
    SIE2 -->|"Conf < 0.70 or Multi-Asset"| CLAR["NEEDS_CLARIFICATION<br/>(Asks on WhatsApp)"]
    SIE2 -->|"Conf >= 0.70"| FOR["Pure Rust Forensics & Cost-Split<br/>(PM Compliance + 30d Repeat Fault)"]
    FOR -->|"Billable / PM Voided"| HITL["AWAITING_APPROVAL<br/>(Supervisor Clicks Approve)"]
    FOR -->|"Covered / Callback"| DISP["DISPATCHED<br/>(Zone-Matched Tech Assigned)"]
    HITL -->|"Approved"| DISP
    TECH["Field Technician<br/>(WhatsApp)"] -->|"5. Voice + Old-Part Photo"| VIS["SIE Vision Proof Check<br/>(Qwen3.5-4B)"]
    VEND["Spare-Parts Vendor<br/>(WhatsApp PDF/Invoice)"] -->|"6. 3-Way QC Audit"| QC{"Approved vs Tech<br/>vs Vendor Rate Card"}
    QC -->|"Mismatch / Rate Variance"| DISP_HOLD["BILL_DISPUTED<br/>(Payment Held + Dispute Notice)"]
    QC -->|"Clean Match"| CLOSED["CLOSED<br/>(service_history + stock updated)"]
    CLAR & DISP & DISP_HOLD & CLOSED -->|"7. Translate + Mandatory Guard"| GUARD["SIE Qwen3Guard-Gen-4B"]
    GUARD -->|"PASS"| OUT["WhatsApp Reply Delivered<br/>(+ Immutable audit_logs)"]
```

---

## 2. Workflows by User Role

### A. Operations Supervisor (`http://localhost:3000`)
1. **Digital AMC Onboarding:** Creates a digital AMC contract with Customer, Contract No, SLA hours, SLA penalty ₹/hr, PM interval, and **required signed PDF hard copy** (up to 25 MB via `POST /contracts`). Rust validates the `%PDF-` header, parses it via **SIE `docling`**, rejects non-AMC PDFs (`400`), stores the hard copy in `./storage/contracts/` (viewable in a new tab via `GET /contracts/{id}/pdf`), and indexes clauses with **`BAAI/bge-m3`**.
2. **Profile, PM Watchlist & Workload Management:** Creates/edits B2B Customers (and attaches custom Equipment Types like `Chiller`, `Boiler`, `CNC`), monitors the **PM Overdue Watchlist** (`GET /assets/pm-watchlist` + **Log PM Done**), filters Technicians by **Zone & Live Workload**, manages Spare Parts + Rate Cards, and creates **custom Spare-Parts Vendors (`POST /vendors`)**. Every phone-number change is preserved in `phone_history`.
3. **HITL Financial Approvals:** Reviews `AWAITING_APPROVAL` tickets (showing AMC rules, PM history, and `OEM / AMC / Customer` cost split) and clicks **Approve** or **Reject**.
4. **3-Way QC Settlement & Settings & AI:** Inspects `BILL_DISPUTED` discrepancies in the **3-Way QC Matrix** and settles/overrides resolved disputes (`POST /qc/{ticket_id}/resolve` — **Approve Payout** / **Mark Settled**), audits SIE model calls + Guard verdicts in the **Live Agent Feed**, and manages live LLM keys/models (`GET/PATCH /settings/ai`), WhatsApp Bridge status (`GET /settings/status`), and password security (`POST /auth/change-password`) under **Settings & AI**.

### B. B2B Customer (WhatsApp)
* Sends text, Hinglish/Hindi/Marathi `.ogg` voice notes, or serial-plate photos directly on WhatsApp.
* Receives Guard-verified status updates, clarification questions (when confidence `< 0.70` or multiple units exist), or supervisor-approved quotes.

### C. Field Technician (WhatsApp)
* Receives zone-matched dispatch instructions in their preferred language.
* Submits completion notes + **mandatory old-part photo proof**, which **SIE Vision (`Qwen/Qwen3.5-4B`)** verifies before moving the ticket to `QC_PENDING`.

### D. Spare-Parts Vendor (WhatsApp)
* Submits invoice details/PDF (`docling`).
* Rust runs the 3-way invariant (`vendor_billed_qty <= tech_consumed_qty <= approved_qty` and `billed_rate <= contracted_rate`). Clean invoices close the ticket (`CLOSED`, updating `service_history` and `parts_catalog.stock_qty`); mismatches freeze payment (`BILL_DISPUTED`) and send a Guard-checked dispute notice.

---

## 3. Fail-Safe Phone & Safe Delivery Architecture
* Seeded demo records use guaranteed non-routable `+9100000...` numbers so automated tests (`scripts/verify_5_cases.ps1`, `scripts/verify_level_6_and_7.ps1`) never contact real external numbers.
* Setting `WHATSAPP_ALLOWED_NUMBERS` in `.env` enforces a strict outbound whitelist so live Baileys/Meta deliveries can never reach unapproved numbers during testing.
* To demo live on WhatsApp, the Supervisor edits a Customer/Technician/Vendor phone number in the Admin Console (or runs `docs/whatsapp-live-test.ps1` — old numbers are preserved in `phone_history`), and live replies flow immediately via Baileys.

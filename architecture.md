# System Architecture: BharatOps AMC

**Stack:** Rust (`axum` + `tokio` + `sqlx`) · SQLite / PostgreSQL · Superlinked Intelligence Engine (SIE) · Meta WhatsApp Cloud API · Next.js + Tailwind CSS

---

## 1. High-Level System Architecture

```mermaid
flowchart LR
    WA["WhatsApp Users<br/>(Customer / Tech / Vendor)"] <-->|"Text, Voice, Photo, PDF<br/>& Interactive Buttons"| WAPI["WhatsApp Cloud API"]
    WAPI -->|"POST /webhooks/whatsapp<br/>(HMAC-SHA256)"| AXUM["Rust Axum API Gateway"]

    subgraph Backend["Rust Core Backend (tokio async)"]
        AXUM -->|"1. Verify & Deduplicate (wamid)"| MEDIA["Media Downloader & Store"]
        MEDIA -->|"2. Spawn Async Job"| ORCH["Deterministic State-Machine<br/>Orchestrator"]
        ORCH <-->|"3. Perception, Embed, Rerank,<br/>Translate, Guard"| SIE["SIE Serverless Client<br/>(reqwest)"]
        ORCH <-->|"4. Complex Clause/Fault<br/>Reasoning"| LLM["Frontier LLM Client"]
        ORCH <-->|"5. Rules, Forensics,<br/>Cost-Split & 3-Way QC"| RULES["Pure Rust Rules &<br/>Reconciliation Engine"]
        ORCH <-->|"6. ACID State & Audit"| DB[("SQLite / PostgreSQL<br/>(sqlx compile-time SQL)")]
    end

    UI["Supervisor Operations Console<br/>(Next.js + Tailwind)"] <-->|"REST API<br/>(Approvals, QC Diffs, Audit)"| AXUM
    ORCH -->|"7. Guard-Checked Outbound"| WAPI
```

---

## 2. Final Tech Stack

### Backend (Rust)
* **Runtime & Web Framework:** `tokio` (full async runtime) + `axum` + `tower-http` (CORS, tracing, request timeouts)
* **Database & Migrations:** `sqlx` (compile-time checked SQL queries + migrations) with **SQLite** (zero-config local/hackathon) or **PostgreSQL** (production)
* **Serialization & Validation:** `serde` + `serde_json` + `validator` (strict typed JSON outputs)
* **HTTP Clients:** `reqwest` (with `rustls-tls`, `multipart`, `json`) for SIE Serverless, WhatsApp Cloud API, and Frontier LLM calls
* **Security & Crypto:** `hmac` + `sha2` + `hex` (Meta `X-Hub-Signature-256` webhook verification & media SHA-256 hashing)
* **Utilities:** `uuid` (ticket/audit IDs), `chrono` (SLA/PM/30-day date math), `dotenvy` (env config), `tracing` + `tracing-subscriber` (structured logs)

### AI & Intelligence Layer
* **Superlinked Intelligence Engine (SIE Serverless):** Primary specialist model layer for Audio Transcription, Image Understanding, Document-to-Markdown, Structured Extraction, Embeddings, Reranking, Classification/Decisioning, Translation, and Guardrails.
* **Frontier LLM (Gemini / OpenAI / Claude via REST):** Used selectively for multi-clause AMC reasoning and complex fault synthesis where general reasoning complements SIE's specialist models.

### Messaging & Frontend
* **Messaging Channel:** **Meta WhatsApp Cloud API** (real webhooks, media graph downloads, interactive reply buttons, multilingual outbound messages)
* **Supervisor Operations Console:** **Next.js (App Router) + TypeScript + Tailwind CSS** — dedicated internal console for Human-in-the-Loop (HITL) financial approvals, 3-way QC variance inspection, and live audit trail telemetry.

---

## 3. Rust Project & Module Structure

```text
bharatops-amc/
├── Cargo.toml
├── .env.example
├── migrations/                  # sqlx SQL migrations (14 tables)
│   └── 0001_init_schema.sql
├── src/
│   ├── main.rs                  # Axum router, DB pool, graceful shutdown
│   ├── config.rs                # Typed env config (SIE, WhatsApp, LLM, DB)
│   ├── error.rs                 # Unified AppError -> HTTP/JSON mapping
│   ├── db/
│   │   ├── mod.rs
│   │   ├── models.rs            # Rust structs & TicketStatus / QCStatus enums
│   │   └── repo.rs              # sqlx queries (customers, assets, tickets, audit)
│   ├── whatsapp/
│   │   ├── mod.rs
│   │   ├── webhook.rs           # HMAC verification, wamid dedup, fast 200 OK
│   │   ├── media.rs             # Binary media download + SHA-256 storage
│   │   └── sender.rs            # Outbound text & interactive button templates
│   ├── sie/
│   │   ├── mod.rs
│   │   ├── client.rs            # reqwest SIE Serverless wrapper + retries
│   │   └── types.rs             # Typed SIE request/response payloads
│   ├── llm/
│   │   └── client.rs            # Frontier LLM REST client for clause reasoning
│   ├── orchestrator/
│   │   ├── mod.rs
│   │   ├── state_machine.rs     # Deterministic 5-stage workflow transitions
│   │   ├── intake.rs            # Stage 1-2: Multimodal intake + fuzzy match
│   │   ├── dispatch.rs          # Stage 3: Tech slot & supplier PO drafting
│   │   └── qc_flow.rs           # Stage 4: Tech proof + Vendor invoice QC
│   ├── rules/
│   │   ├── forensics.rs         # PM compliance + 30-day repeat-fault check
│   │   ├── cost_split.rs        # OEM vs AMC vs Customer financial split
│   │   └── reconciliation.rs    # 3-way QC math (Approved vs Tech vs Vendor)
│   └── api/
│       ├── mod.rs
│       ├── tickets.rs           # GET /tickets, POST /tickets/{id}/approve
│       ├── contracts.rs         # POST /contracts/ingest (AMC & manuals)
│       └── audit.rs             # GET /qc/disputes, GET /audit/{ticket_id}
└── web/                         # Next.js Supervisor Operations Console
```

---

## 4. End-to-End Request & Approval Sequence

```mermaid
sequenceDiagram
    participant C as Customer (WhatsApp)
    participant AX as Axum Webhook
    participant SIE as SIE Serverless
    participant DB as SQLite/Postgres
    participant SUP as Supervisor Console
    participant T as Technician (WhatsApp)

    C->>AX: Voice note (Hinglish) + Serial photo
    AX-->>C: 200 OK (immediate, <500ms)
    AX->>AX: Verify HMAC + check wamid dedup
    AX->>SIE: Transcribe audio + Read serial photo
    SIE-->>AX: Text + Serial CH-9082 (conf 0.92)
    AX->>SIE: Embed + Rerank symptom vs Parts Catalog
    SIE-->>AX: SKU-RLY-440 (conf 0.91)
    AX->>DB: Check AMC clauses, PM logs, 30d repeat fault
    Note over AX,DB: PM overdue -> VOID_PM_SKIPPED<br/>Cost Split calculated: ₹18,500 Customer
    AX->>DB: Save ticket as AWAITING_APPROVAL + AuditLog
    SUP->>AX: GET /tickets (sees pending approval + evidence)
    SUP->>AX: POST /tickets/{id}/approve
    AX->>SIE: Translate quote & schedule -> SIE Guard check
    SIE-->>AX: Guard PASS
    AX->>C: WhatsApp Interactive Quote [Approve / Reject]
    AX->>T: WhatsApp Dispatch + Job Details
```

---

## 5. Core Technical Features

### 5.1 Secure, Idempotent WhatsApp Gateway
* **HMAC-SHA256 Signature Verification:** Validates `X-Hub-Signature-256` on every inbound webhook.
* **Immediate Ack + Async Processing:** Returns `200 OK` immediately and spawns a `tokio` task so Meta/Twilio never times out during heavy OCR/transcription.
* **`wamid` Deduplication:** Enforces uniqueness on WhatsApp Message IDs in `whatsapp_messages` so webhook retries never create duplicate tickets or double-book technicians.
* **Role-Based Phone Routing:** Automatically identifies whether a message came from a `Customer`, `Technician`, or `Vendor` and routes to the active ticket state.

### 5.2 Multimodal SIE Perception & Fuzzy Resolution
* **Zero-Retype Media Pipeline:** Downloads `.ogg` voice notes, `.jpg`/`.png` photos, and `.pdf` invoices/contracts directly from WhatsApp Media APIs.
* **Confidence-Gated Matching:** Uses SIE Embeddings + Reranking to map colloquial Indian phrasing (*"chiller ka overload relay"*) to canonical SKUs and asset records.
* **No-Guessing Clarification Gate:** Any match below `0.70` confidence (or multi-asset ambiguity) transitions the ticket to `NEEDS_CLARIFICATION` and asks the sender on WhatsApp rather than hallucinating.

### 5.3 Contract, PM & Repeat-Fault Forensics Engine (Pure Rust)
* **AMC Clause Retrieval:** Ingests multi-page PDF AMCs via SIE `Doc-to-Markdown` into searchable `amc_clauses` (`COVERED`, `EXCLUDED`, `PM_CONDITION`, `SLA`).
* **PM Compliance Enforcement:** Checks `service_history` for the last Preventive Maintenance date; automatically voids warranty coverage (`VOID_PM_SKIPPED`) if PM interval was breached.
* **30-Day Repeat-Fault Detection:** Cross-checks `asset_id` + `sku` against the last 30 days of `service_history` to catch repeat breakdowns and prevent double-billing (`REPEAT_FAULT_CALLBACK`).
* **Dynamic Cost-Split Engine:** Computes line-item splits across `{oem_share, amc_share, customer_share}` using contracted rates.

### 5.4 Human-in-the-Loop (HITL) Financial Isolation
* **Compile-Time State Safety:** Rust `enum TicketStatus` ensures no ticket with `customer_share > 0`, `draft_po_amount > 0`, or `vendor_payable > 0` can move to `DISPATCHED` or payment release without a valid `human_approval_id` from the Supervisor Console.

### 5.5 3-Way Quality Control & Vendor Invoice Reconciliation
* **Three-Way Mathematical Invariant:**
  1. `Approved Parts` (`service_tickets.approved_parts_json`)
  2. `Technician Consumed Parts` (extracted from tech WhatsApp voice note + mandatory old-part photo proof)
  3. `Vendor Invoice` (extracted from vendor PDF/photo invoice vs. `vendor_rate_cards.contracted_rate`)
* **Automated Fraud/Leakage Blocking:** Flags `QTY_MISMATCH`, `RATE_VARIANCE`, `MISSING_PROOF`, or `DUPLICATE_INVOICE`, transitions to `BILL_DISPUTED`, holds payment, and sends a Guarded WhatsApp dispute notice citing exact rupee discrepancies.

### 5.6 Mandatory Outbound SIE Guardrail & Immutable Audit Trail
* **Outbound Pipeline:** `Canonical Decision` → `SIE Translation` (to recipient's `preferred_language`) → `SIE Guard` (`PASS` / `BLOCK`) → `WhatsApp Send API`.
* **Immutable `audit_logs`:** Every SIE model invocation, confidence score, rule evaluated, Guard verdict, and JSON payload is persisted chronologically per ticket for full judge and enterprise auditability.

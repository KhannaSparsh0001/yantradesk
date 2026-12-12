# YantraDesk

**Workflow:** Commercial HVAC and industrial equipment service coordinators in India manage breakdowns over messy WhatsApp voice notes, serial-plate photos, PDF Annual Maintenance Contracts (AMCs), phone-based technician dispatch, and paper/PDF vendor bills—leading to missed SLAs, unverified warranty claims, and 10–15% financial leakage from vendor overbilling.  
**Input:** Live WhatsApp messages from **Customers** (Hinglish/Hindi/Marathi/English text, `.ogg` voice notes, photos of serial plates & faults), **Technicians** (completion voice notes, old-part photos, job cards), and **Vendors** (PDF/photo spare-parts invoices), alongside PDF AMC contracts and equipment manuals.  
**Action:** Using Superlinked Intelligence Engine (SIE) and a Rust state-machine backend, YantraDesk transcribes/OCRs multimodal media, fuzzy-matches assets and spare-part SKUs with confidence scores, enforces AMC exclusions, Preventive Maintenance (PM) compliance, and 30-day repeat-fault rules, computes `OEM vs. AMC vs. Customer` cost splits, pauses financial commitments for human supervisor approval, executes 3-way Quality Control & vendor invoice reconciliation, mutates SQLite operational state, and sends Guard-checked multilingual WhatsApp replies.  
**Proof:** Every ticket generates strict typed JSON, ACID database state diffs, SIE confidence scores, contract/history citations, SIE Guard `PASS`/`BLOCK` verdicts, and 3-way reconciliation variance reports (`Approved vs. Tech Consumed vs. Vendor Billed`) in an immutable `audit_logs` ledger.

---

> Superlinked has permission to republish this project as an example.

---

## Closest Existing Product & Differentiation

* **Closest Existing Products:** **Zoho FSM**, **Freshdesk Field Service**, **ServiceTitan**
* **What They Handle:** Clean-form web ticketing, technician calendar scheduling, and standard invoicing once structured data is manually typed in.
* **What YantraDesk Handles That They Don't:**
  1. **Zero-Retype WhatsApp Multimodal Intake:** Operates natively over Hinglish/Hindi/Marathi voice notes, blurry serial-plate photos, and colloquial part names (*"outdoor ka overload relay jal gaya"*) across Customers, Technicians, and Vendors.
  2. **Contract & Historical Forensics:** Reads PDF AMC exclusion clauses, voids coverage if quarterly Preventive Maintenance (PM) was skipped, and catches 30-day repeat-fault callbacks to prevent double-billing.
  3. **3-Way Quality Control & Vendor Reconciliation:** Cross-checks **Approved Parts ↔ Technician Consumed Proof (voice + photo) ↔ Vendor Invoice vs. Contracted Rate Card**, blocking payment on quantity mismatches or rate inflation.

---

## Features

* **Multimodal WhatsApp Intake (Multilingual):** Processes Hindi, Hinglish, Marathi, and English text, `.ogg` voice notes (`openai/whisper-large-v3-turbo`), blurry serial-plate & fault photos (`Qwen/Qwen3.5-4B`), and PDF vendor bills (`docling`) across **Customers**, **Technicians**, and **Vendors**.
* **Colloquial Spare-Part Fuzzy Matching:** Uses `Qwen/Qwen3-Reranker-0.6B` to map local field descriptions (*"outdoor ka overload relay jal gaya"*) to canonical spare-part SKUs with confidence scores.
* **Ambiguity Gate (No Guessing):** Automatically detects multi-asset customer sites when a serial number is unclear, sets `NEEDS_CLARIFICATION`, and asks the customer in their own language instead of dispatching to the wrong machine.
* **Digital AMC Creation & Non-AMC PDF Rejection Gate:** Supervisors create **Digital AMCs** with a **required signed hard-copy PDF** (`POST /contracts`, up to 25 MB), backed by `docling` extraction, `BAAI/bge-m3` clause indexing, and a strict validation gate (`400`) that rejects unrelated PDFs (invoices, certificates, resumes) before polluting the index.
* **Deterministic Warranty & Cost-Split Engine:** Evaluates AMC exclusion clauses, flags overdue Preventive Maintenance (`VOID_PM_SKIPPED`), catches 30-day repeat-fault callbacks (`REPEAT_FAULT_CALLBACK`) to prevent double-billing, and computes exact `OEM vs. AMC vs. Customer` cost splits.
* **Human-in-the-Loop (HITL) Financial Pause:** Holds out-of-warranty or high-value financial commitments in `AWAITING_APPROVAL` until a human supervisor explicitly clicks **Approve** or **Reject** in the Admin Console.
* **3-Way Quality Control & Interactive Dispute Settlement:** Reconciles **Approved Parts ↔ Technician Consumed Proof (voice + old-part photo) ↔ Vendor Invoice vs. Contracted Rate Card**, automatically flagging `BILL_DISPUTED`, blocking inflated payouts, dispatching Guarded dispute notices, and letting supervisors settle/override disputes (`POST /qc/{ticket_id}/resolve` — **Approve Payout** / **Mark Settled**).
* **Preventive Maintenance (PM) Alert & Overdue Watchlist:** Tracks `days_since_pm` against each AMC's interval (`GET /assets/pm-watchlist`), surfaces `OVERDUE` / `DUE_SOON` assets before breakdowns void coverage, and supports one-click **Log PM Done** (`POST /assets/{id}/log-pm`).
* **Mandatory Outbound Safety Guardrail:** Every outbound WhatsApp reply passes through `Qwen/Qwen3Guard-Gen-4B` (`PASS`/`BLOCK`) before dispatch.
* **Full-Stack Supervisor & Admin Console (`web/`):** Includes a Light/Dark Operations Dashboard, Tickets & Approvals with an **Inspect** slide-over drawer (WhatsApp thread + SIE timeline + Guard badges), 3-Way QC Matrix, Customers & Assets + PM Watchlist, segmented **Techs (with Zone Filter & Live Workload), Vendors (`POST /vendors`) & Spare Parts** tabs, Digital AMC Contracts (with clickable PDF viewer `GET /contracts/{id}/pdf`), Live Agent Audit Feed, **Settings & AI** (live LLM/SIE config, Baileys Bridge status `GET /settings/status`, Argon2 password change `POST /auth/change-password`), and an interactive dual-cutout **Guided Tour**.
* **Fail-Safe Phone Numbers & `phone_history` Audit Trail:** Ships with non-routable fail-safe demo numbers across Customer, Technician, and Vendor profiles; supervisors can update numbers in the UI for live testing/production while automatically preserving prior numbers in `phone_history`.
* **Dual WhatsApp Transport & Immutable Audit Ledger:** Supports both zero-account **Baileys WebSocket QR Bridge** (`bridge/`) and **Meta WhatsApp Cloud API** (`GET/POST /webhooks/whatsapp`) with `wamid` deduplication, `SHA-256` media hashing, and full `audit_logs` traceability.

---

## Screenshots

| Operations Dashboard | Ticket Inspect Drawer (WhatsApp + Guard) |
| :---: | :---: |
| ![Operations Dashboard](screenshots/dashboard.jpeg) | ![Ticket Inspect Drawer](screenshots/inspecting-ticket.jpeg) |

| 3-Way QC Matrix | Digital AMC Contracts & PDF Gate |
| :---: | :---: |
| ![3-Way QC Matrix](screenshots/3-way-qc.jpeg) | ![Digital AMC Contracts](screenshots/create-amc-contract.jpeg) |

| Live Agent Audit Feed | AI Model & API Runtime Settings |
| :---: | :---: |
| ![Live Agent Audit Feed](screenshots/agent-logs.jpeg) | ![AI Model & API Settings](screenshots/ai-panel.jpeg) |

| Interactive Dual-Cutout Guided Tour |
| :---: |
| ![Guided Tour](screenshots/guided_tour.jpeg) |

---

## Tech Stack

* **Backend:** Rust (`axum`, `tokio`, `sqlx` + SQLite, `reqwest`, `serde`, `argon2`, `jsonwebtoken`, `hmac` + `sha2`)
* **AI & Intelligence:** Superlinked Intelligence Engine (**SIE Serverless** — Audio Transcription, Image Understanding, Doc-to-Markdown, Embeddings & Reranking, Guard) + Configurable OpenAI-Compatible Reasoning LLM (Gemini, OpenAI, Groq, OpenRouter — hot-swappable live via `GET/PATCH /settings/ai`)
* **Messaging:** Live WhatsApp via **Baileys WebSocket QR Bridge** (zero Meta account required) + full **Meta WhatsApp Cloud API** webhook support (`GET/POST /webhooks/whatsapp`)
* **Admin / Supervisor Console:** Next.js + TypeScript + Tailwind CSS + `shadcn/ui` (Operations Dashboard, Light/Dark Theme, Interactive Guided Tour, HITL Approvals, 3-Way QC Matrix, Customer/Tech/Vendor CRUD + `phone_history`, Create Digital AMC with Required Signed PDF, Custom Parts/Equipment, Live AI Model & API Settings, Live Agent Audit Telemetry)

---

## SIE Models Used & What Each Does

| SIE Serverless Model ID | Endpoint | Role in YantraDesk |
| :--- | :--- | :--- |
| `openai/whisper-large-v3-turbo` | `POST /v1/audio/transcriptions` | Transcribes customer & technician WhatsApp voice notes (`.ogg`) in Hindi, Hinglish, Marathi, and English. |
| `Qwen/Qwen3.5-4B` | `POST /v1/chat/completions` | Multimodal vision understanding to read equipment serial-number plates (`CH-9082`) and assess visible fault/part photos with OCR confidence. |
| `docling` | `POST /v1/extract/docling` | Converts PDF Annual Maintenance Contracts (AMCs) and vendor PDF invoices into structured Markdown/text. |
| `BAAI/bge-m3` | `POST /v1/encode/BAAI%2Fbge-m3` | Generates multilingual dense embeddings when indexing AMC clauses and equipment manuals. |
| `Qwen/Qwen3-Reranker-0.6B` | `POST /v1/score/Qwen%2FQwen3-Reranker-0.6B` | Reranks colloquial Indian part descriptions (*"overload relay jal gaya"*) against the spare-parts catalog to return canonical SKUs with confidence scores. |
| `Qwen/Qwen3Guard-Gen-4B` | `POST /v1/chat/completions` | Mandatory safety guardrail verifying every outbound WhatsApp reply (`PASS` / `BLOCK`) before dispatch. |

### Why a Configurable Reasoning LLM Alongside SIE

YantraDesk uses a **hybrid specialist + reasoning architecture** where **SIE Serverless remains the primary engine** for every perception, retrieval, and safety task:

* **What SIE Serverless Owns (100%):** Audio transcription (`whisper-large-v3-turbo`), serial-plate & old-part vision (`Qwen3.5-4B`), PDF parsing (`docling`), dense embeddings (`BAAI/bge-m3`), colloquial SKU reranking (`Qwen3-Reranker-0.6B`), and mandatory outbound safety guardrails (`Qwen3Guard-Gen-4B`).
* **Why We Also Support a Configurable LLM:** Extracting structured multi-clause JSON from long AMC documents and translating nuanced warranty/dispute explanations naturally into Hindi, Marathi, and English benefits from a general-purpose reasoning model (defaulting to Gemini). Rather than locking operators into a single hardcoded model or forcing `.env` restarts, the **AI Model & API** tab (`GET/PATCH /settings/ai`, persisted in `system_settings`) lets admins hot-swap any OpenAI-compatible provider (Google Gemini, OpenAI, Groq, OpenRouter, or local/custom endpoints) live at runtime—while SIE continues handling all multimodal perception, reranking, and Guard checks.

---

## Why Rust (Instead of Python/Node, Despite Python/TS-Only SIE SDKs)

1. **Compile-Time Financial & State-Machine Safety:** YantraDesk handles real money—AMC voiding, cost splitting, supplier POs, and 3-way invoice holds. Modeling `TicketStatus`, `WarrantyDecision`, and `QcStatus` as strict Rust `enum`s with `sqlx` SQLite persistence prevents runtime type drift or accidental bypasses of the `AWAITING_APPROVAL` and `SIE Guard` gates.
2. **Native Typed SIE HTTP Client (`src/sie/client.rs`):** Because SIE's official SDKs wrap its HTTP API, we implemented a direct `reqwest` client in Rust that explicitly handles `Accept: application/json` negotiation (overriding SIE's default `msgpack`), `%2F` model-ID encoding, `X-Trace-ID` telemetry logging, and `X-SIE-Error-Code` / `Retry-After` cold-start retries (`503 PROVISIONING` vs. terminal `402`/`502`).
3. **High-Concurrency Async Gateway:** `axum` + `tokio` verifies webhooks, deduplicates `wamid`s, hashes binary media (`SHA-256`), and spawns background orchestrator pipelines in sub-millisecond overhead—isolating Node.js strictly to the Baileys WhatsApp WebSocket bridge (`bridge/`).

---

## Quickstart (Local Development)

1. **Configure environment:**

   ```powershell
   Copy-Item .env.example .env
   # Fill in SIE_API_KEY and LLM_API_KEY (Gemini) in .env
   ```

2. **Run unit tests:**

   ```powershell
   cargo test
   ```

3. **Terminal 1 — Start the Rust backend:**

   ```powershell
   cargo run
   ```

   Runs SQLite migrations (`migrations/0001_init_schema.sql`), seeds realistic B2B commercial HVAC/DG Set data (`admin@yantradesk.in` / `admin123`), and listens on `http://0.0.0.0:8080`.
4. **Terminal 2 — Start the Next.js Admin Console:**

   ```powershell
   cd web
   npm install
   npm run dev
   ```

   Open `http://localhost:3000` and sign in with `admin@yantradesk.in` / `admin123`.
5. **Terminal 3 — Start the Baileys WhatsApp Bridge:**

   ```powershell
   cd bridge
   npm install
   npm start
   ```

   Scan the QR code in the terminal with WhatsApp (**Linked Devices → Link a Device**).
6. **Run the Full Automated Test Suite:**

   ```powershell
   .\scripts\run_all_tests.ps1 -SkipCargoTest
   ```

   *(Run `cargo test` when the backend isn't running, or run `.\scripts\run_all_tests.ps1` without `-SkipCargoTest` once `cargo run` is stopped? Note: `verify_*` scripts require `cargo run` listening on `127.0.0.1:8080`, so run `cargo test` first, start `cargo run`, then run `.\scripts\run_all_tests.ps1 -SkipCargoTest`.)*

---

## WhatsApp Fail-Safe & Safe-Mode Architecture (For Judges & Live Testing)

YantraDesk is engineered so judges and evaluators can run the entire automated suite **or** test live two-way WhatsApp messaging without ever risking accidental messages to random real-world numbers.

### 1. Three-Layer Outbound Guardrail (`src/whatsapp/sender.rs`)
1. **Non-Routable Fail-Safe Seed Numbers (`+9100000...`):**
   * All seeded demo profiles ship with non-routable placeholder numbers (`+910000011101`–`103` for Customers, `+910000022201`–`203` for Technicians, `+910000033301`–`302` for Vendors).
   * `deliver_outbound()` **hard-blocks** any number starting with `+9100000` from leaving the server—even when live WhatsApp is connected. Simulated replies are still Guard-checked, persisted in `whatsapp_messages`, and visible in the **Ticket Inspect** drawer.
2. **Runtime Safe-Mode Policy (No `.env` Editing Required):**
   * Supervisors can switch outbound policy live from **Settings & AI → WhatsApp & Security** (`PATCH /settings/whatsapp-policy`, persisted in SQLite `system_settings`):
     * **Prod / Fail-Safe Open** *(default when whitelist is empty)*: Replies to any real/inbound WhatsApp number (including new/unregistered numbers asking to register), while continuing to mute `+9100000...` demo placeholders.
     * **Strict Whitelist Only**: Restricts live WhatsApp delivery strictly to the comma-separated phone numbers / `@lid`s configured in the UI (or `WHATSAPP_ALLOWED_NUMBERS` in `.env`).
3. **Mandatory AI Safety Guard (`Qwen/Qwen3Guard-Gen-4B`):**
   * Every outbound WhatsApp message must score `PASS` from `Qwen3Guard-Gen-4B` before `deliver_outbound()` is even called.

### 2. Audit-Preserving Number Edits (`phone_history`)
To test live WhatsApp on a seeded Customer, Technician, or Vendor without touching `.env` or losing historical records:
* **Customers:** **Customers & Assets** → **Manage / Assets** → update **WhatsApp Phone** → **Save Profile**
* **Technicians:** **Techs & Parts → Field Technicians** → **Edit** → update **WhatsApp Phone** (plus Name, Zone, Language, Skills) → **Save Technician Profile**
* **Vendors:** **Techs & Parts → Spare-Parts Vendors** → **Edit** → update **WhatsApp Phone** → **Save Vendor Profile**

Every edit automatically writes an immutable `old_phone → new_phone` record to `phone_history` with supervisor attribution and timestamp.

### 3. 60-Second Live WhatsApp Judge Walkthrough
1. Start Terminal 1 (`cargo run`), Terminal 2 (`cd web; npm run dev`), and Terminal 3 (`cd bridge; npm start` and scan QR via WhatsApp **Linked Devices**).
2. Open **Settings & AI → WhatsApp & Security**, confirm Baileys Bridge is **CONNECTED**, and select **Prod / Fail-Safe Open** (or enter your test phone under **Strict Whitelist Only**) → **Apply Outbound Policy Live**.
3. Assign your test WhatsApp number to a customer (e.g., `Sahyadri Cold Storage`) in **Customers & Assets**, or run:
   ```powershell
   .\docs\whatsapp-live-test.ps1 -TriggerTestMessage
   ```
4. Send a breakdown text, `.ogg` voice note, or serial-plate photo from WhatsApp—or message from an **unregistered** number to see the polite registration prompt without creating phantom tickets.

#### Test with one WhatsApp account

From the `bridge` folder in PowerShell, set `$env:SELF_CHAT_TEST_ENABLED = "true"` before running `npm start`. Save the linked number on a demo customer and allow that number in **Settings & AI → WhatsApp & Security → Strict Whitelist Only**. You can now send a breakdown report in WhatsApp's **Message yourself** chat. The bridge skips its own replies so they do not start another conversation.

After a ticket exists, send `kab theek hoga?` to ask about the latest open ticket or `status tkt-1234abcd` with your actual ticket ID. The bot reports the saved status and says when a repair time is still unknown.

---

## Automated Testing Suite

| Script / Command | What It Verifies |
| :--- | :--- |
| `cargo test` | Rust unit tests (Argon2/JWT auth, AMC rules, cost-split engine, 3-way QC math, SQLite migrations & seeding). |
| `.\scripts\verify_admin_apis.ps1` | Health check, `401` auth guard, Supervisor login, Customer/Technician/Vendor CRUD + `phone_history`, `/parts`, and `/settings/ai`. |
| `.\scripts\verify_5_cases.ps1` | 5-case E2E orchestrator suite: fuzzy SKU matching, ambiguity gate, PM-overdue HITL hold, 30-day repeat-fault forensics, and ₹5,300 3-way QC fraud hold. |
| `.\scripts\verify_level_6_and_7.ps1` | Live SIE Reranker (`Qwen3-Reranker-0.6B`), `BAAI/bge-m3` embeddings (`1024` dims), non-AMC PDF `400` rejection, Digital AMC `docling` extraction, `GET /contracts/{id}/pdf` verification (Level 9), and clean `CLOSED` QC + stock decrement (Level 6). |
| `.\scripts\run_all_tests.ps1` | Master test runner executing all suites sequentially and printing a `PASS` / `FAIL` summary table. |

---

## 5-Case End-to-End Demo Coverage

| Case | Scenario | What YantraDesk Proves |
| :--- | :--- | :--- |
| **1. Happy Path + Fuzzy Match** | `CH-9082` chiller breakdown (`hi`) | SIE audio/vision + `Qwen3-Reranker-0.6B` matches *"overload relay jal gaya"* → `SKU-RLY-440`, verifies PM, dispatches tech, sends Guarded Hindi reply. |
| **2. Ambiguity Gate (No Guessing)** | Customer with 3 DG sets (`mr`) | Refuses to guess which unit failed; sets `NEEDS_CLARIFICATION` and asks in Marathi for clear serial/asset tag. |
| **3. PM-Overdue Rule Hold + HITL** | `CH-4410` with 42-day overdue PM | Flags `VOID_PM_SKIPPED`, computes customer cost split, holds in `AWAITING_APPROVAL` until Supervisor approves in Admin Console. |
| **4. 30-Day Repeat-Fault Forensics** | `CH-9082` capacitor fails after 14 days | Detects prior breakdown in `service_history`, flags `REPEAT_FAULT_CALLBACK`, blocks double-billing (`customer_share: ₹0`). |
| **5. 3-Way QC & Vendor Fraud Hold** | Tech uses 1 relay; Vendor bills 2 @ ₹4,200 | Reconciles `Approved vs. Tech Consumed vs. Vendor Invoice` (contracted ₹3,100) → catches **₹5,300 discrepancy**, sets `BILL_DISPUTED`, sends Guarded dispute notice. |

---

## Repository Structure

* `src/` — Rust `axum` backend (`auth/`, `api/`, `db/`, `orchestrator/`, `rules/`, `sie/`, `llm/`, `whatsapp/`)
* `migrations/` — SQLite `sqlx` schema (16 relational tables including `phone_history` & `audit_logs`)
* `web/` — Next.js + Tailwind Supervisor & Admin Operations Console
* `bridge/` — Zero-account Baileys WhatsApp WebSocket QR bridge
* `docs/workflow.md` — End-to-end operational & agentic workflow diagram
* `samples/` — Ready-to-use demo files (`valid_amc_contract.pdf`, `non_amc_invoice.pdf`, `burnt_overload_relay_SKU-RLY-440.jpg`)
* `screenshots/` — Admin Console UI screenshots embedded above
* `scripts/run_all_tests.ps1` — Master automated test suite runner (`PASS`/`FAIL` summary)
* `scripts/verify_admin_apis.ps1` — Automated CRUD, `phone_history`, auth, and AI settings tests
* `scripts/verify_5_cases.ps1` — Automated 5-case E2E verification runner
* `scripts/verify_level_6_and_7.ps1` — Automated SIE model checks, Digital AMC PDF gate, and clean QC closure runner

---

## License

This project is licensed under the Apache 2.0 License (see `LICENSE`).

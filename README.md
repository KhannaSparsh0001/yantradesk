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

## Tech Stack

* **Backend:** Rust (`axum`, `tokio`, `sqlx` + SQLite, `reqwest`, `serde`, `argon2`, `jsonwebtoken`, `hmac` + `sha2`)
* **AI & Intelligence:** Superlinked Intelligence Engine (**SIE Serverless** — Audio Transcription, Image Understanding, Doc-to-Markdown, Structured Extraction, Embeddings & Reranking, Classification/Decision, Translation, Guard) + Frontier LLM (Gemini) for multi-clause reasoning
* **Messaging:** Live WhatsApp via **Baileys WebSocket QR Bridge** (zero Meta account required) + full **Meta WhatsApp Cloud API** webhook support (`GET/POST /webhooks/whatsapp`)
* **Admin / Supervisor Console:** Next.js + TypeScript + Tailwind CSS (Pending Approvals, Customer/Asset CRUD, 3-Way QC Disputes, Live Agent Audit Telemetry)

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
6. **Run the 5-Case End-to-End Verification Script:**

   ```powershell
   .\scripts\verify_5_cases.ps1
   ```

---

## License

This project is licensed under the Apache 2.0 License (see `LICENSE`).

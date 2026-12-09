# YantraDesk — Updated Testing & Demo Playbook

This playbook reflects **all latest fixes and features** (safe-mode WhatsApp whitelist, SIE Vision photo verification, transactional `service_history` + stock closure, custom equipment/parts/technicians, and Light/Dark UI fixes) and resolves every testing confusion from earlier runs.

---

## 0. Pre-Flight & Safe-Mode Reset

### Check `.env` (CRITICAL: Prevent Sending WhatsApp to Seeded Numbers)

```env
RUST_LOG=yantradesk=info,tower_http=warn
SIE_API_KEY=your_superlinked_key
LLM_API_KEY=your_gemini_key
LLM_MODEL=gemini-3.5-flash
WHATSAPP_BRIDGE_URL=http://127.0.0.1:3001
# Leave blank in prod/demo: fail-safe seed numbers (+9100000...) are NEVER sent over Baileys,
# while any real phone you configure in the Admin Console works automatically!
WHATSAPP_ALLOWED_NUMBERS=
```

### Clean-Slate Database Reset (Optional Before Demo)

Stop `cargo run` (`Ctrl+C`), then run:

```powershell
Remove-Item yantradesk.db* -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force storage\media\* -ErrorAction SilentlyContinue
```

Restarting `cargo run` recreates `yantradesk.db`, runs migrations, and seeds fresh data.

---

## 1. Level 1 — Rust Unit Tests (0 API Credits)

```powershell
cargo test
```

**Expected:** `15 passed; 0 failed`.

---

## 2. Level 2 — Live SIE Serverless Smoke Test

*(Uses `ConvertTo-Json` so PowerShell never hits copy-paste JSON syntax errors.)*

```powershell
$sieKey = (Get-Content .env | Where-Object { $_ -match "^SIE_API_KEY=" }) -replace "^SIE_API_KEY=", ""
$h = @{
  Authorization  = "Bearer $sieKey"
  "Content-Type" = "application/json"
  Accept         = "application/json"
}

$body = @{
  query = @{ text = "outdoor ka overload relay jal gaya" }
  items = @(
    @{ id = "SKU-RLY-440"; text = "Overload Relay 440V (overload relay, chiller relay)" },
    @{ id = "SKU-GAS-R410"; text = "Refrigerant Gas R410A (gas topup, cooling gas)" }
  )
} | ConvertTo-Json -Depth 4

Invoke-RestMethod -Method Post -Uri "https://api.superlinked.com/v1/score/Qwen%2FQwen3-Reranker-0.6B" -Headers $h -Body $body | ConvertTo-Json -Depth 4
```

**Expected:** `SKU-RLY-440` ranks `0`.

---

## 3. Level 3 — Start All 3 Services

1. **Terminal 1 — Rust Backend:**

   ```powershell
   cargo run
   ```

   Verify health:

   ```powershell
   Invoke-RestMethod -Uri "http://127.0.0.1:8080/health" | ConvertTo-Json
   ```

2. **Terminal 2 — Next.js Admin Console:**

   ```powershell
   cd web
   npm install
   npm run dev
   ```

   Open `http://localhost:3000` (`admin@yantradesk.in` / `admin123`). *(Light Theme is default; `Dark`/`Light` toggle is in the top bar.)*
3. **Terminal 3 — Baileys WhatsApp Bridge (only needed for live phone demo):**

   ```powershell
   cd bridge
   npm install
   npm start
   ```

   *(If a device was unlinked from your phone and returns `401`, `bridge/index.js` now automatically deletes `auth_info/` and prints a fresh QR code.)*

---

## 4. Level 4 — Auth, Customer/Part/Tech Creation & Contract Ingestion

```powershell
$Base = "http://127.0.0.1:8080"

# 1. Unauthenticated check -> 401 Unauthorized
try { Invoke-RestMethod -Uri "$Base/customers" } catch { Write-Host "401 Check:" $_.Exception.Response.StatusCode }

# 2. Supervisor Login
$login = Invoke-RestMethod -Method Post -Uri "$Base/auth/login" -ContentType "application/json" -Body '{"email":"admin@yantradesk.in","password":"admin123"}'
$h = @{ Authorization = "Bearer $($login.token)" }

# 3. Create Customer -> Note: UI lists Company Name ("Pune Cold Chain") first, with "Test Ops" underneath!
$cust = Invoke-RestMethod -Method Post -Uri "$Base/customers" -Headers $h -ContentType "application/json" -Body '{"name":"Test Ops","company_name":"Pune Cold Chain","phone":"+919999988888","preferred_language":"mr","site_address":"Chakan MIDC","credit_limit":120000}'
$cust | ConvertTo-Json

# 4. Ingest AMC Clauses
Invoke-RestMethod -Method Post -Uri "$Base/contracts/ingest" -Headers $h -ContentType "application/json" -Body '{"kind":"amc_contract","amc_contract_id":"amc-001","raw_text":"- Condenser fan motor is covered under AMC.\n- Physical damage is excluded."}' | ConvertTo-Json
```

---

## 5. Level 5 — Automated 5-Case End-to-End Verification

Make sure `WHATSAPP_ALLOWED_NUMBERS=` is blank in `.env`, then run:

```powershell
.\scripts\verify_5_cases.ps1
```

### Expected Outcomes

1. **Case 1 (`CH-9082`, Hindi):** Matches `SKU-RLY-440`, PM current → `DISPATCHED`, assigns Navi Mumbai tech `Suresh Patil` (`tech-001`), sends Hindi Guarded reply.
2. **Case 2 (`cust-002`, Marathi, 3 DG sets):** Refuses to guess → `NEEDS_CLARIFICATION` in Marathi.
3. **Case 3 (`CH-4410`, Overdue PM):** Flags `VOID_PM_SKIPPED` → `AWAITING_APPROVAL` → Supervisor `/approve` moves to `DISPATCHED`.
4. **Case 4 (`CH-9082` Capacitor):** Finds 14-day prior repair → `REPEAT_FAULT_CALLBACK` (`₹0` billing).
5. **Case 5 (3-Way QC + SIE Vision):** Script generates `BURNT OVERLOAD RELAY (SKU-RLY-440)` JPEG and uploads via `POST /whatsapp/inbound` as Tech (`+910000022201`). **SIE Vision (`Qwen/Qwen3.5-4B`)** verifies the photo (`STAGE_4_TECH_PHOTO_VISION`), then Vendor (`+910000033301`) bills `2` relays @ `₹4,200` (contracted `₹3,100`) → `BILL_DISPUTED` with **`discrepancy_amount: 5300`**.

---

## 6. Level 6 — Clean QC Closure & Stock/History Test

To test `QcStatus::Passed` updating `service_history` and decrementing `parts_catalog.stock_qty`:

1. Trigger a fresh `CH-9082` breakdown + tech photo upload (same as Case 1 + Case 5a).
2. Submit a **clean** Vendor invoice (`qty: 1, unit_rate: 3100`):

   ```powershell
   Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8080/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000033301","text":"{\"invoice_no\":\"INV-2026-CLEAN-01\",\"items\":[{\"sku\":\"SKU-RLY-440\",\"qty\":1,\"unit_rate\":3100}]}"}' | ConvertTo-Json
   ```

3. **Expected:** Ticket closes (`CLOSED`), `audit_logs` records `STAGE_5_CLOSURE_LEDGER`, `SKU-RLY-440` stock decrements by `1` in **Techs & Parts**, and a new `BREAKDOWN` entry is saved in `service_history`.

---

## 7. Level 7 — Multipart Media & SIE Models Note

All specialist models run **inside SIE Serverless** using your single `SIE_API_KEY` (no separate model keys needed):

* Audio: `openai/whisper-large-v3-turbo`
* Vision / Serial & Old-Part Photo Check: `Qwen/Qwen3.5-4B`
* PDFs: `docling`
* Embeddings: `BAAI/bge-m3`
* Reranker: `Qwen/Qwen3-Reranker-0.6B`
* Guardrail: `Qwen/Qwen3Guard-Gen-4B`

---

## 8. Level 8 — Admin Console (`http://localhost:3000`) Checklist

* [ ] **Dashboard:** 4 KPI cards (`Total Service Tickets`, `Held for HITL Approval`, `Vendor Overbilling Blocked ₹5,300`, `SIE Audit & Guard Events`), Pending Approvals, **Latest Agent Decisions**, Registered B2B Accounts.
* [ ] **Tickets & Approvals:** High-contrast ticket IDs, `CostSplitPills`, `Approve`/`Reject`, and **Inspect** Slide-Over Drawer (WhatsApp bubbles + `GUARD PASS` + SIE timeline).
* [ ] **3-Way QC Matrix:** `Approved Qty` (`1`) vs `Tech Consumed` (`1`) vs `Vendor Billed` (`2`), `Photo Proof Verified` badge, `Blocked ₹5,300`, and **Approve Payout / Mark Settled** (`POST /qc/{ticket_id}/resolve`).
* [ ] **Customers & Assets:** Create/edit customers, attach custom equipment types (`Boiler`, `CNC_Lathe`), edit phone (`phone_history`), and check **PM Watchlist** (`OVERDUE` / `DUE_SOON` + **Log PM Done**).
* [ ] **Techs & Parts & Vendors:** Filter technicians by **Zone** and view **Active Workload**, add custom technicians (`POST /technicians`), custom vendors (`POST /vendors`), and custom spare parts (`POST /parts`).
* [ ] **AMC Contracts:** View clauses, open stored signed PDFs in a new tab (`GET /contracts/{id}/pdf`), create a **Digital AMC** with a required signed PDF upload (`POST /contracts`), and verify non-AMC PDF rejection.
* [ ] **Live Agent Feed & Settings & AI:** Verify SIE model badges (`Qwen/Qwen3.5-4B`, `Qwen/Qwen3-Reranker-0.6B`, `Qwen/Qwen3Guard-Gen-4B`), confidence bars, Guard verdicts, hot-swap LLM settings (`PATCH /settings/ai`), check **WhatsApp & Security** (`GET /settings/status` + `POST /auth/change-password`), and replay the **Guided Tour**.

---

## 9. Level 9 — Digital AMC PDF Upload & Random-PDF Rejection Test

*(Automated via `.\scripts\verify_level_6_and_7.ps1`, or test manually in the UI below.)*

1. **Create Digital AMC (Valid Contract PDF):**
   * Open `http://localhost:3000` -> **AMC Contracts** -> **+ Create Digital AMC (PDF)**.
   * Select a customer, enter a contract reference (e.g., `AMC-2026-IND`), coverage dates, and upload `samples/valid_amc_contract.pdf`.
   * Verify `POST /contracts` returns `201 Created`, stores the uploaded hard-copy PDF in `./storage/contracts/`, extracts/indexes clauses into `amc_clauses`, and renders the clickable PDF filename badge (opens in new tab).
2. **Random / Non-AMC PDF Rejection Gate:**
   * Repeat **+ Create Digital AMC (PDF)** and upload `samples/non_amc_invoice.pdf` (or any unrelated PDF).
   * Verify the backend validation gate rejects the upload with HTTP `400 Bad Request` and displays a clear error toast explaining that the document does not look like an AMC / maintenance contract.

---

## 10. Level 10 — Live WhatsApp Workflow on `+917009518347`

1. **Pre-Flight:**
   * Ensure `.env` has `WHATSAPP_ALLOWED_NUMBERS=+917009518347` (or blank) and `WHATSAPP_BRIDGE_URL=http://127.0.0.1:3001`.
   * Ensure all 3 terminals are running (`cargo run`, `cd web; npm run dev`, `cd bridge; npm start` with QR scanned).
2. **Run the Live WhatsApp Setup & Trigger Script (`docs/whatsapp-live-test.ps1`):**

   ```powershell
   .\docs\whatsapp-live-test.ps1 -TriggerTestMessage
   ```

   * Assigns `+917009518347` to `cust-001` (`Sahyadri Cold Storage`, preserving `+910000011101` in `phone_history`), checks Baileys bridge status, creates a `CH-9082` ticket, and delivers a Guarded Hindi WhatsApp reply directly to `+917009518347`.
   * Without `-TriggerTestMessage`, it configures `+917009518347` and waits for you to send a real voice note, photo, or text from your phone.

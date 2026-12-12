# YantraDesk — Team Testing Guide

**3-person team, one shared repo.** This guide splits work so each person runs a distinct slice without stepping on each other's database state.

---

## Pre-Requisites (Everyone Does This Once)

1. Clone/pull the latest code.
2. Copy `.env.example` → `.env` and fill in `SIE_API_KEY` and `LLM_API_KEY` (Gemini).
3. Each person runs on their own machine with their own `yantradesk.db` — **do not share a DB file**.

**Shared credentials (all machines):**
- Admin Console: `admin@yantradesk.in` / `admin123`
- Backend: `http://127.0.0.1:8080`
- Admin Console UI: `http://localhost:3000`

---

## Start All 3 Services (Each Person, Each Machine)

Open **3 terminals** and run one command per terminal:

| Terminal | Command | What It Does |
|----------|---------|--------------|
| **1** | `cargo run` | Rust backend on port `8080`, seeds fresh SQLite DB |
| **2** | `cd web && npm install && npm run dev` | Next.js Admin Console on port `3000` |
| **3** *(optional — only needed for live WhatsApp)* | `cd bridge && npm install && npm start` | Baileys WhatsApp bridge; scan QR via **Linked Devices** |

Verify backend is up:
```powershell
Invoke-RestMethod -Uri "http://127.0.0.1:8080/health" | ConvertTo-Json
```

---

## Work Split

### Person A — Rust Unit Tests + API Auth + Admin CRUD

**Estimated time:** ~15 minutes, no SIE credits used.

**Step 1 — Rust unit tests (stop `cargo run` first):**
```powershell
cargo test
```
Expected: `15 passed; 0 failed`.

**Step 2 — Restart backend, then run Admin API verification:**
```powershell
cargo run   # Terminal 1
# In another terminal:
.\scripts\verify_admin_apis.ps1
```
Expected: Health check, `401` guard, Supervisor login, Customer/Technician/Vendor CRUD with `phone_history`, `/parts`, and `/settings/ai` all pass.

**Step 3 — Admin Console smoke check (`http://localhost:3000`):**
- [ ] Sign in with `admin@yantradesk.in` / `admin123`
- [ ] Dashboard shows 4 KPI cards
- [ ] Light/Dark theme toggle works (top bar)
- [ ] **Techs & Parts** → **+ Add Spare-Parts Vendor** creates a vendor; edit phone and confirm `phone_history` row appears
- [ ] **Settings & AI** → change LLM model and confirm hot-swap saves without restart

---

### Person B — 5-Case End-to-End Orchestrator Suite

**Estimated time:** ~20 minutes, uses SIE credits (Reranker, Vision, Guard, Whisper).

Ensure `.env` has `WHATSAPP_ALLOWED_NUMBERS=` (blank) so no real WhatsApp messages fire.

**Clean DB first (optional but recommended):**
```powershell
# Stop cargo run, then:
Remove-Item yantradesk.db* -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force storage\media\* -ErrorAction SilentlyContinue
# Restart cargo run
```

**Run the suite:**
```powershell
.\scripts\verify_5_cases.ps1
```

**What to verify for each case:**

| Case | Check |
|------|-------|
| **1 — Happy Path** | `status: "DISPATCHED"`, `SKU-RLY-440` matched, Hindi Guard reply |
| **2 — Ambiguity Gate** | `status: "NEEDS_CLARIFICATION"`, Marathi reply asks for serial |
| **3 — PM Overdue + HITL** | `status: "AWAITING_APPROVAL"` → script auto-approves → `DISPATCHED`, `warranty_decision: "VOID_PM_SKIPPED"` |
| **4 — Repeat-Fault Forensics** | `status: "DISPATCHED"`, `REPEAT_FAULT_CALLBACK`, `customer_share: 0` |
| **5 — 3-Way QC Fraud Hold** | `status: "BILL_DISPUTED"`, `discrepancy_amount: 5300` |

**Then verify the Inspect drawer in the UI:**
- **Tickets & Approvals** → click **Inspect** on any ticket
- Confirm WhatsApp thread bubbles, `GUARD PASS` badge, and SIE timeline are visible
- **3-Way QC Matrix** → Approved `1` vs Tech Consumed `1` vs Vendor Billed `2`, `Blocked ₹5,300`

---

### Person C — SIE Models + Digital AMC + Level 6 Clean QC Closure

**Estimated time:** ~25 minutes, uses SIE credits (Reranker, Embeddings, docling, Vision).

**Step 1 — SIE Reranker smoke test (no backend needed):**
```powershell
$sieKey = (Get-Content .env | Where-Object { $_ -match "^SIE_API_KEY=" }) -replace "^SIE_API_KEY=", ""
$h = @{ Authorization = "Bearer $sieKey"; "Content-Type" = "application/json"; Accept = "application/json" }
$body = @{
  query = @{ text = "outdoor ka overload relay jal gaya" }
  items = @(
    @{ id = "SKU-RLY-440";  text = "Overload Relay 440V (overload relay, chiller relay)" }
    @{ id = "SKU-GAS-R410"; text = "Refrigerant Gas R410A (gas topup, cooling gas)" }
  )
} | ConvertTo-Json -Depth 4
Invoke-RestMethod -Method Post -Uri "https://api.superlinked.com/v1/score/Qwen%2FQwen3-Reranker-0.6B" -Headers $h -Body $body | ConvertTo-Json -Depth 4
```
Expected: `SKU-RLY-440` ranks position `0`.

**Step 2 — Automated Level 6 & 7 script (backend must be running):**
```powershell
.\scripts\verify_level_6_and_7.ps1
```

Expected results:

| Check | Expected |
|-------|----------|
| **Level 7a — Reranker** | `SKU-RLY-440` score > `0.99` |
| **Level 7b — Embeddings** | Dims returned > `0` *(known flaky — see note below)* |
| **Level 7c — Non-AMC PDF rejection** | HTTP `400` |
| **Level 7d — Valid AMC via docling** | Contract created, `clauses > 0`, `docling: true` |
| **Level 6 — Clean QC closure** | `status: "CLOSED"`, `SKU-RLY-440` stock decrements by `1` |

> **Note on Level 7b (Embeddings):** The `BAAI/bge-m3` endpoint sometimes returns `dims: 0` during SIE cold-start. If it fails, wait 60 seconds and re-run just the Level 7b block. The model works (as evidenced by AMC clause indexing in Level 7d).

> **Note on Level 6 SIE Vision timeout:** If the script times out waiting for `old_part_photo_path`, SIE Vision (`Qwen/Qwen3.5-4B`) is still processing. Wait ~30 seconds and re-run. The image is already uploaded; the backend retries the Vision call in the background.

**Step 3 — Digital AMC UI test (`http://localhost:3000`):**
- **AMC Contracts** → **+ Create Digital AMC (PDF)**
- Upload `samples/non_amc_invoice.pdf` → expect error toast: *"Uploaded PDF does not appear to be an AMC..."*
- Upload `samples/valid_amc_contract.pdf` → expect contract card with extracted clauses and a clickable PDF badge

---

## Known Issues & Workarounds

| Issue | Fix |
|-------|-----|
| `BAAI/bge-m3` returns 0 dims | SIE cold-start. Wait 60 s, retry. |
| Level 6 `old_part_photo_path` timeout | SIE Vision still processing. Wait 30 s, re-run script. |
| `verify_5_cases.ps1` Case 5 returns `MISSING_PROOF` | Run on a **clean DB** (see DB reset above). The script uploads the photo in step 5a and needs a fresh ticket. |
| Baileys bridge `401` / QR not refreshing | `bridge/index.js` auto-deletes `auth_info/` on `401` and prints a new QR. Just wait ~5 s. |

---

## Running Everything Together (Full Suite)

After all three sections are individually verified, one person can run the master runner for a final `PASS`/`FAIL` table:

```powershell
# Stop cargo run, reset DB, restart cargo run, then:
.\scripts\run_all_tests.ps1 -SkipCargoTest
```

> Run `cargo test` *before* `cargo run` (they can't share the DB file at the same time), then run the above with `-SkipCargoTest`.

---

## Live WhatsApp Test (Optional — 1 Person Only)

Only one team member needs to do this. Pick the person whose phone will be used.

1. In `.env`, set `WHATSAPP_ALLOWED_NUMBERS=+91XXXXXXXXXX` (your number).
2. All 3 terminals running, QR scanned in Terminal 3.
3. Run:
   ```powershell
   .\docs\whatsapp-live-test.ps1 -TriggerTestMessage
   ```
   This assigns your number to `cust-001`, creates a `CH-9082` ticket, and delivers a Guarded Hindi reply to your WhatsApp.
4. Or skip the script and just send a breakdown text / voice note / serial-plate photo from your phone directly.

**Self-chat mode** (only one phone available): In `bridge/` terminal, set `$env:SELF_CHAT_TEST_ENABLED = "true"` before `npm start`, add your number to **Settings & AI → Strict Whitelist Only**, and message yourself in WhatsApp.

# YantraDesk — Role-Based Testing Guide

**3-person team testing by user role:** Supervisor, Customer, and Technician/Vendor workflows. Each person simulates a real user journey through the system.

---

## Pre-Requisites (Everyone Does This Once)

1. Clone/pull the latest code.
2. Copy `.env.example` → `.env` and fill in `SIE_API_KEY` and `LLM_API_KEY` (Gemini).
3. Each person runs on their own machine with their own `yantradesk.db` — **do not share a DB file**.

**Shared credentials:**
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
| **3** *(optional)* | `cd bridge && npm install && npm start` | Baileys WhatsApp bridge; scan QR via **Linked Devices** |

Verify backend is up:
```powershell
Invoke-RestMethod -Uri "http://127.0.0.1:8080/health" | ConvertTo-Json
```

---

## Role Assignments

### Person A — Operations Supervisor (Admin Console)

**You are:** Vikram Deshmukh, Operations Supervisor managing YantraDesk from the web console.

**Your workflow (~25 minutes):**

#### 1. Login & Dashboard Overview
- Open `http://localhost:3000`
- Sign in: `admin@yantradesk.in` / `admin123`
- Verify Dashboard shows:
  - [ ] 4 KPI cards (Total Tickets, HITL Approvals Pending, Vendor Overbilling Blocked, SIE Audit Events)
  - [ ] Pending Approvals section
  - [ ] Latest Agent Decisions feed
  - [ ] Registered B2B Accounts list
- Test Light/Dark theme toggle (top bar)

#### 2. Create a New B2B Customer
- Navigate to **Customers & Assets**
- Click **+ Add Customer**
- Fill in:
  - Name: `Test Manufacturing`
  - Company: `Test Industries Pvt Ltd`
  - Phone: `+919876543210` (or use `+910000011199` for safe demo)
  - Language: `Hindi`
  - Site Address: `Test MIDC, Pune`
  - Credit Limit: `100000`
- **Save Profile**
- Verify new customer appears in the list

#### 3. Add Custom Equipment & Create Digital AMC
- Find your new customer → **Manage / Assets**
- Click **+ Add Equipment**
  - Serial No: `TEST-CH-001`
  - Model: `TEST-CHILLER-10T`
  - Equipment Type: Select `Chiller` or add custom type
- Navigate to **AMC Contracts** → **+ Create Digital AMC (PDF)**
  - Select your new customer
  - Contract No: `AMC-2026-TEST-01`
  - SLA: `4` hours, Penalty: `3000` ₹/hr
  - PM Interval: `90` days
  - Upload: `samples/valid_amc_contract.pdf`
- **Expected:** Contract card appears with extracted clauses
- **Test rejection gate:** Try uploading `samples/non_amc_invoice.pdf` → expect error toast

#### 4. Review & Approve a Pending Ticket
- Run this command to create a test approval case:
  ```powershell
  $Base = "http://127.0.0.1:8080"
  $login = Invoke-RestMethod -Method Post -Uri "$Base/auth/login" -ContentType "application/json" -Body '{"email":"admin@yantradesk.in","password":"admin123"}'
  $h = @{ Authorization = "Bearer $($login.token)" }
  
  # Trigger Case 3 (PM Overdue) from verify script
  .\scripts\verify_5_cases.ps1
  ```
- In Admin Console → **Tickets & Approvals**
- Find ticket with status `AWAITING_APPROVAL`
- Click **Inspect** to see:
  - [ ] WhatsApp message thread
  - [ ] SIE processing timeline
  - [ ] `GUARD PASS` badges
  - [ ] Cost split breakdown (`OEM / AMC / Customer`)
  - [ ] PM overdue warning
- Click **Approve** → verify ticket moves to `DISPATCHED`

#### 5. 3-Way QC Dispute Settlement
- Navigate to **3-Way QC Matrix**
- Look for ticket with `BILL_DISPUTED` status (from Case 5)
- Verify the matrix shows:
  - Approved Qty: `1`
  - Tech Consumed: `1`
  - Vendor Billed: `2`
  - Discrepancy: `₹5,300`
  - Photo Proof badge: ✓
- Click **Approve Payout** or **Mark Settled** → confirm ticket closes

#### 6. Manage Technicians & Vendors
- **Techs & Parts** → **Field Technicians** tab
  - [ ] Filter by Zone: Select `Navi Mumbai` → verify `Suresh Patil` appears
  - [ ] Check **Active Workload** shows current ticket count
  - [ ] Click **Edit** on a tech → update phone → verify `phone_history` records old number
- **Spare-Parts Vendors** tab
  - [ ] Click **+ Add Spare-Parts Vendor**
  - Name: `Test Spares Co`, Phone: `+919999999999`, Language: `Hindi`
  - **Save** → verify vendor appears

#### 7. Settings & AI Configuration
- Navigate to **Settings & AI**
- **AI Model & API** tab:
  - [ ] Change LLM model (e.g., `gemini-2.0-flash-exp`)
  - [ ] Click **Save AI Settings** → verify no restart needed
- **WhatsApp & Security** tab:
  - [ ] Check Baileys Bridge status (should show `CONNECTED` if Terminal 3 is running)
  - [ ] Test outbound policy: `Prod / Fail-Safe Open` vs `Strict Whitelist Only`
- **Live Agent Feed**:
  - [ ] Verify SIE model badges appear (`Qwen/Qwen3.5-4B`, `Qwen3-Reranker-0.6B`, `Qwen3Guard-Gen-4B`)
  - [ ] Check confidence score bars
  - [ ] Look for `PASS` / `BLOCK` Guard verdicts

---

### Person B — B2B Customer (WhatsApp Simulation)

**You are:** Rajesh Sharma from Sahyadri Cold Storage, reporting equipment breakdowns via WhatsApp.

**Your workflow (~15 minutes):**

#### 1. Quick Automated Customer Journey Test
Run the 5-case orchestrator suite that simulates your WhatsApp interactions:
```powershell
# Ensure WHATSAPP_ALLOWED_NUMBERS is blank in .env
.\scripts\verify_5_cases.ps1
```

**What each case simulates from your perspective:**

| Your Situation | What You Send | What YantraDesk Does | What You Get Back |
|---------------|---------------|----------------------|-------------------|
| **Case 1:** Chiller `CH-9082` stops working | Hindi voice note: *"outdoor ka overload relay jal gaya"* | Fuzzy-matches to `SKU-RLY-440`, verifies PM current, dispatches tech Suresh | Hindi WhatsApp reply: Ticket confirmed, tech on the way |
| **Case 2:** You have 3 DG sets, unclear which failed | Marathi text with vague description | Ambiguity detection: refuses to guess | Marathi reply asking for specific serial number |
| **Case 3:** Chiller breakdown but PM is 42 days overdue | Breakdown report | PM overdue → warranty void → cost quote | English reply: Waiting for supervisor approval, ₹4,200 quote |
| **Case 4:** Same chiller capacitor failed 14 days ago | Report capacitor issue again | Checks history → repeat fault callback | Hindi reply: No charge (covered under callback policy) |
| **Case 5:** New breakdown | Breakdown report | Normal flow → tech fixes → vendor overbills | (Handled transparently, payment blocked) |

#### 2. Verify Your Experience in Admin Console
Have Person A (Supervisor) show you:
- **Tickets & Approvals** → Find your tickets by customer name
- Click **Inspect** on Case 1 ticket:
  - [ ] See your original WhatsApp message (in Hindi/Marathi)
  - [ ] See the AI-translated understanding
  - [ ] See the Guard-verified reply sent back to you
- **Customers & Assets** → Find your company:
  - [ ] Verify your phone number is recorded
  - [ ] See your equipment assets (`CH-9082`, etc.)
  - [ ] Check PM Watchlist for your overdue maintenance

#### 3. Live WhatsApp Test (Optional)
If you want to test with your real phone:
```powershell
# In .env, set: WHATSAPP_ALLOWED_NUMBERS=+91XXXXXXXXXX (your number)
# Make sure Terminal 3 (bridge) is running with QR scanned
.\docs\whatsapp-live-test.ps1 -TriggerTestMessage
```
- You'll receive a real Hindi WhatsApp message about ticket `tkt-XXXXXXXX`
- Try replying: `kab theek hoga?` (When will it be fixed?)
- Check Admin Console **Tickets & Approvals** → **Inspect** to see your message logged

---

### Person C — Field Technician & Vendor (WhatsApp Simulation)

**You are:** Suresh Patil (Technician) and Mahalaxmi Industrial Spares (Vendor), completing repairs and submitting invoices.

**Your workflow (~20 minutes):**

#### 1. Understand Your Role via Automated Test
The Level 6 script simulates your complete workflow:
```powershell
.\scripts\verify_level_6_and_7.ps1
```

**What happens in this test:**

**As Technician (Suresh Patil, +910000022201):**
1. You receive dispatch via WhatsApp (from Case 1 ticket)
2. You complete the repair
3. You send WhatsApp voice note: *"Kaam pura ho gaya"* (Work completed)
4. **Critical:** You send photo of the **old burnt part** (SIE Vision verifies it)
5. System logs your work and moves ticket to QC stage

**As Vendor (Mahalaxmi Spares, +910000033301):**
1. You receive PO for `1x SKU-RLY-440` relay
2. You deliver part and submit invoice via WhatsApp JSON:
   ```json
   {"invoice_no":"INV-2026-CLEAN-01","items":[{"sku":"SKU-RLY-440","qty":1,"unit_rate":3100}]}
   ```
3. **3-Way QC Check happens:**
   - Approved: `1` relay
   - Tech consumed: `1` relay (verified by photo)
   - Vendor billed: `1` relay @ contracted rate `₹3,100`
   - **Result:** ✅ Clean match → Ticket closes, payment approved

#### 2. Test Photo Verification (SIE Vision)
The script generates a test image with text `BURNT OVERLOAD RELAY (SKU-RLY-440)` and uploads it. This simulates you taking a photo of the damaged part.

**Expected:**
- SIE Vision (`Qwen/Qwen3.5-4B`) reads the image
- System records `old_part_photo_path` in the ticket
- Photo appears in Admin Console **Inspect** drawer with ✓ badge

**If timeout occurs:** SIE is still processing. Wait 30 seconds and check Admin Console → ticket should show photo path populated.

#### 3. Test Vendor Fraud Detection (From Case 5)
The Case 5 test simulates you (as vendor) trying to overbill:
- Approved: `1` relay
- Tech consumed: `1` relay
- **You bill:** `2` relays @ `₹4,200` each (inflated rate, contracted is `₹3,100`)

**Expected:**
- 3-Way QC catches **quantity mismatch** AND **rate variance**
- Payment **blocked** (₹5,300 discrepancy)
- You receive WhatsApp dispute notice (Guard-verified)
- Ticket status: `BILL_DISPUTED`

#### 4. Verify Your Profile in Admin Console
Have Person A show you:
- **Techs & Parts** → **Field Technicians** → Find `Suresh Patil`
  - [ ] Zone: `Navi Mumbai`
  - [ ] Skills: `["Chiller","HVAC"]`
  - [ ] Active Workload: Shows current ticket count
  - [ ] Edit phone → verify `phone_history` preserves old number

- **Spare-Parts Vendors** → Find `Mahalaxmi Industrial Spares`
  - [ ] Rate card shows contracted rates per SKU
  - [ ] Lead time hours displayed

#### 5. Stock & Service History Verification
After clean QC closure (Level 6 test):
- **Techs & Parts** → **Spare Parts Catalog** tab
  - [ ] Find `SKU-RLY-440` → verify stock decreased by `1`
- **Customers & Assets** → Select `Sahyadri Cold Storage` → View asset `CH-9082`
  - [ ] Service history shows new `BREAKDOWN` entry with your name
  - [ ] Parts replaced: `[{"sku":"SKU-RLY-440","qty":1}]`

---

## Known Issues & Workarounds

| Issue | Fix |
|-------|-----|
| `BAAI/bge-m3` returns 0 dims | SIE cold-start. Wait 60 s, retry. |
| Level 6 `old_part_photo_path` timeout | SIE Vision still processing. Wait 30 s, re-run script. |
| `verify_5_cases.ps1` Case 5 returns `MISSING_PROOF` | Run on a **clean DB** (stop `cargo run`, delete `yantradesk.db*`, restart). |
| Baileys bridge `401` / QR not refreshing | `bridge/index.js` auto-deletes `auth_info/` on `401` and prints a new QR. Just wait ~5 s. |

---

## Success Criteria (All 3 Roles Verified)

- [ ] **Supervisor** can create customers, AMCs, approve tickets, settle QC disputes, manage techs/vendors
- [ ] **Customer** workflow simulates WhatsApp intake → fuzzy matching → ambiguity gate → warranty checks → Guard replies
- [ ] **Technician/Vendor** workflow simulates dispatch → photo proof → clean/disputed invoices → 3-way QC → closure

**Final check:** Run master test suite for `PASS`/`FAIL` summary:
```powershell
.\scripts\run_all_tests.ps1 -SkipCargoTest
```

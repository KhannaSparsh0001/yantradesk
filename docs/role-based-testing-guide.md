# YantraDesk — Real-World Role-Based Testing Guide

**3-person team, real WhatsApp, zero scripts.** Each person acts as a real user: Supervisor managing ops, Customer reporting breakdowns, and Technician/Vendor completing work.

---

## Setup (Do This Together, 10 Minutes)

### 1. One Machine Runs Everything
Pick one person's laptop to be the "server". Only they need to run the backend.

**Server person does:**
```powershell
# Terminal 1 - Backend
cargo run

# Terminal 2 - Admin Console
cd web
npm run dev

# Terminal 3 - WhatsApp Bridge
cd bridge
npm start
# Scan the QR code with WhatsApp → Linked Devices
```

**Everyone else:** Get the server person's local IP address and open their Admin Console in your browser:
- If on same WiFi: `http://192.168.X.X:3000` (ask server person for their IP)
- Login: `admin@yantradesk.in` / `admin123`

### 2. Configure WhatsApp for Real Numbers
Server person:
- Admin Console → **Settings & AI** → **WhatsApp & Security**
- Bridge Status should show **CONNECTED** (green)
- Select **Prod / Fail-Safe Open** (allows any real WhatsApp number)
- Click **Apply Outbound Policy Live**

### 3. Assign Real Roles & Phone Numbers

**All three people:** Decide who plays which role and share your WhatsApp numbers.

| Role | Who | WhatsApp Number |
|------|-----|----------------|
| **Person A — Supervisor** | _________ | (doesn't need WhatsApp, uses Admin Console only) |
| **Person B — Customer** | _________ | +91__________ |
| **Person C — Technician** | _________ | +91__________ |

**Person A (Supervisor) creates the profiles now:**

---

## Person A — Operations Supervisor (Admin Console Only)

**You are:** Vikram Deshmukh, managing YantraDesk operations from the web console. You never use WhatsApp — only the Admin Console.

### Step 1: Create the Customer Profile (Person B)
- **Customers & Assets** → **+ Add Customer**
  - Name: `[Person B's real name]`
  - Company: `Test Cold Storage Pvt Ltd`
  - Phone: `[Person B's WhatsApp number with +91]`
  - Language: `Hindi` (or their preference)
  - Site Address: `Test MIDC, Pune`
  - Credit Limit: `100000`
- Click **Save Profile**
- Click **Manage / Assets** → **+ Add Equipment**
  - Serial No: `TEST-CH-001`
  - Model: `VOLTAS-CHILLER-20T`
  - Equipment Type: `Chiller`
  - Save
- **AMC Contracts** → **+ Create Digital AMC (PDF)**
  - Customer: Select the one you just created
  - Contract No: `AMC-2026-TEST-01`
  - SLA Response Hours: `4`
  - SLA Penalty: `3000` ₹/hr
  - PM Interval: `90` days
  - Upload: `samples/valid_amc_contract.pdf`
  - Create

**Expected:** Contract card appears with extracted clauses. Tell Person B they're ready.

### Step 2: Create the Technician Profile (Person C)
- **Techs & Parts** → **Field Technicians** → **+ Add Technician**
  - Name: `[Person C's real name]`
  - Phone: `[Person C's WhatsApp number with +91]`
  - Language: `Hindi`
  - Zone: `Pune`
  - Skills: Select `Chiller` and `HVAC`
  - Save

**Expected:** Technician appears in the list. Tell Person C they're ready.

### Step 3: Create a Spare-Parts Vendor Profile (Person C will also play this role)
- **Techs & Parts** → **Spare-Parts Vendors** → **+ Add Spare-Parts Vendor**
  - Vendor Name: `[Person C's name] Spares Co`
  - Phone: `[Person C's WhatsApp number with +91]` (same as technician)
  - Language: `Hindi`
  - Save
- **Add Rate Card:**
  - Vendor: Select the one you just created
  - SKU: `SKU-RLY-440` (from dropdown)
  - Contracted Rate: `3100`
  - Lead Time: `4` hours
  - Save

**Now everyone is registered. Start the workflow!**

---

## Person B — B2B Customer (WhatsApp Only)

**You are:** A cold storage facility manager. Your chiller just broke down. You only have WhatsApp — no access to any console.

### Scenario 1: Report a Breakdown (Hindi Voice Note)

**Send a WhatsApp voice note to the bridge number:**

> "Namaste, humari chiller TEST-CH-001 band ho gayi hai. Outdoor ka overload relay jal gaya lagta hai. Urgent hai, jaldi bhejo technician ko."

*(Translation: Our chiller TEST-CH-001 stopped. The outdoor overload relay seems burnt. It's urgent, send a technician quickly.)*

**OR send text if you prefer:**
```
TEST-CH-001 chiller band ho gayi. Overload relay fault hai.
```

**Expected:**
- Wait 10-20 seconds (SIE is processing audio/text)
- You receive a **Hindi WhatsApp reply** saying:
  - Ticket confirmed (shows ticket ID like `tkt-abc123`)
  - Technician [Person C's name] has been dispatched

**What's happening behind the scenes:**
- Person A can see this in **Tickets & Approvals** → Click **Inspect** to see your message, the AI translation, and the reply

---

### Scenario 2: Ask for Status Update

After 2 minutes, send:
```
Kab theek hoga?
```
*(When will it be fixed?)*

**Expected:** You get a reply saying technician assigned, but no confirmed time yet.

---

### Scenario 3: Report with Unclear Serial Number (Ambiguity Test)

Send:
```
Ek DG set ka problem hai, start nahi ho raha
```
*(One DG set has a problem, not starting)*

**Expected:** 
- System sees you have only 1 asset (`TEST-CH-001` chiller), not a DG set
- You get a reply asking for the **exact serial number** because it's unclear which equipment

---

## Person C — Field Technician & Vendor (WhatsApp Only)

**You are:** A field technician AND the spare parts supplier. You receive jobs via WhatsApp and report completion.

### Step 1: Receive Dispatch Notification

**Check your WhatsApp** after Person B reports the breakdown.

**Expected:** You receive a message like:
> "New Job tkt-abc123: Test Cold Storage Pvt Ltd at Test MIDC, Pune. Asset TEST-CH-001 (VOLTAS-CHILLER-20T). Parts: ["SKU-RLY-440"]. Send voice note + old-part photo upon completion."

---

### Step 2: Complete the Job & Send Photo Proof

**Take a photo** of literally anything and label it mentally as "burnt relay". Or use the sample:
- Use `samples/burnt_overload_relay_SKU-RLY-440.jpg` 
- Or take a photo of a pen/paper with text: "BURNT RELAY SKU-RLY-440"

**Send the photo to WhatsApp with caption:**
```
Kaam ho gaya. TEST-CH-001 relay replace kar diya.
```
*(Work done. Replaced relay on TEST-CH-001)*

**Expected:**
- Wait 15-30 seconds (SIE Vision is reading your photo)
- Person A sees in Admin Console: **Tickets & Approvals** → your ticket now shows `QC_PENDING` status
- Person A can click **Inspect** → see your photo with ✓ badge

---

### Step 3: Submit Vendor Invoice (Clean Case)

Now switch roles — you're the **vendor** submitting the invoice.

**Send this JSON via WhatsApp:**
```json
{"invoice_no":"INV-TEST-001","items":[{"sku":"SKU-RLY-440","qty":1,"unit_rate":3100}]}
```

**Expected:**
- Ticket moves to `CLOSED`
- Person A sees in **3-Way QC Matrix**: Clean match (Approved 1, Tech 1, Vendor 1 @ ₹3100)
- Stock for `SKU-RLY-440` decrements by 1 in **Techs & Parts** → **Spare Parts Catalog**

---

### Step 4: Submit Fraudulent Invoice (Dispute Case)

Start a **new** breakdown cycle (Person B sends another message), then:

**After completing the job, send THIS invoice instead:**
```json
{"invoice_no":"INV-TEST-002","items":[{"sku":"SKU-RLY-440","qty":2,"unit_rate":4200}]}
```
*(You're billing 2 relays @ inflated rate, but you only used 1 @ contracted ₹3100)*

**Expected:**
- Ticket moves to `BILL_DISPUTED`
- Person A sees in **3-Way QC Matrix**: 
  - Approved: 1
  - Tech Consumed: 1
  - Vendor Billed: 2 @ ₹4200
  - Discrepancy: `₹5,300` blocked
- You receive a WhatsApp **dispute notice** explaining the mismatch

---

## Person A — Supervisor Advanced Workflows

While Person B and C are doing WhatsApp flows, you monitor and intervene from the Admin Console.

### Workflow 1: Review Ticket in Inspect Drawer
- **Tickets & Approvals** → Find any ticket → Click **Inspect**
- **Verify you can see:**
  - [ ] Person B's original WhatsApp message (voice transcript or text)
  - [ ] AI understanding of the breakdown
  - [ ] Fuzzy-matched SKU with confidence score
  - [ ] Person C's photo with ✓ Photo Proof badge
  - [ ] `GUARD PASS` badges on all outbound replies
  - [ ] SIE model timeline showing which AI models ran

---

### Workflow 2: Handle a HITL Approval

**Trigger:** Create a customer with **overdue PM** to force approval flow.

- **Customers & Assets** → Create new customer `Test PM Overdue Ltd`
- Add equipment `CH-OVERDUE-01`, but set last PM to 120 days ago (manually in DB or ignore for now)
- When they report breakdown, ticket goes to `AWAITING_APPROVAL`
- **Tickets & Approvals** → Find it → Click **Approve**
- Verify ticket moves to `DISPATCHED`

---

### Workflow 3: Settle QC Dispute

After Person C sends fraudulent invoice (Step 4 above):
- **3-Way QC Matrix** → Find the disputed ticket
- Review the discrepancy
- Click **Approve Payout** (if you decide vendor is right) OR **Mark Settled** (if resolved offline)
- Ticket closes

---

### Workflow 4: Manage Profiles

- **Customers & Assets** → Edit Person B's profile → Change phone number → Save
  - Verify `phone_history` table records the old number (check in DB or Admin Console if visible)
- **Techs & Parts** → Filter technicians by **Zone: Pune** → verify Person C appears
- **Settings & AI** → Change LLM model → Save → verify no restart needed

---

## Success Checklist (All 3 Roles Working Together)

- [ ] **Person B** sends Hindi voice note → receives Hindi Guard-verified reply with ticket ID
- [ ] **Person B** asks status → receives appropriate update without hallucinated times
- [ ] **Person C** receives dispatch in WhatsApp with job details
- [ ] **Person C** sends photo → SIE Vision verifies it, ticket moves to `QC_PENDING`
- [ ] **Person C** sends clean invoice → ticket closes, stock decrements
- [ ] **Person C** sends fraudulent invoice → 3-way QC blocks payment, dispute notice sent
- [ ] **Person A** can inspect any ticket and see full WhatsApp thread + SIE timeline
- [ ] **Person A** can approve HITL tickets
- [ ] **Person A** can settle QC disputes
- [ ] All outbound messages show `GUARD PASS` badge (no harmful content sent)

---

## Troubleshooting

| Issue | Fix |
|-------|-----|
| Person B/C not receiving WhatsApp replies | Check **Settings & AI → WhatsApp & Security**: Bridge must be CONNECTED, outbound policy must be **Prod / Fail-Safe Open** |
| "Your phone number is not registered" | Person A forgot to create Customer/Technician profile. Create it now with exact WhatsApp number. |
| Photo not verified / `old_part_photo_path` null | SIE Vision slow. Wait 30 seconds, check **Inspect** drawer again. |
| Ticket stuck in `NEEDS_CLARIFICATION` | Serial number unclear. Person B needs to send clearer message with exact `TEST-CH-001`. |
| Invoice not creating QC dispute | Make sure you used `qty:2` and `unit_rate:4200` (both mismatches needed for big discrepancy). |

---

## Advanced Scenarios (If You Have Time)

### Scenario: Repeat Fault (No Charge)
1. Person B reports `TEST-CH-001` breakdown → Person C fixes it → closes
2. Wait 2 minutes
3. Person B reports **same equipment, same part** (`SKU-RLY-440` again)
4. Expected: System detects repeat within 30 days → `warranty_decision: REPEAT_FAULT_CALLBACK` → `customer_share: ₹0`

### Scenario: PM Overdue (Void Warranty)
1. Person A creates new customer with equipment that hasn't had PM in 120 days
2. Person B (as that customer) reports breakdown
3. Expected: Ticket goes `AWAITING_APPROVAL` with reason "PM overdue by X days" → warranty voided → customer pays full cost

### Scenario: Multi-Asset Ambiguity
1. Person A adds 3 DG sets to one customer (`DG-101`, `DG-102`, `DG-103`)
2. Person B reports "DG set not starting" (no serial number)
3. Expected: System refuses to guess → `NEEDS_CLARIFICATION` → asks for exact serial

---

## Why This Beats Automated Scripts

✅ You actually **experience** the user journey  
✅ You catch **real UX issues** (message delays, confusing wording, missing info)  
✅ You verify **WhatsApp integration** works end-to-end with real phones  
✅ You see how **Guard safety checks** protect against bad AI replies  
✅ You understand **3-way QC reconciliation** by manually triggering fraud  
✅ You learn the **Admin Console** by actually using it, not reading test output

**When judges/evaluators ask "does it work?", you can demo it live in 5 minutes.**

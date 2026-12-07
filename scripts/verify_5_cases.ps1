$ErrorActionPreference = "Stop"
$BaseUrl = "http://127.0.0.1:8080"

Write-Host "`n=== 0. Supervisor Login ===" -ForegroundColor Cyan
$login = Invoke-RestMethod -Method Post -Uri "$BaseUrl/auth/login" -ContentType "application/json" -Body '{"email":"admin@yantradesk.in","password":"admin123"}'
$h = @{ Authorization = "Bearer $($login.token)" }
Write-Host "Logged in as: $($login.supervisor.name)" -ForegroundColor Green

Write-Host "`n=== Case 1: Happy Path + Fuzzy Match (CH-9082, Hindi) ===" -ForegroundColor Cyan
$c1 = Invoke-RestMethod -Method Post -Uri "$BaseUrl/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000011101","text":"CH-9082 outdoor ka overload relay jal gaya hai"}'
$c1 | ConvertTo-Json -Depth 4

Write-Host "`n=== Case 2: Ambiguity Gate (Multi-Asset DG Set, Marathi, No Guessing) ===" -ForegroundColor Cyan
$c2 = Invoke-RestMethod -Method Post -Uri "$BaseUrl/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000011102","text":"Amcha DG set chalu hot nahiye"}'
$c2 | ConvertTo-Json -Depth 4

Write-Host "`n=== Case 3: PM-Overdue Rule Hold + HITL Approval (CH-4410) ===" -ForegroundColor Cyan
$c3 = Invoke-RestMethod -Method Post -Uri "$BaseUrl/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000011103","text":"CH-4410 chiller overload relay failed"}'
$c3 | ConvertTo-Json -Depth 4

Write-Host "`n--- Approving Case 3 as Supervisor ---" -ForegroundColor Yellow
$c3_app = Invoke-RestMethod -Method Post -Uri "$BaseUrl/tickets/$($c3.ticket_id)/approve" -Headers $h -ContentType "application/json" -Body '{"approved":true,"note":"Customer confirmed billable quote"}'
$c3_app | ConvertTo-Json -Depth 4

Write-Host "`n=== Case 4: 30-Day Repeat-Fault Forensics (CH-9082 Capacitor) ===" -ForegroundColor Cyan
$c4 = Invoke-RestMethod -Method Post -Uri "$BaseUrl/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000011101","text":"CH-9082 fan capacitor phook gaya again"}'
$c4 | ConvertTo-Json -Depth 4

Write-Host "`n=== Case 5: 3-Way QC & Vendor Invoice Fraud Hold ===" -ForegroundColor Cyan
Write-Host "5a. Generating sample old-part proof image & logging Technician completion via /whatsapp/inbound..."
Add-Type -AssemblyName System.Drawing
$proofPath = Join-Path $env:TEMP "yantradesk_old_relay_proof.jpg"
$bmp = New-Object System.Drawing.Bitmap 420, 140
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$gfx.Clear([System.Drawing.Color]::White)
$font = New-Object System.Drawing.Font("Arial", 14, [System.Drawing.FontStyle]::Bold)
$gfx.DrawString("BURNT OVERLOAD RELAY", $font, [System.Drawing.Brushes]::DarkRed, 20, 30)
$gfx.DrawString("PART: SKU-RLY-440 (REPLACED)", $font, [System.Drawing.Brushes]::Black, 20, 75)
$bmp.Save($proofPath, [System.Drawing.Imaging.ImageFormat]::Jpeg)
$gfx.Dispose(); $bmp.Dispose()

curl.exe -s -X POST "$BaseUrl/whatsapp/inbound" `
  -F "sender_phone=+910000022201" `
  -F "media_type=image" `
  -F "text=Replaced 1 overload relay SKU-RLY-440" `
  -F "file=@$proofPath" | Out-Host
Start-Sleep -Seconds 4

Write-Host "5b. Vendor submits inflated invoice (2 relays @ 4200 vs contracted 3100)..."
$c5_vend = Invoke-RestMethod -Method Post -Uri "$BaseUrl/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000033301","text":"{\"invoice_no\":\"INV-2026-991\",\"items\":[{\"sku\":\"SKU-RLY-440\",\"qty\":2,\"unit_rate\":4200}]}"}'
$c5_vend | ConvertTo-Json -Depth 4

Write-Host "`n=== Checking QC Disputes & Audit Feed ===" -ForegroundColor Cyan
$disputes = Invoke-RestMethod -Uri "$BaseUrl/qc/disputes" -Headers $h
Write-Host "Active QC Disputes: $($disputes.Count)" -ForegroundColor Yellow
$disputes | ConvertTo-Json -Depth 4

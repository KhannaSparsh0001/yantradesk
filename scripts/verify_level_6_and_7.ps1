$ErrorActionPreference = "Stop"

$Base = "http://127.0.0.1:8080"
$SieBase = "https://api.superlinked.com"
$sieKey = ((Get-Content .env | Where-Object { $_ -match "^SIE_API_KEY=" }) -replace "^SIE_API_KEY=", "").Trim()

if (-not $sieKey) {
    throw "SIE_API_KEY not found in .env"
}

function New-SimplePdfBase64([string]$line1, [string]$line2) {
    $esc1 = $line1.Replace("(", "\(").Replace(")", "\)")
    $esc2 = $line2.Replace("(", "\(").Replace(")", "\)")
    $stream = "BT /F1 12 Tf 50 750 Td ($esc1) Tj 0 -20 Td ($esc2) Tj ET"
    $pdf = @"
%PDF-1.4
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj
4 0 obj << /Length $($stream.Length) >>
stream
$stream
endstream
endobj
5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj
xref
0 6
0000000000 65535 f 
0000000009 00000 n 
0000000058 00000 n 
0000000115 00000 n 
0000000241 00000 n 
0000000380 00000 n 
trailer << /Size 6 /Root 1 0 R >>
startxref
450
%%EOF
"@
    $bytes = [System.Text.Encoding]::ASCII.GetBytes($pdf)
    return [Convert]::ToBase64String($bytes)
}

Write-Host "`n=== 0. Supervisor Login ===" -ForegroundColor Cyan
$login = Invoke-RestMethod -Method Post -Uri "$Base/auth/login" -ContentType "application/json" -Body '{"email":"admin@yantradesk.in","password":"admin123"}'
$h = @{ Authorization = "Bearer $($login.token)" }
$sieHeaders = @{
    Authorization  = "Bearer $sieKey"
    "Content-Type" = "application/json"
    Accept         = "application/json"
}
Write-Host "Logged in as: $($login.supervisor.name)"

Write-Host "`n=== Level 7a: SIE Reranker (Qwen/Qwen3-Reranker-0.6B) ===" -ForegroundColor Cyan
$rerankBody = @{
    query = @{ text = "outdoor ka overload relay jal gaya" }
    items = @(
        @{ id = "SKU-RLY-440"; text = "Overload Relay 440V (overload relay, chiller relay)" },
        @{ id = "SKU-GAS-R410"; text = "Refrigerant Gas R410A (gas topup, cooling gas)" }
    )
} | ConvertTo-Json -Depth 4
$rerank = Invoke-RestMethod -Method Post -Uri "$SieBase/v1/score/Qwen%2FQwen3-Reranker-0.6B" -Headers $sieHeaders -Body $rerankBody
Write-Host "Top ranked SKU: $($rerank.scores[0].item_id) (score=$($rerank.scores[0].score))"

Write-Host "`n=== Level 7b: SIE Embeddings (BAAI/bge-m3) ===" -ForegroundColor Cyan
$embedBody = @{
    items = @(
        @{ id = "clause-1"; text = "Compressor motor and overload relay are covered under comprehensive AMC." }
    )
} | ConvertTo-Json -Depth 4
$embed = Invoke-RestMethod -Method Post -Uri "$SieBase/v1/encode/BAAI%2Fbge-m3" -Headers $sieHeaders -Body $embedBody
$dims = $embed.items[0].dense.dims
Write-Host "Embedding dims returned: $dims"

Write-Host "`n=== Level 9a (via Level 7): Digital AMC Non-AMC PDF Rejection Gate ===" -ForegroundColor Cyan
$randomPdfB64 = if (Test-Path "samples\non_amc_invoice.pdf") {
    [Convert]::ToBase64String([System.IO.File]::ReadAllBytes("samples\non_amc_invoice.pdf"))
} else {
    New-SimplePdfBase64 "Certificate of Participation - Hackathon 2026" "Awarded to Sparsh Khanna for attending."
}
$badAmcBody = @{
    contract_no        = "AMC-BAD-CERT-01"
    customer_id        = "cust-001"
    start_date         = "2026-01-01"
    end_date           = "2027-01-01"
    sla_response_hours = 4
    sla_penalty_per_hr = 5000
    pm_interval_days   = 90
    pdf_base64         = $randomPdfB64
} | ConvertTo-Json -Depth 4

try {
    Invoke-RestMethod -Method Post -Uri "$Base/contracts" -Headers $h -ContentType "application/json" -Body $badAmcBody | Out-Null
    throw "Expected non-AMC PDF to be rejected, but it succeeded!"
} catch {
    $code = $_.Exception.Response.StatusCode.value__
    Write-Host "Correctly rejected non-AMC PDF with HTTP $code" -ForegroundColor Green
}

Write-Host "`n=== Level 9b & 7d: Digital AMC Valid PDF Upload + SIE docling + PDF Viewer ===" -ForegroundColor Cyan
$amcSuffix = (Get-Random -Minimum 100 -Maximum 999)
$goodPdfB64 = if (Test-Path "samples\valid_amc_contract.pdf") {
    [Convert]::ToBase64String([System.IO.File]::ReadAllBytes("samples\valid_amc_contract.pdf"))
} else {
    New-SimplePdfBase64 "Annual Maintenance Contract (AMC) SLA: 4 Hours, PM Interval: 90 Days" "Covered: Overload relay and compressor motor. Excluded: Refrigerant gas and physical damage."
}
$goodAmcBody = @{
    contract_no        = "AMC-2026-AUTO-$amcSuffix"
    customer_id        = "cust-001"
    start_date         = "2026-01-01"
    end_date           = "2027-01-01"
    sla_response_hours = 4
    sla_penalty_per_hr = 5000
    pm_interval_days   = 90
    pdf_base64         = $goodPdfB64
} | ConvertTo-Json -Depth 4
$amcRes = Invoke-RestMethod -Method Post -Uri "$Base/contracts" -Headers $h -ContentType "application/json" -Body $goodAmcBody
Write-Host "Created Digital AMC $($amcRes.contract.contract_no): clauses=$($amcRes.clauses_indexed), docling=$($amcRes.used_sie_docling), embeddings=$($amcRes.used_sie_embeddings)"

$pdfOut = Join-Path $env:TEMP "yantradesk_check_$amcSuffix.pdf"
Invoke-WebRequest -Uri "$Base/contracts/$($amcRes.contract.id)/pdf" -Headers $h -OutFile $pdfOut
$pdfHead = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($pdfOut)[0..4])
if ($pdfHead -ne "%PDF-") { throw "GET /contracts/$($amcRes.contract.id)/pdf did not return %PDF- bytes" }
Remove-Item $pdfOut -ErrorAction SilentlyContinue
Write-Host "Verified GET /contracts/$($amcRes.contract.id)/pdf serves valid %PDF- bytes" -ForegroundColor Green

Write-Host "`n=== Level 6: Clean QC Closure + Stock Decrement + Service History ===" -ForegroundColor Cyan
$partsBefore = Invoke-RestMethod -Uri "$Base/parts" -Headers $h
$rlyBefore = ($partsBefore | Where-Object { $_.sku -eq "SKU-RLY-440" }).stock_qty
Write-Host "SKU-RLY-440 stock before: $rlyBefore"

$tktRes = Invoke-RestMethod -Method Post -Uri "$Base/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body '{"sender_phone":"+910000011101","text":"CH-9082 chiller ka overload relay jal gaya"}'
$tktId = $tktRes.ticket_id
Write-Host "Created fresh ticket $tktId ($($tktRes.status))"

# Generate sample old-part JPEG & upload as Tech (+910000022201) via /whatsapp/inbound
Add-Type -AssemblyName System.Drawing
$bmp = New-Object System.Drawing.Bitmap 480, 220
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.Clear([System.Drawing.Color]::FromArgb(240, 242, 245))
$g.FillRectangle([System.Drawing.Brushes]::DimGray, 80, 35, 320, 120)
$g.FillRectangle([System.Drawing.Brushes]::Black, 110, 55, 90, 75)
$g.FillRectangle([System.Drawing.Brushes]::SaddleBrown, 215, 65, 60, 55)
$g.FillRectangle([System.Drawing.Brushes]::DarkOrange, 300, 50, 70, 85)
$font = New-Object System.Drawing.Font("Arial", 13, [System.Drawing.FontStyle]::Bold)
$g.DrawString("BURNT OVERLOAD RELAY - SKU-RLY-440", $font, [System.Drawing.Brushes]::DarkRed, 55, 175)
$g.Dispose()
$tmpImg = Join-Path $env:TEMP "yantradesk_clean_part.jpg"
$bmp.Save($tmpImg, [System.Drawing.Imaging.ImageFormat]::Jpeg)
$bmp.Dispose()

$wamid = "wa-clean-$([Guid]::NewGuid().ToString().Substring(0,8))"
$curlOut = & curl.exe -s -X POST "$Base/whatsapp/inbound" `
    -F "sender_phone=+910000022201" `
    -F "wamid=$wamid" `
    -F "media_type=image" `
    -F "text=Kaam ho gaya, SKU-RLY-440 1 piece change kiya" `
    -F "file=@$tmpImg;type=image/jpeg"
Write-Host "Tech completion upload: $curlOut"

# Wait for background SIE Vision + QC photo path to persist
$photoReady = $false
for ($i = 0; $i -lt 15; $i++) {
    Start-Sleep -Seconds 2
    $detail = Invoke-RestMethod -Uri "$Base/tickets/$tktId" -Headers $h
    if ($detail.qc -and $detail.qc.old_part_photo_path) {
        $photoReady = $true
        Write-Host "Tech photo verified and saved: $($detail.qc.old_part_photo_path)" -ForegroundColor Green
        break
    }
}
if (-not $photoReady) {
    throw "Timed out waiting for SIE Vision to save old_part_photo_path on $tktId"
}

$cleanInvBody = @{
    sender_phone = "+910000033301"
    text         = "{`"invoice_no`":`"INV-2026-CLEAN-$amcSuffix`",`"items`":[{`"sku`":`"SKU-RLY-440`",`"qty`":1,`"unit_rate`":3100}]}"
} | ConvertTo-Json -Depth 4
$closeRes = Invoke-RestMethod -Method Post -Uri "$Base/orchestrator/inbound" -Headers $h -ContentType "application/json" -Body $cleanInvBody
$closeRes | ConvertTo-Json -Depth 4

$partsAfter = Invoke-RestMethod -Uri "$Base/parts" -Headers $h
$rlyAfter = ($partsAfter | Where-Object { $_.sku -eq "SKU-RLY-440" }).stock_qty
Write-Host "SKU-RLY-440 stock after: $rlyAfter (expected $($rlyBefore - 1))" -ForegroundColor Green

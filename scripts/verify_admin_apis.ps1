$ErrorActionPreference = "Stop"
$Base = "http://127.0.0.1:8080"

function Assert-True([bool]$cond, [string]$msg) {
    if (-not $cond) { throw "ASSERTION FAILED: $msg" }
}

Write-Host "`n=== 1. Health & Auth Guard ===" -ForegroundColor Cyan
$health = Invoke-RestMethod -Uri "$Base/health"
Assert-True ($health.status -eq "ok") "Health check failed"
Write-Host "Health OK (db=$($health.database))" -ForegroundColor Green

$unauthStatus = 0
try {
    Invoke-RestMethod -Uri "$Base/customers" | Out-Null
} catch {
    $unauthStatus = $_.Exception.Response.StatusCode.value__
}
Assert-True ($unauthStatus -eq 401) "Expected 401 on unauthenticated /customers, got $unauthStatus"
Write-Host "401 Unauthorized guard OK" -ForegroundColor Green

$login = Invoke-RestMethod -Method Post -Uri "$Base/auth/login" -ContentType "application/json" -Body '{"email":"admin@yantradesk.in","password":"admin123"}'
$h = @{ Authorization = "Bearer $($login.token)" }
Write-Host "Login OK: $($login.supervisor.email)" -ForegroundColor Green

Write-Host "`n=== 2. Customer CRUD + phone_history ===" -ForegroundColor Cyan
$suffix = Get-Random -Minimum 100 -Maximum 999
$cust = Invoke-RestMethod -Method Post -Uri "$Base/customers" -Headers $h -ContentType "application/json" -Body (@{
    name               = "Auto Test Ops $suffix"
    company_name       = "Auto HVAC Pvt Ltd"
    phone              = "+910000088$suffix"
    preferred_language = "hi"
    site_address       = "MIDC Chakan"
    credit_limit       = 150000
} | ConvertTo-Json)
Assert-True ($cust.id -like "cust-*") "Customer creation failed"

Invoke-RestMethod -Method Patch -Uri "$Base/customers/$($cust.id)" -Headers $h -ContentType "application/json" -Body (@{
    phone = "+910000099$suffix"
} | ConvertTo-Json) | Out-Null

$custDetail = Invoke-RestMethod -Uri "$Base/customers/$($cust.id)" -Headers $h
Assert-True ($custDetail.phone_history.Count -ge 1) "Expected customer phone_history entry"
Write-Host "Customer CRUD + phone_history OK ($($cust.id))" -ForegroundColor Green

Write-Host "`n=== 3. Technician CRUD + phone_history ===" -ForegroundColor Cyan
$tech = Invoke-RestMethod -Method Post -Uri "$Base/technicians" -Headers $h -ContentType "application/json" -Body (@{
    name               = "Auto Tech $suffix"
    phone              = "+910000077$suffix"
    preferred_language = "mr"
    zone               = "Pune"
    skills             = @("Chiller", "HVAC")
} | ConvertTo-Json)
Assert-True ($tech.id -like "tech-*") "Technician creation failed"

Invoke-RestMethod -Method Patch -Uri "$Base/technicians/$($tech.id)" -Headers $h -ContentType "application/json" -Body (@{
    phone = "+910000066$suffix"
} | ConvertTo-Json) | Out-Null

$techDetail = Invoke-RestMethod -Uri "$Base/technicians/$($tech.id)" -Headers $h
Assert-True ($techDetail.phone_history.Count -ge 1) "Expected technician phone_history entry"
Write-Host "Technician CRUD + phone_history OK ($($tech.id))" -ForegroundColor Green

Write-Host "`n=== 4. Vendor CRUD + phone_history ===" -ForegroundColor Cyan
$vend = Invoke-RestMethod -Method Post -Uri "$Base/vendors" -Headers $h -ContentType "application/json" -Body (@{
    vendor_name     = "Auto Spares $suffix"
    vendor_phone    = "+910000055$suffix"
    vendor_language = "hi"
    sku             = "SKU-RLY-440"
    contracted_rate = 3050
    lead_time_hours = 6
} | ConvertTo-Json)
Assert-True ($vend.vendor_id -like "vend-*") "Vendor creation failed"

Invoke-RestMethod -Method Patch -Uri "$Base/vendors/$($vend.vendor_id)" -Headers $h -ContentType "application/json" -Body (@{
    vendor_phone = "+910000044$suffix"
} | ConvertTo-Json) | Out-Null

$vendDetail = Invoke-RestMethod -Uri "$Base/vendors/$($vend.vendor_id)" -Headers $h
Assert-True ($vendDetail.phone_history.Count -ge 1) "Expected vendor phone_history entry"
Write-Host "Vendor CRUD + phone_history OK ($($vend.vendor_id))" -ForegroundColor Green

Write-Host "`n=== 5. Parts & AI Settings Endpoints ===" -ForegroundColor Cyan
$parts = Invoke-RestMethod -Uri "$Base/parts" -Headers $h
Assert-True ($parts.Count -ge 4) "Expected >= 4 seeded parts"

$ai = Invoke-RestMethod -Uri "$Base/settings/ai" -Headers $h
Assert-True (-not [string]::IsNullOrWhiteSpace($ai.llm_model)) "Expected llm_model in /settings/ai"
Write-Host "Parts ($($parts.Count)) & AI Settings (model=$($ai.llm_model)) OK" -ForegroundColor Green

Write-Host "`n=== 6. PM Watchlist & QC Resolve Endpoint Guards ===" -ForegroundColor Cyan
$pm = Invoke-RestMethod -Uri "$Base/assets/pm-watchlist" -Headers $h
Assert-True ($pm.Count -ge 1) "Expected >= 1 asset in /assets/pm-watchlist"

$qcBadStatus = 0
try {
    Invoke-RestMethod -Method Post -Uri "$Base/qc/nonexistent-tkt/resolve" -Headers $h -ContentType "application/json" -Body '{"resolution":"PASSED","reason":"test"}' | Out-Null
} catch {
    $qcBadStatus = $_.Exception.Response.StatusCode.value__
}
Assert-True ($qcBadStatus -eq 404) "Expected 404 on unknown QC resolve, got $qcBadStatus"
Write-Host "PM Watchlist ($($pm.Count) assets) & QC Resolve 404 Guard OK" -ForegroundColor Green

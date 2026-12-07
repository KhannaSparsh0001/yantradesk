param(
    [switch]$SkipCargoTest
)

$ErrorActionPreference = "Stop"
$results = @()

function Run-Stage([string]$Name, [scriptblock]$Action) {
    Write-Host "`n============================================================" -ForegroundColor Magenta
    Write-Host "RUNNING: $Name" -ForegroundColor Magenta
    Write-Host "============================================================" -ForegroundColor Magenta
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    try {
        & $Action
        if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) {
            throw "Command exited with code $LASTEXITCODE"
        }
        $sw.Stop()
        $script:results += [PSCustomObject]@{
            Suite    = $Name
            Status   = "PASS"
            Duration = "$([math]::Round($sw.Elapsed.TotalSeconds, 1))s"
        }
    } catch {
        $sw.Stop()
        Write-Host "FAILED ($Name): $_" -ForegroundColor Red
        $script:results += [PSCustomObject]@{
            Suite    = $Name
            Status   = "FAIL"
            Duration = "$([math]::Round($sw.Elapsed.TotalSeconds, 1))s"
        }
        throw
    }
}

if (-not $SkipCargoTest) {
    Run-Stage "1. Rust Unit Tests (cargo test)" { cargo test }
}

Run-Stage "2. Admin APIs, CRUD & phone_history" { & "$PSScriptRoot\verify_admin_apis.ps1" }
Run-Stage "3. 5-Case E2E Orchestrator & 3-Way QC" { & "$PSScriptRoot\verify_5_cases.ps1" }
Run-Stage "4. SIE Models, Digital AMC PDF Gate & Level 6 Closure" { & "$PSScriptRoot\verify_level_6_and_7.ps1" }

Write-Host "`n==================== TEST SUITE SUMMARY ====================" -ForegroundColor Cyan
$results | Format-Table -AutoSize

#Requires -Version 7
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
<#
.SYNOPSIS
  Fast offline Detection-as-Data (extract-pack) smoke for blacklink-scanner v3.

.DESCRIPTION
  No network. Validates features extract-pack docs, demo SEO pack, multi-stack IR pack,
  redirect pack (fixture + temp HTML), SOC scenario packs (DB/Vault/K8s/MQ),
  and case/scan help export-handoff text. Exit 0 only when all cases pass.

.PARAMETER Exe
  Path to blacklink-scanner executable (relative to repo root or absolute).

.PARAMETER SkipMultiStack
  Skip the large multi-stack-ir-peels pack case.

.EXAMPLE
  pwsh -File scripts/offline-pack-smoke.ps1
#>
param(
  [string]$Exe = "target\debug\blacklink-scanner.exe",
  [switch]$SkipMultiStack
)

$ErrorActionPreference = "Stop"
$failures = New-Object System.Collections.Generic.List[string]
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $root

$exePath = if ([System.IO.Path]::IsPathRooted($Exe)) { $Exe } else { Join-Path $root $Exe }
if (!(Test-Path $exePath)) {
  $release = Join-Path $root "target\release\blacklink-scanner.exe"
  if (Test-Path $release) { $exePath = $release }
  else { throw "Executable not found: $Exe. Build first: cargo build --offline" }
}

function Add-Failure([string]$Name, [string]$Message) {
  $script:failures.Add(($Name + ": " + $Message)) | Out-Null
}

function Quote-CmdArg([string]$Value) {
  '"' + ($Value -replace '"', '\"') + '"'
}

function Invoke-PackCase {
  param(
    [string]$Name,
    [string[]]$CommandArgs,
    [int[]]$AllowedExitCodes = @(0),
    [string[]]$MustContain = @(),
    [string[]]$MustContainAny = @(),
    [int]$MinHostHits = 0,
    [string]$HostNeedle = "bad.example",
    [int]$TimeoutSec = 180
  )
  Write-Host ("== " + $Name + " ==")
  $argLine = ($CommandArgs | ForEach-Object { Quote-CmdArg $_ }) -join " "
  $startInfo = New-Object System.Diagnostics.ProcessStartInfo
  $startInfo.FileName = $exePath
  $startInfo.Arguments = $argLine
  $startInfo.WorkingDirectory = $root
  $startInfo.UseShellExecute = $false
  $startInfo.CreateNoWindow = $true
  $startInfo.RedirectStandardOutput = $true
  $startInfo.RedirectStandardError = $true
  $process = New-Object System.Diagnostics.Process
  $process.StartInfo = $startInfo
  [void]$process.Start()
  $stdoutTask = $process.StandardOutput.ReadToEndAsync()
  $stderrTask = $process.StandardError.ReadToEndAsync()
  if (!$process.WaitForExit($TimeoutSec * 1000)) {
    try { $process.Kill() } catch {}
    Add-Failure $Name ("timed out after " + $TimeoutSec + "s")
    return
  }
  $exitCode = $process.ExitCode
  $output = $stdoutTask.Result + $stderrTask.Result
  if ($AllowedExitCodes -notcontains $exitCode) {
    Add-Failure $Name ("unexpected exit code " + $exitCode + "; expected " + ($AllowedExitCodes -join ", "))
  }
  foreach ($needle in $MustContain) {
    if ($output -notlike ("*" + $needle + "*")) {
      Add-Failure $Name ("missing expected text: " + $needle)
    }
  }
  if ($MustContainAny.Count -gt 0) {
    $anyHit = $false
    foreach ($needle in $MustContainAny) {
      if ($output -like ("*" + $needle + "*")) { $anyHit = $true; break }
    }
    if (-not $anyHit) {
      Add-Failure $Name ("missing any of: " + ($MustContainAny -join ", "))
    }
  }
  if ($MinHostHits -gt 0) {
    $hits = ([regex]::Matches($output, [regex]::Escape($HostNeedle))).Count
    if ($hits -lt $MinHostHits) {
      Add-Failure $Name ("expected at least " + $MinHostHits + " host hits for '" + $HostNeedle + "', got " + $hits)
    } else {
      Write-Host ("   host hits (" + $HostNeedle + ")=" + $hits + " (min " + $MinHostHits + ")")
    }
  }
  Write-Host ("   exit=" + $exitCode)
}

Write-Host ("offline-pack-smoke: exe=" + $exePath)
Write-Host ("offline-pack-smoke: root=" + $root)

Invoke-PackCase `
  -Name "v3-features-extract-pack" `
  -CommandArgs @("features") `
  -MustContain @("extract-pack", "packAudit", "case export") `
  -MustContainAny @("multi-stack-ir-peels", "Detection-as-Data", "blacklink.extract-pack", "PACKS.md") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-extract-pack-demo-seo" `
  -CommandArgs @(
    "extract",
    "examples/fixtures/static/robots-meta-pack.html",
    "--extract-pack", "examples/extract-packs/demo-seo-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/demo-seo-sinks.json", "demo-seo-sinks") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

if (-not $SkipMultiStack) {
  Invoke-PackCase `
    -Name "v3-extract-pack-multistack-ir" `
    -CommandArgs @(
      "extract",
      "examples/fixtures/static/pack-multistack-ir.html",
      "--extract-pack", "examples/extract-packs/multi-stack-ir-peels.json",
      "--external-only"
    ) `
    -MustContain @("extract_pack=examples/extract-packs/multi-stack-ir-peels.json", "multi-stack-ir-peels") `
    -MinHostHits 8 `
    -HostNeedle "pack-" `
    -TimeoutSec 300
} else {
  Write-Host "== v3-extract-pack-multistack-ir == SKIPPED (-SkipMultiStack)"
}

Invoke-PackCase `
  -Name "v3-extract-pack-redirect" `
  -CommandArgs @(
    "extract",
    "examples/fixtures/static/ir-js-redirect-carriers.html",
    "--extract-pack", "examples/extract-packs/redirect-obfuscation-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/redirect-obfuscation-sinks.json") `
  -MustContainAny @("static-winloc.bad.example", "static-replace.bad.example", "static-self.bad.example") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

$tmpDir = Join-Path $root "reports\tmp"
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
$tmpHtml = Join-Path $tmpDir "offline-pack-smoke-redirect.html"
$tmpBody = @"
<!DOCTYPE html>
<html><head><title>offline pack smoke temp redirect</title>
<script>
location.href = "https://tmp-loc.bad.example/t";
window.location.replace("https://tmp-replace.bad.example/r");
</script>
</head><body>ok</body></html>
"@
Set-Content -Path $tmpHtml -Value $tmpBody -Encoding utf8

Invoke-PackCase `
  -Name "v3-extract-pack-temp-redirect" `
  -CommandArgs @(
    "extract",
    $tmpHtml,
    "--extract-pack", "examples/extract-packs/redirect-obfuscation-sinks.json",
    "--external-only"
  ) `
  -MustContainAny @("tmp-loc.bad.example", "tmp-replace.bad.example") `
  -MinHostHits 1 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

# --- SOC scenario packs (Detection-as-Data pairs used by GUI Scenario launch) ---
$socFixture = "examples/fixtures/static/pack-soc-scenario-sinks.html"

Invoke-PackCase `
  -Name "v3-extract-pack-soc-db-admin" `
  -CommandArgs @(
    "extract", $socFixture,
    "--extract-pack", "examples/extract-packs/db-admin-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/db-admin-sinks.json") `
  -MustContainAny @("db-pma.bad.example", "db-adminer.bad.example", "db-pg.bad.example", "db-cb.bad.example") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

Invoke-PackCase `
  -Name "v3-extract-pack-soc-vault" `
  -CommandArgs @(
    "extract", $socFixture,
    "--extract-pack", "examples/extract-packs/secrets-manager-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/secrets-manager-sinks.json") `
  -MustContainAny @("vault-ui.bad.example", "vault-script.bad.example", "vault-json.bad.example", "infisical.bad.example") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

Invoke-PackCase `
  -Name "v3-extract-pack-soc-k8s" `
  -CommandArgs @(
    "extract", $socFixture,
    "--extract-pack", "examples/extract-packs/k8s-service-mesh-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/k8s-service-mesh-sinks.json") `
  -MustContainAny @("k8s-dash.bad.example", "argo.bad.example", "kiali.bad.example", "k8s-frame.bad.example") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

Invoke-PackCase `
  -Name "v3-extract-pack-soc-mq" `
  -CommandArgs @(
    "extract", $socFixture,
    "--extract-pack", "examples/extract-packs/message-queue-sinks.json",
    "--external-only"
  ) `
  -MustContain @("extract_pack=examples/extract-packs/message-queue-sinks.json") `
  -MustContainAny @("rabbit.bad.example", "kafka.bad.example", "emqx.bad.example", "mq-json.bad.example") `
  -MinHostHits 2 `
  -HostNeedle "bad.example" `
  -TimeoutSec 60

Invoke-PackCase `
  -Name "v3-extract-pack-soc-combined" `
  -CommandArgs @(
    "extract", $socFixture,
    "--extract-pack", "examples/extract-packs/db-admin-sinks.json",
    "--extract-pack", "examples/extract-packs/secrets-manager-sinks.json",
    "--extract-pack", "examples/extract-packs/k8s-service-mesh-sinks.json",
    "--extract-pack", "examples/extract-packs/message-queue-sinks.json",
    "--external-only"
  ) `
  -MustContainAny @("db-pma.bad.example", "vault-ui.bad.example", "k8s-dash.bad.example", "rabbit.bad.example") `
  -MinHostHits 6 `
  -HostNeedle "bad.example" `
  -TimeoutSec 90

Invoke-PackCase `
  -Name "v3-case-help-export-handoff" `
  -CommandArgs @("case", "--help") `
  -MustContain @("packAudit", "export") `
  -MustContainAny @("out.sarif", ".sarif", "API") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-case-help-monitor-only" `
  -CommandArgs @("case", "--help") `
  -MustContain @("monitor-only", "list") `
  -MustContainAny @("monitor:<job_id>", "monitor_origin", "Mon") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-scan-help-soc-scenarios" `
  -CommandArgs @("scan", "--help") `
  -MustContain @("extract-pack", "heuristic-pack", "i-am-authorized") `
  -MustContainAny @("db-admin-sinks", "db-console", "PACKS.md") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-monitor-help-auth-handoff" `
  -CommandArgs @("monitor", "--help") `
  -MustContain @("i-am-authorized", "packAudit") `
  -MustContainAny @("case export", "/api/v1/monitor/jobs", "monitor/jobs") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-api-help-monitor-export" `
  -CommandArgs @("api", "--help") `
  -MustContain @("export", "i_am_authorized") `
  -MustContainAny @("monitor/jobs", "/api/v1/monitor", "packAudit") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-profile-help-pack-handoff" `
  -CommandArgs @("profile", "--help") `
  -MustContain @("incident", "i-am-authorized") `
  -MustContainAny @("extract-pack", "packAudit", "case export") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-gui-help-monitor-export" `
  -CommandArgs @("gui", "--help") `
  -MustContain @("F1", "monitor") `
  -MustContainAny @("packAudit", "case export", "i-am-authorized", "Settings", "History", "Active case", "活动案件") `
  -TimeoutSec 30

Invoke-PackCase `
  -Name "v3-features-help-monitor-handoff" `
  -CommandArgs @("features") `
  -MustContain @("packAudit", "last_case_id") `
  -MustContainAny @("持续监控", "Continuous monitoring", "monitor") `
  -TimeoutSec 60

Invoke-PackCase `
  -Name "v3-root-help-soc-map" `
  -CommandArgs @("--help") `
  -MustContain @("scan", "case", "monitor", "api") `
  -MustContainAny @("i-am-authorized", "packAudit", "PACKS.md", "export") `
  -TimeoutSec 30

if ($failures.Count -gt 0) {
  Write-Host ("`nFAILED (" + $failures.Count + "):")
  foreach ($failure in $failures) {
    Write-Host (" - " + $failure)
  }
  exit 1
}

Write-Host "`nAll offline pack smoke checks passed."
exit 0

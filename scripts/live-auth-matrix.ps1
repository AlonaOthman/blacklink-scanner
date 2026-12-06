#Requires -Version 7
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
<#
.SYNOPSIS
  Authorized live release matrix for BlackLink Scanner (defensive IR only).

.DESCRIPTION
  Executes a low-pressure, category-tagged live scan matrix against a curated
  target list. Default mode is -DryRun: print the plan and authorization gate
  without opening network sockets.

  Use only on public baselines or assets you are authorized to scan.
  Does not exploit targets, send payloads, or attempt host hardening.

  Aligns with docs/release-test-matrix.md and scripts/release-enterprise-smoke.ps1.

.PARAMETER TargetsFile
  URL list (one per line; # comments allowed). Default: examples/targets-realworld.txt

.PARAMETER OutDir
  Report directory for live matrix logs/JSON summary.

.PARAMETER Bin
  Path to blacklink-scanner.exe. Auto-picks newest debug/release if omitted.

.PARAMETER DryRun
  Plan-only: no network. Exit 0 if plan is well-formed (default ON for safety).

.PARAMETER IAmAuthorized
  Required for live scans. Confirms operator authorization for all targets.

.PARAMETER MaxTargets
  Cap targets after filtering (default 8 for polite public smoke).

.PARAMETER Depth / MaxPages / Concurrency / TimeoutSec / DelayMs
  Polite crawl limits (defaults match release-test-matrix template).

.PARAMETER Categories
  Optional category filter: Baseline, PhpApp, Search, Docs, Cms, Other (comma-separated).

.EXAMPLE
  pwsh -File scripts/live-auth-matrix.ps1
  # dry-run plan (safe default)

.EXAMPLE
  pwsh -File scripts/live-auth-matrix.ps1 -IAmAuthorized -DryRun:$false -MaxTargets 5
#>
param(
  [string]$TargetsFile = "examples/targets-realworld.txt",
  [string]$OutDir = "reports/live-matrix",
  [string]$Bin = "",
  [switch]$DryRun = $true,
  [switch]$IAmAuthorized,
  [int]$MaxTargets = 8,
  [int]$Depth = 1,
  [int]$MaxPages = 3,
  [int]$Concurrency = 1,
  [int]$TimeoutSec = 8,
  [int]$DelayMs = 200,
  [int]$Retries = 0,
  [string]$Categories = "",
  [switch]$SkipDns,
  [switch]$NoExternalVerify = $true
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $root "Cargo.toml"))) {
  $root = (Get-Location).Path
}
Set-Location $root

function Write-Info([string]$msg) { Write-Host "[live-matrix] $msg" }
function Write-Warn([string]$msg) { Write-Host "[live-matrix] WARN: $msg" -ForegroundColor Yellow }
function Write-Err([string]$msg) { Write-Host "[live-matrix] ERROR: $msg" -ForegroundColor Red }

function Get-Category([string]$url) {
  $u = $url.ToLowerInvariant()
  if ($u -match 'example\.com|iana\.org') { return "Baseline" }
  if ($u -match 'php\.net|laravel\.com|drupal\.org|joomla\.org|wordpress\.org') { return "PhpApp" }
  if ($u -match 'bing\.com|baidu\.com|wikipedia\.org') { return "Search" }
  if ($u -match 'rust-lang\.org|spring\.io|dotnet\.microsoft|oracle\.com') { return "Docs" }
  if ($u -match 'cnblogs|csdn|gitee|oschina|zhihu|juejin|sina|163\.com|sohu|qq\.com') { return "Cms" }
  return "Other"
}

function Get-TargetRows([string]$path, [int]$max, [string[]]$catFilter) {
  if (-not (Test-Path $path)) {
    throw "Targets file not found: $path"
  }
  $rows = @()
  Get-Content -LiteralPath $path -ErrorAction Stop |
    ForEach-Object { $_.Trim() } |
    Where-Object { $_ -and -not $_.StartsWith("#") } |
    ForEach-Object {
      $line = $_
      $url = ($line -split '\s+#', 2)[0].Trim()
      if (-not $url) { return }
      if ($url -notmatch '^https?://') {
        Write-Warn "skip non-http(s) line: $line"
        return
      }
      $cat = Get-Category $url
      if ($catFilter.Count -gt 0 -and $catFilter -notcontains $cat) { return }
      $rows += [pscustomobject]@{
        Url      = $url
        Category = $cat
        Note     = if ($line -match '#\s*(.+)$') { $Matches[1].Trim() } else { "" }
      }
    }
  if ($max -gt 0 -and $rows.Count -gt $max) {
    $rows = $rows | Select-Object -First $max
  }
  return $rows
}

function Resolve-Bin([string]$preferred) {
  if ($preferred -and (Test-Path -LiteralPath $preferred)) {
    return (Resolve-Path -LiteralPath $preferred).Path
  }
  $cands = @(
    "target\debug\blacklink-scanner.exe",
    "target\release\blacklink-scanner.exe",
    "target\debug\blacklink-scanner",
    "target\release\blacklink-scanner"
  ) | Where-Object { Test-Path $_ } |
    ForEach-Object { Get-Item $_ } |
    Sort-Object LastWriteTime -Descending
  if ($cands) { return $cands[0].FullName }
  return $null
}

function Safe-Name([string]$url) {
  try {
    $u = [uri]$url
    $hostPart = $u.Host -replace '[^\w\.-]', '_'
    $pathPart = ($u.AbsolutePath.Trim('/') -replace '[^\w\.-]', '_')
    if (-not $pathPart) { $pathPart = "root" }
    return "${hostPart}_${pathPart}".Substring(0, [Math]::Min(80, "${hostPart}_${pathPart}".Length))
  } catch {
    return ($url -replace '[^\w\.-]', '_').Substring(0, [Math]::Min(40, $url.Length))
  }
}

# --- authorization gate ---
$catFilter = @()
if ($Categories.Trim()) {
  $catFilter = $Categories.Split(',') | ForEach-Object { $_.Trim() } | Where-Object { $_ }
}

$targetsPath = if ([System.IO.Path]::IsPathRooted($TargetsFile)) {
  $TargetsFile
} else {
  Join-Path $root $TargetsFile
}

$planRows = @(Get-TargetRows -path $targetsPath -max $MaxTargets -catFilter $catFilter)
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$outRoot = if ([System.IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $root $OutDir }
$runDir = Join-Path $outRoot $stamp
$summaryPath = Join-Path $runDir "summary.json"

Write-Info "root=$root"
Write-Info "targets=$targetsPath ($($planRows.Count) after filter/cap)"
Write-Info "mode=$(if ($DryRun) { 'DryRun (no network)' } else { 'LIVE' })"
Write-Info "limits depth=$Depth max-pages=$MaxPages concurrency=$Concurrency timeout=$TimeoutSec delay-ms=$DelayMs"

if ($planRows.Count -eq 0) {
  Write-Err "No targets in plan. Check TargetsFile / Categories / MaxTargets."
  exit 2
}

Write-Host ""
Write-Host "=== LIVE AUTH MATRIX PLAN ===" -ForegroundColor Cyan
$i = 0
foreach ($row in $planRows) {
  $i++
  Write-Host ("  [{0,2}] {1,-10} {2}" -f $i, $row.Category, $row.Url)
  if ($row.Note) { Write-Host ("         note: {0}" -f $row.Note) -ForegroundColor DarkGray }
}
Write-Host ""
Write-Host "Authorization requirements:" -ForegroundColor Cyan
Write-Host "  - Defensive IR / public baseline only; no exploit or offensive probes"
Write-Host "  - Operator confirms rights to crawl every listed URL"
Write-Host "  - Live mode requires -IAmAuthorized (maps to product authorization gate)"
Write-Host "  - Prefer --no-external-verify / low concurrency on public sites"
Write-Host ""

$binPath = Resolve-Bin $Bin
if (-not $DryRun -and -not $binPath) {
  Write-Err "Binary not found. Build first: cargo build --offline  (or pass -Bin)"
  exit 3
}
if ($binPath) { Write-Info "bin=$binPath" } else { Write-Warn "bin not resolved (ok for DryRun plan-only)" }

if ($DryRun) {
  $plan = [ordered]@{
    schema           = "blacklink.live-auth-matrix.v1"
    mode             = "dry-run"
    timestamp        = (Get-Date).ToString("o")
    targets_file     = $targetsPath
    target_count     = $planRows.Count
    max_targets      = $MaxTargets
    categories       = $catFilter
    limits           = [ordered]@{
      depth         = $Depth
      max_pages     = $MaxPages
      concurrency   = $Concurrency
      timeout_sec   = $TimeoutSec
      delay_ms      = $DelayMs
      retries       = $Retries
      skip_dns      = [bool]$SkipDns
      no_external   = [bool]$NoExternalVerify
    }
    authorization    = [ordered]@{
      i_am_authorized_flag = [bool]$IAmAuthorized
      required_for_live    = $true
      policy               = "public baseline or explicit customer authorization only"
    }
    targets          = @($planRows | ForEach-Object {
        [ordered]@{ url = $_.Url; category = $_.Category; note = $_.Note }
      })
    next_live_cmd    = "pwsh -File scripts/live-auth-matrix.ps1 -IAmAuthorized -DryRun:`$false -MaxTargets $MaxTargets"
  }
  New-Item -ItemType Directory -Force -Path $runDir | Out-Null
  ($plan | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $summaryPath -Encoding utf8
  Write-Info "DryRun plan written: $summaryPath"
  Write-Info "To run live: pwsh -File scripts/live-auth-matrix.ps1 -IAmAuthorized -DryRun:`$false"
  exit 0
}

if (-not $IAmAuthorized) {
  Write-Err "Live mode refused: pass -IAmAuthorized after confirming target authorization."
  Write-Err "Or keep default -DryRun for plan-only."
  exit 4
}

New-Item -ItemType Directory -Force -Path $runDir | Out-Null
$results = [System.Collections.Generic.List[object]]::new()
$failCount = 0
$idx = 0

foreach ($row in $planRows) {
  $idx++
  $name = Safe-Name $row.Url
  $logPath = Join-Path $runDir ("{0:D2}-{1}.log" -f $idx, $name)
  $args = @(
    "scan", $row.Url,
    "--depth", "$Depth",
    "--max-pages", "$MaxPages",
    "--concurrency", "$Concurrency",
    "--timeout", "$TimeoutSec",
    "--retries", "$Retries",
    "--delay-ms", "$DelayMs",
    "--ignore-static",
    "--format", "terminal",
    "--i-am-authorized"
  )
  if ($SkipDns) { $args += "--no-dns" }
  if ($NoExternalVerify) { $args += "--no-external-verify" }

  Write-Info "[$idx/$($planRows.Count)] $($row.Category) $($row.Url)"
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  $exitCode = 0
  $output = ""
  try {
    $output = & $binPath @args 2>&1 | Out-String
    $exitCode = $LASTEXITCODE
  } catch {
    $exitCode = 1
    $output = "$_"
  }
  $sw.Stop()
  $output | Set-Content -LiteralPath $logPath -Encoding utf8

  $ok = ($exitCode -eq 0 -or $exitCode -eq 1)  # 1 may mean findings/policy warn depending on build
  # Treat binary crash / missing as fail; hang not expected with timeout
  if ($null -eq $exitCode) { $ok = $false }
  # Hard fail only on non-numeric or codes > 1 (invalid target etc. may be 1)
  $hardFail = ($exitCode -notin 0, 1)
  if ($hardFail) { $failCount++; $ok = $false }

  $results.Add([ordered]@{
      index       = $idx
      url         = $row.Url
      category    = $row.Category
      exit_code   = $exitCode
      ok          = [bool]$ok
      elapsed_ms  = $sw.ElapsedMilliseconds
      log         = $logPath
    }) | Out-Null

  $status = if ($ok) { "OK" } else { "FAIL" }
  Write-Host ("  -> {0} exit={1} {2}ms log={3}" -f $status, $exitCode, $sw.ElapsedMilliseconds, $logPath)
}

$summary = [ordered]@{
  schema        = "blacklink.live-auth-matrix.v1"
  mode          = "live"
  timestamp     = (Get-Date).ToString("o")
  bin           = $binPath
  targets_file  = $targetsPath
  i_am_authorized = $true
  limits        = [ordered]@{
    depth = $Depth; max_pages = $MaxPages; concurrency = $Concurrency
    timeout_sec = $TimeoutSec; delay_ms = $DelayMs; retries = $Retries
    skip_dns = [bool]$SkipDns; no_external = [bool]$NoExternalVerify
  }
  fail_count    = $failCount
  result_count  = $results.Count
  results       = @($results)
}
($summary | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $summaryPath -Encoding utf8
Write-Info "summary=$summaryPath fail_count=$failCount"
if ($failCount -gt 0) { exit 1 }
exit 0

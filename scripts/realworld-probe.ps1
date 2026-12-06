<#
.SYNOPSIS
  Real-world HTML snapshot + offline extract probe for BlackLink Scanner (defensive).

.DESCRIPTION
  1) Downloads a curated list of public baseline pages (Track A).
  2) Runs `blacklink-scanner extract` offline on each snapshot.
  3) Optionally runs shallow live scans (Track B) with polite limits.

  Does not exploit targets. Use only on public baselines or authorized assets.
#>
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.

param(
  [string]$TargetsFile = "examples/targets-realworld.txt",
  [string]$OutDir = "reports/realworld",
  [string]$Bin = "",
  [int]$MaxTargets = 12,
  [int]$TimeoutSec = 12,
  [switch]$LiveScan,
  [int]$LiveMaxPages = 15,
  [int]$LiveConcurrency = 3,
  [int]$LiveDelayMs = 250
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
if (-not $root) { $root = (Get-Location).Path }
Set-Location $root

if (-not $Bin) {
  # Prefer newest build (debug often has latest extract peels during development).
  $cands = @("target\debug\blacklink-scanner.exe", "target\release\blacklink-scanner.exe") |
    Where-Object { Test-Path $_ } |
    ForEach-Object { Get-Item $_ } |
    Sort-Object LastWriteTime -Descending
  if ($cands) { $Bin = $cands[0].FullName }
}
if (-not $Bin -or -not (Test-Path $Bin)) {
  throw "blacklink-scanner binary not found. Build first: cargo build --offline"
}

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$snapRoot = Join-Path $OutDir "snapshots\$stamp"
$sumPath = Join-Path $OutDir "summary-$stamp.json"
New-Item -ItemType Directory -Force -Path $snapRoot | Out-Null

function Get-TargetUrls([string]$path, [int]$max) {
  Get-Content $path -ErrorAction Stop |
    ForEach-Object { $_.Trim() } |
    Where-Object { $_ -and -not $_.StartsWith("#") } |
    ForEach-Object {
      if ($_ -match '^(https?://\S+)') { $matches[1].TrimEnd() }
    } |
    Select-Object -First $max
}

function Safe-Name([string]$url) {
  $u = [uri]$url
  $hostPart = $u.Host -replace '[^\w\.-]', '_'
  $pathPart = ($u.AbsolutePath.Trim('/') -replace '[^\w\.-]', '_')
  if (-not $pathPart) { $pathPart = "index" }
  if ($pathPart.Length -gt 60) { $pathPart = $pathPart.Substring(0, 60) }
  return "$hostPart`_$pathPart"
}

$urls = @(Get-TargetUrls $TargetsFile $MaxTargets)
if ($urls.Count -eq 0) { throw "No URLs in $TargetsFile" }

$ua = "BlackLinkScanner-RealworldProbe/1.0 (+defensive-IR research; contact: local)"
$results = @()

Write-Host "=== Realworld probe: $($urls.Count) targets ==="
Write-Host "Binary: $Bin"
Write-Host "Snapshots: $snapRoot"

foreach ($url in $urls) {
  $name = Safe-Name $url
  $htmlPath = Join-Path $snapRoot "$name.html"
  $extractJson = Join-Path $snapRoot "$name.extract.json"
  $extractText = Join-Path $snapRoot "$name.extract.txt"
  $row = [ordered]@{
    url = $url
    name = $name
    fetch_ok = $false
    http_status = $null
    bytes = 0
    extract_ok = $false
    external_count = 0
    sample_externals = @()
    error = $null
  }

  Write-Host "`n--- FETCH $url ---"
  try {
    $resp = Invoke-WebRequest -Uri $url -UserAgent $ua -TimeoutSec $TimeoutSec -MaximumRedirection 5 -UseBasicParsing
    $row.http_status = [int]$resp.StatusCode
    $content = $resp.Content
    if ($null -eq $content) { $content = "" }
    if ($content -isnot [string]) { $content = [string]$content }
    [System.IO.File]::WriteAllText($htmlPath, $content, [System.Text.UTF8Encoding]::new($false))
    $row.bytes = (Get-Item $htmlPath).Length
    $row.fetch_ok = $true
    Write-Host "  saved $([math]::Round($row.bytes/1KB,1)) KB status=$($row.http_status)"
  } catch {
    $row.error = "fetch: $($_.Exception.Message)"
    Write-Host "  FETCH FAIL: $($row.error)"
    $results += [pscustomobject]$row
    Start-Sleep -Milliseconds 300
    continue
  }

  # Offline extract — same library path as scan
  try {
    $base = ([uri]$url).GetLeftPart([System.UriPartial]::Authority) + "/"
    & $Bin extract $htmlPath --base-url $base --external-only --format json 2>$null | Out-File -FilePath $extractJson -Encoding utf8
    & $Bin extract $htmlPath --base-url $base --external-only --format text 2>$null | Out-File -FilePath $extractText -Encoding utf8
    if (Test-Path $extractJson) {
      $raw = Get-Content $extractJson -Raw -ErrorAction SilentlyContinue
      $hosts = @()
      if ($raw) {
        try {
          $j = $raw | ConvertFrom-Json
          # tolerate array or object with links
          $links = @()
          if ($j -is [System.Array]) { $links = $j }
          elseif ($j.links) { $links = $j.links }
          elseif ($j.urls) { $links = $j.urls }
          elseif ($j.results) { $links = $j.results }
          foreach ($l in $links) {
            $u = $null
            if ($l.resolved_url) { $u = $l.resolved_url }
            elseif ($l.url) { $u = $l.url }
            elseif ($l -is [string]) { $u = $l }
            if ($u -and $u -match '^https?://([^/]+)') { $hosts += $matches[1].ToLowerInvariant() }
          }
        } catch {
          # fallback: parse text file URLs
        }
      }
      if ($hosts.Count -eq 0 -and (Test-Path $extractText)) {
        $hosts = Select-String -Path $extractText -Pattern 'https?://([^/\s"<>]+)' -AllMatches |
          ForEach-Object { $_.Matches } | ForEach-Object { $_.Groups[1].Value.ToLowerInvariant() }
      }
      $uniq = $hosts | Sort-Object -Unique
      $row.external_count = @($uniq).Count
      $row.sample_externals = @($uniq | Select-Object -First 12)
      $row.extract_ok = $true
      Write-Host "  extract OK external_hosts=$($row.external_count)"
      if ($row.sample_externals.Count -gt 0) {
        Write-Host ("  samples: " + ($row.sample_externals -join ", "))
      }
    } else {
      $row.error = "extract produced no json"
      Write-Host "  EXTRACT empty"
    }
  } catch {
    $row.error = "extract: $($_.Exception.Message)"
    Write-Host "  EXTRACT FAIL: $($row.error)"
  }

  $results += [pscustomobject]$row
  Start-Sleep -Milliseconds 400
}

$liveResults = @()
if ($LiveScan) {
  Write-Host "`n=== Live shallow scans (max $MaxTargets, pages<=$LiveMaxPages) ==="
  $liveDir = Join-Path $OutDir "live-$stamp"
  New-Item -ItemType Directory -Force -Path $liveDir | Out-Null
  foreach ($url in ($urls | Select-Object -First $MaxTargets)) {
    $name = Safe-Name $url
    $out = Join-Path $liveDir "$name.json"
    Write-Host "SCAN $url -> $out"
    try {
      # Enterprise RSS sample: peak WorkingSet while scan runs (debug builds higher than release).
      $argList = @(
        "scan", $url, "--profile", "quick",
        "--concurrency", "$LiveConcurrency", "--delay-ms", "$LiveDelayMs",
        "--timeout", "8", "--max-pages", "$LiveMaxPages",
        "--format", "json", "--output", $out,
        "--no-external-verify", "--no-auto-update"
      )
      $proc = Start-Process -FilePath $Bin -ArgumentList $argList -PassThru -WindowStyle Hidden
      $peakMb = 0.0
      while (-not $proc.HasExited) {
        try {
          $proc.Refresh()
          $ws = [math]::Round(($proc.WorkingSet64 / 1MB), 1)
          if ($ws -gt $peakMb) { $peakMb = $ws }
        } catch { }
        Start-Sleep -Milliseconds 200
      }
      $proc.WaitForExit() | Out-Null
      try {
        $proc.Refresh()
        $ws = [math]::Round(($proc.WorkingSet64 / 1MB), 1)
        if ($ws -gt $peakMb) { $peakMb = $ws }
      } catch { }
      $exit = $proc.ExitCode
      $liveResults += [pscustomobject]@{
        url = $url
        ok = (Test-Path $out)
        path = $out
        exit_code = $exit
        peak_working_set_mb = $peakMb
      }
      Write-Host ("  exit=$exit peak_RSS={0} MB ok={1}" -f $peakMb, (Test-Path $out))
    } catch {
      $liveResults += [pscustomobject]@{ url = $url; ok = $false; path = $null; error = $_.Exception.Message }
      Write-Host "  SCAN FAIL: $($_.Exception.Message)"
    }
    Start-Sleep -Milliseconds 500
  }
}

$summary = [ordered]@{
  stamp = $stamp
  binary = $Bin
  targets_file = $TargetsFile
  snapshot_dir = $snapRoot
  fetch_ok = @($results | Where-Object fetch_ok).Count
  fetch_fail = @($results | Where-Object { -not $_.fetch_ok }).Count
  extract_ok = @($results | Where-Object extract_ok).Count
  total_external_hosts = ($results | Measure-Object -Property external_count -Sum).Sum
  results = $results
  live = $liveResults
}
$summary | ConvertTo-Json -Depth 6 | Set-Content -Path $sumPath -Encoding utf8

Write-Host "`n=== SUMMARY ==="
Write-Host "fetch_ok=$($summary.fetch_ok) fetch_fail=$($summary.fetch_fail) extract_ok=$($summary.extract_ok)"
Write-Host "summary: $sumPath"
Write-Host "NOTE: Clean baselines should yield few blacklink findings; high external_host counts are normal for CDNs/docs."
exit 0

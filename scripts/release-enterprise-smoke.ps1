# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
param(
    [string]$Exe = "target\release\blacklink-scanner.exe",
    [switch]$SkipRealSites,
    [switch]$FullRealSites
)

$ErrorActionPreference = "Stop"
$failures = New-Object System.Collections.Generic.List[string]
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$exePath = Join-Path $root $Exe

function Add-Failure([string]$Name, [string]$Message) {
    $script:failures.Add("${Name}: ${Message}") | Out-Null
}

function Quote-CmdArg([string]$Value) {
    '"' + ($Value -replace '"', '\"') + '"'
}

function Invoke-Case {
    param(
        [string]$Name,
        [string[]]$CommandArgs,
        [int[]]$AllowedExitCodes = @(0),
        [string[]]$MustContain = @(),
        [string[]]$MustNotContain = @(),
        [int]$TimeoutSec = 120
    )

    Write-Host "== $Name =="
    $argLine = ($CommandArgs | ForEach-Object { Quote-CmdArg $_ }) -join " "
    $startInfo = New-Object System.Diagnostics.ProcessStartInfo
    $startInfo.FileName = $exePath
    $startInfo.Arguments = $argLine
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
        Add-Failure $Name "timed out after ${TimeoutSec}s"
        return
    }
    $exitCode = $process.ExitCode
    $output = $stdoutTask.Result + $stderrTask.Result
    if ($AllowedExitCodes -notcontains $exitCode) {
        Add-Failure $Name "unexpected exit code $exitCode; expected $($AllowedExitCodes -join ', ')"
    }
    foreach ($needle in $MustContain) {
        if ($output -notlike "*$needle*") {
            Add-Failure $Name "missing expected text: $needle"
        }
    }
    foreach ($needle in $MustNotContain) {
        if ($output -like "*$needle*") {
            Add-Failure $Name "unexpected text present: $needle"
        }
    }
}

function Get-LiveIpUrlCandidates {
    $candidates = @(
        "http://45.33.32.156/",
        "http://185.199.109.153/",
        "https://185.199.109.153/",
        "http://184.31.229.222/",
        "https://104.16.124.96/",
        "https://146.112.62.105/",
        "http://151.101.1.69/",
        "http://208.67.222.222/",
        "http://1.1.1.1/"
    )

    $live = New-Object System.Collections.Generic.List[string]
    foreach ($url in $candidates) {
        $oldErrorActionPreference = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $probe = & curl.exe -sS -k -I --max-time 5 --connect-timeout 3 -A "BlackLink-Smoke/1.0" $url 2>&1 | Out-String
        $ErrorActionPreference = $oldErrorActionPreference
        if ($probe -match "HTTP/") {
            $live.Add($url) | Out-Null
        }
    }
    return $live
}

if (!(Test-Path $exePath)) {
    throw "Executable not found: $exePath"
}

Invoke-Case -Name "Chinese scan help" -CommandArgs @("help", "scan") -MustContain @("blacklink-scanner scan", "--dns-timeout")
Invoke-Case -Name "English scan help" -CommandArgs @("--lang", "en", "help", "scan") -MustContain @("Scan a target URL", "DNS timeout")
Invoke-Case -Name "Batch help includes release limits" -CommandArgs @("help", "batch") -MustContain @("blacklink-scanner batch", "--max-pages", "--no-external-verify")
Invoke-Case -Name "Package status" -CommandArgs @("data", "status") -MustContain @(".bltip")

Invoke-Case `
    -Name "Malformed IPv4 target" `
    -CommandArgs @("scan", "http://1..1.1.1/", "--depth", "0", "--max-pages", "1", "--format", "terminal") `
    -AllowedExitCodes @(1) `
    -MustContain @("invalid IPv4 address")

$liveIpUrls = Get-LiveIpUrlCandidates
if ($liveIpUrls.Count -lt 3) {
    Add-Failure "Live IP URL discovery" "expected at least 3 responsive IP URL candidates, got $($liveIpUrls.Count)"
} else {
    $index = 0
    foreach ($ipUrl in $liveIpUrls | Select-Object -First 5) {
        $index += 1
        $hostPart = ([Uri]$ipUrl).Host
        Invoke-Case `
            -Name "Public IP target #$index $ipUrl" `
            -CommandArgs @("scan", $ipUrl, "--depth", "0", "--max-pages", "1", "--concurrency", "1", "--timeout", "4", "--retries", "0", "--no-dns", "--no-external-verify", "--ignore-robots", "--format", "terminal") `
            -AllowedExitCodes @(1) `
            -MustContain @($hostPart, "80%") `
            -MustNotContain @("Direct public IP link")
    }
}

Invoke-Case `
    -Name "Loopback IP target no direct-ip finding" `
    -CommandArgs @("scan", "http://127.0.0.1/", "--depth", "0", "--max-pages", "1", "--concurrency", "1", "--timeout", "2", "--retries", "0", "--no-dns", "--no-external-verify", "--ignore-robots", "--format", "terminal") `
    -AllowedExitCodes @(0) `
    -MustContain @("127.0.0.1") `
    -MustNotContain @("Direct IP URL", "1.1.1.1")

if (!$SkipRealSites) {
    $targets = if ($FullRealSites) { @(
        "https://example.com/",
        "https://www.iana.org/",
        "https://www.rust-lang.org/",
        "https://www.php.net/index.php",
        "https://bugs.php.net/bug.php?id=81719",
        "https://www.iana.org/cgi-bin/whois?q=example.com",
        "https://cn.bing.com/",
        "https://www.wikipedia.org/",
        "https://wordpress.org/news/"
    ) } else { @(
        "https://example.com/",
        "https://www.php.net/index.php",
        "https://bugs.php.net/bug.php?id=81719",
        "https://www.iana.org/cgi-bin/whois?q=example.com",
        "https://cn.bing.com/"
    ) }
    $targetFile = Join-Path $env:TEMP "blacklink-enterprise-smoke-targets.txt"
    Set-Content -Path $targetFile -Value $targets -Encoding UTF8
    Invoke-Case `
        -Name "Low-pressure real-site batch matrix" `
        -CommandArgs @("batch", $targetFile, "--depth", "1", "--max-pages", "1", "--concurrency", "1", "--timeout", "6", "--retries", "0", "--delay-ms", "100", "--no-dns", "--no-external-verify", "--ignore-static", "--format", "terminal") `
        -AllowedExitCodes @(0, 1) `
        -MustContain @("BlackLink Scanner") `
        -TimeoutSec $(if ($FullRealSites) { 420 } else { 180 })
}


# --- v2 analyst workflow smoke (offline, no network) ---
Invoke-Case -Name "v2-help-case" -CommandArgs @("help","case") -MustContain @("inventory","triage","compare")
Invoke-Case -Name "v2-help-profile" -CommandArgs @("help","profile") -MustContain @("profile-file","validate")
if (Test-Path (Join-Path $root "examples\profiles\incident-strict.toml")) {
  Invoke-Case -Name "v2-profile-validate" -CommandArgs @("profile","validate","examples\profiles\incident-strict.toml") -MustContain @("incident-strict","Base profile","incident")
}
Invoke-Case -Name "v2-case-status" -CommandArgs @("case","status") -AllowedExitCodes @(0)
Invoke-Case -Name "v2-case-inventory-missing" -CommandArgs @("case","inventory","missing-id") -AllowedExitCodes @(1) -MustContain @("未找到案件","Case not found")

# --- v3 Detection-as-Data extract-pack smoke (offline, no network) ---
Invoke-Case -Name "v3-features-extract-pack" -CommandArgs @("features") -MustContain @("extract-pack", "multi-stack-ir-peels") -TimeoutSec 30
Invoke-Case `
    -Name "v3-extract-pack-demo-seo" `
    -CommandArgs @("extract", "examples/fixtures/static/robots-meta-pack.html", "--extract-pack", "examples/extract-packs/demo-seo-sinks.json", "--external-only") `
    -MustContain @("demo-seo-sinks", "bad.example") `
    -TimeoutSec 60
Invoke-Case `
    -Name "v3-extract-pack-redirect" `
    -CommandArgs @("extract", "examples/fixtures/static/ir-js-redirect-carriers.html", "--extract-pack", "examples/extract-packs/redirect-obfuscation-sinks.json", "--external-only") `
    -MustContain @("redirect-obfuscation-sinks", "static-winloc.bad.example") `
    -TimeoutSec 60
Invoke-Case `
    -Name "v3-extract-pack-multistack-ir" `
    -CommandArgs @("extract", "examples/fixtures/static/pack-multistack-ir.html", "--extract-pack", "examples/extract-packs/multi-stack-ir-peels.json", "--external-only") `
    -MustContain @("multi-stack-ir-peels", "pack-") `
    -TimeoutSec 300



# v3 SOC scenario combined extract-pack (offline)
Invoke-Case `
  -Name "v3-extract-pack-soc-combined" `
  -CommandArgs @(
    "extract",
    "examples/fixtures/static/pack-soc-scenario-sinks.html",
    "--extract-pack", "examples/extract-packs/db-admin-sinks.json",
    "--extract-pack", "examples/extract-packs/secrets-manager-sinks.json",
    "--extract-pack", "examples/extract-packs/k8s-service-mesh-sinks.json",
    "--extract-pack", "examples/extract-packs/message-queue-sinks.json",
    "--external-only"
  ) `
  -MustContain @("bad.example") `
  -TimeoutSec 90

if ($failures.Count -gt 0) {
    Write-Host "`nFAILED:"
    foreach ($failure in $failures) {
        Write-Host " - $failure"
    }
    exit 1
}

Write-Host "`nAll enterprise smoke checks passed."

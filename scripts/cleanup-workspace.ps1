#Requires -Version 7
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
<#
.SYNOPSIS
  Enterprise workspace hygiene: remove transient agent/test artifacts from repo root.
  Does NOT touch src/, examples/, docs/, scripts/, templates/, or Cargo.* sources.
.PARAMETER AlsoTargets
  Also remove isolated cargo target-* dirs (keeps target-t74 by default).
.PARAMETER KeepTargetT74
  Keep target-t74 offline build dir when -AlsoTargets is set (default: true).
.PARAMETER DryRun
  List what would be deleted without deleting.
.PARAMETER IncludeDefaultTarget
  Also remove ./target (default cargo dir). Dangerous if a build is running.
#>
param(
  [switch]$AlsoTargets,
  [switch]$DryRun,
  [switch]$IncludeDefaultTarget,
  [bool]$KeepTargetT74 = $true
)

$ErrorActionPreference = "Stop"

function Resolve-RepoRoot {
  $candidates = @()
  if ($PSScriptRoot) { $candidates += (Split-Path -Parent $PSScriptRoot) }
  $candidates += (Get-Location).Path
  foreach ($c in $candidates | Select-Object -Unique) {
    if (Test-Path (Join-Path $c "Cargo.toml")) { return (Resolve-Path $c).Path }
  }
  throw "Cannot locate repo root (Cargo.toml missing)"
}

$root = Resolve-RepoRoot
Set-Location $root
Write-Host "Workspace: $root"

$keepExact = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
@(
  "AGENTS.md","ARCHITECTURE.md","README.md","Cargo.toml","Cargo.lock",
  "build.bat","build.sh",".gitignore",".editorconfig",".gitattributes",
  "LICENSE","LICENSE.md","SECURITY.md","CONTRIBUTING.md"
) | ForEach-Object { [void]$keepExact.Add($_) }

$noisePatterns = @(
  '^\.',
  '^_p\d',
  '\.log$',
  '\.pid$',
  '\.job$',
  '\.err$',
  '\.out$',
  '_err\.txt$',
  '_out\.txt$',
  '_pid\.txt$',
  '_exit\.txt$',
  '\.err\.log$',
  '\.out\.log$'
)

$removed = New-Object System.Collections.Generic.List[string]
$bytes = [int64]0

function Test-IsNoiseFile([string]$name) {
  if ($keepExact.Contains($name)) { return $false }
  if ($name -in @(".gitignore",".editorconfig",".gitattributes")) { return $false }
  foreach ($pat in $noisePatterns) {
    if ($name -match $pat) { return $true }
  }
  return $false
}

Get-ChildItem -LiteralPath $root -File -Force | ForEach-Object {
  if (Test-IsNoiseFile $_.Name) {
    $bytes += $_.Length
    $removed.Add($_.FullName)
    if (-not $DryRun) { Remove-Item -LiteralPath $_.FullName -Force }
  }
}

if ($AlsoTargets) {
  Get-ChildItem -LiteralPath $root -Directory -Force -Filter "target-*" | ForEach-Object {
    if ($KeepTargetT74 -and $_.Name -eq "target-t74") {
      Write-Host "keep: $($_.Name)"
      return
    }
    $removed.Add($_.FullName + [IO.Path]::DirectorySeparatorChar)
    if (-not $DryRun) {
      Write-Host "removing $($_.Name) ..."
      Remove-Item -LiteralPath $_.FullName -Recurse -Force -ErrorAction Continue
    }
  }
  if ($IncludeDefaultTarget -and (Test-Path (Join-Path $root "target"))) {
    $removed.Add((Join-Path $root "target") + [IO.Path]::DirectorySeparatorChar)
    if (-not $DryRun) {
      Write-Host "removing target/ ..."
      Remove-Item -LiteralPath (Join-Path $root "target") -Recurse -Force -ErrorAction Continue
    }
  }
}

$mb = [math]::Round($bytes / 1MB, 2)
Write-Host ("{0} {1} path(s); tracked file bytes ~{2} MB (dir sizes excluded)" -f ($(if ($DryRun) {"Would remove"} else {"Removed"}), $removed.Count, $mb))
exit 0

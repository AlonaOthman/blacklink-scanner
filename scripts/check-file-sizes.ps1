# Non-blocking source size gate (REDESIGN-v2 Phase 2).
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
# Exit 0 always; prints warnings for hotspots > threshold.
param(
  [int]$WarnLines = 800,
  [int]$HotLines = 1000
)
$root = Split-Path -Parent $PSScriptRoot
$files = Get-ChildItem -Path (Join-Path $root 'src') -Recurse -Filter *.rs
$warn = @()
$hot = @()
foreach ($f in $files) {
  $n = (Get-Content -LiteralPath $f.FullName | Measure-Object -Line).Lines
  if ($n -ge $HotLines) { $hot += [pscustomobject]@{Lines=$n; Path=$f.FullName.Substring($root.Length+1)} }
  elseif ($n -ge $WarnLines) { $warn += [pscustomobject]@{Lines=$n; Path=$f.FullName.Substring($root.Length+1)} }
}
Write-Host "BlackLink file-size gate (warn>=$WarnLines, hot>=$HotLines)"
if ($hot.Count) {
  Write-Host "HOT (>${HotLines} lines):" -ForegroundColor Yellow
  $hot | Sort-Object Lines -Descending | Format-Table -AutoSize | Out-String | Write-Host
}
if ($warn.Count) {
  Write-Host "WARN (>${WarnLines} lines):" -ForegroundColor DarkYellow
  $warn | Sort-Object Lines -Descending | Format-Table -AutoSize | Out-String | Write-Host
}
if (-not $hot -and -not $warn) { Write-Host "OK: no files over $WarnLines lines" -ForegroundColor Green }
Write-Host "Gate is non-blocking (exit 0). Escalate to blocking after further splits."
exit 0

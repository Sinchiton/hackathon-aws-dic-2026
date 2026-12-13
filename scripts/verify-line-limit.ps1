# Falla si algún archivo versionado supera el tope: 300 líneas código, 400 docs.
# Uso: powershell -NoProfile -File scripts\verify-line-limit.ps1 [-Root .]
param([string]$Root = '.')
$code = '.rs', '.ts', '.tsx', '.js', '.jsx', '.css', '.yaml', '.yml', '.toml', '.ps1', '.py'
$docs = '.md'
$skip = 'Cargo.lock', 'pnpm-lock.yaml', 'package-lock.json'
Push-Location $Root
$files = git ls-files 2>$null | Where-Object { $_ -notmatch '^(aws-emulator-main|agent-kit)/' }
$bad = @()
foreach ($f in $files) {
    if (-not (Test-Path $f)) { continue }
    $name = Split-Path $f -Leaf
    if ($skip -contains $name) { continue }
    $ext = [IO.Path]::GetExtension($f).ToLower()
    $max = if ($code -contains $ext) { 300 } elseif ($docs -eq $ext) { 400 } else { continue }
    $n = (Get-Content $f | Measure-Object -Line).Lines
    if ($n -gt $max) { $bad += ('{0}: {1} lineas (max {2})' -f $f, $n, $max) }
}
Pop-Location
if ($bad.Count) { $bad; Write-Output ('FAIL: {0} archivo(s) sobre el tope' -f $bad.Count); exit 1 }
Write-Output ('OK: {0} archivos revisados, ninguno sobre el tope' -f $files.Count)

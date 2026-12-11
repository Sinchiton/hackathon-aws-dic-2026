# Lanza UN minion Codex desacoplado del shell que lo invoca (sobrevive al reap del harness).
# Uso:
#   powershell -NoProfile -File scripts\launch-minion.ps1 -Repo . -Slot r001-auth -Worktree ..\worktrees\r001-auth
# Requiere: brief en <Repo>\.codex\orchestration\briefs\<Slot>.md, ya COMMITEADO en develop
# y visible en el worktree. El brief es UTF-8 y se pasa por stdin desde archivo (no por
# pipeline: PowerShell 5.1 corrompe el encoding).
param(
    [Parameter(Mandatory = $true)][string]$Slot,
    [Parameter(Mandatory = $true)][string]$Worktree,
    [string]$Repo = (Get-Location).Path,
    [string]$Model = 'gpt-5.6-luna',
    [ValidateSet('low', 'medium', 'high')][string]$Effort = 'medium'
)

$Repo = (Resolve-Path $Repo).Path
$Worktree = (Resolve-Path $Worktree).Path
$brief = Join-Path $Repo ".codex\orchestration\briefs\$Slot.md"
$logs = Join-Path $Repo '.codex\orchestration\logs'
if (-not (Test-Path $brief)) { Write-Output "ERROR brief no existe: $brief"; exit 1 }
if (-not (Test-Path $Worktree)) { Write-Output "ERROR worktree no existe: $Worktree"; exit 1 }
New-Item -ItemType Directory -Force $logs | Out-Null

# codex.exe real, no el wrapper .cmd/.ps1 (los wrappers dejan hijos atados al shell).
$codexRoot = (npm root -g).Trim()
$codexExe = Join-Path $codexRoot '@openai\codex\node_modules\@openai\codex-win32-x64\vendor\x86_64-pc-windows-msvc\bin\codex.exe'
if (-not (Test-Path $codexExe)) { Write-Output "ERROR codex.exe no encontrado: $codexExe"; exit 1 }

# Un solo minion por worktree: dos sesiones en el mismo worktree se pisan.
$running = Get-CimInstance Win32_Process -Filter "Name='codex.exe'" |
    Where-Object { $_.CommandLine -like "*$Worktree*" }
if ($running) { Write-Output "ERROR ya hay un codex.exe en $Worktree (PID $($running.ProcessId))"; exit 1 }

$promptArg = '"Read and follow the UTF-8 brief at ' + $brief + '."'
$p = Start-Process -FilePath $codexExe -WorkingDirectory $Worktree -WindowStyle Hidden `
    -ArgumentList @('exec', '-C', $Worktree, '-m', $Model, '--approve-for-me',
        '-c', "model_reasoning_effort=$Effort",
        '-o', (Join-Path $logs "$Slot.out.md"), $promptArg) `
    -RedirectStandardInput $brief `
    -RedirectStandardOutput (Join-Path $logs "$Slot.log") `
    -RedirectStandardError (Join-Path $logs "$Slot.err.log") -PassThru

Write-Output ("LAUNCHED {0} PID {1} model={2} effort={3}" -f $Slot, $p.Id, $Model, $Effort)
Write-Output 'SIGUIENTE: en OTRA llamada verificar que sigue vivo (Get-CimInstance Win32_Process) y armar el Monitor.'

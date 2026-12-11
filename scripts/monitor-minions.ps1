# Monitor de minions Codex en paralelo. Una linea de stdout = un evento.
# Uso: powershell -NoProfile -File scripts\monitor-minions.ps1 -Prefix r001 -Repo . -Worktrees ..\worktrees
# Emite: START (una vez), DONE/CRASHED por slot al terminar, STALL si el log no avanza
# (con CPU viva es normal: codex exec escribe el log al final) y ALL DONE (el script sale).
# CRASHED = proceso muerto con 0 archivos y sin out.md: reap del shell, fallo de arranque
# o cupo agotado (leer el final de <slot>.err.log antes de relanzar).
param(
    [Parameter(Mandatory = $true)][string]$Prefix,
    [int]$PollSeconds = 20,
    [int]$StallMinutes = 25,
    [string]$Repo = (Get-Location).Path,
    [string]$Worktrees = (Join-Path (Split-Path (Get-Location).Path -Parent) 'worktrees')
)

$Repo = (Resolve-Path $Repo).Path
$slots = @(Get-ChildItem $Worktrees -Directory -Filter "$Prefix-*" -ErrorAction SilentlyContinue |
    ForEach-Object { $_.Name })
if ($slots.Count -eq 0) { Write-Output "ERROR no hay worktrees $Prefix-* en $Worktrees"; exit 1 }

$finished = @{}
$stalled = @{}
Write-Output ("START {0} slots: {1}" -f $slots.Count, ($slots -join ', '))

function Get-AliveSlots {
    $alive = @{}
    Get-CimInstance Win32_Process -Filter "Name='codex.exe'" | ForEach-Object {
        $m = [regex]::Match($_.CommandLine, [regex]::Escape($Prefix) + '-[A-Za-z0-9-]+')
        if ($m.Success) { $alive[$m.Value] = $_.ProcessId }
    }
    return $alive
}

while ($true) {
    $alive = Get-AliveSlots
    foreach ($slot in $slots) {
        if ($finished.ContainsKey($slot)) { continue }
        $wt = Join-Path $Worktrees $slot
        $log = Join-Path $Repo ".codex\orchestration\logs\$slot.log"
        if ($alive.ContainsKey($slot)) {
            if (Test-Path $log) {
                $age = (New-TimeSpan -Start (Get-Item $log).LastWriteTime -End (Get-Date)).TotalMinutes
                if ($age -gt $StallMinutes -and -not $stalled.ContainsKey($slot)) {
                    $stalled[$slot] = $true
                    Write-Output ("STALL {0}: log sin cambios hace {1:N0} min (PID {2})" -f $slot, $age, $alive[$slot])
                }
            }
            continue
        }
        $finished[$slot] = $true
        $changes = @(git -C $wt status --short 2>$null).Count
        $out = Join-Path $Repo ".codex\orchestration\logs\$slot.out.md"
        $outSize = if (Test-Path $out) { (Get-Item $out).Length } else { 0 }
        $err = Join-Path $Repo ".codex\orchestration\logs\$slot.err.log"
        $errSize = if (Test-Path $err) { (Get-Item $err).Length } else { 0 }
        if ($changes -eq 0 -and $outSize -eq 0) {
            Write-Output ("CRASHED {0}: 0 archivos y sin out.md (err.log {1} bytes). Leer el final de err.log: reap, arranque o cupo" -f $slot, $errSize)
        } else {
            Write-Output ("DONE {0}: {1} archivos en working tree, out.md {2} bytes" -f $slot, $changes, $outSize)
        }
    }
    if ($finished.Count -eq $slots.Count) { Write-Output "ALL DONE $Prefix"; exit 0 }
    Start-Sleep -Seconds $PollSeconds
}

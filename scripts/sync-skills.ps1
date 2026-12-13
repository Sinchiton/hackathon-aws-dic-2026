<#
.SYNOPSIS
  Genera, desde las skills base + el overlay personal, el formato que lee otra herramienta de IA.
.DESCRIPTION
  Fuentes (la local pisa a la base por nombre): .claude/skills, .codex/skills, .local/skills.
  Salidas SIEMPRE en rutas ignoradas por git (ver .gitignore); no toca la base. Sin red.
  -Target cursor  -> .cursor/rules/<skill>.mdc
  -Target gemini  -> GEMINI.md
  -Target copilot -> .github/copilot-instructions.md
  -Target agents  -> .skills-build/AGENTS.local.md (AGENTS.md + skills, para herramientas que lean AGENTS)
#>
[CmdletBinding(SupportsShouldProcess)]
param(
  [Parameter(Mandatory)][ValidateSet('cursor','gemini','copilot','agents')][string]$Target,
  [string]$Repo
)
$ErrorActionPreference = 'Stop'
if (-not $Repo) { $Repo = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path) }

$script:Overridden = @()
function Get-Skills {
  $skills = [ordered]@{}
  foreach ($dir in '.claude\skills', '.codex\skills', '.local\skills') {
    $root = Join-Path $Repo $dir
    if (-not (Test-Path $root)) { continue }
    foreach ($d in Get-ChildItem $root -Directory) {
      $file = Join-Path $d.FullName 'SKILL.md'
      if (-not (Test-Path $file)) { continue }
      $raw = (Get-Content $file -Raw -Encoding UTF8) -replace "`r`n", "`n"
      $desc = ''
      $body = $raw
      if ($raw -match '(?s)^---\n(.*?)\n---\n(.*)$') {
        $body = $Matches[2]
        if ($Matches[1] -match '(?m)^description:\s*(.+)$') { $desc = $Matches[1].Trim() }
      }
      if ($skills.Contains($d.Name) -and $dir -eq '.local\skills') { $script:Overridden += $d.Name }
      $skills[$d.Name] = [pscustomobject]@{ Name = $d.Name; Description = $desc; Body = $body.Trim(); Origin = $dir }
    }
  }
  $skills.Values
}

function Assert-Ignored([string]$rel) {
  & git -C $Repo check-ignore -q -- $rel
  if ($LASTEXITCODE -ne 0) { throw "Salida '$rel' no está ignorada por git; se aborta para no ensuciar la base." }
}

function Write-Out([string]$rel, [string]$text) {
  Assert-Ignored $rel
  $path = Join-Path $Repo $rel
  if ($PSCmdlet.ShouldProcess($rel, 'escribir')) {
    New-Item -ItemType Directory -Force (Split-Path $path) | Out-Null
    [IO.File]::WriteAllText($path, $text, (New-Object Text.UTF8Encoding($false)))
  }
  Write-Host "generado: $rel"
}

$skills = @(Get-Skills)
$agents = (Get-Content (Join-Path $Repo 'AGENTS.md') -Raw -Encoding UTF8)
$joined = ($skills | ForEach-Object { "## Skill: $($_.Name)`n_$($_.Description)_`n`n$($_.Body)" }) -join "`n`n---`n`n"

switch ($Target) {
  'cursor' {
    foreach ($s in $skills) {
      $desc = $s.Description -replace '"', "'"
      Write-Out ".cursor/rules/$($s.Name).mdc" "---`ndescription: `"$desc`"`nalwaysApply: false`n---`n`n$($s.Body)`n"
    }
  }
  'gemini' { Write-Out 'GEMINI.md' "$agents`n`n---`n`n$joined`n" }
  'copilot' { Write-Out '.github/copilot-instructions.md' "$agents`n`n---`n`n$joined`n" }
  'agents' { Write-Out '.skills-build/AGENTS.local.md' "$agents`n`n---`n`n$joined`n" }
}
$over = if ($script:Overridden) { $script:Overridden -join ', ' } else { 'ninguna' }
Write-Host "OK: $($skills.Count) skills ($Target). Locales que pisan la base: $over"

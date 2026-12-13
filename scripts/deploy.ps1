# Deploy único a AWS real (H4). Corre SOLO tras: sam validate OK, gates verdes, aws-cost-guard.
# Uso: powershell -NoProfile -File scripts\deploy.ps1 -StackName vitalgraph -Region us-east-1 [-BedrockModelId <id>] [-Yes]
# Nunca imprime ni guarda credenciales: usa el perfil/SSO ya configurado en la máquina.
param(
    [string]$StackName = 'vitalgraph',
    [Parameter(Mandatory = $true)][string]$Region,
    [string]$BedrockModelId = '',
    [string]$ModelJson = 'artifacts\model.json',
    [string]$CasesDir = 'data\cases',
    [switch]$Yes,
    [switch]$DryRun # solo gates, validate y build; NO crea nada en AWS ni pide credenciales
)
$ErrorActionPreference = 'Stop'
function Step($m) { Write-Host "`n== $m" -ForegroundColor Cyan }
function Need($cmd) { if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) { throw "Falta '$cmd' en PATH (ver docs/audit/DEPLOY_CHECKLIST.md)" } }
# cargo-lambda necesita zig; el paquete pip 'ziglang' lo instala fuera del PATH.
$zig = python -c "import ziglang,os;print(os.path.dirname(ziglang.__file__))" 2>$null
if ($zig -and (Test-Path $zig)) { $env:Path += ";$zig" }
foreach ($c in 'aws', 'sam', 'cargo-lambda', 'pnpm', 'zig') { Need $c }
if ($DryRun) { Write-Host 'DRY RUN: no se tocará AWS.' -ForegroundColor Yellow }

if (-not $DryRun) {
Step 'Identidad AWS (confirmá que es la cuenta de la hackathon)'
aws sts get-caller-identity --region $Region
}
if (-not $Yes -and -not $DryRun) {
    $a = Read-Host 'Esto CREA recursos en AWS real. ¿Continuar? (escribí "si")'
    if ($a -ne 'si') { throw 'Cancelado por el usuario.' }
}
Step 'Gates locales'
powershell -NoProfile -File scripts\verify-line-limit.ps1
cargo test --workspace --locked
Push-Location web; pnpm install --frozen-lockfile; pnpm typecheck; pnpm test; Pop-Location

Step 'sam validate + build'
sam validate --lint --template-file infra\template.yaml --region $Region
sam build --template-file infra\template.yaml
if ($DryRun) { Write-Host 'DRY RUN completo: gates, validate y build OK. Nada se desplegó.' -ForegroundColor Green; return }
Step 'sam deploy'
sam deploy --stack-name $StackName --region $Region --resolve-s3 --capabilities CAPABILITY_IAM `
    --no-confirm-changeset --no-fail-on-empty-changeset `
    --parameter-overrides "BedrockModelId=$BedrockModelId" --tags project=hackathonaws

function Out($k) { aws cloudformation describe-stacks --stack-name $StackName --region $Region --query "Stacks[0].Outputs[?OutputKey=='$k'].OutputValue" --output text }
$api = Out 'ApiUrl'; $web = Out 'WebUrl'; $bucket = Out 'DataBucketName'; $webBucket = Out 'WebBucketName'; $dist = Out 'DistributionId'

Step 'Subir artefacto y casos reservados al bucket privado'
if (Test-Path $ModelJson) { aws s3 cp $ModelJson "s3://$bucket/model/model.json" --region $Region } else { Write-Warning "No existe $ModelJson" }
if (Test-Path $CasesDir) { aws s3 sync $CasesDir "s3://$bucket/cases/" --region $Region --delete }

Step 'Build y publicación del front'
Push-Location web
Remove-Item Env:VITE_API_BASE_URL -ErrorAction SilentlyContinue # mismo origen: el front llama a /api
pnpm build
aws s3 sync dist "s3://$webBucket/" --region $Region --delete
Pop-Location
aws cloudfront create-invalidation --distribution-id $dist --paths '/*' | Out-Null

Step 'Smoke test'
curl.exe -sS "$web/api/health"
curl.exe -sI "$web" | Select-String -Pattern 'HTTP/|strict-transport|x-frame|content-security'
curl.exe -sI "http://$($web -replace '^https://','')" | Select-String -Pattern 'HTTP/|location' # debe redirigir a https
curl.exe -sS "$web/api/cases/case-regular" | Select-Object -First 1 | ForEach-Object { $_.Substring(0, [Math]::Min(200, $_.Length)) }
curl.exe -s -o NUL -w "caso inexistente: %{http_code} (esperado 404)`n" "$web/api/cases/case-unknown"
curl.exe -s -o NUL -w "POST a la API: %{http_code} (esperado 403/405)`n" -X POST "$web/api/cases/case-regular"
Write-Host "`nWEB: $web`nAPI: $api" -ForegroundColor Green
Write-Host 'Registrá URL, commit y fecha en docs/audit/DEPLOYS.md y recorré el flujo en el navegador.'

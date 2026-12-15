# Despliegue único después de validar el candidato y aplicar aws-cost-guard.
# Reutilización: -TemplateFile <candidata con CodeUri al bootstrap> -WebDist <dist validado>.
# Actualiza un stack existente con r007 ya promovido.
param(
    [Parameter(Mandatory = $true)][ValidateNotNullOrEmpty()][string]$Profile,
    [Parameter(Mandatory = $true)][ValidateNotNullOrEmpty()][string]$Region,
    [Parameter(Mandatory = $true)][ValidatePattern('^\d{12}$')][string]$ExpectedAccountId,
    [string]$StackName = 'vitalgraph',
    [string]$TemplateFile,
    [string]$WebDist,
    [string]$BedrockModelId = '',
    [string]$ChatSigningSecretId = '',
    [string]$CasesDir = 'data\cases',
    [switch]$Yes,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'

function Invoke-Checked {
    param([string]$Command, [string[]]$Arguments)
    & $Command @Arguments
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        throw "$Command $($Arguments[0]) falló (código $code)."
    }
}

function Assert-Bootstrap {
    param([string]$Path)
    $stream = [IO.File]::OpenRead($Path)
    try {
        $header = New-Object byte[] 20
        if ($stream.Read($header, 0, $header.Length) -ne $header.Length -or
            [BitConverter]::ToUInt32($header, 0) -ne 0x464C457F -or
            $header[4] -ne 2 -or $header[5] -ne 1 -or [BitConverter]::ToUInt16($header, 18) -ne 183) {
            throw "El bootstrap no es ELF64 AArch64: $Path"
        }
    } finally { $stream.Dispose() }
}

function Assert-HttpStatus {
    param([string]$Uri, [string[]]$Expected, [string]$Method = 'GET', [string[]]$Request = @())
    $status = Invoke-Checked 'curl.exe' (@('-sS', '--connect-timeout', '10', '--max-time', '30',
        '-o', 'NUL', '-w', '%{http_code}', '-X', $Method, $Uri) + $Request)
    if ($status -notin $Expected) { throw "$Method $Uri devolvió HTTP $status. Esperado: $($Expected -join '/')." }
    Write-Host "$Method $Uri -> $status"
}

function Invoke-JsonSmoke {
    param([string]$Uri, [hashtable]$Body, [string]$ExpectedErrorStatus)
    $path = Join-Path ([IO.Path]::GetTempPath()) ("vitalgraph-smoke-{0}.json" -f [guid]::NewGuid())
    try {
        [IO.File]::WriteAllText($path, ($Body | ConvertTo-Json -Compress), [Text.UTF8Encoding]::new($false))
        $request = @('-H', 'Content-Type: application/json', '--data-binary', "@$path")
        if ($ExpectedErrorStatus) {
            Assert-HttpStatus $Uri $ExpectedErrorStatus -Method POST -Request $request
        } else {
            Invoke-Checked 'curl.exe' (@('-sSf', '--connect-timeout', '10', '--max-time', '30', $Uri) + $request) |
                Out-String | ConvertFrom-Json
        }
    } finally {
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
    }
}

$repo = Split-Path -Parent $PSScriptRoot
$sourceTemplate = Join-Path $repo 'infra\template.yaml'
$awsContext = @('--profile', $Profile, '--region', $Region)
$r007 = [ordered]@{
    ArtifactKey = 'model/sagemaker/vitalgraph-fa-r007-20261214-183643/model.json'
    ArtifactSha256 = '5a084f95325f2d9c034e971bceb63e132e53db43a020ece8bee47490a8ca4b35'
    TrainingJobArn = 'arn:aws:sagemaker:us-east-2:146164799994:training-job/vitalgraph-fa-r007-20261214-183643'
}
$reuseLambda = [bool]$TemplateFile
$reuseWeb = [bool]$WebDist
$chatEnabled = [bool]$BedrockModelId
if ($chatEnabled -ne [bool]$ChatSigningSecretId) {
    throw 'Para habilitar chat, indicá el modelo regional y el ID del secreto de firma.'
}

# Resolver las rutas proporcionadas desde el directorio del usuario antes de entrar al repo.
if ($reuseLambda) { $TemplateFile = (Resolve-Path -LiteralPath $TemplateFile).Path }
if ($reuseWeb) { $WebDist = (Resolve-Path -LiteralPath $WebDist).Path }

Push-Location $repo
try {
    $casePath = (Resolve-Path -LiteralPath $CasesDir).Path
    if (-not (Test-Path -LiteralPath $casePath -PathType Container)) { throw 'Directorio de casos inválido.' }
    foreach ($caseId in 'case-regular', 'case-irregular', 'case-noisy', 'case-af-clean-1', 'case-af-clean-2',
        'case-af-false-negative', 'case-noisy-demo', 'case-normal-1', 'case-normal-2', 'case-other-1') {
        if (-not (Test-Path -LiteralPath (Join-Path $casePath "$caseId.json") -PathType Leaf)) {
            throw "Falta el caso reservado $caseId."
        }
    }

    # Para reutilizar un binario, la candidata debe diferir de la plantilla del worktree solo en CodeUri.
    if ($reuseLambda) {
        $sourceText = [IO.File]::ReadAllText($sourceTemplate) -replace '\r\n', ([string][char]10)
        $candidateText = [IO.File]::ReadAllText($TemplateFile) -replace '\r\n', ([string][char]10)
        $uriPattern = [regex]'(?m)^      CodeUri: (?<path>[^\n]+)$'
        $codeUri = $uriPattern.Match($candidateText)
        if ($uriPattern.Matches($candidateText).Count -ne 1 -or
            $uriPattern.Replace($candidateText, '      CodeUri: ../', 1) -cne $sourceText) {
            throw 'La plantilla candidata no coincide con infra/template.yaml de este worktree.'
        }
        $codePath = $codeUri.Groups['path'].Value.Trim().Trim("'").Trim('"')
        if (-not [IO.Path]::IsPathRooted($codePath)) {
            $codePath = Join-Path (Split-Path -Parent $TemplateFile) $codePath
        }
        Assert-Bootstrap (Join-Path $codePath 'bootstrap')
    } else {
        $TemplateFile = $sourceTemplate
    }

    Write-Host "Validando SAM: $TemplateFile"
    Invoke-Checked 'sam' (@('validate', '--lint', '--template-file', $TemplateFile) + $awsContext)
    Invoke-Checked 'powershell.exe' @('-NoProfile', '-File', (Join-Path $repo 'scripts\verify-line-limit.ps1'))

    if (-not $reuseLambda) {
        Invoke-Checked 'cargo' @('test', '--workspace', '--locked')
        $buildDir = Join-Path ([IO.Path]::GetTempPath()) ("vitalgraph-sam-{0}" -f [guid]::NewGuid())
        Invoke-Checked 'sam' (@('build', '--template-file', $sourceTemplate, '--build-dir', $buildDir) + $awsContext)
        $TemplateFile = Join-Path $buildDir 'template.yaml'
        if (-not (Test-Path -LiteralPath $TemplateFile -PathType Leaf)) { throw 'SAM no generó la plantilla de build.' }
        Assert-Bootstrap (Join-Path $buildDir 'ApiFunction\bootstrap')
    }

    if (-not $reuseWeb) {
        Push-Location (Join-Path $repo 'web')
        $previousApiBase = $env:VITE_API_BASE_URL
        try {
            $env:VITE_API_BASE_URL = $null # la web publicada usa /api en el mismo origen
            Invoke-Checked 'pnpm' @('install', '--frozen-lockfile')
            Invoke-Checked 'pnpm' @('typecheck')
            Invoke-Checked 'pnpm' @('test')
            Invoke-Checked 'pnpm' @('build')
            $WebDist = Join-Path (Get-Location).Path 'dist'
        } finally {
            $env:VITE_API_BASE_URL = $previousApiBase
            Pop-Location
        }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $WebDist 'index.html') -PathType Leaf)) {
        throw "El frontend compilado no contiene index.html: $WebDist"
    }

    if ($DryRun) {
        Write-Host "DRY RUN OK. Plantilla candidata: $TemplateFile"
        return
    }

    $identity = Invoke-Checked 'aws' (@('sts', 'get-caller-identity', '--output', 'json') + $awsContext) |
        Out-String | ConvertFrom-Json
    if ($identity.Account -cne $ExpectedAccountId -or
        $identity.Arn -notmatch "^arn:[^:]+:(iam|sts)::${ExpectedAccountId}:" -or
        $identity.Arn -match ':root$') {
        throw 'El perfil no corresponde a una identidad de trabajo de la cuenta esperada.'
    }

    $stack = (Invoke-Checked 'aws' (@('cloudformation', 'describe-stacks', '--stack-name', $StackName,
            '--output', 'json') + $awsContext) | Out-String | ConvertFrom-Json).Stacks[0]
    foreach ($name in $r007.Keys) {
        $parameter = $stack.Parameters | Where-Object { $_.ParameterKey -ceq $name }
        if ($parameter.ParameterValue -cne $r007[$name]) { throw "El stack no conserva el parámetro r007 $name." }
    }
    $modelBucket = ($stack.Outputs | Where-Object { $_.OutputKey -ceq 'DataBucketName' }).OutputValue
    if (-not $modelBucket) { throw 'El stack no publicó el bucket de datos del modelo r007.' }
    $verifiedModel = [IO.Path]::GetTempFileName()
    try {
        Invoke-Checked 'aws' (@('s3api', 'get-object', '--bucket', $modelBucket, '--key', $r007.ArtifactKey,
            '--expected-bucket-owner', $ExpectedAccountId, $verifiedModel) + $awsContext) | Out-Null
        $actualSha = (Get-FileHash -LiteralPath $verifiedModel -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actualSha -cne $r007.ArtifactSha256) { throw 'El SHA-256 del modelo promovido r007 no coincide.' }
    } finally { Remove-Item -LiteralPath $verifiedModel }

    Write-Host "Cuenta verificada. Perfil: $Profile | Región: $Region | Plantilla: $TemplateFile"
    if (-not $Yes -and (Read-Host 'Esto crea recursos en AWS. Escribí "si" para continuar') -cne 'si') {
        throw 'Cancelado por el usuario.'
    }

    $deployArgs = @('deploy', '--template-file', $TemplateFile, '--stack-name', $StackName,
        '--resolve-s3', '--capabilities', 'CAPABILITY_IAM', '--no-confirm-changeset',
        '--no-fail-on-empty-changeset', '--tags', 'project=hackathonaws')
    # Omitir el parámetro conservaría el valor previo al revertir el chat.
    $deployArgs += @('--parameter-overrides',
        "BedrockModelId='$BedrockModelId'", "ChatSigningSecretId='$ChatSigningSecretId'")
    foreach ($name in $r007.Keys) { $deployArgs += "$name=$($r007[$name])" }
    Invoke-Checked 'sam' ($deployArgs + $awsContext)

    $outputs = Invoke-Checked 'aws' (@('cloudformation', 'describe-stacks', '--stack-name', $StackName,
            '--query', 'Stacks[0].Outputs', '--output', 'json') + $awsContext) | Out-String | ConvertFrom-Json
    $values = @{}
    foreach ($output in $outputs) { $values[$output.OutputKey] = $output.OutputValue }
    foreach ($key in 'ApiUrl', 'WebUrl', 'DataBucketName', 'WebBucketName', 'DistributionId') {
        if (-not $values[$key]) { throw "El stack no devolvió $key." }
    }

    $web = $values.WebUrl
    $api = $values.ApiUrl
    $bucket = $values.DataBucketName
    $webBucket = $values.WebBucketName
    $dist = $values.DistributionId
    if ($bucket -cne $modelBucket) { throw 'El bucket de datos cambió durante la actualización.' }
    $health = Invoke-Checked 'curl.exe' @('-sSf', '--max-time', '30', "$api/health") | Out-String | ConvertFrom-Json
    if ($health.status -ne 'ok' -or $health.capabilities.upload -ne 'catalog' -or
        $health.capabilities.chat -ne $chatEnabled -or $health.model_provenance.provider -cne 'amazon_sagemaker' -or
        $health.model_provenance.training_job_arn -cne $r007.TrainingJobArn -or
        $health.model_provenance.artifact_sha256 -cne $r007.ArtifactSha256) {
        throw 'Capacidades o procedencia r007 inesperadas en /api/health.'
    }
    Invoke-Checked 'aws' (@('s3', 'sync', $casePath, "s3://$bucket/cases/", '--delete') + $awsContext)
    Invoke-Checked 'aws' (@('s3', 'sync', $WebDist, "s3://$webBucket/", '--delete') + $awsContext)
    Invoke-Checked 'aws' (@('cloudfront', 'create-invalidation', '--distribution-id', $dist, '--paths', '/*') + $awsContext) | Out-Null

    $headers = Invoke-Checked 'curl.exe' @('-sSf', '--head', '--connect-timeout', '10', '--max-time', '30', $web)
    if (-not ($headers -match '^HTTP/\S+\s+200\b')) { throw 'La web no respondió HTTP 200.' }
    foreach ($name in 'strict-transport-security', 'x-frame-options', 'content-security-policy') {
        if (-not ($headers -match "^${name}:")) { throw "Falta la cabecera $name en CloudFront." }
    }
    Assert-HttpStatus ($web -replace '^https://', 'http://') @('301', '302', '307', '308')
    if ($chatEnabled) {
        # La prueba de Converse de la etapa C se ejecuta aparte una sola vez.
        Write-Host "WEB: $web | API: $api"
        return
    }
    Assert-HttpStatus "$api/cases/case-regular" '200'
    Assert-HttpStatus "$api/cases/case-unknown" '404'
    Assert-HttpStatus "$api/cases/case-regular" @('404', '405') -Method POST
    Assert-HttpStatus "$api/analyze" @('404', '405')

    $samples = Join-Path $repo 'web\public\samples'
    $hea = [IO.File]::ReadAllText((Join-Path $samples 'A07042.hea'), [Text.Encoding]::UTF8)
    $mat = [IO.File]::ReadAllBytes((Join-Path $samples 'A07042.mat'))
    $body = @{ hea = $hea; mat_b64 = [Convert]::ToBase64String($mat) }
    $result = Invoke-JsonSmoke "$api/analyze" $body
    if ($result.case_id -notlike 'upload-*') { throw 'El par de catálogo no produjo un análisis.' }
    $mat[$mat.Length - 1] = $mat[$mat.Length - 1] -bxor 255
    $body.mat_b64 = [Convert]::ToBase64String($mat)
    Invoke-JsonSmoke "$api/analyze" $body '422'

    Invoke-JsonSmoke "$api/chat" @{ analysis_token = ''; question = '¿Qué no puede concluir el sistema?' } '503'
    Write-Host "WEB: $web | API: $api"
} finally { Pop-Location }

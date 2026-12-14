# Retira el stack y sus dos buckets exclusivos después del anuncio de ganadores (17-dic).
param([string]$StackName = 'vitalgraph', [Parameter(Mandatory = $true)][string]$Region)
$ErrorActionPreference = 'Stop'

function Invoke-Aws {
    param([string[]]$Arguments)
    $result = & aws @Arguments --region $Region --output json --no-cli-pager
    if ($LASTEXITCODE -ne 0) {
        throw "AWS CLI falló en $($Arguments[0]) $($Arguments[1]) (código $LASTEXITCODE)."
    }
    if ($result) { $result | Out-String | ConvertFrom-Json }
}

function Clear-ProjectBucket {
    param([string]$Bucket)
    $bucketArgs = @('--bucket', $Bucket, '--expected-bucket-owner', $account)

    $payloadPath = Join-Path ([IO.Path]::GetTempPath()) ("vitalgraph-delete-{0}.json" -f [guid]::NewGuid())
    $utf8 = [Text.UTF8Encoding]::new($false)
    $previousUploads = $null
    $previousBatch = $null
    try {
        # Abortar cargas incompletas antes de borrar los objetos que ya se publicaron.
        do {
            $uploads = Invoke-Aws (@('s3api', 'list-multipart-uploads', '--no-paginate', '--max-uploads', '1000') + $bucketArgs)
            if ($uploads.Uploads) {
                $pending = ConvertTo-Json -InputObject $uploads.Uploads -Depth 5 -Compress
                if ($pending -ceq $previousUploads) { throw "Las cargas incompletas de $Bucket no se están retirando." }
                foreach ($upload in $uploads.Uploads) {
                    $request = @{ Key = $upload.Key; UploadId = $upload.UploadId } | ConvertTo-Json -Compress
                    [IO.File]::WriteAllText($payloadPath, $request, $utf8)
                    $null = Invoke-Aws (@('s3api', 'abort-multipart-upload', '--cli-input-json', "file://$payloadPath") + $bucketArgs)
                }
                $previousUploads = $pending
            }
        } while ($uploads.Uploads)

        $versioning = Invoke-Aws (@('s3api', 'get-bucket-versioning') + $bucketArgs)
        while ($true) {
            # Volver a leer la primera página tras borrarla, sin reutilizar marcadores borrados.
            $objects = @(
                if ($versioning.Status -in 'Enabled', 'Suspended') {
                    $page = Invoke-Aws (@('s3api', 'list-object-versions', '--no-paginate', '--max-keys', '1000') + $bucketArgs)
                    foreach ($item in ($page.Versions + $page.DeleteMarkers)) {
                        if ($null -ne $item) { @{ Key = $item.Key; VersionId = $item.VersionId } }
                    }
                } else {
                    $page = Invoke-Aws (@('s3api', 'list-objects-v2', '--no-paginate', '--max-keys', '1000') + $bucketArgs)
                    foreach ($item in $page.Contents) { @{ Key = $item.Key } }
                }
            )
            if ($objects.Count -eq 0) { break }
            $batch = @{ Objects = $objects; Quiet = $true } | ConvertTo-Json -Depth 4 -Compress
            if ($batch -ceq $previousBatch) { throw "El vaciado de $Bucket no progresa." }
            [IO.File]::WriteAllText($payloadPath, $batch, $utf8)
            $result = Invoke-Aws (@('s3api', 'delete-objects', '--delete', "file://$payloadPath") + $bucketArgs)
            if ($result.Errors) {
                $codes = $result.Errors.Code | Sort-Object -Unique
                throw "S3 rechazó parte del lote en $Bucket ($($codes -join ', '))."
            }
            $previousBatch = $batch
        }
    } finally {
        if (Test-Path -LiteralPath $payloadPath) { Remove-Item -LiteralPath $payloadPath }
    }
}

$account = (Invoke-Aws @('sts', 'get-caller-identity')).Account
$stacks = Invoke-Aws @('cloudformation', 'describe-stacks', '--stack-name', $StackName)
$stack = $stacks.Stacks | Select-Object -First 1
if ($account -notmatch '^\d{12}$' -or $stack.StackId -notlike "arn:*:cloudformation:${Region}:${account}:stack/$StackName/*" -or
    -not ($stack.Tags | Where-Object { $_.Key -ceq 'project' -and $_.Value -ceq 'hackathonaws' })) {
    throw 'El stack no pertenece al proyecto VitalGraph en la cuenta y región activas.'
}
if ($stack.StackStatus -like '*_IN_PROGRESS') {
    throw "El stack $StackName todavía tiene una operación en curso."
}

$buckets = @(
    foreach ($logicalId in 'DataBucket', 'WebBucket') {
        $resource = (Invoke-Aws @('cloudformation', 'describe-stack-resource', '--stack-name', $stack.StackId,
                '--logical-resource-id', $logicalId)).StackResourceDetail
        if ($resource.ResourceStatus -eq 'DELETE_COMPLETE') { continue }
        if ($resource.StackId -ne $stack.StackId -or $resource.LogicalResourceId -ne $logicalId -or
            $resource.ResourceType -ne 'AWS::S3::Bucket' -or -not $resource.PhysicalResourceId) {
            throw "CloudFormation no identificó un bucket exclusivo para $logicalId."
        }
        $null = Invoke-Aws @('s3api', 'head-bucket', '--bucket', $resource.PhysicalResourceId, '--expected-bucket-owner', $account)
        $resource.PhysicalResourceId
    }
)

Write-Host "Stack: $StackName | cuenta: $account | región: $Region"
Write-Host "Buckets exclusivos a vaciar: $($buckets -join ', ')"
if ((Read-Host "Escribí '$StackName' para confirmar el borrado permanente") -cne $StackName) { throw 'Cancelado.' }

$previousFileEncoding = $env:AWS_CLI_FILE_ENCODING
$env:AWS_CLI_FILE_ENCODING = 'UTF-8'
try {
    foreach ($bucket in $buckets) { Clear-ProjectBucket $bucket }
} finally {
    $env:AWS_CLI_FILE_ENCODING = $previousFileEncoding
}
# Borrar solo el stack indicado. El bucket de empaquetado de SAM puede ser compartido.
$null = Invoke-Aws @('cloudformation', 'delete-stack', '--stack-name', $stack.StackId)
$null = Invoke-Aws @('cloudformation', 'wait', 'stack-delete-complete', '--stack-name', $stack.StackId)
Write-Host "Stack $StackName eliminado. Revisá los artefactos de SAM y los recursos de entrenamiento por separado."

# Lanza UN training job de SageMaker con el algoritmo integrado XGBoost (sin Docker) sobre features.csv real.
# Es la evidencia de uso de SageMaker (G0/G2). El artefacto desplegado sigue siendo el model.json del pipeline Rust,
# salvo que se use un contenedor propio (sagemaker-rust-training, opción A). Usa ml.m5.xlarge (cuota por defecto 0:
# pedirla antes). Sin endpoint permanente. Costo estimado: minutos de ml.m5.xlarge (revisar aws-cost-guard).
param(
    [Parameter(Mandatory = $true)][string]$Region,
    [Parameter(Mandatory = $true)][string]$RoleArn,
    [Parameter(Mandatory = $true)][string]$ArtifactsBucket,
    [string]$Image = '',
    [string]$FeaturesCsv = 'artifacts\features.csv',
    [string]$JobName = ("vitalgraph-xgb-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))
)
$ErrorActionPreference = 'Stop'
if (-not (Test-Path $FeaturesCsv)) { throw "No existe $FeaturesCsv (corré vitalgraph-ingest extract y train)." }
# XGBoost integrado exige CSV sin cabecera con la etiqueta en la 1.ª columna: group_id se descarta.
$tmp = Join-Path $env:TEMP "$JobName-train.csv"
Import-Csv $FeaturesCsv | ForEach-Object {
    $p = $_.PSObject.Properties | Where-Object { $_.Name -ne 'group_id' -and $_.Name -ne 'label' } | ForEach-Object { $_.Value }
    "$($_.label)," + ($p -join ',')
} | Set-Content -Encoding ascii $tmp
aws s3 cp $tmp "s3://$ArtifactsBucket/sagemaker/$JobName/train/train.csv" --region $Region
# SIN VERIFICAR: cuenta y tag del contenedor XGBoost integrado salen de memoria; confirmalos en la doc de
# SageMaker (Built-in algorithms > XGBoost > registry paths) para tu región antes de correr, o pasalos por -Image.
$image = if ($Image) { $Image } else { "683313688378.dkr.ecr.$Region.amazonaws.com/sagemaker-xgboost:1.7-1" }
$spec = @{
    TrainingJobName = $JobName; RoleArn = $RoleArn; AlgorithmSpecification = @{ TrainingImage = $image; TrainingInputMode = 'File' }
    HyperParameters = @{ objective = 'binary:logistic'; num_round = '100'; max_depth = '3' }
    InputDataConfig = @(@{ ChannelName = 'train'; ContentType = 'text/csv'; DataSource = @{ S3DataSource = @{ S3DataType = 'S3Prefix'; S3Uri = "s3://$ArtifactsBucket/sagemaker/$JobName/train/"; S3DataDistributionType = 'FullyReplicated' } } })
    OutputDataConfig = @{ S3OutputPath = "s3://$ArtifactsBucket/sagemaker/$JobName/output/" }
    ResourceConfig = @{ InstanceType = 'ml.m5.xlarge'; InstanceCount = 1; VolumeSizeInGB = 5 }
    StoppingCondition = @{ MaxRuntimeInSeconds = 900 }; Tags = @(@{ Key = 'project'; Value = 'hackathonaws' })
} | ConvertTo-Json -Depth 8
$specFile = Join-Path $env:TEMP "$JobName.json"; Set-Content -Encoding ascii $specFile $spec
aws sagemaker create-training-job --cli-input-json "file://$specFile" --region $Region
Write-Host "Job $JobName lanzado. Seguimiento: aws sagemaker describe-training-job --training-job-name $JobName --region $Region"
Write-Host 'Anotá ARN, estado final y costo en docs/audit/COSTS.md.'

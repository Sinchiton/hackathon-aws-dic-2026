# Retira todo lo creado por deploy.ps1 (aws-cost-guard: después del anuncio de ganadores, 17-dic).
param([string]$StackName = 'vitalgraph', [Parameter(Mandatory = $true)][string]$Region)
$ErrorActionPreference = 'Stop'
$a = Read-Host "Borra el stack $StackName y vacía sus buckets en $Region. ¿Seguro? (escribí 'si')"
if ($a -ne 'si') { throw 'Cancelado.' }
foreach ($k in 'DataBucketName', 'WebBucketName') {
    $b = aws cloudformation describe-stacks --stack-name $StackName --region $Region --query "Stacks[0].Outputs[?OutputKey=='$k'].OutputValue" --output text
    if ($b) { aws s3 rm "s3://$b" --recursive --region $Region }
}
sam delete --stack-name $StackName --region $Region --no-prompts
Write-Host 'Revisá en la consola: jobs de SageMaker, ECR, log groups y budget.'

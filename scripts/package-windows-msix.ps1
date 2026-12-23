[CmdletBinding()]
param(
    [string]$TauriExecutable = "src-tauri/target/release/vaultix.exe",
    [Parameter(Mandatory = $true)]
    [string]$CertificatePath,
    [Parameter(Mandatory = $true)]
    [securestring]$CertificatePassword,
    [switch]$Install
)

$ErrorActionPreference = "Stop"
$repositoryRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repositoryRoot

try {
    $tauriPath = (Resolve-Path $TauriExecutable).Path
    $pfxPath = (Resolve-Path $CertificatePath).Path
    $providerProject = Join-Path $repositoryRoot "windows-widget-provider/Vaultix.WidgetProvider.csproj"
    $manifestTemplatePath = Join-Path $repositoryRoot "windows-widget-provider/Package.appxmanifest.template"
    $outputDirectory = Join-Path $repositoryRoot "artifacts/windows-msix"
    $stageDirectory = Join-Path $outputDirectory "staging"
    $providerOutput = Join-Path $outputDirectory "provider-publish"
    $assetSource = Join-Path $repositoryRoot "src-tauri/icons/128x128.png"

    if (-not (Test-Path $providerProject)) {
        throw "Не найден проект Windows Widget Provider: $providerProject"
    }
    if (-not (Test-Path $assetSource)) {
        throw "Не найдена иконка приложения: $assetSource"
    }

    # Publisher в MSIX обязан совпадать с Subject сертификата подписи.
    $pfxData = Get-PfxData -FilePath $pfxPath -Password $CertificatePassword
    $publisher = $pfxData.EndEntityCertificates[0].Subject
    $certificate = Import-PfxCertificate -FilePath $pfxPath -CertStoreLocation "Cert:\CurrentUser\My" -Password $CertificatePassword

    if (-not $certificate) {
        throw "Не удалось импортировать сертификат MSIX в хранилище CurrentUser\My."
    }

    New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null
    Remove-Item -Path $stageDirectory, $providerOutput -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Path $stageDirectory -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $stageDirectory "Widgets") -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $stageDirectory "Assets") -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $stageDirectory "Public") -Force | Out-Null

    # Явно задаём x64: Windows App SDK self-contained deployment не принимает AnyCPU.
    dotnet publish $providerProject --configuration Release --runtime win-x64 --self-contained true -p:Platform=x64 -p:WindowsAppSDKSelfContained=true --output $providerOutput
    if ($LASTEXITCODE -ne 0) {
        throw "Сборка Windows Widget Provider завершилась с кодом $LASTEXITCODE."
    }

    Copy-Item -Path (Join-Path $providerOutput "*") -Destination (Join-Path $stageDirectory "Widgets") -Recurse -Force
    Copy-Item -Path $tauriPath -Destination (Join-Path $stageDirectory "Vaultix.exe") -Force
    Copy-Item -Path $assetSource -Destination (Join-Path $stageDirectory "Assets/StoreLogo.png") -Force
    Copy-Item -Path $assetSource -Destination (Join-Path $stageDirectory "Assets/WidgetPreview.png") -Force
    Set-Content -Path (Join-Path $stageDirectory "Public/README.txt") -Value "Vaultix Windows Widgets provider package data." -Encoding utf8

    $manifest = Get-Content -Path $manifestTemplatePath -Raw
    $escapedPublisher = [System.Security.SecurityElement]::Escape($publisher)
    $manifest = $manifest.Replace("__PUBLISHER__", $escapedPublisher)
    $manifestPath = Join-Path $stageDirectory "AppxManifest.xml"
    Set-Content -Path $manifestPath -Value $manifest -Encoding utf8

    # Проверяем XML до передачи манифеста MakeAppx.
    $xmlDocument = [System.Xml.XmlDocument]::new()
    $xmlDocument.Load($manifestPath)
    if (-not $xmlDocument.SelectSingleNode("//*[local-name()='AppExtension' and @Name='com.microsoft.windows.widgets']")) {
        throw "В MSIX manifest отсутствует регистрация Windows Widgets."
    }

    $programFilesX86 = [Environment]::GetFolderPath("ProgramFilesX86")
    $windowsKits = Join-Path $programFilesX86 "Windows Kits/10/bin"
    $makeAppx = Get-ChildItem -Path $windowsKits -Filter "makeappx.exe" -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Directory.Name -eq "x64" } | Sort-Object FullName | Select-Object -Last 1
    if (-not $makeAppx) {
        throw "Не найден makeappx.exe. Установите Windows 10/11 SDK."
    }

    $signTool = Join-Path $makeAppx.DirectoryName "signtool.exe"
    if (-not (Test-Path $signTool)) {
        throw "Не найден signtool.exe рядом с makeappx.exe."
    }

    $packagePath = Join-Path $outputDirectory "Vaultix_x64.msix"
    Remove-Item -Path $packagePath -Force -ErrorAction SilentlyContinue

    & $makeAppx.FullName pack /d $stageDirectory /p $packagePath /o
    if ($LASTEXITCODE -ne 0) {
        throw "MakeAppx завершился с кодом $LASTEXITCODE."
    }

    # Подписываем по thumbprint из пользовательского хранилища, не передавая пароль PFX в аргументах процесса.
    & $signTool sign /fd SHA256 /sha1 $certificate.Thumbprint /s My $packagePath
    if ($LASTEXITCODE -ne 0) {
        throw "SignTool завершился с кодом $LASTEXITCODE."
    }

    if ($Install) {
        Add-AppxPackage -Path $packagePath
    }

    Write-Host "MSIX создан: $packagePath"
    Write-Host "Publisher: $publisher"
    Write-Host "COM CLSID: 9F3D4F10-7A32-4C2E-9B6A-3A7D9E8C1F42"
}
finally {
    Pop-Location
}

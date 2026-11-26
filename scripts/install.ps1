#Requires -Version 7.0
[CmdletBinding()]
param(
    [switch]$CliOnly,
    [switch]$AppOnly
)

$ErrorActionPreference = 'Stop'
$Repo = 'HamidRezaAshkiyan/ashkan-hub'

Write-Host "==> Fetching latest release metadata for $Repo..." -ForegroundColor Cyan
$Headers = @{ 'User-Agent' = 'ashkan-hub-installer' }
$Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers $Headers
Write-Host "==> Latest version: $($Release.tag_name)" -ForegroundColor Green

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("ashkan-hub-" + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    if (-not $AppOnly) {
        $CliAsset = $Release.assets | Where-Object { $_.name -match '(?i)ashkan-hub-cli.*windows.*x64\.zip$' } | Select-Object -First 1
        if ($CliAsset) {
            $ZipPath = Join-Path $TempDir $CliAsset.name
            Write-Host "==> Downloading CLI ($($CliAsset.name))..." -ForegroundColor Cyan
            Invoke-WebRequest -Uri $CliAsset.browser_download_url -OutFile $ZipPath -Headers $Headers

            $BinDir = Join-Path $HOME '.ashkan-hub\bin'
            New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
            Expand-Archive -Path $ZipPath -DestinationPath $BinDir -Force

            $UserPath = [Environment]::GetEnvironmentVariable('Path', 'User')
            if ($UserPath -notlike "*$BinDir*") {
                [Environment]::SetEnvironmentVariable('Path', "$UserPath;$BinDir", 'User')
                $env:Path = "$env:Path;$BinDir"
                Write-Host "✓ Added $BinDir to User PATH" -ForegroundColor Green
            }
            Write-Host "✓ Installed CLI to $BinDir\ashkan-hub.exe" -ForegroundColor Green
        } else {
            Write-Warning "No Windows CLI zip asset found in $($Release.tag_name)."
        }
    }

    if (-not $CliOnly) {
        $SetupAsset = $Release.assets | Where-Object { $_.name -match '(?i)Ashkan.Hub.*x64-setup\.exe$' } | Select-Object -First 1
        if ($SetupAsset) {
            $SetupPath = Join-Path $TempDir $SetupAsset.name
            Write-Host "==> Downloading Desktop Installer ($($SetupAsset.name))..." -ForegroundColor Cyan
            Invoke-WebRequest -Uri $SetupAsset.browser_download_url -OutFile $SetupPath -Headers $Headers
            Write-Host "==> Launching Ashkan Hub installer..." -ForegroundColor Cyan
            Start-Process -FilePath $SetupPath -Wait
            Write-Host "✓ Desktop App installation complete" -ForegroundColor Green
        } else {
            Write-Warning "No Windows Desktop installer found in $($Release.tag_name)."
        }
    }
}
finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host "==> Done! Run 'ashkan-hub list' or launch Ashkan Hub from Start Menu." -ForegroundColor Cyan

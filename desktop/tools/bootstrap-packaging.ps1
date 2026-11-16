$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$cache=Join-Path $root 'target/.tauri'
$archive=Join-Path $root 'spikes/bin/nsis-3.13.zip'
$nsis=Join-Path $cache 'NSIS'
$archiveHash='ba63dffc4410ee89193e1cb5a41989991bd77c61068da17e3156d136b7b0b3d8'
if(!(Test-Path -LiteralPath $archive)){Invoke-WebRequest -Uri 'https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip' -OutFile $archive}
if((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne $archiveHash){throw 'Official NSIS archive checksum mismatch'}
if(!(Test-Path -LiteralPath $nsis)){
    New-Item -ItemType Directory -Path $cache -Force | Out-Null
    $extracted=[IO.Path]::GetFullPath((Join-Path $cache 'nsis-3.13'))
    $cachePath=[IO.Path]::GetFullPath($cache)+[IO.Path]::DirectorySeparatorChar
    if(!$extracted.StartsWith($cachePath,[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid packaging cache path'}
    if(Test-Path -LiteralPath $extracted){throw 'Partial NSIS extraction exists; inspect it before retrying'}
    Expand-Archive -LiteralPath $archive -DestinationPath $cache
    Rename-Item -LiteralPath $extracted -NewName 'NSIS'
}
if((Get-FileHash -LiteralPath (Join-Path $nsis 'NSIS.exe') -Algorithm SHA1).Hash -ne '6D45D4E8CCF18FE1FDAC9164058F356102A2ECF2'){throw 'NSIS executable differs from the bundler version'}
$plugin=Join-Path $nsis 'Plugins/x86-unicode/additional/nsis_tauri_utils.dll'
New-Item -ItemType Directory -Path (Split-Path $plugin) -Force | Out-Null
if(!(Test-Path -LiteralPath $plugin)){Invoke-WebRequest -Uri 'https://github.com/tauri-apps/nsis-tauri-utils/releases/download/nsis_tauri_utils-v0.5.3/nsis_tauri_utils.dll' -OutFile $plugin}
if((Get-FileHash -LiteralPath $plugin -Algorithm SHA256).Hash.ToLowerInvariant() -ne '5ba143b5db4a87d32d6e7802e033330aae56cbceabe0d1e3ba41948385ad4709'){throw 'Official NSIS plugin checksum mismatch'}
Write-Output 'Official packaging tools verified inside desktop/target/.tauri'

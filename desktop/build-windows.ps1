param([Parameter(Mandatory=$true)][string]$TauriCli)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'tools/Tooling.ps1')
$tools=Get-QuietDlpTools
if(!(Test-Path -LiteralPath $TauriCli -PathType Leaf)){throw 'Tauri CLI entry point not found'}
$oldPath=$env:Path
$oldOffline=$env:CARGO_NET_OFFLINE
try {
    $env:Path="$($tools.Toolchain)/bin;$($tools.GccDirectory);$(Split-Path $tools.Cargo);$env:Path"
    $env:CARGO_NET_OFFLINE='true'
    Push-Location $PSScriptRoot
    $config=Get-Content app/src-tauri/tauri.conf.json -Raw | ConvertFrom-Json
    $metadata=(& $tools.Cargo metadata --offline --locked --no-deps --format-version 1 | ConvertFrom-Json)
    if($LASTEXITCODE){throw 'Workspace metadata failed'}
    $product=$metadata.packages | Where-Object name -eq 'quietdlp-desktop'
    if($product.version -ne $config.version){throw 'Desktop package and installer versions differ'}
    & tools/prepare-engines.ps1
    & $tools.Node tools/windows-notices.mjs $tools.Cargo
    if($LASTEXITCODE){throw 'Windows dependency notices failed'}
    & tools/check.ps1 -Shell
    Push-Location app
    try {& $tools.Node $TauriCli build --no-sign --bundles nsis; if($LASTEXITCODE){throw 'Installer build failed'}} finally {Pop-Location}
    $installer=Join-Path $PSScriptRoot "target/release/bundle/nsis/QuietDLP_$($config.version)_x64-setup.exe"
    if(!(Test-Path -LiteralPath $installer)){throw 'Expected installer was not produced'}
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $record=[ordered]@{version=$config.version;tag="desktop-v$($config.version)";architecture='x64';installer=(Split-Path -Leaf $installer);sha256=(Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant();bytes=(Get-Item -LiteralPath $installer).Length;unsignedTestBuild=$true;acceptanceComplete=$false;published=$false}
    $record | ConvertTo-Json | Set-Content -LiteralPath dist/build.json -Encoding utf8
    $record | ConvertTo-Json
} finally {Pop-Location; $env:Path=$oldPath; $env:CARGO_NET_OFFLINE=$oldOffline}

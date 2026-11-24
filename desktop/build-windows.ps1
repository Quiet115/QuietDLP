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
    $sourceRevision=(& git rev-parse HEAD).Trim()
    if($LASTEXITCODE -or $sourceRevision -notmatch '^[a-f0-9]{40,64}$'){throw 'Cannot identify the source revision'}
    $sourceStatus=@(& git status --porcelain --untracked-files=all -- .)
    if($LASTEXITCODE){throw 'Cannot inspect source changes'}
    $sourceDirty=$sourceStatus.Count -gt 0
    $rustVersion=(& (Join-Path $tools.Toolchain 'bin/rustc.exe') --version).Trim()
    if($LASTEXITCODE){throw 'Cannot identify the Rust toolchain'}
    $config=Get-Content app/src-tauri/tauri.conf.json -Raw | ConvertFrom-Json
    $metadata=(& $tools.Cargo metadata --offline --locked --no-deps --format-version 1 | ConvertFrom-Json)
    if($LASTEXITCODE){throw 'Workspace metadata failed'}
    $product=$metadata.packages | Where-Object name -eq 'quietdlp-desktop'
    if($product.version -ne $config.version){throw 'Desktop package and installer versions differ'}
    & tools/prepare-engines.ps1
    & tools/verify-gallery-signature.ps1
    & $tools.Node tools/windows-notices.mjs $tools.Cargo
    if($LASTEXITCODE){throw 'Windows dependency notices failed'}
    & tools/check.ps1 -Shell
    Push-Location app
    try {
        & $tools.Node $TauriCli build --no-sign --bundles nsis
        if($LASTEXITCODE){throw 'Installer build failed'}
        # Keep the official renderer and binary patching. Its resource-directory
        # HashSets have unstable order, so rebundle the current rendered script
        # with only those independent commands sorted. No tool/vendor edits.
        & $tools.Node (Join-Path $PSScriptRoot 'tools/stable-nsis.mjs')
        if($LASTEXITCODE){throw 'Deterministic installer template failed'}
        & $tools.Node $TauriCli bundle --no-sign --bundles nsis --config (Join-Path $PSScriptRoot 'dist/nsis-stable.json')
        if($LASTEXITCODE){throw 'Deterministic installer bundle failed'}
    } finally {Pop-Location}
    $installer=Join-Path $PSScriptRoot "target/release/bundle/nsis/QuietDLP_$($config.version)_x64-setup.exe"
    if(!(Test-Path -LiteralPath $installer)){throw 'Expected installer was not produced'}
    $finalRevision=(& git rev-parse HEAD).Trim()
    if($LASTEXITCODE -or $finalRevision -ne $sourceRevision){throw 'Source revision changed during the build; artifact has no final record'}
    $finalStatus=@(& git status --porcelain --untracked-files=all -- .)
    if($LASTEXITCODE){throw 'Cannot inspect source changes after the build'}
    $sourceDirty=$sourceDirty -or $finalStatus.Count -gt 0
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $record=[ordered]@{version=$config.version;tag="desktop-v$($config.version)";architecture='x64';target='x86_64-pc-windows-gnu';sourceRevision=$sourceRevision;sourceDirty=$sourceDirty;rustVersion=$rustVersion;nsisTemplateSha256=(Get-FileHash -LiteralPath 'dist/installer-stable.nsi' -Algorithm SHA256).Hash.ToLowerInvariant();installer=(Split-Path -Leaf $installer);sha256=(Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant();bytes=(Get-Item -LiteralPath $installer).Length;unsignedTestBuild=$true;acceptanceComplete=$false;published=$false}
    $record | ConvertTo-Json | Set-Content -LiteralPath dist/build.json -Encoding utf8
    $record | ConvertTo-Json
} finally {Pop-Location; $env:Path=$oldPath; $env:CARGO_NET_OFFLINE=$oldOffline}

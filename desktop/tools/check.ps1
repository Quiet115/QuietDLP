param([switch]$Shell)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'Tooling.ps1')
$tools=Get-QuietDlpTools
$oldPath=$env:Path
try {
    $env:Path="$($tools.Toolchain)/bin;$($tools.GccDirectory);$(Split-Path $tools.Cargo);$env:Path"
    Push-Location (Split-Path -Parent $PSScriptRoot)
    if(!$tools.Rustfmt -or !$tools.Clippy){throw 'Missing GNU quality tools; see tools/bootstrap-quality.ps1'}
    foreach($file in (Get-ChildItem core,app/src-tauri/src -Recurse -Filter '*.rs' -File) + (Get-Item app/src-tauri/build.rs)){
        & $tools.Rustfmt --edition 2024 --check $file.FullName
        if($LASTEXITCODE){throw "Formatting check failed: $($file.Name)"}
    }
    & $tools.Clippy clippy --offline --locked --all-targets -- -D warnings
    if($LASTEXITCODE){throw 'Clippy failed'}
    & $tools.Cargo test --offline --locked
    if($LASTEXITCODE){throw 'Rust tests failed'}
    if(Test-Path app/ui/tests){
        foreach($test in (Get-ChildItem app/ui/tests -Filter '*.test.mjs')){
            & $tools.Node --test $test.FullName
            if($LASTEXITCODE){throw 'UI tests failed'}
        }
    }
    if($Shell){
        & $tools.Cargo build --offline --locked --release -p quietdlp-desktop
        if($LASTEXITCODE){throw 'Native shell build failed'}
    }
} finally { Pop-Location; $env:Path=$oldPath }

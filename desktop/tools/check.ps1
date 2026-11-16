param([switch]$Shell)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'Tooling.ps1')
$tools=Get-QuietDlpTools
$oldPath=$env:Path
try {
    $env:Path="$($tools.GccDirectory);$(Split-Path $tools.Cargo);$env:Path"
    Push-Location (Split-Path -Parent $PSScriptRoot)
    & $tools.Cargo fmt --all --check
    if($LASTEXITCODE){throw 'Formatting check failed'}
    & $tools.Cargo clippy --offline --locked --all-targets -- -D warnings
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

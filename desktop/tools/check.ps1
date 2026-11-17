param([switch]$Shell)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'Tooling.ps1')
$tools=Get-QuietDlpTools
$oldPath=$env:Path
try {
    $env:Path="$($tools.Toolchain)/bin;$($tools.GccDirectory);$(Split-Path $tools.Cargo);$env:Path"
    Push-Location (Split-Path -Parent $PSScriptRoot)
    if(!$tools.Rustfmt -or !$tools.Clippy){throw 'Missing GNU quality tools; see tools/bootstrap-quality.ps1'}
    foreach($file in (Get-ChildItem core,app/src-tauri -Recurse -Filter '*.rs' -File)){
        & $tools.Rustfmt --edition 2024 --check $file.FullName
        if($LASTEXITCODE){throw "Formatting check failed: $($file.Name)"}
    }
    & $tools.Clippy clippy --offline --locked --all-targets -- -D warnings
    if($LASTEXITCODE){throw 'Clippy failed'}
    & $tools.Cargo test --offline --locked
    if($LASTEXITCODE){throw 'Rust tests failed'}
    foreach($source in (Get-ChildItem app/ui/js -Recurse -Filter '*.js' -File)){
        & $tools.Node --check $source.FullName
        if($LASTEXITCODE){throw "JavaScript syntax check failed: $($source.Name)"}
    }
    foreach($testDirectory in @('app/tests/ui','tools/tests')){
      if(Test-Path $testDirectory){
        foreach($test in (Get-ChildItem $testDirectory -Filter '*.test.mjs')){
            & $tools.Node --test $test.FullName
            if($LASTEXITCODE){throw 'UI tests failed'}
        }
      }
    }
    if($Shell){
        & $tools.Cargo test --offline --locked -p quietdlp-desktop --bin quietdlp-desktop
        if($LASTEXITCODE){throw 'Native shell policy tests failed'}
        & $tools.Clippy clippy --offline --locked -p quietdlp-desktop --all-targets -- -D warnings
        if($LASTEXITCODE){throw 'Native shell Clippy failed'}
        & $tools.Cargo build --offline --locked --release -p quietdlp-desktop
        if($LASTEXITCODE){throw 'Native shell build failed'}
        & $tools.Node tools/inspect-exe.mjs target/release/quietdlp-desktop.exe
        if($LASTEXITCODE){throw 'Native executable resource check failed'}
    }
} finally { Pop-Location; $env:Path=$oldPath }

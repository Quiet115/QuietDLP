function Get-QuietDlpTools {
    $cargo=(Get-Command cargo.exe -ErrorAction SilentlyContinue).Source
    if(!$cargo){$cargo=Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe'}
    if(!(Test-Path -LiteralPath $cargo)){throw 'Rust toolchain not found'}
    $gcc=(Get-Command gcc.exe -ErrorAction SilentlyContinue).Source
    if(!$gcc){
        $packages=Join-Path $env:USERPROFILE 'AppData/Local/Microsoft/WinGet/Packages'
        $gcc=Get-ChildItem -LiteralPath $packages -Directory -Filter 'BrechtSanders.WinLibs*' |
            ForEach-Object {Join-Path $_.FullName 'mingw64/bin/gcc.exe'} | Where-Object {Test-Path -LiteralPath $_} | Select-Object -First 1
    }
    if(!$gcc){throw 'Windows GNU compiler not found'}
    [pscustomobject]@{Cargo=$cargo;GccDirectory=(Split-Path -Parent $gcc);Node=(Get-Command node.exe).Source}
}

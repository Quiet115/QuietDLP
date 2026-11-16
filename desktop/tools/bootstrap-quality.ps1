# Explicit developer setup; extracts official matching components inside the ignored project folder.
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$manifest=Join-Path $env:USERPROFILE '.rustup/toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/multirust-channel-manifest.toml'
$text=[IO.File]::ReadAllText($manifest)
$destination=Join-Path $root 'spikes/rust-tools'
New-Item -ItemType Directory -Path $destination -Force | Out-Null
foreach($component in @('clippy','rustfmt')){
    $section=[regex]::Match($text,'(?ms)^\[pkg\.'+$component+'-preview\.target\.x86_64-pc-windows-gnu\](.*?)(?=^\[)').Groups[1].Value
    $url=[regex]::Match($section,'(?m)^xz_url = "([^"]+)"').Groups[1].Value
    $hash=[regex]::Match($section,'(?m)^xz_hash = "([^"]+)"').Groups[1].Value
    if($url -notlike 'https://static.rust-lang.org/dist/*' -or $hash -notmatch '^[0-9a-f]{64}$'){throw 'Invalid matching component metadata'}
    $archive=Join-Path $destination "$component.tar.xz"
    Invoke-WebRequest $url -OutFile $archive
    if((Get-FileHash -LiteralPath $archive).Hash -ine $hash){throw 'Tool component checksum mismatch'}
    & tar.exe -xf $archive -C $destination
    if($LASTEXITCODE){throw 'Tool component extraction failed'}
}

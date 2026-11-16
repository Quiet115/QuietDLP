$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$bin=Join-Path $root 'spikes/bin'
New-Item -ItemType Directory -Path $bin -Force | Out-Null
function Get-VerifiedArtifact([string]$Uri,[string]$Path,[string]$Hash){
    $Path=[IO.Path]::GetFullPath($Path)
    $allowed=[IO.Path]::GetFullPath($bin)+[IO.Path]::DirectorySeparatorChar
    if(!$Path.StartsWith($allowed,[StringComparison]::OrdinalIgnoreCase)){throw 'Artifact path outside the project engine folder'}
    if(Test-Path -LiteralPath $Path){
        if((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $Hash){throw 'Existing artifact differs; refusing replacement'}
        return
    }
    $temporary=$Path+'.'+[Guid]::NewGuid().ToString('N')+'.download'
    try {
        Invoke-WebRequest -Uri $Uri -OutFile $temporary
        if((Get-FileHash -LiteralPath $temporary -Algorithm SHA256).Hash.ToLowerInvariant() -ne $Hash){throw 'Official artifact checksum mismatch'}
        [IO.File]::Move($temporary,$Path,$false)
    } finally {if(Test-Path -LiteralPath $temporary){Remove-Item -LiteralPath $temporary}}
}
Get-VerifiedArtifact 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.10.26/yt-dlp.exe' (Join-Path $bin 'yt-dlp.exe') 'f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d'
Get-VerifiedArtifact 'https://codeberg.org/mikf/gallery-dl/releases/download/v1.32.20/gallery-dl.exe' (Join-Path $bin 'gallery-dl.exe') 'e14e498e0d95a216b3019b4f899d813ebb322868052f4f0ecfa3a0600deb84b0'
Get-VerifiedArtifact 'https://github.com/quickjs-ng/quickjs/releases/download/v0.18.0/qjs-windows-x86_64.exe' (Join-Path $bin 'qjs.exe') 'ff03398d74ea6e6bd3a8e58058f7003225abcac229d7d57775b7aaae812a49c7'
$archive=Join-Path $bin 'ffmpeg-essentials.7z'
Get-VerifiedArtifact 'https://github.com/GyanD/codexffmpeg/releases/download/9.0.2/ffmpeg-9.0.2-essentials_build.7z' $archive '4705843ccaaf54257c16ad90f3e952ece33c17df964ecf7bfdbb0f49c7171077'
$processor=Join-Path $bin 'ffmpeg'
if(!(Test-Path -LiteralPath (Join-Path $processor 'ffmpeg-9.0.2-essentials_build/bin/ffmpeg.exe'))){
    if(Test-Path -LiteralPath $processor){throw 'Partial processor extraction exists; inspect before retrying'}
    $entries=& tar -tf $archive
    if($LASTEXITCODE){throw 'Cannot inspect processor archive'}
    foreach($entry in $entries){if($entry -match '(^[/\\]|^[A-Za-z]:|(^|[/\\])\.\.([/\\]|$))'){throw 'Unsafe archive path'}}
    New-Item -ItemType Directory -Path $processor | Out-Null
    & tar -xf $archive -C $processor
    if($LASTEXITCODE){throw 'Processor extraction failed'}
}
& (Join-Path $PSScriptRoot 'prepare-engines.ps1')

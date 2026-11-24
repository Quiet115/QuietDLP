param([string]$Evidence = (Join-Path $PSScriptRoot '../spec/gallery-dl-signature.json'))

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$pinned = (Get-Content -LiteralPath (Join-Path $root 'spec/engines.json') -Raw | ConvertFrom-Json).'gallery-dl.exe'
$maintainer = '3E09F5908333DD83DBDCE7375680CA389D365A88'
if ((Get-Item -LiteralPath $Evidence).Length -gt 64KB) { throw 'gallery-dl signature evidence is too large' }
$signed = Get-Content -LiteralPath $Evidence -Raw | ConvertFrom-Json
if ($signed.version -cne $pinned.version) { throw 'gallery-dl signature evidence is for a different version' }

$gpg = (Get-Command gpg.exe -ErrorAction SilentlyContinue).Source
if (!$gpg) {
    $git = (Get-Command git.exe).Source
    $gpg = Join-Path (Split-Path (Split-Path $git)) 'usr/bin/gpg.exe'
}
if (!(Test-Path -LiteralPath $gpg -PathType Leaf)) { throw 'GnuPG is required to verify the packaged gallery engine' }

$target = Join-Path $root 'target'
$null = New-Item -ItemType Directory -Path $target -Force
if ((Get-Item -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint) {
    throw 'Unexpected verification directory'
}
$relative = 'target/gallery-proof-' + [Guid]::NewGuid().ToString('N')
$scratch = Join-Path $root $relative
$null = New-Item -ItemType Directory -Path $scratch
Push-Location $root
try {
    $signatureKeyring = "$relative/keyring"
    $null = New-Item -ItemType Directory -Path $signatureKeyring
    $manifest = "$relative/SHA256SUMS"
    $signature = "$relative/SHA256SUMS.sig"
    $key = "$relative/maintainer.gpg"
    [IO.File]::WriteAllBytes((Join-Path $root $manifest), [Convert]::FromBase64String($signed.manifest))
    [IO.File]::WriteAllBytes((Join-Path $root $signature), [Convert]::FromBase64String($signed.signature))
    [IO.File]::WriteAllBytes((Join-Path $root $key), [Convert]::FromBase64String($signed.publicKey))
    $common = @('--no-options','--batch','--homedir',$signatureKeyring,'--no-tty','--no-auto-key-retrieve','--auto-key-locate','clear')
    $publishedKeys = @(& $gpg @common --with-colons --import-options show-only --dry-run --import $key 2>$null)
    if ($LASTEXITCODE -or ($publishedKeys -match '^sec:') -or !($publishedKeys -match "^fpr:(?:[^:]*:){8}${maintainer}:")) {
        throw 'The gallery-dl maintainer public key is missing'
    }
    & $gpg @common --import $key 2>$null | Out-Null
    if ($LASTEXITCODE) { throw 'Could not import the isolated gallery-dl public key' }
    $verification = @(& $gpg @common --status-fd 1 --verify $signature $manifest 2>$null)
    if ($LASTEXITCODE -or !($verification -match "^\[GNUPG:\] VALIDSIG ${maintainer} .+ ${maintainer}$")) {
        throw 'The gallery-dl checksum manifest did not pass signature verification'
    }

    $lines = @(Get-Content -LiteralPath $manifest | Where-Object { $_ -cmatch '^[a-f0-9]{64}\s+\*?gallery-dl\.exe$' })
    if ($lines.Count -ne 1) { throw 'The signed manifest must identify the Windows x64 gallery engine once' }
    $expected = ($lines[0] -split '\s+')[0]
    $binary = Join-Path $root 'app/src-tauri/resources/engines/gallery-dl.exe'
    if ($expected -cne $pinned.sha256 -or (Get-FileHash -LiteralPath $binary).Hash.ToLowerInvariant() -cne $expected) {
        throw 'The signed gallery-dl checksum differs from the bundled executable'
    }
    Write-Output "Verified gallery-dl $($signed.version) signature and binary SHA-256"
} finally {
    Pop-Location
    $resolved = (Resolve-Path -LiteralPath $scratch).Path
    if ($resolved -ne $scratch -or !$resolved.StartsWith($target + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) -or
        ((Get-Item -LiteralPath $resolved).Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        (Get-ChildItem -LiteralPath $resolved -Recurse -Force -Attributes ReparsePoint)) {
        throw 'Unexpected gallery verification path during cleanup'
    }
    Remove-Item -LiteralPath $resolved -Recurse -Force
}

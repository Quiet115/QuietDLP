$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$inventory=Get-Content -LiteralPath (Join-Path $root 'spec/engines.json') -Raw | ConvertFrom-Json -AsHashtable
$destination=Join-Path $root 'app/src-tauri/resources/engines'
New-Item -ItemType Directory -Path $destination -Force | Out-Null
foreach($name in $inventory.Keys){
    $item=$inventory[$name]
    $source=Join-Path $root $item.fixture
    if(!(Test-Path -LiteralPath $source -PathType Leaf)){throw "Missing verified engine fixture: $name"}
    if((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant() -ne $item.sha256){throw "Engine checksum mismatch: $name"}
    $target=Join-Path $destination $name
    if(Test-Path -LiteralPath $target){
        if((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant() -ne $item.sha256){throw "Existing engine differs; refusing replacement: $name"}
    } else {Copy-Item -LiteralPath $source -Destination $target}
    Write-Output "Verified bundled resource: $name"
}

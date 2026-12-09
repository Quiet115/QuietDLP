param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$ExpectedSha256,
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '../test-data'),
    [switch]$MeasureFirstInteraction
)

$ErrorActionPreference = 'Stop'
$binary = (Resolve-Path -LiteralPath $Executable).Path
$binaryHash = (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash.ToLowerInvariant()
if ([IO.Path]::GetFileName($binary) -ne 'quietdlp-desktop.exe' -or $binaryHash -ine $ExpectedSha256) {
    throw 'The executable does not match the QuietDLP build selected for measurement.'
}
if ($MeasureFirstInteraction) {
    Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
}

$outputRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
[IO.Directory]::CreateDirectory($outputRoot) | Out-Null
$run = New-Item -ItemType Directory -Path (Join-Path $outputRoot ('m7-performance-' + [guid]::NewGuid().ToString('N')))

function Write-JsonFile($Value, [string]$Path) {
    [IO.File]::WriteAllText($Path, (ConvertTo-Json -InputObject $Value -Depth 8 -Compress))
}

function Wait-QuietDlpControl($Process, $Type, [string]$Name) {
    $automation = [Windows.Automation.AutomationElement]
    $condition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, $Type),
        [Windows.Automation.PropertyCondition]::new($automation::NameProperty, $Name),
        [Windows.Automation.PropertyCondition]::new($automation::IsEnabledProperty, $true)
    )
    $poll = [Diagnostics.Stopwatch]::StartNew()
    do {
        $Process.Refresh()
        if ($Process.HasExited -or $Process.Path -ne $binary) {
            throw 'The isolated QuietDLP process is unavailable.'
        }
        if ($Process.MainWindowHandle -ne [IntPtr]::Zero) {
            try {
                $window = $automation::FromHandle($Process.MainWindowHandle)
                if ($window.Current.ProcessId -eq $Process.Id) {
                    $control = $window.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
                    if ($null -ne $control) { return $control }
                }
            } catch [Windows.Automation.ElementNotAvailableException] {
                # WebView2 can rebuild the tree between creating the window and rendering the app.
            }
        }
        Start-Sleep -Milliseconds 40
    } while ($poll.Elapsed.TotalSeconds -lt 10)
    throw "QuietDLP did not expose the expected control: $Name"
}

function Invoke-QuietDlpButton($Button) {
    $pattern = $Button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern)
    $pattern.Invoke()
}

function Read-ProcessSample([Diagnostics.Process]$RootProcess) {
    $RootProcess.Refresh()
    if ($RootProcess.HasExited -or $RootProcess.Path -ne $binary) {
        throw 'The measured QuietDLP process is unavailable.'
    }
    $members = [Collections.Generic.HashSet[int]]::new()
    $null = $members.Add($RootProcess.Id)
    $children = @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'")
    do {
        $added = $false
        foreach ($child in $children) {
            if ($members.Contains([int]$child.ParentProcessId) -and $members.Add([int]$child.ProcessId)) {
                $added = $true
            }
        }
    } while ($added)
    if ($members.Count -lt 2) { throw 'No WebView2 children were observed.' }
    $sample = @{}
    foreach ($member in $members) {
        $process = Get-Process -Id $member
        $key = '{0}:{1}' -f $member, $process.StartTime.ToFileTimeUtc()
        $sample[$key] = [pscustomobject]@{
            CpuSeconds = [double]$process.TotalProcessorTime.TotalSeconds
            PrivateBytes = $process.PrivateMemorySize64
        }
    }
    return $sample
}

$results = foreach ($historyRows in @(0, 5000)) {
    $fixture = New-Item -ItemType Directory -Path (Join-Path $run.FullName "history-$historyRows")
    $state = New-Item -ItemType Directory -Path (Join-Path $fixture.FullName 'state')
    Write-JsonFile @{app='QuietDLP-test';format=2;identifier='app.quietdlp.desktop'} (Join-Path $fixture.FullName 'quietdlp-fixture.json')
    $settings = Join-Path $state.FullName 'settings.json'
    Write-JsonFile @{version=1;value=@{language='es';auto_update=$false;app_update_check=$false;win_close_action='exit'}} $settings
    $rows = for ($index = 1; $index -le $historyRows; $index++) {
        $id = 'qa-{0:D4}' -f $index
        @{
            id=$id;url="https://example.invalid/$id";title="Synthetic media $id"
            quality=@{kind='video';height=720;audio_format='m4a';audio_bitrate=0}
            state='done';progress=100;output=$null;message=$null
        }
    }
    $queue = Join-Path $state.FullName 'queue.json'
    Write-JsonFile @{version=1;value=@($rows | Where-Object { $null -ne $_ })} $queue
    $stateHashes = @($queue, $settings | Get-FileHash -Algorithm SHA256)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $process = Start-Process -FilePath $binary -ArgumentList ('--data-dir="' + $fixture.FullName + '"') -PassThru
    try {
        if (!$process.WaitForInputIdle(10000)) { throw 'The process did not reach input idle.' }
        $inputIdle = $timer.Elapsed.TotalMilliseconds
        $interaction = $null
        if ($MeasureFirstInteraction) {
            $buttonType = [Windows.Automation.ControlType]::Button
            Invoke-QuietDlpButton (Wait-QuietDlpControl $process $buttonType 'Ajustes')
            $null = Wait-QuietDlpControl $process ([Windows.Automation.ControlType]::Edit) 'Buscar ajustes'
            $interaction = [Math]::Round($timer.Elapsed.TotalMilliseconds, 1)
            Invoke-QuietDlpButton (Wait-QuietDlpControl $process $buttonType 'Cola')
        }
        Start-Sleep -Seconds 20
        $before = Read-ProcessSample $process
        $timer.Restart()
        Start-Sleep -Seconds 8
        $after = Read-ProcessSample $process
        $elapsed = $timer.Elapsed.TotalSeconds
        $sameProcesses = $before.Count -eq $after.Count -and @($before.Keys | Where-Object { !$after.ContainsKey($_) }).Count -eq 0
        $cpuPercent = if ($sameProcesses) {
            $cpuDelta = ($after.Keys | ForEach-Object { $after[$_].CpuSeconds - $before[$_].CpuSeconds } | Measure-Object -Sum).Sum
            [Math]::Round(100 * $cpuDelta / $elapsed, 2)
        }
        $memory = ($after.Values | Measure-Object -Property PrivateBytes -Sum).Sum
    } finally {
        $process.Refresh()
        if (!$process.HasExited -and $process.Path -eq $binary) {
            if (!$process.CloseMainWindow() -or !$process.WaitForExit(12000)) {
                throw 'The isolated QuietDLP window did not close normally.'
            }
        }
    }
    if ($process.ExitCode -ne 0) { throw "QuietDLP exited with code $($process.ExitCode)." }
    foreach ($hash in $stateHashes) {
        if ((Get-FileHash -LiteralPath $hash.Path -Algorithm SHA256).Hash -cne $hash.Hash) {
            throw 'The measurement changed the synthetic input data.'
        }
    }
    [pscustomobject]@{
        historyRows=$historyRows;inputIdleMilliseconds=[Math]::Round($inputIdle,1)
        firstInteractionMilliseconds=$interaction
        privateBytes=$memory;privateMiB=[Math]::Round($memory/1MB,2)
        below200MB=$memory -lt 200000000;cpuPercentOneLogicalProcessor=$cpuPercent
        cpuSampleSeconds=[Math]::Round($elapsed,3);stableProcessTree=$sameProcesses
        processCount=$after.Count;exitCode=$process.ExitCode;unchangedSyntheticState=$true
    }
}

$os = Get-CimInstance Win32_OperatingSystem
$report = [pscustomobject]@{
    measuredUtc=[DateTimeOffset]::UtcNow.ToString('O');windowsBuild=$os.BuildNumber
    binarySha256=$binaryHash;scenarios=@($results)
}
Write-JsonFile $report (Join-Path $run.FullName 'performance.json')
$report | ConvertTo-Json -Depth 8

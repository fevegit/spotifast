param([Parameter(Mandatory)][string]$Executable, [Parameter(Mandatory)][string]$Output)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Output | Out-Null
$exe = (Resolve-Path $Executable).Path
$shot = Join-Path (Resolve-Path $Output).Path 'home.png'
if (Test-Path -LiteralPath $shot) { Remove-Item -LiteralPath $shot }
$watch = [Diagnostics.Stopwatch]::StartNew()
$process = [Diagnostics.Process]::Start($exe, "--demo --demo-language es --demo-page home --demo-size 1280x800 --demo-shot-delay 10000 --demo-shot `"$shot`"")
$peak = 0
$cpu = 0
$ready = $null
$gpuJob = $null
while (!$process.HasExited) {
    $process.Refresh()
    $cpu = $process.TotalProcessorTime.TotalSeconds
    $peak = [Math]::Max($peak, $process.WorkingSet64)
    if ($null -eq $ready -and $process.MainWindowHandle -ne 0) { $ready = $watch.ElapsedMilliseconds }
    if (!$gpuJob -and $watch.ElapsedMilliseconds -gt 3000) {
        $gpuJob = Start-Job -ScriptBlock {
            param($id)
            try {
                Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter "Name LIKE 'pid_${id}_%'" -ErrorAction Stop |
                    Measure-Object UtilizationPercentage -Sum | Select-Object -ExpandProperty Sum
            } catch { $null }
        } -ArgumentList $process.Id
    }
    Start-Sleep -Milliseconds 250
}
$watch.Stop()
$gpu = if ($gpuJob) { Receive-Job -Job $gpuJob -Wait -AutoRemoveJob }
if ($process.ExitCode -ne 0 -or !(Test-Path $shot)) { throw "Demo capture failed: $($process.ExitCode)" }
[pscustomobject]@{
    WindowReadyMs = $ready
    CaptureCompleteMs = $watch.ElapsedMilliseconds
    CaptureDelayMs = 10000
    CpuSeconds = $cpu
    PeakWorkingSetMiB = [Math]::Round($peak / 1MB, 1)
    GpuEngineSumPercent = if ($null -ne $gpu) { [double]$gpu } else { $null }
} | ConvertTo-Json | Set-Content (Join-Path $Output 'metrics.json')

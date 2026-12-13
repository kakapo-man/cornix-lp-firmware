#requires -Version 5.1
#requires -PSEdition Desktop
# Compare how strongly Bluetooth advertisements from Cornix and Jiffy reach this PC.
# It only listens. A keyboard advertises while it waits for a connection, not while connected.
[CmdletBinding()]
param(
    [ValidateRange(5, 600)][int]$DurationSeconds = 60,
    [string]$NamePattern = '^(Cornix|Jiffy)'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$metadata = Join-Path $env:WINDIR 'System32\WinMetadata'
$framework = [Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory()
$source = @'
using System;
using System.Collections.Concurrent;
using Windows.Devices.Bluetooth.Advertisement;

public class SignalRecorder {
    public class Sample { public ulong Address; public string Name; public int Rssi; }
    public readonly ConcurrentQueue<Sample> Samples = new ConcurrentQueue<Sample>();
    readonly BluetoothLEAdvertisementWatcher watcher = new BluetoothLEAdvertisementWatcher();
    public void Start() {
        watcher.ScanningMode = BluetoothLEScanningMode.Passive;
        watcher.Received += (sender, e) => Samples.Enqueue(new Sample {
            Address = e.BluetoothAddress, Name = e.Advertisement.LocalName, Rssi = e.RawSignalStrengthInDBm });
        watcher.Start();
    }
    public string Status { get { return watcher.Status.ToString(); } }
    public void Stop() { watcher.Stop(); }
}
'@
# Add-Type cannot reference Windows metadata files, so call the compiler directly.
$options = New-Object CodeDom.Compiler.CompilerParameters
$options.GenerateInMemory = $true
foreach ($reference in @('System.dll', 'System.Core.dll',
        (Join-Path $metadata 'Windows.Devices.winmd'), (Join-Path $metadata 'Windows.Foundation.winmd'),
        (Join-Path $metadata 'Windows.Storage.winmd'),
        [System.WindowsRuntimeSystemExtensions].Assembly.Location,
        [Runtime.InteropServices.WindowsRuntime.EventRegistrationToken].Assembly.Location,
        (Join-Path $framework 'System.Runtime.dll'),
        (Join-Path $framework 'System.Runtime.InteropServices.WindowsRuntime.dll'))) {
    $null = $options.ReferencedAssemblies.Add($reference)
}
$compiled = (New-Object Microsoft.CSharp.CSharpCodeProvider).CompileAssemblyFromSource($options, $source)
if ($compiled.Errors.HasErrors) { throw ($compiled.Errors | Out-String) }
$recorderType = $compiled.CompiledAssembly.GetType('SignalRecorder')

# Paired keyboards are recognized by address, because an advertisement may omit the name.
$names = @{}
Get-PnpDevice -Class Bluetooth | Where-Object { $_.FriendlyName -match $NamePattern -and $_.InstanceId -match '\\DEV_([0-9A-F]{12})' } | ForEach-Object {
    $null = $_.InstanceId -match '\\DEV_([0-9A-F]{12})'
    $names[[Convert]::ToUInt64($Matches[1], 16)] = $_.FriendlyName
}

$recorder = [Activator]::CreateInstance($recorderType)
$recorder.Start()
$values = @{}
$others = 0
$sample = $null
$clock = [Diagnostics.Stopwatch]::StartNew()
Write-Host "Listening for $DurationSeconds seconds."
try {
    $nextPrint = 5
    while ($clock.Elapsed.TotalSeconds -lt $DurationSeconds) {
        Start-Sleep -Milliseconds 200
        while ($recorder.Samples.TryDequeue([ref]$sample)) {
            $name = $names[$sample.Address]
            if (!$name -and $sample.Name -match $NamePattern) { $name = $sample.Name }
            if (!$name) { $others++; continue }
            if ($sample.Rssi -le -127) { continue } # -127 means "no reading"
            if (!$values.ContainsKey($name)) { $values[$name] = New-Object Collections.Generic.List[int] }
            $values[$name].Add($sample.Rssi)
        }
        if ($clock.Elapsed.TotalSeconds -ge $nextPrint) {
            $nextPrint += 5
            $counts = ($values.Keys | Sort-Object | ForEach-Object { "$_ $($values[$_].Count)" }) -join ', '
            Write-Host ('{0,3:F0}s  {1}  (other devices: {2})' -f $clock.Elapsed.TotalSeconds, $counts, $others)
        }
    }
    if ($recorder.Status -eq 'Aborted') { throw 'Bluetooth scanning stopped. Is Bluetooth on?' }
} finally { $recorder.Stop() }

$values.Keys | Sort-Object | ForEach-Object {
    $sorted = @($values[$_] | Sort-Object)
    $at = { param($q) $sorted[[Math]::Min($sorted.Count - 1, [int][Math]::Floor($sorted.Count * $q))] }
    [pscustomobject]@{ Keyboard = $_; Count = $sorted.Count; MedianDbm = & $at 0.5; Low10Dbm = & $at 0.1; High90Dbm = & $at 0.9 }
} | Format-Table -AutoSize
if (!$values.Count) { Write-Host 'No signal from the keyboards. They advertise only while waiting for a connection.' }

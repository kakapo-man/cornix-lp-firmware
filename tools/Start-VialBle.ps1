#requires -Version 5.1
#requires -PSEdition Desktop
# Keep a temporary Windows 11 BLE throughput request alive during Vial Web startup.
# The browser owns the HID interface. This script never opens it or changes the keymap.
[CmdletBinding()]
param(
    [ValidateRange(1, 600)][int]$DurationSeconds = 60
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType=WindowsRuntime]
$null = [Windows.Devices.Bluetooth.BluetoothLEPreferredConnectionParameters, Windows.Devices.Bluetooth, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformationCollection, Windows.Devices.Enumeration, ContentType=WindowsRuntime]

$asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and
    $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
} | Select-Object -First 1

function Wait-CornixOperation($Operation, [type]$ResultType) {
    $task = $asTask.MakeGenericMethod($ResultType).Invoke($null, @($Operation))
    if (!$task.Wait(10000)) {
        $Operation.Cancel()
        throw 'Windows Bluetooth operation timed out.'
    }
    $task.Result
}

$selector = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromConnectionStatus(
    [Windows.Devices.Bluetooth.BluetoothConnectionStatus]::Connected
)
$devices = Wait-CornixOperation ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($selector)) ([Windows.Devices.Enumeration.DeviceInformationCollection])
$cornix = @($devices | Where-Object Name -eq 'Cornix')
if ($cornix.Count -ne 1) { throw 'Connect exactly one Cornix over Bluetooth before starting.' }

$device = Wait-CornixOperation ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromIdAsync($cornix[0].Id)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
if (!$device) { throw 'Windows could not open the Cornix Bluetooth connection.' }
$request = $null
try {
    $preset = [Windows.Devices.Bluetooth.BluetoothLEPreferredConnectionParameters]::ThroughputOptimized
    $request = $device.RequestPreferredConnectionParameters($preset)
    if ($request.Status -ne 'Success') { throw "Windows declined the request: $($request.Status)" }

    # Windows can accept the request several seconds before the link changes.
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($device.GetConnectionParameters().ConnectionLatency -ne 0) {
        if ($timer.Elapsed.TotalSeconds -gt 10) { throw 'The Bluetooth link did not switch to low latency.' }
        Start-Sleep -Milliseconds 200
    }
    Write-Host "Ready. Reload https://vial.rocks/ and select Start Vial within $DurationSeconds seconds."
    Start-Sleep -Seconds $DurationSeconds
} finally {
    if ($request) { $request.Dispose() }
    $device.Dispose()
}

#requires -Version 5.1
#requires -PSEdition Desktop
[CmdletBinding()]
param(
    [string]$DeviceName = 'Cornix*',
    [ValidateRange(1, 60)][int]$IntervalSeconds = 2,
    [ValidateRange(0, 86400)][int]$DurationSeconds = 0,
    [string]$LogPath
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformationCollection, Windows.Devices.Enumeration, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformationKind, Windows.Devices.Enumeration, ContentType=WindowsRuntime]

$asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and
    $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
} | Select-Object -First 1
$toTask = $asTask.MakeGenericMethod([Windows.Devices.Enumeration.DeviceInformationCollection])
$paired = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromPairingState($true)
$connected = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromConnectionStatus(
    [Windows.Devices.Bluetooth.BluetoothConnectionStatus]::Connected
)
$endpoint = [Windows.Devices.Enumeration.DeviceInformationKind]::AssociationEndpoint

function Find-Cornix($Selector) {
    $operation = [Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync(
        $Selector, [string[]]@(), $endpoint
    )
    $task = $toTask.Invoke($null, @($operation))
    if (!$task.Wait(10000)) {
        $operation.Cancel()
        throw 'Bluetooth device enumeration timed out'
    }
    return [bool]($task.Result | Where-Object Name -Like $DeviceName | Select-Object -First 1)
}

function Get-CornixConnectionState {
    try {
        if (Find-Cornix $connected) { return 'Connected' }
        if (Find-Cornix $paired) { return 'Disconnected' }
        return 'NotPaired'
    } catch {
        Write-Warning $_.Exception.Message
        return 'QueryError'
    }
}

function Write-Observation($Time, $Source, $State) {
    $eventRow = [pscustomobject]@{
        Time = $Time.ToString('yyyy-MM-ddTHH:mm:ss.fffzzz')
        Source = $Source
        State = $State
    }
    $eventRow | Export-Csv -LiteralPath $LogPath -NoTypeInformation -Append -Encoding UTF8
    Write-Host ('{0}  {1}  {2}' -f $eventRow.Time, $Source, $State)
}

if (!$LogPath) {
    $visit = Get-Date -Format 'yyyyMMdd-HHmmss'
    $LogPath = Join-Path (Join-Path (Split-Path -Parent $PSScriptRoot) 'logs') "cornix-$visit.csv"
}
$parentPath = Split-Path -Parent ([IO.Path]::GetFullPath($LogPath))
New-Item -ItemType Directory -Force -Path $parentPath | Out-Null
Write-Host "Log: $LogPath"

$clock = [Diagnostics.Stopwatch]::StartNew()
$logStart = Get-Date
$lastState = ''
$lastRecord = 0
$adapterFilter = @{ LogName = 'System'; ProviderName = 'BTHUSB'; Id = 17; StartTime = $logStart }
do {
    $state = Get-CornixConnectionState
    if ($state -ne $lastState) {
        Write-Observation (Get-Date) 'CornixBLE' $state
        $lastState = $state
    }
    $records = @(Get-WinEvent -FilterHashtable $adapterFilter -ErrorAction SilentlyContinue |
        Where-Object RecordId -GT $lastRecord | Sort-Object RecordId)
    foreach ($record in $records) {
        Write-Observation $record.TimeCreated 'WindowsBTHUSB' 'AdapterDriverUnloaded'
        $lastRecord = $record.RecordId
    }
    Start-Sleep -Seconds $IntervalSeconds
} while (($DurationSeconds -eq 0) -or ($clock.Elapsed.TotalSeconds -lt $DurationSeconds))

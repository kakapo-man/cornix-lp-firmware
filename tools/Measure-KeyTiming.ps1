#requires -Version 5.1
#requires -PSEdition Desktop
# Record when key events from Cornix (and Jiffy, for comparison) reach Windows.
# Only timing, left/right side and a coarse key class are saved, never which key was pressed.
# Analyze the result with tools/analyze_key_timing.py.
[CmdletBinding()]
param(
    [ValidateRange(0, 86400)][int]$DurationSeconds = 0,
    [string]$LogPath,
    # Record synthetic input as well. Only for testing this script.
    [switch]$IncludeInjected
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType=WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformationCollection, Windows.Devices.Enumeration, ContentType=WindowsRuntime]

Add-Type -ReferencedAssemblies System.Windows.Forms -TypeDefinition @'
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

public class KeyTimingRecorder : NativeWindow {
    [StructLayout(LayoutKind.Sequential)]
    struct RAWINPUTDEVICE { public ushort Page, Usage; public uint Flags; public IntPtr Target; }
    [DllImport("user32.dll", SetLastError = true)]
    static extern bool RegisterRawInputDevices(RAWINPUTDEVICE[] devices, uint count, uint size);
    [DllImport("user32.dll")]
    static extern uint GetRawInputData(IntPtr handle, uint command, byte[] data, ref uint size, uint headerSize);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern uint GetRawInputDeviceInfo(IntPtr device, uint command, StringBuilder data, ref uint size);
    [DllImport("user32.dll")]
    static extern int GetMessageTime();

    class Press { public int Id; public string Side, Class; }

    public readonly ConcurrentQueue<string> Rows = new ConcurrentQueue<string>();
    public readonly Stopwatch Clock = Stopwatch.StartNew();
    public volatile string Error;
    public int Presses;
    readonly bool includeInjected;
    readonly Dictionary<IntPtr, string> devices = new Dictionary<IntPtr, string>();
    readonly Dictionary<string, Press> held = new Dictionary<string, Press>();
    readonly Dictionary<string, int> lastKey = new Dictionary<string, int>();
    readonly byte[] buffer = new byte[256];
    readonly ManualResetEvent ready = new ManualResetEvent(false);

    public KeyTimingRecorder(bool includeInjected) { this.includeInjected = includeInjected; }

    public void Start() {
        var thread = new Thread(Run);
        thread.IsBackground = true;
        thread.Priority = ThreadPriority.Highest;
        thread.SetApartmentState(ApartmentState.STA);
        thread.Start();
        ready.WaitOne();
    }

    void Run() {
        try {
            var cp = new CreateParams();
            cp.Parent = new IntPtr(-3); // message-only window
            CreateHandle(cp);
            var device = new RAWINPUTDEVICE { Page = 1, Usage = 6, Flags = 0x100, Target = Handle };
            if (!RegisterRawInputDevices(new[] { device }, 1, (uint)Marshal.SizeOf(typeof(RAWINPUTDEVICE))))
                throw new Win32Exception();
            ready.Set();
            Application.Run();
        } catch (Exception e) { Error = e.Message; ready.Set(); }
    }

    string DeviceName(IntPtr handle) {
        string name;
        if (devices.TryGetValue(handle, out name)) return name;
        if (handle == IntPtr.Zero) {
            name = includeInjected ? "Injected" : null;
        } else {
            uint size = 512;
            var path = new StringBuilder(512);
            GetRawInputDeviceInfo(handle, 0x20000007, path, ref size);
            string p = path.ToString().ToUpperInvariant();
            if (p.Contains("VID&024C4B_PID&4643")) name = "Cornix";
            else if (p.Contains("VID_4C4B&PID_4643")) name = "Cornix-USB";
            else if (p.Contains("VID&021915_PID&EEEF")) name = "Jiffy";
            else if (p.Contains("VID_1915&PID_EEEF")) name = "Jiffy-USB";
        }
        devices[handle] = name;
        return name;
    }

    // Side assumes QWERTY letters on their usual halves.
    static void Classify(int code, bool extended, out string side, out string kind) {
        side = "-"; kind = "other";
        if (extended) {
            if (code == 0x48 || code == 0x4B || code == 0x4D || code == 0x50 || code == 0x53) { side = "R"; kind = "edit"; }
            else if (code == 0x1D || code == 0x38 || code == 0x5B || code == 0x5C) kind = "mod";
            return;
        }
        if ((code >= 0x02 && code <= 0x06) || (code >= 0x10 && code <= 0x14) ||
            (code >= 0x1E && code <= 0x22) || (code >= 0x2C && code <= 0x30)) { side = "L"; kind = "char"; }
        else if ((code >= 0x07 && code <= 0x0B) || (code >= 0x15 && code <= 0x19) ||
            (code >= 0x23 && code <= 0x26) || (code >= 0x31 && code <= 0x35)) { side = "R"; kind = "char"; }
        else if (code == 0x0E) { side = "R"; kind = "edit"; }
        else if (code == 0x1C) side = "R";
        else if (code == 0x39) kind = "space";
        else if (code == 0x1D || code == 0x2A || code == 0x36 || code == 0x38) kind = "mod";
        else if (code == 0x0C || code == 0x0D || code == 0x27 || code == 0x28 || code == 0x2B || code == 0x73 || code == 0x7D) kind = "char";
    }

    protected override void WndProc(ref Message m) {
        if (m.Msg == 0x00FF) {
            double now = Clock.Elapsed.TotalMilliseconds;
            int queued = unchecked(Environment.TickCount - GetMessageTime());
            try { Handle_(m.LParam, now, queued); } catch (Exception e) { Error = e.Message; }
        }
        base.WndProc(ref m);
    }

    void Handle_(IntPtr input, double now, int queued) {
        uint size = (uint)buffer.Length;
        int header = 8 + 2 * IntPtr.Size;
        uint read = GetRawInputData(input, 0x10000003, buffer, ref size, (uint)header);
        if (read == 0 || read == uint.MaxValue || BitConverter.ToInt32(buffer, 0) != 1) return;
        IntPtr handle = IntPtr.Size == 8 ? new IntPtr(BitConverter.ToInt64(buffer, 8)) : new IntPtr(BitConverter.ToInt32(buffer, 8));
        string device = DeviceName(handle);
        if (device == null) return;
        int code = BitConverter.ToUInt16(buffer, header);
        int flags = BitConverter.ToUInt16(buffer, header + 2);
        int vkey = BitConverter.ToUInt16(buffer, header + 6);
        bool up = (flags & 1) != 0, extended = (flags & 2) != 0;
        if (vkey == 255 || (extended && (code == 0x2A || code == 0x36))) return;

        int identity = code | (extended ? 0x10000 : 0);
        string key = device + identity;
        Press press;
        bool known = held.TryGetValue(key, out press);
        string action;
        int same = 0;
        if (up) {
            if (!known) return;
            held.Remove(key);
            action = "up";
        } else if (known) {
            action = "repeat";
        } else {
            press = new Press { Id = ++Presses };
            Classify(code, extended, out press.Side, out press.Class);
            held[key] = press;
            int previous;
            same = lastKey.TryGetValue(device, out previous) && previous == identity ? 1 : 0;
            lastKey[device] = identity;
            action = "down";
        }
        Rows.Enqueue(string.Format(CultureInfo.InvariantCulture, "{0:F3},{1},{2},{3},{4},{5},{6},{7}",
            now, device, action, press.Side, press.Class, press.Id, same, queued));
    }
}
'@

$asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and
    $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
} | Select-Object -First 1
function Wait-Operation($Operation, [type]$ResultType) {
    $task = $asTask.MakeGenericMethod($ResultType).Invoke($null, @($Operation))
    if (!$task.Wait(10000)) { $Operation.Cancel(); throw 'Windows Bluetooth operation timed out.' }
    $task.Result
}

# Reading the parameters does not request a change to the link.
$selector = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromPairingState($true)
$links = @{}
foreach ($info in (Wait-Operation ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($selector)) ([Windows.Devices.Enumeration.DeviceInformationCollection]))) {
    if ($info.Name -match '^(Cornix|Jiffy)') {
        $label = $Matches[1]
        $device = Wait-Operation ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromIdAsync($info.Id)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
        if ($device) { $links[$label] = $device }
    }
}

if (!$LogPath) {
    $LogPath = Join-Path (Split-Path -Parent $PSScriptRoot) ('logs/key-timing-{0}.csv' -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
}
$LogPath = [IO.Path]::GetFullPath($LogPath)
$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $LogPath)

$recorder = New-Object KeyTimingRecorder ([bool]$IncludeInjected)
$recorder.Start()
if ($recorder.Error) { throw "Could not start recording: $($recorder.Error)" }
$writer = New-Object IO.StreamWriter $LogPath, $false, (New-Object Text.UTF8Encoding $false)
try {
    $start = (Get-Date).AddMilliseconds(-$recorder.Clock.Elapsed.TotalMilliseconds)
    $writer.WriteLine('# start=' + $start.ToString('yyyy-MM-ddTHH:mm:ss.fffzzz'))
    $writer.WriteLine('t_ms,device,action,side,class,press,same_as_previous,queued_ms')
    Write-Host "Log: $LogPath"
    Write-Host 'Recording timing only, not which keys you press. Stop with Ctrl+C.'
    $lastLink = @{}
    $line = ''
    $nextPrint = 0
    do {
        foreach ($label in $links.Keys) {
            $device = $links[$label]
            $state = [string]$device.ConnectionStatus
            if ($state -eq 'Connected') {
                $p = $device.GetConnectionParameters()
                $state = 'interval={0}ms latency={1} timeout={2}ms' -f ($p.ConnectionInterval * 1.25).ToString([Globalization.CultureInfo]::InvariantCulture), $p.ConnectionLatency, ($p.LinkTimeout * 10)
            }
            if ($lastLink[$label] -ne $state) {
                $writer.WriteLine([string]::Format([Globalization.CultureInfo]::InvariantCulture, '{0:F3},{1},link,-,{2},0,0,0', $recorder.Clock.Elapsed.TotalMilliseconds, $label, $state))
                Write-Host "$(Get-Date -Format HH:mm:ss) $label $state"
                $lastLink[$label] = $state
            }
        }
        while ($recorder.Rows.TryDequeue([ref]$line)) { $writer.WriteLine($line) }
        $writer.Flush()
        if ($recorder.Error) { throw $recorder.Error }
        $seconds = $recorder.Clock.Elapsed.TotalSeconds
        if ($seconds -ge $nextPrint) {
            Write-Host "$(Get-Date -Format HH:mm:ss) presses=$($recorder.Presses)"
            $nextPrint = $seconds + 30
        }
        Start-Sleep -Milliseconds 200
    } while ($DurationSeconds -eq 0 -or $recorder.Clock.Elapsed.TotalSeconds -lt $DurationSeconds)
} finally {
    while ($recorder.Rows.TryDequeue([ref]$line)) { $writer.WriteLine($line) }
    $writer.Dispose()
    foreach ($device in $links.Values) { $device.Dispose() }
}

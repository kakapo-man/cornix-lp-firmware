[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$localEnvironment = Join-Path $repo 'local/Build-Environment.ps1'
if (Test-Path -LiteralPath $localEnvironment) {
    . $localEnvironment
}

function Assert-CommandSucceeded([string]$Step) {
    if ($LASTEXITCODE -ne 0) {
        throw "$Step failed with exit code $LASTEXITCODE"
    }
}

$launcher = Get-Command py.exe -ErrorAction SilentlyContinue
if ($launcher) {
    $pythonCommand = $launcher.Path
    $pythonArgs = @('-3')
} else {
    $pythonCommand = (Get-Command python).Path
    $pythonArgs = @()
}

Push-Location -LiteralPath $repo
try {
    cargo +stable build --locked --release --bins --target-dir target
    Assert-CommandSucceeded 'Firmware build'

    $sysroot = rustc +stable --print sysroot
    Assert-CommandSucceeded 'Finding the installed Rust toolchain'
    $objcopy = Get-ChildItem -Path "$sysroot/lib/rustlib/*/bin/llvm-objcopy.exe" |
        Select-Object -First 1 -ExpandProperty FullName
    if (!$objcopy) {
        throw 'Install the Rust llvm-tools component for the stable toolchain.'
    }
    $build = Join-Path $repo 'target/thumbv7em-none-eabihf/release'
    $targets = [ordered]@{ left = 'central'; right = 'peripheral' }
    foreach ($side in $targets.Keys) {
        $elf = Join-Path $build $targets[$side]
        $bin = Join-Path $build "cornix-$side.bin"
        $uf2 = Join-Path $build "cornix-$side.uf2"
        & $objcopy -O binary $elf $bin
        Assert-CommandSucceeded "Converting the $side ELF"
        & $pythonCommand @pythonArgs tools/uf2/uf2conv.py -c -b 0x1000 -f 0xADA52840 -o $uf2 $bin
        Assert-CommandSucceeded "Creating the $side UF2"
        & $pythonCommand @pythonArgs tools/verify_uf2.py $uf2 --binary $bin
        Assert-CommandSucceeded "Checking the $side UF2"
    }

    $dist = Join-Path $repo 'dist'
    $null = New-Item -ItemType Directory -Force -Path $dist
    foreach ($side in $targets.Keys) {
        Copy-Item -LiteralPath (Join-Path $build "cornix-$side.uf2") -Destination $dist
    }
} finally {
    Pop-Location
}

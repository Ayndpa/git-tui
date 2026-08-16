$ErrorActionPreference = 'Stop'

# Keep build directory fixed to this project folder
Set-Location -LiteralPath $PSScriptRoot

# Size-optimized release profile settings
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = 'z'
$env:CARGO_PROFILE_RELEASE_LTO = 'fat'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
$env:CARGO_PROFILE_RELEASE_PANIC = 'abort'
$env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'

cargo build --release

$exePath = Join-Path 'target' 'release' 'git-tui.exe'
if (Test-Path -LiteralPath $exePath) {
    $size = (Get-Item -LiteralPath $exePath).Length
    '{0:N2} MB ({1} bytes)' -f ($size / 1MB), $size
}

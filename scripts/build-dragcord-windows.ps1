[CmdletBinding()]
param(
    [Parameter(Mandatory)][string] $WebRtcDirectory,
    [Parameter(Mandatory)][string] $Iscc,
    [string] $Output,
    [ValidateRange(1, 64)][int] $Jobs = 4
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$webrtc = (Resolve-Path -LiteralPath $WebRtcDirectory).Path
if (!$Output) { $Output = Join-Path $root 'target\dist\dragcord' }
$destination = [IO.Path]::GetFullPath($Output)

if (!(Test-Path -LiteralPath (Join-Path $webrtc 'lib\webrtc.lib'))) {
    throw 'WebRtcDirectory must be the extracted win-x64-release directory.'
}
$webrtcHash = 'e89f95b37934a419f9d30199794c49fb3ef87942dff3bf413dec282d2f84c55c'
if ((Get-FileHash -LiteralPath (Join-Path $webrtc 'lib\webrtc.lib')).Hash -ne $webrtcHash) {
    throw 'webrtc.lib does not match the pinned Windows x64 build of webrtc-51ef663.'
}
if ((rustc -vV | Select-String '^host:').Line -ne 'host: x86_64-pc-windows-msvc') {
    throw 'Select the x64 MSVC Rust toolchain first.'
}
foreach ($command in 'clang-cl', 'link', 'nasm', 'cmake', 'ninja', 'python') {
    Get-Command $command -ErrorAction Stop | Out-Null
}
if (!$env:LIBCLANG_PATH -or !(Test-Path -LiteralPath (Join-Path $env:LIBCLANG_PATH 'libclang.dll'))) {
    throw 'Set LIBCLANG_PATH to the folder containing libclang.dll.'
}

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$maps = @(
    @($env:USERPROFILE, '/home'),
    @($cargoHome, '/cargo'),
    @($webrtc, '/webrtc'),
    @($root, '/yapfast')
)
$rustFlags = @('-Ctarget-feature=+crt-static')
$nativeFlags = foreach ($map in $maps) {
    $rustFlags += "--remap-path-prefix=$($map[0])=$($map[1])"
    $source = $map[0].Replace('\', '/')
    if ($source -ne $map[0]) { $rustFlags += "--remap-path-prefix=$source=$($map[1])" }
    '"/clang:-ffile-prefix-map=' + $source + '=' + $map[1] + '"'
}
$env:CARGO_ENCODED_RUSTFLAGS = $rustFlags -join [char]31
$env:CC_SHELL_ESCAPED_FLAGS = '1'
$env:CFLAGS_x86_64_pc_windows_msvc = $nativeFlags -join ' '
$env:CXXFLAGS_x86_64_pc_windows_msvc = $env:CFLAGS_x86_64_pc_windows_msvc
$env:CC = 'clang-cl'
$env:CXX = 'clang-cl'
$env:LK_CUSTOM_WEBRTC = $webrtc
$env:YAPFAST_RELEASE = '1'

Push-Location $root
try {
    cargo rustc --locked --release --jobs $Jobs --bin dragcord -- -Clink-arg=/Brepro
    if ($LASTEXITCODE) { throw "Cargo build failed ($LASTEXITCODE)." }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    python (Join-Path $PSScriptRoot 'package-dragcord-windows.py') --exe (Join-Path $target 'release\dragcord.exe') --output $destination --iscc $Iscc
    if ($LASTEXITCODE) { throw "Packaging failed ($LASTEXITCODE)." }
} finally {
    Pop-Location
}

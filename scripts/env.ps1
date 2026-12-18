# Loads the portable Rust + GTK4 toolchain that lives in the workspace's
# .toolchain directory. Dot-source it before running cargo:
#
#   . .\scripts\env.ps1
#   cargo run
#
# The GTK4 bundle is the prebuilt gvsbuild release (MSVC, x64).

$ErrorActionPreference = 'Stop'

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$projectDir = Split-Path -Parent $scriptDir
$workspaceDir = Split-Path -Parent $projectDir

$rustBin = Join-Path $workspaceDir '.toolchain\rust\bin'
$gtkDir = Join-Path $workspaceDir '.toolchain\gtk4'
$cargoHome = Join-Path $workspaceDir '.toolchain\cargo-home'

if (-not (Test-Path (Join-Path $rustBin 'cargo.exe'))) {
    throw "Rust toolchain not found at $rustBin"
}
if (-not (Test-Path (Join-Path $gtkDir 'bin\gtk-4-1.dll'))) {
    throw "GTK4 bundle not found at $gtkDir"
}

$env:CARGO_HOME = $cargoHome
$env:PKG_CONFIG_PATH = Join-Path $gtkDir 'lib\pkgconfig'

# link.exe needs a writable temp directory; inside this session's sandbox the
# default %TEMP% is not usable, so keep it next to the toolchain.
$tmpDir = Join-Path $workspaceDir '.toolchain\tmp'
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
$env:TMP = $tmpDir
$env:TEMP = $tmpDir

# Runtime data for GTK: settings schemas, image loaders, and fonts.
$env:GSETTINGS_SCHEMA_DIR = Join-Path $gtkDir 'share\glib-2.0\schemas'
$env:GDK_PIXBUF_MODULE_FILE = Join-Path $gtkDir 'lib\gdk-pixbuf-2.0\2.10.0\loaders.cache'
$env:FONTCONFIG_FILE = Join-Path $gtkDir 'etc\fonts\fonts.conf'

$env:Path = "$rustBin;$gtkDir\bin;$env:Path"

Write-Host "Rust + GTK4 environment loaded."

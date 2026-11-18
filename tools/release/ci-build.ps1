<#
.SYNOPSIS
  Builds a release of Battle Simulator from a clean checkout: what .github/workflows/release.yml
  runs on GitHub's Windows machine. docs/updates.md explains the files it makes.

.DESCRIPTION
  The app builds against Super Shuckie's emulator cores and the XP router's engine by path, from
  A:\Programs\supershuckie and A:\pkmn_yellow_xp_router. A build machine has no A: drive, so this
  clones both at the commits in tools/release/deps.txt into deps\ beside the checkout and makes
  that folder A: (subst). Then, as Super Shuckie's own release does: mGBA (libmgba only) and
  melonDS (Super Shuckie's patches applied, LTO, no PGO) with MSYS2's gcc. Then the version goes
  into Cargo.toml (not committed back) and `cargo build --release -p gui` runs with
  BATTLESIM_RELEASE_BUILD=1, which turns the app's updater on (crates/gui/src/updater.rs).
  Every tool is MSYS2's UCRT64 one (-Msys first on PATH), Rust included: the app is built for
  x86_64-pc-windows-gnu and linked by MSYS2's gcc, the same as on the PC it is made on.

  Out, in dist-release\ of the checkout:
    battlesim-<version>-win.zip   battlesim-gui.exe and the GPL's text: the download for people
                                  and for the updater
    manifest.json                 the zip's and the exe's sizes and SHA-256s, which the updater
                                  checks the download against

  -Exe packages an exe that is already built instead (no clone, no build), to try the packaging
  on a PC that has an A: drive. Such a zip is not a release: only the workflow's build updates
  itself.

.EXAMPLE
  .\tools\release\ci-build.ps1 -Version 0.3.0 -Msys D:\a\_temp\msys64\ucrt64
.EXAMPLE
  .\tools\release\ci-build.ps1 -Version 0.2.0 -Exe C:\Users\scott\.cargo-targets\battlesim\release\battlesim-gui.exe
#>
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$Msys = "C:\msys64\ucrt64",
    [string]$Exe
)

# Native tools write progress to stderr; exit codes are checked instead.
$ErrorActionPreference = "Continue"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root

function Check([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what failed (exit code $LASTEXITCODE)" }
}

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "the version '$Version' is not X.Y.Z" }
$msysRoot = Split-Path -Parent $Msys
$env:PATH = "$Msys\bin;$msysRoot\usr\bin;" + $env:PATH

if (-not $Exe) {
    if (Test-Path "A:\") { throw "A: exists already. This builds on a machine without it (the release workflow); pass -Exe to package an exe built here." }

    $deps = Join-Path (Split-Path -Parent $root) "deps"
    foreach ($line in Get-Content "$PSScriptRoot\deps.txt") {
        if ($line -match '^\s*(#|$)') { continue }
        $repo, $path, $commit = -split $line
        $dir = Join-Path $deps $path
        Write-Host "== $repo at $commit, as A:\$path =="
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        if (-not (Test-Path "$dir\.git")) {
            & git -C $dir init -q
            & git -C $dir remote add origin "https://github.com/$repo.git"
        }
        & git -C $dir fetch -q --depth 1 origin $commit
        Check "fetching $repo $commit"
        & git -C $dir checkout -q --force FETCH_HEAD
        Check "checking out $repo"
        & git -C $dir submodule update --init --recursive --depth 1 --jobs 8
        if ($LASTEXITCODE -ne 0) {
            # A shallow fetch of a submodule commit that is not a branch tip can be refused.
            & git -C $dir submodule update --init --recursive --jobs 8
            Check "fetching $repo's submodules"
        }
    }
    & subst A: $deps
    Check "making $deps the A: drive"

    $ss = "A:\Programs\supershuckie"
    Write-Host "== mGBA =="
    & cmake -G Ninja "$ss\mgba-rs\mgba" -B "$ss\build\mgba" -DLIBMGBA_ONLY=ON -DDISABLE_FRONTENDS=ON -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_COMPILER=gcc -DCMAKE_CXX_COMPILER=g++
    Check "mGBA configure"
    & cmake --build "$ss\build\mgba" -j
    Check "mGBA build"

    Write-Host "== melonDS =="
    # Applies Super Shuckie's patches (melonds-rs/patches) and builds build\melonDS\src\libcore.a.
    & "$ss\scripts\build-melonds.ps1" -BuildDir build/melonDS -Msys $Msys
    Check "melonDS build"
    Set-Location $root
    # The script leaves CC=gcc set; the Rust build compiles its C (SameBoy, the mGBA shim) the
    # way it does on the PC it was made on, with nothing set.
    Remove-Item Env:CC, Env:CXX -ErrorAction SilentlyContinue

    Write-Host "== version $Version =="
    $toml = Join-Path $root "Cargo.toml"
    $lines = [IO.File]::ReadAllLines($toml)
    $i = [Array]::FindIndex($lines, [Predicate[string]] { param($l) $l -match '^version\s*=' })
    if ($i -lt 0) { throw "Cargo.toml has no version line" }
    $lines[$i] = "version = `"$Version`""
    [IO.File]::WriteAllLines($toml, $lines)

    Write-Host "== Battle Simulator =="
    $env:BATTLESIM_RELEASE_BUILD = "1"
    $env:CARGO_TARGET_DIR = Join-Path (Split-Path -Parent $root) "target"
    & cargo build --release -p gui
    Check "the app's build"
    $Exe = Join-Path $env:CARGO_TARGET_DIR "release\battlesim-gui.exe"
}

if (-not (Test-Path $Exe)) { throw "$Exe is not there" }

Write-Host "== checking the exe runs on its own =="
$systemDllPrefixes = @(
    "api-ms-win-", "ADVAPI32", "AUTHZ", "bcrypt", "bcryptprimitives", "CFGMGR32", "combase", "comctl32", "comdlg32",
    "CRYPT32", "d2d1", "d3d11", "d3d12", "d3dcompiler", "dbghelp", "dnsapi", "DWrite", "dwmapi", "dxgi", "GDI32", "hid",
    "IMM32", "IPHLPAPI", "KERNEL32", "kernel32", "mswsock", "ncrypt", "NETAPI32", "normaliz", "ntdll", "ole32", "oleacc",
    "OLEAUT32", "OPENGL32", "powrprof", "propsys", "PSAPI", "RPCRT4", "Secur32", "SETUPAPI", "SHCORE", "SHELL32", "SHLWAPI",
    "uiautomationcore", "USER32", "USERENV", "UxTheme", "VERSION", "WINHTTP", "WINMM", "WINSPOOL", "windowscodecs", "WS2_32",
    "WTSAPI32"
)
$dllNames = & objdump -p $Exe | Select-String "DLL Name:\s+(\S+)" | ForEach-Object { $_.Matches[0].Groups[1].Value } | Select-Object -Unique
Check "reading the exe's imports"
$nonSystem = $dllNames | Where-Object { $name = $_; -not ($systemDllPrefixes | Where-Object { $name -like "$_*" }) }
if ($nonSystem) { throw "The exe needs DLLs Windows doesn't have, so it would not run on its own: $($nonSystem -join ', ')" }
Write-Host "Only Windows' own DLLs: $($dllNames -join ', ')"

Write-Host "== packaging =="
$out = Join-Path $root "dist-release"
Remove-Item -Recurse -Force $out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $out | Out-Null
$zipName = "battlesim-$Version-win.zip"
$zip = Join-Path $out $zipName
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$level = [IO.Compression.CompressionLevel]::Optimal
$archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
try {
    [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $Exe, "battlesim-gui.exe", $level)
    # The exe carries GPL-3.0 code (melonDS, Super Shuckie's patches): its text goes with it.
    $copying = "A:\Programs\supershuckie\COPYING"
    if (Test-Path $copying) { [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $copying, "COPYING.txt", $level) }
}
finally {
    $archive.Dispose()
}
$manifest = [ordered]@{
    format     = 1
    version    = $Version
    zip        = $zipName
    zip_size   = (Get-Item $zip).Length
    zip_sha256 = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    exe        = "battlesim-gui.exe"
    exe_size   = (Get-Item $Exe).Length
    exe_sha256 = (Get-FileHash $Exe -Algorithm SHA256).Hash.ToLowerInvariant()
}
[IO.File]::WriteAllText((Join-Path $out "manifest.json"), ($manifest | ConvertTo-Json))
Get-ChildItem $out | ForEach-Object { Write-Host ("{0} ({1:N1} MB)" -f $_.Name, ($_.Length / 1MB)) }

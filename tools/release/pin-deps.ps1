<#
.SYNOPSIS
  Pins tools/release/deps.txt to the commits checked out in A:\Programs\supershuckie and
  A:\pkmn_yellow_xp_router, so the next release builds against what this PC builds against.

.DESCRIPTION
  Run it before a release commit whenever either checkout has moved, and commit deps.txt with the
  release. It says what changed, and warns (exit code 1) when a checkout has uncommitted changes
  (the release builds without them) or is at a commit that isn't pushed (the release build can't
  fetch it). Changes inside Super Shuckie's submodules are not counted: its melonDS patches are
  applied there, and the release build applies them the same way.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\release\pin-deps.ps1
#>
$ErrorActionPreference = "Continue"
$file = Join-Path $PSScriptRoot "deps.txt"
$ok = $true
$out = foreach ($line in Get-Content $file) {
    if ($line -match '^\s*(#|$)') { $line; continue }
    $repo, $path, $old = -split $line
    $dir = Join-Path "A:\" $path
    $head = (& git -C $dir rev-parse HEAD | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or -not $head) { Write-Warning "${dir}: not a git checkout"; $ok = $false; $line; continue }
    # core.autocrlf=true: a checkout with CRLF endings is not "changed" to a git that would
    # check out LF (devkitPro's MSYS2 git, on PATH here, sees every file changed otherwise).
    $dirty = & git -c core.autocrlf=true -C $dir status --porcelain --ignore-submodules=dirty
    if ($dirty) {
        Write-Warning "$dir has uncommitted changes; a release builds without them:`n$($dirty -join "`n")"
        $ok = $false
    }
    $pushed = & git -C $dir branch -r --contains $head
    if (-not $pushed) {
        Write-Warning "$dir is at $head, which isn't on GitHub; push it, or the release build can't fetch it"
        $ok = $false
    }
    if ($head -ne $old) { Write-Host "${repo}: $old -> $head" } else { Write-Host "${repo}: unchanged ($head)" }
    "{0,-40} {1,-25} {2}" -f $repo, $path, $head
}
[IO.File]::WriteAllText($file, (([string[]]$out) -join "`n") + "`n")
if (-not $ok) { exit 1 }

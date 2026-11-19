# Prepare this shell for building hbstudio.
#
#   .\ops\env.ps1
#
# What it does:
#   1. Puts the cargo bin folder first on PATH (it is not on PATH on this machine).
#   2. Asserts that the toolchain is Rust 1.98.1 MSVC. The machine default is GNU, so without this
#      check the modules that do not use gpui would build and pass on the wrong toolchain silently.
#   3. Stops git from opening credential prompts.
#
# From 2026-11-18 to 2026-11-19 this script also limited the shell to two logical processors at the
# owner's request. The owner lifted that limit on 2026-11-19. Memory limits (-j 2) still apply:
# run cargo through tools\cargo.ps1 (two shared build slots, two jobs, disk check).
#
# Run it with the current folder inside your own worktree. The script refuses to start rustc in a
# folder that has no rustup override for the pinned toolchain.
#
# If a condition does not hold the script stops; it never repairs anything.
# How to repair: tools\README.md, section "Worktrees and hook" (ops\worktree.ps1 sets the override
# when it creates a package worktree).
# Environment variables are per process, so the changes stay in this shell without dot-sourcing.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

& {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (-not (Test-Path -LiteralPath (Join-Path $cargoBin 'cargo.exe'))) {
        throw "cargo.exe not found in $cargoBin"
    }
    if (($env:Path -split ';') -notcontains $cargoBin) {
        $env:Path = "$cargoBin;$env:Path"
    }
    if ($env:CARGO_TARGET_DIR) {
        throw "CARGO_TARGET_DIR is set ($env:CARGO_TARGET_DIR). Every worktree must use its own target folder."
    }
    if ($env:RUSTUP_TOOLCHAIN) {
        throw "RUSTUP_TOOLCHAIN is set ($env:RUSTUP_TOOLCHAIN). This repository selects the toolchain with a per-directory rustup override."
    }

    # rustc must not start before this check. In a folder that no override covers, rustup follows
    # the nearest rust-toolchain file with the machine default host (GNU) and begins installing
    # that toolchain. This happened once when the script ran from a cargo checkout folder.
    $here = (Get-Location).ProviderPath.TrimEnd('\')
    $wanted = '1.98.1-x86_64-pc-windows-msvc'
    $overrideRoots = @(& (Join-Path $cargoBin 'rustup.exe') override list | ForEach-Object {
        $parts = "$_" -split "`t"
        if ($parts.Count -eq 2 -and $parts[1].Trim() -eq $wanted) { $parts[0].Trim().TrimEnd('\') }
    })
    if ($LASTEXITCODE -ne 0) {
        throw "rustup override list failed (exit $LASTEXITCODE)"
    }
    $covered = $false
    foreach ($root in $overrideRoots) {
        if ($here -eq $root -or $here.StartsWith($root + '\', [System.StringComparison]::OrdinalIgnoreCase)) {
            $covered = $true
        }
    }
    if (-not $covered) {
        throw "No rustup override for $wanted covers this folder ($here). Run env.ps1 with the current folder inside your own worktree. rustc was not started."
    }

    $info = & (Join-Path $cargoBin 'rustc.exe') -vV
    if ($LASTEXITCODE -ne 0) {
        throw "rustc -vV failed (exit $LASTEXITCODE)"
    }
    $hostLine = @($info | Where-Object { $_ -like 'host:*' })[0]
    $releaseLine = @($info | Where-Object { $_ -like 'release:*' })[0]
    if ($hostLine -ne 'host: x86_64-pc-windows-msvc' -or $releaseLine -ne 'release: 1.98.1') {
        throw "Wrong toolchain ($releaseLine / $hostLine). This folder needs: rustup override set 1.98.1-x86_64-pc-windows-msvc"
    }

    $env:GIT_TERMINAL_PROMPT = '0'
    $env:GCM_INTERACTIVE = 'never'

    Write-Host "hbstudio env OK: $releaseLine, $hostLine, cwd=$((Get-Location).Path)"
}

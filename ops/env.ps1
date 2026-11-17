# Prepare this shell for building hbstudio.
#
#   .\ops\env.ps1
#
# What it does:
#   1. Puts the cargo bin folder first on PATH (it is not on PATH on this machine).
#   2. Asserts that the toolchain is Rust 1.98.1 MSVC. The machine default is GNU, so without this
#      check the modules that do not use gpui would build and pass on the wrong toolchain silently.
#   3. Stops git from opening credential prompts.
#   4. Limits this shell, and every process it starts (cargo, rustc, the linker, test binaries), to
#      two logical processors. The owner asked for this on 2026-11-18 because another program on this
#      machine needs the CPU. Child processes inherit the affinity mask of this shell.
#
# Run it with the current folder inside your own worktree. The script refuses to start rustc in a
# folder that has no rustup override for the pinned toolchain.
#
# If a condition does not hold the script stops; it never repairs anything.
# How to repair: docs\process\setup.md.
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

    # Logical processors 14 and 15. With SMT on, Windows numbers the two threads of one core next to
    # each other, so on this 8-core, 16-thread machine the mask is one physical core.
    $cpuMask = [int64]0xC000
    $self = [System.Diagnostics.Process]::GetCurrentProcess()
    $self.ProcessorAffinity = [IntPtr]$cpuMask
    $self.Refresh()
    if ([int64]$self.ProcessorAffinity -ne $cpuMask) {
        throw "Could not limit this shell to logical processors 14 and 15 (affinity is 0x$('{0:X}' -f [int64]$self.ProcessorAffinity))"
    }

    Write-Host "hbstudio env OK: $releaseLine, $hostLine, cpus=14,15, cwd=$((Get-Location).Path)"
}

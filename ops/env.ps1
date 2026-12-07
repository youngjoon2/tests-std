# Prepare this shell for building hbstudio.
#
#   .\ops\env.ps1
#
# What it does:
#   1. Puts the cargo bin folder first on PATH (it is not on PATH on the development PC).
#   2. Asserts that the toolchain is Rust 1.98.1 MSVC. A machine whose default host is GNU would
#      otherwise build the modules that do not use gpui, and pass their tests, on the wrong
#      toolchain silently.
#   3. Stops git from opening credential prompts.
#
# From 2026-11-18 to 2026-11-19 this script also limited the shell to two logical processors at the
# owner's request. The owner lifted that limit on 2026-11-19. In the multi-worktree arrangement of
# the development PC memory limits (-j 4) still apply: run cargo through tools\cargo.ps1 (two shared
# build slots, four jobs, disk check; tools\README.md, "Build tokens").
#
# Run it with the current folder inside the tree it belongs to (the folder above ops\, a clone, a
# worktree or a source bundle without .git). The toolchain comes from the tree's rust-toolchain.toml,
# which names it with its host; no rustup override is needed. The checks, in order:
#   - cargo.exe and rustup.exe are in %USERPROFILE%\.cargo\bin;
#   - CARGO_TARGET_DIR and RUSTUP_TOOLCHAIN are not set;
#   - the current folder is the tree's root or below it;
#   - rustup toolchain list (asked in the cargo bin folder) holds 1.98.1-x86_64-pc-windows-msvc:
#     rustup 1.29.3 refuses a toolchain file whose channel names a host tuple of a toolchain that is
#     not installed ("target tuple in channel name") and installs nothing for it, so the toolchain
#     comes first, from ops\setup.cmd apply;
#   - rustup show active-toolchain names 1.98.1-x86_64-pc-windows-msvc for the current folder
#     (asked with RUSTUP_AUTO_INSTALL=0, so rustup installs nothing while it answers);
#   - rustc -vV says release 1.98.1 and host x86_64-pc-windows-msvc.
# rustc does not start before the folder and rustup's answer are known to be right: in a folder
# outside the tree rustup follows whatever toolchain file or override is there and may begin
# installing that toolchain. This happened once when the script ran from a cargo checkout folder.
#
# If a condition does not hold the script stops; it never repairs anything (ops\setup.cmd says what
# to do). Environment variables are per process, so the changes stay in this shell without
# dot-sourcing.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

& {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (-not (Test-Path -LiteralPath (Join-Path $cargoBin 'cargo.exe'))) {
        throw "cargo.exe not found in $cargoBin"
    }
    if (-not (Test-Path -LiteralPath (Join-Path $cargoBin 'rustup.exe'))) {
        throw "rustup.exe not found in $cargoBin"
    }
    if (($env:Path -split ';') -notcontains $cargoBin) {
        $env:Path = "$cargoBin;$env:Path"
    }
    if ($env:CARGO_TARGET_DIR) {
        throw "CARGO_TARGET_DIR is set ($env:CARGO_TARGET_DIR). Every worktree must use its own target folder."
    }
    if ($env:RUSTUP_TOOLCHAIN) {
        throw "RUSTUP_TOOLCHAIN is set ($env:RUSTUP_TOOLCHAIN). This repository selects the toolchain with rust-toolchain.toml."
    }

    $wanted = '1.98.1-x86_64-pc-windows-msvc'
    $root = (Split-Path -Parent $PSScriptRoot).TrimEnd('\')
    $here = (Get-Location).ProviderPath.TrimEnd('\')
    $inside = $here.Equals($root, [StringComparison]::OrdinalIgnoreCase) -or $here.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)
    if (-not $inside) {
        throw "The current folder ($here) is not inside this tree ($root). Run env.ps1 with the current folder inside the tree. rustc was not started."
    }

    # The pinned toolchain must be installed: rustup refuses a toolchain file whose channel names a
    # host tuple of a toolchain that is not installed ("target tuple in channel name"), and installs
    # nothing for it. Asked in the cargo bin folder, where no toolchain file of the tree applies.
    Push-Location -LiteralPath $cargoBin
    try {
        $listed = @(& (Join-Path $cargoBin 'rustup.exe') toolchain list | ForEach-Object { @("$_" -split ' ')[0] })
        $listCode = $LASTEXITCODE
    } finally { Pop-Location }
    if ($listCode -ne 0) {
        throw "rustup toolchain list failed (exit $listCode). rustc was not started."
    }
    if ($listed -notcontains $wanted) {
        throw "The toolchain $wanted is not installed (rustup toolchain list). To do: ops\setup.cmd apply. rustc was not started."
    }

    # rustup's own answer for this folder, read as UTF-8 (paths may hold any character).
    $info = New-Object Diagnostics.ProcessStartInfo((Join-Path $cargoBin 'rustup.exe'), 'show active-toolchain')
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardOutputEncoding = New-Object Text.UTF8Encoding($false)
    $info.StandardErrorEncoding = New-Object Text.UTF8Encoding($false)
    $info.WorkingDirectory = $here
    $info.EnvironmentVariables['RUSTUP_AUTO_INSTALL'] = '0'
    $process = [Diagnostics.Process]::Start($info)
    try {
        $err = $process.StandardError.ReadToEndAsync()
        $out = $process.StandardOutput.ReadToEnd()
        $process.WaitForExit()
        $answer = @(($out + $err.Result) -split "`r?`n" | Where-Object { $_.Trim().Length -gt 0 })
    } finally { $process.Dispose() }
    $first = ''
    if ($answer.Count -gt 0) { $first = $answer[0].Trim() }
    $active = @($first -split ' ')[0]
    if ($active -cne $wanted) {
        throw "rustup show active-toolchain answers '$first' for this folder, not $wanted (the tree's rust-toolchain.toml names it). rustc was not started."
    }

    $versions = & (Join-Path $cargoBin 'rustc.exe') -vV
    if ($LASTEXITCODE -ne 0) {
        throw "rustc -vV failed (exit $LASTEXITCODE)"
    }
    $hostLine = @($versions | Where-Object { $_ -like 'host:*' })[0]
    $releaseLine = @($versions | Where-Object { $_ -like 'release:*' })[0]
    if ($hostLine -ne 'host: x86_64-pc-windows-msvc' -or $releaseLine -ne 'release: 1.98.1') {
        throw "Wrong toolchain ($releaseLine / $hostLine). This tree needs $wanted, which its rust-toolchain.toml names."
    }

    $env:GIT_TERMINAL_PROMPT = '0'
    $env:GCM_INTERACTIVE = 'never'

    Write-Host "hbstudio env OK: $releaseLine, $hostLine, cwd=$((Get-Location).Path)"
}

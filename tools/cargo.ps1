# Run cargo under the rules of the tree it lies in. Use it for every ad-hoc cargo command.
#
#   .\ops\env.ps1                       (once per shell, inside the tree)
#   .\tools\cargo.ps1 test -p hbs_text --all-features
#   .\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\cargo.ps1 clippy -p hbs_text -- -D warnings
#
# Quote the separator ('--') when calling the script from a PowerShell prompt: PowerShell removes a
# bare -- before a script sees it. Through powershell -File it arrives unchanged.
#
# In the multi-worktree arrangement of the development PC (details in tools\README.md, "Build
# tokens"): the tree is a git repository whose common git folder is a folder named .git, held by a
# folder named hbstudio (the integration tree) with a folder named hbstudio-wt beside it (names
# compared without letter case). There it keeps the build-token rules:
#   - takes one of the two build slots shared by all worktrees (waits up to 60 minutes and says who
#     holds them), refuses when the worktree's drive has less than 30 GB free, releases on exit;
#     while it holds the slot, ending this process (also without its process tree) ends cargo;
#   - forces four jobs: inserts "-j 4" for building subcommands and refuses any other -j value;
#   - runs with CARGO_INCREMENTAL=0, like the gate, so ad-hoc and gate builds share artifacts;
#   - subcommands that never compile (fmt, metadata, tree, deny, clean, ...) run without a slot.
# Anywhere else (a clone in a folder of any name, on any branch, or a source bundle without .git)
# it says so in one line and runs cargo with the arguments as given: no slot, no disk check, and
# cargo's own number of jobs for the PC. There it refuses only what would build with another
# toolchain or into another folder: no arguments, a +toolchain first argument, CARGO_TARGET_DIR or
# RUSTUP_TOOLCHAIN set.
# The exit code is cargo's; a refusal prints "[cargo.ps1] REFUSED: <reason>" and exits 2.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'lib\tokens.ps1')

function Get-Arrangement([string]$Tree) {
    # Whether the tree $Tree belongs to the multi-worktree arrangement: Arranged, the slot folder
    # (LockDir, <git common dir>\hbs-build-tokens, as Get-HbsTokenDir names it) and, when it does
    # not, Why. Only a tree with .git in it is a repository; git is not asked about any other.
    if (-not (Test-Path -LiteralPath (Join-Path $Tree '.git'))) {
        return [pscustomobject]@{ Arranged = $false; LockDir = $null; Why = 'this tree has no .git' }
    }
    $lockDir = Get-HbsTokenDir $Tree
    $common = Split-Path -Parent $lockDir
    $main = Split-Path -Parent $common
    $why = $null
    if (-not [string]::Equals((Split-Path -Leaf $common), '.git', [StringComparison]::OrdinalIgnoreCase)) {
        $why = "its common git folder $common is not a folder named .git"
    } elseif (-not [string]::Equals((Split-Path -Leaf $main), 'hbstudio', [StringComparison]::OrdinalIgnoreCase)) {
        $why = "its main working tree $main is not a folder named hbstudio"
    } elseif (-not (Test-Path -LiteralPath (Join-Path (Split-Path -Parent $main) 'hbstudio-wt') -PathType Container)) {
        $why = "no folder hbstudio-wt lies beside its main working tree $main"
    }
    return [pscustomobject]@{ Arranged = ($null -eq $why); LockDir = $lockDir; Why = $why }
}

try {
    $arguments = [string[]]$args
    $worktree = (Get-Location).ProviderPath
    $layout = Get-Arrangement (Split-Path -Parent $PSScriptRoot)
    if ($layout.Arranged) {
        $code = Invoke-HbsCargo -Arguments $arguments -LockDir $layout.LockDir -Worktree $worktree -AllowFailure
        exit $code
    }
    if ($arguments.Count -eq 0) { throw 'No cargo arguments given.' }
    if ($arguments[0].StartsWith('+')) { throw "Toolchain overrides ($($arguments[0])) are not allowed; the tree's rust-toolchain.toml selects the toolchain." }
    if ($env:CARGO_TARGET_DIR) { throw "CARGO_TARGET_DIR is set ($env:CARGO_TARGET_DIR); the tree builds into its own target folder." }
    if ($env:RUSTUP_TOOLCHAIN) { throw "RUSTUP_TOOLCHAIN is set ($env:RUSTUP_TOOLCHAIN); the tree's rust-toolchain.toml selects the toolchain." }
    $cargo = @(Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue)
    if ($cargo.Count -eq 0) { throw 'cargo is not on PATH; run .\ops\env.ps1 in this shell first.' }
} catch {
    Write-Host "[cargo.ps1] REFUSED: $($_.Exception.Message)"
    exit 2
}
Write-Host "[cargo.ps1] not the multi-worktree arrangement ($($layout.Why)): cargo runs as given, with no build slot, no disk check and cargo's own jobs"
Write-Host ('> cargo ' + ($arguments -join ' '))
# Native stderr turns into error records when a caller redirects streams; they must not stop this
# script (the same reason as in Invoke-HbsCargo).
$ErrorActionPreference = 'Continue'
& $cargo[0].Source @arguments
exit $LASTEXITCODE

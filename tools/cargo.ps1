# Run cargo under the build-token rules. Use it for every ad-hoc cargo command.
#
#   .\ops\env.ps1                       (once per shell, inside your worktree)
#   .\tools\cargo.ps1 test -p hbs_text --all-features
#   .\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\cargo.ps1 clippy -p hbs_text -- -D warnings
#
# Quote the separator ('--') when calling the script from a PowerShell prompt: PowerShell removes a
# bare -- before a script sees it. Through powershell -File it arrives unchanged.
#
# What it does (details in tools\README.md, "Build tokens"):
#   - takes one of the two build slots shared by all worktrees (waits up to 60 minutes and says who
#     holds them), refuses when the worktree's drive has less than 30 GB free, releases on exit;
#     while it holds the slot, ending this process (also without its process tree) ends cargo;
#   - forces two jobs: inserts "-j 2" for building subcommands and refuses any other -j value;
#   - runs with CARGO_INCREMENTAL=0, like the gate, so ad-hoc and gate builds share artifacts;
#   - subcommands that never compile (fmt, metadata, tree, deny, clean, ...) run without a slot.
# The exit code is cargo's exit code.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'lib\tokens.ps1')

try {
    $worktree = (Get-Location).ProviderPath
    $lockDir = Get-HbsTokenDir (Split-Path -Parent $PSScriptRoot)
    $code = Invoke-HbsCargo -Arguments ([string[]]$args) -LockDir $lockDir -Worktree $worktree -AllowFailure
    exit $code
} catch {
    Write-Host "[cargo.ps1] REFUSED: $($_.Exception.Message)"
    exit 2
}

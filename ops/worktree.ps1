# Package worktrees for the lead (tools\README.md, "Worktrees and hook").
#
#   ops\worktree.ps1 -Action Add    -Lane n1 -Package S1-3 -Base <40-hex>   new worktree on a new branch
#   ops\worktree.ps1 -Action Switch -Lane g1 -Package S2-1 -Base <40-hex>   reuse a clean warm worktree
#   ops\worktree.ps1 -Action Remove -Lane n1                                remove a clean worktree
#   ops\worktree.ps1 -Action Hook                                           install ops\hooks\pre-commit
#   add -DryRun to print what would run without changing anything.
#
# Layout: the integration tree is the main working tree of the repository (D:\hbstudio). Package
# worktrees live in the sibling folder hbstudio-wt: n<digits> for crates without gpui (lane N,
# throwaway), g<digits> for gpui crates (lane G, kept warm, at most two). Each commits only on its
# branch pkg/<package id>. A worktree must never sit inside the integration tree: cargo merges
# .cargo configuration from parent folders.
#
# Toolchain: rust-toolchain.toml names the whole toolchain, host included, so rustup picks it in
# any folder of a tree whose file says so. A lane may start at a base commit from before that file
# named the host (it named only the version, and rustup took the machine default host, GNU, for
# it), so Add still pins each lane with
#   rustup override set <channel of rust-toolchain.toml beside this script> --path <worktree>
# and then checks rustc -vV inside the worktree. Remove unsets that override. The override is a
# rule of this arrangement only; a clone or a source bundle needs none.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][ValidateSet('Add', 'Switch', 'Remove', 'Hook')][string]$Action,
    [string]$Lane,
    [string]$Package,
    [string]$Base,
    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'tools\lib\tokens.ps1')
$MaxWarmLanes = 2
$HostTriple = 'x86_64-pc-windows-msvc'

function Invoke-Git([string[]]$Arguments) {
    $lines = @(& git @Arguments)
    if ($LASTEXITCODE -ne 0) { throw "git $($Arguments -join ' ') failed (exit $LASTEXITCODE)" }
    return $lines
}

function Test-Git([string[]]$Arguments) {
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & git @Arguments 2>&1 | Out-Null
        return ($LASTEXITCODE -eq 0)
    } finally { $ErrorActionPreference = $previous }
}

function Invoke-Step([string]$Program, [string[]]$Arguments) {
    # Show only the program's file name: rustup's full path lies in the user profile.
    Write-Host ("> {0} {1}" -f [IO.Path]::GetFileNameWithoutExtension($Program), ($Arguments -join ' '))
    if ($DryRun) { return }
    & $Program @Arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "$Program failed (exit $LASTEXITCODE)" }
}

function Get-Rustup {
    $command = Get-Command rustup -ErrorAction SilentlyContinue
    if ($null -eq $command) { throw 'rustup is not on PATH; run .\ops\env.ps1 in this shell first.' }
    return $command.Source
}

try {
    $repo = Split-Path -Parent $PSScriptRoot
    $common = [IO.Path]::GetFullPath(@(Invoke-Git @('-C', $repo, 'rev-parse', '--path-format=absolute', '--git-common-dir'))[0])
    $main = Split-Path -Parent $common
    $wtRoot = Join-Path (Split-Path -Parent $main) 'hbstudio-wt'

    if ($Action -eq 'Hook') {
        $source = Join-Path $repo 'ops\hooks\pre-commit'
        $target = Join-Path $common 'hooks\pre-commit'
        $same = (Test-Path -LiteralPath $target) -and
            ([IO.File]::ReadAllText($source) -ceq [IO.File]::ReadAllText($target))
        if ($same) { Write-Host "[worktree] hook already installed: $target"; exit 0 }
        Write-Host "> copy $source -> $target"
        if (-not $DryRun) { Copy-Item -LiteralPath $source -Destination $target -Force }
        Write-Host '[worktree] hook installed'
        exit 0
    }

    if ($Lane -notmatch '^[ng][0-9]{1,3}$') { throw "-Lane must be n<digits> (lane N) or g<digits> (lane G), got '$Lane'." }
    $path = Join-Path $wtRoot $Lane
    $listing = @(Invoke-Git @('-C', $main, 'worktree', 'list', '--porcelain'))
    $existing = @($listing | Where-Object { $_ -like 'worktree *' } | ForEach-Object { [IO.Path]::GetFullPath($_.Substring(9)).TrimEnd('\') })
    $registered = $existing -contains $path

    if ($Action -eq 'Remove') {
        if (-not $registered) { throw "No worktree is registered at $path." }
        $status = @(Invoke-Git @('-C', $path, 'status', '--porcelain', '--untracked-files=all'))
        if ($status.Count -gt 0) { throw "Worktree $path is not clean ($($status.Count) entries); commit or discard first. Nothing removed." }
        # Unset the override while the folder still exists (rustup resolves the path).
        Invoke-Step (Get-Rustup) @('override', 'unset', '--path', $path)
        Invoke-Step 'git' @('-C', $main, 'worktree', 'remove', $path)
        Write-Host "[worktree] removed $path; its branch is kept"
        exit 0
    }

    if ($Package -notmatch '^[A-Za-z0-9][A-Za-z0-9._-]*$') { throw "-Package must be a package id like S1-3, got '$Package'." }
    if ($Base -notmatch '^[0-9a-f]{40}$') { throw "-Base must be a full 40-digit lowercase commit id, got '$Base'." }
    if (-not (Test-Git @('-C', $main, 'cat-file', '-e', ($Base + '^{commit}')))) { throw "Base $Base is not a commit in $main." }
    $branch = "pkg/$Package"
    if (Test-Git @('-C', $main, 'show-ref', '--verify', '--quiet', "refs/heads/$branch")) { throw "Branch $branch already exists." }
    $channel = [regex]::Match([IO.File]::ReadAllText((Join-Path $repo 'rust-toolchain.toml')), '(?m)^channel\s*=\s*"([^"]+)"').Groups[1].Value
    if (-not $channel) { throw 'Cannot read the toolchain channel from rust-toolchain.toml.' }
    $named = [regex]::Match($channel, '^(?<release>[0-9]+\.[0-9]+\.[0-9]+)-' + [regex]::Escape($HostTriple) + '$')
    if (-not $named.Success) { throw "rust-toolchain.toml names the toolchain '$channel'; this script needs <version>-$HostTriple." }
    $toolchain = $channel
    $release = $named.Groups['release'].Value
    $free = Assert-HbsFreeSpace $wtRoot ([int64]$HbsTokenMinFreeGB * 1GB)
    Write-Host ("[worktree] free space {0}" -f (Format-HbsGB $free))

    if ($Action -eq 'Add') {
        if ($registered -or (Test-Path -LiteralPath $path)) { throw "$path already exists; use -Action Switch for a warm lane or remove it first." }
        if ($Lane.StartsWith('g')) {
            $warm = @($existing | Where-Object { (Split-Path -Parent $_) -eq $wtRoot -and (Split-Path -Leaf $_) -match '^g[0-9]+$' })
            if ($warm.Count -ge $MaxWarmLanes) { throw "Lane G already has $($warm.Count) worktrees ($($warm -join ', ')); at most $MaxWarmLanes. Reuse one with -Action Switch." }
        }
        Invoke-Step 'git' @('-C', $main, 'worktree', 'add', '-b', $branch, $path, $Base)
        Invoke-Step (Get-Rustup) @('override', 'set', $toolchain, '--path', $path)
    } else {
        if (-not $registered) { throw "No worktree is registered at $path; use -Action Add." }
        $status = @(Invoke-Git @('-C', $path, 'status', '--porcelain', '--untracked-files=all'))
        if ($status.Count -gt 0) { throw "Worktree $path is not clean ($($status.Count) entries); nothing switched." }
        Invoke-Step 'git' @('-C', $path, 'switch', '-c', $branch, $Base)
    }

    if (-not $DryRun) {
        Push-Location -LiteralPath $path
        try {
            $info = (@(& rustc -vV) -join "`n")
            if ($LASTEXITCODE -ne 0) { throw "rustc -vV failed in $path" }
        } finally { Pop-Location }
        $releaseLine = [regex]::Match($info, '(?m)^release: (.+)$').Groups[1].Value
        $hostLine = [regex]::Match($info, '(?m)^host: (.+)$').Groups[1].Value
        if ($releaseLine -ne $release -or $hostLine -ne $HostTriple) {
            throw "Toolchain in $path is $releaseLine / $hostLine; expected $release / $HostTriple. Check: rustup override list"
        }
        Write-Host "[worktree] toolchain in ${path}: $releaseLine / $hostLine"
    }
    Write-Host "[worktree] $Action done: $path on $branch at $Base$(if ($DryRun) { ' (dry run)' })"
    exit 0
} catch {
    Write-Host "[worktree] REFUSED: $($_.Exception.Message)"
    exit 1
}

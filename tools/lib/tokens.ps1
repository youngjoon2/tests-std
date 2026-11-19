# Build tokens: at most two cargo-running jobs at once across all worktrees of this repository.
# Dot-source this file; tools/gate.ps1 and tools/cargo.ps1 use it. Keep it ASCII only.
#
# A token is a slot file  <git common dir>/hbs-build-tokens/slot-<n>.lock  created with
# CreateNew and held open with DeleteOnClose for as long as cargo runs. When the owner
# process ends for any reason, Windows closes the handle and deletes the file. A slot
# file whose recorded owner (process id plus start time) is gone is stale and removed.
# The holder shares Read only, so a live slot cannot be deleted by a mistaken stale check.
# Before a slot is granted, the free space of the drive that holds the worktree is checked.

Set-StrictMode -Version Latest

$script:HbsTokenSlots = 2
$script:HbsTokenMinFreeGB = 30
$script:HbsTokenTimeoutMinutes = 60
$script:HbsCargoJobs = 2
$script:HbsCargoExitCode = $null
# Subcommands that never compile run without a token (they still get CARGO_BUILD_JOBS=2).
$script:HbsNoTokenSubcommands = @('fmt', 'metadata', 'tree', 'deny', 'locate-project', 'pkgid',
    'version', 'help', 'verify-project', 'read-manifest', 'generate-lockfile', 'update', 'fetch',
    'clean', 'search', 'config')
# Subcommands that accept -j; the wrapper inserts "-j 2" when the caller did not pass it.
$script:HbsJobsSubcommands = @('build', 'b', 'check', 'c', 'test', 't', 'clippy', 'run', 'r',
    'bench', 'doc', 'd', 'rustc', 'rustdoc', 'fix')

function Get-HbsTokenDir([string]$RepoPath) {
    $common = @(& git -C $RepoPath rev-parse --path-format=absolute --git-common-dir)
    if ($LASTEXITCODE -ne 0 -or $common.Count -ne 1) {
        throw "Cannot find the git common directory of $RepoPath (git rev-parse failed)."
    }
    return Join-Path ([IO.Path]::GetFullPath($common[0])) 'hbs-build-tokens'
}

function Get-HbsFreeBytes([string]$Path) {
    $root = [IO.Path]::GetPathRoot([IO.Path]::GetFullPath($Path))
    return [int64](New-Object IO.DriveInfo($root)).AvailableFreeSpace
}

function Format-HbsGB([int64]$Bytes) {
    return ('{0:N1} GB' -f ($Bytes / 1GB))
}

function Assert-HbsFreeSpace([string]$Path, [int64]$MinFreeBytes) {
    $free = Get-HbsFreeBytes $Path
    $root = [IO.Path]::GetPathRoot([IO.Path]::GetFullPath($Path))
    if ($free -lt $MinFreeBytes) {
        throw ("Free space on {0} is {1}, below the {2} threshold. No build started. Free space first (for example cargo clean in an idle worktree)." -f
            $root, (Format-HbsGB $free), (Format-HbsGB $MinFreeBytes))
    }
    return $free
}

function Read-HbsSlotOwner([string]$Path) {
    # The holder has write and delete access; a reader must share both.
    try {
        $stream = New-Object IO.FileStream($Path, [IO.FileMode]::Open, [IO.FileAccess]::Read,
            ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    } catch {
        return $null
    }
    try {
        $reader = New-Object IO.StreamReader($stream, (New-Object Text.UTF8Encoding($false)))
        $text = $reader.ReadToEnd()
    } finally {
        $stream.Dispose()
    }
    if ([string]::IsNullOrWhiteSpace($text)) { return $null }
    try { return ($text | ConvertFrom-Json) } catch { return $null }
}

function Test-HbsOwnerAlive($Owner) {
    if ($null -eq $Owner -or -not $Owner.PSObject.Properties['pid']) { return $false }
    $process = Get-Process -Id ([int]$Owner.pid) -ErrorAction SilentlyContinue
    if ($null -eq $process) { return $false }
    try {
        $start = $process.StartTime.ToUniversalTime().Ticks
    } catch {
        # Start time not readable: assume the recorded owner is alive.
        return $true
    }
    return ([string]$start -eq [string]$Owner.start)
}

function Get-HbsSlotState([string]$Path) {
    # Returns 'free', 'busy' (with owner) or 'stale' (with owner, possibly null).
    if (-not (Test-Path -LiteralPath $Path)) { return [pscustomobject]@{ State = 'free'; Owner = $null } }
    $owner = Read-HbsSlotOwner $Path
    if ($null -eq $owner) {
        # Being written or deleted right now, or unreadable: treat as busy for this round,
        # unless the file is old enough that no writer can still be in progress.
        $age = (Get-Date) - (Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue).LastWriteTime
        if ($null -ne $age -and $age.TotalSeconds -gt 30) { return [pscustomobject]@{ State = 'stale'; Owner = $null } }
        return [pscustomobject]@{ State = 'busy'; Owner = $null }
    }
    if (Test-HbsOwnerAlive $owner) { return [pscustomobject]@{ State = 'busy'; Owner = $owner } }
    return [pscustomobject]@{ State = 'stale'; Owner = $owner }
}

function Format-HbsOwner($Owner) {
    if ($null -eq $Owner) { return 'owner unknown' }
    return ('pid {0}, worktree {1}, since {2}: {3}' -f $Owner.pid, $Owner.worktree, $Owner.acquired, $Owner.command)
}

function Enter-HbsBuildToken {
    param(
        [Parameter(Mandatory = $true)][string]$LockDir,
        [Parameter(Mandatory = $true)][string]$Worktree,
        [string]$Command = '',
        [int]$Slots = $script:HbsTokenSlots,
        [int64]$MinFreeBytes = ([int64]$script:HbsTokenMinFreeGB * 1GB),
        [int]$TimeoutSeconds = ($script:HbsTokenTimeoutMinutes * 60),
        [int]$PollSeconds = 2
    )
    [void][IO.Directory]::CreateDirectory($LockDir)
    $me = Get-Process -Id $PID
    $owner = [ordered]@{
        pid = $PID
        start = [string]$me.StartTime.ToUniversalTime().Ticks
        worktree = $Worktree
        acquired = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ss')
        command = $Command
    }
    $payload = (New-Object Text.UTF8Encoding($false)).GetBytes(($owner | ConvertTo-Json -Compress))
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    $announced = $false
    $lastNotice = Get-Date
    while ($true) {
        $free = Assert-HbsFreeSpace $Worktree $MinFreeBytes
        $holders = @()
        for ($n = 1; $n -le $Slots; $n++) {
            $path = Join-Path $LockDir ("slot-$n.lock")
            $state = Get-HbsSlotState $path
            if ($state.State -eq 'stale') {
                Write-Host ("[tokens] removing stale slot-{0} ({1})" -f $n, (Format-HbsOwner $state.Owner))
                try { [IO.File]::Delete($path) } catch { }
            } elseif ($state.State -eq 'busy') {
                $holders += ("slot-{0}: {1}" -f $n, (Format-HbsOwner $state.Owner))
                continue
            }
            try {
                # Share Read only: others can read the owner, nobody can delete a live slot.
                $stream = New-Object IO.FileStream($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write,
                    [IO.FileShare]::Read, 4096, [IO.FileOptions]::DeleteOnClose)
            } catch [IO.IOException] {
                $holders += ("slot-{0}: just taken" -f $n)
                continue
            } catch [UnauthorizedAccessException] {
                # Delete pending: a previous holder is going away.
                $holders += ("slot-{0}: being released" -f $n)
                continue
            }
            $stream.Write($payload, 0, $payload.Length)
            $stream.Flush()
            Write-Host ("[tokens] slot-{0} of {1} taken; free space {2}" -f $n, $Slots, (Format-HbsGB $free))
            return [pscustomobject]@{ Stream = $stream; Path = $path; Slot = $n }
        }
        $now = Get-Date
        if ($now -ge $deadline) {
            throw ("No build slot became free within {0} s. Holders: {1}" -f $TimeoutSeconds, ($holders -join '; '))
        }
        if (-not $announced -or ($now - $lastNotice).TotalSeconds -ge 60) {
            Write-Host ("[tokens] waiting for a build slot (up to {0} s). Holders: {1}" -f $TimeoutSeconds, ($holders -join '; '))
            $announced = $true
            $lastNotice = $now
        }
        Start-Sleep -Seconds $PollSeconds
    }
}

function Exit-HbsBuildToken($Token) {
    if ($null -ne $Token -and $null -ne $Token.Stream) {
        $Token.Stream.Dispose()
        $Token.Stream = $null
    }
}

function Get-HbsCargoPlan([string[]]$Arguments) {
    # Returns the arguments to run, whether a token is needed, and the subcommand.
    $arguments = @($Arguments)
    if ($arguments.Count -eq 0) { throw 'No cargo arguments given.' }
    foreach ($argument in $arguments) {
        if ($argument.StartsWith('+')) { throw "Toolchain overrides ($argument) are not allowed; the worktree's rustup override selects the toolchain." }
    }
    $index = -1
    for ($k = 0; $k -lt $arguments.Count; $k++) {
        if (-not $arguments[$k].StartsWith('-')) { $index = $k; break }
        if ($arguments[$k] -in @('-V', '--version', '-h', '--help', '--list')) { break }
    }
    $sub = ''
    if ($index -ge 0) { $sub = $arguments[$index] }
    $needsToken = -not ($index -lt 0 -or $script:HbsNoTokenSubcommands -contains $sub)
    $hasJobs = $false
    $stop = $arguments.Count
    $separator = [Array]::IndexOf($arguments, '--')
    if ($separator -ge 0) { $stop = $separator }
    for ($k = 0; $k -lt $stop; $k++) {
        $a = $arguments[$k]
        $value = $null
        if ($a -eq '-j' -or $a -eq '--jobs') {
            if ($k + 1 -lt $stop) { $value = $arguments[$k + 1] }
        } elseif ($a -match '^(?:-j|--jobs=)(.+)$') {
            $value = $Matches[1]
        } else { continue }
        if ($value -ne [string]$script:HbsCargoJobs) {
            throw "Cargo jobs are fixed at $($script:HbsCargoJobs) on this PC; got '$a $value'."
        }
        $hasJobs = $true
    }
    if (-not $hasJobs -and $script:HbsJobsSubcommands -contains $sub) {
        $before = @()
        if ($index -ge 0) { $before = @($arguments[0..$index]) }
        $after = @()
        if ($index + 1 -lt $arguments.Count) { $after = @($arguments[($index + 1)..($arguments.Count - 1)]) }
        $arguments = @($before + @('-j', [string]$script:HbsCargoJobs) + $after)
    }
    return [pscustomobject]@{ Arguments = $arguments; NeedsToken = $needsToken; Subcommand = $sub }
}

function Invoke-HbsCargo {
    # Runs cargo with the token rules. -Capture returns stdout lines instead of printing them;
    # stderr always goes to the host. Throws when cargo exits non-zero (unless -AllowFailure).
    # The exit code is also left in $script:HbsCargoExitCode (for -Capture -AllowFailure).
    # PowerShell 5.1 turns native stderr into error records whenever any caller redirects
    # streams, which would stop a script under ErrorActionPreference=Stop; so stderr is merged
    # here explicitly, with the preference relaxed, and each record is printed as its text.
    param(
        [Parameter(Mandatory = $true)][AllowEmptyCollection()][string[]]$Arguments,
        [Parameter(Mandatory = $true)][string]$LockDir,
        [Parameter(Mandatory = $true)][string]$Worktree,
        [switch]$Capture,
        [switch]$AllowFailure
    )
    if ($env:CARGO_TARGET_DIR) { throw "CARGO_TARGET_DIR is set ($env:CARGO_TARGET_DIR); every worktree builds into its own target folder." }
    if ($env:RUSTUP_TOOLCHAIN) { throw "RUSTUP_TOOLCHAIN is set ($env:RUSTUP_TOOLCHAIN); the rustup override selects the toolchain." }
    $plan = Get-HbsCargoPlan $Arguments
    $env:CARGO_BUILD_JOBS = [string]$script:HbsCargoJobs
    $env:CARGO_INCREMENTAL = '0'
    $token = $null
    if ($plan.NeedsToken) {
        $token = Enter-HbsBuildToken -LockDir $LockDir -Worktree $Worktree -Command ('cargo ' + ($plan.Arguments -join ' '))
    }
    $previous = $ErrorActionPreference
    try {
        Write-Host ('> cargo ' + ($plan.Arguments -join ' '))
        $ErrorActionPreference = 'Continue'
        $lines = @(& cargo @($plan.Arguments) 2>&1 | ForEach-Object {
            if ($_ -is [Management.Automation.ErrorRecord]) { Write-Host $_.Exception.Message }
            elseif ($Capture) { [string]$_ }
            else { Write-Host ([string]$_) }
        })
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
        Exit-HbsBuildToken $token
    }
    $script:HbsCargoExitCode = $code
    if ($code -ne 0 -and -not $AllowFailure) { throw "cargo $($plan.Subcommand) failed (exit $code)" }
    if ($Capture) { return $lines }
    return $code
}

# Build tokens: at most two cargo-running jobs at once across all worktrees of this repository.
# Dot-source this file; tools/gate.ps1 and tools/cargo.ps1 use it. Keep it ASCII only.
#
# A token is a slot file  <git common dir>/hbs-build-tokens/slot-<n>.lock  created with
# CreateNew and held open with DeleteOnClose for as long as cargo runs. When the owner
# process ends for any reason, Windows closes the handle and deletes the file. A slot
# file whose recorded owner (process id plus start time) is gone is stale and removed.
# The holder shares Read only, so a live slot cannot be deleted by a mistaken stale check.
# Before a slot is granted, the free space of the drive that holds the worktree is checked.
#
# The slot file belongs to the PowerShell process that holds it, but the build runs in its
# children. When it first takes a slot, that process puts itself into a job object
# (lib\TokenNative.cs) and stays in it until it ends, so every process it starts from then on is in
# the job, in a build or not. While it holds a slot, the job ends every process in it when the
# holder ends; after its last slot is released that flag is cleared, and the next slot sets it
# again. So a holder killed without its process tree (a tool's time limit, Stop-Process) takes
# cargo and the compilers with it, and no build runs on after its slot file is gone.
#
# Slot files appear and disappear at any moment (other processes take and release slots), so a
# slot file is opened once per look and every answer comes from that open: a file that vanishes
# meanwhile makes the slot free or busy for this round, never an error.
#
# tools\cargo.cmd keeps the same rules for cmd.exe with its own helper (class CargoCmd in
# lib\TokenNative.cs, compiled with HBS_CARGO_EXE): the same slot files, owner record, stale rules,
# job object and cargo plan, so holders of both sides share the two slots. The values below are
# written there too; tools\test-gate.ps1 checks that both are the same.

Set-StrictMode -Version Latest

$script:HbsTokenNativeSource = Join-Path $PSScriptRoot 'TokenNative.cs'
$script:HbsTokenSlots = 2
$script:HbsTokenMinFreeGB = 30
$script:HbsTokenTimeoutMinutes = 60
$script:HbsCargoJobs = 4
$script:HbsCargoExitCode = $null
# Subcommands that never compile run without a token (they still get CARGO_BUILD_JOBS=4).
$script:HbsNoTokenSubcommands = @('fmt', 'metadata', 'tree', 'deny', 'locate-project', 'pkgid',
    'version', 'help', 'verify-project', 'read-manifest', 'generate-lockfile', 'update', 'fetch',
    'clean', 'search', 'config')
# Subcommands that accept -j; the wrapper inserts "-j 4" when the caller did not pass it.
$script:HbsJobsSubcommands = @('build', 'b', 'check', 'c', 'test', 't', 'clippy', 'run', 'r',
    'bench', 'doc', 'd', 'rustc', 'rustdoc', 'fix')

function Get-HbsTokenDir([string]$RepoPath) {
    # git's answer is read as UTF-8 whatever the console's code page, as the helper of
    # tools\cargo.cmd reads it, so that both sides name the same folder also when the repository's
    # path is not ASCII (native output is otherwise decoded with the console's code page).
    $git = @(Get-Command git -CommandType Application -ErrorAction SilentlyContinue)
    if ($git.Count -eq 0) { throw "Cannot find the git common directory of $RepoPath (git is not on PATH)." }
    $repo = $RepoPath
    if ($repo.EndsWith('\')) { $repo += '.' }
    $info = New-Object Diagnostics.ProcessStartInfo($git[0].Source, ('-C "' + $repo + '" rev-parse --path-format=absolute --git-common-dir'))
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.StandardOutputEncoding = New-Object Text.UTF8Encoding($false)
    $process = [Diagnostics.Process]::Start($info)
    try {
        $output = $process.StandardOutput.ReadToEnd()
        $process.WaitForExit()
        $common = @($output -split "`r?`n" | Where-Object { $_.Length -gt 0 })
        if ($process.ExitCode -ne 0 -or $common.Count -ne 1) {
            throw "Cannot find the git common directory of $RepoPath (git rev-parse failed)."
        }
    } finally { $process.Dispose() }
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

function ConvertTo-HbsSlotOwner([string]$Text) {
    # The owner record Enter-HbsBuildToken writes, or $null for anything else (empty, partly
    # written, not JSON, fields missing).
    if ([string]::IsNullOrWhiteSpace($Text)) { return $null }
    try {
        $record = ConvertFrom-Json -InputObject $Text -ErrorAction Stop
    } catch [ArgumentException] {
        return $null
    }
    if ($null -eq $record) { return $null }
    foreach ($name in @('pid', 'start', 'worktree', 'acquired', 'command')) {
        if ($null -eq $record.PSObject.Properties[$name]) { return $null }
    }
    $id = 0
    if (-not [int]::TryParse([string]$record.pid, [ref]$id)) { return $null }
    return $record
}

function Read-HbsSlotFile([string]$Path) {
    # Opens the slot file once. Kind:
    #   missing    there is no slot file (it may have vanished a moment ago);
    #   releasing  its holder has closed it and Windows deletes it when the last reader closes it
    #              (delete pending: it cannot be opened, nor created anew);
    #   locked     it cannot be opened for reading right now;
    #   read       Owner = the owner record or $null, Written = its last write time (UTC).
    # The holder has write and delete access; a reader must share both.
    # A failed open is sorted by the exception's type in one catch clause. Windows PowerShell 5.1 runs
    # a try with three or more catch clauses rightly only while it interprets the function: after 32
    # calls it compiles it on another thread, and the compiled form runs an earlier clause for a match
    # on the third clause or a later one. With a clause per type, a slot being released (the
    # UnauthorizedAccessException of a delete-pending file) then ran the DirectoryNotFoundException
    # clause and counted as free, and a locked file ran the releasing clause. Two clauses run rightly;
    # the gate's format stage checks that no try in a script under tools\ or ops\ has more.
    $share = [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete
    try {
        $stream = [IO.File]::Open($Path, [IO.FileMode]::Open, [IO.FileAccess]::Read, $share)
    } catch {
        $failure = $_.Exception
        if ($failure -is [Management.Automation.MethodInvocationException] -and $null -ne $failure.InnerException) { $failure = $failure.InnerException }
        if ($failure -is [IO.FileNotFoundException] -or $failure -is [IO.DirectoryNotFoundException]) { $kind = 'missing' }
        elseif ($failure -is [UnauthorizedAccessException]) { $kind = 'releasing' }
        elseif ($failure -is [IO.IOException]) { $kind = 'locked' }
        else { throw }
        return [pscustomobject]@{ Kind = $kind; Owner = $null; Written = $null }
    }
    try {
        $text = (New-Object IO.StreamReader($stream, (New-Object Text.UTF8Encoding($false)))).ReadToEnd()
        # By path, while this handle keeps the file: a delete that removes the name at once
        # (another process clearing a stale slot) yields the "no such file" time of 1601.
        $written = [IO.File]::GetLastWriteTimeUtc($Path)
    } finally {
        $stream.Dispose()
    }
    if ($written -eq [DateTime]::FromFileTimeUtc(0)) { return [pscustomobject]@{ Kind = 'missing'; Owner = $null; Written = $null } }
    return [pscustomobject]@{ Kind = 'read'; Owner = (ConvertTo-HbsSlotOwner $text); Written = $written }
}

function Test-HbsOwnerAlive($Owner) {
    $process = Get-Process -Id ([int]$Owner.pid) -ErrorAction SilentlyContinue
    if ($null -eq $process) { return $false }
    try {
        $start = $process.StartTime.ToUniversalTime().Ticks
    } catch {
        # Start time not readable (access denied, or it exited a moment ago): assume the
        # recorded owner is alive for this round.
        return $true
    }
    return ([string]$start -eq [string]$Owner.start)
}

function Get-HbsSlotState([string]$Path) {
    # Returns State 'free', 'busy' or 'stale', with Owner (possibly $null) and Note (why the owner
    # is unknown). Never throws because the file appears or vanishes meanwhile.
    $slot = Read-HbsSlotFile $Path
    switch ($slot.Kind) {
        'missing' { return [pscustomobject]@{ State = 'free'; Owner = $null; Note = '' } }
        'releasing' { return [pscustomobject]@{ State = 'busy'; Owner = $null; Note = 'being released' } }
        'locked' { return [pscustomobject]@{ State = 'busy'; Owner = $null; Note = 'not readable right now' } }
    }
    if ($null -eq $slot.Owner) {
        # Empty or not an owner record: a holder between creating and writing it, or a file left
        # by a crash. Old enough means no writer can still be in progress.
        $age = [DateTime]::UtcNow - $slot.Written
        if ($age.TotalSeconds -gt 30) { return [pscustomobject]@{ State = 'stale'; Owner = $null; Note = 'no owner record' } }
        return [pscustomobject]@{ State = 'busy'; Owner = $null; Note = 'owner record not written yet' }
    }
    if (Test-HbsOwnerAlive $slot.Owner) { return [pscustomobject]@{ State = 'busy'; Owner = $slot.Owner; Note = '' } }
    return [pscustomobject]@{ State = 'stale'; Owner = $slot.Owner; Note = '' }
}

function Format-HbsOwner($State) {
    if ($null -eq $State.Owner) { return ('owner unknown, ' + $State.Note) }
    $owner = $State.Owner
    return ('pid {0}, worktree {1}, since {2}: {3}' -f $owner.pid, $owner.worktree, $owner.acquired, $owner.command)
}

function Use-HbsBuildJob {
    # Loads lib\TokenNative.cs once per process.
    if ($null -eq ('HbsTokens.BuildJob' -as [type])) { Add-Type -Path $script:HbsTokenNativeSource }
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
                Write-Host ("[tokens] removing stale slot-{0} ({1})" -f $n, (Format-HbsOwner $state))
                # A live holder shares no delete access, so this cannot remove a live slot; if it
                # fails, CreateNew below fails too and the slot counts as taken this round.
                try { [IO.File]::Delete($path) } catch [IO.IOException] { } catch [UnauthorizedAccessException] { }
            } elseif ($state.State -eq 'busy') {
                $holders += ("slot-{0}: {1}" -f $n, (Format-HbsOwner $state))
                continue
            }
            try {
                # Share Read only: others can read the owner, nobody can delete a live slot.
                $stream = [IO.FileStream]::new($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write,
                    [IO.FileShare]::Read, 4096, [IO.FileOptions]::DeleteOnClose)
            } catch [IO.IOException] {
                $holders += ("slot-{0}: just taken" -f $n)
                continue
            } catch [UnauthorizedAccessException] {
                # Delete pending: a previous holder is going away.
                $holders += ("slot-{0}: being released" -f $n)
                continue
            }
            try {
                $stream.Write($payload, 0, $payload.Length)
                $stream.Flush()
                Use-HbsBuildJob
                [HbsTokens.BuildJob]::Hold()
            } catch {
                $stream.Dispose()
                throw ("Slot-{0} was taken but this process could not tie its children to it, so it was released again: {1}" -f $n, $_.Exception.Message)
            }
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
        [HbsTokens.BuildJob]::Release()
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
        # Compared as written: cargo's -v is --verbose, not -V (-in would match it and the build
        # after it would run without a slot).
        if ($arguments[$k] -cin @('-V', '--version', '-h', '--help', '--list')) { break }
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

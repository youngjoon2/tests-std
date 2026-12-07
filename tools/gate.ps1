# hbstudio gate. Run .\ops\env.ps1 in the calling shell first.
#
#   Package (core):   powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope <scope.txt> [-Tree <path>]
#   Workspace (full): powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full [-StageEnd] [-Tree <path>]
#
# The last line printed is "[gate] PASS (...)" or "[gate] FAIL [<stage>]: <reason>"; the exit code
# is 0 or 1 accordingly. Stages run cheapest first:
#   inputs, toolchain, paths (core only), format, links, vendor, layers, scans, dependencies,
#   clippy, tests.
# The first four run in the native gate hbs-gate.exe (crates\hbs_gate, ADR 0069), their one
# implementation: this script builds it from this repository (as tools\gate.cmd does) and runs it
# first (section "the native gate"); its lines are this run's. When this script cannot prepare
# that run (the build slots, the policy, the build of hbs-gate.exe), the gate does not start:
# "[gate.ps1] REFUSED: <reason>; the gate did not start." and exit 3.
# links checks the relative links of the Markdown files (tools\lib\links.ps1): every one in full
# mode; in core mode every link of a changed Markdown file and the links of other Markdown files
# to a changed path. vendor checks that the folder vendor\ and .cargo\config.toml are what
# tools\vendor.ps1 writes from Cargo.lock (section "vendored sources"); every cargo command reads
# the external packages from there, offline. layers also checks that the app folder of
# ops\build-app.ps1 and ops\build-app.cmd is the one the product source forms, with the licenses
# and notices of what the executables carry and the manual the app opens with its pictures, and
# that the folder third-party\ holds the license
# texts of the packages the executables link, as tools\third-party.ps1 writes them (policy entry
# appFolder).
# Core mode lints and tests only the workspace crates that own changed files, the crates whose
# source reads a changed file at compile time (include_str!/include_bytes!; a crate whose reads
# the scan cannot resolve whenever a file other than a .rs file changed), the crates whose tests
# read a changed file when they run (policy entry runReads) and the scope's "crate" entries; layers and scans always cover the whole tree. One folder is excepted: vendor\ holds the
# sources of external packages as their authors wrote them, and only the vendor stage reads it (and
# cargo-deny, through cargo); every other stage reads every other file of the tree by the same
# rules. Changes below vendor\ need the scope entry "path vendor/**" itself (vendor\ is
# protected; a wider glob does not cover it). No workspace crate may compile a file that the
# scans do not cover (outside the repository, ignored by git, under target\ or vendor\) or depend on a path
# package outside the workspace (layers: path packages and #[path]/include! targets; clippy:
# the compiler's dep-info). Clippy runs twice: non-test targets with every relied-on lint
# forbidden (-F), then all targets with the unwrap family denied (tests may allow it) and the
# disallowed-* lints still forbidden. The first pass builds into a folder of its own below target\,
# so that neither pass makes cargo check again what the other checked.
# Fixture code (feature "fixtures", src\fixtures\) is reached only from tests\ and src\fixtures\,
# no default feature, normal or build dependency or bin turns it on (layers), and full mode also
# builds the executables with default features, judged by cargo's report of what it built (tests).
# The executables the tests run are the ones of this run: cargo must report every one of them in a
# build of this run before any test starts (tests, section "executables for the tests").
# Paths and policy text are compared ordinally, never by culture (see "text comparison" below).
# Policy, deny.toml, the scanner and hbs-gate.exe come from the repository that holds this script.
# Every cargo step runs through tools\lib\tokens.ps1 (two shared build slots, four jobs, disk check,
# CARGO_INCREMENTAL=0). Details: tools\README.md.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.
[CmdletBinding()]
param(
    [string]$Mode,
    [string]$Scope,
    [string]$Tree = (Get-Location).Path,
    [switch]$StageEnd
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:Stage = 'inputs'
$script:StagesRun = New-Object 'Collections.Generic.List[string]'
$script:ToolsRoot = $PSScriptRoot
$script:PolicyRepo = Split-Path -Parent $PSScriptRoot
$script:Utf8 = New-Object Text.UTF8Encoding($false)
. (Join-Path $PSScriptRoot 'lib\tokens.ps1')
. (Join-Path $PSScriptRoot 'lib\links.ps1')

# The folder of the vendored sources (section "vendored sources"). The stages of hbs-gate.exe
# keep it apart (paths, format); the handoff file names its files and changes on their own.
$script:VendorFolder = 'vendor'

# ---- text comparison ------------------------------------------------------------------------
# Paths and policy text are compared ordinally (character by character). The culture-aware
# comparison that String.StartsWith/EndsWith(string) and PowerShell's -eq, -ceq, -contains, -in,
# switch, @{} keys and Select-Object -Unique use ignores characters such as U+00AD (soft hyphen):
# under ko-KR, ('crates/hbs_wi' + [char]0xAD + 're/x.rs').StartsWith('crates/hbs_wire/') is
# True. So this script uses the comparison arguments below, Test-In, Select-Distinct and ordinal
# hashtables for every path, file content and package id. The extension .rs is matched in any
# letter case (Windows opens Foo.RS for `mod foo;`); folder prefixes such as crates/hbs_wire/
# only exactly.
$script:Ordinal = [StringComparison]::Ordinal
$script:OrdinalIgnoreCase = [StringComparison]::OrdinalIgnoreCase

function Test-In([string]$Value, $List, [switch]$IgnoreCase) {
    $comparison = $script:Ordinal
    if ($IgnoreCase) { $comparison = $script:OrdinalIgnoreCase }
    foreach ($item in @($List)) { if ([string]::Equals([string]$item, $Value, $comparison)) { return $true } }
    return $false
}

function Select-Distinct([string[]]$Items) {
    # The items without repeats, in their first order, compared ordinally.
    $seen = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    return @(foreach ($item in @($Items)) { if ($seen.Add($item)) { $item } })
}

function New-OrdinalTable { return (New-Object Collections.Hashtable ([StringComparer]::Ordinal)) }

function Test-RustFile([string]$Path) { return $Path.EndsWith('.rs', $script:OrdinalIgnoreCase) }

function Start-Stage([string]$Name) {
    $script:Stage = $Name
    $script:StagesRun.Add($Name)
    Write-Host "[gate] START $Name"
}

function Stop-Gate([string[]]$Details, [string]$Summary) {
    # Details often name files; a banned term in a file name is printed as '?' characters.
    $shown = 0
    foreach ($detail in $Details) {
        if ($shown -ge 200) { Write-Host "[gate]   ... and $($Details.Count - $shown) more"; break }
        Write-Host "[gate]   $(Hide-BannedTerms $detail)"
        $shown++
    }
    throw $Summary
}

function Get-UniquePaths([string[]]$Paths) {
    # Sorted, without repeats, compared ordinally: two paths that differ only in letter case are
    # two paths (git can track both), and each must be checked.
    $set = New-Object 'Collections.Generic.SortedSet[string]' ([StringComparer]::Ordinal)
    foreach ($path in $Paths) { [void]$set.Add($path) }
    return @($set)
}

function Invoke-GateCargo([string[]]$Arguments, [switch]$Capture) {
    return Invoke-HbsCargo -Arguments $Arguments -LockDir $script:LockDir -Worktree $script:TreeRoot -Capture:$Capture
}

# ---- the native gate ------------------------------------------------------------------------
# The stages inputs, toolchain, paths (core mode) and format run in the native gate hbs-gate.exe
# (crates\hbs_gate, ADR 0069), their one implementation. This script builds it from the repository
# that holds this script, as tools\gate.cmd does, and runs it with this run's arguments and
# -Handoff <file>. It prints the lines of those stages, each START line and, when one fails, the
# FAIL line with its details (they pass Hide-BannedTerms here, as every stage's do), and ends with
# exit 1 then. When they pass, it writes the values the stages below read into the handoff file
# (tools\README.md, "Handoff file"), prints "[gate] HANDED OVER to tools\gate.ps1 (...)" (not
# shown here: this script goes on) and ends with exit 4, which only this script takes as going on.

# What a run of hbs-gate.exe that handed over ran, by mode: the stages that have moved there.
$script:NativeStages = @{ core = @('inputs', 'toolchain', 'paths', 'format'); full = @('inputs', 'toolchain', 'format') }
$script:HandedOver = 4

function Build-NativeGate {
    # hbs-gate.exe built from this script's repository, as cargo reports the bin hbs-gate. The
    # toolchain stage is the executable's, so a build that cannot start or fails says what the
    # stage would have asked for (and ops\env.ps1 checks first).
    $manifest = Join-Path $script:PolicyRepo 'crates\hbs_gate\Cargo.toml'
    $advice = 'the toolchain stage runs in hbs-gate.exe, so it did not run: run .\ops\env.ps1 in this shell first (it puts the pinned toolchain on PATH and refuses another), and leave CARGO_TARGET_DIR and RUSTUP_TOOLCHAIN unset'
    Push-Location -LiteralPath $script:PolicyRepo
    try {
        if (-not (Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue)) { throw "cargo is not on PATH, so hbs-gate.exe cannot be built; $advice" }
        try {
            $lines = @(Invoke-HbsCargo -Arguments @('build', '--manifest-path', $manifest, '--locked', '--message-format=json') `
                -LockDir $script:LockDir -Worktree $script:PolicyRepo -Capture -AllowFailure)
        } catch {
            throw "hbs-gate.exe cannot be built: $($_.Exception.Message.TrimEnd('.')); $advice"
        }
    } finally { Pop-Location }
    $code = $script:HbsCargoExitCode
    $exe = $null
    foreach ($line in $lines) {
        if (-not $line.StartsWith('{', $script:Ordinal)) { if ($line.Trim().Length -gt 0) { Write-Host $line }; continue }
        $message = $line | ConvertFrom-Json
        if ($message.reason -eq 'compiler-message') {
            $rendered = [string]$message.message.rendered
            if ($rendered) { Write-Host $rendered.TrimEnd() }
        } elseif ($message.reason -eq 'compiler-artifact' -and [string]$message.target.name -ceq 'hbs-gate' -and $message.executable) {
            $exe = [string]$message.executable
        }
    }
    if ($code -ne 0) { throw "cargo build of hbs_gate failed (exit $code; its messages are above); if the toolchain is the cause, $advice" }
    if ($null -eq $exe) { throw 'cargo built hbs_gate and reported no executable hbs-gate' }
    return $exe
}

function Invoke-NativeGate([string]$Exe, [string]$Handoff) {
    # Runs hbs-gate.exe with the arguments of this run and prints its lines as they come, but its
    # HANDED OVER line; the exit code. An empty argument is left out (PowerShell 5.1 passes none
    # to a program); a separator at the end of -Tree is too, so that the quotes around it stay whole.
    $arguments = @()
    if (-not [string]::IsNullOrEmpty($Mode)) { $arguments += @('-Mode', $Mode) }
    if (-not [string]::IsNullOrEmpty($Scope)) { $arguments += @('-Scope', $Scope) }
    $treeArgument = $Tree
    if ($treeArgument -match '[^:\\/][\\/]+$') { $treeArgument = $treeArgument.TrimEnd('\', '/') }
    if (-not [string]::IsNullOrEmpty($treeArgument)) { $arguments += @('-Tree', $treeArgument) }
    if ($StageEnd) { $arguments += '-StageEnd' }
    $arguments += @('-Handoff', $Handoff)
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & $Exe @arguments 2>&1 | ForEach-Object {
            if ($_ -is [Management.Automation.ErrorRecord]) { $line = $_.Exception.Message } else { $line = [string]$_ }
            if ($line.StartsWith('[gate] HANDED OVER ', $script:Ordinal)) { return }
            if ($line.StartsWith('[gate] START ', $script:Ordinal)) { $script:Stage = $line.Substring(13) }
            if ($line.StartsWith('[gate]   ', $script:Ordinal) -or $line.StartsWith('[gate] FAIL [', $script:Ordinal)) { $line = Hide-BannedTerms $line }
            Write-Host $line
        }
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    return $code
}

function Read-Handoff([string]$Path, [string[]]$Stages) {
    # The handoff file of hbs-gate.exe (tools\README.md, "Handoff file"): UTF-8 records, each
    # ended by a NUL character, each its kind, a tab and its value; the first "handoff 1", the
    # last "end <number of records before it>". Read only when it is whole and names exactly the
    # stages $Stages, in order.
    $text = [IO.File]::ReadAllText($Path, (New-Object Text.UTF8Encoding($false, $true)))
    $records = $text.Split([char]0)
    $layout = "$Path is not a whole handoff file of the layout this script reads (tools\README.md, `"Handoff file`")"
    if ($records.Count -lt 3 -or -not [string]::Equals($records[0], "handoff`t1", $script:Ordinal) -or $records[-1].Length -ne 0) { throw "$layout`: no first record handoff 1" }
    $last = $records.Count - 2
    if (-not [string]::Equals($records[$last], "end`t$last", $script:Ordinal)) { throw "$layout`: its last record is not end $last" }
    $lists = New-OrdinalTable
    foreach ($kind in @('crate', 'changed', 'changed-vendor', 'file', 'vendor-file', 'stage')) { $lists[$kind] = New-Object 'Collections.Generic.List[string]' }
    $tree = $null
    for ($i = 1; $i -lt $last; $i++) {
        $tab = $records[$i].IndexOf([char]9)
        $kind = ''
        if ($tab -gt 0) { $kind = $records[$i].Substring(0, $tab) }
        if ([string]::Equals($kind, 'tree', $script:Ordinal) -and $null -eq $tree) { $tree = $records[$i].Substring($tab + 1) }
        elseif ($lists.ContainsKey($kind)) { $lists[$kind].Add($records[$i].Substring($tab + 1)) }
        else { throw "$Path holds a record this script does not read (record $i, kind '$kind')" }
    }
    if ($null -eq $tree) { throw "$Path names no tree" }
    $ran = $lists['stage'].ToArray()
    if (-not [string]::Equals(($ran -join ','), ($Stages -join ','), $script:Ordinal)) { throw "$Path names the stages [$($ran -join ', ')]; hbs-gate.exe runs [$($Stages -join ', ')] in this mode" }
    return [pscustomobject]@{ Tree = $tree; Crates = $lists['crate'].ToArray(); Changed = $lists['changed'].ToArray()
        ChangedVendor = $lists['changed-vendor'].ToArray(); Files = $lists['file'].ToArray(); VendorFiles = $lists['vendor-file'].ToArray(); Stages = $ran }
}

# ---- globs ----------------------------------------------------------------------------------

$script:GlobCache = New-OrdinalTable
function Get-GlobRegex([string]$Pattern) {
    if ($script:GlobCache.ContainsKey($Pattern)) { return $script:GlobCache[$Pattern] }
    $regex = '^'
    for ($i = 0; $i -lt $Pattern.Length; $i++) {
        $c = $Pattern[$i]
        if ($c -eq '*') {
            if ($i + 1 -lt $Pattern.Length -and $Pattern[$i + 1] -eq '*') {
                $i++
                if ($i + 1 -lt $Pattern.Length -and $Pattern[$i + 1] -eq '/') { $i++; $regex += '(?:.*/)?' }
                else { $regex += '.*' }
            } else { $regex += '[^/]*' }
        } elseif ($c -eq '?') { $regex += '[^/]' }
        else { $regex += [regex]::Escape([string]$c) }
    }
    $regex += '$'
    $script:GlobCache[$Pattern] = $regex
    return $regex
}

function Test-ScopeGlob([string]$Value) {
    # What is wrong with a glob of the proof pack's places (scans), by the rules of a scope file's
    # globs (tools\README.md, "Scope file"; the scope file itself is read in hbs-gate.exe, and this
    # goes there with the scans, E-2).
    if ($Value.Contains('\')) { return 'use forward slashes' }
    if ($Value.StartsWith('/', $script:Ordinal)) { return 'must be repository-relative (no leading slash)' }
    if ($Value -match ':') { return 'must be repository-relative (no drive or colon)' }
    if ($Value -match '[\x00-\x20\[\]\{\}]') { return 'contains whitespace, brackets or braces' }
    if ($Value.Contains('//')) { return 'contains an empty segment' }
    if ($Value.Contains('***')) { return "contains '***'" }
    $segments = $Value.TrimEnd('/') -split '/'
    if ((Test-In '..' $segments) -or (Test-In '.' $segments)) { return "contains a '.' or '..' segment" }
    return $null
}

function Test-Glob([string]$Path, [string[]]$Patterns, [bool]$IgnoreCase) {
    $options = [Text.RegularExpressions.RegexOptions]::CultureInvariant
    if ($IgnoreCase) { $options = $options -bor [Text.RegularExpressions.RegexOptions]::IgnoreCase }
    foreach ($pattern in $Patterns) {
        if ([regex]::IsMatch($Path, (Get-GlobRegex $pattern), $options)) { return $true }
    }
    return $false
}

# ---- tree files -----------------------------------------------------------------------------

# Text files the scans read (policy decision 27). A file that starts with one of these byte order
# marks is text in that encoding. A file without one that holds a NUL byte anywhere is binary and
# is not read; UTF-16 without a byte order mark is not guessed. Any other file is UTF-8 text. A
# file that is not valid in its encoding, or text over 8 MB, cannot be read and fails the scans.
$script:TextLimit = 8MB
$script:Boms = @(
    [pscustomobject]@{ Name = 'UTF-32 LE'; Bytes = [byte[]](0xFF, 0xFE, 0x00, 0x00); Encoding = (New-Object Text.UTF32Encoding($false, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-32 BE'; Bytes = [byte[]](0x00, 0x00, 0xFE, 0xFF); Encoding = (New-Object Text.UTF32Encoding($true, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-8'; Bytes = [byte[]](0xEF, 0xBB, 0xBF); Encoding = (New-Object Text.UTF8Encoding($false, $true)) }
    [pscustomobject]@{ Name = 'UTF-16 LE'; Bytes = [byte[]](0xFF, 0xFE); Encoding = (New-Object Text.UnicodeEncoding($false, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-16 BE'; Bytes = [byte[]](0xFE, 0xFF); Encoding = (New-Object Text.UnicodeEncoding($true, $false, $true)) }
)
$script:StrictUtf8 = New-Object Text.UTF8Encoding($false, $true)

function Get-Bom([byte[]]$Bytes) {
    foreach ($bom in $script:Boms) {
        if ($Bytes.Length -lt $bom.Bytes.Length) { continue }
        $same = $true
        for ($i = 0; $i -lt $bom.Bytes.Length; $i++) { if ($Bytes[$i] -ne $bom.Bytes[$i]) { $same = $false; break } }
        if ($same) { return $bom }
    }
    return $null
}

function Test-NulByte([string]$FullPath) {
    # Whether the file holds a NUL byte anywhere, read in pieces (for files too large to read whole).
    $buffer = New-Object byte[] 1MB
    $stream = [IO.File]::OpenRead($FullPath)
    try {
        while ($true) {
            $read = $stream.Read($buffer, 0, $buffer.Length)
            if ($read -le 0) { return $false }
            if ([Array]::IndexOf($buffer, [byte]0, 0, $read) -ge 0) { return $true }
        }
    } finally { $stream.Dispose() }
}

function Read-TextFile([string]$RelativePath) {
    # Kind 'text' (Text = the decoded content), 'binary' (no byte order mark and a NUL byte; not
    # read), or 'unreadable' (text the scans cannot read; Reason).
    $binary = [pscustomobject]@{ Kind = 'binary'; Text = $null; Reason = '' }
    $full = Join-Path $script:TreeRoot $RelativePath
    $length = (Get-Item -LiteralPath $full).Length
    if ($length -gt $script:TextLimit) {
        $head = New-Object byte[] 4
        $stream = [IO.File]::OpenRead($full)
        try { $read = $stream.Read($head, 0, $head.Length) } finally { $stream.Dispose() }
        if ($read -lt $head.Length) { [Array]::Resize([ref]$head, $read) }
        if ($null -eq (Get-Bom $head) -and (Test-NulByte $full)) { return $binary }
        return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = "text over $($script:TextLimit / 1MB) MB, the most the scans read" }
    }
    $bytes = [IO.File]::ReadAllBytes($full)
    $bom = Get-Bom $bytes
    if ($null -ne $bom) {
        $skip = $bom.Bytes.Length
        try {
            return [pscustomobject]@{ Kind = 'text'; Text = $bom.Encoding.GetString($bytes, $skip, $bytes.Length - $skip); Reason = '' }
        } catch [Text.DecoderFallbackException] {
            return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = "starts with a $($bom.Name) byte order mark but is not valid $($bom.Name)" }
        }
    }
    if ([Array]::IndexOf($bytes, [byte]0) -ge 0) { return $binary }
    try {
        return [pscustomobject]@{ Kind = 'text'; Text = $script:StrictUtf8.GetString($bytes); Reason = '' }
    } catch [Text.DecoderFallbackException] {
        return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = 'not valid UTF-8 and no byte order mark' }
    }
}

function Get-LineNumber([string]$Text, [int]$Index) {
    $line = 1
    $at = $Text.IndexOf([char]10)
    while ($at -ge 0 -and $at -lt $Index) { $line++; $at = $Text.IndexOf([char]10, $at + 1) }
    return $line
}

# ---- policy ---------------------------------------------------------------------------------

function Read-Json([string]$Path) {
    return ([IO.File]::ReadAllText($Path, [Text.Encoding]::UTF8) | ConvertFrom-Json)
}

function Expand-Names($Policy, $Names, [int]$Depth = 0) {
    if ($Depth -gt 8) { throw 'Policy sets nest too deeply.' }
    $out = @()
    foreach ($name in @($Names)) {
        if ($null -eq $name) { continue }
        if ($name.StartsWith('@', $script:Ordinal)) {
            $set = $Policy.sets.PSObject.Properties[$name.Substring(1)]
            if ($null -eq $set) { throw "Policy names unknown set '$name'." }
            $out += Expand-Names $Policy $set.Value ($Depth + 1)
        } else { $out += $name }
    }
    return @($out | Select-Object -Unique)
}

function Test-NameIn([string]$Name, [string[]]$Patterns) {
    foreach ($pattern in $Patterns) { if ($Name -clike $pattern) { return $true } }
    return $false
}

function Get-PolicyEntry($Policy, [string]$Name) {
    $property = $Policy.crates.PSObject.Properties[$Name]
    if ($null -eq $property) { return $null }
    return $property.Value
}

function Get-AllowedDeps($Policy, [string]$Name) {
    $entry = Get-PolicyEntry $Policy $Name
    if ($entry.layer -eq 'pure') {
        $tier = -1
        for ($t = 0; $t -lt $Policy.pureOrder.Count; $t++) { if (@($Policy.pureOrder[$t]) -ccontains $Name) { $tier = $t } }
        if ($tier -lt 0) { throw "Pure crate $Name is missing from pureOrder in the policy." }
        $allowed = @()
        for ($t = 0; $t -lt $tier; $t++) { $allowed += @($Policy.pureOrder[$t]) }
        if ($entry.PSObject.Properties['extraDeps']) { $allowed += Expand-Names $Policy $entry.extraDeps }
        return $allowed
    }
    if ($entry.PSObject.Properties['deps']) { return @(Expand-Names $Policy $entry.deps) }
    return @()
}

# ---- layers ---------------------------------------------------------------------------------

function Get-WorkspaceModel($Metadata) {
    # Package ids hold paths, and ByDir is keyed by lower-case directories: both ordinal.
    $packages = New-OrdinalTable
    foreach ($package in $Metadata.packages) { $packages[[string]$package.id] = $package }
    $members = @()
    $byDir = New-OrdinalTable
    $ids = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($id in $Metadata.workspace_members) {
        [void]$ids.Add([string]$id)
        $package = $packages[[string]$id]
        $manifest = [IO.Path]::GetFullPath($package.manifest_path)
        if (-not $manifest.StartsWith($script:TreeRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Workspace member is outside the inspected tree: $manifest"
        }
        $dir = [IO.Path]::GetDirectoryName($manifest)
        $relative = $dir.Substring($script:TreeRoot.Length).TrimStart('\', '/').Replace('\', '/')
        $member = [pscustomobject]@{ Name = $package.name; Package = $package; Dir = $dir; Rel = $relative }
        $members += $member
        $byDir[$dir.ToLowerInvariant()] = $member
    }
    return [pscustomobject]@{ Members = $members; ByDir = $byDir; Ids = $ids }
}

function Get-Edges($Model) {
    # Workspace edges from manifest declarations (they include bin-only packages and every kind).
    $edges = @{}
    foreach ($member in $Model.Members) {
        $list = @()
        foreach ($decl in $member.Package.dependencies) {
            if (-not $decl.PSObject.Properties['path'] -or -not $decl.path) { continue }
            $dir = [IO.Path]::GetFullPath($decl.path).TrimEnd('\', '/').ToLowerInvariant()
            if (-not $Model.ByDir.ContainsKey($dir)) { continue }
            $target = $Model.ByDir[$dir]
            if ($target.Name -cne $decl.name) { continue }
            $kind = 'normal'
            if ($decl.kind) { $kind = [string]$decl.kind }
            $list += [pscustomobject]@{ To = $target.Name; Kind = $kind }
        }
        $edges[$member.Name] = $list
    }
    return $edges
}

function Find-Reach($Edges, [string]$Start, [string[]]$Targets, [string[]]$Via) {
    # Returns the first path (array of names) from Start to any target, or $null.
    $parent = @{ $Start = $null }
    $queue = New-Object 'Collections.Generic.Queue[string]'
    $queue.Enqueue($Start)
    while ($queue.Count -gt 0) {
        $node = $queue.Dequeue()
        foreach ($edge in @($Edges[$node])) {
            if ($null -eq $edge) { continue }
            if ($node -cne $Start -and $edge.Kind -eq 'dev') { continue }
            if ($parent.ContainsKey($edge.To)) { continue }
            if (Test-NameIn $edge.To $Via) { continue }
            $parent[$edge.To] = $node
            if (Test-NameIn $edge.To $Targets) {
                $path = @($edge.To)
                $at = $node
                while ($null -ne $at) { $path = @($at) + $path; $at = $parent[$at] }
                return $path
            }
            if ($Edges.ContainsKey($edge.To)) { $queue.Enqueue($edge.To) }
        }
    }
    return $null
}

function Test-Layers($Metadata, $Policy, $Model) {
    $errors = @()
    $zedSource = $Policy.zed.source
    $zedDirect = @($Policy.zed.direct)
    $devOnly = @(Expand-Names $Policy $Policy.devOnly)
    $pureDevExternal = @($Policy.pureDevExternal)
    $names = @($Model.Members | ForEach-Object { $_.Name })

    # Zed: every lock package from the Zed repository uses one resolved commit.
    $lockPath = Join-Path $script:TreeRoot 'Cargo.lock'
    if (Test-Path -LiteralPath $lockPath) {
        $lockText = [IO.File]::ReadAllText($lockPath)
        $zedCommits = @(
            foreach ($match in [regex]::Matches($lockText, '(?m)^source = "([^"]+)"\r?$')) {
                $source = $match.Groups[1].Value
                if ($source -cmatch $zedSource) {
                    if ($source -cnotmatch '#([0-9a-f]{40})$') { $errors += "Zed source without a full resolved commit in Cargo.lock: $source" }
                    else { $Matches[1] }
                }
            }
        ) | Sort-Object -Unique
        if (@($zedCommits).Count -gt 1) { $errors += "Zed packages in Cargo.lock use more than one commit: $(@($zedCommits) -join ', ')" }
    }

    # Path packages outside the workspace (vendored copies, crates in a folder the workspace
    # excludes, anything beside the tree): clippy does not lint them and the source scans do not
    # read them, so no crate may use one, wherever it lies.
    # A [patch] entry with a path shows up here too. External crates come from a registry or git.
    $prefix = $script:TreeRoot + [IO.Path]::DirectorySeparatorChar
    foreach ($package in $Metadata.packages) {
        if ($Model.Ids.Contains([string]$package.id)) { continue }
        if ($package.PSObject.Properties['source'] -and $package.source) { continue }
        $dir = [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($package.manifest_path))
        $shown = $dir
        if ($dir.StartsWith($prefix, $script:OrdinalIgnoreCase)) { $shown = $dir.Substring($prefix.Length).Replace('\', '/') }
        $users = @(Select-Distinct @(foreach ($member in $Model.Members) {
            foreach ($decl in $member.Package.dependencies) {
                if ($decl.PSObject.Properties['path'] -and $decl.path -and
                    [string]::Equals([IO.Path]::GetFullPath($decl.path).TrimEnd('\', '/'), $dir, $script:OrdinalIgnoreCase)) { $member.Name }
            }
        }))
        $usedBy = 'a [patch] or another package'
        if (@($users).Count -gt 0) { $usedBy = (@($users) -join ', ') }
        $errors += "path package $($package.name) ($shown) is not a workspace member; used by $usedBy. Only workspace members may be path dependencies: the gate neither lints nor scans other local packages"
    }

    $edges = Get-Edges $Model
    foreach ($member in $Model.Members) {
        $name = $member.Name
        $entry = Get-PolicyEntry $Policy $name
        if ($null -eq $entry) {
            $errors += "workspace crate $name is not in tools/policy/layers.json; add it with its layer and deps (tools/README.md, 'Adding a crate')"
            continue
        }
        $layer = [string]$entry.layer
        $layerInfo = $Policy.layers.PSObject.Properties[$layer]
        if ($null -eq $layerInfo) { $errors += "$name has unknown layer '$layer' in the policy"; continue }
        $gpuiMode = [string]$layerInfo.Value.gpui
        if ($entry.PSObject.Properties['gpui']) { $gpuiMode = [string]$entry.gpui }
        $allowed = @(Get-AllowedDeps $Policy $name)

        foreach ($edge in @($edges[$name])) {
            if ($null -eq $edge) { continue }
            if ($devOnly -ccontains $edge.To) {
                if ($edge.Kind -ne 'dev') { $errors += "$name -> $($edge.To) ($($edge.Kind)): $($edge.To) is allowed only as a dev-dependency" }
                continue
            }
            if ($allowed -cnotcontains $edge.To) {
                $shown = 'none'
                if ($allowed.Count -gt 0) { $shown = ($allowed -join ', ') }
                $errors += "$name -> $($edge.To) ($($edge.Kind)) is not allowed; $name is $layer and may depend on: $shown"
            }
        }
        foreach ($decl in $member.Package.dependencies) {
            $isWorkspace = $false
            if ($decl.PSObject.Properties['path'] -and $decl.path) {
                $dir = [IO.Path]::GetFullPath($decl.path).TrimEnd('\', '/').ToLowerInvariant()
                if ($Model.ByDir.ContainsKey($dir) -and $Model.ByDir[$dir].Name -ceq $decl.name) { $isWorkspace = $true }
            }
            if ($isWorkspace) { continue }
            $kind = 'normal'
            if ($decl.kind) { $kind = [string]$decl.kind }
            $dep = [string]$decl.name
            $source = ''
            if ($decl.PSObject.Properties['source'] -and $decl.source) { $source = [string]$decl.source }
            if ($dep -cmatch '^gpui(?:_|$)') {
                if ($gpuiMode -eq 'none') { $errors += "$name -> $dep ($kind): gpui belongs to model and UI crates and hbstudio ($name is $layer)" }
                elseif ($dep -ceq 'gpui_platform' -and $gpuiMode -ne 'all') { $errors += "$name -> gpui_platform ($kind): the platform crate belongs to UI crates and hbstudio only" }
            }
            if ($source -cmatch $zedSource -and $zedDirect -cnotcontains $dep) {
                $errors += "$name -> $dep ($kind): only $($zedDirect -join ' and ') may be direct dependencies from the Zed repository"
            }
            if ($layer -eq 'pure') {
                if ($kind -ne 'dev') { $errors += "pure crate $name has an external $kind dependency: $dep" }
                elseif ($pureDevExternal -cnotcontains $dep) { $errors += "pure crate $name has an external dev-dependency outside the policy list ($($pureDevExternal -join ', ')): $dep" }
            }
        }
        if ($layer -eq 'pure') {
            foreach ($target in $member.Package.targets) {
                if (@($target.kind) -contains 'custom-build') { $errors += "pure crate $name has a build script; pure crates do no IO at build time either" }
            }
        }
        $tests = @($member.Package.targets | Where-Object { @($_.kind) -contains 'test' })
        $max = [int]$Policy.integrationTests.max
        if ($tests.Count -gt $max -and @($Policy.integrationTests.exempt) -cnotcontains $name) {
            $errors += "$name has $($tests.Count) integration test targets ($(@($tests | ForEach-Object { $_.name }) -join ', ')); the artifact policy allows $max per crate"
        }
    }

    foreach ($rule in $Policy.reach) {
        if ($rule.PSObject.Properties['onlyFrom']) {
            $targets = @(Expand-Names $Policy $rule.to)
            $only = @(Expand-Names $Policy $rule.onlyFrom)
            foreach ($member in $Model.Members) {
                if ((Test-NameIn $member.Name $only) -or (Test-NameIn $member.Name $targets)) { continue }
                $path = Find-Reach $edges $member.Name $targets @()
                if ($null -ne $path) { $errors += "$($rule.rule): $($path -join ' -> ')" }
            }
        } else {
            $from = @(Expand-Names $Policy $rule.from)
            $targets = @(Expand-Names $Policy $rule.to)
            $via = @()
            if ($rule.PSObject.Properties['via']) { $via = @(Expand-Names $Policy $rule.via) }
            foreach ($member in $Model.Members) {
                if (-not (Test-NameIn $member.Name $from)) { continue }
                $path = Find-Reach $edges $member.Name $targets $via
                if ($null -ne $path) { $errors += "$($rule.rule): $($path -join ' -> ')" }
            }
        }
    }
    return [pscustomobject]@{ Errors = $errors; Checked = $Model.Members.Count; Names = $names }
}

function Get-FeatureSteps($Crates, [string]$Crate, [string]$Entry) {
    # What one entry of $Crate's feature table turns on among workspace crates (an entry of a
    # dependency declaration on $Crate, or of a required-features list of $Crate, reads the
    # same way): "name" is $Crate's own feature, or the optional dependency of that name when no
    # feature has it; "dep:x" switches the optional dependency x on; "x/name" switches it on
    # and turns on its feature name; "x?/name" turns on the feature only (it is counted as if x
    # were on, which is stricter than cargo). Features of external crates are not followed.
    $info = $Crates[$Crate]
    $slash = $Entry.IndexOf([char]'/')
    if ($Entry.StartsWith('dep:', $script:Ordinal)) {
        $key = $Entry.Substring(4)
        if ($info.Optional.ContainsKey($key)) { return @([pscustomobject]@{ Kind = 'dep'; Crate = $Crate; Name = $key }) }
        return @()
    }
    if ($slash -lt 0) {
        if (-not $info.Features.ContainsKey($Entry) -and $info.Optional.ContainsKey($Entry)) { return @([pscustomobject]@{ Kind = 'dep'; Crate = $Crate; Name = $Entry }) }
        return @([pscustomobject]@{ Kind = 'feature'; Crate = $Crate; Name = $Entry })
    }
    $key = $Entry.Substring(0, $slash)
    $weak = $key.EndsWith('?', $script:Ordinal)
    $key = $key.TrimEnd('?')
    if (-not $info.Deps.ContainsKey($key)) { return @() }
    $steps = @()
    if (-not $weak -and $info.Optional.ContainsKey($key)) { $steps += [pscustomobject]@{ Kind = 'dep'; Crate = $Crate; Name = $key } }
    $steps += [pscustomobject]@{ Kind = 'feature'; Crate = $info.Deps[$key]; Name = $Entry.Substring($slash + 1) }
    return $steps
}

function Test-FixtureFeatures($Model) {
    # The feature "fixtures" (S1-C plan C-2, OD-24) is for tests only. The full gate builds the
    # executables with default features to show that they need no fixture code; that proves
    # nothing if that build turns the fixtures feature of a workspace crate on. So this follows,
    # through the manifests of all workspace crates, what that build turns on, and fails at
    # every route to a feature named fixtures of a workspace crate. Routes start at:
    #   - a crate's default feature;
    #   - a normal or build dependency on a workspace crate that is not optional: the features
    #     the declaration asks for;
    #   - a bin target's required-features (an executable that needs fixtures is refused).
    # From there a route goes through features (own and of workspace dependencies, any number,
    # in any crate) and through optional dependencies they switch on (the features their
    # declarations ask for). A crate's default feature is a start of its own and is not followed
    # again from elsewhere, so each route is reported once. Dev-dependencies are not built with
    # the executables; they may ask for fixtures.
    $errors = @()
    $crates = New-OrdinalTable
    foreach ($member in $Model.Members) {
        $features = New-OrdinalTable
        if ($null -ne $member.Package.features) {
            foreach ($property in $member.Package.features.PSObject.Properties) { $features[$property.Name] = @($property.Value) }
        }
        # Deps: dependency key (the rename, else the package name) -> workspace crate, any kind.
        # Optional: key -> the declarations that switching the dependency on brings in.
        $crates[$member.Name] = [pscustomobject]@{ Features = $features; Deps = (New-OrdinalTable); Optional = (New-OrdinalTable) }
    }
    $starts = @()
    foreach ($member in $Model.Members) {
        $info = $crates[$member.Name]
        if ($info.Features.ContainsKey('default')) {
            $starts += [pscustomobject]@{ Crate = $member.Name; Steps = @([pscustomobject]@{ Kind = 'feature'; Crate = $member.Name; Name = 'default' })
                Says = "$($member.Name): its default features turn on fixtures"; Why = 'the default-feature build of the executables would link fixture code' }
        }
        foreach ($decl in $member.Package.dependencies) {
            if (-not $decl.PSObject.Properties['path'] -or -not $decl.path) { continue }
            $dir = [IO.Path]::GetFullPath($decl.path).TrimEnd('\', '/').ToLowerInvariant()
            if (-not $Model.ByDir.ContainsKey($dir) -or $Model.ByDir[$dir].Name -cne $decl.name) { continue }
            $depCrate = $Model.ByDir[$dir].Name
            $key = [string]$decl.name
            if ($decl.PSObject.Properties['rename'] -and $decl.rename) { $key = [string]$decl.rename }
            $info.Deps[$key] = $depCrate
            $kind = 'normal'
            if ($decl.kind) { $kind = [string]$decl.kind }
            if ([string]::Equals($kind, 'dev', $script:Ordinal)) { continue }
            $asked = [pscustomobject]@{ Target = $depCrate; Features = @($decl.features | ForEach-Object { [string]$_ }) }
            if ($decl.optional) {
                if (-not $info.Optional.ContainsKey($key)) { $info.Optional[$key] = @() }
                $info.Optional[$key] = @($info.Optional[$key]) + @($asked)
                continue
            }
            $starts += [pscustomobject]@{ Crate = $member.Name; Asked = $asked
                Says = "$($member.Name) -> $depCrate ($kind) asks for features that turn on fixtures"; Why = "only dev-dependencies may: a $kind dependency is built with the executables" }
        }
        foreach ($target in $member.Package.targets) {
            if (-not (Test-In 'bin' @($target.kind)) -or -not $target.PSObject.Properties['required-features']) { continue }
            $starts += [pscustomobject]@{ Crate = $member.Name; Required = @($target.'required-features' | ForEach-Object { [string]$_ })
                Says = "$($member.Name): executable $($target.name) requires features that turn on fixtures"; Why = 'an executable must build without fixture code' }
        }
    }
    foreach ($start in $starts) {
        $first = @()
        if ($start.PSObject.Properties['Steps']) { $first = $start.Steps }
        elseif ($start.PSObject.Properties['Asked']) { foreach ($entry in $start.Asked.Features) { $first += @(Get-FeatureSteps $crates $start.Asked.Target $entry) } }
        else { foreach ($entry in $start.Required) { $first += @(Get-FeatureSteps $crates $start.Crate $entry) } }
        # Breadth-first; a step is "feature|crate|name" or "dep|crate|key".
        $parent = New-OrdinalTable
        $steps = New-OrdinalTable
        $queue = New-Object 'Collections.Generic.Queue[string]'
        $found = @()
        $pending = @(foreach ($step in $first) { [pscustomobject]@{ Step = $step; From = $null } })
        while ($true) {
            foreach ($item in $pending) {
                $step = $item.Step
                # A default feature is followed only as the start of its own crate's route.
                if ($step.Kind -ceq 'feature' -and [string]::Equals($step.Name, 'default', $script:Ordinal) -and
                    -not ($null -eq $item.From -and $start.PSObject.Properties['Steps'])) { continue }
                $key = $step.Kind + '|' + $step.Crate + '|' + $step.Name
                if ($parent.ContainsKey($key)) { continue }
                $parent[$key] = $item.From
                $steps[$key] = $step
                $queue.Enqueue($key)
            }
            if ($queue.Count -eq 0) { break }
            $key = $queue.Dequeue()
            $step = $steps[$key]
            $pending = @()
            if ($step.Kind -ceq 'feature') {
                if ([string]::Equals($step.Name, 'fixtures', $script:Ordinal)) { $found += $key; continue }
                $table = $crates[$step.Crate].Features
                if (-not $table.ContainsKey($step.Name)) { continue }
                foreach ($entry in @($table[$step.Name])) {
                    foreach ($next in @(Get-FeatureSteps $crates $step.Crate ([string]$entry))) { $pending += [pscustomobject]@{ Step = $next; From = $key } }
                }
            } else {
                foreach ($asked in @($crates[$step.Crate].Optional[$step.Name])) {
                    foreach ($entry in $asked.Features) {
                        foreach ($next in @(Get-FeatureSteps $crates $asked.Target $entry)) { $pending += [pscustomobject]@{ Step = $next; From = $key } }
                    }
                }
            }
        }
        foreach ($key in $found) {
            # The route, each step named as the manifests write it: a feature of the starting
            # crate by its name, another crate's as crate/name, an optional dependency as dep:key.
            $chain = @()
            $at = $key
            while ($null -ne $at) {
                $step = $steps[$at]
                $shown = $step.Name
                if ($step.Kind -ceq 'dep') { $shown = 'dep:' + $step.Name }
                if ($step.Crate -cne $start.Crate) { $shown = $step.Crate + '/' + $shown }
                $chain = @($shown) + $chain
                $at = $parent[$at]
            }
            $errors += "$($start.Says) ($($chain -join ' -> ')); $($start.Why)"
        }
    }
    return $errors
}

function Test-ClippyConfig($Policy, $Model, [string[]]$Files) {
    $errors = @()
    if ($env:CLIPPY_CONF_DIR) { $errors += "CLIPPY_CONF_DIR is set ($env:CLIPPY_CONF_DIR); clippy must read the repository's clippy.toml files" }
    $rootPath = Join-Path $script:TreeRoot 'clippy.toml'
    if (-not (Test-Path -LiteralPath $rootPath)) { return @($errors + 'clippy.toml is missing at the repository root') }
    $lines = @([IO.File]::ReadAllText($rootPath) -split "`n")
    $begin = @(); $end = @()
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i] -match '^# BEGIN spawn-ban\b') { $begin += $i }
        if ($lines[$i] -match '^# END spawn-ban\b') { $end += $i }
    }
    if ($begin.Count -ne 1 -or $end.Count -ne 1 -or $end[0] -lt $begin[0]) {
        return @($errors + 'clippy.toml must contain exactly one "# BEGIN spawn-ban" ... "# END spawn-ban" block')
    }
    $expected = @()
    $spawnEntries = @()
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($i -lt $begin[0] -or $i -gt $end[0]) { $expected += $lines[$i] }
        elseif ($lines[$i] -match '^\s*\{ *path *=') { $spawnEntries += $lines[$i].TrimEnd() }
    }
    $expectedText = ($expected -join "`n").TrimEnd()
    if ($spawnEntries.Count -eq 0) { $errors += 'the spawn-ban block of clippy.toml lists no entries' }

    # Pure crates: a copy of tools/policy/clippy-pure.toml (design 11 rule 1, per-crate clippy
    # lists). The template is the root file with the spawn-ban block replaced by a pure-ban block
    # that keeps every spawn-ban entry.
    $pureTemplate = Join-Path $script:ToolsRoot 'policy\clippy-pure.toml'
    $pureText = $null
    if (-not (Test-Path -LiteralPath $pureTemplate)) {
        $errors += 'tools/policy/clippy-pure.toml is missing'
    } else {
        $pureLines = @([IO.File]::ReadAllText($pureTemplate) -split "`n")
        $pureBegin = @(); $pureEnd = @()
        for ($i = 0; $i -lt $pureLines.Count; $i++) {
            if ($pureLines[$i] -match '^# BEGIN pure-ban\b') { $pureBegin += $i }
            if ($pureLines[$i] -match '^# END pure-ban\b') { $pureEnd += $i }
        }
        if ($pureBegin.Count -ne 1 -or $pureEnd.Count -ne 1 -or $pureEnd[0] -lt $pureBegin[0]) {
            $errors += 'tools/policy/clippy-pure.toml must contain exactly one "# BEGIN pure-ban" ... "# END pure-ban" block'
        } else {
            $outside = @(); $block = @()
            for ($i = 0; $i -lt $pureLines.Count; $i++) {
                if ($i -lt $pureBegin[0] -or $i -gt $pureEnd[0]) { $outside += $pureLines[$i] } else { $block += $pureLines[$i].TrimEnd() }
            }
            if (-not [string]::Equals(($outside -join "`n").TrimEnd(), $expectedText, $script:Ordinal)) {
                $errors += 'tools/policy/clippy-pure.toml outside its pure-ban block must equal the root clippy.toml outside its spawn-ban block'
            }
            foreach ($entry in $spawnEntries) {
                if (-not (Test-In $entry $block)) { $errors += "tools/policy/clippy-pure.toml: the pure-ban block lacks the spawn-ban entry $($entry.Trim())" }
            }
            $pureText = ($pureLines -join "`n").TrimEnd()
        }
    }

    # The crates that may spawn processes: set spawn, and the gate tool (set tool, ADR 0069).
    $spawn = @(Expand-Names $Policy @('@spawn', '@tool'))
    $pure = @(Expand-Names $Policy '@pure')
    $allowed = @('clippy.toml')
    foreach ($member in $Model.Members) {
        if ($pure -cnotcontains $member.Name) { continue }
        $relative = 'clippy.toml'
        if ($member.Rel) { $relative = $member.Rel + '/clippy.toml' }
        $allowed += $relative
        $full = Join-Path $script:TreeRoot $relative
        if (-not (Test-Path -LiteralPath $full)) {
            $errors += "$($member.Name) is pure, so $relative must exist: a copy of tools/policy/clippy-pure.toml"
        } elseif ($null -ne $pureText -and -not [string]::Equals(([IO.File]::ReadAllText($full)).TrimEnd(), $pureText, $script:Ordinal)) {
            $errors += "$relative must equal tools/policy/clippy-pure.toml (clippy reads only the nearest clippy.toml)"
        }
    }
    foreach ($member in $Model.Members) {
        if ($spawn -cnotcontains $member.Name) { continue }
        $relative = 'clippy.toml'
        if ($member.Rel) { $relative = $member.Rel + '/clippy.toml' }
        $allowed += $relative
        $full = Join-Path $script:TreeRoot $relative
        if (-not (Test-Path -LiteralPath $full)) {
            $errors += "$($member.Name) may spawn processes, so $relative must exist: the root clippy.toml without the spawn-ban block"
        } elseif (-not [string]::Equals(([IO.File]::ReadAllText($full)).TrimEnd(), $expectedText, $script:Ordinal)) {
            $errors += "$relative must equal the root clippy.toml without the spawn-ban block (clippy reads only the nearest clippy.toml)"
        }
    }
    foreach ($path in $Files) {
        # Letter case is ignored: clippy finds CLIPPY.TOML on Windows.
        $leaf = ($path -split '/')[-1]
        if ((Test-In $leaf @('clippy.toml', '.clippy.toml') -IgnoreCase) -and -not (Test-In $path $allowed -IgnoreCase)) {
            $errors += "unexpected clippy configuration $path; only the root, pure crates and crates allowed to spawn processes have one"
        }
    }
    return $errors
}

function New-ApiRule($Spec) {
    $rule = New-Object HbsGate.ApiRule
    $rule.Name = [string]$Spec.name
    $rule.Paths = [string[]]@($Spec.paths)
    $rule.Macros = [string[]]@($Spec.macros)
    $rule.Idents = [string[]]@($Spec.idents)
    $rule.ForbidModuleImports = ([string]$Spec.moduleImports -eq 'forbid')
    $rule.ForbidFfi = ([string]$Spec.ffi -eq 'forbid')
    $rule.ForbidPathAttr = ($Spec.PSObject.Properties['pathAttr'] -and [string]$Spec.pathAttr -eq 'forbid')
    return $rule
}

# Scanned .rs files per workspace crate (full paths, lower case). The clippy stage checks that
# every .rs file a crate compiles is one of them.
$script:ScannedFiles = @{}
# Compile-time reads per workspace crate (Get-CompileReads), filled in the layers stage.
$script:CompileReads = New-OrdinalTable
# Run-time reads per workspace crate (policy entry runReads, Read-RunReads): the tree files its
# tests read when they run, filled in the layers stage.
$script:RunReads = New-OrdinalTable
# Test code per scanned .rs file (Code = HbsGate.TestCode, Text = the text it was found in),
# filled in the layers stage; the proof-pack scan searches that text and allows the pack's names
# in that code.
$script:TestCode = New-OrdinalTable

# ---- compile-time reads ---------------------------------------------------------------------
# The files a crate reads at compile time besides its code: the include_str! and include_bytes!
# calls of its .rs files (also as std:: or core:: paths), found on the scanner's tokens, so a
# comment or a string never counts. Core mode selects a crate whose source reads a changed file;
# the clippy stage checks the compiler's dep-info against these reads (Test-CompiledSources).

function Resolve-RepoPath([string]$Dir, [string]$Literal) {
    # $Literal taken relative to the repository-relative directory $Dir (both with '/'), as a
    # repository-relative path; $null when it is absolute (a leading '/', a drive or any other
    # colon), leaves the repository or names the repository itself.
    # (It and Get-CompileReads use nothing else of this script: tools\test-gate.ps1 defines them
    # from their text here for the app folder check.)
    $ordinal = [StringComparison]::Ordinal
    if ($Literal.Length -eq 0 -or $Literal.StartsWith('/', $ordinal) -or $Literal.IndexOf([char]':') -ge 0) { return $null }
    $segments = New-Object 'Collections.Generic.List[string]'
    if ($Dir.Length -gt 0) { $segments.AddRange([string[]]$Dir.Split([char]'/')) }
    foreach ($part in $Literal.Split([char]'/')) {
        if ($part.Length -eq 0 -or [string]::Equals($part, '.', $ordinal)) { continue }
        if ([string]::Equals($part, '..', $ordinal)) {
            if ($segments.Count -eq 0) { return $null }
            $segments.RemoveAt($segments.Count - 1)
            continue
        }
        $segments.Add($part)
    }
    if ($segments.Count -eq 0) { return $null }
    return [string]::Join('/', $segments.ToArray())
}

function Get-CompileReads([string[]]$Files, [string[]]$Texts) {
    # One record per include_str!/include_bytes! call in a crate's .rs files ($Files[i] is
    # repository-relative, $Texts[i] its content): File, Line, Macro, and Target, the
    # repository-relative file it reads, or Problem, why the scan cannot name that file. A call
    # reads a file the scan names when its argument is one string literal (a trailing comma
    # allowed) without a backslash, the call stands outside every macro_rules! body, and the
    # path, taken from the file's directory as rustc takes it, stays inside the repository.
    # Otherwise the read is unresolved: rustc takes a path in a macro_rules! body relative to the
    # file that invokes the macro, and the tokens do not tell an escape from a raw string.
    $ordinal = [StringComparison]::Ordinal
    $reads = New-Object 'Collections.Generic.List[object]'
    $ident = [HbsGate.TokKind]::Ident
    $str = [HbsGate.TokKind]::Str
    for ($f = 0; $f -lt $Files.Count; $f++) {
        $text = $Texts[$f]
        if ($text.IndexOf('include_str', $ordinal) -lt 0 -and $text.IndexOf('include_bytes', $ordinal) -lt 0) { continue }
        $file = $Files[$f]
        $dir = ''
        $slash = $file.LastIndexOf([char]'/')
        if ($slash -ge 0) { $dir = $file.Substring(0, $slash) }
        $toks = [HbsGate.RustLex]::Tokenize($text)
        $match = [HbsGate.RustLex]::MatchBrackets($toks)
        $n = $toks.Count
        # The bodies of the macro_rules! definitions (their matchers included), as token ranges.
        $bodies = New-Object 'Collections.Generic.List[int[]]'
        if ($text.IndexOf('macro_rules', $ordinal) -ge 0) {
            for ($k = 0; $k + 3 -lt $n; $k++) {
                if (-not $toks[$k].IsIdent('macro_rules') -or -not $toks[$k + 1].Is('!') -or $toks[$k + 2].Kind -ne $ident) { continue }
                if ($match[$k + 3] -gt $k + 3) { $bodies.Add([int[]]@(($k + 3), $match[$k + 3])) }
            }
        }
        for ($i = 0; $i + 2 -lt $n; $i++) {
            $t = $toks[$i]
            if ($t.Kind -ne $ident -or -not ([string]::Equals($t.Text, 'include_str', $ordinal) -or [string]::Equals($t.Text, 'include_bytes', $ordinal))) { continue }
            $open = $i + 2
            if (-not $toks[$i + 1].Is('!') -or $match[$open] -le $open) { continue }
            $close = $match[$open]
            $read = [pscustomobject]@{ File = $file; Line = $t.Line; Macro = $t.Text; Target = $null; Problem = $null }
            $arg = $toks[$open + 1]
            $literal = $arg.Kind -eq $str -and ($open + 2 -eq $close -or ($open + 3 -eq $close -and $toks[$open + 2].Is(',')))
            $inBody = $false
            foreach ($body in $bodies) { if ($i -gt $body[0] -and $i -lt $body[1]) { $inBody = $true; break } }
            if ($inBody) { $read.Problem = 'inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)' }
            elseif (-not $literal) { $read.Problem = 'argument is not one string literal' }
            elseif ($arg.Text.IndexOf([char]'\') -ge 0) { $read.Problem = 'argument holds a backslash (the scan does not tell an escape from a raw string; write the path with /)' }
            else {
                $target = Resolve-RepoPath $dir $arg.Text
                if ($null -eq $target) { $read.Problem = "names `"$($arg.Text)`", which is absolute or leaves the repository" }
                else { $read.Target = $target }
            }
            $reads.Add($read)
        }
    }
    return $reads.ToArray()
}

function Format-CompileRead($Read) {
    if ($null -eq $Read.Target) { return "$($Read.File):$($Read.Line): $($Read.Macro)! $($Read.Problem)" }
    return "$($Read.File):$($Read.Line): $($Read.Macro)! reads $($Read.Target)"
}

function Test-Unresolved([string]$Crate) {
    # Whether the crate has a compile-time read whose file the scan cannot name.
    return (@(@($script:CompileReads[$Crate]) | Where-Object { $null -eq $_.Target }).Count -gt 0)
}

function Show-CompileReads($Model) {
    # Layers stage, every mode: how many reads there are, and every unresolved one in full.
    $count = 0; $crates = 0; $unresolved = @()
    foreach ($member in $Model.Members) {
        $reads = @($script:CompileReads[$member.Name])
        if ($reads.Count -eq 0) { continue }
        $count += $reads.Count
        $crates++
        foreach ($read in $reads) { if ($null -eq $read.Target) { $unresolved += "$($member.Name): $(Format-CompileRead $read)" } }
    }
    Write-Host "[gate] Compile-time reads: $count include_str!/include_bytes! call(s) in $crates crate(s); $($unresolved.Count) unresolved (the source does not name the file)"
    foreach ($line in $unresolved) { Write-Host "[gate] Unresolved read: $(Hide-BannedTerms $line)" }
}

function Read-RunReads($Policy, $Model, [string[]]$Files) {
    # The policy entry runReads ({ "map": { "crate": ["tree path"] } }, tools\README.md, "Run-time
    # reads"): the files a crate's tests read when they run, which the compile-time scan cannot
    # see. Each crate must be a workspace crate, each path a file of the tree, and one of the
    # crate's scanned .rs files must write the path (the read the entry declares names it). Fills
    # $script:RunReads with the entries that hold; returns the errors. No entry: no run-time reads.
    $errors = @()
    $entry = $Policy.PSObject.Properties['runReads']
    if ($null -eq $entry -or $null -eq $entry.Value) { return $errors }
    $map = $entry.Value.PSObject.Properties['map']
    if ($null -eq $map -or $null -eq $map.Value) { return @('runReads: no map (an object { "crate": ["tree path"] })') }
    $memberNames = @($Model.Members | ForEach-Object { [string]$_.Name })
    foreach ($crate in @($map.Value.PSObject.Properties)) {
        $name = [string]$crate.Name
        if (-not (Test-In $name $memberNames)) { $errors += "runReads: '$name' is no workspace crate"; continue }
        $paths = @()
        foreach ($item in @($crate.Value)) {
            $path = [string]$item
            if (-not (Test-In $path $Files)) { $errors += "runReads: $name reads '$path', which is no file of the tree"; continue }
            $named = $false
            if ($script:ScannedFiles.ContainsKey($name)) {
                foreach ($full in @($script:ScannedFiles[$name])) {
                    if ([IO.File]::ReadAllText($full).IndexOf($path, $script:Ordinal) -ge 0) { $named = $true; break }
                }
            }
            if (-not $named) { $errors += "runReads: no .rs file of $name names '$path', the read the entry declares"; continue }
            $paths += $path
        }
        if ($paths.Count -gt 0) { $script:RunReads[$name] = $paths }
    }
    return $errors
}

function Test-Api($Policy, $Model, [string[]]$Files) {
    $errors = @()
    foreach ($spec in $Policy.api) {
        if (-not $spec.PSObject.Properties['testsFolder']) { continue }
        $mode = [string]$spec.testsFolder
        if (-not (Test-In $mode @('skip', 'scan'))) { $errors += "policy: api rule $($spec.name) has testsFolder '$mode'; it is 'skip' or 'scan'" }
    }
    if ($errors.Count -gt 0) { return [pscustomobject]@{ Errors = $errors; Crates = 0; FixtureFiles = 0 } }
    $rsFiles = @($Files | Where-Object { Test-RustFile $_ })
    $dirs = @($Model.Members | Where-Object { $_.Rel } | ForEach-Object { $_.Rel + '/' })
    $checked = 0
    $fixtureChecked = 0
    foreach ($member in $Model.Members) {
        $prefix = ''
        if ($member.Rel) { $prefix = $member.Rel + '/' }
        $nested = @($dirs | Where-Object { -not [string]::Equals($_, $prefix, $script:Ordinal) -and $_.StartsWith($prefix, $script:Ordinal) })
        $own = @($rsFiles | Where-Object {
            $file = $_
            $file.StartsWith($prefix, $script:Ordinal) -and -not (@($nested | Where-Object { $file.StartsWith($_, $script:Ordinal) }).Count -gt 0) -and
                -not $file.Substring($prefix.Length).StartsWith('target/', $script:Ordinal)
        })
        $set = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
        foreach ($file in $own) { [void]$set.Add([IO.Path]::GetFullPath((Join-Path $script:TreeRoot $file)).ToLowerInvariant()) }
        $script:ScannedFiles[$member.Name] = $set
        $script:CompileReads[$member.Name] = @()
        if ($own.Count -eq 0) { continue }
        $texts = [string[]]@($own | ForEach-Object { [IO.File]::ReadAllText((Join-Path $script:TreeRoot $_)) })
        # Every crate: the files it reads at compile time, for the core selection and the
        # compiled-sources check.
        $script:CompileReads[$member.Name] = @(Get-CompileReads ([string[]]$own) $texts)
        # Every crate: its test code for the proof-pack scan (inline #[cfg(test)] modules, and
        # the files its targets reach only through #[cfg(test)] module declarations).
        $roots = @(foreach ($target in @($member.Package.targets)) {
            $full = [IO.Path]::GetFullPath([string]$target.src_path)
            if ($full.StartsWith($script:TreeRoot + [IO.Path]::DirectorySeparatorChar, $script:OrdinalIgnoreCase)) { $full.Substring($script:TreeRoot.Length + 1).Replace('\', '/') }
        })
        $testCode = [HbsGate.RustApi]::TestModules([string[]]$own, $texts, [string[]]$roots)
        for ($k = 0; $k -lt $own.Count; $k++) { $script:TestCode[$own[$k]] = [pscustomobject]@{ Code = $testCode[$own[$k]]; Text = $texts[$k] } }
        # Every crate: module files come from .rs files inside the crate (the source scans must
        # see all code a crate compiles).
        foreach ($finding in [HbsGate.RustApi]::Sources([string[]]$own, $texts, $member.Rel)) { $errors += "$($member.Name): $($finding.ToString())" }
        # Every crate: fixture code is reached only from tests/ and from inside src/fixtures/
        # (S1-C plan C-2, OD-24); #[cfg(test)] modules under src/ are not exempt.
        $fixtureFiles = @(); $fixtureTexts = @()
        for ($k = 0; $k -lt $own.Count; $k++) {
            $inside = $own[$k].Substring($prefix.Length)
            if ($inside.StartsWith('tests/', $script:Ordinal) -or $inside.StartsWith('src/fixtures/', $script:Ordinal)) { continue }
            $fixtureFiles += $own[$k]; $fixtureTexts += $texts[$k]
        }
        $fixtureChecked += $fixtureFiles.Count
        if ($fixtureFiles.Count -gt 0) {
            foreach ($finding in [HbsGate.RustApi]::FixturePaths([string[]]$fixtureFiles, [string[]]$fixtureTexts)) { $errors += "$($member.Name): $($finding.ToString())" }
        }
        foreach ($spec in $Policy.api) {
            $applies = @(Expand-Names $Policy $spec.appliesTo)
            $except = @(Expand-Names $Policy $spec.except)
            if (-not (Test-NameIn $member.Name $applies) -or (Test-NameIn $member.Name $except)) { continue }
            # A rule with testsFolder "skip" does not read the crate's tests\ folder (rule
            # invoke-path); every other rule reads every .rs file of the crate.
            $ruleFiles = [string[]]$own
            $ruleTexts = $texts
            if ($spec.PSObject.Properties['testsFolder'] -and [string]::Equals([string]$spec.testsFolder, 'skip', $script:Ordinal)) {
                $keep = @(for ($k = 0; $k -lt $own.Count; $k++) { if (-not $own[$k].Substring($prefix.Length).StartsWith('tests/', $script:Ordinal)) { $k } })
                $ruleFiles = [string[]]@($keep | ForEach-Object { $own[$_] })
                $ruleTexts = [string[]]@($keep | ForEach-Object { $texts[$_] })
            }
            if ($ruleFiles.Count -eq 0) { continue }
            $findings = [HbsGate.RustApi]::Check($ruleFiles, [string[]]$ruleTexts, (New-ApiRule $spec))
            foreach ($finding in $findings) { $errors += "$($member.Name): $($finding.ToString())" }
        }
        $checked++
    }
    return [pscustomobject]@{ Errors = $errors; Crates = $checked; FixtureFiles = $fixtureChecked }
}

# ---- app folder -----------------------------------------------------------------------------
# The app folder target\app\ that ops\build-app.ps1 and ops\build-app.cmd lay out (tools\README.md,
# "App folder") must be the one the programs look for. Each name is read from the line of product
# source that forms it (Get-AppLayout); each script's lists of executables and folders must hold
# exactly those names, each executable with the package whose bin target builds it; every
# executable name that product source (crates\*\src\) forms with with_file_name must be in the
# layout. The programs of product packs (hbs_files::PRODUCT_PROGRAM_PACKS, each bin/<bin>.exe of
# its pack) are those each script's list of pack programs builds and puts into
# <pack place>\<pack>\bin\, each with the package of its bin target; the pack's manifest is in the
# tree and names the program, the program is not. The notices folder of the app folder holds the
# licenses and notices the policy entry
# appFolder.notices names, each at its path in the tree (Get-AppNotices): each script's notice
# list holds exactly those files; every file that product source reads at compile time is a
# third-party file with its notices or a file of the repository's own places; every crate's
# NOTICE.md is among them; the folder of the license texts of the linked packages
# (appFolder.notices.thirdParty, next section) is the one both scripts copy whole. The manual the
# app opens beside the engine (hbstudio MANUAL_IN_APP_FOLDER) is a copy of the tree's folder the
# policy entry appFolder.manual names, which holds every picture the manual shows; both scripts
# name that folder and the code's folder and file (Test-AppManual). The layers
# stage runs it in every mode when the policy has an appFolder entry. tools\test-gate.ps1
# defines these functions (and Resolve-RepoPath and Get-CompileReads) from their text here (they
# take every input as an argument and use nothing else of this script but the Markdown parser of
# tools\lib\links.ps1, which both dot-source), checks them on fixtures and uses the layout for its
# runs of the two scripts with stand-ins.

function Find-SourceName([string]$Root, [string]$Relative, [string]$Pattern, [string]$What, $Problems) {
    # The group 'name' of the one match of $Pattern in the repository file $Relative ('' when the
    # pattern has no such group); $null, with a problem, when it matches no time or more than once.
    $path = Join-Path $Root $Relative
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        $Problems.Add("$Relative is not there, so $What is not read from it")
        return $null
    }
    $found = [regex]::Matches([IO.File]::ReadAllText($path), $Pattern)
    if ($found.Count -ne 1) {
        $Problems.Add("$Relative forms $What $($found.Count) time(s) in the form the gate reads, not once: change the layout of ops\build-app.ps1 and ops\build-app.cmd and Get-AppLayout in tools\gate.ps1 with it")
        return $null
    }
    if ($found[0].Groups['name'].Success) { return $found[0].Groups['name'].Value }
    return ''
}

function Get-AppLayout([string]$Root, $Packages, [string[]]$Files) {
    # What the code finds in the app folder: Entries (Name; Kind file or folder; From, the
    # repository folder a folder is a copy of; What, the code that finds it), Bins (bin target ->
    # package, for every bin target of the workspace packages $Packages), Packs (the product pack
    # place's name), PackIds (the product packs hbs-driver-std.exe reads below it), Programs (the
    # programs of product packs that this build makes, hbs_files::PRODUCT_PROGRAM_PACKS: each
    # Pack, the pack's id; Path, the file the pack lists, bin/<Bin>.exe; Bin, the bin target that
    # builds it; Package, the package of that bin target), Swept (the executable names product
    # source forms with with_file_name, from the .rs files of $Files under crates\*\src\), Manual
    # (the manual the app opens in the folder of its engine: Folder, File, What; $null when it is
    # not read) and Problems.
    $ordinal = [StringComparison]::Ordinal
    $problems = New-Object 'Collections.Generic.List[string]'
    $entries = New-Object 'Collections.Generic.List[object]'
    $places = 'crates/hbs_files/src/places.rs'
    $install = 'crates/hbs_cli/src/install.rs'
    $inputs = 'crates/hbstudio/src/inputs.rs'

    $bins = New-Object 'Collections.Generic.Dictionary[string,string]' -ArgumentList ([StringComparer]::Ordinal)
    $appBins = @()
    foreach ($package in @($Packages)) {
        foreach ($target in @($package.targets)) {
            if (@($target.kind | Where-Object { [string]::Equals([string]$_, 'bin', $ordinal) }).Count -eq 0) { continue }
            if ($bins.ContainsKey([string]$target.name)) { $problems.Add("two packages build $($target.name).exe") } else { $bins[[string]$target.name] = [string]$package.name }
            if ([string]::Equals([string]$package.name, 'hbstudio', $ordinal)) { $appBins += [string]$target.name }
        }
    }
    # The app: the one bin target of package hbstudio, whose path app_places and engine_path take.
    if ($appBins.Count -eq 1) {
        $entries.Add([pscustomobject]@{ Name = $appBins[0] + '.exe'; Kind = 'file'; From = ''; What = 'the app (the bin target of package hbstudio)' })
    } else {
        $problems.Add("package hbstudio has $($appBins.Count) bin targets, not the one app")
    }
    $source = Find-SourceName $Root 'crates/hbs_files/src/fixtures/mod.rs' 'pub fn product_place\(\) -> PathBuf \{\s*repository\(\)\.join\("(?<name>[^"]+)"\)\s*\}' 'the repository folder that is the product pack place (hbs_files::fixtures::product_place)' $problems
    $named = @(
        ,@($places, 'pub fn engine_path\(executable: &Path\) -> PathBuf \{\s*executable\.with_file_name\("(?<name>[^"]+)"\)\s*\}', 'file', '', 'the engine beside the app (hbs_files::engine_path)')
        ,@($install, 'const SIM_HOST: &str = "(?<name>[^"]+)";', 'file', '', 'the simulator host beside hbs.exe (Install::sim_host)')
        ,@($install, 'driver_std: executable\.with_file_name\("(?<name>[^"]+)"\)', 'file', '', 'the descriptor driver beside hbs.exe (Install::driver_std)')
        ,@($inputs, 'knowledge_executable: engine\.path\(\)\.with_file_name\("(?<name>[^"]+)"\)', 'file', '', 'the knowledge server beside hbs.exe (AppInputs::conversation_places)')
        ,@($inputs, 'operate_executable: engine\.path\(\)\.with_file_name\("(?<name>[^"]+)"\)', 'file', '', 'the operation server beside hbs.exe (AppInputs::conversation_places)')
        ,@($places, 'pub const PRODUCT_PACKS: &str = "(?<name>[^"]+)";', 'folder', $source, 'the product pack place (hbs_files::PRODUCT_PACKS)')
        ,@($install, 'templates: executable\.with_file_name\("(?<name>[^"]+)"\)', 'folder', 'templates', 'the templates beside hbs.exe (Install::templates)')
    )
    $packs = $null
    foreach ($anchor in $named) {
        $name = Find-SourceName $Root $anchor[0] $anchor[1] $anchor[4] $problems
        if ($null -eq $name) { continue }
        $entries.Add([pscustomobject]@{ Name = $name; Kind = $anchor[2]; From = $anchor[3]; What = $anchor[4] })
        if ($anchor[1].StartsWith('pub const PRODUCT_PACKS', $ordinal)) { $packs = $name }
    }
    # The places that use those names: hbs.exe, the app and hbs-driver-std.exe all look in the
    # folder of their own executable.
    $formed = @(
        ,@($places, 'product_packs: executable\.with_file_name\(PRODUCT_PACKS\)', 'the product pack place beside the app (hbs_files::app_places)')
        ,@('crates/hbs_workspace/src/folders.rs', 'engine: Arc::from\(hbs_files::engine_path\(executable\)\)', 'the engine of the app (hbs_workspace::app_places)')
        ,@($install, 'use hbs_files::PRODUCT_PACKS;', 'the product pack place of hbs.exe, named by hbs_files')
        ,@($install, 'packs: executable\.with_file_name\(PRODUCT_PACKS\)', 'the product pack place beside hbs.exe (Install::packs)')
        ,@($install, 'sim_host: executable\.with_file_name\(SIM_HOST\)', 'the simulator host beside hbs.exe (Install::sim_host)')
        ,@('crates/hbs_driver_std/src/load.rs', 'install\s*\.join\(hbs_files::PRODUCT_PACKS\)\s*\.join\(expected\.id\)', 'the product packs hbs-driver-std.exe reads beside itself')
    )
    foreach ($anchor in $formed) { [void](Find-SourceName $Root $anchor[0] $anchor[1] $anchor[2] $problems) }
    # The manual: the app opens <folder>\<file> in the folder of its engine (hbstudio
    # MANUAL_IN_APP_FOLDER, manual_in). The tree's folder the scripts copy there is named by the
    # policy entry appFolder.manual (Test-AppFolder).
    $flow = 'crates/hbstudio/src/assembly_flow.rs'
    $manualWhat = 'the manual the app opens beside the engine (hbstudio MANUAL_IN_APP_FOLDER)'
    $manualFolder = Find-SourceName $Root $flow 'pub const MANUAL_IN_APP_FOLDER: \[&str; 2\] = \["(?<name>[^"]*)", "[^"]*"\];' "the folder of $manualWhat" $problems
    $manualFile = Find-SourceName $Root $flow 'pub const MANUAL_IN_APP_FOLDER: \[&str; 2\] = \["[^"]*", "(?<name>[^"]*)"\];' "the file of $manualWhat" $problems
    [void](Find-SourceName $Root $flow '(?s)fn manual_in\(.*?\.and_then\(std::path::Path::parent\).*?MANUAL_IN_APP_FOLDER\s*\.iter\(\)' 'the manual in the folder of the engine (hbstudio manual_in)' $problems)
    $manual = $null
    if ($null -ne $manualFolder -and $null -ne $manualFile) {
        $oneName = '^[A-Za-z0-9][A-Za-z0-9_.-]*$'
        if ($manualFolder -cnotmatch $oneName -or $manualFile -cnotmatch $oneName) { $problems.Add("$flow names the manual $manualFolder\$manualFile (MANUAL_IN_APP_FOLDER), not one folder and one file name") }
        else { $manual = [pscustomobject]@{ Folder = $manualFolder; File = $manualFile; What = $manualWhat } }
    }
    $table = Find-SourceName $Root 'crates/hbs_files/src/product.rs' '(?s)pub const PRODUCT_PACK_TABLE: &\[ExpectedPack\] = &\[(?<name>.*?)\];' 'the product pack table (hbs_files::PRODUCT_PACK_TABLE)' $problems
    $ids = @()
    if ($null -ne $table) { $ids = @([regex]::Matches($table, 'id: "(?<id>[^"]+)"') | ForEach-Object { $_.Groups['id'].Value }) }
    if ($ids.Count -eq 0) { $problems.Add('no product pack id read from hbs_files::PRODUCT_PACK_TABLE') }
    # The programs of product packs: a file a pack lists that this build makes (its bytes differ
    # from build to build, so the pack is checked by its other files). Each is bin/<bin>.exe of a
    # bin target of the workspace; the scripts build it and put it at <pack place>\<id>\bin\ of
    # the app folder. The table may be empty.
    $programTable = Find-SourceName $Root 'crates/hbs_files/src/product.rs' '(?s)pub const PRODUCT_PROGRAM_PACKS: &\[ExpectedProgramPack\] = &\[(?<name>.*?)\];' 'the product packs with programs (hbs_files::PRODUCT_PROGRAM_PACKS)' $problems
    $programs = New-Object 'Collections.Generic.List[object]'
    $programKeys = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    if ($null -ne $programTable) {
        foreach ($pack in [regex]::Matches($programTable, '(?s)ExpectedProgramPack \{(?<body>.*?)\}')) {
            $packId = [regex]::Matches($pack.Groups['body'].Value, 'id: "(?<id>[^"]+)"')
            $list = [regex]::Matches($pack.Groups['body'].Value, 'programs: &\[(?<list>[^\]]*)\]')
            if ($packId.Count -ne 1 -or $list.Count -ne 1) {
                $problems.Add("an entry of hbs_files::PRODUCT_PROGRAM_PACKS has $($packId.Count) id(s) and $($list.Count) list(s) of programs in the form the gate reads, not one of each")
                continue
            }
            $id = $packId[0].Groups['id'].Value
            foreach ($listed in [regex]::Matches($list[0].Groups['list'].Value, '"(?<p>[^"]*)"')) {
                $path = $listed.Groups['p'].Value
                $shape = [regex]::Match($path, '^bin/(?<bin>[^/\\]+)\.exe$')
                if (-not $shape.Success) { $problems.Add("the product pack $id lists the program $path (hbs_files::PRODUCT_PROGRAM_PACKS), not bin/<bin>.exe, where the scripts put a program"); continue }
                if (-not $programKeys.Add("$id/$path")) { $problems.Add("hbs_files::PRODUCT_PROGRAM_PACKS lists the program $path of the product pack $id twice"); continue }
                $bin = $shape.Groups['bin'].Value
                $owner = $null
                if (-not $bins.TryGetValue($bin, [ref]$owner)) { $problems.Add("no bin target of the workspace builds $bin.exe, the program $path of the product pack $id (hbs_files::PRODUCT_PROGRAM_PACKS)"); continue }
                $programs.Add([pscustomobject]@{ Pack = $id; Path = $path; Bin = $bin; Package = $owner })
            }
        }
    }

    # Every executable name product source forms with with_file_name (a literal, or a constant of
    # the same file) is one the layout holds.
    $exes = [string[]]@($entries | Where-Object { $_.Kind -eq 'file' } | ForEach-Object { $_.Name })
    $swept = New-Object 'Collections.Generic.List[string]'
    foreach ($relative in @($Files)) {
        if ($relative -cnotmatch '^crates/[^/]+/src/' -or -not $relative.EndsWith('.rs', [StringComparison]::OrdinalIgnoreCase)) { continue }
        $text = [IO.File]::ReadAllText((Join-Path $Root $relative))
        foreach ($call in [regex]::Matches($text, 'with_file_name\(\s*(?:"(?<literal>[^"]*)"|(?<constant>[A-Z][A-Z0-9_]*))\s*\)')) {
            $name = $call.Groups['literal'].Value
            if ($call.Groups['constant'].Success) {
                $name = ''
                $value = [regex]::Match($text, '\bconst ' + $call.Groups['constant'].Value + ': &str = "(?<value>[^"]*)";')
                if ($value.Success) { $name = $value.Groups['value'].Value }
            }
            if (-not $name.EndsWith('.exe', [StringComparison]::OrdinalIgnoreCase)) { continue }
            $swept.Add("${relative}: $name")
            if ([Array]::IndexOf($exes, $name) -lt 0) { $problems.Add("$relative forms $name beside an executable, and the layout does not hold it") }
        }
    }
    if ($swept.Count -eq 0) { $problems.Add('the sweep found no executable name formed with with_file_name') }
    return [pscustomobject]@{ Entries = $entries.ToArray(); Bins = $bins; Packs = $packs; PackIds = $ids; Programs = $programs.ToArray(); Swept = $swept.ToArray(); Manual = $manual; Problems = $problems }
}

function Test-NoticePlace([string]$Path, [string]$Place) {
    # Whether the repository path $Path is the place $Place of the policy entry appFolder.notices:
    # '*' stands for any characters inside one name; a place that ends in '/' is a folder and
    # holds every path below it. Letter case counts, as in git.
    $pattern = '^' + [regex]::Escape($Place).Replace('\*', '[^/]*')
    if (-not $Place.EndsWith('/', [StringComparison]::Ordinal)) { $pattern += '$' }
    return [regex]::IsMatch($Path, $pattern, [Text.RegularExpressions.RegexOptions]::CultureInvariant)
}

function Get-AppNotices([string]$Root, [string[]]$Files, $Spec, $Problems) {
    # The notices of the app folder, from the policy entry appFolder.notices ($Spec): Folder (the
    # folder of target\app\ that holds them), Files (the tree's files laid out there, each at its
    # path in the tree, in ordinal order), Reads (the include_str!/include_bytes! calls of the .rs
    # files of $Files under crates\*\src\ but not src\fixtures\, Get-CompileReads), Assets (the
    # third-party files those calls read, each covered by an entry of assets) and Own (the reads
    # of files in the repository's own places). $Spec: folder (one name); repository (the
    # repository's licenses); sources (each crate's NOTICE.md and the licenses it names for
    # third-party code and values in its source); assets (a list of { files, notices }: the
    # third-party files product source reads and the notices that cover them); own (the places
    # whose files are the repository's own); thirdParty (the tree's folder of the license texts
    # of the linked packages, copied whole below the notices folder: Read-ThirdPartySpec, the
    # result's ThirdParty; $null when the entry is missing or malformed). Places and files take
    # '*' inside a name and a trailing '/' for a folder (Test-NoticePlace). Each problem is added
    # to $Problems.
    $result = [pscustomobject]@{ Folder = $null; Files = [string[]]@(); Reads = 0; Assets = [string[]]@(); Own = 0; ThirdParty = $null }
    if ($null -eq $Spec) {
        $Problems.Add('the policy entry appFolder has no notices entry, so nothing names the licenses and notices the app folder holds')
        return $result
    }
    $lists = @{}
    foreach ($key in @('repository', 'sources', 'own')) {
        $values = @()
        if ($Spec.PSObject.Properties[$key]) { $values = @($Spec.$key) }
        if (-not $Spec.PSObject.Properties[$key] -or @($values | Where-Object { $_ -isnot [string] -or $_.Length -eq 0 }).Count -gt 0) {
            $Problems.Add("the policy entry appFolder.notices.$key must be a list of repository paths")
            $values = @()
        }
        $lists[$key] = [string[]]$values
    }
    $folder = ''
    if ($Spec.PSObject.Properties['folder'] -and $Spec.folder -is [string]) { $folder = [string]$Spec.folder }
    if ($folder -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_.-]*$') { $Problems.Add("the policy entry appFolder.notices.folder must be one folder name, not '$folder'") }
    else { $result.Folder = $folder }
    $assets = @()
    $entries = @()
    if ($Spec.PSObject.Properties['assets']) { $entries = @($Spec.assets) } else { $Problems.Add('the policy entry appFolder.notices.assets must be a list of { files, notices }') }
    foreach ($entry in $entries) {
        $named = @(); $notices = @()
        if ($null -ne $entry -and $entry.PSObject.Properties['files']) { $named = @($entry.files) }
        if ($null -ne $entry -and $entry.PSObject.Properties['notices']) { $notices = @($entry.notices) }
        if ($named.Count -eq 0 -or $notices.Count -eq 0 -or @(@($named) + @($notices) | Where-Object { $_ -isnot [string] -or $_.Length -eq 0 }).Count -gt 0) {
            $Problems.Add('each entry of the policy entry appFolder.notices.assets names its files and its notices (two lists of repository paths)')
            continue
        }
        $assets += [pscustomobject]@{ Files = [string[]]$named; Notices = [string[]]$notices; Used = (New-Object 'bool[]' $named.Count) }
    }
    $thirdSpec = $null
    if ($Spec.PSObject.Properties['thirdParty']) { $thirdSpec = $Spec.thirdParty }
    $result.ThirdParty = Read-ThirdPartySpec $thirdSpec $Problems

    # The notices: each is in the tree, and every crate's NOTICE.md is one of them.
    $noticeSet = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($path in @($lists['repository']) + @($lists['sources'])) { [void]$noticeSet.Add($path) }
    foreach ($asset in $assets) { foreach ($path in $asset.Notices) { [void]$noticeSet.Add($path) } }
    $fileSet = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($file in @($Files)) { [void]$fileSet.Add($file) }
    foreach ($path in $noticeSet) {
        if (-not $fileSet.Contains($path)) { $Problems.Add("$path, a notice of the app folder (policy appFolder.notices), is not in the tree") }
        if ($null -ne $result.ThirdParty -and $path.StartsWith($result.ThirdParty.Folder + '/', [StringComparison]::OrdinalIgnoreCase)) {
            $Problems.Add("$path, a notice of the app folder (policy appFolder.notices), lies in $($result.ThirdParty.Folder)/, the folder of the license texts of the linked packages (appFolder.notices.thirdParty), which the scripts copy whole")
        }
    }
    foreach ($file in @($Files)) {
        if ($file -cmatch '^crates/[^/]+/(?i:notice\.md)$' -and -not $noticeSet.Contains($file)) { $Problems.Add("$file is not a notice of the app folder (policy appFolder.notices.sources)") }
    }

    # What product source reads at compile time: a third-party file with its notices, or a file
    # of the repository's own places. Fixture code (src\fixtures\) is left out: the layers stage
    # keeps it out of every product build (feature "fixtures").
    $rs = [string[]]@($Files | Where-Object { $_ -cmatch '^crates/[^/]+/src/' -and $_ -cnotmatch '^crates/[^/]+/src/fixtures/' -and $_.EndsWith('.rs', [StringComparison]::OrdinalIgnoreCase) })
    $texts = [string[]]@($rs | ForEach-Object { [IO.File]::ReadAllText((Join-Path $Root $_)) })
    $reads = @(Get-CompileReads $rs $texts)
    $read3rd = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    $own = 0
    foreach ($read in $reads) {
        if ($null -eq $read.Target) {
            $Problems.Add("$($read.File):$($read.Line): $($read.Macro)! $($read.Problem), so the gate cannot tell which notice the file it reads needs")
            continue
        }
        $covered = $false
        foreach ($asset in $assets) {
            for ($k = 0; $k -lt $asset.Files.Count; $k++) {
                if (Test-NoticePlace $read.Target $asset.Files[$k]) { $asset.Used[$k] = $true; $covered = $true }
            }
        }
        if ($covered) { [void]$read3rd.Add($read.Target); continue }
        if (@($lists['own'] | Where-Object { Test-NoticePlace $read.Target $_ }).Count -gt 0) { $own++; continue }
        $Problems.Add("$($read.File):$($read.Line): $($read.Macro)! reads $($read.Target), which no notice of the app folder covers (policy appFolder.notices.assets) and which is in no place of the repository's own (appFolder.notices.own)")
    }
    foreach ($asset in $assets) {
        for ($k = 0; $k -lt $asset.Files.Count; $k++) {
            if (-not $asset.Used[$k]) { $Problems.Add("the policy entry appFolder.notices.assets names $($asset.Files[$k]), which no product source under crates/*/src/ reads at compile time") }
        }
    }
    $result.Files = [string[]]@($noticeSet)
    $result.Reads = $reads.Count
    $result.Assets = [string[]]@($read3rd)
    $result.Own = $own
    return $result
}

function Read-AppScripts([string]$Root, [string]$Ps1, [string]$Cmd, $Problems) {
    # The layout each script declares: Ps1 and Cmd, each with Executables (Package, Bin: the
    # package and the bin target that builds <Bin>.exe), Folders (copied from the tree's
    # folders of the same name), NoticeFolder and Notices (the tree's files copied below that
    # folder at their paths, written with '/'), ThirdParty (the tree's folder copied whole
    # below it), Programs (Package, Bin, Pack: the programs of product packs, each <Bin>.exe
    # put into <pack place>\<Pack>\bin\) and Manual (From, the tree's folder copied whole, written
    # with '/'; Folder, the folder of the app folder it becomes; File, the manual in it that the
    # script checks the tree for); $null for a script that is not there or not read.
    $ordinal = [StringComparison]::Ordinal
    $result = [pscustomobject]@{ Ps1 = $null; Cmd = $null }
    $path = Join-Path $Root $Ps1
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { $Problems.Add("$Ps1 is not there") }
    else {
        $text = [IO.File]::ReadAllText($path)
        $blocks = [regex]::Matches($text, '(?ms)^\$executables = @\(\r?\n(?<body>.*?)^\)')
        $lists = [regex]::Matches($text, '(?m)^\$folders = @\((?<body>[^)\r\n]*)\)')
        $noticeFolders = [regex]::Matches($text, "(?m)^\`$noticeFolder = '(?<f>[^'\r\n]*)'\r?$")
        $noticeBlocks = [regex]::Matches($text, '(?ms)^\$notices = @\(\r?\n(?<body>.*?)^\)')
        $thirdParties = [regex]::Matches($text, "(?m)^\`$thirdParty = '(?<f>[^'\r\n]*)'\r?$")
        $programBlocks = [regex]::Matches($text, '(?ms)^\$packPrograms = @\(\r?\n(?<body>.*?)^\)')
        $manualRead = @{}
        foreach ($key in @('manualFrom', 'manualFolder', 'manualFile')) {
            $found = [regex]::Matches($text, "(?m)^\`$$key = '(?<f>[^'\r\n]*)'\r?$")
            if ($found.Count -ne 1) { $Problems.Add("$Ps1 names the manual (`$$key = '...') $($found.Count) time(s) in the form the gate reads, not once"); continue }
            $manualRead[$key] = $found[0].Groups['f'].Value
        }
        if ($blocks.Count -ne 1) { $Problems.Add("$Ps1 lists its executables (`$executables = @( ... )) $($blocks.Count) time(s) in the form the gate reads, not once") }
        if ($lists.Count -ne 1) { $Problems.Add("$Ps1 lists its folders (`$folders = @( ... )) $($lists.Count) time(s) in the form the gate reads, not once") }
        if ($noticeFolders.Count -ne 1) { $Problems.Add("$Ps1 names its notices folder (`$noticeFolder = '...') $($noticeFolders.Count) time(s) in the form the gate reads, not once") }
        if ($noticeBlocks.Count -ne 1) { $Problems.Add("$Ps1 lists its notices (`$notices = @( ... )) $($noticeBlocks.Count) time(s) in the form the gate reads, not once") }
        if ($thirdParties.Count -ne 1) { $Problems.Add("$Ps1 names the folder of the license texts of the linked packages (`$thirdParty = '...') $($thirdParties.Count) time(s) in the form the gate reads, not once") }
        if ($programBlocks.Count -ne 1) { $Problems.Add("$Ps1 lists the programs of product packs (`$packPrograms = @( ... )) $($programBlocks.Count) time(s) in the form the gate reads, not once") }
        if ($blocks.Count -eq 1 -and $lists.Count -eq 1 -and $noticeFolders.Count -eq 1 -and $noticeBlocks.Count -eq 1 -and $thirdParties.Count -eq 1 -and $programBlocks.Count -eq 1 -and $manualRead.Count -eq 3) {
            $entry = New-Object Text.RegularExpressions.Regex("^\s*\[pscustomobject\]@\{\s*Package\s*=\s*'(?<p>[^']+)'\s*;\s*Bin\s*=\s*'(?<b>[^']+)'\s*\}\s*$")
            $executables = @()
            foreach ($line in ($blocks[0].Groups['body'].Value -split '\r?\n')) {
                if ($line.Trim().Length -eq 0 -or $line.Trim().StartsWith('#', $ordinal)) { continue }
                $m = $entry.Match($line)
                if ($m.Success) { $executables += [pscustomobject]@{ Package = $m.Groups['p'].Value; Bin = $m.Groups['b'].Value } }
                else { $Problems.Add("$Ps1 has a line in its list of executables that the gate does not read: $($line.Trim())") }
            }
            $folders = @([regex]::Matches($lists[0].Groups['body'].Value, "'(?<f>[^']+)'") | ForEach-Object { $_.Groups['f'].Value })
            $notice = New-Object Text.RegularExpressions.Regex("^\s*'(?<n>[^']+)'\s*$")
            $notices = @()
            foreach ($line in ($noticeBlocks[0].Groups['body'].Value -split '\r?\n')) {
                if ($line.Trim().Length -eq 0 -or $line.Trim().StartsWith('#', $ordinal)) { continue }
                $m = $notice.Match($line)
                if ($m.Success) { $notices += $m.Groups['n'].Value }
                else { $Problems.Add("$Ps1 has a line in its list of notices that the gate does not read: $($line.Trim())") }
            }
            $program = New-Object Text.RegularExpressions.Regex("^\s*\[pscustomobject\]@\{\s*Package\s*=\s*'(?<p>[^']+)'\s*;\s*Bin\s*=\s*'(?<b>[^']+)'\s*;\s*Pack\s*=\s*'(?<k>[^']+)'\s*\}\s*$")
            $programs = @()
            foreach ($line in ($programBlocks[0].Groups['body'].Value -split '\r?\n')) {
                if ($line.Trim().Length -eq 0 -or $line.Trim().StartsWith('#', $ordinal)) { continue }
                $m = $program.Match($line)
                if ($m.Success) { $programs += [pscustomobject]@{ Package = $m.Groups['p'].Value; Bin = $m.Groups['b'].Value; Pack = $m.Groups['k'].Value } }
                else { $Problems.Add("$Ps1 has a line in its list of the programs of product packs that the gate does not read: $($line.Trim())") }
            }
            if ($manualRead['manualFrom'].IndexOf([char]'\') -ge 0) { $Problems.Add("$Ps1 names the folder of the manual $($manualRead['manualFrom']) with '\'; its paths are written with '/'") }
            $manualDeclared = [pscustomobject]@{ From = $manualRead['manualFrom'].Replace('\', '/'); Folder = $manualRead['manualFolder']; File = $manualRead['manualFile'] }
            $result.Ps1 = [pscustomobject]@{ Executables = $executables; Folders = $folders; NoticeFolder = $noticeFolders[0].Groups['f'].Value; Notices = [string[]]$notices; ThirdParty = $thirdParties[0].Groups['f'].Value; Programs = $programs; Manual = $manualDeclared }
        }
    }
    $path = Join-Path $Root $Cmd
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { $Problems.Add("$Cmd is not there") }
    else {
        $text = [IO.File]::ReadAllText($path)
        $values = @{}
        foreach ($key in @('_hbs_bins', '_hbs_packages', '_hbs_folders')) {
            $found = [regex]::Matches($text, '(?m)^set "' + $key + '=(?<v>[^"\r\n]*)"\r?$')
            if ($found.Count -ne 1) { $Problems.Add("$Cmd sets $key $($found.Count) time(s) in the form the gate reads (set `"$key=...`"), not once"); continue }
            $values[$key] = @($found[0].Groups['v'].Value.Split([char[]]@(' ', "`t"), [StringSplitOptions]::RemoveEmptyEntries))
        }
        # The notices: their folder, their paths with '\' (the gate compares them with '/'), and
        # the folder of the license texts of the linked packages.
        # The manual: the tree's folder (with '\'), the folder of the app folder and the file.
        foreach ($key in @('_hbs_notice_folder', '_hbs_notices', '_hbs_third_party', '_hbs_pack_programs', '_hbs_manual_from', '_hbs_manual_folder', '_hbs_manual_file')) {
            $found = [regex]::Matches($text, '(?m)^set "' + $key + '=(?<v>[^"\r\n]*)"\r?$')
            if ($found.Count -ne 1) { $Problems.Add("$Cmd sets $key $($found.Count) time(s) in the form the gate reads (set `"$key=...`"), not once"); continue }
            $values[$key] = @($found[0].Groups['v'].Value.Split([char[]]@(' ', "`t"), [StringSplitOptions]::RemoveEmptyEntries))
        }
        if ($values.Count -eq 10) {
            $binList = @($values['_hbs_bins']); $packageList = @($values['_hbs_packages'])
            $folderList = @($values['_hbs_notice_folder']); $thirdList = @($values['_hbs_third_party'])
            $notices = @()
            foreach ($name in @($values['_hbs_notices'])) {
                if ($name.IndexOf([char]'/') -ge 0) { $Problems.Add("$Cmd names the notice $name with '/'; its paths are written with '\'") }
                $notices += $name.Replace('\', '/')
            }
            # The programs of product packs, each <package>:<bin>:<pack>.
            $programs = @()
            foreach ($triple in @($values['_hbs_pack_programs'])) {
                $parts = $triple.Split(':')
                if ($parts.Count -ne 3 -or @($parts | Where-Object { $_.Length -eq 0 }).Count -gt 0) { $Problems.Add("$Cmd names the program '$triple' in _hbs_pack_programs, not <package>:<bin>:<pack>"); continue }
                $programs += [pscustomobject]@{ Package = $parts[0]; Bin = $parts[1]; Pack = $parts[2] }
            }
            if ($binList.Count -ne $packageList.Count) { $Problems.Add("$Cmd names $($binList.Count) bin(s) in _hbs_bins and $($packageList.Count) package(s) in _hbs_packages, which pair by position") }
            elseif ($folderList.Count -ne 1) { $Problems.Add("$Cmd names $($folderList.Count) folder(s) in _hbs_notice_folder, not one") }
            elseif ($thirdList.Count -ne 1) { $Problems.Add("$Cmd names $($thirdList.Count) folder(s) in _hbs_third_party, not one") }
            elseif (@($values['_hbs_manual_from']).Count -ne 1 -or @($values['_hbs_manual_folder']).Count -ne 1 -or @($values['_hbs_manual_file']).Count -ne 1) {
                $Problems.Add("$Cmd names the manual with $(@($values['_hbs_manual_from']).Count), $(@($values['_hbs_manual_folder']).Count) and $(@($values['_hbs_manual_file']).Count) word(s) in _hbs_manual_from, _hbs_manual_folder and _hbs_manual_file, not one each")
            } else {
                $manualFrom = [string]@($values['_hbs_manual_from'])[0]
                if ($manualFrom.IndexOf([char]'/') -ge 0) { $Problems.Add("$Cmd names the folder of the manual $manualFrom with '/'; its paths are written with '\'") }
                $manualDeclared = [pscustomobject]@{ From = $manualFrom.Replace('\', '/'); Folder = [string]@($values['_hbs_manual_folder'])[0]; File = [string]@($values['_hbs_manual_file'])[0] }
                $executables = @(for ($k = 0; $k -lt $binList.Count; $k++) { [pscustomobject]@{ Package = [string]$packageList[$k]; Bin = [string]$binList[$k] } })
                $result.Cmd = [pscustomobject]@{ Executables = $executables; Folders = @($values['_hbs_folders']); NoticeFolder = [string]$folderList[0]; Notices = [string[]]$notices; ThirdParty = [string]$thirdList[0]; Programs = $programs; Manual = $manualDeclared }
            }
        }
    }
    return $result
}

function Test-AppFolder([string]$Root, $Packages, [string[]]$Files, [string]$Ps1, [string]$Cmd, $Notices, $Manual) {
    # Problems (each a sentence), Layout (Get-AppLayout), Notices (Get-AppNotices, from the
    # policy entry appFolder.notices $Notices), Scripts (Read-AppScripts) and Manual
    # (Test-AppManual, from the policy entry appFolder.manual $Manual).
    $ordinal = [StringComparison]::Ordinal
    $layout = Get-AppLayout $Root $Packages $Files
    $problems = New-Object 'Collections.Generic.List[string]'
    foreach ($problem in $layout.Problems) { $problems.Add($problem) }
    $noticed = Get-AppNotices $Root $Files $Notices $problems
    if ($null -ne $noticed.Folder -and @($layout.Entries | Where-Object { [string]::Equals($_.Name, [string]$noticed.Folder, [StringComparison]::OrdinalIgnoreCase) }).Count -gt 0) {
        $problems.Add("the notices folder $($noticed.Folder)\ (policy appFolder.notices.folder) has the name of an entry the code finds in the app folder")
    }
    $scripts = Read-AppScripts $Root $Ps1 $Cmd $problems
    $fileSet = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($file in @($Files)) { [void]$fileSet.Add($file) }
    $exeEntries = @($layout.Entries | Where-Object { $_.Kind -eq 'file' })
    $folderEntries = @($layout.Entries | Where-Object { $_.Kind -eq 'folder' })
    foreach ($entry in $exeEntries) {
        if (-not $layout.Bins.ContainsKey($entry.Name.Substring(0, [Math]::Max(0, $entry.Name.Length - 4))) -or -not $entry.Name.EndsWith('.exe', $ordinal)) {
            $problems.Add("no bin target of the workspace builds $($entry.Name), which the code finds as $($entry.What)")
        }
    }
    # The scripts copy each folder from the tree's folder of the same name.
    foreach ($entry in $folderEntries) {
        if ($entry.From -and -not [string]::Equals($entry.From, $entry.Name, $ordinal)) {
            $problems.Add("the code finds $($entry.Name)\ beside the executables as $($entry.What) and reads it from the repository's $($entry.From)\ in tests; the scripts copy the tree's folder of the same name")
        }
    }
    $packFolder = @($folderEntries | Where-Object { [string]::Equals($_.Name, [string]$layout.Packs, $ordinal) })
    if ($packFolder.Count -eq 1) {
        foreach ($id in $layout.PackIds) {
            $want = "$($packFolder[0].From)/$id/pack.toml"
            if (-not $fileSet.Contains($want)) { $problems.Add("the product pack $id (hbs_files::PRODUCT_PACK_TABLE) has no $want in the tree, so the app folder would lack it") }
        }
        # A pack with a program: its manifest is in the tree and names the program; the program
        # is not (the scripts put it there from the build).
        foreach ($program in @($layout.Programs)) {
            $manifest = "$($packFolder[0].From)/$($program.Pack)/pack.toml"
            if (-not $fileSet.Contains($manifest)) { $problems.Add("the product pack $($program.Pack) (hbs_files::PRODUCT_PROGRAM_PACKS) has no $manifest in the tree, so the app folder would lack it"); continue }
            if ([IO.File]::ReadAllText((Join-Path $Root $manifest)).IndexOf('"' + $program.Path + '"', $ordinal) -lt 0) {
                $problems.Add("$manifest does not name $($program.Path), the program hbs_files::PRODUCT_PROGRAM_PACKS lists for it")
            }
            $placed = "$($packFolder[0].From)/$($program.Pack)/$($program.Path)"
            if ($fileSet.Contains($placed)) { $problems.Add("the tree holds $placed, the program the scripts put into the app folder from the build") }
        }
    }
    foreach ($script in @([pscustomobject]@{ Name = $Ps1; Declared = $scripts.Ps1 }, [pscustomobject]@{ Name = $Cmd; Declared = $scripts.Cmd })) {
        if ($null -eq $script.Declared) { continue }
        $names = [string[]]@($script.Declared.Executables | ForEach-Object { $_.Bin + '.exe' })
        $distinct = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
        foreach ($name in $names) { if (-not $distinct.Add($name)) { $problems.Add("$($script.Name) lists $name twice") } }
        foreach ($entry in $exeEntries) {
            if ([Array]::IndexOf($names, [string]$entry.Name) -lt 0) { $problems.Add("$($script.Name) does not lay out $($entry.Name), which the code finds as $($entry.What)") }
        }
        foreach ($executable in @($script.Declared.Executables)) {
            $name = $executable.Bin + '.exe'
            if (@($exeEntries | Where-Object { [string]::Equals($_.Name, $name, $ordinal) }).Count -eq 0) { $problems.Add("$($script.Name) lays out $name, which the code does not find in the app folder") }
            $owner = $null
            if (-not $layout.Bins.TryGetValue([string]$executable.Bin, [ref]$owner)) { $problems.Add("$($script.Name) builds bin $($executable.Bin) of package $($executable.Package), and no package of the workspace has that bin target") }
            elseif (-not [string]::Equals($owner, [string]$executable.Package, $ordinal)) { $problems.Add("$($script.Name) builds bin $($executable.Bin) with package $($executable.Package); that bin target belongs to $owner") }
        }
        $folders = [string[]]@($script.Declared.Folders)
        foreach ($entry in $folderEntries) {
            if ([Array]::IndexOf($folders, [string]$entry.Name) -lt 0) { $problems.Add("$($script.Name) does not copy $($entry.Name)\, which the code finds as $($entry.What)") }
        }
        foreach ($folder in $folders) {
            if (@($folderEntries | Where-Object { [string]::Equals($_.Name, $folder, $ordinal) }).Count -eq 0) { $problems.Add("$($script.Name) copies $folder\, which the code does not find in the app folder") }
        }
        # The notices: the same folder, and exactly the files of the policy entry.
        if ($null -ne $noticed.Folder -and -not [string]::Equals([string]$script.Declared.NoticeFolder, [string]$noticed.Folder, $ordinal)) {
            $problems.Add("$($script.Name) lays out the notices in $($script.Declared.NoticeFolder)\, not in $($noticed.Folder)\ (policy appFolder.notices.folder)")
        }
        $listed = [string[]]@($script.Declared.Notices)
        $distinct = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
        foreach ($name in $listed) { if (-not $distinct.Add($name)) { $problems.Add("$($script.Name) lists the notice $name twice") } }
        foreach ($name in $noticed.Files) {
            if (-not $distinct.Contains($name)) { $problems.Add("$($script.Name) does not lay out $name, a notice of the app folder (policy appFolder.notices)") }
        }
        foreach ($name in $distinct) {
            if ([Array]::IndexOf([string[]]$noticed.Files, $name) -lt 0) { $problems.Add("$($script.Name) lays out $name, which is not a notice of the app folder (policy appFolder.notices)") }
        }
        # The license texts of the linked packages: the folder of the policy entry, copied whole.
        if ($null -ne $noticed.ThirdParty -and -not [string]::Equals([string]$script.Declared.ThirdParty, [string]$noticed.ThirdParty.Folder, $ordinal)) {
            $problems.Add("$($script.Name) copies the license texts of the linked packages from $($script.Declared.ThirdParty)\, not from $($noticed.ThirdParty.Folder)\ (policy appFolder.notices.thirdParty.folder)")
        }
        # The programs of product packs: exactly those of the code, each built by the package
        # whose bin target it is.
        $wanted = [string[]]@($layout.Programs | ForEach-Object { "$($_.Pack):$($_.Bin)" })
        $distinct = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
        foreach ($program in @($script.Declared.Programs)) {
            $key = "$($program.Pack):$($program.Bin)"
            if (-not $distinct.Add($key)) { $problems.Add("$($script.Name) lists the program $($program.Bin).exe of the product pack $($program.Pack) twice") }
            if ([Array]::IndexOf($wanted, $key) -lt 0) { $problems.Add("$($script.Name) puts $($program.Bin).exe into $($layout.Packs)\$($program.Pack)\bin\, which hbs_files::PRODUCT_PROGRAM_PACKS does not list as a program of the product pack $($program.Pack)") }
            $owner = $null
            if (-not $layout.Bins.TryGetValue([string]$program.Bin, [ref]$owner)) { $problems.Add("$($script.Name) builds bin $($program.Bin) of package $($program.Package), and no package of the workspace has that bin target") }
            elseif (-not [string]::Equals($owner, [string]$program.Package, $ordinal)) { $problems.Add("$($script.Name) builds bin $($program.Bin) with package $($program.Package); that bin target belongs to $owner") }
        }
        foreach ($program in @($layout.Programs)) {
            if (-not $distinct.Contains("$($program.Pack):$($program.Bin)")) { $problems.Add("$($script.Name) does not put $($program.Bin).exe into $($layout.Packs)\$($program.Pack)\bin\, the program $($program.Path) of the product pack $($program.Pack) (hbs_files::PRODUCT_PROGRAM_PACKS)") }
        }
    }
    $manualChecked = Test-AppManual $Root $layout $noticed $Manual $scripts $Ps1 $Cmd $fileSet $problems
    return [pscustomobject]@{ Problems = $problems.ToArray(); Layout = $layout; Notices = $noticed; Scripts = $scripts; Manual = $manualChecked }
}

function Test-AppManual([string]$Root, $Layout, $Noticed, $Spec, $Scripts, [string]$Ps1, [string]$Cmd, $FileSet, $Problems) {
    # The manual of the app folder (UXR-FLOW judgment 2): the code names the folder of the app
    # folder and the file in it the app opens (Layout.Manual, MANUAL_IN_APP_FOLDER); the policy
    # entry appFolder.manual ($Spec) names the tree's folder (from) that both scripts copy whole
    # there. The manual is in the tree; every picture it shows (an image link, or a link to a
    # picture file) lies in that folder and is in the tree, so the copy holds it; each script
    # names the same folder, file and tree's folder. Returns Folder, File, From, Pictures (the
    # repository paths of the pictures, in ordinal order) and Outside (how many of its links
    # lead out of the tree's folder, which the copy does not hold); $null when the code, the
    # entry or the manual cannot be read. Each problem is added to $Problems. The links are read
    # with the parser of tools\lib\links.ps1 (Initialize-MarkdownLinks, Resolve-LinkPath).
    $ordinal = [StringComparison]::Ordinal
    $code = $Layout.Manual
    if ($null -eq $code) { return $null }
    $where = "$($code.Folder)\$($code.File)"
    if ($null -eq $Spec) {
        $Problems.Add("the policy entry appFolder has no manual entry, so nothing names the tree's folder that the scripts copy to $($code.Folder)\, where the app opens $where (MANUAL_IN_APP_FOLDER)")
        return $null
    }
    $from = ''
    if ($Spec.PSObject.Properties['from'] -and $Spec.from -is [string]) { $from = [string]$Spec.from }
    if ($from -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_.-]*(?:/[A-Za-z0-9][A-Za-z0-9_.-]*)*$') {
        $Problems.Add("the policy entry appFolder.manual.from must be a folder of the tree written with '/', not '$from'")
        return $null
    }
    $taken = @(@($Layout.Entries | ForEach-Object { [string]$_.Name }) + @([string]$Noticed.Folder) + @('DEV-BUILD.txt'))
    if (@($taken | Where-Object { [string]::Equals($_, [string]$code.Folder, [StringComparison]::OrdinalIgnoreCase) }).Count -gt 0) {
        $Problems.Add("the manual's folder $($code.Folder)\ (MANUAL_IN_APP_FOLDER) has the name of another entry of the app folder")
    }
    foreach ($script in @([pscustomobject]@{ Name = $Ps1; Declared = $Scripts.Ps1 }, [pscustomobject]@{ Name = $Cmd; Declared = $Scripts.Cmd })) {
        if ($null -eq $script.Declared) { continue }
        $declared = $script.Declared.Manual
        if (-not [string]::Equals([string]$declared.From, $from, $ordinal)) { $Problems.Add("$($script.Name) copies the manual from $($declared.From)/, not from $from/ (policy appFolder.manual.from)") }
        if (-not [string]::Equals([string]$declared.Folder, [string]$code.Folder, $ordinal)) { $Problems.Add("$($script.Name) lays out the manual in $($declared.Folder)\, not in $($code.Folder)\, where the app opens $where (MANUAL_IN_APP_FOLDER)") }
        if (-not [string]::Equals([string]$declared.File, [string]$code.File, $ordinal)) { $Problems.Add("$($script.Name) checks the tree for the manual $($declared.File), not $($code.File), which the app opens (MANUAL_IN_APP_FOLDER)") }
    }
    $document = "$from/$($code.File)"
    if (-not $FileSet.Contains($document)) {
        $Problems.Add("$document, the manual the app opens as $where, is not in the tree")
        return $null
    }
    # The links of the manual, taken from the folder it lies in, as the links stage takes them.
    Initialize-MarkdownLinks
    $pictures = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    $outside = 0
    foreach ($link in [HbsGate.Markdown]::Parse([IO.File]::ReadAllText((Join-Path $Root $document))).Links) {
        $destination = [string]$link.Destination
        if ($destination -match '^(?:[A-Za-z][A-Za-z0-9+.\-]*:|//)') { continue }
        $pathPart = $destination
        $hash = $pathPart.IndexOf([char]'#')
        if ($hash -ge 0) { $pathPart = $pathPart.Substring(0, $hash) }
        $query = $pathPart.IndexOf([char]'?')
        if ($query -ge 0) { $pathPart = $pathPart.Substring(0, $query) }
        $pathPart = [Uri]::UnescapeDataString($pathPart)
        if ($pathPart.Length -eq 0) { continue }
        $path = Resolve-LinkPath $from $pathPart
        $inside = $null -ne $path -and $path.StartsWith("$from/", $ordinal)
        $picture = [string]::Equals([string]$link.Kind, 'image', $ordinal) -or $pathPart -match '(?i)\.(?:png|jpe?g|gif|svg|webp|bmp)$'
        if (-not $picture) {
            if (-not $inside) { $outside++ }
            continue
        }
        if (-not $inside) { $Problems.Add("${document}:$($link.Line) shows the picture $path, which lies outside $from/, so the app folder's $($code.Folder)\ would lack it"); continue }
        if (-not $FileSet.Contains($path)) { $Problems.Add("${document}:$($link.Line) shows the picture $path, which is not in the tree"); continue }
        [void]$pictures.Add($path)
    }
    return [pscustomobject]@{ Folder = [string]$code.Folder; File = [string]$code.File; From = $from; Pictures = [string[]]@($pictures); Outside = $outside }
}

# ---- vendored sources -----------------------------------------------------------------------
# The external packages of Cargo.lock lie in the folder vendor\ of the tree, and cargo takes them
# from there only: .cargo\config.toml replaces crates.io and every git source of the lock with that
# folder and runs offline (ADR 0055; tools\README.md, "Vendored sources"). tools\vendor.ps1 writes
# the folder and the configuration file from Cargo.lock and cargo's own copy of the sources (cargo
# vendor, offline). The vendor stage checks, offline, that the tree holds what it writes:
# - vendor\ holds one folder <name>-<version> for each package of Cargo.lock that has a source, no
#   other folder, and beside them .gitignore (Get-VendorIgnore) and nothing else; every file below
#   it is one git lists (no ignore rule of the repository hides one) and no link;
# - each folder holds .cargo-checksum.json as the script writes it (Format-VendorChecksum): the
#   SHA-256 of each other file of the folder, no file more or less, and the package's checksum of
#   Cargo.lock (null for a git source); each file has the bytes listed; no .gitignore or
#   .gitattributes (git would read them as rules for the files beside them);
# - .cargo\config.toml is the text Format-VendorConfig writes for the git sources of the lock;
# - with cargo reading vendor\ (Test-VendorShape): cargo metadata reads each package from its
#   folder; a package that a build of the workspace compiles for x86_64-pc-windows-msvc (cargo
#   tree, Get-VendorTreeCommand: normal, build and dev dependencies, all features) keeps its
#   sources; any other package holds its manifest and an empty file at the source path of each of
#   its targets, so cargo reads the same package and no code of it is in the tree.
# Not seen offline: whether the bytes of a file are those of the package's archive on crates.io
# or of the git commit. Cargo.lock holds the SHA-256 of the archive, and the tree holds the files,
# not the archive. One changed byte fails (the SHA-256 listed); a file changed together with its
# line in .cargo-checksum.json does not. tools\vendor.ps1, run where cargo keeps the sources,
# writes each file anew, and git shows what differs.
# tools\vendor.ps1 and tools\test-gate.ps1 define these functions from their text here; they take
# every input as an argument and use nothing else of this script.

function Read-CargoLock([string]$Text, $Problems) {
    # The packages of the Cargo.lock text $Text in file order: Name, Version, Source ('' for a
    # package without one: a workspace member) and Checksum ($null when the lock holds none). A
    # package without a name or a version is a problem added to $Problems.
    $ordinal = [StringComparison]::Ordinal
    $packages = New-Object 'Collections.Generic.List[object]'
    $current = $null
    $shape = New-Object Text.RegularExpressions.Regex('^(?<key>name|version|source|checksum) = "(?<value>[^"\\]*)"$')
    foreach ($raw in $Text.Split([char]"`n")) {
        $line = $raw.TrimEnd([char]"`r")
        if ([string]::Equals($line, '[[package]]', $ordinal)) {
            $current = [pscustomobject]@{ Name = ''; Version = ''; Source = ''; Checksum = $null }
            $packages.Add($current)
            continue
        }
        if ($line.StartsWith('[', $ordinal)) { $current = $null; continue }
        if ($null -eq $current) { continue }
        $m = $shape.Match($line)
        if (-not $m.Success) { continue }
        $key = $m.Groups['key'].Value
        $value = $m.Groups['value'].Value
        if ([string]::Equals($key, 'name', $ordinal)) { $current.Name = $value }
        elseif ([string]::Equals($key, 'version', $ordinal)) { $current.Version = $value }
        elseif ([string]::Equals($key, 'source', $ordinal)) { $current.Source = $value }
        else { $current.Checksum = $value }
    }
    foreach ($package in $packages) {
        if ($package.Name.Length -eq 0 -or $package.Version.Length -eq 0) { $Problems.Add("Cargo.lock has a package without a name or a version (name '$($package.Name)', version '$($package.Version)')") }
    }
    return $packages.ToArray()
}

function Get-VendorSource([string]$Source) {
    # How tools\vendor.ps1 takes the packages of the lock source $Source: Kind 'registry' for
    # crates.io; Kind 'git' with Key (the source without its commit, as cargo names it in its
    # configuration), Url, Spec ('rev', 'branch', 'tag' or '' for the default branch) and Value;
    # $null for any other source (no other registry is vendored).
    if ([string]::Equals($Source, 'registry+https://github.com/rust-lang/crates.io-index', [StringComparison]::Ordinal)) {
        return [pscustomobject]@{ Kind = 'registry'; Key = ''; Url = ''; Spec = ''; Value = '' }
    }
    $m = [regex]::Match($Source, '^git\+(?<url>[A-Za-z][A-Za-z0-9+.-]*://[^?#\s"\\]+)(?:\?(?<spec>rev|branch|tag)=(?<value>[^#&\s"\\]+))?#(?<commit>[0-9a-f]{40}|[0-9a-f]{64})$')
    if (-not $m.Success) { return $null }
    $key = 'git+' + $m.Groups['url'].Value
    $spec = ''
    $value = ''
    if ($m.Groups['spec'].Success) {
        $spec = $m.Groups['spec'].Value
        $value = $m.Groups['value'].Value
        $key += "?$spec=$value"
    }
    return [pscustomobject]@{ Kind = 'git'; Key = $key; Url = $m.Groups['url'].Value; Spec = $spec; Value = $value }
}

function Format-VendorConfig($GitSources, [string]$Directory) {
    # The text of .cargo\config.toml (LF line ends) for the git sources $GitSources of the lock
    # (Get-VendorSource, Kind 'git'), each once, in ordinal order of their keys: offline, crates.io
    # and each git source replaced with the directory source $Directory (the file names vendor;
    # tools\vendor.ps1 also names its own work folder this way, with '/'). It sets no build jobs:
    # a plain cargo build takes cargo's default for the PC, and the four jobs of the multi-worktree
    # arrangement are passed by the scripts that keep its rules (tools\README.md, "Build tokens").
    # For an MSVC target it links the C runtime statically (+crt-static, package REV-CRT): every
    # executable carries the VC++ runtime and the UCRT it uses and imports no DLL of them, so the
    # app folder and the portable ZIP run on a PC without the VC++ Redistributable (C code that the
    # cc crate builds follows the same flag with /MT).
    $sources = New-Object 'Collections.Generic.SortedDictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($source in @($GitSources)) { if (-not $sources.ContainsKey($source.Key)) { $sources[$source.Key] = $source } }
    $lines = New-Object 'Collections.Generic.List[string]'
    $lines.Add('# Written by tools\vendor.ps1 from Cargo.lock; the gate checks that it is this text (tools\README.md,')
    $lines.Add('# "Vendored sources"). Cargo takes every external package from vendor\ and never uses the network')
    $lines.Add('# (ADR 0055). No build jobs here: a plain cargo build takes cargo''s default for the PC. The gate,')
    $lines.Add('# and tools\cargo.ps1 and tools\cargo.cmd in the multi-worktree arrangement, pass "-j 4" themselves.')
    $lines.Add('# The C runtime of an MSVC target is linked statically: no executable imports the DLLs of the')
    $lines.Add('# VC++ runtime or the UCRT, so the app folder runs without the VC++ Redistributable (REV-CRT).')
    $lines.Add('[net]')
    $lines.Add('offline = true')
    $lines.Add('')
    $lines.Add('[target.''cfg(target_env = "msvc")'']')
    $lines.Add('rustflags = ["-C", "target-feature=+crt-static"]')
    $lines.Add('')
    $lines.Add('[source.crates-io]')
    $lines.Add('replace-with = "vendored-sources"')
    foreach ($source in $sources.Values) {
        $lines.Add('')
        $lines.Add("[source.`"$($source.Key)`"]")
        $lines.Add("git = `"$($source.Url)`"")
        if ($source.Spec.Length -gt 0) { $lines.Add("$($source.Spec) = `"$($source.Value)`"") }
        $lines.Add('replace-with = "vendored-sources"')
    }
    $lines.Add('')
    $lines.Add('[source.vendored-sources]')
    $lines.Add("directory = `"$Directory`"")
    return ($lines.ToArray() -join "`n") + "`n"
}

function Format-VendorJsonString([string]$Text) {
    # $Text as a JSON string: '"' and '\' escaped, control characters as \u00XX, the rest as is.
    $builder = New-Object Text.StringBuilder
    [void]$builder.Append('"')
    foreach ($c in $Text.ToCharArray()) {
        if ($c -eq [char]'"' -or $c -eq [char]'\') { [void]$builder.Append('\').Append($c) }
        elseif ([int]$c -lt 0x20) { [void]$builder.Append(('\u{0:x4}' -f [int]$c)) }
        else { [void]$builder.Append($c) }
    }
    return $builder.Append('"').ToString()
}

function Format-VendorChecksum($Files, $Links, $Package) {
    # The text of a package folder's .cargo-checksum.json as tools\vendor.ps1 writes it, in the
    # form cargo's directory source reads: the SHA-256 of each other file of the folder ($Files:
    # path below the folder with '/' -> 64 lowercase hexadecimal digits); when $Links holds any,
    # the files that are symbolic links in their git source, each -> the repository path of the
    # file whose bytes it holds (cargo reads no such entry and passes over it); the package's
    # checksum of Cargo.lock ($Package, or $null). Paths in ordinal order; no space, no line end.
    $objects = @()
    foreach ($map in @($Files, $Links)) {
        $paths = New-Object 'Collections.Generic.List[string]'
        if ($null -ne $map) { foreach ($path in @($map.Keys)) { $paths.Add([string]$path) } }
        $sorted = $paths.ToArray()
        [Array]::Sort($sorted, [StringComparer]::Ordinal)
        $objects += ,@(foreach ($path in $sorted) { (Format-VendorJsonString $path) + ':' + (Format-VendorJsonString ([string]$map[$path])) })
    }
    $text = '{"files":{' + ($objects[0] -join ',') + '}'
    if (@($objects[1]).Count -gt 0) { $text += ',"links":{' + ($objects[1] -join ',') + '}' }
    # (PowerShell names are not case-sensitive: a local $package would be the parameter.)
    $tail = 'null'
    if ($null -ne $Package) { $tail = '"' + [string]$Package + '"' }
    return $text + ',"package":' + $tail + '}'
}

function Read-VendorChecksum([string]$Text) {
    # The files, the links and the package checksum of a .cargo-checksum.json text in the form
    # Format-VendorChecksum writes: Files (path -> SHA-256), Links (path -> repository path; empty
    # when the text has none), both ordinal, and Package ($null for null); $null for any other text.
    $string = '"(?<{0}>(?:[^"\\\x00-\x1f]|\\["\\]|\\u[0-9a-f]{{4}})*)"'
    $entry = New-Object Text.RegularExpressions.Regex(('\G,?' + ($string -f 'key') + ':' + ($string -f 'value')))
    $escape = New-Object Text.RegularExpressions.Regex('\\(?:u(?<code>[0-9a-f]{4})|(?<char>["\\]))')
    $unescape = {
        param([string]$Raw)
        return $escape.Replace($Raw, {
                param($found)
                if ($found.Groups['code'].Success) { return [string][char][Convert]::ToInt32($found.Groups['code'].Value, 16) }
                return $found.Groups['char'].Value
            })
    }
    $maps = @{}
    $at = 0
    foreach ($name in @('files', 'links')) {
        $head = '{"' + $name + '":{'
        if (-not [string]::Equals($name, 'files', [StringComparison]::Ordinal)) { $head = ',"' + $name + '":{' }
        $map = New-Object 'Collections.Generic.SortedDictionary[string,string]' ([StringComparer]::Ordinal)
        $maps[$name] = $map
        if ($Text.Length -lt $at + $head.Length -or -not [string]::Equals($Text.Substring($at, $head.Length), $head, [StringComparison]::Ordinal)) {
            if ([string]::Equals($name, 'files', [StringComparison]::Ordinal)) { return $null }
            continue
        }
        $at += $head.Length
        while ($at -lt $Text.Length -and $Text[$at] -ne [char]'}') {
            $m = $entry.Match($Text, $at)
            if (-not $m.Success) { return $null }
            $key = & $unescape $m.Groups['key'].Value
            if ($map.ContainsKey($key)) { return $null }
            $map[$key] = & $unescape $m.Groups['value'].Value
            $at += $m.Length
        }
        $at++
    }
    $last = [regex]::Match($Text.Substring([Math]::Min($at, $Text.Length)), '^,"package":(?:null|"(?<package>[0-9a-f]{64})")\}$')
    if (-not $last.Success) { return $null }
    foreach ($hash in $maps['files'].Values) { if ($hash -cnotmatch '^[0-9a-f]{64}$') { return $null } }
    $sum = $null
    if ($last.Groups['package'].Success) { $sum = $last.Groups['package'].Value }
    # Only the one form: the same files, links and package give the same text.
    if (-not [string]::Equals((Format-VendorChecksum $maps['files'] $maps['links'] $sum), $Text, [StringComparison]::Ordinal)) { return $null }
    return [pscustomobject]@{ Files = $maps['files']; Links = $maps['links']; Package = $sum }
}

function Get-VendorIgnore {
    # The text of vendor\.gitignore as tools\vendor.ps1 writes it. Its one rule keeps every file
    # below vendor\ visible to git whatever the repository's rules say: the root .gitignore ignores
    # every folder named target, and a package may hold one (cc holds src\target\).
    return ("# Written by tools\vendor.ps1. The package sources below this folder are kept as cargo vendor copies`n" +
        "# them: no ignore rule of the repository applies to them (tools\README.md, `"Vendored sources`").`n" +
        "!*`n")
}

function Get-VendorTreeCommand {
    # The cargo arguments that print each package a build of the workspace compiles for
    # x86_64-pc-windows-msvc, one per line: normal, build and dev dependencies, all features. What
    # the gate's clippy and tests stages and ops\build-app.ps1 build is a part of it.
    return [string[]]@('tree', '--workspace', '--locked', '--offline', '--target', 'x86_64-pc-windows-msvc', '-e', 'normal,build,dev',
        '--all-features', '--prefix', 'none', '--format', '{p}')
}

function Get-VendorFileHash([string]$Path, $Sha) {
    # The SHA-256 of the file $Path (lowercase hexadecimal), with the hash object $Sha.
    $stream = [IO.File]::OpenRead($Path)
    try { return [BitConverter]::ToString($Sha.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() } finally { $stream.Dispose() }
}

function Test-VendorFiles([string]$Root, [string]$LockText, [string[]]$Files, $ConfigText, $Problems) {
    # Checks, without cargo, the folder vendor\ of the tree $Root against the Cargo.lock text
    # $LockText: $Files are the repository paths below vendor/ that git lists (tracked, and
    # untracked not ignored, that are on disk); $ConfigText is the text of .cargo\config.toml
    # ($null when it is missing). Each problem is added to $Problems. Returns Packages (each lock
    # package with a source: Name, Version, Source, Checksum, Kind, Dir, and Files and Links as its
    # .cargo-checksum.json lists them, the paths below its folder -> the SHA-256, -> the repository
    # path a symbolic link of git names; $null when that file is not read), Git (the git sources),
    # Files and Bytes (what vendor\ holds).
    $ordinal = [StringComparison]::Ordinal
    $folder = 'vendor'
    $before = $Problems.Count
    $lockProblems = New-Object 'Collections.Generic.List[string]'
    $locked = @(Read-CargoLock $LockText $lockProblems)
    foreach ($problem in $lockProblems) { $Problems.Add($problem) }
    $packages = New-Object 'Collections.Generic.List[object]'
    $byDir = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::OrdinalIgnoreCase)
    $git = New-Object 'Collections.Generic.List[object]'
    $gitKeys = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($lock in $locked) {
        if ($lock.Source.Length -eq 0) { continue }
        $source = Get-VendorSource $lock.Source
        if ($null -eq $source) { $Problems.Add("Cargo.lock takes $($lock.Name) $($lock.Version) from $($lock.Source), a source tools\vendor.ps1 does not vendor (crates.io and git sources only)"); continue }
        $dir = "$($lock.Name)-$($lock.Version)"
        $package = [pscustomobject]@{ Name = $lock.Name; Version = $lock.Version; Source = $lock.Source; Checksum = $lock.Checksum; Kind = $source.Kind; Dir = $dir; Files = $null; Links = $null }
        if ($byDir.ContainsKey($dir)) { $Problems.Add("Cargo.lock has $($lock.Name) $($lock.Version) from $($byDir[$dir].Source) and from $($lock.Source); both would be the folder $folder/$dir/"); continue }
        $byDir[$dir] = $package
        $packages.Add($package)
        if ([string]::Equals($source.Kind, 'git', $ordinal) -and $gitKeys.Add($source.Key)) { $git.Add($source) }
    }

    # .cargo\config.toml: the text the script writes for these sources.
    $config = Format-VendorConfig $git.ToArray() $folder
    if ($null -eq $ConfigText) { $Problems.Add('.cargo/config.toml is missing: run tools\vendor.ps1, which writes it') }
    elseif (-not [string]::Equals($ConfigText, $config, $ordinal)) {
        $Problems.Add('.cargo/config.toml is not the text tools\vendor.ps1 writes for the sources of Cargo.lock (crates.io and each git source taken from vendor/, offline): run it')
    }

    # The files below vendor\ by package folder; vendor\.gitignore; nothing else.
    $listed = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $groups = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    $ignore = $false
    foreach ($path in @($Files)) {
        [void]$listed.Add($path)
        if (-not $path.StartsWith($folder + '/', $ordinal)) { $Problems.Add("$path is not below $folder/ as the tree writes it (another letter case)"); continue }
        $rest = $path.Substring($folder.Length + 1)
        $slash = $rest.IndexOf([char]'/')
        if ($slash -lt 0) {
            if ([string]::Equals($rest, '.gitignore', $ordinal)) { $ignore = $true }
            else { $Problems.Add("$path is no file tools\vendor.ps1 writes: $folder/ holds one folder for each package of Cargo.lock and .gitignore") }
            continue
        }
        $dir = $rest.Substring(0, $slash)
        if (-not $groups.ContainsKey($dir)) { $groups[$dir] = New-Object 'Collections.Generic.List[string]' }
        $groups[$dir].Add($rest.Substring($slash + 1))
    }
    $ignorePath = Join-Path $Root "$folder\.gitignore"
    if ($packages.Count -gt 0) {
        if (-not $ignore) { $Problems.Add("$folder/.gitignore is missing: run tools\vendor.ps1, which writes it") }
        elseif (-not [string]::Equals([IO.File]::ReadAllText($ignorePath, (New-Object Text.UTF8Encoding($false))), (Get-VendorIgnore), $ordinal)) {
            $Problems.Add("$folder/.gitignore is not the text tools\vendor.ps1 writes: run it")
        }
    } elseif ($ignore) { $Problems.Add("$folder/.gitignore is there, and Cargo.lock names no external package: tools\vendor.ps1 writes nothing below $folder/ then") }

    # What is on disk below vendor\: no link, and every file one git lists.
    $base = Join-Path $Root $folder
    if ([IO.Directory]::Exists($base)) {
        $pending = New-Object 'Collections.Generic.Stack[IO.DirectoryInfo]'
        $pending.Push((New-Object IO.DirectoryInfo $base))
        while ($pending.Count -gt 0) {
            $dir = $pending.Pop()
            if (($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { $Problems.Add("$($dir.FullName.Substring($Root.Length + 1).Replace('\', '/')) is a link; $folder/ holds no link"); continue }
            foreach ($entry in $dir.GetFileSystemInfos()) {
                if ($entry -is [IO.DirectoryInfo]) { $pending.Push($entry); continue }
                $relative = $entry.FullName.Substring($Root.Length + 1).Replace('\', '/')
                if (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { $Problems.Add("$relative is a link; $folder/ holds no link"); continue }
                if (-not $listed.Contains($relative)) { $Problems.Add("$relative is on disk, and git does not list it (an ignore rule hides it): tools\vendor.ps1 writes $folder/.gitignore so that none does") }
            }
        }
    }

    # Each package's folder: .cargo-checksum.json, and each file with the bytes it lists.
    $sha = [Security.Cryptography.SHA256]::Create()
    $fileCount = 0
    $bytes = [int64]0
    try {
        foreach ($package in $packages) {
            $label = "$($package.Name) $($package.Version)"
            $shown = Get-ThirdPartySource $package.Source
            if ($null -eq $shown) { $shown = $package.Source }
            if (-not $groups.ContainsKey($package.Dir)) {
                $Problems.Add("$folder/$($package.Dir)/ is missing: Cargo.lock names $label ($shown); run tools\vendor.ps1")
                continue
            }
            $inner = $groups[$package.Dir].ToArray()
            $checksumPath = Join-Path $base "$($package.Dir)\.cargo-checksum.json"
            if ([Array]::IndexOf([string[]]$inner, '.cargo-checksum.json') -lt 0) { $Problems.Add("$folder/$($package.Dir)/.cargo-checksum.json is missing: run tools\vendor.ps1"); continue }
            $text = $null
            try { $text = (New-Object Text.UTF8Encoding($false, $true)).GetString([IO.File]::ReadAllBytes($checksumPath)) } catch [Text.DecoderFallbackException] { $text = $null }
            $checksum = $null
            if ($null -ne $text) { $checksum = Read-VendorChecksum $text }
            if ($null -eq $checksum) { $Problems.Add("$folder/$($package.Dir)/.cargo-checksum.json is not in the form tools\vendor.ps1 writes: run it"); continue }
            $package.Files = $checksum.Files
            $package.Links = $checksum.Links
            foreach ($name in $checksum.Links.Keys) {
                if (-not [string]::Equals($package.Kind, 'git', $ordinal)) { $Problems.Add("$folder/$($package.Dir)/.cargo-checksum.json records $name as a symbolic link of git, and $label does not come from a git source"); break }
                if (-not $checksum.Files.ContainsKey($name)) { $Problems.Add("$folder/$($package.Dir)/.cargo-checksum.json records $name as a symbolic link of git, and does not list that file") }
            }
            # The package checksum: Cargo.lock's for a crates.io package, none for a git source.
            $want = $null
            if ([string]::Equals($package.Kind, 'registry', $ordinal)) { $want = $package.Checksum }
            $have = $checksum.Package
            $same = ($null -eq $have -and $null -eq $want) -or ($null -ne $have -and $null -ne $want -and [string]::Equals($have, $want, $ordinal))
            if (-not $same) {
                $shownHave = 'null'; if ($null -ne $have) { $shownHave = $have }
                $shownWant = 'none'; if ($null -ne $want) { $shownWant = $want }
                $Problems.Add("$folder/$($package.Dir)/.cargo-checksum.json gives the package checksum $shownHave; Cargo.lock has $shownWant for $label")
            }
            $present = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
            foreach ($name in $inner) {
                if ([string]::Equals($name, '.cargo-checksum.json', $ordinal)) { continue }
                [void]$present.Add($name)
                $leaf = $name.Substring($name.LastIndexOf([char]'/') + 1)
                if ($leaf -match '^(?i:\.gitignore|\.gitattributes)$') {
                    $Problems.Add("$folder/$($package.Dir)/$name would be read by git as rules for the files beside it; tools\vendor.ps1 takes no package that holds one")
                }
                if (-not $checksum.Files.ContainsKey($name)) { $Problems.Add("$folder/$($package.Dir)/$name is not listed in its .cargo-checksum.json"); continue }
                $full = Join-Path $base "$($package.Dir)\$($name.Replace('/', '\'))"
                $hash = Get-VendorFileHash $full $sha
                $fileCount++
                $bytes += (New-Object IO.FileInfo $full).Length
                if (-not [string]::Equals($hash, $checksum.Files[$name], $ordinal)) {
                    $Problems.Add("$folder/$($package.Dir)/$name does not have the bytes its .cargo-checksum.json lists (SHA-256 $hash, listed $($checksum.Files[$name]))")
                }
            }
            foreach ($name in $checksum.Files.Keys) {
                if (-not $present.Contains($name)) { $Problems.Add("$folder/$($package.Dir)/$name is listed in its .cargo-checksum.json and is not in the tree") }
            }
        }
    } finally { $sha.Dispose() }
    foreach ($dir in $groups.Keys) {
        if (-not $byDir.ContainsKey($dir)) { $Problems.Add("$folder/$dir/ is no package of Cargo.lock: tools\vendor.ps1 removes it") }
        elseif (-not [string]::Equals($byDir[$dir].Dir, $dir, $ordinal)) { $Problems.Add("$folder/$dir/ differs only in letter case from $folder/$($byDir[$dir].Dir)/, the folder of $($byDir[$dir].Name) $($byDir[$dir].Version)") }
    }
    return [pscustomobject]@{ Packages = $packages.ToArray(); Git = $git.ToArray(); Files = $fileCount; Bytes = $bytes; Clean = ($Problems.Count -eq $before) }
}

function Test-VendorShape([string]$Root, $Vendor, $Packages, [string[]]$WorkspaceIds, [string[]]$TreeLines, $Problems) {
    # Checks the packages of $Vendor (Test-VendorFiles) against what cargo reports while it reads
    # vendor\: cargo metadata ($Packages, $WorkspaceIds) reads each from its folder; a package the
    # build of the workspace compiles (the cargo tree lines $TreeLines of Get-VendorTreeCommand)
    # keeps its sources, and any other holds its manifest (Cargo.toml) and an empty file at the
    # source path of each of its targets, nothing else. Each problem is added to $Problems.
    # Returns Built, Manifests (the packages that hold only their manifest) and StandIns.
    $ordinal = [StringComparison]::Ordinal
    $empty = 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
    $folder = 'vendor'
    # Packages without a source (the members, and path packages, which the layers stage judges)
    # are not in vendor\.
    $members = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($id in @($WorkspaceIds)) { [void]$members.Add($id) }
    foreach ($package in @($Packages)) { if ([string]::IsNullOrEmpty([string]$package.source)) { [void]$members.Add([string]$package.id) } }
    $built = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($package in @(Read-LinkedPackages $TreeLines $Packages ([string[]]@($members)) $Problems)) { [void]$built.Add([string]$package.id) }
    $vendored = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($package in @($Vendor.Packages)) { $vendored[$package.Name + [char]0 + $package.Version + [char]0 + $package.Source] = $package }
    $manifests = 0
    $standIns = 0
    foreach ($package in @($Packages)) {
        if ($members.Contains([string]$package.id)) { continue }
        $label = "$($package.name) $($package.version)"
        $key = [string]$package.name + [char]0 + [string]$package.version + [char]0 + [string]$package.source
        if (-not $vendored.ContainsKey($key)) { $Problems.Add("cargo metadata names $label from $($package.source), which Cargo.lock does not name"); continue }
        $entry = $vendored[$key]
        $dir = [IO.Path]::GetDirectoryName([string]$package.manifest_path)
        $want = Join-Path $Root "$folder\$($entry.Dir)"
        if (-not [string]::Equals($dir.TrimEnd('\'), $want, [StringComparison]::OrdinalIgnoreCase)) {
            $Problems.Add("cargo reads $label from $dir, not from $folder/$($entry.Dir)/ (.cargo/config.toml)")
            continue
        }
        if ($built.Contains([string]$package.id) -or $null -eq $entry.Files) { continue }
        # A package the build does not compile: its manifest and an empty stand-in for each target.
        $manifests++
        $expected = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::Ordinal)
        $expected['Cargo.toml'] = 'the manifest'
        foreach ($target in @($package.targets)) {
            $path = [string]$target.src_path
            if (-not $path.StartsWith($dir + '\', [StringComparison]::OrdinalIgnoreCase)) { $Problems.Add("the $(@($target.kind) -join ', ') target $($target.name) of $label has its source outside its folder: $path"); continue }
            $relative = $path.Substring($dir.Length + 1).Replace('\', '/')
            if ($expected.ContainsKey($relative)) { continue }
            $expected[$relative] = "the source of its $(@($target.kind) -join ', ') target $($target.name)"
            $standIns++
        }
        foreach ($name in $entry.Files.Keys) {
            if (-not $expected.ContainsKey($name)) {
                $Problems.Add("$folder/$($entry.Dir)/$name is more than tools\vendor.ps1 keeps of $label, which the build of the workspace for x86_64-pc-windows-msvc does not compile: its manifest and an empty file at the source path of each of its targets")
            } elseif (-not [string]::Equals($name, 'Cargo.toml', $ordinal) -and -not [string]::Equals($entry.Files[$name], $empty, $ordinal)) {
                $Problems.Add("$folder/$($entry.Dir)/$name is not empty: $label is not compiled by the build of the workspace for x86_64-pc-windows-msvc, so its targets' sources are empty stand-ins")
            }
        }
        foreach ($name in $expected.Keys) {
            if (-not $entry.Files.ContainsKey($name)) { $Problems.Add("$folder/$($entry.Dir)/$name is missing: $label keeps $($expected[$name])") }
        }
        if ($null -ne $entry.Links -and $entry.Links.Count -gt 0) { $Problems.Add("$folder/$($entry.Dir)/.cargo-checksum.json records symbolic links of git, and $label keeps only its manifest and empty stand-ins") }
    }
    return [pscustomobject]@{ Built = $built.Count; Manifests = $manifests; StandIns = $standIns }
}

# ---- third-party licenses -------------------------------------------------------------------
# The external packages the product executables link and the license texts their sources hold
# (docs\architecture\dependencies.md 5: the notices go with the installation; tools\README.md,
# "Third-party licenses"). The tree's folder of the policy entry appFolder.notices.thirdParty
# holds them: README.md lists each package with its version (Cargo.lock), source, license
# expression (its manifest) and license files, and texts\ holds each text once, named by its
# SHA-256. tools\third-party.ps1 writes the folder; the layers stage checks that the tree holds
# what it would write. What is linked is what cargo tree reports for the packages whose bin
# targets build the app folder's executables: target x86_64-pc-windows-msvc, normal
# dependencies (procedural macros and what they use among them), the features a build of those
# packages turns on. Its feature resolution is the build's; the resolve of cargo metadata also
# turns on the features dev-dependencies ask for, so it names packages the product never
# compiles. Every cargo command runs offline and reads the sources from vendor\ (section
# "vendored sources"). A text is the bytes of a file of the package's source as cargo reads it
# there: the files directly in its folder named LICENSE*, LICENCE*, COPYING*, COPYRIGHT*,
# NOTICE* or UNLICENSE* (any letter case) and the manifest's license-file; for a file that is a
# symbolic link in a git source, tools\vendor.ps1 put there the bytes of the file it names in
# the same commit.
# A package whose source holds no license file takes the files of another linked package that
# the policy declares (borrowed), each with the license it is the text of. tools\test-gate.ps1
# and tools\third-party.ps1 define these functions from their text here; they take every input
# as an argument and use nothing else of this script.

function Read-ThirdPartySpec($Spec, $Problems) {
    # The policy entry appFolder.notices.thirdParty ($Spec): Folder (the tree's folder of the
    # license texts, one name) and Borrowed (each: Packages, linked packages whose sources hold
    # no license file; From, the linked package whose files they carry; Texts, each File, a
    # license file of From, and License, the license identifier it is the text of). $null, with
    # a problem added to $Problems, when the entry is missing or malformed.
    if ($null -eq $Spec) {
        $Problems.Add('the policy entry appFolder.notices has no thirdParty entry, so nothing names the license texts of the packages the executables link')
        return $null
    }
    $ok = $true
    $folder = ''
    if ($Spec.PSObject.Properties['folder'] -and $Spec.folder -is [string]) { $folder = [string]$Spec.folder }
    if ($folder -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_.-]*$') {
        $Problems.Add("the policy entry appFolder.notices.thirdParty.folder must be one folder name, not '$folder'")
        $ok = $false
    }
    $borrowed = New-Object 'Collections.Generic.List[object]'
    $entries = @()
    if ($Spec.PSObject.Properties['borrowed']) { $entries = @($Spec.borrowed) }
    else {
        $Problems.Add('the policy entry appFolder.notices.thirdParty.borrowed must be a list of { packages, from, texts }')
        $ok = $false
    }
    foreach ($entry in $entries) {
        $packages = @(); $from = $null; $texts = @()
        if ($null -ne $entry -and $entry.PSObject.Properties['packages']) { $packages = @($entry.packages) }
        if ($null -ne $entry -and $entry.PSObject.Properties['from']) { $from = $entry.from }
        if ($null -ne $entry -and $entry.PSObject.Properties['texts']) { $texts = @($entry.texts) }
        $good = $packages.Count -gt 0 -and $texts.Count -gt 0 -and $from -is [string] -and ([string]$from).Length -gt 0 -and
            @($packages | Where-Object { $_ -isnot [string] -or $_.Length -eq 0 }).Count -eq 0
        $pairs = @()
        foreach ($text in $texts) {
            if ($null -eq $text -or -not $text.PSObject.Properties['file'] -or -not $text.PSObject.Properties['license'] -or
                $text.file -isnot [string] -or $text.license -isnot [string] -or $text.file.Length -eq 0 -or $text.license.Length -eq 0) { $good = $false; continue }
            $pairs += [pscustomobject]@{ File = [string]$text.file; License = [string]$text.license }
        }
        if (-not $good) {
            $Problems.Add('each entry of the policy entry appFolder.notices.thirdParty.borrowed names its packages, the package they borrow from and its texts (each a file and a license)')
            $ok = $false
            continue
        }
        $borrowed.Add([pscustomobject]@{ Packages = [string[]]$packages; From = [string]$from; Texts = $pairs })
    }
    if (-not $ok) { return $null }
    return [pscustomobject]@{ Folder = $folder; Borrowed = $borrowed.ToArray() }
}

function Get-ThirdPartyRoots($Layout) {
    # The packages whose bin targets build the executables of the app folder and the programs of
    # its product packs (Get-AppLayout), in ordinal order: the roots of the graph the list covers.
    $set = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($entry in @($Layout.Entries)) {
        if (-not [string]::Equals([string]$entry.Kind, 'file', [StringComparison]::Ordinal) -or -not $entry.Name.EndsWith('.exe', [StringComparison]::Ordinal)) { continue }
        $bin = $entry.Name.Substring(0, $entry.Name.Length - 4)
        if ($Layout.Bins.ContainsKey($bin)) { [void]$set.Add([string]$Layout.Bins[$bin]) }
    }
    foreach ($program in @($Layout.Programs)) { [void]$set.Add([string]$program.Package) }
    return [string[]]@($set)
}

function Get-ThirdPartyCommand([string[]]$Packages) {
    # The cargo arguments that print what a build of $Packages compiles for the product's target,
    # one package per line: normal dependencies only (no dev-dependency, so no feature that only a
    # test turns on), with the features that build turns on; offline, from Cargo.lock as it is.
    $arguments = @('tree', '--locked', '--offline', '--target', 'x86_64-pc-windows-msvc', '-e', 'normal', '--prefix', 'none', '--format', '{p}')
    foreach ($package in $Packages) { $arguments += @('-p', $package) }
    return [string[]]$arguments
}

function Read-LinkedPackages([string[]]$Lines, $Packages, [string[]]$WorkspaceIds, $Problems) {
    # The external packages that the lines of cargo tree (Get-ThirdPartyCommand,
    # Get-VendorTreeCommand) name: for each,
    # the cargo metadata package ($Packages) of that name, version and source, once, sorted by
    # name, version and source (ordinal). A line is "<name> v<version>", then in parentheses
    # "proc-macro", the source unless it is crates.io (a git URL with its commit cut short, or
    # the folder of a path package) and "*" for a package shown before. Workspace members
    # ($WorkspaceIds) are left out. A line not read, or a package that metadata does not hold
    # exactly once, is a problem added to $Problems.
    $ordinal = [StringComparison]::Ordinal
    $cratesIo = 'registry+https://github.com/rust-lang/crates.io-index'
    $members = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($id in @($WorkspaceIds)) { [void]$members.Add($id) }
    $byKey = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($package in @($Packages)) {
        $key = [string]$package.name + ' ' + [string]$package.version
        if (-not $byKey.ContainsKey($key)) { $byKey[$key] = New-Object 'Collections.Generic.List[object]' }
        $byKey[$key].Add($package)
    }
    $found = New-Object 'Collections.Generic.SortedDictionary[string,object]' ([StringComparer]::Ordinal)
    $shape = New-Object Text.RegularExpressions.Regex('^(?<name>[^\s()]+) v(?<version>[^\s()]+)(?<marks>(?: \([^()]*\))*)$')
    foreach ($line in @($Lines)) {
        $text = ([string]$line).TrimEnd()
        if ($text.Length -eq 0) { continue }
        $m = $shape.Match($text)
        if (-not $m.Success) { $Problems.Add("cargo tree printed a line the list does not read: $text"); continue }
        $source = ''
        foreach ($mark in [regex]::Matches($m.Groups['marks'].Value, ' \((?<v>[^()]*)\)')) {
            $value = $mark.Groups['v'].Value
            if ([string]::Equals($value, '*', $ordinal) -or [string]::Equals($value, 'proc-macro', $ordinal)) { continue }
            $source = $value
        }
        $key = $m.Groups['name'].Value + ' ' + $m.Groups['version'].Value
        # (A List[object] of PSObjects is not given to @(): Windows PowerShell 5.1 fails there with
        # "Argument types do not match".)
        $candidates = @()
        if ($byKey.ContainsKey($key)) { $candidates = $byKey[$key].ToArray() }
        if ($source -match '^(?:[A-Za-z]:\\|\\\\)') {
            # A path package: the layers stage allows workspace members only.
            if (@($candidates | Where-Object { $members.Contains([string]$_.id) }).Count -eq 0) { $Problems.Add("cargo tree names $key from a folder, and no workspace member is that package") }
            continue
        }
        $matched = @($candidates | Where-Object {
            $from = [string]$_.source
            if ($members.Contains([string]$_.id)) { $false }
            elseif ($source.Length -eq 0) { [string]::Equals($from, $cratesIo, $ordinal) }
            elseif (-not $from.StartsWith('git+', $ordinal) -or $source.IndexOf([char]'#') -lt 0 -or $from.IndexOf([char]'#') -lt 0) { $false }
            else {
                $want = $source.Split([char]'#'); $have = $from.Substring(4).Split([char]'#')
                [string]::Equals($want[0], $have[0], $ordinal) -and $want[1].Length -gt 0 -and $have[1].StartsWith($want[1], $ordinal)
            }
        })
        if ($matched.Count -ne 1) {
            $shown = $key
            if ($source.Length -gt 0) { $shown += " ($source)" }
            $Problems.Add("cargo tree names $shown, which cargo metadata holds $($matched.Count) time(s) as an external package, not once")
            continue
        }
        $package = $matched[0]
        $found[[string]$package.name + [char]0 + [string]$package.version + [char]0 + [string]$package.source] = $package
    }
    return @($found.Values)
}

function Get-ThirdPartySource([string]$Source) {
    # How the list names a package's source (cargo metadata's source): crates.io, or
    # "<url> at <commit>" for a git source fixed to a commit; $null for any other (the gate's
    # dependencies stage allows no other).
    if ([string]::Equals($Source, 'registry+https://github.com/rust-lang/crates.io-index', [StringComparison]::Ordinal)) { return 'crates.io' }
    $m = [regex]::Match($Source, '^git\+(?<url>[^?#]+)(?:\?[^#]*)?#(?<commit>[0-9a-f]{40}|[0-9a-f]{64})$')
    if ($m.Success) { return "$($m.Groups['url'].Value) at $($m.Groups['commit'].Value)" }
    return $null
}

function Get-LicenseFiles($Package, $Problems) {
    # The license files of the source of the cargo metadata package $Package, as cargo reads it
    # (the folder of its manifest, below vendor\): the files directly in that folder whose names
    # start with LICENSE, LICENCE, COPYING, COPYRIGHT, NOTICE or UNLICENSE (any letter case), and
    # the manifest's license-file. Each: Path (in the package, with '/'), Bytes and Link, in
    # ordinal order of Path. A file that is a symbolic link in a git source holds there the bytes
    # of the file it names in the same commit, and the folder's .cargo-checksum.json records the
    # repository path of that file (tools\vendor.ps1): Link is it, '' for any other file. A folder
    # of such a name and a file that is not there are problems.
    $label = "$($Package.name) $($Package.version)"
    $files = New-Object 'Collections.Generic.List[object]'
    $dir = [IO.Path]::GetDirectoryName([string]$Package.manifest_path)
    if (-not [IO.Directory]::Exists($dir)) {
        $Problems.Add("the source of $label is not where cargo reads it ($dir), so its license files are not read")
        return $files.ToArray()
    }
    $names = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($entry in [IO.Directory]::GetFileSystemEntries($dir)) {
        $name = [IO.Path]::GetFileName($entry)
        if ($name -cnotmatch '^(?i:licen[cs]e|copying|copyright|notice|unlicense)') { continue }
        if ([IO.Directory]::Exists($entry)) {
            $Problems.Add("the source of $label holds a folder $name/, named like a license file; the list reads only the files directly in a package's folder")
            continue
        }
        [void]$names.Add($name)
    }
    $declared = [string]$Package.license_file
    if ($declared.Length -gt 0) {
        $relative = Resolve-RepoPath '' $declared.Replace('\', '/')
        if ($null -eq $relative -or -not [IO.File]::Exists((Join-Path $dir $relative.Replace('/', '\')))) {
            $Problems.Add("the manifest of $label names the license-file $declared, which is not a file of its source")
        } else { [void]$names.Add($relative) }
    }
    $links = $null
    $record = Join-Path $dir '.cargo-checksum.json'
    if ([IO.File]::Exists($record)) {
        $checksum = Read-VendorChecksum ([IO.File]::ReadAllText($record, (New-Object Text.UTF8Encoding($false))))
        if ($null -ne $checksum) { $links = $checksum.Links }
    }
    foreach ($name in $names) {
        $link = ''
        if ($null -ne $links -and $links.ContainsKey($name)) { $link = [string]$links[$name] }
        $files.Add([pscustomobject]@{ Path = $name; Bytes = [IO.File]::ReadAllBytes((Join-Path $dir $name.Replace('/', '\'))); Link = $link })
    }
    return $files.ToArray()
}

function Get-LicenseIds([string]$Expression) {
    # The license identifiers of a manifest's license expression: its words between spaces,
    # parentheses and '/', without the operators OR and AND and without WITH and the exception
    # that follows it.
    $ids = New-Object 'Collections.Generic.List[string]'
    $words = $Expression.Split([char[]]@(' ', "`t", '(', ')', '/'), [StringSplitOptions]::RemoveEmptyEntries)
    for ($k = 0; $k -lt $words.Count; $k++) {
        $word = $words[$k]
        if ([string]::Equals($word, 'OR', [StringComparison]::Ordinal) -or [string]::Equals($word, 'AND', [StringComparison]::Ordinal)) { continue }
        if ([string]::Equals($word, 'WITH', [StringComparison]::Ordinal)) { $k++; continue }
        $ids.Add($word)
    }
    return $ids.ToArray()
}

function Get-ThirdParty($Third, $Linked, [string[]]$Roots, $Problems) {
    # What the folder $Third.Folder (Read-ThirdPartySpec) holds for the packages $Linked
    # (Read-LinkedPackages) that a build of the root packages $Roots links: Rows (per package:
    # Name, Version, Source, License, Borrowed, and Files, each Name (the file in its package or
    # in the package it is borrowed from), Text (the repository path of its text), Link, From
    # (the package it is borrowed from) and License (the license a borrowed text is of)), Files
    # (repository path -> bytes, ordinal: README.md and each text), Uses (text path -> what
    # names it), Texts, Sources (source -> number of packages) and Borrowed (packages that
    # borrow). Each problem is added to $Problems.
    $ordinal = [StringComparison]::Ordinal
    $folder = $Third.Folder
    $linked = @($Linked)
    $own = New-Object 'Collections.Generic.List[object]'
    for ($i = 0; $i -lt $linked.Count; $i++) { $own.Add([object[]]@(Get-LicenseFiles $linked[$i] $Problems)) }
    $byName = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    for ($i = 0; $i -lt $linked.Count; $i++) {
        $name = [string]$linked[$i].name
        if (-not $byName.ContainsKey($name)) { $byName[$name] = New-Object 'Collections.Generic.List[int]' }
        $byName[$name].Add($i)
    }
    # The borrowed texts the policy declares: each borrower and its source of texts.
    $declared = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($entry in @($Third.Borrowed)) {
        $fromIndex = -1
        if (-not $byName.ContainsKey($entry.From)) { $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed takes texts from $($entry.From), which the product executables do not link (Cargo.lock)") }
        elseif ($byName[$entry.From].Count -ne 1) { $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed takes texts from $($entry.From), which the product executables link in $($byName[$entry.From].Count) versions") }
        else {
            $fromIndex = $byName[$entry.From][0]
            $from = $linked[$fromIndex]
            foreach ($text in $entry.Texts) {
                if (@($own[$fromIndex] | Where-Object { [string]::Equals($_.Path, $text.File, $ordinal) }).Count -ne 1) {
                    $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed takes $($text.File) of $($from.name) $($from.version), which is no license file of its source")
                }
                if ([Array]::IndexOf([string[]]@(Get-LicenseIds ([string]$from.license)), $text.License) -lt 0) {
                    $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed takes $($text.File) of $($from.name) as the text of $($text.License), which the license '$($from.license)' of $($from.name) $($from.version) does not name")
                }
            }
        }
        foreach ($name in $entry.Packages) {
            if ($declared.ContainsKey($name)) { $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed names $name twice"); continue }
            $declared[$name] = [pscustomobject]@{ Entry = $entry; From = $fromIndex }
            if (-not $byName.ContainsKey($name)) { $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed names $name, which the product executables do not link (Cargo.lock)") }
        }
    }

    $files = New-Object 'Collections.Generic.SortedDictionary[string,byte[]]' ([StringComparer]::Ordinal)
    $uses = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    $short = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::Ordinal)
    $sources = New-Object 'Collections.Generic.SortedDictionary[string,int]' ([StringComparer]::Ordinal)
    $rows = New-Object 'Collections.Generic.List[object]'
    $sha = [Security.Cryptography.SHA256]::Create()
    $borrowers = 0
    try {
        for ($i = 0; $i -lt $linked.Count; $i++) {
            $package = $linked[$i]
            $label = "$($package.name) $($package.version)"
            $source = Get-ThirdPartySource ([string]$package.source)
            if ($null -eq $source) { $Problems.Add("$label comes from $($package.source), a source the list does not name"); $source = [string]$package.source }
            if ($sources.ContainsKey($source)) { $sources[$source] = $sources[$source] + 1 } else { $sources[$source] = 1 }
            $license = [string]$package.license
            if ($license.Length -eq 0) { $license = '(none in the manifest)' }
            $carried = @()
            $isBorrower = $false
            if (@($own[$i]).Count -gt 0) {
                if ($declared.ContainsKey([string]$package.name)) {
                    $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed names $($package.name), whose source holds license files ($((@($own[$i]) | ForEach-Object { $_.Path }) -join ', ')): take it out")
                }
                foreach ($file in $own[$i]) { $carried += [pscustomobject]@{ Name = $file.Path; Bytes = $file.Bytes; Link = $file.Link; From = ''; License = '' } }
            } elseif (-not $declared.ContainsKey([string]$package.name)) {
                $Problems.Add("$label ($source) holds no license file in its source (its manifest says license '$license'), and the policy entry appFolder.notices.thirdParty.borrowed names no text for it: name the files of another linked package under the same license, or stop and ask")
            } else {
                $isBorrower = $true
                $borrowers++
                $loan = $declared[[string]$package.name]
                foreach ($text in $loan.Entry.Texts) {
                    if ([Array]::IndexOf([string[]]@(Get-LicenseIds ([string]$package.license)), $text.License) -lt 0) {
                        $Problems.Add("the policy entry appFolder.notices.thirdParty.borrowed gives $label a text of $($text.License), which its license '$license' does not name")
                    }
                    if ($loan.From -lt 0) { continue }
                    $lender = $linked[$loan.From]
                    $match = @($own[$loan.From] | Where-Object { [string]::Equals($_.Path, $text.File, $ordinal) })
                    if ($match.Count -ne 1) { continue }
                    $carried += [pscustomobject]@{ Name = $text.File; Bytes = $match[0].Bytes; Link = ''; From = "$($lender.name) $($lender.version)"; License = $text.License }
                }
            }
            $listed = @()
            foreach ($file in $carried) {
                $digest = [BitConverter]::ToString($sha.ComputeHash([byte[]]$file.Bytes)).Replace('-', '').ToLowerInvariant()
                $name = $digest.Substring(0, 16)
                if ($short.ContainsKey($name) -and -not [string]::Equals($short[$name], $digest, $ordinal)) {
                    $Problems.Add("two license texts share the name $name.txt (the first 16 digits of their SHA-256)")
                }
                $short[$name] = $digest
                $path = "$folder/texts/$name.txt"
                $files[$path] = [byte[]]$file.Bytes
                if (-not $uses.ContainsKey($path)) { $uses[$path] = New-Object 'Collections.Generic.List[string]' }
                $what = "$($file.Name) of $label"
                if ($file.From) { $what = "$($file.Name) of $($file.From), borrowed for $label" }
                $uses[$path].Add($what)
                $listed += [pscustomobject]@{ Name = $file.Name; Text = $path; Link = $file.Link; From = $file.From; License = $file.License }
            }
            $rows.Add([pscustomobject]@{ Name = [string]$package.name; Version = [string]$package.version; Source = $source; License = $license; Borrowed = $isBorrower; Files = $listed })
        }
    } finally { $sha.Dispose() }
    $texts = $files.Count
    $index = Format-ThirdPartyIndex $rows.ToArray() $Roots $sources $texts $borrowers
    $files["$folder/README.md"] = (New-Object Text.UTF8Encoding($false)).GetBytes($index)
    return [pscustomobject]@{ Rows = $rows.ToArray(); Files = $files; Uses = $uses; Texts = $texts; Sources = $sources; Borrowed = $borrowers; Index = $index }
}

function Format-ThirdPartyIndex($Rows, [string[]]$Roots, $Sources, [int]$Texts, [int]$Borrowed) {
    # The text of README.md of the third-party folder: what it lists and one table row per
    # package (Get-ThirdParty), with LF line ends. The same rows give the same text.
    $lines = New-Object 'Collections.Generic.List[string]'
    $counts = @(foreach ($source in $Sources.Keys) { "$($Sources[$source]) from $source" }) -join ', '
    $lines.Add('# Third-party packages')
    $lines.Add('')
    $lines.Add('The external packages that the programs of the app folder link, and the license texts their sources hold. Each file in `texts/` is the bytes of a license file of a package''s source; a text that several packages carry is there once, named by the first 16 hexadecimal digits of its SHA-256.')
    $lines.Add('')
    $lines.Add("- **What is listed.** The packages of ``Cargo.lock`` that a build of the packages $(@($Roots) -join ', ') compiles for ``x86_64-pc-windows-msvc``: their normal dependencies, with the features that build turns on (no dev-dependencies). Procedural macros and the packages they use are among them: they run in the compiler, and the code they write is in the programs.")
    $lines.Add("- **How many.** $(@($Rows).Count) packages ($counts) and $Texts license texts.")
    $lines.Add('- **The license files of a package.** The files directly in its folder whose names start with LICENSE, LICENCE, COPYING, COPYRIGHT, NOTICE or UNLICENSE (any letter case), and the license-file its manifest names. A file that is a symbolic link in a git source is read as the file it names in the same commit; its row says so.')
    $lines.Add("- **No license file.** $Borrowed packages hold none in their source. Their row says so and gives the license of their manifest; the texts it names are license files of another package under that license, as the policy declares (``tools/policy/layers.json``, ``appFolder.notices.thirdParty.borrowed``).")
    $lines.Add('- **Where it comes from.** `tools/third-party.ps1` writes this folder from `Cargo.lock` and the package sources cargo keeps, offline; the gate checks that the folder is what it writes (`tools/README.md`, "Third-party licenses"). Do not edit it by hand.')
    $lines.Add('')
    $lines.Add('| Package | Version | Source | License (manifest) | License files |')
    $lines.Add('|---|---|---|---|---|')
    foreach ($row in @($Rows)) {
        $cells = @()
        foreach ($file in @($row.Files)) {
            $link = 'texts/' + $file.Text.Substring($file.Text.LastIndexOf([char]'/') + 1)
            if ($file.From) { $cells += "[$($file.Name) of $($file.From)]($link) for $($file.License)" }
            elseif ($file.Link) { $cells += "[$($file.Name)]($link) (in git a symbolic link to $($file.Link) of its repository)" }
            else { $cells += "[$($file.Name)]($link)" }
        }
        $what = $cells -join ', '
        if ($row.Borrowed) { $what = 'none in the package source; borrowed: ' + $what }
        if ($what.Length -eq 0) { $what = 'none' }
        $lines.Add("| $($row.Name) | $($row.Version) | $($row.Source) | $($row.License) | $what |")
    }
    return ($lines.ToArray() -join "`n") + "`n"
}

function Read-ThirdPartyIndex([string]$Text) {
    # The rows of the table of a third-party README.md (Format-ThirdPartyIndex): Name, Version,
    # Source, License and Texts (the texts/ links of the row, in order).
    $rows = New-Object 'Collections.Generic.List[object]'
    $shape = New-Object Text.RegularExpressions.Regex('^\| (?<name>[^|]*?) \| (?<version>[^|]*?) \| (?<source>[^|]*?) \| (?<license>[^|]*?) \| (?<files>[^|]*?) \|$')
    foreach ($line in $Text.Split([char]"`n")) {
        $m = $shape.Match($line.TrimEnd([char]"`r"))
        if (-not $m.Success -or [string]::Equals($m.Groups['name'].Value, 'Package', [StringComparison]::Ordinal)) { continue }
        $texts = @([regex]::Matches($m.Groups['files'].Value, '\]\((?<t>texts/[^)\s]+)\)') | ForEach-Object { $_.Groups['t'].Value })
        $rows.Add([pscustomobject]@{ Name = $m.Groups['name'].Value; Version = $m.Groups['version'].Value; Source = $m.Groups['source'].Value; License = $m.Groups['license'].Value; Texts = [string[]]$texts })
    }
    return $rows.ToArray()
}

function Test-ThirdParty([string]$Root, [string[]]$Files, $Third, $Expected, $Problems) {
    # Whether the folder $Third.Folder of the tree $Root (its files among $Files, repository
    # paths) is what tools\third-party.ps1 writes ($Expected, Get-ThirdParty): the packages of
    # the list against what the product executables link, each version and license, the texts
    # each row names, the bytes of each text, no file more. Each difference is a problem added
    # to $Problems; the number of files compared is returned.
    $ordinal = [StringComparison]::Ordinal
    $folder = $Third.Folder
    $index = "$folder/README.md"
    $before = $Problems.Count
    $tree = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($file in @($Files)) { if ($file.StartsWith($folder + '/', $ordinal)) { [void]$tree.Add($file) } }
    $rows = @()
    if ($tree.Contains($index)) { $rows = @(Read-ThirdPartyIndex ([IO.File]::ReadAllText((Join-Path $Root $index.Replace('/', '\')), (New-Object Text.UTF8Encoding($false))))) }
    else { $Problems.Add("$index is not in the tree: run tools\third-party.ps1") }

    # The packages: each linked package once, at the version and with the license it has.
    $have = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($row in $rows) {
        $key = $row.Name + [char]0 + $row.Version + [char]0 + $row.Source
        if ($have.ContainsKey($key)) { $Problems.Add("$index lists $($row.Name) $($row.Version) ($($row.Source)) twice") } else { $have[$key] = $row }
    }
    $want = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($row in @($Expected.Rows)) { $want[$row.Name + [char]0 + $row.Version + [char]0 + $row.Source] = $row }
    foreach ($row in @($Expected.Rows)) {
        $key = $row.Name + [char]0 + $row.Version + [char]0 + $row.Source
        if (-not $have.ContainsKey($key)) {
            $other = @($rows | Where-Object { [string]::Equals($_.Name, $row.Name, $ordinal) -and [string]::Equals($_.Source, $row.Source, $ordinal) -and -not $want.ContainsKey($_.Name + [char]0 + $_.Version + [char]0 + $_.Source) })
            if ($other.Count -gt 0) { $Problems.Add("$index lists $($row.Name) $($other[0].Version) ($($row.Source)); Cargo.lock has $($row.Name) $($row.Version) for the product executables") }
            else { $Problems.Add("the product executables link $($row.Name) $($row.Version) ($($row.Source)) (Cargo.lock), which $index does not list") }
            continue
        }
        $listed = $have[$key]
        $label = "$($row.Name) $($row.Version)"
        if (-not [string]::Equals($listed.License, $row.License, $ordinal)) { $Problems.Add("$index gives $label the license '$($listed.License)'; its manifest says '$($row.License)'") }
        $named = [string[]]@($listed.Texts | ForEach-Object { "$folder/$_" })
        foreach ($file in @($row.Files)) {
            if ([Array]::IndexOf($named, [string]$file.Text) -lt 0) { $Problems.Add("$index does not name $($file.Text), the text of $($file.Name) for $label") }
        }
        foreach ($text in $named) {
            if (@($row.Files | Where-Object { [string]::Equals([string]$_.Text, $text, $ordinal) }).Count -eq 0) { $Problems.Add("$index names $text for $label, which is no license file of its source") }
        }
    }
    foreach ($row in $rows) {
        $key = $row.Name + [char]0 + $row.Version + [char]0 + $row.Source
        if ($want.ContainsKey($key)) { continue }
        if (@($Expected.Rows | Where-Object { [string]::Equals($_.Name, $row.Name, $ordinal) -and [string]::Equals($_.Source, $row.Source, $ordinal) -and -not $have.ContainsKey($_.Name + [char]0 + $_.Version + [char]0 + $_.Source) }).Count -gt 0) { continue }
        $Problems.Add("$index lists $($row.Name) $($row.Version) ($($row.Source)), which the product executables do not link (Cargo.lock)")
    }

    # The texts: each one there with its bytes, and no file more.
    $compared = 0
    foreach ($path in $Expected.Files.Keys) {
        if ([string]::Equals($path, $index, $ordinal)) { continue }
        $what = (@($Expected.Uses[$path]) -join '; ')
        if (-not $tree.Contains($path)) { $Problems.Add("$path, the text of $what, is not in the tree"); continue }
        $compared++
        $bytes = [IO.File]::ReadAllBytes((Join-Path $Root $path.Replace('/', '\')))
        if ([Convert]::ToBase64String($bytes) -cne [Convert]::ToBase64String([byte[]]$Expected.Files[$path])) { $Problems.Add("$path is not the bytes of $what in the package source") }
    }
    foreach ($path in $tree) {
        if (-not $Expected.Files.ContainsKey($path)) { $Problems.Add("$path is no file tools\third-party.ps1 writes (no package names it)") }
    }
    if ($tree.Contains($index)) {
        $compared++
        $bytes = [IO.File]::ReadAllBytes((Join-Path $Root $index.Replace('/', '\')))
        if ($Problems.Count -eq $before -and [Convert]::ToBase64String($bytes) -cne [Convert]::ToBase64String([byte[]]$Expected.Files[$index])) {
            $Problems.Add("$index is not what tools\third-party.ps1 writes from Cargo.lock and the package sources: run it")
        }
    }
    return $compared
}

# ---- scans ----------------------------------------------------------------------------------

function Get-NameMatchers($Terms) {
    # One matcher per term of names.json ("text", "hex" or "regex"; "case"; "why").
    $matchers = @()
    foreach ($term in @($Terms)) {
        $ignore = ([string]$term.case -eq 'insensitive')
        $options = [Text.RegularExpressions.RegexOptions]::CultureInvariant
        if ($ignore) { $options = $options -bor [Text.RegularExpressions.RegexOptions]::IgnoreCase }
        if ($term.PSObject.Properties['regex']) { $pattern = [string]$term.regex }
        elseif ($term.PSObject.Properties['hex']) {
            $hex = [string]$term.hex
            $bytes = New-Object byte[] ($hex.Length / 2)
            for ($i = 0; $i -lt $bytes.Length; $i++) { $bytes[$i] = [Convert]::ToByte($hex.Substring(2 * $i, 2), 16) }
            $pattern = [regex]::Escape($script:Utf8.GetString($bytes))
        } else { $pattern = [regex]::Escape([string]$term.text) }
        $matchers += [pscustomobject]@{ Regex = New-Object Text.RegularExpressions.Regex($pattern, $options); Why = [string]$term.why }
    }
    return $matchers
}

# Banned terms (policy\names.json), loaded in the inputs stage. Empty until then.
$script:NamesPolicy = $null
$script:NameMatchers = @()
$script:WhiteRun = New-Object Text.RegularExpressions.Regex('\s+')
$script:LongWhiteRun = New-Object Text.RegularExpressions.Regex('\s{2,}')

function Find-BannedTerms([string]$Text) {
    # Every banned-term hit as a span of $Text (Index, End, Why). The terms are matched against
    # the text with each run of white space (spaces, tabs, line breaks) read as one space, so a
    # term of several words is found however its words are separated.
    if ($script:NameMatchers.Count -eq 0 -or [string]::IsNullOrEmpty($Text)) { return @() }
    $flat = $script:WhiteRun.Replace($Text, ' ')
    $hits = @(foreach ($matcher in $script:NameMatchers) {
        foreach ($match in $matcher.Regex.Matches($flat)) { [pscustomobject]@{ Start = $match.Index; End = $match.Index + $match.Length; Why = $matcher.Why } }
    })
    if ($hits.Count -eq 0) { return @() }
    # Only runs of two or more characters move positions: each became one space.
    $runs = @($script:LongWhiteRun.Matches($Text))
    return @(foreach ($hit in $hits) {
        $shift = 0; $start = -1; $end = -1
        foreach ($run in $runs) {
            $at = $run.Index - $shift
            if ($start -lt 0 -and $hit.Start -le $at) { $start = $(if ($hit.Start -eq $at) { $run.Index } else { $hit.Start + $shift }) }
            $last = $hit.End - 1
            if ($last -le $at) { $end = $(if ($last -eq $at) { $run.Index + $run.Length } else { $last + $shift + 1 }); break }
            $shift += $run.Length - 1
        }
        if ($start -lt 0) { $start = $hit.Start + $shift }
        if ($end -lt 0) { $end = $hit.End + $shift }
        [pscustomobject]@{ Index = $start; End = $end; Why = $hit.Why }
    })
}

function Hide-BannedTerms([string]$Text) {
    # $Text with every character of each banned-term hit replaced by '?'. A file path printed
    # this way still finds the file as a glob (git ls-files, Get-ChildItem).
    $spans = @(Find-BannedTerms $Text)
    if ($spans.Count -eq 0) { return $Text }
    $chars = $Text.ToCharArray()
    foreach ($span in $spans) { for ($i = $span.Index; $i -lt $span.End; $i++) { $chars[$i] = '?' } }
    return (-join $chars)
}

function Read-WireNames([string]$Name, $Model, [switch]$Excepts) {
    # One name per line of tools\policy\<Name>; '#' starts a comment. A name holds no white
    # space, quote or backslash (it could never match as listed). With -Excepts (wire-keys.txt
    # only), a line "except <crate>" names a workspace crate whose files the list skips.
    $relative = "tools/policy/$Name"
    $path = Join-Path $script:ToolsRoot "policy\$Name"
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "$relative is missing; the wire-field scan needs it (tools\README.md, Scans)." }
    $memberNames = @($Model.Members | ForEach-Object { [string]$_.Name })
    $names = @(); $crates = @(); $errors = @()
    $lineNo = 0
    foreach ($raw in ([IO.File]::ReadAllText($path, $script:Utf8) -split "`n")) {
        $lineNo++
        $line = $raw.TrimEnd("`r")
        $hash = $line.IndexOf([char]'#')
        if ($hash -ge 0) { $line = $line.Substring(0, $hash) }
        $line = $line.Trim()
        if ($line.Length -eq 0) { continue }
        $parts = @($line -split '\s+')
        if ($Excepts -and $parts.Count -gt 1 -and [string]::Equals($parts[0], 'except', $script:Ordinal)) {
            if ($parts.Count -ne 2) { $errors += "${relative} line ${lineNo}: '$line' is not 'except <crate>'"; continue }
            if (-not (Test-In $parts[1] $memberNames)) { $errors += "${relative} line ${lineNo}: '$line' names no workspace crate"; continue }
            $crates += $parts[1]
            continue
        }
        if ($line -match '[\s"\\]') { $errors += "${relative} line ${lineNo}: '$line' is not a name (white space, quote or backslash)"; continue }
        $names += $line
    }
    return [pscustomobject]@{ Names = @(Select-Distinct $names); Excepts = @(Select-Distinct $crates); Errors = $errors }
}

function Get-OwnerMember($Model, [string]$Path) {
    # The workspace crate whose directory holds $Path (the longest crate directory), or $null.
    $owner = $null
    $length = -1
    foreach ($member in $Model.Members) {
        $prefix = ''
        if ($member.Rel) { $prefix = $member.Rel + '/' }
        if ($prefix.Length -gt $length -and $Path.StartsWith($prefix, $script:Ordinal)) { $owner = $member; $length = $prefix.Length }
    }
    return $owner
}

function Get-OwnerCrate($Model, [string]$Path) {
    # The name of the workspace crate whose directory holds $Path, or ''.
    $owner = Get-OwnerMember $Model $Path
    if ($null -eq $owner) { return '' }
    return [string]$owner.Name
}

function Get-SelectionOwner($Model, [string]$Path) {
    # The crate that core mode selects for a change of $Path: the one whose directory holds it,
    # except a crate at the tree root, which would own every path. '' for none.
    $owner = Get-OwnerMember $Model $Path
    if ($null -eq $owner -or -not $owner.Rel) { return '' }
    return [string]$owner.Name
}

function Test-WorkspaceWide([string]$Path) {
    # A file that configures the build of every crate (cargo, clippy, rustfmt, the toolchain,
    # cargo-deny). Core mode notes a change of one; the full gate covers it.
    return ((Test-In $Path @('Cargo.toml', 'Cargo.lock', 'clippy.toml', 'rustfmt.toml', 'rust-toolchain.toml', 'deny.toml') -IgnoreCase) -or
        $Path.StartsWith('.cargo/', $script:OrdinalIgnoreCase))
}

function Read-ScanPolicy($Names, $Model) {
    # The subset marker and the proof pack of names.json (tools\README.md, Scans). Errors name
    # each entry that is missing or could never work: a stage-end crate that is no workspace
    # crate, a place that is not a scope-style glob, a pack without terms.
    $errors = @()
    $where = 'tools/policy/names.json'
    $memberNames = @($Model.Members | ForEach-Object { [string]$_.Name })
    $subset = [pscustomobject]@{ Name = ''; Crates = @() }
    $entry = $Names.PSObject.Properties['subsetMarker']
    if ($null -eq $entry -or $null -eq $entry.Value) { $errors += "${where}: no 'subsetMarker' (name and stageEndCrates)" }
    else {
        $value = $entry.Value
        if (-not $value.PSObject.Properties['name'] -or ([string]$value.name) -notmatch '^[A-Za-z_][A-Za-z0-9_]*$') { $errors += "${where}: subsetMarker.name must be one identifier" }
        else { $subset.Name = [string]$value.name }
        if (-not $value.PSObject.Properties['stageEndCrates']) { $errors += "${where}: subsetMarker has no stageEndCrates (an empty list refuses the marker everywhere at stage end)" }
        else {
            foreach ($crate in @($value.stageEndCrates)) {
                if (Test-In ([string]$crate) $memberNames) { $subset.Crates += [string]$crate }
                else { $errors += "${where}: subsetMarker.stageEndCrates names '$crate', which is no workspace crate" }
            }
        }
    }
    $proof = [pscustomobject]@{ Pack = ''; Places = @(); Except = @(); Matchers = @() }
    $entry = $Names.PSObject.Properties['proofPack']
    if ($null -eq $entry -or $null -eq $entry.Value) { $errors += "${where}: no 'proofPack' (pack, places, except, terms)" }
    else {
        $value = $entry.Value
        $proof.Pack = [string]$value.pack
        if ($proof.Pack.Length -eq 0) { $errors += "${where}: proofPack.pack is empty" }
        foreach ($key in @('places', 'except')) {
            if (-not $value.PSObject.Properties[$key]) { $errors += "${where}: proofPack has no '$key'"; continue }
            foreach ($glob in @($value.$key)) {
                $problem = Test-ScopeGlob ([string]$glob)
                if ($problem -or ([string]$glob).Length -eq 0) { $errors += "${where}: proofPack.$key '$glob': $(if ($problem) { $problem } else { 'empty' })"; continue }
                if ($key -eq 'places') { $proof.Places += [string]$glob } else { $proof.Except += [string]$glob }
            }
        }
        if ($proof.Places.Count -eq 0) { $errors += "${where}: proofPack.places names no place" }
        if (-not $value.PSObject.Properties['terms'] -or @($value.terms).Count -eq 0) { $errors += "${where}: proofPack has no terms" }
        else { $proof.Matchers = @(Get-NameMatchers $value.terms) }
    }
    if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) names.json problem(s) (listed above)" }
    return [pscustomobject]@{ Subset = $subset; Proof = $proof }
}

function Find-ProofPackNames($Matchers, [string]$Text) {
    # Every hit of the proof pack's terms as (Index, End, Value, Why), in text order; a hit
    # inside a longer one is dropped (the id inside the type name).
    $hits = @(foreach ($matcher in $Matchers) {
        foreach ($match in $matcher.Regex.Matches($Text)) { [pscustomobject]@{ Index = $match.Index; End = $match.Index + $match.Length; Value = $match.Value; Why = $matcher.Why } }
    })
    if ($hits.Count -eq 0) { return @() }
    $kept = @()
    foreach ($hit in @($hits | Sort-Object -Property @{ Expression = { $_.Index } }, @{ Expression = { $_.Index - $_.End } })) {
        $inside = $false
        foreach ($other in $kept) { if ($hit.Index -ge $other.Index -and $hit.End -le $other.End) { $inside = $true; break } }
        if (-not $inside) { $kept += $hit }
    }
    return $kept
}

function Test-Scans([string[]]$Files, [bool]$ForbidStub, $Model) {
    $names = $script:NamesPolicy
    $exempt = @($names.exempt)
    $matchers = $script:NameMatchers
    $marker = [string]$names.stageStubMarker
    $scanPolicy = Read-ScanPolicy $names $Model
    $subset = $scanPolicy.Subset
    $proof = $scanPolicy.Proof
    # Wire field names (design 11 rule 5): wire-fields.txt names are refused in any string
    # literal they equal or hold quoted; wire-keys.txt names only as JSON keys, and not in the
    # crates it excepts.
    $fields = Read-WireNames 'wire-fields.txt' $Model
    $keys = Read-WireNames 'wire-keys.txt' $Model -Excepts
    $listErrors = @($fields.Errors) + @($keys.Errors)
    if ($listErrors.Count -gt 0) { Stop-Gate $listErrors "$($listErrors.Count) wire name list problem(s) (listed above)" }
    $wire = @($fields.Names)
    $wireKeys = @($keys.Names)
    $keyExcepts = @($keys.Excepts)
    $privateRules = @(
        [pscustomobject]@{ Why = 'user-profile path (Users\<name>\)'; Regex = New-Object Text.RegularExpressions.Regex(
            '(?<![A-Za-z0-9_.-])Users(?:\\\\|\\|/)+(?!(?:Public|Default|All Users|Default User)(?:\\|/))[A-Za-z0-9_][^\\/\r\n"''<>|*?%$]*?(?:\\\\|\\|/)',
            [Text.RegularExpressions.RegexOptions]::IgnoreCase) }
        [pscustomobject]@{ Why = 'AppData path'; Regex = New-Object Text.RegularExpressions.Regex(
            '(?:\\\\|\\|/)AppData(?:\\\\|\\|/)', [Text.RegularExpressions.RegexOptions]::IgnoreCase) }
    )
    $nameErrors = @(); $wireErrors = @(); $privateErrors = @(); $stubHits = @(); $unreadable = @()
    $proofErrors = @(); $subsetHits = @()
    $textCount = 0; $binaryCount = 0; $proofFiles = 0; $proofAllowed = 0; $subsetCount = 0
    foreach ($path in $Files) {
        # Findings never print a banned term, also when it is part of the file's path.
        $shown = Hide-BannedTerms $path
        $exemptFile = Test-In $path $exempt
        if (-not $exemptFile) {
            foreach ($hit in @(Find-BannedTerms $path)) { $nameErrors += "${shown}: file path contains a banned term ($($hit.Why))" }
        }
        $read = Read-TextFile $path
        if ($read.Kind -eq 'binary') { $binaryCount++; continue }
        if ($read.Kind -eq 'unreadable') { $unreadable += "${shown}: $($read.Reason); the scans cannot read it"; continue }
        $text = $read.Text
        $textCount++
        if (-not $exemptFile) {
            foreach ($hit in @(Find-BannedTerms $text)) {
                $nameErrors += "${shown}:$(Get-LineNumber $text $hit.Index): banned term ($($hit.Why))"
            }
        }
        foreach ($rule in $privateRules) {
            foreach ($match in $rule.Regex.Matches($text)) {
                $privateErrors += "${shown}:$(Get-LineNumber $text $match.Index): $($rule.Why)"
            }
        }
        # Proof pack (docs\interfaces\demo-pack.md 5): its names are refused in the places,
        # except in the excepted folders and in the test code the layers stage found.
        if ((Test-Glob $path $proof.Places $false) -and -not (Test-Glob $path $proof.Except $false)) {
            $proofFiles++
            # A crate's .rs file is searched in the text the layers stage found its test code
            # in, so that the ranges and the hits count the same characters.
            $proofText = $text
            $code = $null
            if ((Test-RustFile $path) -and $script:TestCode.ContainsKey($path)) {
                $entry = $script:TestCode[$path]
                $proofText = [string]$entry.Text
                $code = $entry.Code
            }
            $hits = @(Find-ProofPackNames $proof.Matchers $proofText)
            if ($hits.Count -gt 0) {
                $byLine = New-Object 'Collections.Generic.SortedDictionary[int,string]'
                foreach ($hit in $hits) {
                    if ($null -ne $code -and $code.Covers($hit.Index)) { $proofAllowed++; continue }
                    $line = Get-LineNumber $proofText $hit.Index
                    $word = "'$($hit.Value)' ($($hit.Why))"
                    if ($byLine.ContainsKey($line)) { $byLine[$line] = $byLine[$line] + ", $word" } else { $byLine[$line] = $word }
                }
                foreach ($pair in $byLine.GetEnumerator()) {
                    $proofErrors += "${shown}:$($pair.Key): names the pack $($proof.Pack): $($pair.Value); allowed only in test code and $($proof.Except -join ', ')"
                }
            }
        }
        if (Test-RustFile $path) {
            if (($wire.Count + $wireKeys.Count) -gt 0 -and -not $path.StartsWith('crates/hbs_wire/', $script:Ordinal)) {
                $keysHere = $wireKeys
                if ($keyExcepts.Count -gt 0 -and (Test-In (Get-OwnerCrate $Model $path) $keyExcepts)) { $keysHere = @() }
                foreach ($finding in [HbsGate.RustApi]::WireFields($shown, $text, [string[]]$wire, [string[]]$keysHere)) { $wireErrors += $finding.ToString() }
            }
            $at = $text.IndexOf($marker, [StringComparison]::Ordinal)
            while ($at -ge 0) {
                $stubHits += "${shown}:$(Get-LineNumber $text $at): stage-stub marker $marker"
                $at = $text.IndexOf($marker, $at + $marker.Length, [StringComparison]::Ordinal)
            }
            # Subset marker: counted everywhere, refused at stage end outside stageEndCrates.
            $at = $text.IndexOf($subset.Name, [StringComparison]::Ordinal)
            if ($at -ge 0) {
                $owner = Get-OwnerCrate $Model $path
                $allowed = $owner -and (Test-In $owner $subset.Crates)
                $holders = 'no crate may hold it'
                if ($subset.Crates.Count -gt 0) { $holders = "only $($subset.Crates -join ', ') may hold it" }
                while ($at -ge 0) {
                    $subsetCount++
                    if (-not $allowed) {
                        $crate = $(if ($owner) { "crate $owner" } else { 'no workspace crate' })
                        $subsetHits += "${shown}:$(Get-LineNumber $text $at): subset marker $($subset.Name) in $crate; after this stage $holders"
                    }
                    $at = $text.IndexOf($subset.Name, $at + $subset.Name.Length, [StringComparison]::Ordinal)
                }
            }
        }
    }
    $keyNote = ''
    if ($keyExcepts.Count -gt 0) { $keyNote = " (as keys also allowed in $($keyExcepts -join ', '))" }
    Write-Host "[gate] Scans: $(@($Files).Count) files ($textCount text, $binaryCount binary and not read, $($unreadable.Count) unreadable); $($matchers.Count) banned terms; $($wire.Count) wire field names and $($wireKeys.Count) wire key names$keyNote; stage-stub marker $marker found $($stubHits.Count) time(s)"
    Write-Host "[gate] Subset marker $($subset.Name) found $subsetCount time(s), $($subsetHits.Count) outside [$($subset.Crates -join ', ')] (refused at stage end)"
    Write-Host "[gate] Proof pack $($proof.Pack): $proofFiles text file(s) read in [$($proof.Places -join ', ')] outside [$($proof.Except -join ', ')]; $proofAllowed name(s) in test code allowed, $($proofErrors.Count) line(s) refused"
    $errors = @()
    if ($unreadable.Count -gt 0) { $errors += @($unreadable | ForEach-Object { "text: $_" }) }
    if ($nameErrors.Count -gt 0) { $errors += @($nameErrors | ForEach-Object { "names: $_" }) }
    if ($proofErrors.Count -gt 0) { $errors += @($proofErrors | ForEach-Object { "pack: $_" }) }
    if ($wireErrors.Count -gt 0) { $errors += @($wireErrors | ForEach-Object { "wire: $_" }) }
    if ($privateErrors.Count -gt 0) { $errors += @($privateErrors | ForEach-Object { "private: $_" }) }
    if ($ForbidStub -and $subsetHits.Count -gt 0) { $errors += @($subsetHits | ForEach-Object { "stage-end: $_" }) }
    if ($ForbidStub -and $stubHits.Count -gt 0) { $errors += @($stubHits | ForEach-Object { "stage-end: $_" }) }
    if ($errors.Count -gt 0) {
        $parts = @()
        if ($unreadable.Count) { $parts += "$($unreadable.Count) text file(s) the scans cannot read" }
        if ($nameErrors.Count) { $parts += "$($nameErrors.Count) banned name(s)" }
        if ($proofErrors.Count) { $parts += "$($proofErrors.Count) line(s) naming the pack $($proof.Pack)" }
        if ($wireErrors.Count) { $parts += "$($wireErrors.Count) wire field(s) outside hbs_wire" }
        if ($privateErrors.Count) { $parts += "$($privateErrors.Count) private path(s)" }
        if ($ForbidStub -and $subsetHits.Count) { $parts += "$($subsetHits.Count) subset marker(s) outside [$($subset.Crates -join ', ')] at stage end" }
        if ($ForbidStub -and $stubHits.Count) { $parts += "$($stubHits.Count) stage-stub marker(s) at stage end" }
        Stop-Gate $errors (($parts -join ', ') + ' (listed above)')
    }
}

# ---- dependencies ---------------------------------------------------------------------------

function Test-DependencyPolicy($Metadata, $Model) {
    # cargo-deny 0.20.2's private.ignore tests publication restrictions without testing
    # workspace membership. Clear publication restrictions only for non-workspace package
    # IDs, in an in-memory copy of the metadata; manifests and lock stay untouched.
    foreach ($name in @('deny.exceptions.toml', '.deny.exceptions.toml', '.cargo/deny.exceptions.toml')) {
        if (Test-Path -LiteralPath (Join-Path $script:TreeRoot $name)) { throw "Unapproved cargo-deny license exception file: $name" }
    }
    $externalCount = 0
    foreach ($package in $Metadata.packages) {
        if (-not $Model.Ids.Contains([string]$package.id)) {
            $package.publish = $null
            $externalCount++
        }
    }
    $target = Join-Path $script:TreeRoot 'target'
    [void][IO.Directory]::CreateDirectory($target)
    $metadataPath = Join-Path $target ('gate-dependencies-' + [guid]::NewGuid().ToString('N') + '.json')
    try {
        [IO.File]::WriteAllText($metadataPath, ($Metadata | ConvertTo-Json -Depth 100 -Compress), $script:Utf8)
        Write-Host "[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; $externalCount external packages before target filtering"
        [void](Invoke-GateCargo @('deny', '--manifest-path', (Join-Path $script:TreeRoot 'Cargo.toml'),
            '--metadata-path', $metadataPath, '--workspace', '--all-features', '--locked',
            '--target', 'x86_64-pc-windows-msvc',
            '--config', (Join-Path $script:PolicyRepo 'deny.toml'), 'check', 'licenses', 'sources'))
    } finally {
        if (Test-Path -LiteralPath $metadataPath) { Remove-Item -LiteralPath $metadataPath }
    }
}

# ---- clippy and compiled sources ------------------------------------------------------------

# Lints that no source attribute may lower: forbidden in every clippy pass (an allow, expect or
# warn of them, or of a group holding them, is error E0453).
$script:ForbiddenLints = @('clippy::disallowed_methods', 'clippy::disallowed_types', 'clippy::disallowed_macros')
# Lints for production code: forbidden in the non-test pass, denied in the all-targets pass, so
# tests (and only tests) may allow them.
$script:ProductionLints = @('clippy::unwrap_used', 'clippy::expect_used', 'clippy::dbg_macro', 'clippy::todo')
# The build folder of the non-test pass (from the tree's root). cargo keeps one result per crate and
# build folder, and a result made with other clippy arguments is out of date: in one folder each pass
# would make cargo check every crate again for the other. The all-targets pass builds into target\,
# where the compiled-sources check reads its dep-info files.
$script:NonTestTarget = 'target/clippy-non-test'

function Get-ClippyMark([string[]]$Files) {
    # A cfg name that stands for the tree's clippy configuration files, their paths and bytes. cargo
    # checks a crate again when the clippy.toml it read changes or goes, but not when one is added
    # nearer to the crate (clippy reads the nearest only): the old result would stand. Both passes
    # carry this name in their clippy arguments, so any change of those files checks every crate again.
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $lines = @(foreach ($path in @(Get-UniquePaths $Files)) {
            if (-not (Test-In $path.Substring($path.LastIndexOf('/') + 1) @('clippy.toml', '.clippy.toml') -IgnoreCase)) { continue }
            $full = Join-Path $script:TreeRoot $path.Replace('/', '\')
            # A tracked file that was deleted is in the list and not on the disk.
            if ([IO.File]::Exists($full)) { $path + ' ' + [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($full))) }
        })
        $all = [BitConverter]::ToString($sha.ComputeHash($script:Utf8.GetBytes($lines -join "`n")))
    } finally { $sha.Dispose() }
    return 'hbs_gate_clippy_files_' + $all.Replace('-', '').Substring(0, 16).ToLowerInvariant()
}

function Invoke-GateClippy([string]$Label, [string[]]$Arguments, [string]$ProductionLevel, [string]$Mark, $MemberNames, $DepInfo, $Warnings) {
    # Runs one clippy pass with JSON messages: prints every rendered diagnostic, collects the
    # dep-info files of workspace artifacts ($DepInfo, none when $null) and the warnings that
    # -D warnings leaves (clippy configuration problems such as a path that does not resolve).
    $lints = @('--cfg', $Mark, '-D', 'warnings')
    foreach ($lint in $script:ForbiddenLints) { $lints += @('-F', $lint) }
    foreach ($lint in $script:ProductionLints) { $lints += @($ProductionLevel, $lint) }
    Write-Host "[gate] Clippy pass: $Label"
    $lines = @(Invoke-HbsCargo -Arguments (@('clippy') + $Arguments + @('--all-features', '--locked', '--message-format=json', '--') + $lints) `
        -LockDir $script:LockDir -Worktree $script:TreeRoot -Capture -AllowFailure)
    $code = $script:HbsCargoExitCode
    foreach ($line in $lines) {
        if (-not $line.StartsWith('{', $script:Ordinal)) { if ($line.Trim().Length -gt 0) { Write-Host $line }; continue }
        $message = $line | ConvertFrom-Json
        $name = $null
        if ($message.PSObject.Properties['package_id'] -and $MemberNames.ContainsKey([string]$message.package_id)) { $name = $MemberNames[[string]$message.package_id] }
        if ($message.reason -eq 'compiler-message') {
            $rendered = [string]$message.message.rendered
            if ($rendered) { Write-Host $rendered.TrimEnd() }
            if ($null -ne $name -and [string]$message.message.level -eq 'warning') {
                $Warnings.Add("${name}: $(($rendered -split "`n")[0])")
            }
        } elseif ($message.reason -eq 'compiler-artifact' -and $null -ne $name -and $null -ne $DepInfo) {
            foreach ($file in @($message.filenames)) {
                if (-not ([string]$file).EndsWith('.rmeta', $script:Ordinal)) { continue }
                $stem = [IO.Path]::GetFileNameWithoutExtension([string]$file) -replace '^lib', ''
                $DepInfo.Add([pscustomobject]@{ Package = $name; File = (Join-Path ([IO.Path]::GetDirectoryName([string]$file)) ($stem + '.d')) })
            }
        }
    }
    if ($code -ne 0) { throw "cargo clippy ($Label) failed (exit $code)" }
}

function Test-CompiledSources($DepInfo, [string]$WorkspaceRoot, $Model, [string[]]$TreeFiles) {
    # The compiler's dep-info lists every file a crate compiled: modules, #[path] and include!
    # targets, include_str!/include_bytes! data (clippy adds the root Cargo.toml and the
    # clippy.toml it reads). Every .rs file must be one the source scans of that crate read, and
    # every other file one of the files the scans cover (the tracked and untracked, not ignored
    # files of the tree): none from outside the repository, ignored by git or under target\, in
    # every crate, also one with an unresolved read. Every such file outside the crate must be
    # one that a compile-time read of the crate names, so that the core selection, which reads
    # the source, sees the crate read it. Not checked for that: workspace-wide files (the
    # selection notes them), and the crates with an unresolved read (core mode selects them
    # whenever a file other than a .rs file changes).
    $errors = @()
    $readErrors = @()
    $prefix = $script:TreeRoot + [IO.Path]::DirectorySeparatorChar
    # Without letter case: Windows opens docs\Spec\UX.md for docs/spec/ux.md.
    $tracked = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::OrdinalIgnoreCase)
    foreach ($file in $TreeFiles) { if (-not $tracked.ContainsKey($file)) { $tracked[$file] = $file } }
    $outside = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::OrdinalIgnoreCase)
    $unchecked = New-Object 'Collections.Generic.SortedSet[string]' ([StringComparer]::Ordinal)
    $done = New-OrdinalTable
    $count = 0
    foreach ($entry in $DepInfo) {
        if ($done.ContainsKey($entry.File)) { continue }
        $done[$entry.File] = $true
        if (-not (Test-Path -LiteralPath $entry.File)) { $errors += "$($entry.Package): dep-info file missing: $($entry.File)"; continue }
        $seen = New-OrdinalTable
        foreach ($raw in [IO.File]::ReadAllLines($entry.File)) {
            if ($raw.Length -eq 0 -or $raw.StartsWith('#', $script:Ordinal)) { continue }
            foreach ($token in ($raw.Replace('\ ', [string][char]0) -split ' ')) {
                # Tokens ending in ':' are make targets; the others are the files compiled.
                if ($token.Length -eq 0 -or $token.EndsWith(':', $script:Ordinal)) { continue }
                $path = $token.Replace([string][char]0, ' ')
                if ($path.StartsWith('\\?\', $script:Ordinal)) { $path = $path.Substring(4) }
                if (-not [IO.Path]::IsPathRooted($path)) { $path = Join-Path $WorkspaceRoot $path }
                $full = [IO.Path]::GetFullPath($path)
                $key = $full.ToLowerInvariant()
                if ($seen.ContainsKey($key)) { continue }
                $seen[$key] = $true
                $count++
                $shown = $full
                $treePath = $null
                if ($full.StartsWith($prefix, $script:OrdinalIgnoreCase)) {
                    $shown = $full.Substring($prefix.Length).Replace('\', '/')
                    [void]$tracked.TryGetValue($shown, [ref]$treePath)
                }
                if (Test-RustFile $key) {
                    if (-not $script:ScannedFiles[$entry.Package].Contains($key)) {
                        $errors += "$($entry.Package) compiles $shown, which its source scans do not read (outside the crate directory, ignored by git, or under target/)"
                    }
                } elseif ($null -eq $treePath) {
                    # Outside the repository, ignored by git or under target/: no scan reads it.
                    $errors += "$($entry.Package) compiles $shown, which is not among the files the scans cover (outside the repository, ignored by git, under target/ or below vendor/)"
                } else {
                    if ((Test-WorkspaceWide $treePath) -or [string]::Equals((Get-SelectionOwner $Model $treePath), $entry.Package, $script:Ordinal)) { continue }
                    if (Test-Unresolved $entry.Package) { [void]$unchecked.Add($entry.Package); continue }
                    $named = @(@($script:CompileReads[$entry.Package]) | Where-Object { [string]::Equals($_.Target, $treePath, $script:OrdinalIgnoreCase) })
                    if ($named.Count -gt 0) { [void]$outside.Add($entry.Package + '|' + $treePath); continue }
                    $readErrors += ("$($entry.Package) compiles $treePath, which no include_str!/include_bytes! in its source names " +
                        '(a renamed macro, a macro of another crate, a procedural macro); the core selection reads the source and would not select the crate when the file changes')
                }
            }
        }
    }
    return [pscustomobject]@{ Errors = @(Select-Distinct $errors); ReadErrors = @(Select-Distinct $readErrors); Files = $count; DepInfo = $done.Count
        Outside = $outside.Count; Unchecked = @($unchecked) }
}

# ---- builds judged by cargo's report --------------------------------------------------------

function Invoke-ReportedBuild([string[]]$Arguments, $Model) {
    # One cargo command that only builds, with --message-format=json: prints what the compilers say
    # and returns the exit code and the workspace artifacts cargo reports (those it built, and those
    # it found up to date with the sources). TestHarness: a target built as its own test.
    $names = New-OrdinalTable
    foreach ($member in $Model.Members) { $names[[string]$member.Package.id] = $member.Name }
    $lines = @(Invoke-HbsCargo -Arguments ($Arguments + @('--message-format=json')) -LockDir $script:LockDir -Worktree $script:TreeRoot -Capture -AllowFailure)
    $code = $script:HbsCargoExitCode
    $artifacts = @(foreach ($line in $lines) {
        if (-not $line.StartsWith('{', $script:Ordinal)) { if ($line.Trim().Length -gt 0) { Write-Host $line }; continue }
        $message = $line | ConvertFrom-Json
        if ($message.reason -eq 'compiler-message') {
            $rendered = [string]$message.message.rendered
            if ($rendered) { Write-Host $rendered.TrimEnd() }
            continue
        }
        if ($message.reason -ne 'compiler-artifact' -or -not $names.ContainsKey([string]$message.package_id)) { continue }
        [pscustomobject]@{ Crate = $names[[string]$message.package_id]; Kinds = @($message.target.kind | ForEach-Object { [string]$_ }); Name = [string]$message.target.name
            Features = @($message.features | ForEach-Object { [string]$_ }); TestHarness = [bool]$message.profile.test; Executable = [string]$message.executable }
    })
    return [pscustomobject]@{ Code = $code; Artifacts = $artifacts }
}

# ---- build without fixtures (full mode) -----------------------------------------------------

function Invoke-DefaultFeatureBuild($Model) {
    # The executables with default features, which must leave the fixtures feature off (S1-C plan
    # OD-24). Product code that builds only with fixture code fails here. What was built is taken
    # from cargo's own report (Invoke-ReportedBuild): every bin target of the workspace must be among
    # the artifacts (cargo skips, with exit 0, a bin whose required-features are off), and no
    # workspace artifact may be built with a feature named fixtures. Runs before the builds for the
    # tests, whose executables (all features) take the place of these. The line before the build
    # states only how it is asked for; whether fixtures stayed off is known only from that report,
    # so it is printed after the build.
    $expected = @()
    foreach ($member in $Model.Members) {
        foreach ($target in $member.Package.targets) {
            if (-not (Test-In 'bin' @($target.kind))) { continue }
            $required = @()
            if ($target.PSObject.Properties['required-features']) { $required = @($target.'required-features' | ForEach-Object { [string]$_ }) }
            $expected += [pscustomobject]@{ Crate = $member.Name; Name = [string]$target.name; Required = $required }
        }
    }
    $listed = 'none in the workspace'
    if ($expected.Count -gt 0) { $listed = (@($expected | ForEach-Object { "$($_.Name) ($($_.Crate))" }) -join ', ') }
    Write-Host "[gate] Executables to build with default features (no --all-features): $listed"
    $started = Get-Date
    $build = Invoke-ReportedBuild @('build', '--workspace', '--bins', '--locked') $Model
    $built = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $crates = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $problems = @()
    foreach ($artifact in $build.Artifacts) {
        [void]$crates.Add($artifact.Crate)
        if (Test-In 'bin' $artifact.Kinds) { [void]$built.Add($artifact.Crate + '|' + $artifact.Name) }
        if (Test-In 'fixtures' $artifact.Features) {
            $problems += "$($artifact.Crate) ($($artifact.Kinds -join ', ') target $($artifact.Name)) was built with the features [$($artifact.Features -join ', ')]; fixtures must stay off without --all-features"
        }
    }
    if ($build.Code -ne 0) {
        throw ("cargo build --workspace --bins --locked (default features, no --all-features) failed (exit $($build.Code)): " +
            'the executables must build without the fixtures feature; product code may not need fixture code (compiler errors above)')
    }
    foreach ($bin in $expected) {
        if ($built.Contains($bin.Crate + '|' + $bin.Name)) { continue }
        $needs = 'it has no required-features'
        if ($bin.Required.Count -gt 0) { $needs = "required-features [$($bin.Required -join ', ')]" }
        $problems += "executable $($bin.Name) ($($bin.Crate)) was not built ($needs): cargo skips a bin whose required features are off, and every executable must build with default features"
    }
    if ($problems.Count -gt 0) {
        Stop-Gate $problems "the default-feature build of the executables did not show them building without fixture code ($($problems.Count) problem(s) listed above)"
    }
    $seconds = ((Get-Date) - $started).TotalSeconds
    Write-Host ("[gate] Executables built with default features: {0}; {1} workspace crate(s) built, none with fixtures on; that build took {2:N1} s, a wait for a build slot included" -f $listed, $crates.Count, $seconds)
}

# ---- executables for the tests --------------------------------------------------------------
# A test may run an executable of another package, which it finds in target\debug\ by name. cargo
# does not know that: an executable left there by an earlier build, or by the default-feature build,
# would do as well. So the gate names the executables the tests may run, has each one built with all
# features, and lets the tests start only when cargo has reported every one of them in this run.

function Get-TestExecutables($Model, $Policy, [string[]]$Crates, [bool]$Whole) {
    # The executables the tests of $Crates may run: the bins and examples of the packages that
    # testBins.map lists for them, and with $Whole (full mode) the bins of every crate of the
    # workspace. ByTests: "cargo test" of $Crates builds it. It builds the bins of a package
    # that has an integration test, and every example but one with "test = true", which it builds
    # as a test only.
    $listed = @()
    foreach ($crate in $Crates) {
        $entry = $Policy.testBins.map.PSObject.Properties[$crate]
        if ($null -ne $entry) { $listed += @($entry.Value | ForEach-Object { [string]$_ }) }
    }
    $listed = @(Select-Distinct ([string[]]$listed))
    $executables = @(foreach ($member in $Model.Members) {
        $isListed = Test-In $member.Name $listed
        if (-not $isListed -and -not $Whole) { continue }
        $tested = Test-In $member.Name $Crates
        $targets = @($member.Package.targets)
        $hasTests = @($targets | Where-Object { (Test-In 'test' @($_.kind)) -and $_.test }).Count -gt 0
        foreach ($target in $targets) {
            if (Test-In 'bin' @($target.kind)) { $kind = 'bin'; $byTests = $tested -and $hasTests }
            elseif ($isListed -and (Test-In 'example' @($target.kind))) { $kind = 'example'; $byTests = $tested -and -not $target.test }
            else { continue }
            [pscustomobject]@{ Crate = $member.Name; Kind = $kind; Name = [string]$target.name; ByTests = $byTests }
        }
    })
    $problems = @(foreach ($name in $listed) {
        if (@($executables | Where-Object { [string]::Equals($_.Crate, $name, $script:Ordinal) }).Count -eq 0) {
            "testBins: '$name' is no workspace crate with a bin or an example"
        }
    })
    if ($problems.Count -gt 0) { Stop-Gate $problems "$($problems.Count) wrong entry(s) in testBins.map of tools/policy/layers.json (listed above)" }
    return ,$executables
}

function Invoke-TestBuild($Model, $Policy, [string[]]$Selection, [string[]]$Crates, [bool]$Whole) {
    # Builds everything the tests of $Crates need, and no test starts: first the packages whose
    # executables "cargo test" does not build, then the tests. Then every executable must be among
    # the artifacts cargo reported in these two builds, and be there.
    $executables = Get-TestExecutables $Model $Policy $Crates $Whole
    $artifacts = @()
    $apart = @(Select-Distinct ([string[]]@($executables | Where-Object { -not $_.ByTests } | ForEach-Object { $_.Crate })))
    if ($apart.Count -gt 0) {
        # Bins and examples: a test may run another package's example (hbs_view_bench runs the
        # example approval_session of hbs_cli as its engine).
        $arguments = @('build')
        foreach ($crate in $apart) { $arguments += @('-p', $crate) }
        $build = Invoke-ReportedBuild ($arguments + @('--bins', '--examples', '--all-features', '--locked')) $Model
        if ($build.Code -ne 0) { throw "cargo build of the executables for the tests failed (exit $($build.Code); compiler errors above)" }
        $artifacts += $build.Artifacts
    }
    $build = Invoke-ReportedBuild (@('test') + $Selection + @('--all-features', '--locked', '--no-run')) $Model
    if ($build.Code -ne 0) { throw "cargo test --no-run (the build of the tests) failed (exit $($build.Code); compiler errors above)" }
    $artifacts += $build.Artifacts
    $problems = @(foreach ($needed in $executables) {
        $reported = @($artifacts | Where-Object { -not $_.TestHarness -and $_.Executable.Length -gt 0 -and (Test-In $needed.Kind $_.Kinds) -and
            [string]::Equals($_.Crate, $needed.Crate, $script:Ordinal) -and [string]::Equals($_.Name, $needed.Name, $script:Ordinal) })
        if ($reported.Count -eq 0) {
            "$($needed.Kind) $($needed.Name) ($($needed.Crate)): cargo reported no build of it in this run; one that lies in target\ is of another run or other features"
        } elseif (-not [IO.File]::Exists($reported[-1].Executable)) {
            "$($needed.Kind) $($needed.Name) ($($needed.Crate)): cargo reported $($reported[-1].Executable), which is not there"
        }
    })
    if ($problems.Count -gt 0) { Stop-Gate $problems "$($problems.Count) executable(s) that the tests may run were not built in this run (listed above); no test was started" }
    $note = ''
    if ($apart.Count -gt 0) { $note = "; built apart from the tests: [$($apart -join ', ')]" }
    Write-Host "[gate] Executables for the tests: $(@($executables).Count), each reported by cargo in this run with all features$note"
}

# ---- main -----------------------------------------------------------------------------------

$pushed = $false
$previousConsoleEncoding = [Console]::OutputEncoding
# Until hbs-gate.exe starts, what fails is this script's preparation, not a stage: the gate did
# not start (as tools\gate.cmd says when ops\env.cmd or the build of the gate fails).
$preparing = $true
$handoffPath = Join-Path $script:PolicyRepo "target\hbs-gate\handoff-$PID.txt"
try {
    # Git -z paths, cargo JSON and the lines of hbs-gate.exe use UTF-8, including Korean paths.
    [Console]::OutputEncoding = $script:Utf8
    # What the stages here read: the build slots, the scanner and the policy. The names are read
    # before any stage: every stage's failure details hide banned terms in file names.
    $script:LockDir = Get-HbsTokenDir $script:PolicyRepo
    Add-Type -Path (Join-Path $script:ToolsRoot 'lib\RustScan.cs')
    $policy = Read-Json (Join-Path $script:ToolsRoot 'policy\layers.json')
    $script:NamesPolicy = Read-Json (Join-Path $script:ToolsRoot 'policy\names.json')
    $script:NameMatchers = @(Get-NameMatchers $script:NamesPolicy.terms)
    Write-Host "[gate] policy from $script:ToolsRoot; build slots in $script:LockDir"
    $nativeGate = Build-NativeGate
    if ([IO.File]::Exists($handoffPath)) { [IO.File]::Delete($handoffPath) }
    $preparing = $false

    # inputs, toolchain, paths (core mode), format: hbs-gate.exe.
    $nativeCode = Invoke-NativeGate $nativeGate $handoffPath
    if ($nativeCode -eq 1) { exit 1 }
    if ($nativeCode -ne $script:HandedOver -or -not [IO.File]::Exists($handoffPath)) {
        throw "hbs-gate.exe ended with exit $nativeCode and no verdict (its messages are above); only exit $($script:HandedOver) with its handoff file goes on"
    }
    $handoff = Read-Handoff $handoffPath $script:NativeStages[$Mode]
    foreach ($stage in $handoff.Stages) { $script:StagesRun.Add($stage) }
    $script:TreeRoot = $handoff.Tree
    Push-Location -LiteralPath $script:TreeRoot
    $pushed = $true
    # The files below vendor\ go to the vendor stage only; every other stage reads the rest.
    $files = @($handoff.Files)
    $vendorFiles = @($handoff.VendorFiles)
    $changedOutside = @($handoff.Changed)
    $scopeCrates = @($handoff.Crates)

    Start-Stage 'links'
    if ($Mode -eq 'full') { $links = Test-MarkdownLinks -Root $script:TreeRoot -Files $files -All }
    else { $links = Test-MarkdownLinks -Root $script:TreeRoot -Files $files -Changed $changedOutside }
    $which = "every one of $($links.Documents) Markdown file(s)"
    if ($Mode -eq 'core') { $which = "$($links.Checked) of $($links.Documents) Markdown file(s): every link of the $($links.Changed) changed, and the links to a changed path in $($links.Linking) other(s)" }
    $linkLine = "[gate] Links: $which; $($links.Links) relative link(s) checked, $($links.Anchors) with an anchor; $($links.External) external link(s) not followed (no network)"
    if ($links.Errors.Count -gt 0) {
        Write-Host $linkLine
        Stop-Gate @($links.Errors | ForEach-Object { "links: $_" }) "$($links.Errors.Count) broken link(s) in $($links.Broken) Markdown file(s) (listed above)"
    }
    Write-Host $linkLine

    Start-Stage 'vendor'
    # First without cargo: the folders, the bytes each .cargo-checksum.json lists and the
    # configuration that sends cargo there; then what cargo reads from them.
    $lockPath = Join-Path $script:TreeRoot 'Cargo.lock'
    if (-not [IO.File]::Exists($lockPath)) { throw 'Cargo.lock is missing; the vendor stage checks vendor/ against it.' }
    $configPath = Join-Path $script:TreeRoot '.cargo\config.toml'
    $configText = $null
    if ([IO.File]::Exists($configPath)) { $configText = [IO.File]::ReadAllText($configPath, $script:Utf8) }
    $vendorProblems = New-Object 'Collections.Generic.List[string]'
    $vendor = Test-VendorFiles $script:TreeRoot ([IO.File]::ReadAllText($lockPath, $script:Utf8)) $vendorFiles $configText $vendorProblems
    if ($vendorProblems.Count -gt 0) { Stop-Gate $vendorProblems.ToArray() "$($vendorProblems.Count) problem(s) in vendor/ or .cargo/config.toml (listed above); tools\vendor.ps1 writes both from Cargo.lock" }
    # Offline, as every cargo step: the sources are in vendor\ (.cargo\config.toml); tools\README.md,
    # "Vendored sources", says so and tools\test-gate.ps1 checks the two agree.
    $metadataText = (Invoke-GateCargo @('metadata', '--format-version', '1', '--all-features', '--locked', '--offline') -Capture) -join "`n"
    $metadata = $metadataText | ConvertFrom-Json
    $buildLines = @(Invoke-GateCargo (Get-VendorTreeCommand) -Capture)
    $shape = Test-VendorShape $script:TreeRoot $vendor @($metadata.packages) ([string[]]@($metadata.workspace_members)) $buildLines $vendorProblems
    if ($vendorProblems.Count -gt 0) { Stop-Gate $vendorProblems.ToArray() "$($vendorProblems.Count) problem(s) in vendor/ against what cargo reads there (listed above); tools\vendor.ps1 writes it from Cargo.lock" }
    $fromGit = @($vendor.Packages | Where-Object { [string]::Equals($_.Kind, 'git', $script:Ordinal) }).Count
    Write-Host ("[gate] Vendored sources: $($script:VendorFolder)/ holds the $(@($vendor.Packages).Count) external package(s) of Cargo.lock ($(@($vendor.Packages).Count - $fromGit) from crates.io, $fromGit from $(@($vendor.Git).Count) git source(s)): " +
        "$($shape.Built) with their sources (what a build of the workspace compiles for x86_64-pc-windows-msvc: normal, build and dev dependencies, all features), " +
        "$($shape.Manifests) with their manifest and $($shape.StandIns) empty stand-in(s) for their targets' sources; $($vendor.Files) file(s), " +
        ('{0:N1} MB' -f ($vendor.Bytes / 1MB)) + ', each with the SHA-256 its .cargo-checksum.json lists; .cargo/config.toml takes every source from there, offline')

    Start-Stage 'layers'
    $model = Get-WorkspaceModel $metadata
    $memberNames = @($model.Members | ForEach-Object { $_.Name })
    $errors = @()
    if ($Mode -eq 'core') {
        foreach ($crate in $scopeCrates) {
            if ($memberNames -cnotcontains $crate) { $errors += "scope: crate entry '$crate' is not a workspace member" }
        }
    }
    $layerResult = Test-Layers $metadata $policy $model
    $errors += $layerResult.Errors
    $errors += @(Test-FixtureFeatures $model)
    $errors += @(Test-ClippyConfig $policy $model $files)
    $apiResult = Test-Api $policy $model $files
    $errors += $apiResult.Errors
    # After Test-Api, which scans each crate's .rs files.
    $errors += @(Read-RunReads $policy $model $files)
    # The app folder (policy entry appFolder): the layout of the two scripts is the one the code forms.
    $appLine = '[gate] App folder: not checked (no appFolder entry in the policy)'
    $thirdLine = $null
    $appEntry = $policy.PSObject.Properties['appFolder']
    if ($null -ne $appEntry) {
        $appSpec = $appEntry.Value
        if (-not $appSpec.PSObject.Properties['ps1'] -or -not $appSpec.PSObject.Properties['cmd'] -or -not [string]$appSpec.ps1 -or -not [string]$appSpec.cmd) {
            $errors += 'app folder: the policy entry appFolder must name the two scripts (ps1, cmd)'
        } else {
            $noticeSpec = $null
            if ($appSpec.PSObject.Properties['notices']) { $noticeSpec = $appSpec.notices }
            $manualSpec = $null
            if ($appSpec.PSObject.Properties['manual']) { $manualSpec = $appSpec.manual }
            $app = Test-AppFolder $script:TreeRoot @($model.Members | ForEach-Object { $_.Package }) $files ([string]$appSpec.ps1) ([string]$appSpec.cmd) $noticeSpec $manualSpec
            $errors += @($app.Problems | ForEach-Object { "app folder: $_" })
            $shown = @($app.Layout.Entries | ForEach-Object { if ($_.Kind -eq 'folder') { $_.Name + '\' } else { $_.Name } })
            $notices = $app.Notices
            $manualShown = 'the manual not read'
            if ($null -ne $app.Manual) { $manualShown = "the manual $($app.Manual.Folder)\, a copy of $($app.Manual.From)/ (policy appFolder.manual): $($app.Manual.File), which the app opens, and the $(@($app.Manual.Pictures).Count) picture(s) it shows; $($app.Manual.Outside) of its links lead out of $($app.Manual.From)/ and do not resolve in the app folder" }
            $appLine = "[gate] App folder: $($appSpec.ps1) and $($appSpec.cmd) lay out [$($shown -join ', ')] as the code forms them, and $($notices.Folder)\ with the $(@($notices.Files).Count) license and notice file(s) of the policy entry appFolder.notices; product packs [$(@($app.Layout.PackIds) -join ', ')]; programs of product packs [$(@($app.Layout.Programs | ForEach-Object { "$($app.Layout.Packs)\$($_.Pack)\$($_.Path.Replace('/', '\'))" }) -join ', ')]; $($app.Layout.Swept.Count) executable name(s) formed with with_file_name under crates/*/src/, each in the layout; $($notices.Reads) compile-time read(s) under crates/*/src/: $($notices.Own) of files in the repository's own places, the others of $(@($notices.Assets).Count) third-party file(s), each with its notices; $manualShown"
            # The license texts of the linked packages (policy appFolder.notices.thirdParty): the
            # tree's folder is what tools\third-party.ps1 writes from Cargo.lock and the sources.
            $third = $notices.ThirdParty
            if ($null -ne $third -and @($app.Layout.Problems).Count -gt 0) {
                $errors += "app folder: the license texts of the linked packages ($($third.Folder)/, policy appFolder.notices.thirdParty) are not checked while the layout above has problems"
            } elseif ($null -ne $third) {
                $roots = @(Get-ThirdPartyRoots $app.Layout)
                $treeLines = @(Invoke-GateCargo (Get-ThirdPartyCommand $roots) -Capture)
                $thirdProblems = New-Object 'Collections.Generic.List[string]'
                $linked = @(Read-LinkedPackages $treeLines @($metadata.packages) ([string[]]@($metadata.workspace_members)) $thirdProblems)
                $expected = Get-ThirdParty $third $linked $roots $thirdProblems
                $compared = Test-ThirdParty $script:TreeRoot $files $third $expected $thirdProblems
                $errors += @($thirdProblems | ForEach-Object { "third-party: $_" })
                $from = @(foreach ($source in $expected.Sources.Keys) { "$($expected.Sources[$source]) from $source" }) -join ', '
                $thirdLine = "[gate] Third-party licenses: $($third.Folder)/ lists the $(@($expected.Rows).Count) external package(s) that a build of [$($roots -join ', ')] links (Cargo.lock; x86_64-pc-windows-msvc, normal dependencies, the features of that build): $from; $($expected.Texts) license text(s), each the bytes of a file of a package source, $compared file(s) compared; $($expected.Borrowed) package(s) without a license file carry the texts the policy declares"
            }
        }
    }
    if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) layer violation(s) (listed above)" }
    Write-Host "[gate] Layers: $($layerResult.Checked) workspace crate(s) checked against the policy; API rules applied to $($apiResult.Crates) crate(s); fixture paths checked in $($apiResult.FixtureFiles) file(s) outside tests/ and src/fixtures/"
    Write-Host $appLine
    if ($null -ne $thirdLine) { Write-Host $thirdLine }
    Show-CompileReads $model
    $runReadCount = 0
    foreach ($name in @($script:RunReads.Keys)) { $runReadCount += @($script:RunReads[$name]).Count }
    Write-Host "[gate] Run-time reads: $runReadCount file(s) that the tests of $($script:RunReads.Count) crate(s) read when they run (policy entry runReads)"

    Start-Stage 'scans'
    Test-Scans $files ([bool]$StageEnd) $model

    Start-Stage 'dependencies'
    Test-DependencyPolicy $metadata $model

    # Crates to lint and test.
    if ($Mode -eq 'full') {
        $selection = @('--workspace')
        Write-Host '[gate] Selection: whole workspace'
    } else {
        # A change below vendor\ is a change of every crate's dependencies, as one of Cargo.lock
        # (workspace-wide, noted below); no crate owns or reads those files (compiled sources).
        $owners = @()
        $pathOwner = New-OrdinalTable
        foreach ($path in $changedOutside) {
            $owner = Get-SelectionOwner $model $path
            $pathOwner[$path] = $owner
            if ($owner) { $owners += $owner }
        }
        $owners = @(Select-Distinct $owners)
        # Readers: crates whose source reads a changed file at compile time, or whose tests read
        # it when they run (policy entry runReads), unless the file is their own (then they own a
        # changed file). Without letter case, as Windows opens files.
        $readers = New-OrdinalTable
        foreach ($member in $model.Members) {
            $hits = @()
            foreach ($read in @($script:CompileReads[$member.Name])) {
                if ($null -eq $read.Target) { continue }
                foreach ($path in $changedOutside) {
                    if ([string]::Equals($read.Target, $path, $script:OrdinalIgnoreCase) -and
                        -not [string]::Equals($pathOwner[$path], $member.Name, $script:Ordinal)) { $hits += $path }
                }
            }
            # The files its tests read when they run (policy entry runReads) count the same.
            if ($script:RunReads.ContainsKey($member.Name)) {
                foreach ($read in @($script:RunReads[$member.Name])) {
                    foreach ($path in $changedOutside) {
                        if ([string]::Equals($read, $path, $script:OrdinalIgnoreCase) -and
                            -not [string]::Equals($pathOwner[$path], $member.Name, $script:Ordinal)) { $hits += $path }
                    }
                }
            }
            if ($hits.Count -gt 0) { $readers[$member.Name] = @(Get-UniquePaths $hits) }
        }
        $readerNames = @(Get-UniquePaths @($readers.Keys))
        # Unresolved readers: a crate with a read whose file the scan cannot name may read any
        # changed file except a .rs file outside its own directory (the compiled-sources check
        # refuses those), so it is selected when a changed file is not a .rs file.
        $unresolved = @(Get-UniquePaths @($model.Members | Where-Object { Test-Unresolved $_.Name } | ForEach-Object { [string]$_.Name }))
        $notRust = @($changedOutside | Where-Object { -not (Test-RustFile $_) })
        $unresolvedSelected = @()
        if ($notRust.Count -gt 0) { $unresolvedSelected = $unresolved }
        $selected = @(Select-Distinct (@($owners) + $scopeCrates + $readerNames + $unresolvedSelected))
        $workspaceWide = @($changedOutside | Where-Object { Test-WorkspaceWide $_ })
        $vendorChanged = @($handoff.ChangedVendor).Count
        if ($vendorChanged -gt 0) { $workspaceWide += "$vendorChanged file(s) below $($script:VendorFolder)/" }
        $readerText = @(foreach ($name in $readerNames) { "$name ($(@($readers[$name]) -join ', '))" }) -join ', '
        Write-Host (Hide-BannedTerms ("[gate] Selection: owners of changed files [$($owners -join ', ')]; crate entries [$($scopeCrates -join ', ')]; " +
            "readers of changed files [$readerText]; unresolved readers [$($unresolvedSelected -join ', ')]"))
        if ($unresolved.Count -gt 0) {
            if ($unresolvedSelected.Count -gt 0) {
                Write-Host "[gate] Note: unresolved readers [$($unresolved -join ', ')] selected: $($notRust.Count) changed file(s) are not .rs files, and one of them may be a file that their source does not name"
            } else {
                Write-Host "[gate] Note: unresolved readers [$($unresolved -join ', ')] not selected: every changed file is a .rs file, and no crate compiles a .rs file outside its own directory (compiled sources)"
            }
        }
        if ($workspaceWide.Count -gt 0) {
            Write-Host "[gate] Note: workspace-wide files changed ($($workspaceWide -join ', ')); core mode still checks only the selection; the full gate covers the rest"
        }
        $selection = @()
        foreach ($crate in $selected) { $selection += @('-p', $crate) }
    }

    Start-Stage 'clippy'
    if ($selection.Count -eq 0) {
        Write-Host '[gate] Clippy: no crate selected'
    } else {
        $memberById = New-OrdinalTable
        foreach ($member in $model.Members) { $memberById[[string]$member.Package.id] = $member.Name }
        $selectedMembers = @($model.Members | Where-Object { $Mode -eq 'full' -or $selected -ccontains $_.Name })
        $libKinds = @('lib', 'rlib', 'dylib', 'cdylib', 'staticlib', 'proc-macro')
        $hasLib = @($selectedMembers | Where-Object { @($_.Package.targets | Where-Object { @($_.kind | Where-Object { $libKinds -contains $_ }).Count -gt 0 }).Count -gt 0 }).Count -gt 0
        $nonTest = @('--bins', '--examples')
        if ($hasLib) { $nonTest = @('--lib') + $nonTest }
        $depInfo = New-Object 'Collections.Generic.List[object]'
        $warnings = New-Object 'Collections.Generic.List[string]'
        $clippyMark = Get-ClippyMark $files
        Invoke-GateClippy 'non-test targets, unwrap family forbidden' ($selection + $nonTest + @('--target-dir', $script:NonTestTarget)) '-F' $clippyMark $memberById $null $warnings
        # The compiled sources are read from this pass: it compiles every target the first one does.
        Invoke-GateClippy 'all targets' ($selection + @('--all-targets')) '-D' $clippyMark $memberById $depInfo $warnings
        if ($warnings.Count -gt 0) { Stop-Gate @(Select-Distinct $warnings) "$($warnings.Count) clippy warning(s) left by -D warnings (listed above); the clippy configuration must be clean" }
        $compiled = Test-CompiledSources $depInfo ([string]$metadata.workspace_root) $model $files
        $problems = @($compiled.Errors) + @($compiled.ReadErrors)
        if ($problems.Count -gt 0) {
            $parts = @()
            if ($compiled.Errors.Count -gt 0) { $parts += "$($compiled.Errors.Count) compiled file(s) outside the scanned sources" }
            if ($compiled.ReadErrors.Count -gt 0) { $parts += "$($compiled.ReadErrors.Count) compile-time read(s) that the source does not name" }
            Stop-Gate $problems (($parts -join ', ') + ' (listed above)')
        }
        $readNote = "$($compiled.Outside) compile-time read(s) of files outside their crate, each named in its source"
        if ($compiled.Unchecked.Count -gt 0) { $readNote += " (not checked for the unresolved readers [$($compiled.Unchecked -join ', ')])" }
        Write-Host "[gate] Compiled sources: $($compiled.Files) file(s) from $($compiled.DepInfo) dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; $readNote"
    }

    Start-Stage 'tests'
    if ($selection.Count -eq 0) {
        Write-Host '[gate] Tests: no crate selected'
    } else {
        # The default-feature build comes first: the executables it leaves are not the tests'.
        if ($Mode -eq 'full') { Invoke-DefaultFeatureBuild $model }
        Invoke-TestBuild $model $policy $selection @($selectedMembers | ForEach-Object { $_.Name }) ($Mode -eq 'full')
        [void](Invoke-GateCargo (@('test') + $selection + @('--all-features', '--locked')))
    }

    Write-Host "[gate] PASS ($Mode$(if ($StageEnd) { ', stage-end' }): $($script:StagesRun -join ', '))"
    exit 0
} catch {
    $reason = Hide-BannedTerms ($_.Exception.Message -replace '\s*[\r\n]+\s*', ' ')
    if ($preparing) {
        Write-Host "[gate.ps1] REFUSED: $reason; the gate did not start."
        exit 3
    }
    Write-Host "[gate] FAIL [$script:Stage]: $reason"
    exit 1
} finally {
    if ($pushed) { Pop-Location }
    if ([IO.File]::Exists($handoffPath)) { [IO.File]::Delete($handoffPath) }
    [Console]::OutputEncoding = $previousConsoleEncoding
}

# hbstudio gate. Run .\ops\env.ps1 in the calling shell first.
#
#   Package (core):   powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope <scope.txt> [-Tree <path>]
#   Workspace (full): powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full [-StageEnd] [-Tree <path>]
#
# The last line printed is "[gate] PASS (...)" or "[gate] FAIL [<stage>]: <reason>"; the exit code
# is 0 or 1 accordingly. Stages run cheapest first:
#   inputs, toolchain, paths (core only), format, links, layers, scans, dependencies, clippy, tests.
# links checks the relative links of the Markdown files (tools\lib\links.ps1): every one in full
# mode; in core mode every link of a changed Markdown file and the links of other Markdown files
# to a changed path. layers also checks that the app folder of ops\build-app.ps1 and
# ops\build-app.cmd is the one the product source forms, with the licenses and notices of what
# the executables carry (policy entry appFolder).
# Core mode lints and tests only the workspace crates that own changed files, the crates whose
# source reads a changed file at compile time (include_str!/include_bytes!; a crate whose reads
# the scan cannot resolve whenever a file other than a .rs file changed) and the scope's "crate"
# entries; layers and scans always cover the whole tree. No folder is excepted: every stage
# reads every file of the tree by the same rules. No workspace crate may compile a file that the
# scans do not cover (outside the repository, ignored by git, under target\) or depend on a path
# package outside the workspace (layers: path packages and #[path]/include! targets; clippy:
# the compiler's dep-info). Clippy runs twice: non-test targets with every relied-on lint
# forbidden (-F), then all targets with the unwrap family denied (tests may allow it) and the
# disallowed-* lints still forbidden.
# Fixture code (feature "fixtures", src\fixtures\) is reached only from tests\ and src\fixtures\,
# no default feature, normal or build dependency or bin turns it on (layers), and full mode also
# builds the executables with default features, judged by cargo's report of what it built (tests).
# Paths and policy text are compared ordinally, never by culture (see "text comparison" below).
# Policy, deny.toml and the scanner come from the repository that holds this script.
# Every cargo step runs through tools\lib\tokens.ps1 (two shared build slots, two jobs, disk check,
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

# Protected set (fixed by the lead). Matched case-insensitively.
$script:ProtectedPatterns = @('**/Cargo.toml', 'Cargo.lock', 'deny.toml', 'rust-toolchain.toml',
    'rustfmt.toml', '**/clippy.toml', '.cargo/**', 'tools/**', 'ops/**', 'AGENTS.md', 'CLAUDE.md',
    '.gitattributes', 'docs/process/**', 'docs/design/**', 'docs/adr/**')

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

function Read-Git([string[]]$Arguments) {
    $lines = @(& git -C $script:TreeRoot @Arguments)
    if ($LASTEXITCODE -ne 0) { throw "git $($Arguments -join ' ') failed (exit $LASTEXITCODE)" }
    return ($lines -join "`n")
}

function Test-GitSucceeds([string[]]$Arguments) {
    # Exit status only. PowerShell 5.1 turns redirected native stderr into error records, which
    # would stop the script under ErrorActionPreference=Stop; relax it for this call.
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & git -C $script:TreeRoot @Arguments 2>&1 | Out-Null
        return ($LASTEXITCODE -eq 0)
    } finally {
        $ErrorActionPreference = $previous
    }
}

function Get-GitPaths([string[]]$Arguments) {
    $output = Read-Git $Arguments
    return @($output.Split([char]0) | Where-Object { $_.Length -gt 0 })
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

# ---- globs and scope ------------------------------------------------------------------------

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

function Test-Glob([string]$Path, [string[]]$Patterns, [bool]$IgnoreCase) {
    $options = [Text.RegularExpressions.RegexOptions]::CultureInvariant
    if ($IgnoreCase) { $options = $options -bor [Text.RegularExpressions.RegexOptions]::IgnoreCase }
    foreach ($pattern in $Patterns) {
        if ([regex]::IsMatch($Path, (Get-GlobRegex $pattern), $options)) { return $true }
    }
    return $false
}

function Test-Protected([string]$Path) { return (Test-Glob $Path $script:ProtectedPatterns $true) }

function Read-ScopeFile([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes($Path)
    try {
        $text = (New-Object Text.UTF8Encoding($false, $true)).GetString($bytes)
    } catch {
        throw "Scope file is not valid UTF-8: $Path"
    }
    if ($text.Length -gt 0 -and $text[0] -eq [char]0xFEFF) { $text = $text.Substring(1) }
    $result = [pscustomobject]@{ Base = $null; Paths = @(); Protected = @(); Crates = @() }
    $errors = @()
    $seen = New-OrdinalTable
    $lineNo = 0
    foreach ($raw in ($text -split "`n")) {
        $lineNo++
        $line = $raw.TrimEnd("`r")
        $hash = $line.IndexOf([char]'#')
        if ($hash -ge 0) { $line = $line.Substring(0, $hash) }
        $line = $line.Trim()
        if ($line.Length -eq 0) { continue }
        $where = "scope line ${lineNo}"
        $parts = @($line -split '\s+')
        if ($parts.Count -ne 2) { $errors += "${where}: expected '<keyword> <value>', got '$line'"; continue }
        $keyword = $parts[0]; $value = $parts[1]
        $key = "$keyword $value"
        if ($seen.ContainsKey($key)) { $errors += "${where}: duplicate entry '$key'"; continue }
        $seen[$key] = $true
        # Regular expressions compare characters ordinally (a switch on strings would not).
        switch -Regex -CaseSensitive ($keyword) {
            '^base$' {
                if ($value -notmatch '^[0-9a-f]{40}$') { $errors += "${where}: base must be a full 40-digit lowercase commit id, got '$value'"; break }
                if ($null -ne $result.Base) { $errors += "${where}: more than one base entry"; break }
                $result.Base = $value
            }
            '^path$' {
                $problem = Test-ScopeGlob $value
                if ($problem) { $errors += "${where}: path '$value': $problem"; break }
                if ($value.EndsWith('/', $script:Ordinal)) { $value += '**' }
                $result.Paths += $value
            }
            '^protected$' {
                if ($value.IndexOfAny([char[]]@('*', '?')) -ge 0) { $errors += "${where}: protected '$value' must be an exact path, not a glob"; break }
                $problem = Test-ScopeGlob $value
                if ($problem) { $errors += "${where}: protected '$value': $problem"; break }
                if ($value.EndsWith('/', $script:Ordinal)) { $errors += "${where}: protected '$value' must name a file"; break }
                if (-not (Test-Protected $value)) { $errors += "${where}: '$value' is not in the protected set; use a 'path' entry"; break }
                $result.Protected += $value
            }
            '^crate$' {
                if ($value -notmatch '^[A-Za-z0-9_-]+$') { $errors += "${where}: invalid crate name '$value'"; break }
                $result.Crates += $value
            }
            default { $errors += "${where}: unknown keyword '$keyword'; expected base, path, protected or crate" }
        }
    }
    if ($null -eq $result.Base -and -not ($errors -match 'more than one base')) { $errors += 'scope has no base entry; exactly one "base <40-hex commit>" is required' }
    if ($result.Paths.Count -eq 0 -and $result.Protected.Count -eq 0) { $errors += 'scope authorizes no paths (no path or protected entry)' }
    if ($errors.Count -gt 0) { Stop-Gate $errors "Scope file has $($errors.Count) error(s) (listed above): $Path" }
    return $result
}

function Test-ScopeGlob([string]$Value) {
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

# ---- tree files -----------------------------------------------------------------------------

function Get-TreeFiles {
    # Tracked and untracked non-ignored files that exist on disk, in every folder of the tree:
    # the files that format, layers and scans cover.
    $paths = @(Get-UniquePaths @(Get-GitPaths @('ls-files', '-z', '--cached', '--others', '--exclude-standard')))
    return @($paths | Where-Object { Test-Path -LiteralPath (Join-Path $script:TreeRoot $_) -PathType Leaf })
}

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

# ---- format ---------------------------------------------------------------------------------

function Test-SourceFormat([string[]]$Files) {
    $errors = @()
    foreach ($path in $Files) {
        # cmd.exe scripts are the one exception to LF: ASCII with CRLF line ends, because cmd.exe
        # finds labels wrongly in a batch file whose lines end in LF alone (ADR 0044).
        $crlf = $path -match '\.cmd$'
        $lf = -not $crlf -and ($path -match '\.(rs|toml|ps1|psm1|psd1|cs)$' -or $path -match '^tools/policy/' -or $path -match '^ops/hooks/')
        if (-not $lf -and -not $crlf) { continue }
        $full = Join-Path $script:TreeRoot $path
        if ((Get-Item -LiteralPath $full).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            $errors += "source must not be a filesystem link: $path"
            continue
        }
        $bytes = [IO.File]::ReadAllBytes($full)
        if ($crlf) {
            for ($i = 0; $i -lt $bytes.Length; $i++) {
                if ($bytes[$i] -eq 10 -and ($i -eq 0 -or $bytes[$i - 1] -ne 13)) { $errors += "CRLF required in cmd.exe scripts; LF without CR found: $path"; break }
                if ($bytes[$i] -eq 13 -and ($i + 1 -ge $bytes.Length -or $bytes[$i + 1] -ne 10)) { $errors += "CRLF required in cmd.exe scripts; CR without LF found: $path"; break }
            }
            if (@($bytes | Where-Object { $_ -gt 127 }).Count -gt 0) { $errors += "cmd.exe scripts must be ASCII: $path" }
            continue
        }
        if ($bytes -contains [byte]13) { $errors += "LF required; CR byte found: $path" }
        if ($path -match '\.(ps1|psm1|psd1|cs)$' -and @($bytes | Where-Object { $_ -gt 127 }).Count -gt 0) {
            $errors += "PowerShell 5.1 sources (and C# loaded by them) must be ASCII: $path"
        }
    }
    if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) source format problem(s) (listed above)" }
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

    $spawn = @(Expand-Names $Policy '@spawn')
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
# layout. The notices folder of the app folder holds the licenses and notices the policy entry
# appFolder.notices names, each at its path in the tree (Get-AppNotices): each script's notice
# list holds exactly those files; every file that product source reads at compile time is a
# third-party file with its notices or a file of the repository's own places; every crate's
# NOTICE.md is among them. The layers stage runs it in every mode when the policy has an
# appFolder entry. tools\test-gate.ps1 defines these functions (and Resolve-RepoPath and
# Get-CompileReads) from their text here (they take every input as an argument and use nothing
# else of this script), checks them on fixtures and uses the layout for its runs of the two
# scripts with stand-ins.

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
    # place's name), PackIds (the product packs hbs-driver-std.exe reads below it), Swept (the
    # executable names product source forms with with_file_name, from the .rs files of $Files
    # under crates\*\src\) and Problems.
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
    $table = Find-SourceName $Root 'crates/hbs_files/src/product.rs' '(?s)pub const PRODUCT_PACK_TABLE: &\[ExpectedPack\] = &\[(?<name>.*?)\];' 'the product pack table (hbs_files::PRODUCT_PACK_TABLE)' $problems
    $ids = @()
    if ($null -ne $table) { $ids = @([regex]::Matches($table, 'id: "(?<id>[^"]+)"') | ForEach-Object { $_.Groups['id'].Value }) }
    if ($ids.Count -eq 0) { $problems.Add('no product pack id read from hbs_files::PRODUCT_PACK_TABLE') }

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
    return [pscustomobject]@{ Entries = $entries.ToArray(); Bins = $bins; Packs = $packs; PackIds = $ids; Swept = $swept.ToArray(); Problems = $problems }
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
    # whose files are the repository's own). Places and files take '*' inside a name and a
    # trailing '/' for a folder (Test-NoticePlace). Each problem is added to $Problems.
    $result = [pscustomobject]@{ Folder = $null; Files = [string[]]@(); Reads = 0; Assets = [string[]]@(); Own = 0 }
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

    # The notices: each is in the tree, and every crate's NOTICE.md is one of them.
    $noticeSet = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($path in @($lists['repository']) + @($lists['sources'])) { [void]$noticeSet.Add($path) }
    foreach ($asset in $assets) { foreach ($path in $asset.Notices) { [void]$noticeSet.Add($path) } }
    $fileSet = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($file in @($Files)) { [void]$fileSet.Add($file) }
    foreach ($path in $noticeSet) {
        if (-not $fileSet.Contains($path)) { $Problems.Add("$path, a notice of the app folder (policy appFolder.notices), is not in the tree") }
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
    # folder at their paths, written with '/'); $null for a script that is not there or not read.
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
        if ($blocks.Count -ne 1) { $Problems.Add("$Ps1 lists its executables (`$executables = @( ... )) $($blocks.Count) time(s) in the form the gate reads, not once") }
        if ($lists.Count -ne 1) { $Problems.Add("$Ps1 lists its folders (`$folders = @( ... )) $($lists.Count) time(s) in the form the gate reads, not once") }
        if ($noticeFolders.Count -ne 1) { $Problems.Add("$Ps1 names its notices folder (`$noticeFolder = '...') $($noticeFolders.Count) time(s) in the form the gate reads, not once") }
        if ($noticeBlocks.Count -ne 1) { $Problems.Add("$Ps1 lists its notices (`$notices = @( ... )) $($noticeBlocks.Count) time(s) in the form the gate reads, not once") }
        if ($blocks.Count -eq 1 -and $lists.Count -eq 1 -and $noticeFolders.Count -eq 1 -and $noticeBlocks.Count -eq 1) {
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
            $result.Ps1 = [pscustomobject]@{ Executables = $executables; Folders = $folders; NoticeFolder = $noticeFolders[0].Groups['f'].Value; Notices = [string[]]$notices }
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
        # The notices: their folder, and their paths with '\' (the gate compares them with '/').
        foreach ($key in @('_hbs_notice_folder', '_hbs_notices')) {
            $found = [regex]::Matches($text, '(?m)^set "' + $key + '=(?<v>[^"\r\n]*)"\r?$')
            if ($found.Count -ne 1) { $Problems.Add("$Cmd sets $key $($found.Count) time(s) in the form the gate reads (set `"$key=...`"), not once"); continue }
            $values[$key] = @($found[0].Groups['v'].Value.Split([char[]]@(' ', "`t"), [StringSplitOptions]::RemoveEmptyEntries))
        }
        if ($values.Count -eq 5) {
            $binList = @($values['_hbs_bins']); $packageList = @($values['_hbs_packages'])
            $folderList = @($values['_hbs_notice_folder'])
            $notices = @()
            foreach ($name in @($values['_hbs_notices'])) {
                if ($name.IndexOf([char]'/') -ge 0) { $Problems.Add("$Cmd names the notice $name with '/'; its paths are written with '\'") }
                $notices += $name.Replace('\', '/')
            }
            if ($binList.Count -ne $packageList.Count) { $Problems.Add("$Cmd names $($binList.Count) bin(s) in _hbs_bins and $($packageList.Count) package(s) in _hbs_packages, which pair by position") }
            elseif ($folderList.Count -ne 1) { $Problems.Add("$Cmd names $($folderList.Count) folder(s) in _hbs_notice_folder, not one") }
            else {
                $executables = @(for ($k = 0; $k -lt $binList.Count; $k++) { [pscustomobject]@{ Package = [string]$packageList[$k]; Bin = [string]$binList[$k] } })
                $result.Cmd = [pscustomobject]@{ Executables = $executables; Folders = @($values['_hbs_folders']); NoticeFolder = [string]$folderList[0]; Notices = [string[]]$notices }
            }
        }
    }
    return $result
}

function Test-AppFolder([string]$Root, $Packages, [string[]]$Files, [string]$Ps1, [string]$Cmd, $Notices) {
    # Problems (each a sentence), Layout (Get-AppLayout), Notices (Get-AppNotices, from the
    # policy entry appFolder.notices $Notices) and Scripts (Read-AppScripts).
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
    }
    return [pscustomobject]@{ Problems = $problems.ToArray(); Layout = $layout; Notices = $noticed; Scripts = $scripts }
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

function Invoke-GateClippy([string]$Label, [string[]]$Arguments, [string]$ProductionLevel, $MemberNames, $DepInfo, $Warnings) {
    # Runs one clippy pass with JSON messages: prints every rendered diagnostic, collects the
    # dep-info files of workspace artifacts and the warnings that -D warnings leaves (clippy
    # configuration problems such as a path that does not resolve).
    $lints = @('-D', 'warnings')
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
        } elseif ($message.reason -eq 'compiler-artifact' -and $null -ne $name) {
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
                    $errors += "$($entry.Package) compiles $shown, which is not among the files the scans cover (outside the repository, ignored by git, or under target/)"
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

# ---- build without fixtures (full mode) -----------------------------------------------------

function Invoke-DefaultFeatureBuild($Model) {
    # After the all-features build: the executables once more with default features, which must
    # leave the fixtures feature off (S1-C plan OD-24). Product code that builds only with fixture
    # code fails here. What was built is taken from cargo's own report (--message-format=json):
    # every bin target of the workspace must be among the artifacts (cargo skips, with exit 0, a
    # bin whose required-features are off), and no workspace artifact may be built with a
    # feature named fixtures. Runs second, so the time shown is what this build adds. The line
    # before the build states only how it is asked for; whether fixtures stayed off is known
    # only from that report, so it is printed after the build.
    $names = New-OrdinalTable
    $expected = @()
    foreach ($member in $Model.Members) {
        $names[[string]$member.Package.id] = $member.Name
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
    $lines = @(Invoke-HbsCargo -Arguments @('build', '--workspace', '--bins', '--locked', '--message-format=json') `
        -LockDir $script:LockDir -Worktree $script:TreeRoot -Capture -AllowFailure)
    $code = $script:HbsCargoExitCode
    $built = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $crates = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $problems = @()
    foreach ($line in $lines) {
        if (-not $line.StartsWith('{', $script:Ordinal)) { if ($line.Trim().Length -gt 0) { Write-Host $line }; continue }
        $message = $line | ConvertFrom-Json
        if ($message.reason -eq 'compiler-message') {
            $rendered = [string]$message.message.rendered
            if ($rendered) { Write-Host $rendered.TrimEnd() }
            continue
        }
        if ($message.reason -ne 'compiler-artifact' -or -not $names.ContainsKey([string]$message.package_id)) { continue }
        $crate = $names[[string]$message.package_id]
        [void]$crates.Add($crate)
        $kinds = @($message.target.kind | ForEach-Object { [string]$_ })
        if (Test-In 'bin' $kinds) { [void]$built.Add($crate + '|' + [string]$message.target.name) }
        if (Test-In 'fixtures' @($message.features)) {
            $problems += "$crate ($($kinds -join ', ') target $($message.target.name)) was built with the features [$(@($message.features) -join ', ')]; fixtures must stay off without --all-features"
        }
    }
    if ($code -ne 0) {
        throw ("cargo build --workspace --bins --locked (default features, no --all-features) failed (exit $code): " +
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

# ---- main -----------------------------------------------------------------------------------

$pushed = $false
$previousConsoleEncoding = [Console]::OutputEncoding
try {
    # Git -z paths and cargo JSON use UTF-8, including Korean paths.
    [Console]::OutputEncoding = $script:Utf8
    Start-Stage 'inputs'
    if ($Mode -cne 'core' -and $Mode -cne 'full') { throw "Supply -Mode core (with -Scope <scope.txt>) or -Mode full; got '$Mode'." }
    if ($Mode -eq 'core' -and [string]::IsNullOrWhiteSpace($Scope)) { throw 'Core mode needs -Scope <scope.txt>; the gate never guesses what a package may change.' }
    if ($Mode -eq 'full' -and -not [string]::IsNullOrWhiteSpace($Scope)) { throw 'Full mode takes no -Scope; it checks the whole workspace and no path scope.' }
    if ($StageEnd -and $Mode -ne 'full') { throw '-StageEnd is only valid with -Mode full.' }
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'git is not on PATH.' }
    $script:TreeRoot = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $Tree).ProviderPath).TrimEnd('\', '/')
    Push-Location -LiteralPath $script:TreeRoot
    $pushed = $true
    $top = Read-Git @('rev-parse', '--show-toplevel')
    if (-not [string]::Equals([IO.Path]::GetFullPath($top).TrimEnd('\', '/'), $script:TreeRoot, $script:OrdinalIgnoreCase)) { throw "-Tree must be the top-level folder of a git working tree; got $script:TreeRoot (top level: $top)." }
    $script:LockDir = Get-HbsTokenDir $script:PolicyRepo
    Add-Type -Path (Join-Path $script:ToolsRoot 'lib\RustScan.cs')
    $policy = Read-Json (Join-Path $script:ToolsRoot 'policy\layers.json')
    # Read here, not in scans: every stage's failure details hide banned terms in file names.
    $script:NamesPolicy = Read-Json (Join-Path $script:ToolsRoot 'policy\names.json')
    $script:NameMatchers = @(Get-NameMatchers $script:NamesPolicy.terms)
    $scopeInfo = $null
    $changed = @()
    if ($Mode -eq 'core') {
        $scopePath = (Resolve-Path -LiteralPath $Scope).ProviderPath
        $scopeInfo = Read-ScopeFile $scopePath
        if (-not (Test-GitSucceeds @('cat-file', '-e', ($scopeInfo.Base + '^{commit}')))) { throw "Scope base $($scopeInfo.Base) is not a commit in this repository." }
        if (-not (Test-GitSucceeds @('merge-base', '--is-ancestor', $scopeInfo.Base, 'HEAD'))) { throw "Scope base $($scopeInfo.Base) is not an ancestor of HEAD." }
        $changed = @(Get-UniquePaths @(
            Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', $scopeInfo.Base, 'HEAD', '--')
            Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', '--cached', '--')
            Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', '--')
            Get-GitPaths @('ls-files', '--others', '--exclude-standard', '-z')
        ))
        Write-Host "[gate] mode=core tree=$script:TreeRoot scope=$scopePath base=$($scopeInfo.Base); $(@($changed).Count) changed path(s)"
    } else {
        Write-Host "[gate] mode=full$(if ($StageEnd) { ' stage-end' }) tree=$script:TreeRoot"
    }
    Write-Host "[gate] policy from $script:ToolsRoot; build slots in $script:LockDir"

    Start-Stage 'toolchain'
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'cargo is not on PATH; run .\ops\env.ps1 in this shell first. No build started.' }
    foreach ($variable in @('CARGO_TARGET_DIR', 'RUSTUP_TOOLCHAIN', 'CLIPPY_CONF_DIR')) {
        if ([Environment]::GetEnvironmentVariable($variable)) { throw "$variable is set; unset it (tools\README.md). No build started." }
    }
    Write-Host '> rustc -vV'
    $info = (@(& rustc -vV) -join "`n")
    if ($LASTEXITCODE -ne 0) { throw "rustc -vV failed (exit $LASTEXITCODE). No build started." }
    $release = [regex]::Match($info, '(?m)^release: (.+)$').Groups[1].Value
    $hostTriple = [regex]::Match($info, '(?m)^host: (.+)$').Groups[1].Value
    if ($release -ne '1.98.1' -or $hostTriple -ne 'x86_64-pc-windows-msvc') {
        throw "Wrong toolchain: release=$release, host=$hostTriple; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started."
    }
    Write-Host "[gate] Rust $release / $hostTriple"

    if ($Mode -eq 'core') {
        Start-Stage 'paths'
        $errors = @()
        foreach ($path in $changed) {
            $protected = Test-Protected $path
            if ($protected) {
                if (-not (Test-In $path $scopeInfo.Protected)) {
                    $hint = ''
                    if (Test-Glob $path $scopeInfo.Paths $false) { $hint = ' (a path glob matches it, but globs never cover protected paths)' }
                    $errors += "protected path not authorized: $path needs an exact 'protected $path' entry$hint"
                }
            } elseif (-not (Test-Glob $path $scopeInfo.Paths $false)) {
                $errors += "outside scope: $path"
            }
        }
        if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) changed path(s) not authorized by the scope (listed above)" }
        Write-Host "[gate] Paths: $(@($changed).Count) changed path(s) authorized (committed since base, index, working tree, untracked)"
    }

    Start-Stage 'format'
    $files = @(Get-TreeFiles)
    Test-SourceFormat $files
    [void](Invoke-GateCargo @('fmt', '--all', '--', '--check'))

    Start-Stage 'links'
    if ($Mode -eq 'full') { $links = Test-MarkdownLinks -Root $script:TreeRoot -Files $files -All }
    else { $links = Test-MarkdownLinks -Root $script:TreeRoot -Files $files -Changed $changed }
    $which = "every one of $($links.Documents) Markdown file(s)"
    if ($Mode -eq 'core') { $which = "$($links.Checked) of $($links.Documents) Markdown file(s): every link of the $($links.Changed) changed, and the links to a changed path in $($links.Linking) other(s)" }
    $linkLine = "[gate] Links: $which; $($links.Links) relative link(s) checked, $($links.Anchors) with an anchor; $($links.External) external link(s) not followed (no network)"
    if ($links.Errors.Count -gt 0) {
        Write-Host $linkLine
        Stop-Gate @($links.Errors | ForEach-Object { "links: $_" }) "$($links.Errors.Count) broken link(s) in $($links.Broken) Markdown file(s) (listed above)"
    }
    Write-Host $linkLine

    Start-Stage 'layers'
    $metadataText = (Invoke-GateCargo @('metadata', '--format-version', '1', '--all-features', '--locked') -Capture) -join "`n"
    $metadata = $metadataText | ConvertFrom-Json
    $model = Get-WorkspaceModel $metadata
    $memberNames = @($model.Members | ForEach-Object { $_.Name })
    $errors = @()
    if ($Mode -eq 'core') {
        foreach ($crate in $scopeInfo.Crates) {
            if ($memberNames -cnotcontains $crate) { $errors += "scope: crate entry '$crate' is not a workspace member" }
        }
    }
    $layerResult = Test-Layers $metadata $policy $model
    $errors += $layerResult.Errors
    $errors += @(Test-FixtureFeatures $model)
    $errors += @(Test-ClippyConfig $policy $model $files)
    $apiResult = Test-Api $policy $model $files
    $errors += $apiResult.Errors
    # The app folder (policy entry appFolder): the layout of the two scripts is the one the code forms.
    $appLine = '[gate] App folder: not checked (no appFolder entry in the policy)'
    $appEntry = $policy.PSObject.Properties['appFolder']
    if ($null -ne $appEntry) {
        $appSpec = $appEntry.Value
        if (-not $appSpec.PSObject.Properties['ps1'] -or -not $appSpec.PSObject.Properties['cmd'] -or -not [string]$appSpec.ps1 -or -not [string]$appSpec.cmd) {
            $errors += 'app folder: the policy entry appFolder must name the two scripts (ps1, cmd)'
        } else {
            $noticeSpec = $null
            if ($appSpec.PSObject.Properties['notices']) { $noticeSpec = $appSpec.notices }
            $app = Test-AppFolder $script:TreeRoot @($model.Members | ForEach-Object { $_.Package }) $files ([string]$appSpec.ps1) ([string]$appSpec.cmd) $noticeSpec
            $errors += @($app.Problems | ForEach-Object { "app folder: $_" })
            $shown = @($app.Layout.Entries | ForEach-Object { if ($_.Kind -eq 'folder') { $_.Name + '\' } else { $_.Name } })
            $notices = $app.Notices
            $appLine = "[gate] App folder: $($appSpec.ps1) and $($appSpec.cmd) lay out [$($shown -join ', ')] as the code forms them, and $($notices.Folder)\ with the $(@($notices.Files).Count) license and notice file(s) of the policy entry appFolder.notices; product packs [$(@($app.Layout.PackIds) -join ', ')]; $($app.Layout.Swept.Count) executable name(s) formed with with_file_name under crates/*/src/, each in the layout; $($notices.Reads) compile-time read(s) under crates/*/src/: $($notices.Own) of files in the repository's own places, the others of $(@($notices.Assets).Count) third-party file(s), each with its notices"
        }
    }
    if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) layer violation(s) (listed above)" }
    Write-Host "[gate] Layers: $($layerResult.Checked) workspace crate(s) checked against the policy; API rules applied to $($apiResult.Crates) crate(s); fixture paths checked in $($apiResult.FixtureFiles) file(s) outside tests/ and src/fixtures/"
    Write-Host $appLine
    Show-CompileReads $model

    Start-Stage 'scans'
    Test-Scans $files ([bool]$StageEnd) $model

    Start-Stage 'dependencies'
    Test-DependencyPolicy $metadata $model

    # Crates to lint and test.
    if ($Mode -eq 'full') {
        $selection = @('--workspace')
        Write-Host '[gate] Selection: whole workspace'
    } else {
        $owners = @()
        $pathOwner = New-OrdinalTable
        foreach ($path in $changed) {
            $owner = Get-SelectionOwner $model $path
            $pathOwner[$path] = $owner
            if ($owner) { $owners += $owner }
        }
        $owners = @(Select-Distinct $owners)
        # Readers: crates whose source reads a changed file at compile time, unless the file is
        # their own (then they own a changed file). Without letter case, as Windows opens files.
        $readers = New-OrdinalTable
        foreach ($member in $model.Members) {
            $hits = @()
            foreach ($read in @($script:CompileReads[$member.Name])) {
                if ($null -eq $read.Target) { continue }
                foreach ($path in $changed) {
                    if ([string]::Equals($read.Target, $path, $script:OrdinalIgnoreCase) -and
                        -not [string]::Equals($pathOwner[$path], $member.Name, $script:Ordinal)) { $hits += $path }
                }
            }
            if ($hits.Count -gt 0) { $readers[$member.Name] = @(Get-UniquePaths $hits) }
        }
        $readerNames = @(Get-UniquePaths @($readers.Keys))
        # Unresolved readers: a crate with a read whose file the scan cannot name may read any
        # changed file except a .rs file outside its own directory (the compiled-sources check
        # refuses those), so it is selected when a changed file is not a .rs file.
        $unresolved = @(Get-UniquePaths @($model.Members | Where-Object { Test-Unresolved $_.Name } | ForEach-Object { [string]$_.Name }))
        $notRust = @($changed | Where-Object { -not (Test-RustFile $_) })
        $unresolvedSelected = @()
        if ($notRust.Count -gt 0) { $unresolvedSelected = $unresolved }
        $selected = @(Select-Distinct (@($owners) + @($scopeInfo.Crates) + $readerNames + $unresolvedSelected))
        $workspaceWide = @($changed | Where-Object { Test-WorkspaceWide $_ })
        $readerText = @(foreach ($name in $readerNames) { "$name ($(@($readers[$name]) -join ', '))" }) -join ', '
        Write-Host (Hide-BannedTerms ("[gate] Selection: owners of changed files [$($owners -join ', ')]; crate entries [$($scopeInfo.Crates -join ', ')]; " +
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
        Invoke-GateClippy 'non-test targets, unwrap family forbidden' ($selection + $nonTest) '-F' $memberById $depInfo $warnings
        Invoke-GateClippy 'all targets' ($selection + @('--all-targets')) '-D' $memberById $depInfo $warnings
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
        if ($Mode -eq 'full') {
            [void](Invoke-GateCargo @('build', '--workspace', '--bins', '--all-features', '--locked'))
            Invoke-DefaultFeatureBuild $model
        } else {
            $bins = @()
            foreach ($crate in $selected) {
                $entry = $policy.testBins.map.PSObject.Properties[$crate]
                if ($null -ne $entry) { $bins += @($entry.Value) }
            }
            $bins = @(Select-Distinct ([string[]]$bins))
            if ($bins.Count -gt 0) {
                # Bins and examples: a test may run another package's example (hbs_view_bench runs
                # the example approval_session of hbs_cli as its engine).
                $binArgs = @('build')
                foreach ($bin in $bins) { $binArgs += @('-p', $bin) }
                [void](Invoke-GateCargo ($binArgs + @('--bins', '--examples', '--all-features', '--locked')))
            }
        }
        [void](Invoke-GateCargo (@('test') + $selection + @('--all-features', '--locked')))
    }

    Write-Host "[gate] PASS ($Mode$(if ($StageEnd) { ', stage-end' }): $($script:StagesRun -join ', '))"
    exit 0
} catch {
    $reason = Hide-BannedTerms ($_.Exception.Message -replace '\s*[\r\n]+\s*', ' ')
    Write-Host "[gate] FAIL [$script:Stage]: $reason"
    exit 1
} finally {
    if ($pushed) { Pop-Location }
    [Console]::OutputEncoding = $previousConsoleEncoding
}

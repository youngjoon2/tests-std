# hbstudio gate. Run .\ops\env.ps1 in the calling shell first.
#
#   Package (core):   powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope <scope.txt> [-Tree <path>]
#   Workspace (full): powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full [-StageEnd] [-Tree <path>]
#
# The last line printed is "[gate] PASS (...)" or "[gate] FAIL [<stage>]: <reason>"; the exit code
# is 0 or 1 accordingly. Stages run cheapest first:
#   inputs, toolchain, paths (core only), format, layers, scans, dependencies, clippy, tests.
# Core mode lints and tests only the workspace crates that own changed files plus the scope's
# "crate" entries; layers and scans always cover the whole tree. legacy\ is outside every stage
# except paths, and no workspace crate may compile a file from it or depend on a package there
# (layers: path packages and #[path]/include! targets; clippy: the compiler's dep-info). Clippy
# runs twice: non-test targets with every relied-on lint forbidden (-F), then all targets with
# the unwrap family denied (tests may allow it) and the disallowed-* lints still forbidden.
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

# Protected set (fixed by the lead). Matched case-insensitively.
$script:ProtectedPatterns = @('**/Cargo.toml', 'Cargo.lock', 'deny.toml', 'rust-toolchain.toml',
    'rustfmt.toml', '**/clippy.toml', '.cargo/**', 'tools/**', 'ops/**', 'AGENTS.md', 'CLAUDE.md',
    '.gitattributes', 'docs/process/**', 'docs/design/**', 'docs/adr/**')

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

$script:GlobCache = @{}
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
    $seen = @{}
    $lineNo = 0
    foreach ($raw in ($text -split "`n")) {
        $lineNo++
        $line = $raw.TrimEnd("`r")
        $hash = $line.IndexOf('#')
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
        switch -CaseSensitive ($keyword) {
            'base' {
                if ($value -notmatch '^[0-9a-f]{40}$') { $errors += "${where}: base must be a full 40-digit lowercase commit id, got '$value'"; break }
                if ($null -ne $result.Base) { $errors += "${where}: more than one base entry"; break }
                $result.Base = $value
            }
            'path' {
                $problem = Test-ScopeGlob $value
                if ($problem) { $errors += "${where}: path '$value': $problem"; break }
                if ($value.EndsWith('/')) { $value += '**' }
                $result.Paths += $value
            }
            'protected' {
                if ($value.IndexOfAny([char[]]@('*', '?')) -ge 0) { $errors += "${where}: protected '$value' must be an exact path, not a glob"; break }
                $problem = Test-ScopeGlob $value
                if ($problem) { $errors += "${where}: protected '$value': $problem"; break }
                if ($value.EndsWith('/')) { $errors += "${where}: protected '$value' must name a file"; break }
                if (-not (Test-Protected $value)) { $errors += "${where}: '$value' is not in the protected set; use a 'path' entry"; break }
                $result.Protected += $value
            }
            'crate' {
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
    if ($Value.StartsWith('/')) { return 'must be repository-relative (no leading slash)' }
    if ($Value -match ':') { return 'must be repository-relative (no drive or colon)' }
    if ($Value -match '[\x00-\x20\[\]\{\}]') { return 'contains whitespace, brackets or braces' }
    if ($Value.Contains('//')) { return 'contains an empty segment' }
    if ($Value.Contains('***')) { return "contains '***'" }
    $segments = $Value.TrimEnd('/') -split '/'
    if ($segments -contains '..' -or $segments -contains '.') { return "contains a '.' or '..' segment" }
    return $null
}

# ---- tree files -----------------------------------------------------------------------------

function Get-TreeFiles {
    # Tracked and untracked non-ignored files that exist on disk, outside legacy/.
    $paths = @(Get-UniquePaths @(Get-GitPaths @('ls-files', '-z', '--cached', '--others', '--exclude-standard')))
    return @($paths | Where-Object {
        -not $_.StartsWith('legacy/') -and (Test-Path -LiteralPath (Join-Path $script:TreeRoot $_) -PathType Leaf)
    })
}

# Text files the scans read: UTF-8, or any of the encodings below with its byte order mark.
$script:TextLimit = 8MB
$script:SniffBytes = 8000
$script:Boms = @(
    [pscustomobject]@{ Name = 'UTF-32 LE'; Bytes = [byte[]](0xFF, 0xFE, 0x00, 0x00); Encoding = (New-Object Text.UTF32Encoding($false, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-32 BE'; Bytes = [byte[]](0x00, 0x00, 0xFE, 0xFF); Encoding = (New-Object Text.UTF32Encoding($true, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-8'; Bytes = [byte[]](0xEF, 0xBB, 0xBF); Encoding = (New-Object Text.UTF8Encoding($false, $true)) }
    [pscustomobject]@{ Name = 'UTF-16 LE'; Bytes = [byte[]](0xFF, 0xFE); Encoding = (New-Object Text.UnicodeEncoding($false, $false, $true)) }
    [pscustomobject]@{ Name = 'UTF-16 BE'; Bytes = [byte[]](0xFE, 0xFF); Encoding = (New-Object Text.UnicodeEncoding($true, $false, $true)) }
)
$script:StrictUtf8 = New-Object Text.UTF8Encoding($false, $true)
# Code units that text does not contain: C0 controls except tab, line feed, form feed and
# carriage return; DEL and the C1 controls; replacement characters and noncharacters.
$script:NotText = New-Object Text.RegularExpressions.Regex('[\x00-\x08\x0B\x0E-\x1F\x7F-\x9F\uFFFD\uFFFE\uFFFF]')

function Get-Bom([byte[]]$Bytes) {
    foreach ($bom in $script:Boms) {
        if ($Bytes.Length -lt $bom.Bytes.Length) { continue }
        $same = $true
        for ($i = 0; $i -lt $bom.Bytes.Length; $i++) { if ($Bytes[$i] -ne $bom.Bytes[$i]) { $same = $false; break } }
        if ($same) { return $bom }
    }
    return $null
}

function Test-Utf16Text([byte[]]$Head) {
    # A head with NUL bytes and no byte order mark: 'UTF-16 LE' or 'UTF-16 BE' when it reads as
    # text in that byte order, else $null (binary: fonts, images and archives hold NUL code units,
    # control code units or broken surrogates in their first bytes).
    $even = $Head.Length - ($Head.Length % 2)
    if ($even -lt 2) { return $null }
    foreach ($bigEndian in @($false, $true)) {
        $text = (New-Object Text.UnicodeEncoding($bigEndian, $false, $false)).GetString($Head, 0, $even)
        # The head may end inside a surrogate pair.
        if ($text.EndsWith([string][char]0xFFFD)) { $text = $text.Substring(0, $text.Length - 1) }
        if ($text.Length -gt 0 -and -not $script:NotText.IsMatch($text)) {
            if ($bigEndian) { return 'UTF-16 BE' }
            return 'UTF-16 LE'
        }
    }
    return $null
}

function Read-TextFile([string]$RelativePath) {
    # Kind 'text' (Text = the decoded content), 'binary' (NUL bytes in the first 8000 bytes and no
    # reading as text), or 'unreadable' (it looks like text but the scans cannot read it; Reason).
    $full = Join-Path $script:TreeRoot $RelativePath
    $length = (Get-Item -LiteralPath $full).Length
    if ($length -gt $script:TextLimit) {
        $head = New-Object byte[] ([Math]::Min($length, $script:SniffBytes))
        $stream = [IO.File]::OpenRead($full)
        try { $read = $stream.Read($head, 0, $head.Length) } finally { $stream.Dispose() }
        if ($read -lt $head.Length) { [Array]::Resize([ref]$head, $read) }
        $bytes = $null
    } else {
        $bytes = [IO.File]::ReadAllBytes($full)
        $head = $bytes
        if ($bytes.Length -gt $script:SniffBytes) {
            $head = New-Object byte[] $script:SniffBytes
            [Array]::Copy($bytes, $head, $script:SniffBytes)
        }
    }
    $bom = Get-Bom $head
    $nul = [Array]::IndexOf($head, [byte]0) -ge 0
    $looksText = ($null -ne $bom) -or (-not $nul) -or ($null -ne (Test-Utf16Text $head))
    if (-not $looksText) { return [pscustomobject]@{ Kind = 'binary'; Text = $null; Reason = '' } }
    if ($null -eq $bytes) {
        return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = "text over $($script:TextLimit / 1MB) MB, the most the scans read" }
    }
    if ($null -ne $bom) {
        $skip = $bom.Bytes.Length
        try {
            return [pscustomobject]@{ Kind = 'text'; Text = $bom.Encoding.GetString($bytes, $skip, $bytes.Length - $skip); Reason = '' }
        } catch [Text.DecoderFallbackException] {
            return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = "starts with a $($bom.Name) byte order mark but is not valid $($bom.Name)" }
        }
    }
    if ($nul) {
        return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = "reads as $(Test-Utf16Text $head) text but has no byte order mark" }
    }
    try {
        return [pscustomobject]@{ Kind = 'text'; Text = $script:StrictUtf8.GetString($bytes); Reason = '' }
    } catch [Text.DecoderFallbackException] {
        return [pscustomobject]@{ Kind = 'unreadable'; Text = $null; Reason = 'not valid UTF-8 and no byte order mark' }
    }
}

function Get-LineNumber([string]$Text, [int]$Index) {
    $line = 1
    $at = $Text.IndexOf("`n")
    while ($at -ge 0 -and $at -lt $Index) { $line++; $at = $Text.IndexOf("`n", $at + 1) }
    return $line
}

# ---- format ---------------------------------------------------------------------------------

function Test-SourceFormat([string[]]$Files) {
    $errors = @()
    foreach ($path in $Files) {
        $lf = $path -match '\.(rs|toml|ps1|psm1|psd1|cs)$' -or $path -match '^tools/policy/' -or $path -match '^ops/hooks/'
        if (-not $lf) { continue }
        $full = Join-Path $script:TreeRoot $path
        if ((Get-Item -LiteralPath $full).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            $errors += "source must not be a filesystem link: $path"
            continue
        }
        $bytes = [IO.File]::ReadAllBytes($full)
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
        if ($name.StartsWith('@')) {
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
    $packages = @{}
    foreach ($package in $Metadata.packages) { $packages[$package.id] = $package }
    $members = @()
    $byDir = @{}
    foreach ($id in $Metadata.workspace_members) {
        $package = $packages[$id]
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
    return [pscustomobject]@{ Members = $members; ByDir = $byDir }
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

    # Path packages outside the workspace (legacy\ crates, vendored copies, anything beside the
    # tree): clippy does not lint them and the scans do not read them, so no crate may use one.
    # A [patch] entry with a path shows up here too. External crates come from a registry or git.
    $prefix = $script:TreeRoot + [IO.Path]::DirectorySeparatorChar
    foreach ($package in $Metadata.packages) {
        if ($Metadata.workspace_members -ccontains $package.id) { continue }
        if ($package.PSObject.Properties['source'] -and $package.source) { continue }
        $dir = [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($package.manifest_path))
        $shown = $dir
        if ($dir.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase)) { $shown = $dir.Substring($prefix.Length).Replace('\', '/') }
        $users = @(foreach ($member in $Model.Members) {
            foreach ($decl in $member.Package.dependencies) {
                if ($decl.PSObject.Properties['path'] -and $decl.path -and
                    [IO.Path]::GetFullPath($decl.path).TrimEnd('\', '/') -ieq $dir) { $member.Name }
            }
        }) | Select-Object -Unique
        $where = ''
        if ($shown -match '^legacy(/|$)') { $where = ' under legacy/ (outside the workspace and every scan)' }
        $usedBy = 'a [patch] or another package'
        if (@($users).Count -gt 0) { $usedBy = (@($users) -join ', ') }
        $errors += "path package $($package.name) ($shown)$where is not a workspace member; used by $usedBy. Only workspace members may be path dependencies: the gate neither lints nor scans other local packages"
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
            if (($outside -join "`n").TrimEnd() -cne $expectedText) {
                $errors += 'tools/policy/clippy-pure.toml outside its pure-ban block must equal the root clippy.toml outside its spawn-ban block'
            }
            foreach ($entry in $spawnEntries) {
                if ($block -cnotcontains $entry) { $errors += "tools/policy/clippy-pure.toml: the pure-ban block lacks the spawn-ban entry $($entry.Trim())" }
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
        } elseif ($null -ne $pureText -and ([IO.File]::ReadAllText($full)).TrimEnd() -cne $pureText) {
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
        } elseif (([IO.File]::ReadAllText($full)).TrimEnd() -cne $expectedText) {
            $errors += "$relative must equal the root clippy.toml without the spawn-ban block (clippy reads only the nearest clippy.toml)"
        }
    }
    foreach ($path in $Files) {
        $leaf = ($path -split '/')[-1]
        if (($leaf -eq 'clippy.toml' -or $leaf -eq '.clippy.toml') -and $allowed -notcontains $path) {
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

function Test-Api($Policy, $Model, [string[]]$Files) {
    $errors = @()
    $rsFiles = @($Files | Where-Object { $_.EndsWith('.rs') })
    $dirs = @($Model.Members | Where-Object { $_.Rel } | ForEach-Object { $_.Rel + '/' })
    $checked = 0
    foreach ($member in $Model.Members) {
        $prefix = ''
        if ($member.Rel) { $prefix = $member.Rel + '/' }
        $nested = @($dirs | Where-Object { $_ -ne $prefix -and $_.StartsWith($prefix) })
        $own = @($rsFiles | Where-Object {
            $file = $_
            $file.StartsWith($prefix) -and -not (@($nested | Where-Object { $file.StartsWith($_) }).Count -gt 0) -and
                -not $file.Substring($prefix.Length).StartsWith('target/')
        })
        $set = New-Object 'Collections.Generic.HashSet[string]'
        foreach ($file in $own) { [void]$set.Add([IO.Path]::GetFullPath((Join-Path $script:TreeRoot $file)).ToLowerInvariant()) }
        $script:ScannedFiles[$member.Name] = $set
        if ($own.Count -eq 0) { continue }
        $texts = [string[]]@($own | ForEach-Object { [IO.File]::ReadAllText((Join-Path $script:TreeRoot $_)) })
        # Every crate: module files come from .rs files inside the crate (design 12 S0-2: legacy
        # is outside the workspace; the scans must see all code a crate compiles).
        foreach ($finding in [HbsGate.RustApi]::Sources([string[]]$own, $texts, $member.Rel)) { $errors += "$($member.Name): $($finding.ToString())" }
        foreach ($spec in $Policy.api) {
            $applies = @(Expand-Names $Policy $spec.appliesTo)
            $except = @(Expand-Names $Policy $spec.except)
            if (-not (Test-NameIn $member.Name $applies) -or (Test-NameIn $member.Name $except)) { continue }
            $findings = [HbsGate.RustApi]::Check([string[]]$own, $texts, (New-ApiRule $spec))
            foreach ($finding in $findings) { $errors += "$($member.Name): $($finding.ToString())" }
        }
        $checked++
    }
    return [pscustomobject]@{ Errors = $errors; Crates = $checked }
}

# ---- scans ----------------------------------------------------------------------------------

function Get-NameMatchers($NamesPolicy) {
    $matchers = @()
    foreach ($term in $NamesPolicy.terms) {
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

function Test-Scans([string[]]$Files, [bool]$ForbidStub) {
    $names = $script:NamesPolicy
    $exempt = @($names.exempt)
    $matchers = $script:NameMatchers
    $marker = [string]$names.stageStubMarker
    $wire = @(Get-Content -LiteralPath (Join-Path $script:ToolsRoot 'policy\wire-fields.txt') -Encoding UTF8 |
        ForEach-Object { ($_ -replace '#.*$', '').Trim() } | Where-Object { $_.Length -gt 0 })
    $privateRules = @(
        [pscustomobject]@{ Why = 'user-profile path (Users\<name>\)'; Regex = New-Object Text.RegularExpressions.Regex(
            '(?<![A-Za-z0-9_.-])Users(?:\\\\|\\|/)+(?!(?:Public|Default|All Users|Default User)(?:\\|/))[A-Za-z0-9_][^\\/\r\n"''<>|*?%$]*?(?:\\\\|\\|/)',
            [Text.RegularExpressions.RegexOptions]::IgnoreCase) }
        [pscustomobject]@{ Why = 'AppData path'; Regex = New-Object Text.RegularExpressions.Regex(
            '(?:\\\\|\\|/)AppData(?:\\\\|\\|/)', [Text.RegularExpressions.RegexOptions]::IgnoreCase) }
    )
    $nameErrors = @(); $wireErrors = @(); $privateErrors = @(); $stubHits = @(); $unreadable = @()
    $textCount = 0; $binaryCount = 0
    foreach ($path in $Files) {
        # Findings never print a banned term, also when it is part of the file's path.
        $shown = Hide-BannedTerms $path
        $exemptFile = $exempt -ccontains $path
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
        if ($path.EndsWith('.rs')) {
            if ($wire.Count -gt 0 -and -not $path.StartsWith('crates/hbs_wire/')) {
                foreach ($finding in [HbsGate.RustApi]::WireFields($shown, $text, [string[]]$wire)) { $wireErrors += $finding.ToString() }
            }
            $at = $text.IndexOf($marker, [StringComparison]::Ordinal)
            while ($at -ge 0) {
                $stubHits += "${shown}:$(Get-LineNumber $text $at): stage-stub marker $marker"
                $at = $text.IndexOf($marker, $at + $marker.Length, [StringComparison]::Ordinal)
            }
        }
    }
    Write-Host "[gate] Scans: $(@($Files).Count) files outside legacy/ ($textCount text, $binaryCount binary and not read, $($unreadable.Count) unreadable); $($matchers.Count) banned terms; $($wire.Count) wire field names; stage-stub marker $marker found $($stubHits.Count) time(s)"
    $errors = @()
    if ($unreadable.Count -gt 0) { $errors += @($unreadable | ForEach-Object { "text: $_" }) }
    if ($nameErrors.Count -gt 0) { $errors += @($nameErrors | ForEach-Object { "names: $_" }) }
    if ($wireErrors.Count -gt 0) { $errors += @($wireErrors | ForEach-Object { "wire: $_" }) }
    if ($privateErrors.Count -gt 0) { $errors += @($privateErrors | ForEach-Object { "private: $_" }) }
    if ($ForbidStub -and $stubHits.Count -gt 0) { $errors += @($stubHits | ForEach-Object { "stage-end: $_" }) }
    if ($errors.Count -gt 0) {
        $parts = @()
        if ($unreadable.Count) { $parts += "$($unreadable.Count) text file(s) the scans cannot read" }
        if ($nameErrors.Count) { $parts += "$($nameErrors.Count) banned name(s)" }
        if ($wireErrors.Count) { $parts += "$($wireErrors.Count) wire field(s) outside hbs_wire" }
        if ($privateErrors.Count) { $parts += "$($privateErrors.Count) private path(s)" }
        if ($ForbidStub -and $stubHits.Count) { $parts += "$($stubHits.Count) stage-stub marker(s) at stage end" }
        Stop-Gate $errors (($parts -join ', ') + ' (listed above)')
    }
}

# ---- dependencies ---------------------------------------------------------------------------

function Test-DependencyPolicy($Metadata) {
    # cargo-deny 0.20.2's private.ignore tests publication restrictions without testing
    # workspace membership. Clear publication restrictions only for non-workspace package
    # IDs, in an in-memory copy of the metadata; manifests and lock stay untouched.
    foreach ($name in @('deny.exceptions.toml', '.deny.exceptions.toml', '.cargo/deny.exceptions.toml')) {
        if (Test-Path -LiteralPath (Join-Path $script:TreeRoot $name)) { throw "Unapproved cargo-deny license exception file: $name" }
    }
    $externalCount = 0
    foreach ($package in $Metadata.packages) {
        if ($Metadata.workspace_members -cnotcontains $package.id) {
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
        if (-not $line.StartsWith('{')) { if ($line.Trim().Length -gt 0) { Write-Host $line }; continue }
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
                if (-not ([string]$file).EndsWith('.rmeta')) { continue }
                $stem = [IO.Path]::GetFileNameWithoutExtension([string]$file) -replace '^lib', ''
                $DepInfo.Add([pscustomobject]@{ Package = $name; File = (Join-Path ([IO.Path]::GetDirectoryName([string]$file)) ($stem + '.d')) })
            }
        }
    }
    if ($code -ne 0) { throw "cargo clippy ($Label) failed (exit $code)" }
}

function Test-CompiledSources($DepInfo, [string]$WorkspaceRoot) {
    # The compiler's dep-info lists every file a crate compiled: modules, #[path] and include!
    # targets, include_str!/include_bytes! data. No file may come from legacy\, and every .rs
    # file must be one the source scans of that crate read.
    $errors = @()
    $prefix = $script:TreeRoot + [IO.Path]::DirectorySeparatorChar
    $legacy = ($prefix + 'legacy' + [IO.Path]::DirectorySeparatorChar).ToLowerInvariant()
    $done = @{}
    $count = 0
    foreach ($entry in $DepInfo) {
        if ($done.ContainsKey($entry.File)) { continue }
        $done[$entry.File] = $true
        if (-not (Test-Path -LiteralPath $entry.File)) { $errors += "$($entry.Package): dep-info file missing: $($entry.File)"; continue }
        $seen = @{}
        foreach ($raw in [IO.File]::ReadAllLines($entry.File)) {
            if ($raw.Length -eq 0 -or $raw.StartsWith('#')) { continue }
            foreach ($token in ($raw.Replace('\ ', [string][char]0) -split ' ')) {
                # Tokens ending in ':' are make targets; the others are the files compiled.
                if ($token.Length -eq 0 -or $token.EndsWith(':')) { continue }
                $path = $token.Replace([string][char]0, ' ')
                if ($path.StartsWith('\\?\')) { $path = $path.Substring(4) }
                if (-not [IO.Path]::IsPathRooted($path)) { $path = Join-Path $WorkspaceRoot $path }
                $full = [IO.Path]::GetFullPath($path)
                $key = $full.ToLowerInvariant()
                if ($seen.ContainsKey($key)) { continue }
                $seen[$key] = $true
                $count++
                $shown = $full
                if ($full.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase)) { $shown = $full.Substring($prefix.Length).Replace('\', '/') }
                if ($key.StartsWith($legacy)) {
                    $errors += "$($entry.Package) compiles $shown; legacy/ is outside the workspace and every scan"
                } elseif ($key.EndsWith('.rs') -and -not $script:ScannedFiles[$entry.Package].Contains($key)) {
                    $errors += "$($entry.Package) compiles $shown, which its source scans do not read (outside the crate directory, ignored by git, or under target/)"
                }
            }
        }
    }
    return [pscustomobject]@{ Errors = @($errors | Select-Object -Unique); Files = $count; DepInfo = $done.Count }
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
    if ([IO.Path]::GetFullPath($top).TrimEnd('\', '/') -ne $script:TreeRoot) { throw "-Tree must be the top-level folder of a git working tree; got $script:TreeRoot (top level: $top)." }
    $script:LockDir = Get-HbsTokenDir $script:PolicyRepo
    Add-Type -Path (Join-Path $script:ToolsRoot 'lib\RustScan.cs')
    $policy = Read-Json (Join-Path $script:ToolsRoot 'policy\layers.json')
    # Read here, not in scans: every stage's failure details hide banned terms in file names.
    $script:NamesPolicy = Read-Json (Join-Path $script:ToolsRoot 'policy\names.json')
    $script:NameMatchers = @(Get-NameMatchers $script:NamesPolicy)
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
                if ($scopeInfo.Protected -cnotcontains $path) {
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
    $errors += @(Test-ClippyConfig $policy $model $files)
    $apiResult = Test-Api $policy $model $files
    $errors += $apiResult.Errors
    if ($errors.Count -gt 0) { Stop-Gate $errors "$($errors.Count) layer violation(s) (listed above)" }
    Write-Host "[gate] Layers: $($layerResult.Checked) workspace crate(s) checked against the policy; API rules applied to $($apiResult.Crates) crate(s)"

    Start-Stage 'scans'
    Test-Scans $files ([bool]$StageEnd)

    Start-Stage 'dependencies'
    Test-DependencyPolicy $metadata

    # Crates to lint and test.
    if ($Mode -eq 'full') {
        $selection = @('--workspace')
        Write-Host '[gate] Selection: whole workspace'
    } else {
        $owners = @()
        foreach ($path in $changed) {
            $owner = $null
            foreach ($member in $model.Members) {
                $prefix = ''
                if ($member.Rel) { $prefix = $member.Rel + '/' }
                if ($path.StartsWith($prefix, [StringComparison]::Ordinal) -and
                    ($null -eq $owner -or $prefix.Length -gt $owner.Rel.Length + 1)) { $owner = $member }
            }
            if ($null -ne $owner -and $owner.Rel) { $owners += $owner.Name }
        }
        $owners = @($owners | Select-Object -Unique)
        $selected = @(@($owners) + @($scopeInfo.Crates) | Select-Object -Unique)
        $workspaceWide = @($changed | Where-Object { $_ -in @('Cargo.toml', 'Cargo.lock', 'clippy.toml', 'rustfmt.toml', 'rust-toolchain.toml', 'deny.toml') -or $_.StartsWith('.cargo/') })
        Write-Host "[gate] Selection: owners of changed files [$($owners -join ', ')]; crate entries [$($scopeInfo.Crates -join ', ')]"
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
        $memberById = @{}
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
        if ($warnings.Count -gt 0) { Stop-Gate @($warnings | Select-Object -Unique) "$($warnings.Count) clippy warning(s) left by -D warnings (listed above); the clippy configuration must be clean" }
        $compiled = Test-CompiledSources $depInfo ([string]$metadata.workspace_root)
        if ($compiled.Errors.Count -gt 0) { Stop-Gate $compiled.Errors "$($compiled.Errors.Count) compiled file(s) outside the scanned sources (listed above)" }
        Write-Host "[gate] Compiled sources: $($compiled.Files) file(s) from $($compiled.DepInfo) dep-info file(s); none under legacy/, every .rs file scanned"
    }

    Start-Stage 'tests'
    if ($selection.Count -eq 0) {
        Write-Host '[gate] Tests: no crate selected'
    } else {
        if ($Mode -eq 'full') {
            [void](Invoke-GateCargo @('build', '--workspace', '--bins', '--all-features', '--locked'))
        } else {
            $bins = @()
            foreach ($crate in $selected) {
                $entry = $policy.testBins.map.PSObject.Properties[$crate]
                if ($null -ne $entry) { $bins += @($entry.Value) }
            }
            $bins = @($bins | Select-Object -Unique)
            if ($bins.Count -gt 0) {
                $binArgs = @('build')
                foreach ($bin in $bins) { $binArgs += @('-p', $bin) }
                [void](Invoke-GateCargo ($binArgs + @('--bins', '--all-features', '--locked')))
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

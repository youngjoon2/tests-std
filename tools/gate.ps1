# Gate for a checked-out task or trial merge. Run ops/env.ps1 in the caller first.
# Example: powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1
#          -Brief D:/coord/tasks/T001-workspace-gate/brief.md
# Review: use the trusted main copy with -Tree <review tree> -ChangeBase <main SHA>.
[CmdletBinding()]
param(
    [string]$Brief,
    [string]$Tree = (Get-Location).Path,
    [string]$ChangeBase
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:Stage = 'inputs'
$script:PolicyRoot = Split-Path -Parent $PSScriptRoot

function Start-Stage([string]$Name) {
    $script:Stage = $Name
    Write-Host "[gate] START $Name"
}

function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    Write-Host ("> {0} {1}" -f $Program, ($Arguments -join ' '))
    & $Program @Arguments | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw "$Program failed (exit $LASTEXITCODE)"
    }
}

function Read-Command([string]$Program, [string[]]$Arguments) {
    $lines = @(& $Program @Arguments)
    if ($LASTEXITCODE -ne 0) {
        throw "$Program $($Arguments -join ' ') failed (exit $LASTEXITCODE)"
    }
    return ($lines -join "`n")
}

function Get-GitPaths([string[]]$Arguments) {
    $output = Read-Command 'git' (@('-C', $script:TreeRoot) + $Arguments)
    return @($output.Split([char]0) | Where-Object { $_.Length -gt 0 })
}

# Keep PowerShell 5.1 source ASCII while reading the Korean brief headings as UTF-8.
function From-CodePoints([int[]]$Points) {
    return -join @($Points | ForEach-Object { [char]$_ })
}

function Read-Patterns([string]$Text, [string]$Heading) {
    $sections = @([regex]::Matches($Text, '(?m)^###[ \t]+' + [regex]::Escape($Heading) + '[ \t]*\r?$'))
    if ($sections.Count -ne 1) { throw "Brief needs exactly one '### $Heading' section." }
    $tail = $Text.Substring($sections[0].Index + $sections[0].Length)
    $next = [regex]::Match($tail, '(?m)^#{1,3}[ \t]+')
    if ($next.Success) { $tail = $tail.Substring(0, $next.Index) }
    $patterns = @()
    $none = From-CodePoints @(0xC5C6, 0xC74C)
    foreach ($line in ($tail -split '\r?\n')) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        if ($line -notmatch '^-[ \t]+(?<path>\S+?)(?:[ \t]+\([^\r\n]*\))?[ \t]*$') {
            throw "Invalid brief path entry in '$Heading': $line"
        }
        $pattern = $Matches.path.Trim('`').Replace('\', '/')
        if ($pattern -eq $none) { $patterns += $none; continue }
        if ($pattern -notmatch '^[A-Za-z0-9_.*?/-]+$' -or $pattern.StartsWith('/') -or
            ($pattern -split '/') -contains '..' -or ($pattern -split '/') -contains '.' -or
            $pattern.Contains('//') -or $pattern.Contains('***')) {
            throw "Invalid repository-relative path glob: $pattern"
        }
        if ($pattern.EndsWith('/')) { $pattern += '**' }
        $patterns += $pattern
    }
    if ($patterns.Count -eq 0) { throw "Brief section '$Heading' has no entries; use an explicit none entry." }
    if ($patterns -contains $none) {
        if ($patterns.Count -ne 1) { throw "The none entry cannot be combined with paths in '$Heading'." }
        return @()
    }
    return $patterns
}

function Matches-Glob([string]$Path, [string[]]$Patterns) {
    foreach ($pattern in $Patterns) {
        $regex = '^'
        for ($i = 0; $i -lt $pattern.Length; $i++) {
            $c = $pattern[$i]
            if ($c -eq '*') {
                if ($i + 1 -lt $pattern.Length -and $pattern[$i + 1] -eq '*') {
                    $i++
                    if ($i + 1 -lt $pattern.Length -and $pattern[$i + 1] -eq '/') {
                        $i++
                        $regex += '(?:.*/)?'
                    } else { $regex += '.*' }
                } else { $regex += '[^/]*' }
            } elseif ($c -eq '?') { $regex += '[^/]' }
            else { $regex += [regex]::Escape([string]$c) }
        }
        if ([regex]::IsMatch($Path, $regex + '$', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)) {
            return $true
        }
    }
    return $false
}

function Check-SourceFormat {
    $paths = @(Get-GitPaths @('ls-files', '-z', '--cached', '--others', '--exclude-standard') | Sort-Object -Unique)
    foreach ($path in $paths) {
        if ($path -notmatch '\.(rs|ps1|psm1|psd1|toml)$') { continue }
        $full = Join-Path $script:TreeRoot $path
        if (-not (Test-Path -LiteralPath $full -PathType Leaf)) { continue }
        if ((Get-Item -LiteralPath $full).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Source must not be a filesystem link: $path"
        }
        $bytes = [IO.File]::ReadAllBytes($full)
        if ($bytes -contains [byte]13) { throw "LF required; CR byte found in source: $path" }
        if ($path -match '\.ps(1|m1|d1)$' -and @($bytes | Where-Object { $_ -gt 127 }).Count -gt 0) {
            throw "PowerShell 5.1 scripts must be ASCII: $path"
        }
    }
}

function Check-Architecture($Metadata) {
    $pure = @('hbs_doc', 'hbs_catalog', 'hbs_plan', 'hbs_debug', 'hbs_script')
    $devOnly = 'hbs_hilbench_double'
    $devAllowed = @('hbs_hilbench', 'hbs_catalog')
    $allowed = @{
        hbs_doc = @(); hbs_catalog = @()
        hbs_script = @('hbs_doc')
        hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan', 'hbs_doc', 'hbs_catalog')
        hbs_rpc = $pure
        hbs_hilbench = $pure + @('hbs_rpc'); hbs_agent = $pure + @('hbs_rpc', 'hbs_knowledge_mcp')
        # Read-only knowledge IO: GPUI belongs to model/UI layers only.
        hbs_knowledge_mcp = $pure + @('hbs_rpc')
        # Model: all pure and IO modules; no UI modules or gpui_platform.
        hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent', 'hbs_knowledge_mcp')
        hbs_ui = @(); hbs_shell = @('hbs_ui')
        hbstudio = $pure + @('hbs_project', 'hbs_ui', 'hbs_shell')
    }
    $packages = @{}
    foreach ($package in $Metadata.packages) { $packages[$package.id] = $package }
    $views = @(
        foreach ($id in $Metadata.workspace_members) {
            $name = $packages[$id].name
            if ($name -cmatch '^hbs_view_.+$') {
                $allowed[$name] = $pure + @('hbs_project', 'hbs_ui', 'hbs_shell')
                $name
            }
        }
    )
    $allowed.hbstudio += $views
    $ui = @('hbs_ui', 'hbs_shell', 'hbstudio') + $views
    $zedSource = '^git\+https://github\.com/zed-industries/zed(?:\.git)?(?:[?#]|$)'
    # Inspect the entire lock, not just the selected target graph. All Zed
    # packages must share one resolved commit, without a second pinned hash here.
    $lockText = [IO.File]::ReadAllText((Join-Path $script:TreeRoot 'Cargo.lock'))
    $zedCommits = @(
        foreach ($sourceLine in [regex]::Matches($lockText, '(?m)^source = "([^"]+)"\r?$')) {
            $source = $sourceLine.Groups[1].Value
            if ($source -cmatch $zedSource) {
                if ($source -cnotmatch '#([0-9a-f]{40})$') {
                    throw "Zed source: lock entry has no full resolved commit: $source"
                }
                $Matches[1]
            }
        }
    ) | Sort-Object -Unique
    if (@($zedCommits).Count -gt 1) {
        throw "Zed source: all lock packages must use one commit; found $(@($zedCommits) -join ', ')."
    }
    $workspacePaths = @{}
    foreach ($id in $Metadata.workspace_members) {
        $path = [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($packages[$id].manifest_path))
        $workspacePaths[$path] = $packages[$id]
    }
    function Check-WorkspaceDependency($From, $To, [string]$Kind) {
        if (-not $Kind) { $Kind = 'normal' }
        if ($To.name -ceq $devOnly) {
            throw "Dev-only rule 3: $($From.name) -> $($To.name) is forbidden for every dependency kind (normal, dev, build)."
        }
        if ($From.name -ceq $devOnly) {
            if ($Kind -ne 'dev') {
                throw "Dev-only rule 1: $($From.name) -> $($To.name) has a forbidden workspace $Kind dependency."
            }
            if ($devAllowed -cnotcontains $To.name) {
                throw "Dev-only rule 2: $($From.name) -> $($To.name) is not an allowed workspace dev dependency."
            }
        } elseif ($allowed[$From.name] -notcontains $To.name) {
            throw "Dependency direction: $($From.name) -> $($To.name) is not allowed (overview section 5)."
        }
    }
    $nodes = @{}
    foreach ($node in $Metadata.resolve.nodes) { $nodes[$node.id] = $node }
    foreach ($id in $Metadata.workspace_members) {
        $package = $packages[$id]
        if (-not $allowed.ContainsKey($package.name) -and $package.name -cne $devOnly) {
            throw "Unclassified workspace module '$($package.name)'; approve its layer in the gate policy."
        }
        $manifest = [IO.Path]::GetFullPath($package.manifest_path)
        if (-not $manifest.StartsWith($script:TreeRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Workspace member is outside the inspected tree: $manifest"
        }
        # Cargo omits dependencies on bin-only packages from resolve.nodes[].deps.
        # Apply the same rules to declarations, matching actual path and package
        # name so renamed dependencies and bin-only UI packages cannot bypass them.
        foreach ($declaration in $package.dependencies) {
            if (-not $declaration.PSObject.Properties['path'] -or -not $declaration.path) { continue }
            $path = [IO.Path]::GetFullPath($declaration.path).TrimEnd('\', '/')
            if ($workspacePaths.ContainsKey($path) -and $workspacePaths[$path].name -ceq $declaration.name) {
                Check-WorkspaceDependency $package $workspacePaths[$path] $declaration.kind
            }
        }
        foreach ($dependency in $nodes[$id].deps) {
            $normal = @($dependency.dep_kinds | Where-Object { $null -eq $_.kind }).Count -gt 0
            $target = $packages[$dependency.pkg]
            $internal = $Metadata.workspace_members -contains $dependency.pkg
            if ($internal) {
                foreach ($depKind in $dependency.dep_kinds) {
                    Check-WorkspaceDependency $package $target $depKind.kind
                }
                continue
            }
            if ($target.source -cmatch $zedSource -and
                @('gpui', 'gpui_platform') -cnotcontains $target.name) {
                throw "Zed source: $($package.name) -> $($target.name) is not an approved direct dependency; only gpui and gpui_platform are allowed."
            }
            if ($package.name -ceq $devOnly) {
                if ($target.name -cmatch '^gpui(?:_|$)') {
                    throw "Dev-only rule 4: $($package.name) -> $($target.name) is forbidden for every dependency kind (normal, dev, build); GPUI belongs to model/UI."
                }
                foreach ($depKind in $dependency.dep_kinds) {
                    $kind = $depKind.kind
                    if ($null -eq $kind) { $kind = 'normal' }
                    if ($kind -ne 'dev' -and
                        -not ($kind -eq 'normal' -and $target.name -ceq 'serde_json')) {
                        throw "Dev-only rule 4: $($package.name) -> $($target.name) has a forbidden external $kind dependency."
                    }
                }
                continue
            }
            if ($target.name -cmatch '^gpui(?:_|$)') {
                if ($ui -cnotcontains $package.name -and $package.name -cne 'hbs_project') {
                    throw "R2: $($package.name) cannot depend on $($target.name); GPUI belongs to model/UI."
                }
                if ($target.name -ceq 'gpui_platform' -and $ui -cnotcontains $package.name) {
                    throw "Zed source: $($package.name) cannot depend on gpui_platform; the platform dependency belongs to UI only (dependencies section 1)."
                }
            }
            if ($normal -and $pure -contains $package.name) {
                throw "R1: pure module $($package.name) has an external normal dependency: $($target.name) ($($target.id))"
            }
        }
    }
    Write-Host "[gate] Architecture: $($Metadata.workspace_members.Count) workspace modules; R1, R2, dependency directions and Zed sources PASS"
}

function Check-DependencyPolicy($Metadata) {
    # cargo-deny 0.20.2's private.ignore tests publication restrictions without
    # testing workspace membership. Make that distinction by exact Cargo ID in
    # its input, not by name, source kind, or direct/transitive dependency status.
    # Only this in-memory view changes: manifests, lock, licenses, sources and
    # the complete resolved dependency graph remain untouched.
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
        [IO.File]::WriteAllText($metadataPath, ($Metadata | ConvertTo-Json -Depth 100 -Compress),
            (New-Object Text.UTF8Encoding($false)))
        Write-Host "[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features"
        Write-Host "[gate] Metadata: $externalCount external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs"
        Invoke-Checked 'cargo' @('deny', '--manifest-path', (Join-Path $script:TreeRoot 'Cargo.toml'),
            '--metadata-path', $metadataPath, '--workspace', '--all-features', '--locked',
            '--target', 'x86_64-pc-windows-msvc',
            '--config', (Join-Path $script:PolicyRoot 'deny.toml'), 'check', 'licenses', 'sources')
    } finally {
        if (Test-Path -LiteralPath $metadataPath) { Remove-Item -LiteralPath $metadataPath }
    }
}

function Check-ChangedPaths([string]$Base, [string[]]$Allowed, [string[]]$ProtectedAllowed) {
    $paths = @(
        Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', $Base, 'HEAD', '--')
        Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', '--cached', '--')
        Get-GitPaths @('diff', '--name-only', '--no-renames', '-z', '--')
        Get-GitPaths @('ls-files', '--others', '--exclude-standard', '-z')
    ) | Sort-Object -Unique
    $protected = @('**/Cargo.toml', 'Cargo.lock', 'deny.toml', 'rust-toolchain.toml',
        '.cargo/**', 'tools/**', 'ops/**', 'AGENTS.md', 'CLAUDE.md', '.gitattributes', 'docs/**')
    $errors = @()
    foreach ($path in $paths) {
        if (-not (Matches-Glob $path $Allowed)) { $errors += "Outside allowed paths: $path" }
        if ((Matches-Glob $path $protected) -and -not (Matches-Glob $path $ProtectedAllowed)) {
            $errors += "Protected path not authorized by brief: $path"
        }
    }
    if ($errors.Count -gt 0) { throw ($errors -join "`n") }
    Write-Host "[gate] Paths: $(@($paths).Count) changed paths authorized (committed, index, working tree, untracked)"
}

$pushed = $false
$previousConsoleEncoding = [Console]::OutputEncoding
try {
    # Git -z paths and Cargo JSON/diagnostics use UTF-8, including Korean paths.
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    Start-Stage 'inputs'
    if ([string]::IsNullOrWhiteSpace($Brief)) { throw 'Supply -Brief <brief.md>; gate never guesses task authorization.' }
    $script:TreeRoot = (Resolve-Path -LiteralPath $Tree).ProviderPath.TrimEnd('\', '/')
    $briefPath = (Resolve-Path -LiteralPath $Brief).ProviderPath
    Push-Location -LiteralPath $script:TreeRoot
    $pushed = $true
    $repoRoot = Read-Command 'git' @('-C', $script:TreeRoot, 'rev-parse', '--show-toplevel')
    if ([IO.Path]::GetFullPath($repoRoot).TrimEnd('\', '/') -ne $script:TreeRoot) {
        throw '-Tree must be the repository root of the checked-out tree.'
    }
    $briefText = [IO.File]::ReadAllText($briefPath, [Text.Encoding]::UTF8)
    $allowedHeading = From-CodePoints @(0xC218, 0xC815, 32, 0xAC00, 0xB2A5, 32, 0xACBD, 0xB85C)
    $protectedHeading = From-CodePoints @(0xC774, 0xBC88, 0xC5D0, 32, 0xD5C8, 0xC6A9, 0xD558, 0xB294, 32, 0xBCF4, 0xD638, 32, 0xACBD, 0xB85C)
    $allowedPaths = @(Read-Patterns $briefText $allowedHeading)
    $protectedPaths = @(Read-Patterns $briefText $protectedHeading)
    $baseMatch = [regex]::Matches($briefText, '\bbase:[ \t]*main@([0-9a-fA-F]{40})(?=[ \t\r\n|]|$)')
    if ($baseMatch.Count -ne 1) { throw 'Brief must identify exactly one base: main@<40-digit commit>.' }
    if (-not $ChangeBase) { $ChangeBase = $baseMatch[0].Groups[1].Value }
    if ($ChangeBase -notmatch '^[0-9a-fA-F]{40}$') { throw '-ChangeBase must be a full commit SHA, not a moving branch name.' }
    Invoke-Checked 'git' @('merge-base', '--is-ancestor', $baseMatch[0].Groups[1].Value, 'HEAD')
    Invoke-Checked 'git' @('merge-base', '--is-ancestor', $ChangeBase, 'HEAD')
    Write-Host "[gate] Brief=$briefPath; change-base=$ChangeBase"

    Start-Stage 'toolchain'
    Write-Host '> rustc -vV'
    $info = Read-Command 'rustc' @('-vV')
    $release = [regex]::Match($info, '(?m)^release: (.+)$').Groups[1].Value
    $hostTriple = [regex]::Match($info, '(?m)^host: (.+)$').Groups[1].Value
    if ($release -ne '1.98.1' -or $hostTriple -ne 'x86_64-pc-windows-msvc') {
        throw "Wrong toolchain: release=$release, host=$hostTriple; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started."
    }
    Write-Host "[gate] Rust $release / $hostTriple; tree=$script:TreeRoot"

    Start-Stage 'format'
    Write-Host '> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources'
    Check-SourceFormat
    Invoke-Checked 'cargo' @('fmt', '--all', '--', '--check')

    Start-Stage 'clippy'
    Invoke-Checked 'cargo' @('clippy', '--workspace', '--all-targets', '--all-features', '--locked', '-j', '2',
        '--target-dir', (Join-Path $script:TreeRoot 'target'), '--', '-D', 'warnings',
        '-D', 'clippy::unwrap_used', '-D', 'clippy::expect_used', '-D', 'clippy::dbg_macro', '-D', 'clippy::todo')

    Start-Stage 'tests'
    Invoke-Checked 'cargo' @('test', '--workspace', '--all-features', '--locked', '-j', '2', '--target-dir', (Join-Path $script:TreeRoot 'target'))

    Start-Stage 'dependencies'
    Write-Host '> cargo metadata --format-version 1 --all-features --locked'
    $metadata = (Read-Command 'cargo' @('metadata', '--format-version', '1', '--all-features', '--locked')) | ConvertFrom-Json
    Check-Architecture $metadata
    foreach ($name in @('deny.exceptions.toml', '.deny.exceptions.toml', '.cargo/deny.exceptions.toml')) {
        if (Test-Path -LiteralPath (Join-Path $script:TreeRoot $name)) {
            throw "Unapproved cargo-deny license exception file: $name"
        }
    }
    Check-DependencyPolicy $metadata

    Start-Stage 'paths'
    Check-ChangedPaths $ChangeBase $allowedPaths $protectedPaths
    Write-Host '[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)'
    exit 0
} catch {
    Write-Host "[gate] FAIL [$script:Stage]: $($_.Exception.Message)"
    exit 1
} finally {
    if ($pushed) { Pop-Location }
    [Console]::OutputEncoding = $previousConsoleEncoding
}

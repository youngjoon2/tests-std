# Write the folder vendor\ of this tree anew, and .cargo\config.toml: the sources of the external
# packages of Cargo.lock, taken offline from cargo's own copy of them (ADR 0055; tools\README.md,
# "Vendored sources"). Cargo then takes every external package from vendor\ and never uses the
# network. Run it when Cargo.lock changes (the package that changes Cargo.lock runs it in the same
# package), on a PC where cargo keeps the sources of that lock (its registry cache and its git
# checkouts); the gate's vendor stage fails until vendor\ is what it writes.
#
#   .\tools\vendor.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\vendor.ps1
#
# It writes the tree it lies in, whatever the current folder, and in this order:
#   1. Runs the checks of ops\env.ps1 in the tree's root folder; it stops when one fails.
#   2. cargo vendor --locked --offline --versioned-dirs into target\vendor-work\cargo\ (made anew):
#      cargo copies each package of Cargo.lock from its registry cache and its git checkouts and
#      says where it took each from. cargo vendor leaves the [source] entries of .cargo\config.toml
#      aside, so it never reads vendor\ itself.
#   3. cargo metadata and cargo tree (Get-VendorTreeCommand of tools\gate.ps1), with that folder in
#      the place of vendor\ (--config): the targets of each package, and what a build of the
#      workspace compiles for x86_64-pc-windows-msvc (normal, build and dev dependencies, all
#      features).
#   4. Composes each package's folder. A package that build compiles keeps every file cargo vendor
#      copied, with its bytes, but for one kind: cargo's git checkout on Windows holds a symbolic
#      link of git as a file with the link's text, and such a file gets the bytes of the file it
#      names in the same commit, checked against the blob id git gives it. Any other package keeps
#      its Cargo.toml and an empty file at the source path of each of its targets, so cargo reads
#      the same package and none of its code is in the tree. Each folder gets .cargo-checksum.json
#      (Format-VendorChecksum): the SHA-256 of each file, the package checksum of Cargo.lock (none
#      for a git source) and, for the files that were links, the repository path each names (the
#      third-party list says so). A package that holds .gitignore or .gitattributes stops it: git
#      would read them as rules.
#   5. Makes vendor\ hold exactly those folders and vendor\.gitignore (Get-VendorIgnore), with
#      Write-ThirdParty of tools\third-party.ps1 (writes each file whose bytes differ, removes every
#      other file there, refuses a link or a name in another letter case before it changes
#      anything), then writes .cargo\config.toml (Format-VendorConfig: offline, every source of the
#      lock taken from vendor\, and no build jobs, so a plain cargo build takes cargo's default).
#   6. Checks the result as the gate's vendor stage does (Test-VendorFiles; cargo metadata and
#      cargo tree on vendor\; Test-VendorShape) and prints what vendor\ holds.
# A problem in steps 1 to 4 stops it before vendor\ or .cargo\config.toml change. It uses no
# network: cargo runs offline, and git only reads the work trees cargo keeps for git sources. The
# rules are the gate's own: it defines their functions from their text in tools\gate.ps1, and
# Write-ThirdParty from tools\third-party.ps1. tools\test-gate.ps1 checks them.
#
# No option, no setting, no environment variable of its own. Exit code: 0 when vendor\ and
# .cargo\config.toml hold what they should (written or already so); 1 when the shell check or a step
# fails, with a last line "[vendor] REFUSED: ..." or "[vendor] FAILED: ..." that says why; 2 when it
# is given an argument (it takes none).
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-SourceGit([string]$Dir, [string[]]$Arguments) {
    # A read-only git command in the folder $Dir of a work tree cargo keeps for a git source: Code,
    # Out (stdout lines) and Err (stderr lines).
    $previous = $ErrorActionPreference
    $out = New-Object 'Collections.Generic.List[string]'
    $err = New-Object 'Collections.Generic.List[string]'
    try {
        $ErrorActionPreference = 'Continue'
        & git -C $Dir @Arguments 2>&1 | ForEach-Object {
            if ($_ -is [Management.Automation.ErrorRecord]) { $err.Add($_.Exception.Message) } else { $out.Add([string]$_) }
        }
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    return [pscustomobject]@{ Code = $code; Out = $out.ToArray(); Err = $err.ToArray() }
}

function Read-GitEntries([string]$Top, [string[]]$Paths) {
    # The entries git records below the repository paths $Paths (a file, or a folder with a
    # trailing '/'; none for the whole tree) in the work tree $Top: path -> Mode (120000 for a
    # symbolic link) and Id (the blob); $null when git fails.
    $entries = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    $run = Invoke-SourceGit $Top (@('--literal-pathspecs', 'ls-files', '-s', '-z', '--') + @($Paths))
    if ($run.Code -ne 0) { return $null }
    foreach ($record in (@($run.Out) -join "`n").Split([char]0)) {
        $m = [regex]::Match($record, '^(?<mode>[0-7]{6}) (?<id>[0-9a-f]{40}|[0-9a-f]{64}) [0-3]\t(?<path>.+)$')
        if ($m.Success) { $entries[$m.Groups['path'].Value] = [pscustomobject]@{ Mode = $m.Groups['mode'].Value; Id = $m.Groups['id'].Value } }
    }
    return $entries
}

function Get-GitBlobId([byte[]]$Bytes, [int]$Length) {
    # The id git gives a blob of $Bytes: the SHA-1 (an id of 40 hexadecimal digits) or, in a
    # repository of the SHA-256 object format (64), the SHA-256 of "blob <size>", NUL, the bytes.
    $head = [Text.Encoding]::ASCII.GetBytes("blob $($Bytes.Length)" + [char]0)
    $all = New-Object byte[] ($head.Length + $Bytes.Length)
    [Array]::Copy($head, $all, $head.Length)
    [Array]::Copy($Bytes, 0, $all, $head.Length, $Bytes.Length)
    if ($Length -eq 64) { $hash = [Security.Cryptography.SHA256]::Create() } else { $hash = [Security.Cryptography.SHA1]::Create() }
    try { return [BitConverter]::ToString($hash.ComputeHash($all)).Replace('-', '').ToLowerInvariant() } finally { $hash.Dispose() }
}

function Get-CopiedFiles([string]$Dir) {
    # The files below the folder $Dir as paths relative to it with '/', in ordinal order; a link
    # (junction or symbolic link) there is refused, never followed.
    $found = New-Object 'Collections.Generic.List[string]'
    $pending = New-Object 'Collections.Generic.Stack[IO.DirectoryInfo]'
    $pending.Push((New-Object IO.DirectoryInfo $Dir))
    while ($pending.Count -gt 0) {
        $folder = $pending.Pop()
        if (($folder.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "$($folder.FullName) is a link; cargo vendor wrote none" }
        foreach ($entry in $folder.GetFileSystemInfos()) {
            if ($entry -is [IO.DirectoryInfo]) { $pending.Push($entry); continue }
            if (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "$($entry.FullName) is a link; cargo vendor wrote none" }
            $found.Add($entry.FullName.Substring($Dir.Length + 1).Replace('\', '/'))
        }
    }
    $sorted = $found.ToArray()
    [Array]::Sort($sorted, [StringComparer]::Ordinal)
    return $sorted
}

function Get-LinkedBytes([string]$From, [string[]]$Files, $Problems) {
    # For a package of a git source that cargo vendor copied from the folder $From of cargo's git
    # checkout: the files of $Files (paths in the package) that are symbolic links in git, each ->
    # Target (the repository path of the file it names in the same commit) and Bytes (that file's
    # bytes, checked against the blob id git records for it). A link that names no file of the
    # commit, or bytes that are not those git committed, are problems added to $Problems.
    $ordinal = [StringComparison]::Ordinal
    $result = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    $top = Invoke-SourceGit $From @('rev-parse', '--show-toplevel')
    $prefix = Invoke-SourceGit $From @('rev-parse', '--show-prefix')
    if ($top.Code -ne 0 -or $prefix.Code -ne 0 -or @($top.Out).Count -ne 1) {
        $Problems.Add("$From, where cargo vendor took a git package from, is not a git work tree (git rev-parse failed: $(@($top.Err) + @($prefix.Err) -join ' '))")
        return $result
    }
    $topDir = $top.Out[0].Trim().Replace('/', '\')
    $within = (@($prefix.Out) -join '').Trim()
    $scope = @()
    if ($within.Length -gt 0) { $scope = @($within) }
    $entries = Read-GitEntries $topDir $scope
    if ($null -eq $entries) { $Problems.Add("git ls-files failed in $topDir"); return $result }
    foreach ($name in $Files) {
        $path = $within + $name
        if (-not $entries.ContainsKey($path)) { continue }
        $entry = $entries[$path]
        if (-not [string]::Equals($entry.Mode, '120000', $ordinal)) { continue }
        $blob = Invoke-SourceGit $topDir @('cat-file', 'blob', $entry.Id)
        $parent = ''
        if ($path.LastIndexOf([char]'/') -ge 0) { $parent = $path.Substring(0, $path.LastIndexOf([char]'/')) }
        $target = $null
        if ($blob.Code -eq 0) { $target = Resolve-RepoPath $parent ((@($blob.Out) -join "`n").Trim()) }
        if ($null -eq $target) { $Problems.Add("$path in $topDir is a symbolic link in git that names no file of its repository"); continue }
        $named = Read-GitEntries $topDir @($target)
        if ($null -eq $named -or -not $named.ContainsKey($target)) { $Problems.Add("$path in $topDir is a symbolic link in git to $target, which is not a file of the same commit"); continue }
        $file = $named[$target]
        if (-not [string]::Equals($file.Mode, '100644', $ordinal) -and -not [string]::Equals($file.Mode, '100755', $ordinal)) {
            $Problems.Add("$path in $topDir is a symbolic link in git to $target, which is no file (mode $($file.Mode))")
            continue
        }
        $bytes = [IO.File]::ReadAllBytes((Join-Path $topDir $target.Replace('/', '\')))
        if (-not [string]::Equals((Get-GitBlobId $bytes $file.Id.Length), $file.Id, $ordinal)) {
            $Problems.Add("the bytes of $target in $topDir are not those git committed")
            continue
        }
        $result[$name] = [pscustomobject]@{ Target = $target; Bytes = $bytes }
    }
    return $result
}

function Get-VendorContent([string]$CargoDir, $Locked, $Packages, [string[]]$WorkspaceIds, [string[]]$TreeLines, $Origins, $Problems) {
    # What vendor\ holds (step 4 of the header): Files (repository path below vendor/ -> bytes,
    # ordinal), Built and Manifests (numbers of packages), StandIns, Links (files of git sources
    # that held a link's text). $CargoDir is where cargo vendor wrote each package (folder
    # <name>-<version>); $Locked the packages of Cargo.lock (Read-CargoLock); $Packages and
    # $WorkspaceIds what cargo metadata reports with $CargoDir in the place of vendor\; $TreeLines
    # what Get-VendorTreeCommand prints there; $Origins name-version -> the folder cargo vendor
    # took a package from. Each problem is added to $Problems.
    $ordinal = [StringComparison]::Ordinal
    $folder = 'vendor'
    $utf8 = New-Object Text.UTF8Encoding($false)
    $files = New-Object 'Collections.Generic.SortedDictionary[string,byte[]]' ([StringComparer]::Ordinal)
    # Packages without a source (the members, and path packages) are not vendored.
    $members = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($id in @($WorkspaceIds)) { [void]$members.Add($id) }
    foreach ($package in @($Packages)) { if ([string]::IsNullOrEmpty([string]$package.source)) { [void]$members.Add([string]$package.id) } }
    $built = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($package in @(Read-LinkedPackages $TreeLines $Packages ([string[]]@($members)) $Problems)) { [void]$built.Add([string]$package.id) }
    $checksums = New-Object 'Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($lock in @($Locked)) { if ($lock.Source.Length -gt 0) { $checksums[$lock.Name + [char]0 + $lock.Version + [char]0 + $lock.Source] = $lock } }
    $sha = [Security.Cryptography.SHA256]::Create()
    $builtCount = 0
    $manifests = 0
    $standIns = 0
    $links = 0
    try {
        foreach ($package in @($Packages)) {
            if ($members.Contains([string]$package.id)) { continue }
            $label = "$($package.name) $($package.version)"
            $key = [string]$package.name + [char]0 + [string]$package.version + [char]0 + [string]$package.source
            if (-not $checksums.ContainsKey($key)) { $Problems.Add("cargo metadata names $label from $($package.source), which Cargo.lock does not name"); continue }
            $source = Get-VendorSource ([string]$package.source)
            if ($null -eq $source) { $Problems.Add("$label comes from $($package.source), a source this script does not vendor"); continue }
            $dir = "$($package.name)-$($package.version)"
            $from = Join-Path $CargoDir $dir
            $manifestDir = [IO.Path]::GetDirectoryName([string]$package.manifest_path)
            if (-not [string]::Equals($manifestDir.TrimEnd('\'), $from, [StringComparison]::OrdinalIgnoreCase)) {
                $Problems.Add("cargo metadata reads $label from $manifestDir, not from $from where cargo vendor wrote it")
                continue
            }
            $copied = @(Get-CopiedFiles $from | Where-Object { -not [string]::Equals($_, '.cargo-checksum.json', $ordinal) })
            $kept = New-Object 'Collections.Generic.SortedDictionary[string,byte[]]' ([StringComparer]::Ordinal)
            $targets = New-Object 'Collections.Generic.SortedDictionary[string,string]' ([StringComparer]::Ordinal)
            if ($built.Contains([string]$package.id)) {
                $builtCount++
                $linked = $null
                if ([string]::Equals($source.Kind, 'git', $ordinal)) {
                    if (-not $Origins.ContainsKey($dir)) { $Problems.Add("cargo vendor did not say where it took $label from"); continue }
                    $linked = Get-LinkedBytes $Origins[$dir] $copied $Problems
                }
                foreach ($name in $copied) {
                    if ($null -ne $linked -and $linked.ContainsKey($name)) {
                        $kept[$name] = $linked[$name].Bytes
                        $targets[$name] = $linked[$name].Target
                        $links++
                        continue
                    }
                    $kept[$name] = [IO.File]::ReadAllBytes((Join-Path $from $name.Replace('/', '\')))
                }
            } else {
                # Not compiled for x86_64-pc-windows-msvc: the manifest, and an empty file at the
                # source path of each target (cargo needs one to read a target that names no path).
                $manifests++
                $kept['Cargo.toml'] = [IO.File]::ReadAllBytes((Join-Path $from 'Cargo.toml'))
                foreach ($target in @($package.targets)) {
                    $path = [string]$target.src_path
                    if (-not $path.StartsWith($manifestDir + '\', [StringComparison]::OrdinalIgnoreCase)) { $Problems.Add("the $(@($target.kind) -join ', ') target $($target.name) of $label has its source outside its folder: $path"); continue }
                    $relative = $path.Substring($manifestDir.Length + 1).Replace('\', '/')
                    if ($kept.ContainsKey($relative)) { continue }
                    $kept[$relative] = New-Object byte[] 0
                    $standIns++
                }
            }
            $hashes = New-Object 'Collections.Generic.SortedDictionary[string,string]' ([StringComparer]::Ordinal)
            foreach ($name in $kept.Keys) {
                $leaf = $name.Substring($name.LastIndexOf([char]'/') + 1)
                if ($leaf -match '^(?i:\.gitignore|\.gitattributes)$') {
                    $Problems.Add("$label holds $name, which git would read as rules for the files beside it below $folder/: stop and ask how to vendor it")
                }
                $hashes[$name] = [BitConverter]::ToString($sha.ComputeHash($kept[$name])).Replace('-', '').ToLowerInvariant()
                $files["$folder/$dir/$name"] = $kept[$name]
            }
            $lock = $checksums[$key]
            $checksum = $null
            if ([string]::Equals($source.Kind, 'registry', $ordinal)) { $checksum = $lock.Checksum }
            $files["$folder/$dir/.cargo-checksum.json"] = $utf8.GetBytes((Format-VendorChecksum $hashes $targets $checksum))
        }
    } finally { $sha.Dispose() }
    if ($files.Count -gt 0) { $files["$folder/.gitignore"] = $utf8.GetBytes((Get-VendorIgnore)) }
    return [pscustomobject]@{ Files = $files; Built = $builtCount; Manifests = $manifests; StandIns = $standIns; Links = $links }
}

function Get-CargoLines($Items) {
    # The output of Invoke-HbsCargo -Capture with its host lines (6>&1): Out (stdout lines) and
    # Host (the lines it printed: its own, and cargo's stderr).
    $out = New-Object 'Collections.Generic.List[string]'
    $hostLines = New-Object 'Collections.Generic.List[string]'
    foreach ($item in @($Items)) {
        if ($item -is [Management.Automation.InformationRecord]) { $hostLines.Add([string]$item.MessageData) } else { $out.Add([string]$item) }
    }
    return [pscustomobject]@{ Out = $out.ToArray(); Host = $hostLines.ToArray() }
}

if ($args.Count -gt 0) {
    Write-Host '[vendor] REFUSED: tools\vendor.ps1 takes no argument.'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
$code = 1
$previousEncoding = [Console]::OutputEncoding
Push-Location -LiteralPath $root
try {
    try {
        & (Join-Path $root 'ops\env.ps1')
    } catch {
        throw "[vendor] REFUSED: $($_.Exception.Message); nothing was read."
    }
    # cargo's JSON and git's -z paths are UTF-8.
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    . (Join-Path $PSScriptRoot 'lib\tokens.ps1')

    # The gate's rules, from their one text in tools\gate.ps1, and the writer of tools\third-party.ps1.
    $taken = @{
        'gate.ps1' = @('Resolve-RepoPath', 'Read-LinkedPackages', 'Get-ThirdPartySource', 'Read-CargoLock', 'Get-VendorSource', 'Format-VendorConfig',
            'Format-VendorJsonString', 'Format-VendorChecksum', 'Read-VendorChecksum', 'Get-VendorIgnore', 'Get-VendorTreeCommand', 'Get-VendorFileHash',
            'Test-VendorFiles', 'Test-VendorShape')
        'third-party.ps1' = @('Write-ThirdParty')
    }
    foreach ($scriptName in @('gate.ps1', 'third-party.ps1')) {
        $tokens = $null
        $errors = $null
        $ast = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot $scriptName), [ref]$tokens, [ref]$errors)
        if (@($errors).Count -gt 0) { throw "tools\$scriptName does not parse: $(@($errors)[0].Message)" }
        foreach ($name in $taken[$scriptName]) {
            $definitions = @($ast.FindAll({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -ceq $name }, $true))
            if ($definitions.Count -ne 1) { throw "tools\$scriptName defines $name $($definitions.Count) time(s); this script uses its one definition" }
            . ([scriptblock]::Create($definitions[0].Extent.Text))
        }
    }

    $lockDir = Get-HbsTokenDir $root
    $problems = New-Object 'Collections.Generic.List[string]'
    $locked = @(Read-CargoLock ([IO.File]::ReadAllText((Join-Path $root 'Cargo.lock'), (New-Object Text.UTF8Encoding($false)))) $problems)
    $git = New-Object 'Collections.Generic.List[object]'
    $dirs = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::OrdinalIgnoreCase)
    foreach ($lock in $locked) {
        if ($lock.Source.Length -eq 0) { continue }
        $source = Get-VendorSource $lock.Source
        if ($null -eq $source) { $problems.Add("Cargo.lock takes $($lock.Name) $($lock.Version) from $($lock.Source), a source this script does not vendor (crates.io and git sources only)"); continue }
        $dir = "$($lock.Name)-$($lock.Version)"
        if ($dirs.ContainsKey($dir)) { $problems.Add("Cargo.lock has $($lock.Name) $($lock.Version) from $($dirs[$dir]) and from $($lock.Source); both would be the folder vendor/$dir/") } else { $dirs[$dir] = $lock.Source }
        if ([string]::Equals($source.Kind, 'git', [StringComparison]::Ordinal)) { $git.Add($source) }
    }
    if ($problems.Count -gt 0) {
        foreach ($problem in $problems) { Write-Host "[vendor]   $problem" }
        throw "[vendor] FAILED: $($problems.Count) problem(s) in Cargo.lock, listed above; vendor\ was not changed."
    }

    # Step 2: cargo's copy of every package, from its own cache, into a work folder.
    $work = Join-Path $root 'target\vendor-work'
    if ([IO.Directory]::Exists($work)) { [IO.Directory]::Delete($work, $true) }
    [void][IO.Directory]::CreateDirectory($work)
    $cargoDir = Join-Path $work 'cargo'
    $vendored = Get-CargoLines (Invoke-HbsCargo -Arguments @('vendor', '--locked', '--offline', '--versioned-dirs', $cargoDir) -LockDir $lockDir -Worktree $root -Capture -AllowFailure 6>&1)
    $origins = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::Ordinal)
    # "Vendoring <name> v<version> [(<git source>) ](<folder it took the files from>) to <folder>".
    $said = New-Object Text.RegularExpressions.Regex('^\s*Vendoring (?<name>\S+) v(?<version>\S+) (?:\([^()]*\) )?\((?<from>[^()]+)\) to (?<to>.+)$')
    foreach ($line in $vendored.Host) {
        $m = $said.Match($line)
        if ($m.Success) { $origins["$($m.Groups['name'].Value)-$($m.Groups['version'].Value)"] = $m.Groups['from'].Value; continue }
        # cargo vendor's advice to add a configuration: step 5 writes .cargo\config.toml itself.
        if ($line.StartsWith('To use vendored sources', [StringComparison]::Ordinal)) { continue }
        Write-Host $line
    }
    if ($script:HbsCargoExitCode -ne 0) { throw "[vendor] FAILED: cargo vendor failed (exit $($script:HbsCargoExitCode); its lines are above); vendor\ was not changed." }
    Write-Host "[vendor] cargo vendor copied $($origins.Count) package(s) from cargo's copy of their sources into target\vendor-work\cargo\"

    # Step 3: what cargo reads there, with that folder in the place of vendor\.
    $config = Join-Path $work 'cargo.toml'
    $workDirectory = $cargoDir.Replace('\', '/')
    [IO.File]::WriteAllText($config, (Format-VendorConfig $git.ToArray() $workDirectory), (New-Object Text.UTF8Encoding($false)))
    $metadataText = @(Invoke-HbsCargo -Arguments @("--config=$config", 'metadata', '--format-version', '1', '--all-features', '--locked', '--offline') -LockDir $lockDir -Worktree $root -Capture) -join "`n"
    $metadata = $metadataText | ConvertFrom-Json
    $treeLines = @(Invoke-HbsCargo -Arguments (@("--config=$config") + @(Get-VendorTreeCommand)) -LockDir $lockDir -Worktree $root -Capture)

    # Step 4: what vendor\ holds.
    $content = Get-VendorContent $cargoDir $locked @($metadata.packages) ([string[]]@($metadata.workspace_members)) $treeLines $origins $problems
    if ($problems.Count -gt 0) {
        foreach ($problem in $problems) { Write-Host "[vendor]   $problem" }
        throw "[vendor] FAILED: $($problems.Count) problem(s), listed above; vendor\ was not changed."
    }

    # Step 5: write vendor\ and the configuration.
    try {
        $result = Write-ThirdParty $root 'vendor' $content.Files
    } catch {
        throw "[vendor] FAILED: writing vendor\ failed: $($_.Exception.Message)"
    }
    $configPath = Join-Path $root '.cargo\config.toml'
    $configText = Format-VendorConfig $git.ToArray() 'vendor'
    $configWritten = 0
    if (-not [IO.File]::Exists($configPath) -or -not [string]::Equals([IO.File]::ReadAllText($configPath, (New-Object Text.UTF8Encoding($false))), $configText, [StringComparison]::Ordinal)) {
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $configPath))
        [IO.File]::WriteAllText($configPath, $configText, (New-Object Text.UTF8Encoding($false)))
        $configWritten = 1
    }

    # Step 6: the gate's check of what it wrote.
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $listed = @(& git -C $root ls-files -z --cached --others --exclude-standard -- vendor)
        $listedCode = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    if ($listedCode -ne 0) { throw "[vendor] FAILED: git ls-files failed (exit $listedCode) after vendor\ was written" }
    $vendorFiles = @(($listed -join "`n").Split([char]0) | Where-Object { $_.Length -gt 0 -and [IO.File]::Exists((Join-Path $root $_)) })
    $check = Test-VendorFiles $root ([IO.File]::ReadAllText((Join-Path $root 'Cargo.lock'), (New-Object Text.UTF8Encoding($false)))) $vendorFiles $configText $problems
    if ($problems.Count -eq 0) {
        $metadataText = @(Invoke-HbsCargo -Arguments @('metadata', '--format-version', '1', '--all-features', '--locked', '--offline') -LockDir $lockDir -Worktree $root -Capture) -join "`n"
        $metadata = $metadataText | ConvertFrom-Json
        $treeLines = @(Invoke-HbsCargo -Arguments (Get-VendorTreeCommand) -LockDir $lockDir -Worktree $root -Capture)
        $shape = Test-VendorShape $root $check @($metadata.packages) ([string[]]@($metadata.workspace_members)) $treeLines $problems
    }
    if ($problems.Count -gt 0) {
        foreach ($problem in $problems) { Write-Host "[vendor]   $problem" }
        throw "[vendor] FAILED: vendor\ and .cargo\config.toml were written, and the gate's check finds $($problems.Count) problem(s), listed above."
    }
    Write-Host ("[vendor] vendor\ holds $(@($check.Packages).Count) package(s): $($shape.Built) with their sources ($($content.Links) file(s) that git keeps as a symbolic link hold the file it names), " +
        "$($shape.Manifests) with their manifest and $($shape.StandIns) empty stand-in(s); $($check.Files) file(s), " + ('{0:N1} MB' -f ($check.Bytes / 1MB)))
    Write-Host "[vendor] OK: $($result.Written) file(s) written, $($result.Removed) removed below vendor\, .cargo\config.toml $(if ($configWritten -eq 1) { 'written' } else { 'already so' }); the other files were already so"
    $code = 0
} catch {
    $message = $_.Exception.Message
    if (-not $message.StartsWith('[vendor] ', [StringComparison]::Ordinal)) {
        $message = "[vendor] FAILED: $message"
    }
    Write-Host $message
} finally {
    Pop-Location
    [Console]::OutputEncoding = $previousEncoding
}
exit $code

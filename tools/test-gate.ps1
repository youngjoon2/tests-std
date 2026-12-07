# Self-tests for tools\gate.ps1, tools\lib\RustScan.cs, tools\lib\links.ps1, tools\lib\tokens.ps1, tools\lib\TokenNative.cs
# (the job object and the helper of tools\cargo.cmd), tools\cargo.ps1, tools\cargo.cmd, tools\gate.cmd, tools\third-party.ps1,
# tools\vendor.ps1, ops\env.cmd, ops\env.ps1, ops\setup.cmd, ops\build-app.ps1, ops\build-app.cmd,
# ops\package-app.ps1, ops\package-app.cmd, ops\hooks\pre-commit, ops\worktree.ps1, rust-toolchain.toml
# and .cargo\config.toml, in the multi-worktree arrangement and outside it (a clone of any name, a tree
# without .git). The native gate hbs-gate.exe (crates\hbs_gate, ADR 0069) runs the stages inputs,
# toolchain, paths and format in every gate case here, through tools\gate.ps1, and the faulty trees
# of those stages also through tools\gate.cmd; its unit tests are its own (cargo test -p hbs_gate).
# Run .\ops\env.ps1 first, then:
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1
#
# Nothing here builds gpui. Every fixture lives under target\gate-selftest\ (recreated on each run):
# small throwaway cargo workspaces, each its own git repository with its own copy of the gate
# scripts and a hand-made policy (section "fixture policy": never the repository's lists, so no
# case depends on the names they hold), so a fixture gate reads the fixture's policy and takes
# build slots from the fixture's own lock folder.
# The run itself holds one real build slot while fixture builds happen. Git commands that change
# refs or worktrees run only inside those fixture repositories (GIT_CEILING_DIRECTORIES keeps git
# from ever reaching the enclosing repository, and every call checks the fixture's top level).
# Logs: target\gate-selftest\logs\. The last line is "[test-gate] PASS ..." or "[test-gate] FAIL ...".
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:Repo = Split-Path -Parent $PSScriptRoot
$script:Root = Join-Path $script:Repo 'target\gate-selftest'
$script:Logs = Join-Path $script:Root 'logs'
$script:Utf8 = New-Object Text.UTF8Encoding($false)
$script:Passed = New-Object 'Collections.Generic.List[string]'
$script:Failed = New-Object 'Collections.Generic.List[string]'
. (Join-Path $PSScriptRoot 'lib\tokens.ps1')
. (Join-Path $PSScriptRoot 'lib\links.ps1')
Add-Type -Path (Join-Path $PSScriptRoot 'lib\RustScan.cs')

# The gate's app folder check (tools\gate.ps1, section "app folder", with the compile-time read
# scan it uses), defined here from its one text in gate.ps1: the cases below check it on
# fixtures, and the runs of ops\build-app.ps1 and ops\build-app.cmd compare what they lay out
# with the layout and the notices it reads from the code and the policy. So the rule is written
# in one place. These functions take every input as an argument. The third-party check
# (section "third-party licenses" of gate.ps1) is defined the same way, and Write-ThirdParty
# from tools\third-party.ps1, the writer the gate's check accepts; so is Find-CrowdedTry, the
# catch clause rule of the format stage, from crates\hbs_gate\catch-clauses.ps1, the script that
# hbs-gate.exe starts for that rule (which files it covers is decided in hbs-gate.exe and tested
# there: cargo test -p hbs_gate).
$script:GateFunctions = @('Find-SourceName', 'Get-AppLayout', 'Read-AppScripts', 'Test-AppFolder', 'Test-AppManual', 'Test-NoticePlace', 'Get-AppNotices',
    'Resolve-RepoPath', 'Get-CompileReads', 'Read-ThirdPartySpec', 'Get-ThirdPartyRoots', 'Get-ThirdPartyCommand', 'Read-LinkedPackages',
    'Get-ThirdPartySource', 'Get-LicenseFiles', 'Get-LicenseIds', 'Get-ThirdParty', 'Format-ThirdPartyIndex', 'Read-ThirdPartyIndex', 'Test-ThirdParty',
    'Read-CargoLock', 'Get-VendorSource', 'Format-VendorConfig', 'Format-VendorJsonString', 'Format-VendorChecksum', 'Read-VendorChecksum',
    'Get-VendorIgnore', 'Get-VendorTreeCommand', 'Get-VendorFileHash', 'Test-VendorFiles', 'Test-VendorShape')
# The vendored sources (section "vendored sources" of gate.ps1, tools\vendor.ps1): the gate's check
# above, and the steps of the script that compose what it writes (its cargo calls aside).
$script:CatchScript = '..\crates\hbs_gate\catch-clauses.ps1'
$script:ScriptFunctions = @{ 'gate.ps1' = $script:GateFunctions; 'third-party.ps1' = @('Write-ThirdParty')
    'vendor.ps1' = @('Invoke-SourceGit', 'Read-GitEntries', 'Get-GitBlobId', 'Get-CopiedFiles', 'Get-LinkedBytes', 'Get-VendorContent')
    $script:CatchScript = @('Find-CrowdedTry') }
foreach ($scriptName in @('gate.ps1', 'third-party.ps1', 'vendor.ps1', $script:CatchScript)) {
    $gateTokens = $null
    $gateErrors = $null
    $gateAst = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot $scriptName), [ref]$gateTokens, [ref]$gateErrors)
    if (@($gateErrors).Count -gt 0) { throw "tools\$scriptName does not parse: $(@($gateErrors)[0].Message)" }
    foreach ($gateFunction in $script:ScriptFunctions[$scriptName]) {
        $definitions = @($gateAst.FindAll({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -ceq $gateFunction }, $true))
        if ($definitions.Count -ne 1) { throw "tools\$scriptName defines $gateFunction $($definitions.Count) time(s); the self-tests use its one definition" }
        . ([scriptblock]::Create($definitions[0].Extent.Text))
    }
}
# The C runtime check of ops\package-app.ps1 (REV-CRT): its reader of the PE import tables and its
# names of the DLLs of the VC++ runtime and the UCRT, defined here from their one text there.
$packageAst = [Management.Automation.Language.Parser]::ParseFile((Join-Path $script:Repo 'ops\package-app.ps1'), [ref]$gateTokens, [ref]$gateErrors)
if (@($gateErrors).Count -gt 0) { throw "ops\package-app.ps1 does not parse: $(@($gateErrors)[0].Message)" }
foreach ($packageFunction in @('Get-PeImports', 'Test-RuntimeDll')) {
    $definitions = @($packageAst.FindAll({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -ceq $packageFunction }, $true))
    if ($definitions.Count -ne 1) { throw "ops\package-app.ps1 defines $packageFunction $($definitions.Count) time(s); the self-tests use its one definition" }
    . ([scriptblock]::Create($definitions[0].Extent.Text))
}

# ---- helpers --------------------------------------------------------------------------------

function Write-Text([string]$Path, [string]$Text) {
    $dir = Split-Path -Parent $Path
    if ($dir) { [void][IO.Directory]::CreateDirectory($dir) }
    [IO.File]::WriteAllText($Path, $Text.Replace("`r`n", "`n"), $script:Utf8)
}

function Add-Text([string]$Path, [string]$Text) {
    Write-Text $Path ([IO.File]::ReadAllText($Path) + $Text)
}

function Copy-Tree([string]$From, [string]$To) {
    foreach ($file in [IO.Directory]::GetFiles($From, '*', [IO.SearchOption]::AllDirectories)) {
        $target = $To + $file.Substring($From.Length)
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy($file, $target)
    }
}

# Appended to every case's name, folder and log while the list cases run a second time
# (Test-ListCases, on a template from a source with other policy lists).
$script:RunTag = ''

# The tree of tools\gate.cmd that Test-GateCmd builds (Repo, Exe, Trap); the gate cases run their
# faulty trees through it as well (Test-SameThroughCmd). Empty until then.
$script:GateCmd = $null

function Record([string]$Name, [bool]$Ok, [string]$Detail = '') {
    $Name = $Name + $script:RunTag
    if ($Ok) {
        $script:Passed.Add($Name)
        Write-Host "[test-gate] ok   $Name"
    } else {
        $script:Failed.Add("$Name -- $Detail")
        Write-Host "[test-gate] FAIL $Name -- $Detail"
    }
}

function Invoke-Native([string]$Program, [string[]]$Arguments, [string]$LogName) {
    # PowerShell 5.1 turns redirected native stderr into error records; collect them as text and
    # judge by the exit code.
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $lines = @(& $Program @Arguments 2>&1 | ForEach-Object {
            if ($_ -is [Management.Automation.ErrorRecord]) { $_.Exception.Message } else { $_.ToString() }
        })
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    $text = $lines -join "`n"
    if ($LogName) { Write-Text (Join-Path $script:Logs $LogName) ($text + "`n") }
    return [pscustomobject]@{ Code = $code; Text = $text }
}

function Invoke-FixtureGit([string]$Repo, [string[]]$Arguments) {
    $top = Invoke-Native 'git' @('-C', $Repo, 'rev-parse', '--show-toplevel') ''
    if ($top.Code -ne 0 -or [IO.Path]::GetFullPath($top.Text.Trim()).TrimEnd('\') -ne [IO.Path]::GetFullPath($Repo).TrimEnd('\')) {
        throw "Refusing git $($Arguments -join ' '): $Repo is not its own repository (top level: $($top.Text))."
    }
    $result = Invoke-Native 'git' (@('-C', $Repo, '-c', 'user.name=gate-selftest', '-c', 'user.email=gate-selftest@example.invalid') + $Arguments) ''
    if ($result.Code -ne 0) { throw "git $($Arguments -join ' ') failed in ${Repo}: $($result.Text)" }
    return $result.Text
}

function New-FixtureRepo([string]$Dir, [string]$Branch = 'main') {
    [void][IO.Directory]::CreateDirectory($Dir)
    $init = Invoke-Native 'git' @('init', '-q', '-b', $Branch, $Dir) ''
    if ($init.Code -ne 0) { throw "git init failed in ${Dir}: $($init.Text)" }
    [void](Invoke-FixtureGit $Dir @('config', 'core.autocrlf', 'false'))
}

function Invoke-FixtureCargo([string]$Dir, [string[]]$Arguments) {
    Push-Location -LiteralPath $Dir
    try {
        [void](Invoke-HbsCargo -Arguments $Arguments -LockDir (Join-Path $Dir '.git\hbs-build-tokens') -Worktree $Dir -Capture)
    } finally { Pop-Location }
}

# ---- fixture policy -------------------------------------------------------------------------
# A fixture's policy is hand-made here and never copied from the repository's tools\policy\. The
# self-tests check the gate, the scanner and the scripts; whether they pass must not depend on the
# names the repository's lists hold, which the contract packages and the lead change as planned
# work (S1-T2). Hand-made: layers.json, names.json, wire-fields.txt, wire-keys.txt, clippy-pure.toml
# and the clippy.toml files it must match. Copied from the repository: the code under test and the
# configuration below. Test-ListCases runs a second time from a source whose lists differ from
# the repository's, and must pass the same.
# The native gate hbs-gate.exe, which tools\gate.ps1 builds from its tree and runs for the stages
# inputs, toolchain, paths and format, is code under test too: its sources and its catch clause
# script are copied; its Cargo.toml and Cargo.lock are hand-made (Write-NativeGateCrate).
$script:NativeGateFiles = @(@(Get-ChildItem -LiteralPath (Join-Path $script:Repo 'crates\hbs_gate\src') -Filter '*.rs' | Sort-Object Name |
    ForEach-Object { 'crates\hbs_gate\src\' + $_.Name }) + @('crates\hbs_gate\catch-clauses.ps1'))
$script:CopiedFiles = @(@('tools\gate.ps1', 'tools\cargo.ps1', 'tools\lib\RustScan.cs', 'tools\lib\tokens.ps1', 'tools\lib\TokenNative.cs',
    'tools\lib\links.ps1', 'deny.toml', 'rustfmt.toml', '.gitattributes') + $script:NativeGateFiles)

# Layer policy for the fixture crates (format: tools\README.md, "Layer policy"). The API rules
# carry the entries the scanner cases and the gate cases use.
$script:FixtureLayersJson = @'
{
  "about": ["Fixture layer policy of tools/test-gate.ps1: hand-made for the fixture crates, not the repository's tools/policy/layers.json."],
  "version": 1,
  "sets": {
    "pure": ["hbs_text", "hbs_schema", "hbs_script", "hbs_catalog"],
    "pure_data": ["hbs_text", "hbs_schema", "hbs_script", "hbs_catalog"],
    "spawn": ["hbs_rpc", "hbs_testkit"],
    "tool": []
  },
  "pureOrder": [["hbs_text"], ["hbs_schema"], ["hbs_script", "hbs_catalog"]],
  "layers": {
    "pure": { "gpui": "none" },
    "io": { "gpui": "none" },
    "model": { "gpui": "gpui" },
    "ui": { "gpui": "all" },
    "exe": { "gpui": "none" },
    "dev": { "gpui": "none" }
  },
  "crates": {
    "hbs_text": { "layer": "pure" },
    "hbs_schema": { "layer": "pure" },
    "hbs_script": { "layer": "pure" },
    "hbs_catalog": { "layer": "pure" },
    "hbs_rpc": { "layer": "io", "deps": [] },
    "hbs_wire": { "layer": "io", "deps": ["@pure_data"] },
    "hbs_files": { "layer": "io", "deps": ["@pure_data"] },
    "hbs_link": { "layer": "io", "deps": ["@pure", "hbs_rpc", "hbs_wire"] },
    "hbs_cli": { "layer": "exe", "deps": ["@pure", "hbs_rpc", "hbs_wire", "hbs_files", "hbs_link"] },
    "hbs_ui": { "layer": "ui", "deps": [] },
    "hbs_shell": { "layer": "ui", "deps": ["hbs_ui"] },
    "hbs_testkit": { "layer": "dev", "deps": [] }
  },
  "devOnly": ["hbs_testkit"],
  "pureDevExternal": ["proptest"],
  "zed": {
    "source": "^git\\+https://github\\.com/zed-industries/zed(?:\\.git)?(?:[?#]|$)",
    "direct": ["gpui", "gpui_platform"]
  },
  "reach": [
    { "rule": "fixture rule: hbs_link is linked only by hbs_cli", "to": ["hbs_link"], "onlyFrom": ["hbs_cli"] }
  ],
  "integrationTests": { "max": 1, "exempt": [] },
  "api": [
    {
      "name": "pure", "appliesTo": ["@pure"], "except": [], "moduleImports": "forbid", "ffi": "forbid", "pathAttr": "forbid",
      "paths": [
        "std::fs", "std::net", "std::process", "std::thread", "std::env", "std::os", "std::path",
        "std::backtrace", "std::arch", "core::arch",
        "std::time::Instant", "std::time::SystemTime", "std::time::UNIX_EPOCH",
        "std::io::stdin", "std::io::stdout", "std::io::stderr", "std::io::Stdin", "std::io::Stdout", "std::io::Stderr",
        "std::io::_print", "std::io::_eprint"
      ],
      "macros": ["print", "println", "eprint", "eprintln", "dbg", "include", "asm", "global_asm", "naked_asm"],
      "idents": []
    },
    {
      "name": "spawn", "appliesTo": ["*"], "except": ["@spawn"], "moduleImports": "resolve", "ffi": "allow",
      "paths": ["std::process::Command"],
      "macros": [],
      "idents": ["CreateProcessA", "CreateProcessW", "CreateProcessAsUserW", "ShellExecuteW", "ShellExecuteExW", "WinExec"]
    },
    {
      "name": "ffi", "appliesTo": ["*"], "except": ["@pure", "@spawn", "hbs_transport"], "moduleImports": "resolve", "ffi": "forbid",
      "paths": [], "macros": [], "idents": []
    },
    {
      "name": "device", "appliesTo": ["*"], "except": ["@pure", "hbs_transport", "hbs_testkit"], "moduleImports": "resolve", "ffi": "allow",
      "paths": ["std::net", "windows::Win32::Devices", "windows::Win32::Networking", "windows::Win32::System::LibraryLoader"],
      "macros": [],
      "idents": ["LoadLibraryW", "GetProcAddress", "SetCommState", "GetCommState", "HidD_GetAttributes", "WSAStartup"]
    },
    {
      "name": "knowledge", "appliesTo": ["hbs_knowledge_mcp"], "except": [], "moduleImports": "resolve", "ffi": "allow",
      "paths": [
        "std::process", "hbs_rpc::LaunchSpec", "hbs_rpc::run", "hbs_rpc::connect", "std::net",
        "std::fs::write", "std::fs::OpenOptions", "std::fs::File::create", "std::fs::soft_link", "std::fs::remove_file"
      ],
      "macros": [],
      "idents": []
    },
    {
      "name": "invoke-path", "appliesTo": ["*"], "except": ["hbs_link", "hbs_wire"], "moduleImports": "resolve", "ffi": "allow", "testsFolder": "skip",
      "paths": ["hbs_wire::device::Invoke"],
      "macros": [],
      "idents": ["into_parts"]
    },
    {
      "name": "one-text-doors", "appliesTo": ["*"], "except": ["hbs_schema", "hbs_link"], "moduleImports": "resolve", "ffi": "allow", "testsFolder": "skip",
      "paths": ["hbs_schema::language::LocalizedText::same", "hbs_schema::language::LocalizedText::from"],
      "macros": [],
      "idents": []
    }
  ],
  "testBins": { "map": {} }
}
'@

# Banned terms (names.json): a name stored hex-encoded and matched in any letter case (the way the
# repository stores the old runner's name), an identifier, a citation form written as a regex,
# two Hangul words (U+C2DC U+D5D8, U+B0B1 U+B9D0) and the stage-stub marker. Also the subset
# marker with its stage-end crate, and a proof pack (its id, type, unit and command, written as
# the repository writes demo's). None of them occurs in the copied files.
$script:FixtureNames = [pscustomobject]@{
    Name = 'zephyrprobe'
    Identifier = 'ProbeOldKey'
    IdentifierWhy = 'fixture identifier'
    CitationWhy = 'fixture citation form'
    Phrase = ([string][char]0xC2DC) + [char]0xD5D8 + ' ' + [char]0xB0B1 + [char]0xB9D0
    PhraseWhy = 'fixture phrase of two words'
    Marker = 'ProbeStageStub'
    Subset = 'ProbeSubset'
    SubsetCrate = 'hbs_link'
    Pack = 'probepack'
    PackType = 'probepack.gauge'
    PackUnit = 'zrpm'
    PackCommand = 'spin_probe'
}

function Get-FixtureNamesJson {
    $n = $script:FixtureNames
    $hex = -join @($script:Utf8.GetBytes($n.Name) | ForEach-Object { $_.ToString('x2') })
    # JSON escapes keep the file ASCII; the gate reads the Hangul words back.
    $phrase = -join @($n.Phrase.ToCharArray() | ForEach-Object { if ([int]$_ -lt 128) { [string]$_ } else { '\u{0:X4}' -f [int]$_ } })
    return @"
{
  "about": ["Fixture name list of tools/test-gate.ps1: hand-made terms, not the repository's tools/policy/names.json."],
  "exempt": ["tools/policy/names.json"],
  "terms": [
    { "hex": "$hex", "case": "insensitive", "why": "fixture name stored as hex" },
    { "text": "$($n.Identifier)", "case": "sensitive", "why": "$($n.IdentifierWhy)" },
    { "regex": "(?<![A-Za-z0-9_])probe ?cite ?0[1-5](?![0-9])", "case": "insensitive", "why": "$($n.CitationWhy)" },
    { "text": "$phrase", "case": "sensitive", "why": "$($n.PhraseWhy)" }
  ],
  "stageStubMarker": "$($n.Marker)",
  "subsetMarker": { "name": "$($n.Subset)", "stageEndCrates": ["$($n.SubsetCrate)"], "why": "fixture subset marker" },
  "proofPack": {
    "pack": "$($n.Pack)",
    "why": "fixture proof pack",
    "places": ["crates/*/src/**", "packs/**", "fixtures/s2/packs/std/**"],
    "except": ["crates/*/src/fixtures/**"],
    "terms": [
      { "regex": "$($n.Pack)\\.gauge", "case": "sensitive", "why": "fixture pack type" },
      { "regex": "(?<![A-Za-z0-9_])$($n.Pack)(?![A-Za-z0-9_])", "case": "sensitive", "why": "fixture pack id" },
      { "regex": "(?<![A-Za-z0-9_])$($n.PackUnit)(?![A-Za-z0-9_])", "case": "sensitive", "why": "fixture pack unit" },
      { "text": "$($n.PackCommand)", "case": "sensitive", "why": "fixture pack command" }
    ]
  }
}
"@
}

function Get-FixtureClippy {
    # The root clippy.toml, tools/policy/clippy-pure.toml and the copy for crates that may spawn
    # processes, related as the gate requires (tools\README.md, "Clippy, spawn" and "Clippy,
    # pure"): the same lines outside the block, and the pure-ban block keeps every spawn-ban
    # entry. Every entry must resolve on the toolchain (a warning fails the clippy stage).
    $head = @(
        "# Fixture clippy configuration of tools/test-gate.ps1: hand-made, not the repository's clippy.toml."
        'allow-unwrap-in-tests = true'
        'allow-expect-in-tests = true'
        'allow-dbg-in-tests = true'
        'allow-unwrap-in-consts = false'
        'allow-expect-in-consts = false'
    )
    $spawnWhy = 'reason = "fixture: spawning processes happens only in hbs_rpc"'
    $pureWhy = 'reason = "fixture: pure crates do no IO, read no clock and start no threads"'
    $spawnMethods = @('new', 'spawn', 'output', 'status' | ForEach-Object { "    { path = `"std::process::Command::$_`", $spawnWhy }," })
    $spawnTypes = @("    { path = `"std::process::Command`", $spawnWhy },")
    $pureMethods = @('std::process::exit', 'std::fs::read', 'std::thread::spawn', 'std::time::Instant::now', 'std::time::SystemTime::now', 'std::env::var' |
        ForEach-Object { "    { path = `"$_`", $pureWhy }," })
    $pureTypes = @('std::fs::File', 'std::process::Child' | ForEach-Object { "    { path = `"$_`", $pureWhy }," })
    $pureMacros = @('std::print', 'std::println', 'std::eprintln', 'std::dbg' | ForEach-Object { "    { path = `"$_`", $pureWhy }," })
    $root = $head + @('# BEGIN spawn-ban (fixture)', 'disallowed-methods = [') + $spawnMethods + @(']', 'disallowed-types = [') + $spawnTypes + @(']', '# END spawn-ban')
    $pure = $head + @('# BEGIN pure-ban (fixture)', 'disallowed-methods = [') + $spawnMethods + $pureMethods + @(']', 'disallowed-types = [') + $spawnTypes + $pureTypes +
        @(']', 'disallowed-macros = [') + $pureMacros + @(']', '# END pure-ban')
    return [pscustomobject]@{ Root = ($root -join "`n") + "`n"; Pure = ($pure -join "`n") + "`n"; Spawn = ($head -join "`n") + "`n" }
}

function Write-FixturePolicy([string]$Dir) {
    $clippy = Get-FixtureClippy
    Write-Text (Join-Path $Dir 'tools\policy\layers.json') $script:FixtureLayersJson
    Write-Text (Join-Path $Dir 'tools\policy\names.json') (Get-FixtureNamesJson)
    Write-Text (Join-Path $Dir 'tools\policy\wire-fields.txt') "# Fixture wire field names of tools/test-gate.ps1 (hand-made, not the repository's list).`nprobe_field`n"
    Write-Text (Join-Path $Dir 'tools\policy\wire-keys.txt') "# Fixture wire key names of tools/test-gate.ps1 (hand-made, not the repository's list); cases add names and exceptions.`n"
    Write-Text (Join-Path $Dir 'tools\policy\clippy-pure.toml') $clippy.Pure
    Write-Text (Join-Path $Dir 'clippy.toml') $clippy.Root
    Write-Text (Join-Path $Dir 'crates\hbs_rpc\clippy.toml') $clippy.Spawn
}

function New-OtherListsSource {
    # A stand-in for the repository after planned list changes: the files a template copies, and
    # tools\policy\ lists whose content differs from the repository's. Names are added to both
    # wire lists (as the contract package of a protocol bundle and the lead will add them), the
    # wire-keys.txt exceptions are taken out, and names.json and layers.json hold other names. A
    # template made from here equals one made from the repository, so the list cases must pass
    # unchanged. Had a template copied a list, they would not: 'id' in wire-fields.txt refuses the
    # free word "id", the extra key names change the counted names, the term "Fixture" is in every
    # fixture crate, and the layer policy below has no reach or API rule entries.
    $dir = Join-Path $script:Root 'other-lists-source'
    foreach ($relative in $script:CopiedFiles) {
        $target = Join-Path $dir $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    $policy = Join-Path $dir 'tools\policy'
    $fields = [IO.File]::ReadAllText((Join-Path $script:Repo 'tools\policy\wire-fields.txt'), $script:Utf8)
    $added = @('id') + @(1..16 | ForEach-Object { 'other_field_{0:D2}' -f $_ })
    Write-Text (Join-Path $policy 'wire-fields.txt') ($fields.TrimEnd("`r", "`n") + "`n" + ($added -join "`n") + "`n")
    $keys = @([IO.File]::ReadAllText((Join-Path $script:Repo 'tools\policy\wire-keys.txt'), $script:Utf8) -split "`n" |
        ForEach-Object { if ($_ -match '^\s*except\s') { '# taken out: ' + $_ } else { $_ } })
    Write-Text (Join-Path $policy 'wire-keys.txt') (($keys -join "`n").TrimEnd("`r", "`n") + "`nkind`nstatus`n")
    Write-Text (Join-Path $policy 'names.json') ("{`n  `"exempt`": [`"tools/policy/names.json`"],`n" +
        "  `"terms`": [ { `"text`": `"Fixture`", `"case`": `"sensitive`", `"why`": `"other list`" } ],`n  `"stageStubMarker`": `"OtherStageStub`"`n}`n")
    $layers = $script:FixtureLayersJson | ConvertFrom-Json
    $layers.reach = @()
    foreach ($spec in $layers.api) { $spec.paths = @(); $spec.macros = @(); $spec.idents = @() }
    [void]$layers.crates.PSObject.Properties.Remove('hbs_files')
    $layers.testBins.map | Add-Member -NotePropertyName 'hbs_text' -NotePropertyValue @('hbs_other')
    Write-Text (Join-Path $policy 'layers.json') (($layers | ConvertTo-Json -Depth 10) + "`n")
    $same = @(foreach ($name in @('wire-fields.txt', 'wire-keys.txt', 'names.json', 'layers.json')) {
        if ([string]::Equals([IO.File]::ReadAllText((Join-Path $policy $name)), [IO.File]::ReadAllText((Join-Path $script:Repo "tools\policy\$name")), [StringComparison]::Ordinal)) { $name }
    })
    Record 'other-lists-differ-from-the-repository' ($same.Count -eq 0) "these lists of $dir equal the repository's: $($same -join ', ')"
    return $dir
}

# ---- fixture workspace ----------------------------------------------------------------------

$script:Crates = [ordered]@{
    hbs_text = @{ Deps = @(); Lib = @'
//! Fixture pure crate (tier 0).
pub fn text_len(text: &str) -> usize {
    text.len()
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_bytes() {
        assert_eq!(super::text_len("ab"), 2);
    }
}
'@ }
    hbs_schema = @{ Deps = @('hbs_text'); Lib = @'
//! Fixture pure crate (tier 1).
pub fn width(text: &str) -> usize {
    hbs_text::text_len(text) + 1
}
'@ }
    hbs_script = @{ Deps = @('hbs_text'); Lib = @'
//! Fixture pure crate (tier 2).
pub fn lines(text: &str) -> usize {
    hbs_text::text_len(text)
}
'@ }
    hbs_catalog = @{ Deps = @('hbs_schema'); Lib = @'
//! Fixture pure crate (tier 2).
pub fn entries(text: &str) -> usize {
    hbs_schema::width(text)
}
'@ }
    hbs_rpc = @{ Deps = @(); Lib = @'
//! Fixture IO crate that may spawn processes.
pub fn run_status(program: &str) -> bool {
    std::process::Command::new(program).status().is_ok()
}
'@ }
    hbs_wire = @{ Deps = @('hbs_text'); Lib = @'
//! Fixture wire crate: wire field names may appear here.
pub const PROBE_FIELD: &str = "probe_field";
'@ }
    hbs_link = @{ Deps = @('hbs_rpc', 'hbs_wire'); Lib = @'
//! Fixture IO crate.
pub use hbs_rpc::run_status;

pub fn field_len() -> usize {
    hbs_wire::PROBE_FIELD.len()
}
'@ }
}

$script:PureCrates = @('hbs_text', 'hbs_schema', 'hbs_script', 'hbs_catalog')

# .cargo\config.toml as tools\vendor.ps1 writes it for a lock without git sources (section "vendored
# sources" of gate.ps1, Format-VendorConfig), written out by hand: the fixtures' lock names no
# external package, or only crates.io ones from vendor\.
$script:FixtureCargoConfig = @'
# Written by tools\vendor.ps1 from Cargo.lock; the gate checks that it is this text (tools\README.md,
# "Vendored sources"). Cargo takes every external package from vendor\ and never uses the network
# (ADR 0055). No build jobs here: a plain cargo build takes cargo's default for the PC. The gate,
# and tools\cargo.ps1 and tools\cargo.cmd in the multi-worktree arrangement, pass "-j 4" themselves.
# The C runtime of an MSVC target is linked statically: no executable imports the DLLs of the
# VC++ runtime or the UCRT, so the app folder runs without the VC++ Redistributable (REV-CRT).
[net]
offline = true

[target.'cfg(target_env = "msvc")']
rustflags = ["-C", "target-feature=+crt-static"]

[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"

'@
$script:FixtureCargoConfig = $script:FixtureCargoConfig.Replace("`r`n", "`n").TrimEnd("`n") + "`n"

# vendor\.gitignore as tools\vendor.ps1 writes it (Get-VendorIgnore), by hand.
$script:FixtureVendorIgnore = "# Written by tools\vendor.ps1. The package sources below this folder are kept as cargo vendor copies`n" +
    "# them: no ignore rule of the repository applies to them (tools\README.md, `"Vendored sources`").`n!*`n"
$script:EmptySha = 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'

function Get-Sha256Hex([byte[]]$Bytes) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($sha.ComputeHash($Bytes)).Replace('-', '').ToLowerInvariant() } finally { $sha.Dispose() }
}

function Write-FixturePackage([string]$Dir, [string]$Folder, $Files, [string]$Package, $Links = @{}) {
    # A package folder vendor\$Folder\ in the tree $Dir as tools\vendor.ps1 lays one out, made by
    # hand: $Files (path -> text, written as UTF-8) and .cargo-checksum.json written out here, the
    # SHA-256 of each file in ordinal order of the paths, the files that were links of git ($Links,
    # path -> repository path) and the package checksum $Package ('' for null). The paths hold no
    # character JSON escapes.
    $paths = [string[]]@($Files.Keys)
    [Array]::Sort($paths, [StringComparer]::Ordinal)
    $entries = @()
    foreach ($path in $paths) {
        $bytes = $script:Utf8.GetBytes([string]$Files[$path])
        Write-Bytes (Join-Path $Dir "vendor\$Folder\$($path.Replace('/', '\'))") $bytes
        $entries += '"' + $path + '":"' + (Get-Sha256Hex $bytes) + '"'
    }
    $text = '{"files":{' + ($entries -join ',') + '}'
    $linkPaths = [string[]]@($Links.Keys)
    [Array]::Sort($linkPaths, [StringComparer]::Ordinal)
    if ($linkPaths.Count -gt 0) { $text += ',"links":{' + (@($linkPaths | ForEach-Object { '"' + $_ + '":"' + $Links[$_] + '"' }) -join ',') + '}' }
    $tail = 'null'
    if ($Package.Length -gt 0) { $tail = '"' + $Package + '"' }
    Write-Bytes (Join-Path $Dir "vendor\$Folder\.cargo-checksum.json") $script:Utf8.GetBytes($text + ',"package":' + $tail + '}')
}

function Write-CrateManifest([string]$Dir, [string]$Name, [string[]]$Deps, [string]$Extra = '') {
    $lines = @('[package]', "name = `"$Name`"", 'version = "0.1.0"', 'edition = "2024"', 'publish = false', '', '[dependencies]')
    $lines += @($Deps | ForEach-Object { $_ + ' = { path = "../' + $_ + '" }' })
    $lines += @('', '[lints]', 'workspace = true')
    Write-Text (Join-Path $Dir "crates\$Name\Cargo.toml") (($lines -join "`n") + "`n" + $Extra)
}

function Write-WorkspaceManifest([string]$Dir, [string[]]$Members) {
    $list = ($Members | ForEach-Object { '    "crates/' + $_ + '",' }) -join "`n"
    Write-Text (Join-Path $Dir 'Cargo.toml') @"
[workspace]
resolver = "3"
members = [
$list
]
exclude = ["extern"]

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
dbg_macro = "deny"
todo = "deny"
"@
}

function Write-NativeGateCrate([string]$Dir) {
    # The manifest and the lock of the copied crates\hbs_gate, by hand: a workspace of its own
    # inside the fixture's tree (its own [workspace] table), so that the fixture's workspace, its
    # layer policy and its scans stay those of the fixture crates. tools\gate.ps1 builds it with
    # --manifest-path, as it builds the repository's member hbs_gate, and CARGO_MANIFEST_DIR names
    # the fixture's tree as the gate's own (its catch clause script). Its target\ is ignored.
    Write-Text (Join-Path $Dir 'crates\hbs_gate\Cargo.toml') (@('[package]', 'name = "hbs_gate"', 'version = "0.1.0"', 'edition = "2024"',
        'rust-version = "1.98.1"', 'publish = false', '', '[[bin]]', 'name = "hbs-gate"', 'path = "src/main.rs"', '', '[workspace]', '') -join "`n")
    Write-Text (Join-Path $Dir 'crates\hbs_gate\Cargo.lock') (@('# This file is automatically @generated by Cargo.', '# It is not intended for manual editing.',
        'version = 4', '', '[[package]]', 'name = "hbs_gate"', 'version = "0.1.0"', '') -join "`n")
}

function New-Template([string]$Name, [string]$Source) {
    # The code under test and the configuration from $Source (the repository, or a stand-in for
    # it); the policy is the fixture's own (Write-FixturePolicy).
    $dir = Join-Path $script:Root $Name
    foreach ($relative in $script:CopiedFiles) {
        $target = Join-Path $dir $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $Source $relative), $target)
    }
    Write-NativeGateCrate $dir
    Write-FixturePolicy $dir
    Write-Text (Join-Path $dir '.gitignore') "target/`n"
    # The fixture's lock names no external package: .cargo\config.toml is the text tools\vendor.ps1
    # writes for no git source (written out here by hand; the gate's vendor stage compares).
    Write-Text (Join-Path $dir '.cargo\config.toml') $script:FixtureCargoConfig
    Write-WorkspaceManifest $dir @($script:Crates.Keys)
    foreach ($name in $script:Crates.Keys) {
        Write-CrateManifest $dir $name $script:Crates[$name].Deps
        Write-Text (Join-Path $dir "crates\$name\src\lib.rs") $script:Crates[$name].Lib
    }
    # Pure crates carry the per-crate clippy lists (design 11 rule 1).
    foreach ($name in $script:PureCrates) {
        [IO.File]::Copy((Join-Path $dir 'tools\policy\clippy-pure.toml'), (Join-Path $dir "crates\$name\clippy.toml"))
    }
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Invoke-FixtureCargo $dir @('fmt', '--all')
    New-FixtureRepo $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'fixture base'))
    $script:Base = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    $script:Template = $dir
}

function Format-Case([string]$Dir) {
    Invoke-FixtureCargo $Dir @('fmt', '--all')
}

function New-Case([string]$Name) {
    $dir = Join-Path $script:Root ('case-' + $Name + $script:RunTag)
    Copy-Tree $script:Template $dir
    return $dir
}

function Add-FixtureModules([string]$Dir) {
    # Fixture modules as the stage-1 contracts lay them out (S1-C plan C-2): hbs_text and
    # hbs_schema have a feature "fixtures" that declares src/fixtures/; hbs_schema's forwards to
    # hbs_text's, its fixture code calls hbs_text's, and its tests/ call both. names.rs has a
    # field, an argument and a variable named fixtures, which are not paths.
    Write-CrateManifest $Dir 'hbs_text' @() "`n[features]`nfixtures = []`n"
    Add-Text (Join-Path $Dir 'crates\hbs_text\src\lib.rs') "`n#[cfg(feature = `"fixtures`")]`npub mod fixtures;`n"
    Write-Text (Join-Path $Dir 'crates\hbs_text\src\fixtures\mod.rs') "//! Fixture values (tests only).`npub fn sample() -> usize {`n    3`n}`n"
    Write-CrateManifest $Dir 'hbs_schema' @('hbs_text') ("`n[features]`nfixtures = [`"hbs_text/fixtures`"]`n" +
        "`n[dev-dependencies]`nhbs_text = { path = `"../hbs_text`", features = [`"fixtures`"] }`n")
    Add-Text (Join-Path $Dir 'crates\hbs_schema\src\lib.rs') "`n#[cfg(feature = `"fixtures`")]`npub mod fixtures;`n`npub mod names;`n"
    Write-Text (Join-Path $Dir 'crates\hbs_schema\src\fixtures\mod.rs') "//! Fixture values (tests only).`npub fn wide() -> usize {`n    hbs_text::fixtures::sample() + 1`n}`n"
    Write-Text (Join-Path $Dir 'crates\hbs_schema\src\names.rs') @'
//! The word fixtures as a field, an argument and a variable.
pub struct Suite {
    pub fixtures: usize,
}

pub fn count(fixtures: &[u8]) -> usize {
    let suite = Suite {
        fixtures: fixtures.len(),
    };
    suite.fixtures
}

pub fn total(items: &[u8]) -> usize {
    let fixtures = items.len();
    Suite { fixtures }.fixtures
}
'@
    Write-Text (Join-Path $Dir 'crates\hbs_schema\tests\schema.rs') @'
#[test]
fn fixtures_are_reachable_from_tests() {
    assert_eq!(hbs_text::fixtures::sample(), 3);
    assert_eq!(hbs_schema::fixtures::wide(), 4);
    assert_eq!(hbs_schema::names::count(&[1, 2]), 2);
}
'@
    Invoke-FixtureCargo $Dir @('generate-lockfile', '--offline')
}

function Get-ProtectedChanges([string]$Dir) {
    $paths = @((Invoke-FixtureGit $Dir @('status', '--porcelain', '--untracked-files=all', '--no-renames')) -split "`n" |
        Where-Object { $_.Length -gt 3 } | ForEach-Object { $_.Substring(3).Trim('"') })
    $protected = '(?i)^(?:(?:.*/)?Cargo\.toml|Cargo\.lock|deny\.toml|rust-toolchain\.toml|rustfmt\.toml|(?:.*/)?clippy\.toml|\.cargo/.*|tools/.*|ops/.*|AGENTS\.md|CLAUDE\.md|\.gitattributes|docs/(?:process|design|adr)/.*)$'
    return @($paths | Where-Object { $_ -match $protected })
}

function Write-Scope([string]$Dir, [string[]]$Lines, [switch]$Permissive) {
    $all = @($Lines)
    if ($Permissive) {
        $all = @("base $script:Base", 'path **') + @(Get-ProtectedChanges $Dir | ForEach-Object { "protected $_" }) + $all
    }
    $path = Join-Path $Dir 'target\scope.txt'
    Write-Text $path (($all -join "`n") + "`n")
    return $path
}

function Invoke-FixtureGate([string]$Name, [string]$Dir, [string[]]$GateArguments) {
    $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $Dir 'tools\gate.ps1')) + $GateArguments + @('-Tree', $Dir)
    return Invoke-Native 'powershell.exe' $arguments ($Name + $script:RunTag + '.log')
}

function Assert-GateFail([string]$Name, $Result, [string]$Stage, [string[]]$Patterns) {
    $last = @($Result.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })[-1]
    $ok = $Result.Code -ne 0 -and $last -match ('^\[gate\] FAIL \[' + [regex]::Escape($Stage) + '\]')
    foreach ($pattern in $Patterns) { if ($Result.Text -notmatch $pattern) { $ok = $false } }
    Record $Name $ok "expected FAIL [$Stage] matching '$($Patterns -join "' and '")'; exit=$($Result.Code); last line: $last (log: logs\$Name$($script:RunTag).log)"
}

function Get-FailLines([string]$Text) {
    # The FAIL line of a gate run and the detail lines just above it.
    $lines = @($Text -split '\r?\n' | Where-Object { $_.StartsWith('[gate]', [StringComparison]::Ordinal) })
    $at = $lines.Count - 1
    while ($at -gt 0 -and $lines[$at - 1].StartsWith('[gate]   ', [StringComparison]::Ordinal)) { $at-- }
    if ($lines.Count -eq 0) { return ,@() }
    return ,@($lines[$at..($lines.Count - 1)])
}

function Test-SameThroughCmd([string]$Name, $Result, [string]$Dir, [string[]]$GateArguments, [hashtable]$Environment = @{}, [switch]$Masked) {
    # The faulty tree of a gate case through tools\gate.cmd of the cmd.exe fixture (Test-GateCmd),
    # with -Tree: the same exit code 1 and the same FAIL line, with the same details above it
    # (ADR 0069, decision 5). -Masked: tools\gate.ps1 printed a banned term in the details as '?'
    # characters, which hbs-gate.exe does not do until the scans move (E-2); then only their number.
    if ($null -eq $script:GateCmd) { Record "$Name-through-gate-cmd" $false 'the gate.cmd fixture of Test-GateCmd is missing'; return }
    $line = 'tools\gate.cmd'
    foreach ($argument in @($GateArguments) + @('-Tree', $Dir)) {
        if ($argument.StartsWith('-', [StringComparison]::Ordinal)) { $line += ' ' + $argument } else { $line += ' "' + $argument + '"' }
    }
    $run = Invoke-CmdLine ($line + ' 2>&1') $script:GateCmd.Repo $Environment ($Name + '-through-gate-cmd' + $script:RunTag + '.log')
    $ps = Get-FailLines $Result.Text
    $cmd = Get-FailLines $run.Text
    $ok = $Result.Code -eq 1 -and $run.Code -eq 1 -and $ps.Count -gt 0 -and $ps.Count -eq $cmd.Count -and $ps[-1].StartsWith('[gate] FAIL [', [StringComparison]::Ordinal)
    if ($ok -and $Masked) { $ok = [string]::Equals($ps[-1], $cmd[-1], [StringComparison]::Ordinal) }
    elseif ($ok) { $ok = Test-SameList $cmd $ps }
    Record "$Name-through-gate-cmd" $ok "gate.ps1 (exit $($Result.Code)): $($ps -join ' | '); gate.cmd (exit $($run.Code)): $($cmd -join ' | ')"
}

function Assert-GateFailBoth([string]$Name, [string]$Dir, [string[]]$GateArguments, [string]$Stage, [string[]]$Patterns, [hashtable]$Environment = @{}, [switch]$Masked) {
    # A gate case of a stage that runs in hbs-gate.exe: through tools\gate.ps1 as every case, then
    # the same faulty tree through tools\gate.cmd.
    $result = Invoke-FixtureGate $Name $Dir $GateArguments
    Assert-GateFail $Name $result $Stage $Patterns
    Test-SameThroughCmd $Name $result $Dir $GateArguments $Environment -Masked:$Masked
}

function Get-LineOf([string]$Path, [string]$Needle) {
    # The number of the first line of $Path that holds $Needle (compared ordinally), or 0.
    $lines = [IO.File]::ReadAllLines($Path)
    for ($i = 0; $i -lt $lines.Length; $i++) { if ($lines[$i].IndexOf($Needle, [StringComparison]::Ordinal) -ge 0) { return $i + 1 } }
    return 0
}

function Get-CargoCommands([string]$Text) {
    # The clippy and test commands a gate run started.
    return @($Text -split '\r?\n' | Where-Object { $_ -match '^> cargo (clippy|test) ' })
}

function Assert-GatePass([string]$Name, $Result, [string[]]$Patterns = @()) {
    $last = @($Result.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })[-1]
    $ok = $Result.Code -eq 0 -and $last -match '^\[gate\] PASS \('
    foreach ($pattern in $Patterns) { if ($Result.Text -notmatch $pattern) { $ok = $false } }
    Record $Name $ok "expected PASS matching '$($Patterns -join "' and '")'; exit=$($Result.Code); last line: $last (log: logs\$Name$($script:RunTag).log)"
}

# ---- unit tests: Rust scanner ---------------------------------------------------------------

function New-RuleFromPolicy([string]$Name) {
    # The rules of the fixture policy (hand-made above), not of the repository's layers.json.
    $spec = @(($script:FixtureLayersJson | ConvertFrom-Json).api | Where-Object { $_.name -eq $Name })[0]
    $rule = New-Object HbsGate.ApiRule
    $rule.Name = $Name
    $rule.Paths = [string[]]@($spec.paths)
    $rule.Macros = [string[]]@($spec.macros)
    $rule.Idents = [string[]]@($spec.idents)
    $rule.ForbidModuleImports = ([string]$spec.moduleImports -eq 'forbid')
    $rule.ForbidFfi = ([string]$spec.ffi -eq 'forbid')
    $rule.ForbidPathAttr = ($spec.PSObject.Properties['pathAttr'] -and [string]$spec.pathAttr -eq 'forbid')
    return $rule
}

function Test-Scanner {
    $rules = @{}
    foreach ($name in @('pure', 'spawn', 'ffi', 'device', 'knowledge')) { $rules[$name] = New-RuleFromPolicy $name }
    # Each case: rule, expected finding pattern ('' = no finding), source, and optionally a pattern
    # that no finding may match.
    $moduleNotName = 'is used as a name'
    $cases = @(
        ,@('pure', 'imports std::fs \(forbidden', 'use std::fs as f;')
        ,@('pure', 'imports std::fs::File', 'use std::{collections::BTreeMap, fs::File};')
        ,@('pure', 'imports module std,', "use std as s;`nfn a() { let _ = s::fs::read(`"x`"); }")
        ,@('pure', 'imports module std,', 'extern crate std as s;')
        ,@('pure', 'imports module std::time,', "use std::time;`nfn a() -> time::Duration { time::Duration::ZERO }")
        ,@('pure', 'imports module std::time,', 'use std::{time::{self as t}};')
        ,@('pure', 'glob import std::time::\*', 'use std::time::*;')
        ,@('pure', 'imports module std::io,', 'use std::io::{self, Write};')
        ,@('pure', 'uses std::time::Instant::now', 'fn a() { let _ = std::time::Instant::now(); }')
        ,@('pure', 'uses std::time::SystemTime', 'fn a() { let _ = ::std::time::SystemTime::now(); }')
        ,@('pure', 'module path std is not followed by an item', 'macro_rules! m { ($x:ident) => { std::$x::read("a") }; }', $moduleNotName)
        ,@('pure', 'module path std is not followed by an item', 'fn a() { m!(std); }', $moduleNotName)
        ,@('pure', 'module path std::time is not followed by an item', 'fn a() { m!(std::time); }', $moduleNotName)
        ,@('pure', 'forbidden macro println!', 'fn a() { println!("x"); }')
        ,@('pure', 'forbidden macro eprintln!', 'fn a() { std::eprintln!("x"); }')
        ,@('pure', 'forbidden macro dbg!', 'fn a() -> u8 { dbg!(1) }')
        ,@('pure', 'extern block', 'unsafe extern "C" { fn f(); }')
        ,@('pure', 'attribute #\[path\]', "#[path = `"../x.rs`"]`nmod x;")
        ,@('pure', 'forbidden macro include!', 'include!("x.rs");')
        ,@('pure', 'uses std::path::PathBuf', 'fn a() -> std::path::PathBuf { std::path::PathBuf::new() }')
        ,@('pure', 'uses core::arch', 'fn a() -> u64 { unsafe { core::arch::x86_64::_rdtsc() } }')
        ,@('pure', 'uses std::thread::spawn', 'fn a() { std::thread::spawn(|| ()); }')
        ,@('pure', 'uses std::env::var', 'fn a() { let _ = std::env::var("X"); }')
        ,@('pure', 'uses std::fs::read', "fn f<'a>(s: &'a str) -> &'a str { let _x = 'a'; let _y = b'`"'; s }`nfn g() { let _ = std::fs::read(`"x`"); }")
        # Review forms B1-B6: precise capturing, a use token in a macro matcher, range bounds,
        # a renamed include or println, macros named through metavariables, cfg_attr path,
        # an attribute key from a metavariable, roots handed to a macro after '!' or '.'.
        ,@('pure', 'uses std::time::Instant::now', 'pub fn started() -> impl Sized + use<> { std::time::Instant::now() }')
        ,@('pure', 'uses std::fs::read', "macro_rules! m { (use) => { std::fs::read(`"x`") }; }")
        ,@('pure', 'uses std::process::id', 'pub fn pid() -> u32 { (..std::process::id()).end }')
        ,@('pure', 'uses std::time::Instant::now', 'pub fn t() -> std::ops::RangeTo<impl Sized> { ..std::time::Instant::now() }')
        ,@('pure', 'imports std::include \(forbidden', "use std::include as inc;`ninc!(`"extra.inc`");")
        ,@('pure', 'imports std::println \(forbidden', "use std::{println as say};`npub fn a() { say!(`"x`"); }")
        ,@('pure', 'macro invoked through a metavariable', "macro_rules! call { (`$m:ident) => { `$m!(`"x.inc`") }; }`ncall!(include);")
        ,@('pure', 'macro invoked through a metavariable', "macro_rules! call { (`$(`$m:ident)*) => { `$(`$m)*!(`"x.inc`") }; }`ncall!(include);")
        ,@('pure', 'attribute #\[path\]', "#[cfg_attr(all(), path = `"hidden.inc`")]`nmod hidden;")
        ,@('pure', 'attribute key \$k comes from a macro metavariable', "macro_rules! m { (`$k:ident) => { #[`$k = `"hidden.inc`"] mod hidden; }; }`nm!(path);")
        ,@('pure', 'module path std is not followed by an item', "macro_rules! alias { (`$a:ident ! `$b:ident) => { use `$a::`$b as fsys; }; }`nalias!(std ! fs);`npub fn e() -> bool { fsys::metadata(`"x`").is_ok() }", $moduleNotName)
        ,@('pure', 'module path std is not followed by an item', "macro_rules! imp { (. `$a:ident) => { use `$a as s; }; }`nimp!(.std);`npub fn e() -> bool { s::env::current_dir().is_ok() }", $moduleNotName)
        # The words as names (variable, field, argument, member): the finding says to rename.
        ,@('pure', 'core is used as a name \(variable, field, argument or member\); in pure crates the word core cannot be a name, because the scan reads it as a module path \(this one can reach forbidden core::.*rename it', 'pub struct Engine { core: u8 }', 'is not followed by an item|alloc|std')
        ,@('pure', 'std is used as a name .*the word std cannot be a name.*can reach forbidden std::fs\); rename it', 'fn f(std: u8) -> u8 { std + 1 }', 'is not followed by an item|alloc|core')
        ,@('pure', 'core is used as a name', "fn f(e: &Engine) -> u8 { let core = e.core; self.core + core }", 'is not followed by an item')
        ,@('pure', 'core is used as a name', 'fn t(engine: &Engine) { assert_eq!(engine.core, 1); }', 'is not followed by an item')
        ,@('pure', 'std is used as a name', 'fn s() -> Settings { Settings { std: true } }', 'is not followed by an item')
        # No forbidden path starts with alloc, so alloc as a name is not refused.
        ,@('pure', '', "pub struct Heap { alloc: u8 }`nfn f(alloc: u8) -> u8 { alloc }`nfn g(h: &Heap) -> u8 { h.alloc }")
        ,@('pure', '', "use std::time::Duration;`nuse std::collections::BTreeMap;`nuse std::io::Write;`nfn a() -> std::fmt::Result { Ok(()) }")
        ,@('pure', '', "// std::fs::read`n/* use std::fs; /* nested */ */`nfn a() { let _s = `"std::fs::read`"; let _r = r#`"use std::fs;`"#; let _c = '`"'; }")
        ,@('pure', '', "struct Instant;`nfn a() -> Instant { Instant }")
        ,@('pure', '', "fn process(x: u8) -> u8 { x }`nthread_local! { static X: u8 = 0; }")
        ,@('pure', '', "#[cfg(feature = `"std`")]`nextern crate alloc;`nuse core::fmt;`nuse std::fmt::Write as _;`nfn a(v: &[u8]) -> std::io::Result<usize> { let r = 0..v.len(); let _ = v.iter().map(|x| x.count_ones()).sum::<u32>(); Ok(r.end) }")
        ,@('spawn', 'uses std::process::Command::new', 'fn a() { std::process::Command::new("x"); }')
        ,@('spawn', 'uses std::process::Command::new', "use std::process;`nfn a() { process::Command::new(`"x`"); }")
        ,@('spawn', 'imports std::process::Command', 'use std::process::Command as C;')
        ,@('spawn', 'glob import std::process::\*', 'use std::process::*;')
        ,@('spawn', 'uses std::process::Command::new', "use std::{process::{self as p}};`nfn a() { p::Command::new(`"x`"); }")
        ,@('spawn', 'uses std::process::Command::new', 'fn a() { <std::process::Command>::new("x"); }')
        ,@('spawn', 'forbidden identifier CreateProcessW', 'fn a() { unsafe { CreateProcessW() }; }')
        # Review forms S1-S5: crate:: and self:: prefixes, range bound, precise capturing, a
        # module that re-exports std::process.
        ,@('spawn', 'uses std::process::Command::new', "use std::process;`npub fn a() { let _ = crate::process::Command::new(`"x`"); }")
        ,@('spawn', 'uses std::process::Command::new', "use std::process;`npub fn a() { let _ = self::process::Command::new(`"x`"); }")
        ,@('spawn', 'uses std::process::Command::new', 'pub fn a() { let _ = (..std::process::Command::new("x")).end; }')
        ,@('spawn', 'uses std::process::Command::new', 'pub fn a() -> impl Sized + use<> { std::process::Command::new("x") }')
        ,@('spawn', 'uses std::process::Command::new', "mod sys { pub use std::process; }`npub fn a() { let _ = sys::process::Command::new(`"x`"); }")
        ,@('spawn', '', "use std::process::ExitCode;`nfn main() -> ExitCode { let x = Probe; x.process(); std::process::exit(0) }")
        # S6: the C runtime's process functions through an extern block.
        ,@('ffi', 'extern block', "unsafe extern `"C`" { fn system(c: *const i8) -> i32; }")
        ,@('ffi', 'attribute #\[link_name\]', "#[cfg_attr(windows, link_name = `"x`")]`nfn f() {}")
        ,@('ffi', '', "#[unsafe(no_mangle)]`npub extern `"C`" fn exported() {}`nfn a(f: unsafe extern `"system`" fn()) { let _ = f; }")
        ,@('device', 'uses std::net::TcpStream::connect', 'pub fn a() { let _ = std::net::TcpStream::connect("192.0.2.1:9"); }')
        ,@('device', 'uses windows::Win32::System::LibraryLoader::LoadLibraryW', "use windows::Win32::System as sys;`npub fn a() { let _ = sys::LibraryLoader::LoadLibraryW(); }")
        ,@('device', 'imports windows::Win32::Devices::Communication', 'use windows::Win32::Devices::Communication::{GetCommState as g};')
        ,@('device', 'glob import windows::Win32::\*', 'use windows::Win32::*;')
        ,@('device', 'forbidden identifier GetProcAddress', 'fn a() { unsafe { GetProcAddress() }; }')
        ,@('device', '', "use windows::Win32::System::Threading::GetCurrentProcess;`nfn a() -> bool { std::fs::read(`"x`").is_ok() }")
        ,@('knowledge', 'uses std::fs::File::create', "use std::fs::File;`nfn a() { let _ = File::create(`"x`"); }")
        ,@('knowledge', 'uses std::fs::File::create', 'fn a() { let _ = <std::fs::File>::create("x"); }')
        ,@('knowledge', 'imports std::net::TcpStream', 'use std::net::TcpStream;')
        ,@('knowledge', 'uses std::fs::write', "use std::fs;`nfn a() { let _ = fs::write(`"x`", b`"y`"); }")
        # Review forms K1-K4 and launching through hbs_rpc.
        ,@('knowledge', 'uses std::fs::write', "use std::fs;`npub fn a() { let _ = crate::fs::write(`"x`", b`"y`"); }")
        ,@('knowledge', 'uses std::net::TcpStream::connect', 'pub fn a() { let _ = (..std::net::TcpStream::connect("192.0.2.1:1")).end; }')
        ,@('knowledge', 'uses std::fs::soft_link', 'pub fn a() { let _ = std::fs::soft_link("a", "b"); }')
        ,@('knowledge', 'uses std::fs::write', "mod sys { pub use std::fs; }`npub fn a() { let _ = sys::fs::write(`"x`", b`"y`"); }")
        ,@('knowledge', 'uses hbs_rpc::LaunchSpec::new', "use hbs_rpc as r;`npub fn a() { let _ = r::LaunchSpec::new(`"x`"); }")
        ,@('knowledge', 'uses hbs_rpc::connect', 'pub async fn a(s: Spec) { let _ = hbs_rpc::connect(s).await; }')
        ,@('knowledge', '', 'fn a() -> String { std::fs::read_to_string("x").unwrap_or_default() }')
    )
    $index = 0
    foreach ($case in $cases) {
        $index++
        $findings = @([HbsGate.RustApi]::Check([string[]]@('case.rs'), [string[]]@($case[2]), $rules[$case[0]]))
        $text = ($findings | ForEach-Object { $_.ToString() }) -join ' | '
        if ($case[1] -eq '') {
            Record ("scanner-$index-$($case[0])-clean") ($findings.Count -eq 0) "expected no finding, got: $text"
        } else {
            $avoid = ''
            if ($case.Count -gt 3) { $avoid = $case[3] }
            Record ("scanner-$index-$($case[0])") ($text -match $case[1] -and ($avoid -eq '' -or $text -notmatch $avoid)) "expected '$($case[1])' and no '$avoid', got: $text"
        }
    }

    # Module sources of a crate in crates/x: #[path] and include! name .rs files inside the crate,
    # so neither a file outside the repository nor one elsewhere in it.
    $sources = @(
        ,@('#\[path\] names "\.\./\.\./\.\./\.\./beside/old\.rs" \(outside the repository\)', "#[path = `"../../../../beside/old.rs`"]`npub mod old;")
        ,@('#\[path\] names "\.\./\.\./\.\./attic/old\.rs" \(attic/old\.rs\)', "#[path = `"../../../attic/old.rs`"]`npub mod old;")
        ,@('#\[path\] names "\.\./\.\./y\.rs" \(crates/y\.rs\)', "#[cfg_attr(test, path = `"../../y.rs`")]`nmod y;")
        ,@('#\[path\] names "hidden\.inc" \(crates/x/src/hidden\.inc\)', "#[path = `"hidden.inc`"]`nmod hidden;")
        ,@('#\[path\] value is not a string literal', "macro_rules! m { (`$p:literal) => { #[path = `$p] mod m; }; }")
        ,@('attribute key \$k comes from a macro metavariable', "macro_rules! m { (`$k:ident) => { #[`$k = `"../../../../beside/old.rs`"] mod m; }; }")
        ,@('include! names "gen\.in"', 'include!("gen.in");')
        ,@('include! names "\.\./\.\./\.\./\.\./beside/old\.rs" \(outside the repository\)', 'include!("../../../../beside/old.rs");')
        ,@('include! argument is not a single string literal', 'include!(concat!("../../../../beside/", "old.rs"));')
        ,@('imports std::include as inc', "use std::include as inc;`ninc!(`"../../../../beside/old.rs`");")
        ,@('', "#[cfg(test)]`n#[path = `"lib_tests.rs`"]`nmod tests;`n#[path = `"../tests/support/b.rs`"]`nmod b;`ninclude!(`"parts/table.rs`");`npub const DATA: &str = include_str!(`"../../../docs/x.md`");")
    )
    $index = 0
    foreach ($case in $sources) {
        $index++
        $findings = @([HbsGate.RustApi]::Sources([string[]]@('crates/x/src/lib.rs'), [string[]]@($case[1]), 'crates/x'))
        $text = ($findings | ForEach-Object { $_.ToString() }) -join ' | '
        if ($case[0] -eq '') {
            Record "sources-$index-clean" ($findings.Count -eq 0) "expected no finding, got: $text"
        } else {
            Record "sources-$index" ($text -match $case[0]) "expected '$($case[0])', got: $text"
        }
    }

    $wire = "const A: &str = `"probe_field`";`nconst B: &str = r#`"{`"probe_field`": 1}`"#;`nconst C: &str = `"{\`"probe_field\`":1}`";`nconst D: &str = `"probe_field_x`";`n// `"probe_field`"`n"
    $found = @([HbsGate.RustApi]::WireFields('w.rs', $wire, [string[]]@('probe_field'), [string[]]@()) | ForEach-Object { $_.Line })
    Record 'scanner-wire-fields' (($found -join ',') -eq '1,2,3') "expected findings on lines 1,2,3, got: $($found -join ',')"

    # Wire keys (wire-keys.txt): only the JSON key form. Lines 1-4 and 11-12 are free words or
    # quotes that are not keys; 5-9 are keys (raw, escaped, spaced, an escaped line break, a key
    # in a macro); 10 is a wire-fields.txt name; 13 is a key in a comment.
    $keysText = @(
        'const A: &str = "id";'
        'const B: &str = "type";'
        'const C: &str = "say \"value\" here";'
        'const D: &str = "{\"id_x\":1}";'
        'const E: &str = r#"{"id": 1}"#;'
        'const F: &str = "{\"value\":2}";'
        'const G: &str = "{\"type\" : 3}";'
        'const H: &str = "{\"id\"\n:4}";'
        'fn i() { keys!("value": 1); }'
        'const J: &str = "probe_field";'
        'fn k() { m!("id"::x, "type"); }'
        'const L: &str = "{\"id\", 1}";'
        '// {"id": 1}'
    ) -join "`n"
    $findings = @([HbsGate.RustApi]::WireFields('w.rs', $keysText, [string[]]@('probe_field'), [string[]]@('id', 'type', 'value')))
    $found = @($findings | ForEach-Object { $_.Line })
    Record 'scanner-wire-keys-only-as-keys' (($found -join ',') -eq '5,6,7,8,9,10') "expected findings on lines 5,6,7,8,9,10, got: $($found -join ',')"
    $text = ($findings | ForEach-Object { $_.ToString() }) -join ' | '
    Record 'scanner-wire-keys-messages' ($text -match 'w\.rs:5: wire field name "id" as a JSON key in a string literal' -and
        $text -match 'w\.rs:9: wire field name "value" as a JSON key \(a string literal followed by .:.\)' -and
        $text -match 'w\.rs:10: wire field name "probe_field" in a string literal') $text

    # Fixture paths: each case is an expected finding pattern ('' = no finding) and a source of a
    # file outside tests/ and src/fixtures/.
    $fixtureCases = @(
        ,@('uses hbs_plan::fixtures::runnable_pass outside tests/ and src/fixtures/', 'fn a() { hbs_plan::fixtures::runnable_pass(); }')
        ,@('uses ::hbs_plan::fixtures::runnable_pass', 'fn a() { ::hbs_plan::fixtures::runnable_pass(); }')
        ,@('imports hbs_plan::fixtures outside', 'use hbs_plan::fixtures as fx;')
        ,@('imports hbs_plan::fixtures outside', 'use hbs_plan::{fixtures::{self as f}};')
        ,@('imports super::fixtures::\* outside', 'use super::fixtures::*;')
        ,@('w\.rs:2: \[fixtures\] uses p::fixtures::x', "use hbs_plan as p;`nfn a() { p::fixtures::x(); }")
        ,@('w\.rs:2: \[fixtures\] uses c::fixtures::x', "use crate as c;`nfn a() { c::fixtures::x(); }")
        ,@('uses crate::fixtures::x', 'fn a() { crate::fixtures::x(); }')
        ,@('uses self::fixtures::x', 'fn a() { self::fixtures::x(); }')
        ,@('uses super::super::fixtures::x', 'fn a() { super::super::fixtures::x(); }')
        ,@('w\.rs:5: \[fixtures\] uses fixtures::wide', "#[cfg(test)]`nmod tests {`n    use super::*;`n    #[test]`n    fn t() { assert_eq!(fixtures::wide(), 4); }`n}")
        ,@('uses \$crate::fixtures::x', 'macro_rules! m { () => { $crate::fixtures::x() }; }')
        ,@('uses \$c::fixtures::x', 'macro_rules! m { ($c:ident) => { $c::fixtures::x() }; }')
        ,@('uses hbs_plan::fixtures outside', 'fn a() { m!(hbs_plan::fixtures); }')
        ,@('uses hbs_plan::fixtures::X', 'fn a() -> <hbs_plan::fixtures::X as T>::Y { y() }')
        ,@('', "#[cfg(feature = `"fixtures`")]`npub mod fixtures;")
        ,@('', 'fn a(fixtures: &[u8]) -> usize { let copy = fixtures; fixtures.len() + copy.len() }')
        ,@('', "struct S { fixtures: u8 }`nfn b(s: &S) -> u8 { s.fixtures }`nfn c(fixtures: u8) -> S { S { fixtures } }")
        ,@('', 'fn d() { assert_eq!(fixtures.len(), 1); Self::fixtures(); Kind::fixtures::<u8>(); }')
        ,@('', "// crate::fixtures::x()`nconst S: &str = `"hbs_plan::fixtures::x`";`nfn e() { fixtures!(); }")
    )
    $index = 0
    foreach ($case in $fixtureCases) {
        $index++
        $findings = @([HbsGate.RustApi]::FixturePaths([string[]]@('w.rs'), [string[]]@($case[1])))
        $text = ($findings | ForEach-Object { $_.ToString() }) -join ' | '
        if ($case[0] -eq '') {
            Record "fixtures-$index-clean" ($findings.Count -eq 0) "expected no finding, got: $text"
        } else {
            Record "fixtures-$index" ($findings.Count -eq 1 -and $text -match $case[0]) "expected one finding '$($case[0])', got: $text"
        }
    }

    # Test code for the proof-pack scan (TestModules): one crate, roots lib.rs, main.rs and
    # src/bin/tool.rs. Files reached only through #[cfg(test)] or #[cfg(all(.., test, ..))]
    # module declarations are test code as a whole: by name.rs below a mod-rs file, below a
    # folder named after a non-mod-rs file (a.rs), below inline modules, by name/mod.rs, by
    # #[path] (from the file's folder, also in a non-mod-rs file), below a test file, from a bin
    # root, in other letter case. Not: a file also declared without the attribute (both.rs), a
    # file both forms name (dup), cfg(any(test, ..)) and cfg(not(test)), a file nothing
    # declares, the decoy a/side.rs.
    $crate = [ordered]@{
        'crates/x/src/lib.rs' = @'
pub mod a;
#[cfg(test)]
mod cases;
#[cfg(all(test, windows))]
mod win;
#[cfg(any(test, feature = "x"))]
mod any;
#[cfg(not(test))]
mod not;
#[cfg(test)]
#[path = "extra/helper.rs"]
mod helper;
mod both;
#[cfg(test)]
mod dup;
#[cfg(test)]
mod Upper;
#[cfg(test)]
mod tests {
    // MARK_TESTS
    mod deep;
}
#[cfg(test)]
pub(crate) mod visible { /* MARK_VISIBLE */ }
#[cfg(test)]
mod after {} // MARK_AFTER
#[cfg(test)]
fn helper_fn() { /* MARK_FN */ }
mod plain {
    // MARK_PLAIN
    #[cfg(test)]
    #[allow(dead_code)]
    mod inner { /* MARK_INNER */ }
    #[cfg(test)]
    mod nested;
}
macro_rules! m { () => { #[cfg(test)] mod generated { /* MARK_MACRO */ } }; }
'@
        'crates/x/src/main.rs' = "#[cfg(test)]`nmod both;`n#[cfg(test)]`nmod only_main;`nfn main() {}`n"
        'crates/x/src/bin/tool.rs' = "#[cfg(test)]`nmod tool_tests;`nfn main() {}`n"
        'crates/x/src/bin/tool_tests.rs' = ''
        'crates/x/src/a.rs' = "#[cfg(test)]`nmod t;`nmod u;`nmod inl {`n    #[cfg(test)]`n    mod z;`n}`n#[cfg(test)]`n#[path = `"side.rs`"]`nmod side;`n"
        'crates/x/src/a/t.rs' = ''
        'crates/x/src/a/u.rs' = ''
        'crates/x/src/a/inl/z.rs' = ''
        'crates/x/src/a/side.rs' = ''
        'crates/x/src/side.rs' = ''
        'crates/x/src/cases.rs' = "mod inner;`n"
        'crates/x/src/cases/inner.rs' = ''
        'crates/x/src/win/mod.rs' = ''
        'crates/x/src/any.rs' = ''
        'crates/x/src/not.rs' = ''
        'crates/x/src/extra/helper.rs' = ''
        'crates/x/src/both.rs' = ''
        'crates/x/src/only_main.rs' = ''
        'crates/x/src/dup.rs' = ''
        'crates/x/src/dup/mod.rs' = ''
        'crates/x/src/upper.rs' = ''
        'crates/x/src/tests/deep.rs' = ''
        'crates/x/src/plain/nested.rs' = ''
        'crates/x/src/orphan.rs' = ''
    }
    $codes = [HbsGate.RustApi]::TestModules([string[]]@($crate.Keys), [string[]]@($crate.Values), [string[]]@('crates/x/src/lib.rs', 'crates/x/src/main.rs', 'crates/x/src/bin/tool.rs'))
    $whole = @($crate.Keys | Where-Object { $codes[$_].WholeFile } | ForEach-Object { $_.Substring('crates/x/src/'.Length) })
    $expected = @('bin/tool_tests.rs', 'a/t.rs', 'a/inl/z.rs', 'side.rs', 'cases.rs', 'cases/inner.rs', 'win/mod.rs', 'extra/helper.rs', 'only_main.rs', 'upper.rs', 'tests/deep.rs', 'plain/nested.rs')
    Record 'test-modules-whole-files' (($whole -join ', ') -ceq ($expected -join ', ')) "expected $($expected -join ', '); got $($whole -join ', ')"
    $lib = [string]$crate['crates/x/src/lib.rs']
    $covered = @(foreach ($mark in @('MARK_TESTS', 'MARK_VISIBLE', 'MARK_AFTER', 'MARK_FN', 'MARK_PLAIN', 'MARK_INNER', 'MARK_MACRO')) {
        if ($codes['crates/x/src/lib.rs'].Covers($lib.IndexOf($mark, [StringComparison]::Ordinal))) { $mark }
    })
    Record 'test-modules-inline-ranges' (($covered -join ', ') -ceq 'MARK_TESTS, MARK_VISIBLE, MARK_INNER') "expected MARK_TESTS, MARK_VISIBLE, MARK_INNER covered; got $($covered -join ', ')"
    # A range runs from the item's first attribute to its closing brace: the attribute line is
    # inside, the line before it and the text after the brace are not.
    $start = $lib.IndexOf("#[cfg(test)]`nmod tests", [StringComparison]::Ordinal)
    $close = $lib.IndexOf("`n}", $start, [StringComparison]::Ordinal) + 1
    $code = $codes['crates/x/src/lib.rs']
    $end = $close + 1
    $got = @(foreach ($range in $code.Ranges) { '{0}..{1}' -f $range[0], $range[1] }) -join ' '
    Record 'test-modules-range-bounds' ($code.Covers($start) -and $code.Covers($close) -and -not $code.Covers($start - 1) -and -not $code.Covers($end)) (
        "expected $start..$end covered (end excluded); got $got")
}

# ---- unit tests: PowerShell catch clauses (gate.ps1 format stage) ---------------------------
# Hand-written scripts for the rule of the format stage (gate.ps1, section "PowerShell catch
# clauses"): no try with more than two catch clauses in a .ps1 file under tools\ or ops\. The
# texts are written in double quotes inside, so each line is one single-quoted string here.
$script:CatchScripts = [ordered]@{
    # Three clauses: the form that ran a wrong clause in lib\tokens.ps1 until TOK.
    Three = @(
        'function Read-Kind([string]$Path) {'
        '    try { Get-Item -LiteralPath $Path }'
        '    catch [System.IO.IOException] { "io" }'
        '    catch [System.UnauthorizedAccessException] { "denied" }'
        '    catch { "other" }'
        '}')
    Two = @(
        'function Read-Kind([string]$Path) {'
        '    try { Get-Item -LiteralPath $Path }'
        '    catch [System.IO.IOException] { "io" }'
        '    catch { "other" }'
        '}')
    # The form the rule asks for: one clause that sorts by type with -is.
    OneWithIs = @(
        'function Read-Kind([string]$Path) {'
        '    try { Get-Item -LiteralPath $Path } catch {'
        '        if ($_.Exception -is [System.IO.IOException]) { "io" }'
        '        elseif ($_.Exception -is [System.UnauthorizedAccessException]) { "denied" }'
        '        elseif ($_.Exception -is [System.FormatException]) { "format" }'
        '        else { throw }'
        '    }'
        '}')
    # Two clauses that name four types: clauses count, not types.
    SeveralTypes = @(
        'try { Get-Item "x" }'
        'catch [System.IO.IOException], [System.UnauthorizedAccessException], [System.FormatException] { "typed" }'
        'catch { "other" }')
    # Tries inside tries, each with two clauses or fewer: six catch words inside the outer try,
    # which a count of the text would refuse.
    NestedAccepted = @(
        'try {'
        '    try { Get-Item "a" } catch [System.IO.IOException] { "io" } catch { "inner" }'
        '} catch [System.UnauthorizedAccessException] {'
        '    try { Get-Item "b" } catch [System.FormatException] { "format" } catch { "inner" }'
        '} catch {'
        '    try { Get-Item "c" } finally { "done" }'
        '}')
    # Inner tries with four (line 3, in the try block) and three clauses (line 5, in the catch
    # block) inside an outer try with one clause, in a function.
    NestedRejected = @(
        'function Invoke-Outer {'
        '    try {'
        '        try { Get-Item "a" } catch [System.IO.IOException] { "io" } catch [System.FormatException] { "format" } catch [System.ArgumentException] { "argument" } catch { "inner" }'
        '    } catch {'
        '        try {'
        '            Get-Item "b"'
        '        } catch [System.IO.IOException] {'
        '            "io"'
        '        } catch [System.UnauthorizedAccessException] {'
        '            "denied"'
        '        } catch {'
        '            "other"'
        '        }'
        '    }'
        '}')
    # An outer try with three clauses around an inner one with two.
    OuterRejected = @(
        'try {'
        '    try { Get-Item "a" } catch [System.IO.IOException] { "io" } catch { "inner" }'
        '} catch [System.UnauthorizedAccessException] { "denied" } catch [System.FormatException] { "format" } catch { "other" }')
    # Three clauses in a script block inside a function inside a function (line 4).
    ScriptBlock = @(
        'function Get-Reader {'
        '    function Read-Inner {'
        '        $block = {'
        '            try { 1 } catch [System.IO.IOException] { 2 } catch [System.FormatException] { 3 } catch { 4 }'
        '        }'
        '        & $block'
        '    }'
        '    Read-Inner'
        '}')
    # The words of a try with three clauses in comments, strings and arguments: no try.
    WordsOnly = @(
        '# try { 1 } catch [System.IO.IOException] { 2 } catch [System.FormatException] { 3 } catch { 4 }'
        '<# try { 1 } catch [A] { 2 } catch [B] { 3 } catch { 4 } #>'
        '$single = ''try { 1 } catch [A] { 2 } catch [B] { 3 } catch { 4 }'''
        '$double = "try { 1 } catch [A] { 2 } catch [B] { 3 } catch { 4 }"'
        '$here = @'''
        'try { 1 } catch [A] { 2 } catch [B] { 3 } catch { 4 }'
        '''@'
        'Write-Output try catch catch catch')
    # A try without a catch or finally block (line 4): one parse error.
    OneParseError = @(
        'function Broken {'
        '    try {'
        '        "x"'
        '    }'
        '}')
    # The same without the closing brace of the function: two parse errors, the first on line 4.
    TwoParseErrors = @(
        'function Broken {'
        '    try {'
        '        "x"'
        '    }')
}

function Get-CatchScript([string]$Name) { return ((@($script:CatchScripts[$Name]) -join "`n") + "`n") }

# The start of the gate's line for a try with $Count clauses at $Line of $Path (a regex).
function Get-CrowdedTryPattern([string]$Path, [int]$Line, [int]$Count) {
    return ('^' + [regex]::Escape("${Path}:${Line}: try with $Count catch clauses, more than two: Windows PowerShell 5.1 runs a wrong one once it has compiled the function"))
}

function Test-CatchClauseCases {
    # Find-CrowdedTry (defined above from crates\hbs_gate\catch-clauses.ps1) on each script: exactly the problems
    # listed, with path, line and count.
    $parsed = ', so the catch clauses of its try statements cannot be counted$'
    $cases = @(
        ,@('Three', 'tools/three.ps1', @(Get-CrowdedTryPattern 'tools/three.ps1' 2 3))
        ,@('Two', 'tools/two.ps1', @())
        ,@('OneWithIs', 'tools/one.ps1', @())
        ,@('SeveralTypes', 'tools/types.ps1', @())
        ,@('NestedAccepted', 'ops/nested.ps1', @())
        ,@('NestedRejected', 'ops/nested.ps1', @((Get-CrowdedTryPattern 'ops/nested.ps1' 3 4), (Get-CrowdedTryPattern 'ops/nested.ps1' 5 3)))
        ,@('OuterRejected', 'ops/outer.ps1', @(Get-CrowdedTryPattern 'ops/outer.ps1' 1 3))
        ,@('ScriptBlock', 'tools/lib/block.ps1', @(Get-CrowdedTryPattern 'tools/lib/block.ps1' 4 3))
        ,@('WordsOnly', 'tools/words.ps1', @())
        ,@('OneParseError', 'tools/broken.ps1', @('^' + [regex]::Escape('tools/broken.ps1:4: does not parse as PowerShell (The Try statement is missing its Catch or Finally block)') + $parsed))
        ,@('TwoParseErrors', 'tools/broken.ps1', @('^' + [regex]::Escape('tools/broken.ps1:4: does not parse as PowerShell (The Try statement is missing its Catch or Finally block and 1 more parse error(s))') + $parsed))
    )
    foreach ($case in $cases) {
        $found = @(Find-CrowdedTry $case[1] (Get-CatchScript $case[0]))
        Test-SameErrors ('catch-clauses-' + $case[0].ToLowerInvariant()) ([pscustomobject]@{ Errors = $found }) ([string[]]$case[2])
    }
    # The nested rejections come in the order of the text.
    $found = @(Find-CrowdedTry 'ops/nested.ps1' (Get-CatchScript 'NestedRejected'))
    Record 'catch-clauses-in-text-order' ($found.Count -eq 2 -and $found[0] -match ':3: ' -and $found[1] -match ':5: ') ($found -join ' | ')

    # Which files the rule covers (.ps1 files under tools/ and ops/ in any letter case) is decided
    # in hbs-gate.exe and tested there (cargo test -p hbs_gate, format::tests).

    # The script as hbs-gate.exe starts it (powershell.exe -File, in the tree, with tree paths):
    # one line per problem with the index of its path, in the order of the paths and the text,
    # then the line with the number of paths read; exit code 0. A path it cannot read is no
    # answer (exit code not 0), never "checked".
    $dir = Join-Path $script:Root 'catch-script'
    Write-Text (Join-Path $dir 'tools\fine.ps1') (Get-CatchScript 'NestedAccepted')
    Write-Text (Join-Path $dir 'ops\lib\nested.ps1') (Get-CatchScript 'NestedRejected')
    Write-Text (Join-Path $dir 'tools\three.ps1') (Get-CatchScript 'Three')
    $script = Join-Path $script:Repo 'crates\hbs_gate\catch-clauses.ps1'
    Push-Location -LiteralPath $dir
    try {
        $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script, 'tools/fine.ps1', 'ops/lib/nested.ps1', 'tools/three.ps1') 'catch-script.log'
        $missing = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script, 'tools/fine.ps1', 'tools/absent.ps1') 'catch-script-missing.log'
    } finally { Pop-Location }
    $lines = @($run.Text -split "`n" | Where-Object { $_.Length -gt 0 })
    $expected = @(("problem`t1`t" + (Get-CrowdedTryPattern 'ops/lib/nested.ps1' 3 4).Substring(1)), ("problem`t1`t" + (Get-CrowdedTryPattern 'ops/lib/nested.ps1' 5 3).Substring(1)),
        ("problem`t2`t" + (Get-CrowdedTryPattern 'tools/three.ps1' 2 3).Substring(1)), "checked`t3")
    $ok = $run.Code -eq 0 -and $lines.Count -eq $expected.Count
    for ($k = 0; $ok -and $k -lt $lines.Count; $k++) {
        if ($k -eq $lines.Count - 1) { $ok = [string]::Equals($lines[$k], $expected[$k], [StringComparison]::Ordinal) }
        else { $ok = $lines[$k].StartsWith([regex]::Unescape($expected[$k]), [StringComparison]::Ordinal) }
    }
    Record 'catch-clauses-script-lines' $ok "exit $($run.Code): $($run.Text)"
    Record 'catch-clauses-script-unreadable-is-no-answer' ($missing.Code -ne 0 -and $missing.Text -notmatch '(?m)^checked') "exit $($missing.Code): $($missing.Text)"

    # This repository's own scripts under tools\ and ops\ hold no such try and all parse (the
    # gate's format stage checks the same on every full run; TOK took out the one there was).
    $scripts = @(foreach ($folder in @('tools', 'ops')) {
        foreach ($file in [IO.Directory]::GetFiles((Join-Path $script:Repo $folder), '*.ps1', [IO.SearchOption]::AllDirectories)) {
            if ($file -notmatch '\.ps1$') { continue }
            $file.Substring($script:Repo.Length + 1).Replace('\', '/')
        }
    })
    $problems = @(foreach ($relative in $scripts) { Find-CrowdedTry $relative ([IO.File]::ReadAllText((Join-Path $script:Repo $relative), $script:Utf8)) })
    $absent = @(@('tools/gate.ps1', 'tools/lib/tokens.ps1', 'ops/env.ps1') | Where-Object { [Array]::IndexOf([string[]]$scripts, $_) -lt 0 })
    Record 'catch-clauses-this-repository' ($absent.Count -eq 0 -and $problems.Count -eq 0) (
        "$($scripts.Count) script(s) [$($scripts -join ', ')], not covered: [$($absent -join ', ')]; $($problems -join ' | ')")
}

# ---- unit tests: build tokens ---------------------------------------------------------------

# ---- unit tests: Markdown links (tools\lib\links.ps1) ----------------------------------------

function Get-FolderFiles([string]$Dir) {
    # Every file below $Dir as a repository-style relative path with '/', in ordinal order.
    $files = @([IO.Directory]::GetFiles($Dir, '*', [IO.SearchOption]::AllDirectories) | ForEach-Object { $_.Substring($Dir.Length + 1).Replace('\', '/') })
    [Array]::Sort([string[]]$files, [StringComparer]::Ordinal)
    return [string[]]$files
}

function Test-SameErrors([string]$Name, $Result, [string[]]$Expected) {
    # The errors are exactly $Expected (each a regular expression for one error), in any order.
    $left = New-Object 'Collections.Generic.List[string]'
    foreach ($found in @($Result.Errors)) { $left.Add($found) }
    $missing = @()
    foreach ($pattern in $Expected) {
        $hit = -1
        for ($k = 0; $k -lt $left.Count; $k++) { if ($left[$k] -match $pattern) { $hit = $k; break } }
        if ($hit -ge 0) { $left.RemoveAt($hit) } else { $missing += $pattern }
    }
    Record $Name ($missing.Count -eq 0 -and $left.Count -eq 0) "missing: $($missing -join ' | '); unexpected: $($left -join ' | ')"
}

function Test-MarkdownCases {
    $names = $script:FixtureNames
    Initialize-MarkdownLinks
    $arrow = [string][char]0x2192
    $dot = [string][char]0x00B7
    $square = [string][char]0x00B2
    # Heading text and anchor (github-slugger): lower case, punctuation and symbols out, spaces
    # to '-', '_' and letters of any script kept, code spans keep their text, links their text.
    $slugs = @(
        ,@('9. Link module (I12, HB-11)', '9-link-module-i12-hb-11')
        ,@("``device.invoke`` $arrow ``CallReply``", 'deviceinvoke--callreply')
        ,@('hbs_link', 'hbs_link')
        ,@('packs/std', 'packsstd')
        ,@('_Emphasis_ and **bold** and __strong__', 'emphasis-and-bold-and-strong')
        ,@('A [link](x.md "t") here and ![image](y.png)', 'a-link-here-and')
        ,@("a $dot b x$square", 'a--b-x')
        ,@($names.Phrase, $names.Phrase.Replace(' ', '-'))
        ,@('Tools: gate.ps1 & README.md', 'tools-gateps1--readmemd')
        ,@('<code>tag</code> text', 'tag-text')
    )
    $bad = @()
    foreach ($case in $slugs) {
        $got = [HbsGate.Markdown]::Slug([HbsGate.Markdown]::HeadingText($case[0]))
        if (-not [string]::Equals($got, $case[1], [StringComparison]::Ordinal)) { $bad += "'$($case[0])' -> '$got', not '$($case[1])'" }
    }
    Record 'links-heading-anchors' ($bad.Count -eq 0) ($bad -join ' | ')
    # Repeats get -1, -2; a closing sequence of '#' goes; a setext heading counts; headings in a
    # fence do not.
    $fence = '```'
    $doc = [HbsGate.Markdown]::Parse((@('# Same', '## Same ##', '### Same', 'Under line', '----------', ($fence + 'text'), '# Not a heading', $fence, '') -join "`n"))
    Record 'links-heading-repeats-and-forms' ((@($doc.Anchors) -join ',') -ceq 'same,same-1,same-2,under-line') "anchors: $(@($doc.Anchors) -join ',')"

    # Where links are read: inline links and images (a link may wrap a line inside its paragraph),
    # reference definitions, href and src of HTML tags; not in code spans, fences, HTML comments
    # or autolinks, and not a bracket that no destination follows.
    $text = @(
        '# Doc', '',
        'One [a](a.md) and ![b](b.png) and [c](<c d.md> "title") and [d](d.md (paren title)).',
        'A [wrapped', 'text](e.md) and [![badge](f.svg)](g.md) and [shortcut] and [ref][r].',
        '<img src="h.svg"> <a href=''i.md''>x</a> <https://example.invalid/j> <!-- [k](k.md) -->',
        '`[l](l.md)` and \[m](m.md) and [n](`n`) and [o](o p) and [q]()', '',
        '[r]: r.md#anchor', '',
        '```', '[s](s.md)', '```', '',
        '~~~~', '[t](t.md)', '~~~~', '',
        '| [u](u.md) | `[v](v.md)` |'
    ) -join "`n"
    $doc = [HbsGate.Markdown]::Parse($text)
    $got = @($doc.Links | ForEach-Object { "$($_.Line):$($_.Kind):$($_.Destination)" }) -join ' '
    # Definitions are read with the block structure, before the inline links.
    $want = '9:definition:r.md#anchor 3:link:a.md 3:image:b.png 3:link:c d.md 3:link:d.md 5:link:e.md 5:image:f.svg 5:link:g.md 6:html:h.svg 6:html:i.md 7:link:`n` 7:link: 19:link:u.md'
    Record 'links-read-forms' ([string]::Equals($got, $want, [StringComparison]::Ordinal)) "got: $got; want: $want"

    # A tree whose links are all right: files, folders, anchors (other file, this file, a repeat,
    # Hangul, code, emphasis, setext), an image, an HTML src, a reference definition, a
    # percent-encoded space, external links (not followed), and links in code that are not read.
    $dir = Join-Path $script:Root 'links\good'
    Write-Text (Join-Path $dir 'assets\logo.svg') "<svg/>`n"
    Write-Text (Join-Path $dir 'crates\a.rs') "fn main() {}`n"
    Write-Text (Join-Path $dir 'docs\with space.md') "# Spaced`n"
    Write-Text (Join-Path $dir 'docs\other.md') "# First section`n`n## Second`n"
    Write-Text (Join-Path $dir 'docs\guide.md') (@(
        '# Guide', '', "## $($names.Phrase)", '', "### ``device.invoke`` $arrow ``CallReply``", '', '## Repeated', '## Repeated', '',
        '## _Emphasis_ and hbs_link', '', 'Setext heading', '--------------', '',
        'Links: [file](other.md), [anchor](other.md#first-section), [self](#repeated-1), [folder](../crates/),',
        "[image](../assets/logo.svg), [phrase](#$($names.Phrase.Replace(' ', '-'))), [code](#deviceinvoke--callreply),",
        '[emph](#emphasis-and-hbs_link), [setext](#setext-heading), [root](/docs/other.md#second), [space](with%20space.md),',
        '[external](https://example.invalid/x), <https://example.invalid/auto>, [mail](mailto:x@example.invalid), [far](//example.invalid/y),',
        '[wrapped', 'text](other.md), [![badge](../assets/logo.svg)](other.md#first-section), [titled](other.md "Title"),',
        '<img src="../assets/logo.svg"> [line](../crates/a.rs#L1) [ref][r]', '',
        '[r]: other.md#second', '',
        '`[in code](missing.md)` <!-- [in comment](missing.md) -->', '',
        '```text', '[in fence](missing.md)', '```'
    ) -join "`n")
    $result = Test-MarkdownLinks -Root $dir -Files (Get-FolderFiles $dir) -All
    Test-SameErrors 'links-good-tree-passes' $result @()
    Record 'links-good-tree-counts' ($result.Documents -eq 3 -and $result.Checked -eq 3 -and $result.Links -eq 18 -and $result.Anchors -eq 10 -and $result.External -eq 3) (
        "documents $($result.Documents), checked $($result.Checked), links $($result.Links), anchors $($result.Anchors), external $($result.External)")

    # Broken links, each named with its file, line and the link as written.
    $dir = Join-Path $script:Root 'links\bad'
    Write-Text (Join-Path $dir 'crates\a.rs') "fn main() {}`n"
    Write-Text (Join-Path $dir 'docs\other.md') "# First section`n"
    Write-Text (Join-Path $dir 'docs\bad.md') (@(
        '# Bad', '', '[missing](nope.md)', '[case](Other.md)', '[anchor](other.md#no-such)', '[anchor case](other.md#First-Section)',
        '[leaves](../../outside.md)', '[code destination](`label`)', '[title form](OD-12 (a))', '[folder anchor](../crates/#x)',
        '[rust anchor](../crates/a.rs#main)', '[line out](../crates/a.rs#L9)', '[not a folder](other.md/)', '[self](#nothing)'
    ) -join "`n")
    $result = Test-MarkdownLinks -Root $dir -Files (Get-FolderFiles $dir) -All
    Test-SameErrors 'links-bad-tree-fails-by-line' $result @(
        "^docs/bad\.md:3: 'nope\.md': no file or folder docs/nope\.md in the tree",
        "^docs/bad\.md:4: 'Other\.md': names docs/Other\.md, which the tree has as docs/other\.md \(GitHub compares letter case\)",
        "^docs/bad\.md:5: 'other\.md#no-such': no heading #no-such in docs/other\.md$",
        "^docs/bad\.md:6: 'other\.md#First-Section': no heading #First-Section in docs/other\.md \(#first-section differs only in letter case\)",
        "^docs/bad\.md:7: '\.\./\.\./outside\.md': leaves the repository",
        "^docs/bad\.md:8: '``label``': no file or folder docs/``label`` in the tree",
        "^docs/bad\.md:9: 'OD-12': no file or folder docs/OD-12 in the tree",
        "^docs/bad\.md:10: '\.\./crates/#x': an anchor into a folder cannot be checked",
        "^docs/bad\.md:11: '\.\./crates/a\.rs#main': an anchor into a file that is not Markdown",
        "^docs/bad\.md:12: '\.\./crates/a\.rs#L9': crates/a\.rs has 1 line\(s\)",
        "^docs/bad\.md:13: 'other\.md/': no folder docs/other\.md in the tree",
        "^docs/bad\.md:14: '#nothing': no heading #nothing in this file")

    # Core selection: every link of a changed Markdown file, and in the others only the links to a
    # changed path (a changed file, a deleted one, a folder that holds one); a broken link that no
    # change reaches is left to the full gate.
    $dir = Join-Path $script:Root 'links\core'
    Write-Text (Join-Path $dir 'docs\c.md') "# New heading`n`n[missing](missing.md)`n"
    Write-Text (Join-Path $dir 'docs\b.md') "# B`n`n[old anchor](c.md#old-heading)`n[gone](gone.md)`n[unrelated](nope.md)`n[fine](c.md#new-heading)`n"
    Write-Text (Join-Path $dir 'docs\d.md') "# D`n`n[the folder](../docs/)`n[unrelated](nope.md)`n"
    Write-Text (Join-Path $dir 'docs\e.md') "# E`n`n[unrelated](nope.md)`n"
    $files = Get-FolderFiles $dir
    $result = Test-MarkdownLinks -Root $dir -Files $files -Changed @('docs/c.md', 'docs/gone.md')
    Test-SameErrors 'links-core-checks-what-the-change-reaches' $result @(
        "^docs/c\.md:3: 'missing\.md': no file or folder docs/missing\.md",
        "^docs/b\.md:3: 'c\.md#old-heading': no heading #old-heading in docs/c\.md",
        "^docs/b\.md:4: 'gone\.md': no file or folder docs/gone\.md")
    Record 'links-core-counts' ($result.Checked -eq 3 -and $result.Changed -eq 1 -and $result.Linking -eq 2 -and $result.Links -eq 5) (
        "checked $($result.Checked), changed $($result.Changed), linking $($result.Linking), links $($result.Links)")
    $result = Test-MarkdownLinks -Root $dir -Files $files -All
    Record 'links-full-checks-every-link' (@($result.Errors).Count -eq 6 -and $result.Checked -eq 4) "errors: $($result.Errors -join ' | ')"
}

function Test-Tokens {
    $dir = Join-Path $script:Root 'tokens'
    [void][IO.Directory]::CreateDirectory($dir)
    $a = $null; $b = $null; $c = $null
    try {
        $a = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'a' -TimeoutSeconds 5 6>$null
        $b = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'b' -TimeoutSeconds 5 6>$null
        Record 'tokens-two-slots' ($a.Slot -eq 1 -and $b.Slot -eq 2 -and (Test-Path (Join-Path $dir 'slot-2.lock'))) "slots $($a.Slot), $($b.Slot)"
        $message = ''
        try { $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -TimeoutSeconds 1 -PollSeconds 1 6>$null }
        catch { $message = $_.Exception.Message }
        Record 'tokens-third-waits-and-times-out' ($null -eq $c -and $message -match 'No build slot became free within 1 s' -and $message -match "slot-1: pid $PID") $message
        Exit-HbsBuildToken $a; $a = $null
        $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -TimeoutSeconds 5 6>$null
        Record 'tokens-release-frees-slot' ($c.Slot -eq 1) "got slot $($c.Slot)"
        Exit-HbsBuildToken $b; $b = $null
        Exit-HbsBuildToken $c; $c = $null
        Record 'tokens-release-deletes-files' (@(Get-ChildItem -LiteralPath $dir -Filter 'slot-*.lock').Count -eq 0) 'slot files left behind'

        # Stale: the recorded owner is this process but with another start time (process id reuse).
        Write-Text (Join-Path $dir 'slot-1.lock') ('{"pid":' + $PID + ',"start":"1","worktree":"x","acquired":"x","command":"stale"}')
        $state = Get-HbsSlotState (Join-Path $dir 'slot-1.lock')
        $a = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'a' -TimeoutSeconds 5 6>$null
        Record 'tokens-stale-start-time' ($state.State -eq 'stale' -and $a.Slot -eq 1) "state $($state.State), slot $($a.Slot)"
        Exit-HbsBuildToken $a; $a = $null

        # Stale: the recorded owner process has exited.
        $info = New-Object Diagnostics.ProcessStartInfo('cmd.exe', '/c exit 0')
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $gone = [Diagnostics.Process]::Start($info)
        try { $goneStart = $gone.StartTime.ToUniversalTime().Ticks } catch { $goneStart = 0 }
        $gone.WaitForExit()
        Write-Text (Join-Path $dir 'slot-2.lock') ('{"pid":' + $gone.Id + ',"start":"' + $goneStart + '","worktree":"x","acquired":"x","command":"exited"}')
        Write-Text (Join-Path $dir 'slot-1.lock') ('{"pid":' + $gone.Id + ',"start":"' + $goneStart + '","worktree":"x","acquired":"x","command":"exited"}')
        $state = Get-HbsSlotState (Join-Path $dir 'slot-2.lock')
        $a = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'a' -TimeoutSeconds 5 6>$null
        $b = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'b' -TimeoutSeconds 5 6>$null
        Record 'tokens-stale-exited-owner' ($state.State -eq 'stale' -and $a.Slot -eq 1 -and $b.Slot -eq 2) "state $($state.State), slots $($a.Slot), $($b.Slot)"
        Exit-HbsBuildToken $a; $a = $null
        Exit-HbsBuildToken $b; $b = $null

        # A live holder in another process blocks; when that process dies the slot frees itself.
        $ready = Join-Path $dir 'child-ready.txt'
        $script = ". '" + (Join-Path $PSScriptRoot 'lib\tokens.ps1') + "'; `$t = Enter-HbsBuildToken -LockDir '" + $dir +
            "' -Worktree '" + $script:Root + "' -Command child -Slots 1; [IO.File]::WriteAllText('" + $ready + "', 'x'); Start-Sleep -Seconds 120"
        $info = New-Object Diagnostics.ProcessStartInfo('powershell.exe', ('-NoProfile -ExecutionPolicy Bypass -Command "' + $script + '"'))
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $child = [Diagnostics.Process]::Start($info)
        try {
            $deadline = (Get-Date).AddSeconds(60)
            while (-not (Test-Path -LiteralPath $ready) -and (Get-Date) -lt $deadline -and -not $child.HasExited) { Start-Sleep -Milliseconds 200 }
            $state = Get-HbsSlotState (Join-Path $dir 'slot-1.lock')
            $message = ''
            try { $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -Slots 1 -TimeoutSeconds 1 -PollSeconds 1 6>$null }
            catch { $message = $_.Exception.Message }
            Record 'tokens-other-process-holds' ($state.State -eq 'busy' -and [int]$state.Owner.pid -eq $child.Id -and $message -match "pid $($child.Id)") "state $($state.State); $message"
        } finally {
            if (-not $child.HasExited) { $child.Kill() }
            $child.WaitForExit()
        }
        $deadline = (Get-Date).AddSeconds(10)
        while ((Test-Path -LiteralPath (Join-Path $dir 'slot-1.lock')) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 100 }
        $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -Slots 1 -TimeoutSeconds 5 6>$null
        Record 'tokens-killed-holder-frees-slot' ($c.Slot -eq 1) "slot $($c.Slot)"
        Exit-HbsBuildToken $c; $c = $null

        # The slot belongs to the holder process, the build runs in its children. A holder killed
        # without its process tree (Stop-Process, a tool's time limit) must not leave a build
        # running without a slot. The holder starts a stand-in build the way Invoke-HbsCargo starts
        # cargo; it is killed alone; the build must end with it, and only then is the slot free.
        $ready = Join-Path $dir 'build-pid.txt'
        $holderScript = Join-Path $dir 'holder.ps1'
        Write-Text $holderScript @'
param([string]$Tokens, [string]$LockDir, [string]$Ready)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. $Tokens
$token = Enter-HbsBuildToken -LockDir $LockDir -Worktree $LockDir -Command 'stand-in build' -Slots 1
& powershell.exe -NoProfile -Command "[IO.File]::WriteAllText('$Ready', [string]`$PID); Start-Sleep -Seconds 300"
Exit-HbsBuildToken $token
'@
        $info = New-Object Diagnostics.ProcessStartInfo('powershell.exe', ('-NoProfile -ExecutionPolicy Bypass -File "' + $holderScript +
            '" -Tokens "' + (Join-Path $PSScriptRoot 'lib\tokens.ps1') + '" -LockDir "' + $dir + '" -Ready "' + $ready + '"'))
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $holderProcess = [Diagnostics.Process]::Start($info)
        $build = $null
        try {
            $deadline = (Get-Date).AddSeconds(60)
            $buildId = 0
            while ($buildId -eq 0 -and (Get-Date) -lt $deadline -and -not $holderProcess.HasExited) {
                if (Test-Path -LiteralPath $ready) { [void][int]::TryParse([IO.File]::ReadAllText($ready), [ref]$buildId) }
                if ($buildId -eq 0) { Start-Sleep -Milliseconds 200 }
            }
            if ($buildId -eq 0) {
                Record 'tokens-killed-holder-ends-its-build' $false "the holder did not start its stand-in build (holder exited: $($holderProcess.HasExited))"
            } else {
                $build = [Diagnostics.Process]::GetProcessById($buildId)
                [void]$build.Handle
                $before = (Get-HbsSlotState (Join-Path $dir 'slot-1.lock')).State
                $holderProcess.Kill()
                $holderProcess.WaitForExit()
                $ended = $build.WaitForExit(30000)
                $message = ''
                try { $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -Slots 1 -TimeoutSeconds 5 -PollSeconds 1 6>$null }
                catch { $message = $_.Exception.Message }
                Record 'tokens-killed-holder-ends-its-build' ($before -eq 'busy' -and $ended -and $null -ne $c -and $c.Slot -eq 1) ("slot before the kill: $before; " +
                    "stand-in build still running=$(-not $build.HasExited); next holder: $(if ($c) { 'slot ' + $c.Slot + ' of 1' } else { $message })")
                Exit-HbsBuildToken $c; $c = $null
            }
        } finally {
            if ($null -ne $build -and -not $build.HasExited) { $build.Kill() }
            if (-not $holderProcess.HasExited) { $holderProcess.Kill() }
        }

        # The job ends its processes with the holder only while the holder holds a slot. The
        # holder stays in the job after its last slot (so every process it starts later is in the
        # job too), and the next slot sets the flag again. Read back from Windows in a fresh
        # process (this one holds the run's own slot for its whole run).
        $armScript = Join-Path $dir 'arm.ps1'
        Write-Text $armScript @'
param([string]$Tokens, [string]$LockDir)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. $Tokens
$a = Enter-HbsBuildToken -LockDir $LockDir -Worktree $LockDir -Command a 6>$null
$b = Enter-HbsBuildToken -LockDir $LockDir -Worktree $LockDir -Command b 6>$null
$both = [HbsTokens.BuildJob]::KillsOnClose -and [HbsTokens.BuildJob]::HoldsCurrentProcess
Exit-HbsBuildToken $a
$one = [HbsTokens.BuildJob]::KillsOnClose
Exit-HbsBuildToken $b
$none = [HbsTokens.BuildJob]::KillsOnClose
$stays = [HbsTokens.BuildJob]::HoldsCurrentProcess
$c = Enter-HbsBuildToken -LockDir $LockDir -Worktree $LockDir -Command c 6>$null
$again = [HbsTokens.BuildJob]::KillsOnClose
Exit-HbsBuildToken $c
Write-Output "held=$both one=$one none=$none stays=$stays again=$again"
'@
        $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $armScript, '-Tokens',
            (Join-Path $PSScriptRoot 'lib\tokens.ps1'), '-LockDir', (Join-Path $dir 'arm')) 'tokens-arm.log'
        Record 'tokens-job-armed-only-while-held' ($run.Code -eq 0 -and $run.Text -match 'held=True one=True none=False stays=True again=True') "exit $($run.Code): $($run.Text)"

        # A slot file that vanishes while it is being read (review: 34 exceptions in 15056 reads
        # while another process took and released a slot 3000 times). Made deterministic: the
        # holder releases its slot while a reader still has the file open, so Windows keeps the
        # file in the delete-pending state, where it exists but can be neither opened nor created.
        # Asked more often than the 32 calls for which Windows PowerShell 5.1 interprets a function
        # before it runs a compiled form (built on another thread): every answer must be the same.
        # Until TOK the compiled form of the slot read ran the wrong catch clause and answered free,
        # so this case failed whenever the run had looked at slots often enough before it (a run that
        # waited for a real slot looks at both every 2 s). When that compile ends is up to the other
        # thread; the gate's format stage keeps the code that the compiled form runs wrongly out of
        # every script under tools\ and ops\ (Test-CatchClauseCases).
        $path = Join-Path $dir 'slot-1.lock'
        $holder = [IO.FileStream]::new($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::Read, 4096, [IO.FileOptions]::DeleteOnClose)
        $reader = $null
        try {
            $bytes = $script:Utf8.GetBytes('{"pid":' + $PID + ',"start":"1","worktree":"x","acquired":"x","command":"vanishing"}')
            $holder.Write($bytes, 0, $bytes.Length); $holder.Flush()
            $reader = [IO.File]::Open($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
            $holder.Dispose()
            $answers = @(); $stateError = ''
            try {
                for ($look = 0; $look -lt 40; $look++) {
                    $state = Get-HbsSlotState $path
                    $answers += ($state.State + ' (' + $state.Note + ')')
                }
            } catch { $stateError = $_.Exception.Message }
            $other = @($answers | Where-Object { $_ -cne 'busy (being released)' })
            $message = ''
            try { $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -Slots 1 -TimeoutSeconds 1 -PollSeconds 1 6>$null }
            catch { $message = $_.Exception.Message }
            Record 'tokens-vanishing-slot-file-is-busy' ($answers.Count -eq 40 -and $other.Count -eq 0 -and $null -eq $c -and
                $message -match '^No build slot became free within 1 s\. Holders: slot-1: owner unknown, being released$') (
                "$($answers.Count) of 40 looks answered, $($other.Count) not busy (being released): $(@($other | Select-Object -Unique) -join ', ') $stateError; wait: $message")
        } finally {
            $holder.Dispose()
            if ($null -ne $reader) { $reader.Dispose() }
        }

        # After the reader closes, Windows removes the file: free again.
        $state = Get-HbsSlotState $path
        $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -Slots 1 -TimeoutSeconds 1 -PollSeconds 1 6>$null
        Record 'tokens-vanished-slot-file-is-free' ($state.State -eq 'free' -and $c.Slot -eq 1) "state $($state.State), slot $($c.Slot)"
        Exit-HbsBuildToken $c; $c = $null

        # Slot files that are not an owner record: busy while young (a holder may still be
        # writing), stale when old, never an error.
        $kinds = @()
        foreach ($content in @('garbage {', '{"pid":"x","start":"1","worktree":"x","acquired":"x","command":"x"}', '{"pid":1}', '5')) {
            Write-Text $path $content
            $young = (Get-HbsSlotState $path).State
            [IO.File]::SetLastWriteTimeUtc($path, [DateTime]::UtcNow.AddMinutes(-5))
            $old = (Get-HbsSlotState $path).State
            $kinds += "$young/$old"
        }
        Remove-Item -LiteralPath $path
        Record 'tokens-owner-record-unreadable' (($kinds -join ',') -eq 'busy/stale,busy/stale,busy/stale,busy/stale') ($kinds -join ',')

        # Disk threshold: refused at once, with the free space in the message.
        $message = ''
        $started = Get-Date
        $free = Get-HbsFreeBytes $script:Root
        try { $c = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'c' -MinFreeBytes ($free + 1TB) 6>$null }
        catch { $message = $_.Exception.Message }
        Record 'tokens-disk-threshold' ($null -eq $c -and $message -match 'Free space on .* is [0-9.,]+ GB, below the [0-9.,]+ GB threshold\. No build started' -and ((Get-Date) - $started).TotalSeconds -lt 10) $message
        Record 'tokens-default-threshold-30gb' ($HbsTokenMinFreeGB -eq 30 -and $HbsTokenSlots -eq 2) "threshold $HbsTokenMinFreeGB GB, slots $HbsTokenSlots"
    } finally {
        foreach ($t in @($a, $b, $c)) { Exit-HbsBuildToken $t }
    }

    $plan = Get-HbsCargoPlan @('build', '-p', 'x')
    Record 'cargo-plan-inserts-jobs' ((($plan.Arguments -join ' ') -eq 'build -j 4 -p x') -and $plan.NeedsToken) ($plan.Arguments -join ' ')
    $plan = Get-HbsCargoPlan @('clippy', '-p', 'x', '--', '-D', 'warnings')
    Record 'cargo-plan-jobs-before-separator' (($plan.Arguments -join ' ') -eq 'clippy -j 4 -p x -- -D warnings') ($plan.Arguments -join ' ')
    $plan = Get-HbsCargoPlan @('test', '-j', '4')
    Record 'cargo-plan-keeps-four-jobs' (($plan.Arguments -join ' ') -eq 'test -j 4') ($plan.Arguments -join ' ')
    $message = ''
    try { [void](Get-HbsCargoPlan @('build', '-j', '2')) } catch { $message = $_.Exception.Message }
    Record 'cargo-plan-refuses-other-jobs' ($message -match 'fixed at 4') $message
    $message = ''
    try { [void](Get-HbsCargoPlan @('+nightly', 'build')) } catch { $message = $_.Exception.Message }
    Record 'cargo-plan-refuses-toolchain-override' ($message -match 'not allowed') $message
    $plan = Get-HbsCargoPlan @('fmt', '--all', '--', '--check')
    Record 'cargo-plan-fmt-needs-no-token' ((-not $plan.NeedsToken) -and ($plan.Arguments -join ' ') -eq 'fmt --all -- --check') ($plan.Arguments -join ' ')
    $plan = Get-HbsCargoPlan @('metadata', '--format-version', '1')
    Record 'cargo-plan-metadata-needs-no-token' (-not $plan.NeedsToken) ($plan.Arguments -join ' ')

    # The wrapper of a tree in the multi-worktree arrangement: a copy in a fixture repository named
    # hbstudio with a folder hbstudio-wt beside it, so that these cases do not depend on where this
    # repository lies (in a clone of another name the real wrapper would pass --jobs=3 to cargo).
    $wrapperBase = Join-Path $script:Root 'wrapper'
    $wrapperRepo = Join-Path $wrapperBase 'hbstudio'
    New-FixtureRepo $wrapperRepo
    [void][IO.Directory]::CreateDirectory((Join-Path $wrapperBase 'hbstudio-wt'))
    foreach ($relative in @('tools\cargo.ps1', 'tools\lib\tokens.ps1', 'tools\lib\TokenNative.cs')) {
        $target = Join-Path $wrapperRepo $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    $wrapperScript = Join-Path $wrapperRepo 'tools\cargo.ps1'
    $wrapper = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $wrapperScript, 'build', '--jobs=3') 'cargo-wrapper-refuses.log'
    Record 'cargo-wrapper-refuses-jobs' ($wrapper.Code -eq 2 -and $wrapper.Text -match 'REFUSED: Cargo jobs are fixed at 4') "exit $($wrapper.Code): $($wrapper.Text)"
    # Cargo's stderr under a caller's stream redirection is printed, not turned into a refusal;
    # the exit code stays cargo's.
    $command = "& '" + $wrapperScript + "' locate-project --no-such-flag *>&1 | ForEach-Object { `"`$_`" }; exit `$LASTEXITCODE"
    $wrapper = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', $command) 'cargo-wrapper-stderr.log'
    Record 'cargo-wrapper-stderr-under-redirection' ($wrapper.Code -eq 1 -and $wrapper.Text -match 'no-such-flag' -and $wrapper.Text -notmatch 'REFUSED') "exit $($wrapper.Code): $($wrapper.Text)"
}

# ---- hook -----------------------------------------------------------------------------------

function Test-Hook {
    $git = (Get-Command git).Source
    $sh = $null
    foreach ($candidate in @('..\bin\sh.exe', '..\usr\bin\sh.exe', '..\..\bin\sh.exe', '..\..\usr\bin\sh.exe')) {
        $path = Join-Path (Split-Path -Parent $git) $candidate
        if (Test-Path -LiteralPath $path) { $sh = [IO.Path]::GetFullPath($path); break }
    }
    if ($null -eq $sh) { Record 'hook-sh-found' $false "no sh.exe next to $git"; return }
    $hook = Join-Path $script:Repo 'ops\hooks\pre-commit'
    $base = Join-Path $script:Root 'hook'
    $main = Join-Path $base 'hbstudio'
    New-FixtureRepo $main
    Write-Text (Join-Path $main 'README.md') "fixture`n"
    [void](Invoke-FixtureGit $main @('add', '-A'))
    [void](Invoke-FixtureGit $main @('commit', '-q', '-m', 'hook fixture'))
    # Each case: folder under the fixture base, branch ('' = detached), expected exit code, the
    # refusal it must give (optional), and whether the branch exists already (checked out again
    # with --force, as a second copy of coord).
    $beside = 'not in the hbstudio-wt folder next to the integration tree'
    $cases = @(
        ,@('hbstudio-wt\n1', 'pkg/a', 0)
        ,@('hbstudio-wt\g2', 'pkg/b', 0)
        ,@('hbstudio-wt\coord', 'coord', 0)
        ,@('hbstudio-wt\n3', 'topic', 1)
        ,@('hbstudio-wt\g4', 'main-copy', 1)
        ,@('hbstudio-wt\dev-a', 'task/x', 1)
        ,@('hbstudio-wt\review-2', 'r2', 1)
        ,@('hbstudio-wt\scratch', 'pkg/c', 1)
        ,@('elsewhere\n5', 'pkg/d', 1, $beside)
        ,@('hbstudio-wt\g6', '', 1)
        # A folder named hbstudio-wt that is not beside the integration tree.
        ,@('elsewhere\hbstudio-wt\n6', 'pkg/e', 1, $beside)
        ,@('elsewhere\hbstudio-wt\g7', 'pkg/f', 1, $beside)
        ,@('elsewhere\hbstudio-wt\coord', 'coord', 1, $beside, 'existing')
    )
    foreach ($case in $cases) {
        $path = Join-Path $base $case[0]
        if ($case.Count -gt 4) { [void](Invoke-FixtureGit $main @('worktree', 'add', '-q', '--force', $path, $case[1])) }
        elseif ($case[1]) { [void](Invoke-FixtureGit $main @('worktree', 'add', '-q', '-b', $case[1], $path)) }
        else { [void](Invoke-FixtureGit $main @('worktree', 'add', '-q', '--detach', $path)) }
        Push-Location -LiteralPath $path
        try { $run = Invoke-Native $sh @($hook) '' } finally { Pop-Location }
        $expected = [int]$case[2]
        $reason = 'pre-commit:'
        if ($case.Count -gt 3) { $reason = $case[3] }
        $okay = ($expected -eq 0 -and $run.Code -eq 0) -or ($expected -ne 0 -and $run.Code -ne 0 -and $run.Text -match 'pre-commit:' -and $run.Text -match $reason)
        Record ("hook-" + ($case[0] -replace '[\\]', '-') + '-' + ($(if ($case[1]) { $case[1] -replace '/', '-' } else { 'detached' }))) $okay "exit $($run.Code): $($run.Text)"
    }
    Push-Location -LiteralPath $main
    try { $run = Invoke-Native $sh @($hook) '' } finally { Pop-Location }
    Record 'hook-main-on-main' ($run.Code -eq 0) "exit $($run.Code): $($run.Text)"
    [void](Invoke-FixtureGit $main @('switch', '-q', '-c', 'feature'))
    Push-Location -LiteralPath $main
    try { $run = Invoke-Native $sh @($hook) '' } finally { Pop-Location }
    Record 'hook-main-on-feature' ($run.Code -ne 0 -and $run.Text -match 'only on main') "exit $($run.Code): $($run.Text)"

    # Outside the multi-worktree arrangement the hook allows every commit (IMP-012): each case is a
    # repository of its own, a folder (with its worktrees, when it has any) where a commit on the
    # branch given must pass. Each would be refused if the hook kept the arrangement's rules there.
    #   - a clone named hbstudio with no hbstudio-wt beside it (git clone's folder name), on a
    #     feature branch, detached, and a worktree of it outside any hbstudio-wt folder;
    #   - a clone in a folder of another name, and a worktree of it named like a lane in a folder
    #     named hbstudio-wt beside it (not beside a tree named hbstudio);
    #   - a repository named hbstudio that keeps its git folder elsewhere (git init
    #     --separate-git-dir): its common git folder is not a .git folder beside the tree.
    $outside = @(
        [pscustomobject]@{ Name = 'hook-clone-named-hbstudio-without-hbstudio-wt-on-a-feature'; Main = 'clone\hbstudio'; Path = ''; Branch = 'feature' }
        [pscustomobject]@{ Name = 'hook-clone-named-hbstudio-without-hbstudio-wt-detached'; Main = 'clone\hbstudio'; Path = ''; Branch = '' }
        [pscustomobject]@{ Name = 'hook-clone-named-hbstudio-worktree-anywhere'; Main = 'clone\hbstudio'; Path = 'clone\elsewhere\topic'; Branch = 'topic' }
        [pscustomobject]@{ Name = 'hook-clone-of-another-name-on-a-feature'; Main = 'any name\my clone'; Path = ''; Branch = 'feature' }
        [pscustomobject]@{ Name = 'hook-lane-name-beside-a-main-not-named-hbstudio'; Main = 'alt\other'; Path = 'alt\hbstudio-wt\n8'; Branch = 'topic' }
        [pscustomobject]@{ Name = 'hook-hbstudio-with-a-separate-git-folder'; Main = 'separate\hbstudio'; Path = ''; Branch = 'feature'; GitDir = 'separate\elsewhere.git' }
    )
    [void][IO.Directory]::CreateDirectory((Join-Path $base 'separate\hbstudio-wt'))
    foreach ($case in $outside) {
        $repo = Join-Path $base $case.Main
        if (-not (Test-Path -LiteralPath (Join-Path $repo '.git'))) {
            if ($case.PSObject.Properties['GitDir']) {
                [void][IO.Directory]::CreateDirectory($repo)
                $init = Invoke-Native 'git' @('init', '-q', '-b', 'main', '--separate-git-dir', (Join-Path $base $case.GitDir), $repo) ''
                if ($init.Code -ne 0) { throw "git init --separate-git-dir failed: $($init.Text)" }
                [void](Invoke-FixtureGit $repo @('config', 'core.autocrlf', 'false'))
            } else { New-FixtureRepo $repo }
            Write-Text (Join-Path $repo 'README.md') "fixture`n"
            [void](Invoke-FixtureGit $repo @('add', '-A'))
            [void](Invoke-FixtureGit $repo @('commit', '-q', '-m', 'hook fixture'))
        }
        $path = $repo
        if ($case.Path) {
            $path = Join-Path $base $case.Path
            [void](Invoke-FixtureGit $repo @('worktree', 'add', '-q', '-b', $case.Branch, $path))
        } elseif ($case.Branch) { [void](Invoke-FixtureGit $repo @('switch', '-q', '-c', $case.Branch)) }
        else { [void](Invoke-FixtureGit $repo @('switch', '-q', '--detach')) }
        Push-Location -LiteralPath $path
        try { $run = Invoke-Native $sh @($hook) '' } finally { Pop-Location }
        Record $case.Name ($run.Code -eq 0 -and $run.Text.Trim().Length -eq 0) "exit $($run.Code): $($run.Text)"
    }

    # The arrangement is told without letter case: a main tree HBStudio with hbstudio-wt beside it
    # keeps the rule of the integration tree (the hook would let it commit on any branch if it
    # compared the names as written).
    $cased = Join-Path $base 'cased\HBStudio'
    New-FixtureRepo $cased
    [void][IO.Directory]::CreateDirectory((Join-Path $base 'cased\hbstudio-wt'))
    Write-Text (Join-Path $cased 'README.md') "fixture`n"
    [void](Invoke-FixtureGit $cased @('add', '-A'))
    [void](Invoke-FixtureGit $cased @('commit', '-q', '-m', 'hook fixture'))
    [void](Invoke-FixtureGit $cased @('switch', '-q', '-c', 'feature'))
    Push-Location -LiteralPath $cased
    try { $run = Invoke-Native $sh @($hook) '' } finally { Pop-Location }
    Record 'hook-arrangement-told-without-letter-case' ($run.Code -ne 0 -and $run.Text -match 'only on main') "exit $($run.Code): $($run.Text)"
}

# ---- worktree script (dry run only) ---------------------------------------------------------

function Test-WorktreeScript {
    $script = Join-Path $script:Repo 'ops\worktree.ps1'
    $head = (Invoke-Native 'git' @('-C', $script:Repo, 'rev-parse', 'HEAD') '').Text.Trim()
    $cases = @(
        ,@('worktree-bad-lane', @('-Action', 'Add', '-Lane', 'x1', '-Package', 'S9-9', '-Base', $head), 1, '-Lane must be')
        ,@('worktree-bad-base', @('-Action', 'Add', '-Lane', 'n97', '-Package', 'S9-9', '-Base', 'deadbeef'), 1, '-Base must be')
        ,@('worktree-bad-package', @('-Action', 'Add', '-Lane', 'n97', '-Package', 'bad/id', '-Base', $head), 1, '-Package must be')
        ,@('worktree-unknown-base', @('-Action', 'Add', '-Lane', 'n97', '-Package', 'S9-9', '-Base', ('0' * 40)), 1, 'is not a commit')
        ,@('worktree-remove-missing', @('-Action', 'Remove', '-Lane', 'n97'), 1, 'No worktree is registered')
        ,@('worktree-add-dry-run', @('-Action', 'Add', '-Lane', 'n97', '-Package', 'S9-9-selftest', '-Base', $head), 0, 'worktree add -b pkg/S9-9-selftest .*hbstudio-wt\\n97.*override set 1\.98\.1-x86_64-pc-windows-msvc --path ')
    )
    foreach ($case in $cases) {
        $run = Invoke-Native 'powershell.exe' (@('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script) + $case[1] + @('-DryRun')) ($case[0] + '.log')
        $flat = $run.Text -replace "`n", ' '
        $okay = ($run.Code -eq $case[2]) -and ($flat -match $case[3])
        Record $case[0] $okay "exit $($run.Code): $($run.Text)"
    }

    # The override Add sets is the channel of the rust-toolchain.toml beside the script as it is (it
    # names the host); a channel without the host is refused before anything runs. On a copy in a
    # fixture repository whose rust-toolchain.toml names only the version.
    $fixture = Join-Path $script:Root 'worktree-channel\hbstudio'
    New-FixtureRepo $fixture
    foreach ($relative in @('ops\worktree.ps1', 'tools\lib\tokens.ps1')) {
        $target = Join-Path $fixture $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    Write-Text (Join-Path $fixture 'rust-toolchain.toml') "[toolchain]`nchannel = `"1.98.1`"`n"
    [void](Invoke-FixtureGit $fixture @('add', '-A'))
    [void](Invoke-FixtureGit $fixture @('commit', '-q', '-m', 'worktree channel fixture'))
    $fixtureHead = (Invoke-FixtureGit $fixture @('rev-parse', 'HEAD')).Trim()
    $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $fixture 'ops\worktree.ps1'), '-Action', 'Add', '-Lane', 'n97', '-Package', 'S9-9', '-Base', $fixtureHead, '-DryRun') 'worktree-channel-without-host.log'
    Record 'worktree-channel-without-host-refused' ($run.Code -eq 1 -and $run.Text -match "REFUSED: rust-toolchain\.toml names the toolchain '1\.98\.1'; this script needs <version>-x86_64-pc-windows-msvc\." -and $run.Text -notmatch '> ') "exit $($run.Code): $($run.Text)"
}

# ---- toolchain file and cargo configuration (IMP-002, IMP-012) -----------------------------

function Test-ToolchainFile {
    # rust-toolchain.toml names the pinned toolchain with its host, and rustup takes it from the file
    # alone: in a fixture folder holding a copy of the file (below this worktree, whose own override
    # it must win over), rustup show active-toolchain names the pinned toolchain because of that file,
    # and rustc there says host msvc. Read only: RUSTUP_AUTO_INSTALL=0, and the toolchain is the one
    # ops\env.ps1 has checked for this shell. With the version alone in the file, rustup would take
    # the machine default host (on this PC GNU).
    $text = [IO.File]::ReadAllText((Join-Path $script:Repo 'rust-toolchain.toml'))
    $channel = [regex]::Match($text, '(?m)^channel\s*=\s*"([^"]+)"').Groups[1].Value
    $components = [regex]::Match($text, '(?m)^components\s*=\s*\[(.*)\]').Groups[1].Value
    Record 'toolchain-file-names-the-msvc-host' ($channel -ceq $script:Pinned -and $components -match '"rustfmt"' -and $components -match '"clippy"') "channel '$channel', components [$components]"
    $dir = Join-Path $script:Root 'toolchain-file\sub dir'
    [void][IO.Directory]::CreateDirectory($dir)
    $file = Join-Path (Split-Path -Parent $dir) 'rust-toolchain.toml'
    [IO.File]::Copy((Join-Path $script:Repo 'rust-toolchain.toml'), $file)
    $rustup = Join-Path $env:USERPROFILE '.cargo\bin\rustup.exe'
    $rustc = Join-Path $env:USERPROFILE '.cargo\bin\rustc.exe'
    $previous = $env:RUSTUP_AUTO_INSTALL
    Push-Location -LiteralPath $dir
    try {
        $env:RUSTUP_AUTO_INSTALL = '0'
        $active = Invoke-Native $rustup @('show', 'active-toolchain') 'toolchain-file-active.log'
        $versions = Invoke-Native $rustc @('-vV') 'toolchain-file-rustc.log'
    } finally {
        Pop-Location
        $env:RUSTUP_AUTO_INSTALL = $previous
    }
    $expected = $script:Pinned + " (overridden by '" + $file + "')"
    Record 'toolchain-file-picks-msvc-by-itself' ($active.Code -eq 0 -and [string]::Equals($active.Text.Trim(), $expected, [StringComparison]::OrdinalIgnoreCase) -and
        $versions.Text -match '(?m)^host: x86_64-pc-windows-msvc$' -and $versions.Text -match '(?m)^release: 1\.98\.1$') "rustup: $($active.Text); rustc: $($versions.Text)"

    # .cargo\config.toml sets no build jobs, so a plain cargo build takes cargo's default for the
    # PC; the text the gate and tools\vendor.ps1 write (Format-VendorConfig) holds none either.
    $config = [IO.File]::ReadAllText((Join-Path $script:Repo '.cargo\config.toml'))
    $written = Format-VendorConfig @() 'vendor'
    $none = { param($t) $t -notmatch '(?m)^\s*\[build\]' -and $t -notmatch '(?m)^\s*jobs\s*=' -and $t -notmatch '(?m)^\s*build\.jobs\s*=' }
    Record 'cargo-config-sets-no-jobs' ((& $none $config) -and (& $none $written)) 'a [build] table or a jobs key is in .cargo\config.toml or in what Format-VendorConfig writes'
}

function Test-ThisRepository {
    # This repository's own tools\cargo.ps1 tells the arrangement as this test does, from git's
    # common folder: on the development PC (integration tree hbstudio with hbstudio-wt beside it) it
    # keeps the build-token rules and says nothing of the arrangement; in a clone elsewhere it says
    # it is not the arrangement. cargo --version needs no slot and builds nothing.
    $common = [IO.Path]::GetFullPath((Invoke-Native 'git' @('-C', $script:Repo, 'rev-parse', '--path-format=absolute', '--git-common-dir') '').Text.Trim())
    $main = Split-Path -Parent $common
    $arranged = [string]::Equals((Split-Path -Leaf $common), '.git', [StringComparison]::OrdinalIgnoreCase) -and
        [string]::Equals((Split-Path -Leaf $main), 'hbstudio', [StringComparison]::OrdinalIgnoreCase) -and
        (Test-Path -LiteralPath (Join-Path (Split-Path -Parent $main) 'hbstudio-wt') -PathType Container)
    $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $script:Repo 'tools\cargo.ps1'), '--version') 'this-repository-cargo.log'
    $said = $run.Text -match '(?m)^\[cargo\.ps1\] not the multi-worktree arrangement '
    Record 'this-repository-arrangement-as-the-scripts-tell-it' ($run.Code -eq 0 -and $said -eq (-not $arranged) -and $run.Text -match '(?m)^cargo 1\.98\.1') "arrangement by git's common folder: $arranged; exit $($run.Code): $($run.Text)"
}
# ---- cmd.exe entry points (ops\env.cmd, ops\setup.cmd, tools\cargo.cmd, tools\gate.cmd) -----
# They run in cmd.exe (/d: no AutoRun) with a PATH that holds no folder with powershell.exe or
# pwsh.exe and, first, a folder whose powershell.exe and pwsh.exe are stand-ins that record any
# start: nothing the scripts start may start PowerShell. cargo, rustup and rustc, which the scripts
# find at the fixed place %USERPROFILE%\.cargo\bin, are stand-ins in a fixture profile wherever a
# case must not touch the real toolchain; the real ones run only for read-only commands, a test
# program and builds of a fixture workspace. Every repository changed here is a fixture repository
# under target\gate-selftest\ (rustup's state is only read, never set).

$script:CmdExe = Join-Path $env:SystemRoot 'System32\cmd.exe'
$script:Csc = Join-Path $env:SystemRoot 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$script:Oem = [Text.Encoding]::GetEncoding([Globalization.CultureInfo]::CurrentCulture.TextInfo.OEMCodePage)
$script:Pinned = '1.98.1-x86_64-pc-windows-msvc'
$script:CmdPath = $env:PATH
$script:Hangul = [string][char]0xD55C + [char]0xAE00

$script:StandInSource = @'
// Stand-in for a program the cmd.exe scripts start (tools\test-gate.ps1). Each start is recorded in
// calls\<name>-<pid>.txt beside it: name, process id, CARGO_BUILD_JOBS, CARGO_INCREMENTAL and
// RUSTUP_AUTO_INSTALL ("-" when unset), the current folder and every argument, both as UTF-16 code
// units in hex. The file
// <name>.reply beside it says what to answer: blocks "when <arguments joined by spaces>" (a last
// "when *" matches anything) with lines "out <text>" (<TAB> is a tab), "exit <code>" and "hold" (writes
// calls\<name>-<pid>.holding and waits until it is killed).
using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Text;
using System.Threading;

public static class StandIn
{
    static string Hex(string text)
    {
        var hex = new StringBuilder();
        foreach (char c in text) hex.Append(((int)c).ToString("x4"));
        return hex.ToString();
    }

    public static int Main(string[] args)
    {
        string exe = Assembly.GetEntryAssembly().Location;
        string dir = Path.GetDirectoryName(exe);
        string name = Path.GetFileNameWithoutExtension(exe).ToLowerInvariant();
        int pid = Process.GetCurrentProcess().Id;
        var record = new StringBuilder(name + "\t" + pid);
        foreach (string key in new[] { "CARGO_BUILD_JOBS", "CARGO_INCREMENTAL", "RUSTUP_AUTO_INSTALL" })
            record.Append("\t" + (Environment.GetEnvironmentVariable(key) ?? "-"));
        record.Append("\t" + Hex(Environment.CurrentDirectory));
        foreach (string argument in args) record.Append("\t" + Hex(argument));
        string calls = Path.Combine(dir, "calls");
        Directory.CreateDirectory(calls);
        File.WriteAllText(Path.Combine(calls, name + "-" + pid + ".txt"), record.ToString() + "\n");
        string reply = Path.Combine(dir, name + ".reply");
        if (!File.Exists(reply)) return 0;
        string joined = string.Join(" ", args);
        bool active = false;
        foreach (string line in File.ReadAllLines(reply))
        {
            if (line.StartsWith("when "))
            {
                if (active) break;
                string key = line.Substring(5);
                active = key == "*" || key == joined;
                continue;
            }
            if (!active) continue;
            if (line.StartsWith("out ")) Console.WriteLine(line.Substring(4).Replace("<TAB>", "\t"));
            else if (line.StartsWith("exit ")) return int.Parse(line.Substring(5));
            else if (line == "hold")
            {
                File.WriteAllText(Path.Combine(calls, name + "-" + pid + ".holding"), "");
                Thread.Sleep(600000);
            }
        }
        return 0;
    }
}
'@

function Write-Bytes([string]$Path, [byte[]]$Bytes) {
    $dir = Split-Path -Parent $Path
    if ($dir) { [void][IO.Directory]::CreateDirectory($dir) }
    [IO.File]::WriteAllBytes($Path, $Bytes)
}

function ConvertFrom-Hex([string]$Hex) {
    $text = New-Object Text.StringBuilder
    for ($k = 0; $k + 4 -le $Hex.Length; $k += 4) { [void]$text.Append([char][Convert]::ToInt32($Hex.Substring($k, 4), 16)) }
    return $text.ToString()
}

function Test-SameList([string[]]$Actual, [string[]]$Expected) {
    if (@($Actual).Count -ne @($Expected).Count) { return $false }
    for ($k = 0; $k -lt @($Expected).Count; $k++) { if (-not [string]::Equals(@($Actual)[$k], @($Expected)[$k], [StringComparison]::Ordinal)) { return $false } }
    return $true
}

function Format-Items([string[]]$Items) { return '[' + ((@($Items) | ForEach-Object { "'$_'" }) -join ', ') + ']' }

function New-StandInFolder([string]$Dir, [string[]]$Names) {
    [void][IO.Directory]::CreateDirectory($Dir)
    foreach ($name in $Names) { [IO.File]::Copy($script:StandInExe, (Join-Path $Dir "$name.exe"), $true) }
}

function Set-Reply([string]$Dir, [string]$Name, [string]$Text) { Write-Text (Join-Path $Dir "$Name.reply") $Text }

function Clear-Calls([string]$Dir) {
    $calls = Join-Path $Dir 'calls'
    if (Test-Path -LiteralPath $calls) { Remove-Item -LiteralPath $calls -Recurse -Force }
}

function Get-Calls([string]$Dir, [string]$Name) {
    $calls = Join-Path $Dir 'calls'
    if (-not (Test-Path -LiteralPath $calls)) { return @() }
    return @(Get-ChildItem -LiteralPath $calls -Filter "$Name-*.txt" | Sort-Object LastWriteTimeUtc | ForEach-Object {
        $fields = [IO.File]::ReadAllText($_.FullName).TrimEnd("`n").Split("`t")
        $arguments = @()
        for ($k = 6; $k -lt $fields.Length; $k++) { $arguments += ,(ConvertFrom-Hex $fields[$k]) }
        [pscustomobject]@{ Pid = [int]$fields[1]; Jobs = $fields[2]; Incremental = $fields[3]; AutoInstall = $fields[4]; Cwd = (ConvertFrom-Hex $fields[5]); Arguments = $arguments }
    })
}

function Get-CallsWith([string]$Dir, [string]$Name, [string[]]$Arguments) {
    return @(Get-Calls $Dir $Name | Where-Object { Test-SameList $_.Arguments $Arguments })
}

function New-CmdInfo([string]$Arguments, [string]$Cwd, [hashtable]$Environment, [string]$Program = $script:CmdExe) {
    $info = New-Object Diagnostics.ProcessStartInfo($Program, $Arguments)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.WorkingDirectory = $Cwd
    $info.EnvironmentVariables['PATH'] = $script:CmdPath
    # What the cases check must come from the scripts, not from this process (Invoke-HbsCargo
    # leaves CARGO_BUILD_JOBS and CARGO_INCREMENTAL set here).
    foreach ($name in @('CARGO_BUILD_JOBS', 'CARGO_INCREMENTAL', 'CARGO_TARGET_DIR', 'RUSTUP_TOOLCHAIN', 'GIT_TERMINAL_PROMPT', 'GCM_INTERACTIVE', 'GPUI_FXC_PATH')) {
        if ($info.EnvironmentVariables.ContainsKey($name)) { $info.EnvironmentVariables.Remove($name) }
    }
    foreach ($name in @($Environment.Keys)) { $info.EnvironmentVariables[$name] = [string]$Environment[$name] }
    return $info
}

function Invoke-StartInfo([Diagnostics.ProcessStartInfo]$Info, [string]$Label, [int]$TimeoutSeconds) {
    # Runs $Info to its end; stdout, then stderr, read as the console's code page (the scripts' own
    # lines are ASCII).
    $Info.RedirectStandardOutput = $true
    $Info.RedirectStandardError = $true
    $Info.StandardOutputEncoding = $script:Oem
    $Info.StandardErrorEncoding = $script:Oem
    $process = [Diagnostics.Process]::Start($Info)
    try {
        $out = $process.StandardOutput.ReadToEndAsync()
        $err = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
            $process.Kill()
            throw "$Label did not end within $TimeoutSeconds s"
        }
        $process.WaitForExit()
        $code = $process.ExitCode
        $text = ($out.Result + $err.Result).Replace("`r`n", "`n").TrimEnd("`n")
    } finally { $process.Dispose() }
    return [pscustomobject]@{ Code = $code; Text = $text }
}

function Invoke-CmdLine([string]$Line, [string]$Cwd, [hashtable]$Environment = @{}, [string]$LogName = '', [switch]$Delayed, [int]$TimeoutSeconds = 600) {
    # One cmd.exe command line.
    $switches = '/d /s /c'
    if ($Delayed) { $switches = '/d /v:on /s /c' }
    $run = Invoke-StartInfo (New-CmdInfo ($switches + ' "' + $Line + '"') $Cwd $Environment) "cmd.exe /c $Line" $TimeoutSeconds
    if ($LogName) { Write-Text (Join-Path $script:Logs $LogName) ("> $Line`n" + $run.Text + "`n") }
    return $run
}

function Invoke-PsFile([string]$File, [string[]]$Arguments, [string]$Cwd, [hashtable]$Environment, [string]$LogName) {
    # One run of a .ps1 file in its own powershell.exe, started as a person starts it with -File, with
    # the PATH and the environment of the cmd.exe cases (New-CmdInfo).
    $line = '-NoProfile -ExecutionPolicy Bypass -File "' + $File + '"'
    foreach ($argument in $Arguments) { $line += ' ' + $argument }
    $run = Invoke-StartInfo (New-CmdInfo $line $Cwd $Environment (Join-Path $PSHOME 'powershell.exe')) "powershell.exe -File $File" 600
    if ($LogName) { Write-Text (Join-Path $script:Logs $LogName) ("> powershell.exe $line`n" + $run.Text + "`n") }
    return $run
}

function Start-CmdLine([string]$Line, [string]$Cwd, [hashtable]$Environment, [string]$OutFile) {
    # A cmd.exe command line left running; its output goes to $OutFile (Read-SharedText).
    return [Diagnostics.Process]::Start((New-CmdInfo ('/d /s /c "' + $Line + ' > "' + $OutFile + '" 2>&1"') $Cwd $Environment))
}

function Read-SharedText([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    $stream = [IO.File]::Open($Path, [IO.FileMode]::Open, [IO.FileAccess]::Read, ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try { return (New-Object IO.StreamReader($stream, $script:Oem)).ReadToEnd().Replace("`r`n", "`n") } finally { $stream.Dispose() }
}

function Wait-Until([scriptblock]$Condition, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -ge $deadline) { return $false }
        Start-Sleep -Milliseconds 200
    }
    return $true
}

function Get-InnerMessage($ErrorRecord) {
    # The message of an exception thrown inside a .NET method called from here.
    $exception = $ErrorRecord.Exception
    while (($exception -is [Management.Automation.MethodInvocationException] -or $exception -is [Reflection.TargetInvocationException]) -and $null -ne $exception.InnerException) {
        $exception = $exception.InnerException
    }
    return $exception.Message
}

function Stop-FixtureProcesses([string]$Base) {
    # Ends what a failed case may have left running: the helper, stand-ins and cmd.exe started
    # from the fixture folder.
    foreach ($process in @(Get-Process -Name 'hbs-cargo', 'cargo', 'rustup', 'rustc', 'powershell', 'pwsh' -ErrorAction SilentlyContinue)) {
        $path = $null
        try { $path = $process.Path } catch [ComponentModel.Win32Exception] { $path = $null }
        if ($path -and $path.StartsWith($Base, [StringComparison]::OrdinalIgnoreCase) -and -not $process.HasExited) { $process.Kill() }
    }
}

function New-CmdFixture {
    # A fixture repository in a folder with a space and parentheses, laid out as the multi-worktree
    # arrangement (named hbstudio, a folder hbstudio-wt beside it), holding copies of the scripts
    # under test, the repository's rust-toolchain.toml and a one-crate workspace; a fixture profile
    # with stand-ins; the trap folder. (The trees outside the arrangement are made from it later,
    # New-OtherTrees.)
    $base = Join-Path $script:Root 'cmd x (y)'
    $repo = Join-Path $base 'hbstudio'
    New-FixtureRepo $repo
    [void][IO.Directory]::CreateDirectory((Join-Path $base 'hbstudio-wt'))
    foreach ($relative in @('ops\env.cmd', 'ops\env.ps1', 'ops\setup.cmd', 'ops\build-app.cmd', 'ops\build-app.ps1', 'ops\package-app.cmd', 'ops\package-app.ps1', 'ops\hooks\pre-commit', 'tools\cargo.cmd', 'tools\cargo.ps1', 'tools\lib\TokenNative.cs', 'tools\lib\tokens.ps1', 'rust-toolchain.toml')) {
        $target = Join-Path $repo $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    # What ops\build-app.ps1 and ops\build-app.cmd copy into the app folder.
    foreach ($folder in @('packs', 'templates')) { Copy-Tree (Join-Path $script:Repo $folder) (Join-Path $repo $folder) }
    Write-Text (Join-Path $repo '.gitignore') "target/`n"
    # The version ops\package-app.ps1 and ops\package-app.cmd name the ZIP by.
    Write-Text (Join-Path $repo 'Cargo.toml') "[workspace]`nresolver = `"2`"`nmembers = [`"argdump`"]`n`n[workspace.package]`nversion = `"7.8.9`"`n"
    Write-Text (Join-Path $repo 'argdump\Cargo.toml') "[package]`nname = `"argdump`"`nversion = `"0.1.0`"`nedition = `"2021`"`npublish = false`n"
    Write-Text (Join-Path $repo 'argdump\src\main.rs') @'
//! Fixture program of tools/test-gate.ps1: prints each argument as UTF-16 code units in hex.
fn main() {
    for argument in std::env::args().skip(1) {
        let hex: String = argument.encode_utf16().map(|unit| format!("{unit:04x}")).collect();
        println!("arg {hex}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds() {
        assert_eq!(1 + 1, 2);
    }
}
'@
    [void](Invoke-FixtureGit $repo @('add', '-A'))
    [void](Invoke-FixtureGit $repo @('commit', '-q', '-m', 'cmd fixture'))

    $standInDir = Join-Path $base 'standin'
    Write-Text (Join-Path $standInDir 'standin.cs') $script:StandInSource
    $script:StandInExe = Join-Path $standInDir 'standin.exe'
    $build = Invoke-Native $script:Csc @('/nologo', '/noconfig', '/r:System.dll', "/out:$($script:StandInExe)", (Join-Path $standInDir 'standin.cs')) 'cmd-standin-build.log'
    if ($build.Code -ne 0) { throw "The stand-in program did not build: $($build.Text)" }
    $fakeProfile = Join-Path $base 'profile'
    $bin = Join-Path $fakeProfile '.cargo\bin'
    New-StandInFolder $bin @('cargo', 'rustup', 'rustc')
    $noCargo = Join-Path $base 'profile-nocargo'
    New-StandInFolder (Join-Path $noCargo '.cargo\bin') @('rustup', 'rustc')
    $noRustup = Join-Path $base 'profile-norustup'
    New-StandInFolder (Join-Path $noRustup '.cargo\bin') @('cargo', 'rustc')
    # A stand-in for reg.exe: the policy cases of ops\setup.cmd run a copy whose one reg.exe line
    # names it (Test-SetupPolicy).
    $reg = Join-Path $base 'reg'
    New-StandInFolder $reg @('reg')
    $trap = Join-Path $base 'trap'
    New-StandInFolder $trap @('powershell', 'pwsh')
    $entries = @($env:PATH -split ';' | Where-Object {
        $dir = $_.Trim().Trim('"')
        $dir.Length -gt 0 -and -not (Test-Path -LiteralPath (Join-Path $dir 'powershell.exe')) -and -not (Test-Path -LiteralPath (Join-Path $dir 'pwsh.exe'))
    })
    $script:CmdPath = (@($trap) + $entries) -join ';'
    return [pscustomobject]@{ Base = $base; Repo = $repo; Profile = $fakeProfile; Bin = $bin; NoCargo = $noCargo; NoRustup = $noRustup; Reg = $reg; Trap = $trap
        Lock = (Join-Path $repo '.git\hbs-build-tokens'); Helper = $null; Bundle = $null; Clone = $null; Layout = $null; Notices = $null; Drivers = $null; Manual = $null }
}

function Get-PowerShellNames([string]$Text) {
    # The lines of the batch text $Text that could start PowerShell: any that names powershell.exe
    # or pwsh, and any other but a rem line that names powershell outside its double-quoted
    # strings. ops\setup.cmd reports the PowerShell execution policy: it names PowerShell in rem
    # lines, in the texts it sets and in the registry keys it reads, never as a program.
    $found = @()
    foreach ($line in $Text.Split([char]"`n")) {
        $trimmed = $line.Trim()
        if ($trimmed -match '(?i)powershell\.exe|pwsh') { $found += $trimmed; continue }
        if ($trimmed -match '(?i)^@?rem(\s|$)') { continue }
        if (($trimmed -replace '"[^"]*"', '""') -match '(?i)powershell') { $found += $trimmed }
    }
    return ,$found
}

function Test-CmdStatic {
    # The scripts and the helper's source name no PowerShell program; the PATH the cases use finds
    # only the trap's powershell.exe.
    $files = @(@(Get-ChildItem -LiteralPath (Join-Path $script:Repo 'ops') -Filter '*.cmd') + @(Get-ChildItem -LiteralPath (Join-Path $script:Repo 'tools') -Filter '*.cmd'))
    $names = @($files | ForEach-Object { $_.Name } | Sort-Object) -join ','
    $hits = @($files | Where-Object { (Get-PowerShellNames ([IO.File]::ReadAllText($_.FullName))).Count -gt 0 } | ForEach-Object { $_.Name })
    # The rule itself: a bare command, a quoted program path, pwsh and a call after & are caught; a
    # rem line, a set text and a quoted registry key are not.
    $caught = @('powershell -NoProfile -File x.ps1', '"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -File x.ps1', 'pwsh -c 1', 'echo a & PowerShell -c 1') | Where-Object { (Get-PowerShellNames $_).Count -eq 1 }
    $passed = @('rem The PowerShell execution policy', 'set "_hbs_text=a PowerShell started as powershell -ExecutionPolicy Bypass runs them"', '"%_hbs_reg%" query "HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell" /v EnableScripts') | Where-Object { (Get-PowerShellNames $_).Count -eq 0 }
    Record 'cmd-scripts-powershell-rule' (@($caught).Count -eq 4 -and @($passed).Count -eq 3) "caught $(@($caught).Count) of 4, passed $(@($passed).Count) of 3"
    $source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'lib\TokenNative.cs'))
    $regions = [regex]::Matches($source, '(?s)#if HBS_CARGO_EXE(.*?)#endif')
    foreach ($region in $regions) { if ($region.Groups[1].Value -match '(?i)powershell|pwsh') { $hits += 'lib\TokenNative.cs (HBS_CARGO_EXE)' } }
    Record 'cmd-scripts-name-no-powershell' ($names -ceq 'build-app.cmd,cargo.cmd,env.cmd,gate.cmd,package-app.cmd,setup.cmd' -and $regions.Count -eq 2 -and $hits.Count -eq 0) "scripts: $names; helper regions: $($regions.Count); naming PowerShell: $($hits -join ', ')"
}

function Invoke-EnvScript([string]$Shell, [string]$Repo, [string]$Cwd, [hashtable]$Environment, [string]$LogName, [int]$Times = 1) {
    # $Times calls of ops\env.<Shell> of the tree $Repo in one session (cmd.exe, or one PowerShell
    # process that calls the .ps1 as a person types .\ops\env.ps1 and reports a refusal as
    # "[env.ps1] REFUSED: <message>"), then that session's exit code, PATH and git variables: Code,
    # Lines (the scripts' own lines), Path, Prompt, Manager, Text.
    if ($Shell -eq 'cmd') {
        $call = '"' + (Join-Path $Repo 'ops\env.cmd') + '"'
        $run = Invoke-CmdLine (((@($call) * $Times) -join ' & ') + ' & echo [exit=!errorlevel!] [path=!PATH!] [gtp=!GIT_TERMINAL_PROMPT!] [gcm=!GCM_INTERACTIVE!]') $Cwd $Environment $LogName -Delayed
    } else {
        $call = "& '" + (Join-Path $Repo 'ops\env.ps1') + "'"
        $script = "`$code = 0; try { " + ((@($call) * $Times) -join '; ') + " } catch { Write-Host ('[env.ps1] REFUSED: ' + `$_.Exception.Message); `$code = 1 }; " +
            "Write-Host ('[exit=' + `$code + '] [path=' + `$env:Path + '] [gtp=' + `$env:GIT_TERMINAL_PROMPT + '] [gcm=' + `$env:GCM_INTERACTIVE + ']'); exit `$code"
        $run = Invoke-StartInfo (New-CmdInfo ('-NoProfile -ExecutionPolicy Bypass -Command "' + $script + '"') $Cwd $Environment (Join-Path $PSHOME 'powershell.exe')) 'powershell.exe env.ps1' 120
        if ($LogName) { Write-Text (Join-Path $script:Logs $LogName) ("> env.ps1 x$Times in $Cwd`n" + $run.Text + "`n") }
    }
    $tail = [regex]::Match($run.Text, '(?m)^\[exit=(\d+)\] \[path=(.*)\] \[gtp=(.*)\] \[gcm=(.*?)\] *$')
    $code = -1; $path = ''; $prompt = ''; $manager = ''
    if ($tail.Success) { $code = [int]$tail.Groups[1].Value; $path = $tail.Groups[2].Value; $prompt = $tail.Groups[3].Value; $manager = $tail.Groups[4].Value }
    $lines = @($run.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 -and $_ -notmatch '^\[exit=' } | ForEach-Object { $_.TrimEnd() })
    return [pscustomobject]@{ Code = $code; Lines = $lines; Path = $path; Prompt = $prompt; Manager = $manager; Text = $run.Text }
}

function Test-EnvScripts($Fixture) {
    # ops\env.cmd and ops\env.ps1, the same cases for both: the toolchain comes from the tree's
    # rust-toolchain.toml (no override), rustup is asked which toolchain the folder gets before
    # rustc starts, and rustc is not started outside the tree or when rustup names another.
    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $below = Join-Path $repo 'sub dir'
    [void][IO.Directory]::CreateDirectory($below)
    # A folder whose path starts with the tree's path as a string but is not below it.
    $prefix = Join-Path $Fixture.Base 'hbstudio-wt'
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    $rustcOk = "when -vV`nout rustc 1.98.1 (48a229cea 2026-09-01)`nout binary: rustc`nout host: x86_64-pc-windows-msvc`nout release: 1.98.1`nout LLVM version: 21.1.0`n"
    $listed = "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`nout $($script:Pinned)`n"
    $active = $listed + "when show active-toolchain`nout $($script:Pinned) (overridden by '$repo\rust-toolchain.toml')`n"
    $other = $listed + "when show active-toolchain`nout stable-x86_64-pc-windows-gnu (default)`n"
    $failing = $listed + "when show active-toolchain`nout error: the toolchain file at '$repo\rust-toolchain.toml' specifies an uninstalled toolchain`nexit 1`n"
    # rustup 1.29.3 answers a toolchain file that names a host tuple of a toolchain that is not
    # installed with this error; the scripts must say what to do before rustup is asked.
    $absent = "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`nwhen show active-toolchain`nout error: target tuple in channel name '$($script:Pinned)'`nexit 1`n"
    $none = [regex]::Escape($script:Pinned)
    foreach ($shell in @('cmd', 'ps1')) {
        Set-Reply $bin 'rustup' $active
        Set-Reply $bin 'rustc' $rustcOk
        Clear-Calls $bin
        $run = Invoke-EnvScript $shell $repo $below $fakeProfile "env-$shell-ok.log"
        $shows = @(Get-CallsWith $bin 'rustup' @('show', 'active-toolchain'))
        $lists = @(Get-CallsWith $bin 'rustup' @('toolchain', 'list'))
        $ok = $run.Code -eq 0 -and $run.Lines.Count -eq 1 -and $run.Lines[0] -match ('^hbstudio env OK: release: 1\.98\.1, host: x86_64-pc-windows-msvc, cwd=' + [regex]::Escape($below) + '$') -and
            $run.Path.StartsWith($bin + ';', [StringComparison]::OrdinalIgnoreCase) -and $run.Prompt -eq '0' -and $run.Manager -eq 'never' -and
            @(Get-Calls $bin 'rustup').Count -eq 2 -and $shows.Count -eq 1 -and $shows[0].AutoInstall -eq '0' -and [string]::Equals($shows[0].Cwd, $below, [StringComparison]::OrdinalIgnoreCase) -and
            $lists.Count -eq 1 -and [string]::Equals($lists[0].Cwd.TrimEnd('\'), $bin, [StringComparison]::OrdinalIgnoreCase) -and @(Get-Calls $bin 'rustc').Count -ge 1
        Record "env-$shell-ok-by-the-toolchain-file" $ok "exit $($run.Code); rustup show calls $($shows.Count) (auto-install $(if ($shows.Count) { $shows[0].AutoInstall })), toolchain list calls $($lists.Count) (in $(if ($lists.Count) { $lists[0].Cwd })): $($run.Text)"
        $run = Invoke-EnvScript $shell $repo $below $fakeProfile "env-$shell-twice.log" 2
        Record "env-$shell-cargo-bin-first-once" ($run.Code -eq 0 -and $run.Path.StartsWith($bin + ';', [StringComparison]::OrdinalIgnoreCase) -and -not $run.Path.StartsWith($bin + ';' + $bin + ';', [StringComparison]::OrdinalIgnoreCase)) "PATH starts: $($run.Path.Substring(0, [Math]::Min(200, $run.Path.Length)))"

        # Each stop: one reason, exit 1, and rustup or rustc not started where the check comes
        # before them.
        $cases = @(
            [pscustomobject]@{ Name = 'no-cargo'; Environment = @{ USERPROFILE = $Fixture.NoCargo }; Cwd = $below; Rustup = $active; Rustc = $rustcOk; Bin = (Join-Path $Fixture.NoCargo '.cargo\bin')
                Reason = ('cargo\.exe not found in ' + [regex]::Escape((Join-Path $Fixture.NoCargo '.cargo\bin'))); RustupRuns = $false; RustcRuns = $false }
            [pscustomobject]@{ Name = 'no-rustup'; Environment = @{ USERPROFILE = $Fixture.NoRustup }; Cwd = $below; Rustup = $active; Rustc = $rustcOk; Bin = (Join-Path $Fixture.NoRustup '.cargo\bin')
                Reason = ('rustup\.exe not found in ' + [regex]::Escape((Join-Path $Fixture.NoRustup '.cargo\bin'))); RustupRuns = $false; RustcRuns = $false }
            [pscustomobject]@{ Name = 'target-dir-set'; Environment = @{ USERPROFILE = $Fixture.Profile; CARGO_TARGET_DIR = 'D:\elsewhere' }; Cwd = $below; Rustup = $active; Rustc = $rustcOk; Bin = $bin
                Reason = 'CARGO_TARGET_DIR is set \(D:\\elsewhere\)\. Every worktree must use its own target folder\.'; RustupRuns = $false; RustcRuns = $false }
            [pscustomobject]@{ Name = 'rustup-toolchain-set'; Environment = @{ USERPROFILE = $Fixture.Profile; RUSTUP_TOOLCHAIN = 'stable' }; Cwd = $below; Rustup = $active; Rustc = $rustcOk; Bin = $bin
                Reason = 'RUSTUP_TOOLCHAIN is set \(stable\)\. This repository selects the toolchain with rust-toolchain\.toml\.'; RustupRuns = $false; RustcRuns = $false }
            [pscustomobject]@{ Name = 'outside-the-tree'; Environment = $fakeProfile; Cwd = $prefix; Rustup = $active; Rustc = $rustcOk; Bin = $bin
                Reason = ('The current folder \(' + [regex]::Escape($prefix) + '\) is not inside this tree \(' + [regex]::Escape($repo) + '\)\. Run env\.' + $shell + ' with the current folder inside the tree\. rustc was not started\.'); RustupRuns = $false; RustcRuns = $false }
            [pscustomobject]@{ Name = 'toolchain-not-installed'; Environment = $fakeProfile; Cwd = $below; Rustup = $absent; Rustc = $rustcOk; Bin = $bin
                Reason = "The toolchain $none is not installed \(rustup toolchain list\)\. To do: ops\\setup\.cmd apply\. rustc was not started\."; RustupRuns = $true; RustcRuns = $false; ShowRuns = $false }
            [pscustomobject]@{ Name = 'rustup-names-another'; Environment = $fakeProfile; Cwd = $below; Rustup = $other; Rustc = $rustcOk; Bin = $bin
                Reason = ("rustup show active-toolchain answers 'stable-x86_64-pc-windows-gnu \(default\)' for this folder, not $none \(the tree's rust-toolchain\.toml names it\)\. rustc was not started\."); RustupRuns = $true; RustcRuns = $false }
            [pscustomobject]@{ Name = 'rustup-show-fails'; Environment = $fakeProfile; Cwd = $below; Rustup = $failing; Rustc = $rustcOk; Bin = $bin
                Reason = ("rustup show active-toolchain answers 'error: the toolchain file at '" + [regex]::Escape("$repo\rust-toolchain.toml") + "' specifies an uninstalled toolchain' for this folder, not $none \(the tree's rust-toolchain\.toml names it\)\. rustc was not started\."); RustupRuns = $true; RustcRuns = $false }
            [pscustomobject]@{ Name = 'wrong-toolchain'; Environment = $fakeProfile; Cwd = $below; Rustup = $active; Bin = $bin
                Rustc = "when -vV`nout rustc 1.98.1 (48a229cea 2026-09-01)`nout host: x86_64-pc-windows-gnu`nout release: 1.98.1`n"
                Reason = "Wrong toolchain \(release: 1\.98\.1 / host: x86_64-pc-windows-gnu\)\. This tree needs $none, which its rust-toolchain\.toml names\."; RustupRuns = $true; RustcRuns = $true }
            [pscustomobject]@{ Name = 'rustc-fails'; Environment = $fakeProfile; Cwd = $below; Rustup = $active; Rustc = "when -vV`nexit 3`n"; Bin = $bin
                Reason = 'rustc -vV failed \(exit 3\)'; RustupRuns = $true; RustcRuns = $true }
        )
        foreach ($case in $cases) {
            [void][IO.Directory]::CreateDirectory($case.Cwd)
            Set-Reply $case.Bin 'rustup' $case.Rustup
            Set-Reply $case.Bin 'rustc' $case.Rustc
            Clear-Calls $case.Bin
            $run = Invoke-EnvScript $shell $repo $case.Cwd $case.Environment "env-$shell-$($case.Name).log"
            $rustup = @(Get-Calls $case.Bin 'rustup').Count
            $shows = @(Get-CallsWith $case.Bin 'rustup' @('show', 'active-toolchain')).Count
            $rustc = @(Get-Calls $case.Bin 'rustc').Count
            $showRuns = $case.RustupRuns
            if ($case.PSObject.Properties['ShowRuns']) { $showRuns = $case.ShowRuns }
            $ok = $run.Code -eq 1 -and $run.Lines.Count -eq 1 -and $run.Lines[0] -match ('^\[env\.' + $shell + '\] REFUSED: ' + $case.Reason + '$') -and
                (($rustup -gt 0) -eq $case.RustupRuns) -and (($shows -gt 0) -eq $showRuns) -and (($rustc -gt 0) -eq $case.RustcRuns)
            Record "env-$shell-$($case.Name)" $ok "exit $($run.Code), rustup started $rustup time(s) ($shows for show), rustc $rustc time(s): $($run.Text)"
        }
    }
    Set-Reply $bin 'rustup' $active
    Set-Reply $bin 'rustc' $rustcOk
    $run = Invoke-EnvScript 'cmd' $repo $below @{ USERPROFILE = $Fixture.Profile; CARGO_TARGET_DIR = 'D:\elsewhere' } 'env-cmd-refused-session.log'
    Record 'env-cmd-refusal-leaves-the-session' ($run.Code -eq 1 -and [string]::Equals($run.Path, $script:CmdPath, [StringComparison]::OrdinalIgnoreCase) -and $run.Prompt -ne '0') $run.Text

    # The real toolchain, in the fixture: its rust-toolchain.toml (a copy of the repository's) is
    # what rustup follows there, closer than this worktree's override.
    foreach ($shell in @('cmd', 'ps1')) {
        $run = Invoke-EnvScript $shell $repo $repo @{} "env-$shell-real.log"
        Record "env-$shell-real-toolchain" ($run.Code -eq 0 -and $run.Lines.Count -eq 1 -and $run.Lines[0] -match ('^hbstudio env OK: release: 1\.98\.1, host: x86_64-pc-windows-msvc, cwd=' + [regex]::Escape($repo) + '$')) "exit $($run.Code): $($run.Text)"
    }
}

function Test-CargoCmd($Fixture) {
    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    Set-Reply $bin 'cargo' "when build -j 4 -p hold`nhold`nwhen build -j 4 -p fail`nexit 7`nwhen *`nexit 0`n"
    $slotFiles = { @(Get-ChildItem -LiteralPath $Fixture.Lock -Filter 'slot-*.lock' -ErrorAction SilentlyContinue).Count }

    # Spaces, Hangul and the arguments after -- reach cargo unchanged; -j 4 goes after the
    # subcommand; the slot is taken and released; cargo sees CARGO_BUILD_JOBS=4, CARGO_INCREMENTAL=0.
    Clear-Calls $bin
    $run = Invoke-CmdLine ('tools\cargo.cmd test --features "a b" -p x -- "c d" ' + $script:Hangul + ' -- --exact "say \"hi\""') $repo $fakeProfile 'cargo-cmd-arguments.log'
    $expected = @('test', '-j', '4', '--features', 'a b', '-p', 'x', '--', 'c d', $script:Hangul, '--', '--exact', 'say "hi"')
    $calls = @(Get-Calls $bin 'cargo')
    $ok = $run.Code -eq 0 -and $calls.Count -eq 1 -and (Test-SameList $calls[0].Arguments $expected) -and $calls[0].Jobs -eq [string]$HbsCargoJobs -and
        $calls[0].Incremental -eq '0' -and $run.Text -match '(?m)^\[tokens\] slot-1 of 2 taken; free space ' -and $run.Text -match '(?m)^> cargo test -j 4 --features a b -p x -- c d ' -and (& $slotFiles) -eq 0
    Record 'cargo-cmd-arguments-unchanged' $ok ("exit $($run.Code); cargo got $(if ($calls.Count) { Format-Items $calls[0].Arguments } else { 'no call' })" +
        " jobs=$(if ($calls.Count) { $calls[0].Jobs }) incremental=$(if ($calls.Count) { $calls[0].Incremental }); slot files left: $(& $slotFiles); $($run.Text)")
    Clear-Calls $bin
    $run = Invoke-CmdLine 'tools\cargo.cmd build -p fail' $repo $fakeProfile 'cargo-cmd-exit-code.log'
    Record 'cargo-cmd-exit-code-is-cargos' ($run.Code -eq 7 -and @(Get-CallsWith $bin 'cargo' @('build', '-j', '4', '-p', 'fail')).Count -eq 1 -and (& $slotFiles) -eq 0) "exit $($run.Code); slot files left: $(& $slotFiles); $($run.Text)"
    # -v is --verbose: the build after it takes a slot.
    Clear-Calls $bin
    $run = Invoke-CmdLine 'tools\cargo.cmd -v build' $repo $fakeProfile 'cargo-cmd-verbose.log'
    Record 'cargo-cmd-verbose-build-takes-a-slot' ($run.Code -eq 0 -and $run.Text -match '\[tokens\] slot-1 of 2 taken' -and @(Get-CallsWith $bin 'cargo' @('-v', 'build', '-j', '4')).Count -eq 1) "exit $($run.Code): $($run.Text)"

    # Subcommands that never compile run without a slot and unchanged, with the same environment.
    foreach ($case in @(@('fmt', '--all', '--', '--check'), @('metadata', '--format-version', '1'), @('clean'))) {
        Clear-Calls $bin
        $run = Invoke-CmdLine ('tools\cargo.cmd ' + ($case -join ' ')) $repo $fakeProfile ('cargo-cmd-no-slot-' + $case[0] + '.log')
        $calls = @(Get-Calls $bin 'cargo')
        $ok = $run.Code -eq 0 -and $calls.Count -eq 1 -and (Test-SameList $calls[0].Arguments $case) -and $calls[0].Jobs -eq '4' -and $calls[0].Incremental -eq '0' -and
            $run.Text -notmatch '\[tokens\]' -and $run.Text -match ('(?m)^> cargo ' + [regex]::Escape($case -join ' ') + ' *$')
        Record ('cargo-cmd-no-slot-' + $case[0]) $ok "exit $($run.Code); cargo got $(if ($calls.Count) { Format-Items $calls[0].Arguments } else { 'no call' }): $($run.Text)"
    }

    # Refusals: one line, exit 2, cargo not started.
    $refusals = @(
        ,@('build -j 2', @{}, "Cargo jobs are fixed at 4 on this PC; got '-j 2'\.")
        ,@('build -j2', @{}, "Cargo jobs are fixed at 4 on this PC; got '-j2 2'\.")
        ,@('build --jobs=3', @{}, "Cargo jobs are fixed at 4 on this PC; got '--jobs=3 3'\.")
        ,@('+nightly build', @{}, "Toolchain overrides \(\+nightly\) are not allowed; the worktree's rustup override selects the toolchain\.")
        ,@('', @{}, 'No cargo arguments given\.')
        ,@('build', @{ CARGO_TARGET_DIR = 'D:\elsewhere' }, 'CARGO_TARGET_DIR is set \(D:\\elsewhere\); every worktree builds into its own target folder\.')
        ,@('fmt', @{ RUSTUP_TOOLCHAIN = 'stable' }, 'RUSTUP_TOOLCHAIN is set \(stable\); the rustup override selects the toolchain\.')
    )
    $failures = @()
    foreach ($refusal in $refusals) {
        Clear-Calls $bin
        $environment = @{ USERPROFILE = $Fixture.Profile } + $refusal[1]
        $run = Invoke-CmdLine ('tools\cargo.cmd ' + $refusal[0]).TrimEnd() $repo $environment
        $lines = @($run.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })
        if (-not ($run.Code -eq 2 -and $lines.Count -eq 1 -and $lines[0] -match ('^\[cargo\.cmd\] REFUSED: ' + $refusal[2] + ' *$') -and @(Get-Calls $bin 'cargo').Count -eq 0)) {
            $failures += "'$($refusal[0])': exit $($run.Code): $($run.Text)"
        }
    }
    Record 'cargo-cmd-refusals' ($failures.Count -eq 0) ($failures -join ' | ')

    # The helper is built again when its source changes; a source that does not compile is a
    # refusal with the compiler's messages, and cargo does not start.
    $source = Join-Path $repo 'tools\lib\TokenNative.cs'
    $original = [IO.File]::ReadAllBytes($source)
    $exe = Join-Path $repo 'target\hbs-tools\hbs-cargo.exe'
    $copy = Join-Path $repo 'target\hbs-tools\hbs-cargo.source.cs'
    $before = (Get-Item -LiteralPath $exe).LastWriteTimeUtc
    try {
        Write-Bytes $source ($original + $script:Utf8.GetBytes("// changed by tools/test-gate.ps1`n"))
        $run = Invoke-CmdLine 'tools\cargo.cmd fmt' $repo $fakeProfile 'cargo-cmd-rebuild.log'
        $same = [Convert]::ToBase64String([IO.File]::ReadAllBytes($copy)) -ceq [Convert]::ToBase64String([IO.File]::ReadAllBytes($source))
        Record 'cargo-cmd-rebuilds-a-changed-helper' ($run.Code -eq 0 -and $same -and (Get-Item -LiteralPath $exe).LastWriteTimeUtc -gt $before) "exit $($run.Code), copy equals source: $same; $($run.Text)"
        Write-Bytes $source ($original + $script:Utf8.GetBytes("this is not C#`n"))
        Clear-Calls $bin
        $run = Invoke-CmdLine 'tools\cargo.cmd fmt' $repo $fakeProfile 'cargo-cmd-helper-error.log'
        Record 'cargo-cmd-helper-that-does-not-compile' ($run.Code -eq 2 -and $run.Text -match 'error CS' -and $run.Text -match '(?m)^\[cargo\.cmd\] REFUSED: the C# compiler could not build tools\\lib\\TokenNative\.cs' -and @(Get-Calls $bin 'cargo').Count -eq 0 -and
            @(Get-ChildItem -LiteralPath (Split-Path -Parent $exe) -Filter '*.new' -ErrorAction SilentlyContinue).Count -eq 0) "exit $($run.Code): $($run.Text)"
    } finally {
        Write-Bytes $source $original
    }
    $run = Invoke-CmdLine 'tools\cargo.cmd fmt' $repo $fakeProfile 'cargo-cmd-rebuild-back.log'
    if ($run.Code -ne 0) { throw "tools\cargo.cmd did not rebuild its helper from the restored source: $($run.Text)" }
    # The helper as built from the source under test, for the in-process cases.
    $Fixture.Helper = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes($exe)).GetType('HbsTokens.CargoCmd', $true)
}

function Test-HelperRules($Fixture) {
    # The helper and tools\lib\tokens.ps1 hold the same values and make the same plan.
    $helper = $Fixture.Helper
    $values = "slots $($helper::Slots)/$HbsTokenSlots, free GB $($helper::MinFreeGB)/$HbsTokenMinFreeGB, minutes $($helper::TimeoutMinutes)/$HbsTokenTimeoutMinutes, jobs $($helper::CargoJobs)/$HbsCargoJobs"
    $ok = $helper::Slots -eq $HbsTokenSlots -and $helper::MinFreeGB -eq $HbsTokenMinFreeGB -and $helper::TimeoutMinutes -eq $HbsTokenTimeoutMinutes -and
        $helper::CargoJobs -eq $HbsCargoJobs -and (Test-SameList ($helper::NoTokenSubcommands) $HbsNoTokenSubcommands) -and (Test-SameList ($helper::JobsSubcommands) $HbsJobsSubcommands)
    Record 'cargo-rules-same-on-both-sides' $ok $values
    # hbs-gate.exe starts cargo fmt itself (its format stage) with the same CARGO_BUILD_JOBS; that the
    # value reaches cargo is tested there (cargo test -p hbs_gate).
    $set = [regex]::Matches([IO.File]::ReadAllText((Join-Path $script:Repo 'crates\hbs_gate\src\format.rs')), '\.var\("CARGO_BUILD_JOBS", "(\d+)"\)')
    Record 'cargo-jobs-same-in-hbs-gate' ($set.Count -eq 1 -and $set[0].Groups[1].Value -ceq [string]$HbsCargoJobs) (
        "format.rs sets CARGO_BUILD_JOBS to [$(@($set | ForEach-Object { $_.Groups[1].Value }) -join ', ')], tokens.ps1 to $HbsCargoJobs")
    # Every listed subcommand, the flags before a subcommand, -j forms, refusals.
    $vectors = @(@($HbsJobsSubcommands + $HbsNoTokenSubcommands) | ForEach-Object { ,@($_, '-p', 'x') })
    $vectors += @(@('-v', 'build'), @('--verbose', 'build'), @('-q', 'check', '-p', 'x'), @('-V'), @('--version'), @('-h'), @('--help'), @('--list'),
        @('help', 'build'), @('install', 'x'), @('Clippy'), @('FMT', '--all'), @('build', '-j', '4'), @('build', '--jobs', '4'), @('build', '-j4'),
        @('build', '--jobs=4'), @('build', '-J', '4'), @('test', '--', '-j', '2'), @('build', '-j', '2'), @('build', '-j'), @('build', '--jobs=3'),
        @('build', '-jobs'), @('+nightly', 'build'), @('test', '--', '+x'), @('run', '-p', 'x', '--', 'a b', $script:Hangul), @())
    $differences = @()
    foreach ($vector in $vectors) {
        $arguments = [string[]]@($vector)
        try { $plan = Get-HbsCargoPlan $arguments; $ps = 'plan ' + (Format-Items $plan.Arguments) + ' slot=' + $plan.NeedsToken } catch { $ps = 'refused ' + $_.Exception.Message }
        try { $plan = $helper::MakePlan($arguments); $cs = 'plan ' + (Format-Items $plan.Arguments) + ' slot=' + $plan.NeedsToken } catch { $cs = 'refused ' + (Get-InnerMessage $_) }
        if (-not [string]::Equals($ps, $cs, [StringComparison]::Ordinal)) { $differences += "$(Format-Items $arguments): ps1 $ps; helper $cs" }
    }
    Record 'cargo-plan-same-on-both-sides' ($differences.Count -eq 0 -and $vectors.Count -gt 40) ("$($vectors.Count) argument lists; " + ($differences -join ' | '))
    $plan = Get-HbsCargoPlan @('-v', 'build')
    Record 'cargo-plan-verbose-build-needs-a-slot' ($plan.NeedsToken -and ($plan.Arguments -join ' ') -ceq '-v build -j 4') ($plan.Arguments -join ' ')
    $line = $helper::JoinCommandLine([string[]]@('a b', 'c"d', 'e\', 'f\\"g', '', $script:Hangul, 'plain'))
    Record 'helper-command-line-quoting' ($line -ceq ('"a b" "c\"d" e\ "f\\\\\"g" "" ' + $script:Hangul + ' plain')) $line
}

function Test-HelperSlots($Fixture) {
    # The helper's slot rules in this process, with the parameters the cmd.exe side cannot vary
    # (time limit, threshold), as the .ps1 cases above do for tools\lib\tokens.ps1.
    $helper = $Fixture.Helper
    $dir = Join-Path $script:Root 'tokens-helper'
    [void][IO.Directory]::CreateDirectory($dir)
    $log = New-Object IO.StringWriter
    $a = $null; $b = $null; $c = $null
    try {
        $a = $helper::Enter($dir, $script:Root, 'a', 2, [int64]0, 5, 1, $log)
        $b = $helper::Enter($dir, $script:Root, 'b', 2, [int64]0, 5, 1, $log)
        Record 'helper-tokens-two-slots' ($a.Slot -eq 1 -and $b.Slot -eq 2 -and (Test-Path (Join-Path $dir 'slot-2.lock'))) "slots $($a.Slot), $($b.Slot)"
        $message = ''
        try { $c = $helper::Enter($dir, $script:Root, 'c', 2, [int64]0, 1, 1, $log) } catch { $message = Get-InnerMessage $_ }
        Record 'helper-tokens-third-waits-and-times-out' ($null -eq $c -and $message -match 'No build slot became free within 1 s' -and $message -match "slot-1: pid $PID" -and
            $log.ToString() -match '\[tokens\] waiting for a build slot \(up to 1 s\)\. Holders: slot-1: pid ') $message
        $helper::Exit($a); $a = $null
        $c = $helper::Enter($dir, $script:Root, 'c', 2, [int64]0, 5, 1, $log)
        Record 'helper-tokens-release-frees-slot' ($c.Slot -eq 1) "got slot $($c.Slot)"
        $helper::Exit($b); $b = $null
        $helper::Exit($c); $c = $null
        Record 'helper-tokens-release-deletes-files' (@(Get-ChildItem -LiteralPath $dir -Filter 'slot-*.lock').Count -eq 0) 'slot files left behind'

        # Stale: this process with another start time; an exited process.
        Write-Text (Join-Path $dir 'slot-1.lock') ('{"pid":' + $PID + ',"start":"1","worktree":"x","acquired":"x","command":"stale"}')
        $state = $helper::GetSlotState((Join-Path $dir 'slot-1.lock'))
        $a = $helper::Enter($dir, $script:Root, 'a', 2, [int64]0, 5, 1, $log)
        Record 'helper-tokens-stale-start-time' ($state.State -eq 'stale' -and $a.Slot -eq 1 -and $log.ToString() -match "\[tokens\] removing stale slot-1 \(pid $PID, worktree x, since x: stale\)") "state $($state.State), slot $($a.Slot)"
        $helper::Exit($a); $a = $null
        $info = New-Object Diagnostics.ProcessStartInfo('cmd.exe', '/d /c exit 0')
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $gone = [Diagnostics.Process]::Start($info)
        try { $goneStart = $gone.StartTime.ToUniversalTime().Ticks } catch { $goneStart = 0 }
        $gone.WaitForExit()
        Write-Text (Join-Path $dir 'slot-2.lock') ('{"pid":' + $gone.Id + ',"start":"' + $goneStart + '","worktree":"x","acquired":"x","command":"exited"}')
        $state = $helper::GetSlotState((Join-Path $dir 'slot-2.lock'))
        Record 'helper-tokens-stale-exited-owner' ($state.State -eq 'stale' -and $state.Owner.Pid -eq $gone.Id) "state $($state.State)"
        Remove-Item -LiteralPath (Join-Path $dir 'slot-2.lock')

        # A slot file released while another process reads it: busy, never an error.
        $path = Join-Path $dir 'slot-1.lock'
        $holder = [IO.FileStream]::new($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::Read, 4096, [IO.FileOptions]::DeleteOnClose)
        $reader = $null
        try {
            $bytes = $script:Utf8.GetBytes('{"pid":' + $PID + ',"start":"1","worktree":"x","acquired":"x","command":"vanishing"}')
            $holder.Write($bytes, 0, $bytes.Length); $holder.Flush()
            $reader = [IO.File]::Open($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
            $holder.Dispose()
            $state = $null; $stateError = ''
            try { $state = $helper::GetSlotState($path) } catch { $stateError = Get-InnerMessage $_ }
            $message = ''
            try { $c = $helper::Enter($dir, $script:Root, 'c', 1, [int64]0, 1, 1, $log) } catch { $message = Get-InnerMessage $_ }
            Record 'helper-tokens-vanishing-slot-file-is-busy' ($null -ne $state -and $state.State -eq 'busy' -and $null -eq $c -and
                $message -match '^No build slot became free within 1 s\. Holders: slot-1: owner unknown, being released$') "state: $(if ($state) { $state.State }) $stateError; wait: $message"
        } finally {
            $holder.Dispose()
            if ($null -ne $reader) { $reader.Dispose() }
        }

        # Slot files that are no owner record: busy while young, stale when old.
        $kinds = @()
        foreach ($content in @('garbage {', '{"pid":"x","start":"1","worktree":"x","acquired":"x","command":"x"}', '{"pid":1}', '5')) {
            Write-Text $path $content
            $young = $helper::GetSlotState($path).State
            [IO.File]::SetLastWriteTimeUtc($path, [DateTime]::UtcNow.AddMinutes(-5))
            $old = $helper::GetSlotState($path).State
            $kinds += "$young/$old"
        }
        Remove-Item -LiteralPath $path
        Record 'helper-tokens-owner-record-unreadable' (($kinds -join ',') -eq 'busy/stale,busy/stale,busy/stale,busy/stale') ($kinds -join ',')

        # The owner record of either side is read by the other.
        $ps = Enter-HbsBuildToken -LockDir $dir -Worktree $script:Root -Command 'from the .ps1 side' -Slots 1 -TimeoutSeconds 5 6>$null
        try {
            $seen = $helper::GetSlotState((Join-Path $dir 'slot-1.lock'))
        } finally { Exit-HbsBuildToken $ps }
        $a = $helper::Enter($dir, $script:Root, 'from the helper', 1, [int64]0, 5, 1, $log)
        $seenBack = Get-HbsSlotState (Join-Path $dir 'slot-1.lock')
        $helper::Exit($a); $a = $null
        Record 'tokens-owner-records-read-on-both-sides' ($seen.State -eq 'busy' -and $seen.Owner.Pid -eq $PID -and $seen.Owner.Command -ceq 'from the .ps1 side' -and
            $seenBack.State -eq 'busy' -and [int]$seenBack.Owner.pid -eq $PID -and $seenBack.Owner.command -ceq 'from the helper') "helper saw $($seen.State) $($seen.Owner.Command); ps1 saw $($seenBack.State) $($seenBack.Owner.command)"

        # Disk threshold: refused at once, with the free space in the message.
        $message = ''
        $started = Get-Date
        $free = $helper::GetFreeBytes($script:Root)
        try { $c = $helper::Enter($dir, $script:Root, 'c', 2, [int64]($free + 1TB), 5, 1, $log) } catch { $message = Get-InnerMessage $_ }
        Record 'helper-tokens-disk-threshold' ($null -eq $c -and $message -match 'Free space on .* is [0-9.,]+ GB, below the [0-9.,]+ GB threshold\. No build started' -and ((Get-Date) - $started).TotalSeconds -lt 10) $message
    } finally {
        foreach ($t in @($a, $b, $c)) { if ($null -ne $t) { $helper::Exit($t) } }
    }
}

function Test-CmdSharing($Fixture) {
    # Holders of both sides share the two slots: a third build waits and names the holders, takes
    # a slot when one ends, and a cmd.exe holder killed without its process tree ends its build
    # before its slot is free (criterion 3).
    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $lock = Get-HbsTokenDir $repo
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    Set-Reply $bin 'cargo' "when build -j 4 -p hold`nhold`nwhen *`nexit 0`n"
    Clear-Calls $bin
    $psHolder = $null; $hold = $null; $third = $null; $taken = $null
    try {
        $ready = Join-Path $Fixture.Base 'ps-holder-ready.txt'
        $script = ". '" + (Join-Path $PSScriptRoot 'lib\tokens.ps1') + "'; `$t = Enter-HbsBuildToken -LockDir '" + $lock + "' -Worktree '" + $repo +
            "' -Command 'ps holder'; [IO.File]::WriteAllText('" + $ready + "', 'x'); Start-Sleep -Seconds 300"
        $info = New-Object Diagnostics.ProcessStartInfo('powershell.exe', ('-NoProfile -ExecutionPolicy Bypass -Command "' + $script + '"'))
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $psHolder = [Diagnostics.Process]::Start($info)
        $readyOk = Wait-Until { Test-Path -LiteralPath $ready } 60
        $holdOut = Join-Path $Fixture.Base 'hold.out'
        $hold = Start-CmdLine 'tools\cargo.cmd build -p hold' $repo $fakeProfile $holdOut
        $holdOk = Wait-Until { @(Get-ChildItem -LiteralPath (Join-Path $bin 'calls') -Filter 'cargo-*.holding' -ErrorAction SilentlyContinue).Count -eq 1 } 60
        $one = Get-HbsSlotState (Join-Path $lock 'slot-1.lock')
        $two = Get-HbsSlotState (Join-Path $lock 'slot-2.lock')
        $helperId = 0
        if ($null -ne $two.Owner) { $helperId = [int]$two.Owner.pid }
        $helper = Get-Process -Id $helperId -ErrorAction SilentlyContinue
        Record 'cmd-and-ps1-holders-share-the-slots' ($readyOk -and $holdOk -and $one.State -eq 'busy' -and [int]$one.Owner.pid -eq $psHolder.Id -and $two.State -eq 'busy' -and
            $null -ne $helper -and $helper.ProcessName -eq 'hbs-cargo' -and $two.Owner.command -ceq 'cargo build -j 4 -p hold') (
            "ps1 holder ready: $readyOk, cmd holder building: $holdOk; slot-1 $($one.State) $(if ($one.Owner) { $one.Owner.pid }); slot-2 $($two.State) $(if ($two.Owner) { $two.Owner.command }); $(Read-SharedText $holdOut)")

        $message = ''
        try { $taken = Enter-HbsBuildToken -LockDir $lock -Worktree $repo -Command 'third from the .ps1 side' -TimeoutSeconds 1 -PollSeconds 1 6>$null } catch { $message = $_.Exception.Message }
        Record 'ps1-side-waits-for-a-cmd-holder' ($null -eq $taken -and $message -match "Holders: slot-1: pid $($psHolder.Id), worktree [^;]*: ps holder; slot-2: pid $helperId, worktree [^;]*: cargo build -j 4 -p hold$") $message
        Exit-HbsBuildToken $taken; $taken = $null

        $thirdOut = Join-Path $Fixture.Base 'third.out'
        $third = Start-CmdLine 'tools\cargo.cmd build -p quick' $repo $fakeProfile $thirdOut
        $waiting = Wait-Until { (Read-SharedText $thirdOut) -match 'waiting for a build slot' } 60
        $text = Read-SharedText $thirdOut
        $early = @(Get-CallsWith $bin 'cargo' @('build', '-j', '4', '-p', 'quick')).Count
        Record 'cmd-side-waits-and-names-the-holders' ($waiting -and $early -eq 0 -and
            $text -match "\[tokens\] waiting for a build slot \(up to 3600 s\)\. Holders: slot-1: pid $($psHolder.Id), worktree [^;]*: ps holder; slot-2: pid $helperId, worktree [^;]*: cargo build -j 4 -p hold") "started early: $early; $text"
        $psHolder.Kill()
        [void]$psHolder.WaitForExit(30000)
        $ended = $third.WaitForExit(60000)
        $text = Read-SharedText $thirdOut
        Record 'cmd-side-takes-a-slot-when-one-ends' ($ended -and $third.ExitCode -eq 0 -and $text -match '\[tokens\] slot-1 of 2 taken' -and @(Get-CallsWith $bin 'cargo' @('build', '-j', '4', '-p', 'quick')).Count -eq 1) "ended: $ended; $text"

        $marker = @(Get-ChildItem -LiteralPath (Join-Path $bin 'calls') -Filter 'cargo-*.holding')[0]
        $build = Get-Process -Id ([int]($marker.Name -replace '^cargo-(\d+)\.holding$', '$1')) -ErrorAction SilentlyContinue
        if ($null -eq $build -or $null -eq $helper) {
            Record 'cmd-killed-helper-ends-its-build' $false 'the cmd.exe holder or its stand-in build was not running'
        } else {
            [void]$build.Handle
            $before = (Get-HbsSlotState (Join-Path $lock 'slot-2.lock')).State
            $helper.Kill()
            [void]$helper.WaitForExit(30000)
            $buildEnded = $build.WaitForExit(30000)
            $message = ''
            try { $taken = Enter-HbsBuildToken -LockDir $lock -Worktree $repo -Command 'after the kill' -TimeoutSeconds 10 -PollSeconds 1 6>$null } catch { $message = $_.Exception.Message }
            Record 'cmd-killed-helper-ends-its-build' ($before -eq 'busy' -and $buildEnded -and $null -ne $taken) ("slot before the kill: $before; " +
                "stand-in build still running=$(-not $build.HasExited); next holder: $(if ($taken) { 'slot ' + $taken.Slot } else { $message })")
            Exit-HbsBuildToken $taken; $taken = $null
        }
        [void]$hold.WaitForExit(30000)
        Record 'cmd-and-ps1-slots-all-released' (@(Get-ChildItem -LiteralPath $lock -Filter 'slot-*.lock' -ErrorAction SilentlyContinue).Count -eq 0) (
            "left: $(@(Get-ChildItem -LiteralPath $lock -Filter 'slot-*.lock' -ErrorAction SilentlyContinue | ForEach-Object { $_.Name }) -join ', ')")
    } finally {
        Exit-HbsBuildToken $taken
        foreach ($process in @($psHolder, $hold, $third)) { if ($null -ne $process -and -not $process.HasExited) { $process.Kill() } }
        Stop-FixtureProcesses $Fixture.Base
    }

    # cargo.ps1 gives cargo what cargo.cmd gives it (cargo-cmd-arguments-unchanged and
    # cargo-cmd-no-slot-fmt): -j 4 after a building subcommand, CARGO_BUILD_JOBS=4 and
    # CARGO_INCREMENTAL=0, also for a subcommand that takes no slot. Started with neither variable set.
    Set-Reply $bin 'cargo' "when *`nexit 0`n"
    $environment = @{ USERPROFILE = $Fixture.Profile; PATH = ($bin + ';' + $script:CmdPath) }
    $problems = @()
    foreach ($case in @(@{ Given = @('build', '-p', 'x'); Got = @('build', '-j', '4', '-p', 'x') }, @{ Given = @('fmt', '--all'); Got = @('fmt', '--all') })) {
        Clear-Calls $bin
        $run = Invoke-PsFile (Join-Path $repo 'tools\cargo.ps1') $case.Given $repo $environment ('cargo-ps1-jobs-' + $case.Given[0] + '.log')
        $calls = @(Get-Calls $bin 'cargo')
        if (-not ($run.Code -eq 0 -and $calls.Count -eq 1 -and (Test-SameList $calls[0].Arguments $case.Got) -and $calls[0].Jobs -eq '4' -and $calls[0].Incremental -eq '0')) {
            $problems += ("$($case.Given -join ' '): exit $($run.Code); cargo got $(if ($calls.Count) { Format-Items $calls[0].Arguments } else { 'no call' })" +
                " jobs=$(if ($calls.Count) { $calls[0].Jobs }) incremental=$(if ($calls.Count) { $calls[0].Incremental }): $($run.Text)")
        }
    }
    Record 'cargo-ps1-gives-cargo-four-jobs' ($problems.Count -eq 0) ($problems -join ' | ')

    # The .ps1 side releases its slot when cargo fails (the cmd.exe side: cargo-cmd-exit-code).
    Set-Reply $bin 'cargo' "when build -j 4 -p fail`nexit 7`nwhen *`nexit 0`n"
    $saved = $env:PATH
    try {
        $env:PATH = $bin + ';' + $saved
        $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $repo 'tools\cargo.ps1'), 'build', '-p', 'fail') 'cargo-ps1-error.log'
    } finally { $env:PATH = $saved }
    Record 'cargo-ps1-error-releases-its-slot' ($run.Code -eq 7 -and $run.Text -match 'slot-1 of 2 taken' -and @(Get-ChildItem -LiteralPath $lock -Filter 'slot-*.lock' -ErrorAction SilentlyContinue).Count -eq 0) "exit $($run.Code): $($run.Text)"
}

function Get-SetupState([string]$Repo) {
    # What ops\setup.cmd may change: the local git configuration, the hook, rustup's overrides and
    # toolchains (read only).
    $common = (Invoke-Native 'git' @('-C', $Repo, 'rev-parse', '--path-format=absolute', '--git-common-dir') '').Text.Trim()
    $hook = Join-Path ([IO.Path]::GetFullPath($common)) 'hooks\pre-commit'
    $hookText = 'absent'
    if (Test-Path -LiteralPath $hook) { $hookText = [Convert]::ToBase64String([IO.File]::ReadAllBytes($hook)) }
    $rustup = Join-Path $env:USERPROFILE '.cargo\bin\rustup.exe'
    return @(
        (Invoke-Native 'git' @('-C', $Repo, 'config', '--local', '--list') '').Text
        $hookText
        (Invoke-Native $rustup @('override', 'list') '').Text
        (Invoke-Native $rustup @('toolchain', 'list') '').Text
    ) -join "`n----`n"
}

function Test-SetupCmd($Fixture) {
    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    $tc = $script:Pinned
    $installLine = "rustup toolchain install $tc --component rustfmt --component clippy --no-self-update"
    $missing = "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`n"
    $present = "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`nout $tc`nwhen component list --installed --toolchain $tc`nout cargo-x86_64-pc-windows-msvc`nout clippy-x86_64-pc-windows-msvc`nout rustfmt-x86_64-pc-windows-msvc`n" +
        "when show active-toolchain`nout $tc (overridden by '$repo\rust-toolchain.toml')`n"
    Set-Reply $bin 'rustc' "when *`nexit 0`n"

    $run = Invoke-CmdLine 'ops\setup.cmd bogus' $repo $fakeProfile 'setup-cmd-argument.log'
    Record 'setup-cmd-refuses-other-arguments' ($run.Code -eq 2 -and $run.Text -match '^\[setup\] REFUSED: ops\\setup\.cmd takes no argument \(check only\) or apply\.') "exit $($run.Code): $($run.Text)"

    # An empty argument ("") is one too, alone and after apply (J99, as ops\build-app.cmd): cmd.exe's
    # %~1 drops the quotes, and the script took "" for no argument and checked, or applied. Refused
    # like any other argument, before anything runs or changes.
    $before = Get-SetupState $repo
    foreach ($case in @([pscustomobject]@{ Name = 'an-empty-argument'; Line = 'ops\setup.cmd ""' }, [pscustomobject]@{ Name = 'an-empty-argument-after-apply'; Line = 'ops\setup.cmd apply ""' })) {
        Clear-Calls $bin
        $run = Invoke-CmdLine $case.Line $repo $fakeProfile "setup-cmd-$($case.Name).log"
        $calls = @(Get-Calls $bin 'rustup') + @(Get-Calls $bin 'rustc')
        Record "setup-cmd-refuses-$($case.Name)" ($run.Code -eq 2 -and $run.Text -ceq '[setup] REFUSED: ops\setup.cmd takes no argument (check only) or apply.' -and $calls.Count -eq 0) (
            "exit $($run.Code): $($run.Text); $($calls.Count) call(s) of rustup or rustc")
    }
    Record 'setup-cmd-empty-argument-changes-nothing' ([string]::Equals((Get-SetupState $repo), $before, [StringComparison]::Ordinal)) 'the git configuration, the hook or rustup changed'

    # Check only, with a toolchain that is missing: one line per item with what to do, nothing changed.
    Set-Reply $bin 'rustup' $missing
    Clear-Calls $bin
    $before = Get-SetupState $repo
    $run = Invoke-CmdLine 'ops\setup.cmd' $repo $fakeProfile 'setup-cmd-check.log'
    $after = Get-SetupState $repo
    $expected = @(
        '^\[setup\] ok        git: git version '
        '^\[setup\] ok        rustup: rustup\.exe in %USERPROFILE%\\\.cargo\\bin$'
        ('^\[setup\] missing   toolchain: ' + [regex]::Escape($tc) + ' is not installed\. To do: ops\\setup\.cmd apply \(it runs: ' + [regex]::Escape($installLine) + '\)$')
        ('^\[setup\] unchecked MSVC linker: needs the toolchain ' + [regex]::Escape($tc) + '$')
        '^\[setup\] (ok        |missing   )fxc\.exe: '
        '^\[setup\] ok        C# compiler: csc\.exe of the \.NET Framework 4'
        ('^\[setup\] unchecked active toolchain: needs the toolchain ' + [regex]::Escape($tc) + '$')
        '^\[setup\] ok        git core\.autocrlf: false$'
        '^\[setup\] missing   git core\.longpaths: not set, wants true\. To do: ops\\setup\.cmd apply \(it runs: git config --local core\.longpaths true\)$'
        '^\[setup\] missing   git core\.quotepath: not set, wants false\.'
        '^\[setup\] missing   git merge\.conflictstyle: not set, wants zdiff3\.'
        '^\[setup\] missing   hook: .*\\\.git\\hooks\\pre-commit is missing or differs from ops\\hooks\\pre-commit\. To do: ops\\setup\.cmd apply'
        '^\[setup\] info      cargo-deny: not in %USERPROFILE%\\\.cargo\\bin; building does not need it, only the gate'
        '^\[setup\] info      execution policy: MachinePolicy \S+, UserPolicy \S+, CurrentUser \S+, LocalMachine \S+ \(the registry; '
        '^\[setup\] info      \.ps1 entry points: '
        '^\[setup\] info      gate: '
        '^\[setup\] info      cmd path: runs: the execution policy does not apply to ops\\setup\.cmd, ops\\env\.cmd, tools\\cargo\.cmd and ops\\build-app\.cmd$'
        '^\[setup\] NOT READY: \d+ item\(s\) above are missing or could not be checked$'
    )
    $lines = @($run.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })
    $order = ($lines.Count -eq $expected.Count)
    for ($k = 0; $order -and $k -lt $expected.Count; $k++) { if ($lines[$k] -notmatch $expected[$k]) { $order = $false } }
    $changing = @(Get-Calls $bin 'rustup' | Where-Object { $_.Arguments[0] -ne 'toolchain' -or $_.Arguments[1] -ne 'list' } | Where-Object { $_.Arguments[0] -ne 'override' -or $_.Arguments[1] -ne 'list' })
    Record 'setup-cmd-check-lines' ($run.Code -eq 1 -and $order) "exit $($run.Code): $($run.Text)"
    Record 'setup-cmd-check-changes-nothing' ([string]::Equals($before, $after, [StringComparison]::Ordinal) -and $changing.Count -eq 0) "state changed: $(-not [string]::Equals($before, $after, [StringComparison]::Ordinal)); rustup calls beyond the lists: $($changing.Count)"

    # Check only with the real toolchain: rustup is only read, rustc links a test program.
    $before = Get-SetupState $repo
    $run = Invoke-CmdLine 'ops\setup.cmd' $repo @{} 'setup-cmd-check-real.log'
    $after = Get-SetupState $repo
    Record 'setup-cmd-check-real-toolchain' ($run.Code -eq 1 -and $run.Text -match ('(?m)^\[setup\] ok        toolchain: ' + [regex]::Escape($tc) + ' with rustfmt and clippy$') -and
        $run.Text -match ('(?m)^\[setup\] ok        MSVC linker: rustc ' + [regex]::Escape($tc) + ' linked a test program$') -and
        $run.Text -match ('(?m)^\[setup\] ok        active toolchain: ' + [regex]::Escape($tc) + ' \(overridden by ''' + [regex]::Escape("$repo\rust-toolchain.toml") + '''\)$') -and
        [string]::Equals($before, $after, [StringComparison]::Ordinal)) "exit $($run.Code), state changed: $(-not [string]::Equals($before, $after, [StringComparison]::Ordinal)): $($run.Text)"

    # apply: the git settings and the hook in the fixture; the rustup steps reach only the stand-in.
    Clear-Calls $bin
    $run = Invoke-CmdLine 'ops\setup.cmd apply' $repo $fakeProfile 'setup-cmd-apply.log'
    $common = Join-Path $repo '.git'
    $hookSame = (Test-Path -LiteralPath (Join-Path $common 'hooks\pre-commit')) -and [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $common 'hooks\pre-commit'))) -ceq [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $repo 'ops\hooks\pre-commit')))
    $config = (Invoke-FixtureGit $repo @('config', '--local', '--list')) -split "`n"
    $configOk = ($config -ccontains 'core.autocrlf=false') -and ($config -ccontains 'core.longpaths=true') -and ($config -ccontains 'core.quotepath=false') -and ($config -ccontains 'merge.conflictstyle=zdiff3')
    $installs = @(Get-CallsWith $bin 'rustup' @('toolchain', 'install', $tc, '--component', 'rustfmt', '--component', 'clippy', '--no-self-update')).Count
    $sets = @(Get-Calls $bin 'rustup' | Where-Object { $_.Arguments[0] -eq 'override' -and $_.Arguments[1] -eq 'set' }).Count
    $ok = $run.Code -eq 1 -and $hookSame -and $configOk -and $installs -eq 1 -and $sets -eq 0 -and
        $run.Text -match '(?m)^> git config --local core\.longpaths true$' -and $run.Text -match '(?m)^> git config --local merge\.conflictstyle zdiff3$' -and
        $run.Text -notmatch 'config --local core\.autocrlf' -and $run.Text -match '(?m)^> copy .*\\ops\\hooks\\pre-commit -> .*\\\.git\\hooks\\pre-commit$' -and
        $run.Text -match ('(?m)^> ' + [regex]::Escape($installLine) + '$') -and $run.Text -notmatch 'override' -and
        $run.Text -match '(?m)^\[setup\] after apply:$' -and $run.Text -match '(?m)^\[setup\] ok        git core\.longpaths: true$' -and $run.Text -match '(?m)^\[setup\] ok        hook: '
    Record 'setup-cmd-apply-git-settings-hook-and-toolchain' $ok "exit $($run.Code), hook same: $hookSame, config: $configOk, installs: $installs, override sets: $($sets): $($run.Text)"

    # apply again with the toolchain in place: nothing is set; there is no rustup override to set
    # (rust-toolchain.toml picks the toolchain), and what is right is left alone. Every rustup and
    # rustc start runs with RUSTUP_AUTO_INSTALL=0.
    Set-Reply $bin 'rustup' $present
    Clear-Calls $bin
    $run = Invoke-CmdLine 'ops\setup.cmd apply' $repo $fakeProfile 'setup-cmd-apply-in-place.log'
    $overrides = @(Get-Calls $bin 'rustup' | Where-Object { $_.Arguments[0] -eq 'override' }).Count
    $installs = @(Get-Calls $bin 'rustup' | Where-Object { $_.Arguments[0] -eq 'toolchain' -and $_.Arguments[1] -eq 'install' }).Count
    $probe = @(Get-CallsWith $bin 'rustc' @(('+' + $tc), '--edition', '2021', '-o', (Join-Path $repo 'target\hbs-setup\probe.exe'), (Join-Path $repo 'target\hbs-setup\probe.rs'))).Count
    $shows = @(Get-CallsWith $bin 'rustup' @('show', 'active-toolchain') | Where-Object { [string]::Equals($_.Cwd, $repo, [StringComparison]::OrdinalIgnoreCase) })
    $auto = @(@(Get-Calls $bin 'rustup') + @(Get-Calls $bin 'rustc') | Where-Object { $_.AutoInstall -ne '0' }).Count
    $ok = $overrides -eq 0 -and $installs -eq 0 -and $probe -ge 1 -and $shows.Count -ge 1 -and $auto -eq 0 -and $run.Text -notmatch '(?m)^> ' -and
        $run.Text -match ('(?m)^\[setup\] ok        MSVC linker: ') -and $run.Text -match ('(?m)^\[setup\] ok        active toolchain: ' + [regex]::Escape($tc) + ' \(overridden by ')
    Record 'setup-cmd-apply-sets-only-what-is-missing' $ok "override calls: $overrides, installs: $installs, probes: $probe, show calls in the root: $($shows.Count), starts without RUSTUP_AUTO_INSTALL=0: $($auto): $($run.Text)"

    # rustup names another toolchain for the tree's root (an override left there): the line says
    # what rustup answers and what to do; apply leaves rustup's overrides alone.
    Set-Reply $bin 'rustup' ($present.Replace("$tc (overridden by '$repo\rust-toolchain.toml')", "stable-x86_64-pc-windows-gnu (directory override for '$repo')"))
    Clear-Calls $bin
    $run = Invoke-CmdLine 'ops\setup.cmd apply' $repo $fakeProfile 'setup-cmd-active-other.log'
    $overrides = @(Get-Calls $bin 'rustup' | Where-Object { $_.Arguments[0] -eq 'override' }).Count
    Record 'setup-cmd-active-toolchain-other' ($run.Code -eq 1 -and $overrides -eq 0 -and $run.Text -match ('(?m)^\[setup\] missing   active toolchain: rustup show active-toolchain answers ''stable-x86_64-pc-windows-gnu \(directory override for ''' +
        [regex]::Escape($repo) + '''\)'' in ' + [regex]::Escape($repo) + ', not ' + [regex]::Escape($tc) + ', which the tree''s rust-toolchain\.toml names\. To do: undo what rustup names as the reason')) "exit $($run.Code), override calls $($overrides): $($run.Text)"

    # The hook it installs has the bytes ops\worktree.ps1 -Action Hook installs.
    $other = Join-Path $Fixture.Base 'hook-ps1'
    New-FixtureRepo $other
    foreach ($relative in @('ops\worktree.ps1', 'ops\hooks\pre-commit', 'tools\lib\tokens.ps1')) {
        $target = Join-Path $other $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $other 'ops\worktree.ps1'), '-Action', 'Hook') 'setup-cmd-hook-ps1.log'
    $psHook = Join-Path $other '.git\hooks\pre-commit'
    $same = $run.Code -eq 0 -and (Test-Path -LiteralPath $psHook) -and [Convert]::ToBase64String([IO.File]::ReadAllBytes($psHook)) -ceq [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $common 'hooks\pre-commit')))
    Record 'setup-cmd-hook-bytes-as-worktree-ps1' $same "worktree.ps1 exit $($run.Code): $($run.Text)"

    # Check only, on this repository: nothing changes, and the exit code follows the lines.
    $before = Get-SetupState $script:Repo
    $run = Invoke-CmdLine ('"' + (Join-Path $script:Repo 'ops\setup.cmd') + '"') $script:Repo @{} 'setup-cmd-check-this-repository.log'
    $after = Get-SetupState $script:Repo
    $open = @($run.Text -split "`n" | Where-Object { $_ -match '^\[setup\] (missing|unchecked) ' }).Count
    Record 'setup-cmd-check-this-repository-changes-nothing' ([string]::Equals($before, $after, [StringComparison]::Ordinal) -and (($run.Code -eq 0) -eq ($open -eq 0)) -and $run.Code -in @(0, 1)) "exit $($run.Code), open items $open, state changed: $(-not [string]::Equals($before, $after, [StringComparison]::Ordinal))"
}

function Test-CargoCmdReal($Fixture) {
    # The real cargo through tools\cargo.cmd, in the fixture workspace: the arguments after -- reach
    # the program unchanged, tests run, and cargo clean removes target\ with the helper in it.
    $repo = $Fixture.Repo
    $run = Invoke-CmdLine ('tools\cargo.cmd run -q -p argdump -- "a b" ' + $script:Hangul + ' -- --x') $repo @{} 'cargo-cmd-real-run.log'
    $got = @($run.Text -split "`n" | Where-Object { $_ -match '^arg [0-9a-f]*$' } | ForEach-Object { ConvertFrom-Hex ($_.Substring(4)) })
    Record 'cargo-cmd-real-run-arguments' ($run.Code -eq 0 -and (Test-SameList $got @('a b', $script:Hangul, '--', '--x')) -and $run.Text -match '\[tokens\] slot-1 of 2 taken') "exit $($run.Code), program got $(Format-Items $got): $($run.Text)"
    $run = Invoke-CmdLine 'tools\cargo.cmd test -q -p argdump' $repo @{} 'cargo-cmd-real-test.log'
    Record 'cargo-cmd-real-test' ($run.Code -eq 0 -and $run.Text -match 'test result: ok\. 1 passed') "exit $($run.Code): $($run.Text)"
    $run = Invoke-CmdLine 'tools\cargo.cmd clean' $repo @{} 'cargo-cmd-real-clean.log'
    Record 'cargo-cmd-real-clean-removes-target' ($run.Code -eq 0 -and -not (Test-Path -LiteralPath (Join-Path $repo 'target'))) "exit $($run.Code): $($run.Text)"
}

function Test-GateCmd($Fixture) {
    # tools\gate.cmd (ADR 0069) in a tree of the arrangement (named hbstudio, hbstudio-wt beside it,
    # below the fixture's folder with a space and parentheses) that holds it, what it calls
    # (ops\env.cmd, tools\cargo.cmd and the helper's source) and the crate hbs_gate, copied from
    # this repository, in a workspace of that crate alone (hand-made Cargo.toml and Cargo.lock). The
    # real toolchain checks and the real cargo build hbs-gate.exe there, on the fixture's slots.
    # Every run ends with the gate's last line and exit code: INCOMPLETE and 2 for good arguments in
    # both modes (inputs, toolchain, paths in core mode and format ran there; the seven stages from
    # links on have not moved), FAIL [inputs] and 1 for an argument error and for scope errors with
    # their details, FAIL [format] and 1 for a changed .ps1 under tools\ whose catch clauses
    # PowerShell must count (where it refuses to run the script, and where it counts them), and
    # REFUSED and 3 when ops\env.cmd refuses or the build fails (then the hbs-gate.exe of an earlier
    # build is not started). Only the two catch clause cases start PowerShell, from a PATH that finds
    # a refusing stand-in or the real one before the trap; the trap is checked after all cmd.exe
    # cases (cmd-scripts-start-no-powershell). The tree stays for the gate cases, which run the same
    # faulty trees through this gate.cmd (-Tree) as through tools\gate.ps1 (Test-SameThroughCmd).
    $base = Join-Path $Fixture.Base 'gate'
    $repo = Join-Path $base 'hbstudio'
    New-FixtureRepo $repo
    [void][IO.Directory]::CreateDirectory((Join-Path $base 'hbstudio-wt'))
    foreach ($relative in @('ops\env.cmd', 'tools\cargo.cmd', 'tools\gate.cmd', 'tools\lib\TokenNative.cs', 'rust-toolchain.toml', 'rustfmt.toml')) {
        $target = Join-Path $repo $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    Copy-Tree (Join-Path $script:Repo 'crates\hbs_gate') (Join-Path $repo 'crates\hbs_gate')
    Write-Text (Join-Path $repo '.gitignore') "target/`n"
    Write-Text (Join-Path $repo 'Cargo.toml') (@('[workspace]', 'resolver = "3"', 'members = ["crates/hbs_gate"]', '',
        '[workspace.package]', 'version = "0.1.0"', 'edition = "2024"', 'rust-version = "1.98.1"', 'publish = false', '',
        '[workspace.lints.clippy]', 'unwrap_used = "deny"', '') -join "`n")
    Write-Text (Join-Path $repo 'Cargo.lock') (@('# This file is automatically @generated by Cargo.', '# It is not intended for manual editing.',
        'version = 4', '', '[[package]]', 'name = "hbs_gate"', 'version = "0.1.0"', '') -join "`n")
    [void](Invoke-FixtureGit $repo @('add', '-A'))
    [void](Invoke-FixtureGit $repo @('commit', '-q', '-m', 'gate cmd fixture'))
    $head = (Invoke-FixtureGit $repo @('rev-parse', 'HEAD')).Trim()
    $scope = Join-Path $base 'scope (core).txt'
    Write-Text $scope "base $head`npath crates/hbs_gate/**`nprotected Cargo.lock`n"
    $bad = Join-Path $base 'scope bad.txt'
    Write-Text $bad "bass $head`n"
    $exe = Join-Path $repo 'target\debug\hbs-gate.exe'
    $seven = '[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, clippy, tests)'
    $last = { param($run) @($run.Text -split "`n")[-1] }
    $starts = { param($run) (@($run.Text -split "`n" | Where-Object { $_.StartsWith('[gate] START ', [StringComparison]::Ordinal) }) -join ',') }

    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $scope + '" 2>&1') $repo @{} 'gate-cmd-core.log'
    $header = "[gate] mode=core tree=$repo scope=$scope base=$head; 0 changed path(s)"
    Record 'gate-cmd-core-incomplete' ($run.Code -eq 2 -and (& $last $run) -ceq $seven -and $run.Text.Contains($header) -and
        (& $starts $run) -ceq '[gate] START inputs,[gate] START toolchain,[gate] START paths,[gate] START format' -and
        $run.Text -match '(?m)^\[gate\] Rust 1\.98\.1 / x86_64-pc-windows-msvc$' -and $run.Text -match '(?m)^> cargo fmt --all -- --check$' -and
        $run.Text -match '(?m)^hbstudio env OK: ' -and (Test-Path -LiteralPath $exe)) "exit $($run.Code): $($run.Text)"
    $run = Invoke-CmdLine 'tools\gate.cmd -Mode full -StageEnd 2>&1' $repo @{} 'gate-cmd-full.log'
    Record 'gate-cmd-full-incomplete' ($run.Code -eq 2 -and (& $last $run) -ceq $seven -and $run.Text.Contains("[gate] mode=full stage-end tree=$repo") -and
        (& $starts $run) -ceq '[gate] START inputs,[gate] START toolchain,[gate] START format') "exit $($run.Code): $($run.Text)"
    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $scope + '" -StageEnd 2>&1') $repo @{} 'gate-cmd-argument.log'
    Record 'gate-cmd-argument-error-fails-inputs' ($run.Code -eq 1 -and (& $last $run) -ceq '[gate] FAIL [inputs]: -StageEnd is only valid with -Mode full.') "exit $($run.Code): $($run.Text)"
    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $bad + '" 2>&1') $repo @{} 'gate-cmd-scope.log'
    $lines = @($run.Text -split "`n" | Where-Object { $_.StartsWith('[gate]', [StringComparison]::Ordinal) })
    $expected = @('[gate] START inputs', "[gate]   scope line 1: unknown keyword 'bass'; expected base, path, protected or crate",
        '[gate]   scope has no base entry; exactly one "base <40-hex commit>" is required',
        '[gate]   scope authorizes no paths (no path or protected entry)',
        "[gate] FAIL [inputs]: Scope file has 3 error(s) (listed above): $bad")
    Record 'gate-cmd-scope-errors-fail-inputs' ($run.Code -eq 1 -and (Test-SameList $lines $expected) -and (& $last $run) -ceq $expected[-1]) "exit $($run.Code): $($run.Text)"

    # A changed .ps1 under tools\: hbs-gate.exe starts PowerShell for its catch clauses, by argv, in
    # the tree, with this tree's script. Where PowerShell refuses the script (as on a PC whose group
    # policy is AllSigned; here a stand-in that answers so), the stage fails and says why; where it
    # runs, it counts.
    $script = Join-Path $repo 'tools\x.ps1'
    $psScope = Join-Path $base 'scope ps1.txt'
    Write-Text $psScope "base $head`nprotected tools/x.ps1`n"
    Write-Text $script (Get-CatchScript 'Three')
    $refuse = Join-Path $Fixture.Base 'refuse'
    New-StandInFolder $refuse @('powershell')
    $refusal = "File $repo\crates\hbs_gate\catch-clauses.ps1 cannot be loaded. The file is not digitally signed."
    Set-Reply $refuse 'powershell' "when *`nout $refusal`nexit 1`n"
    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $psScope + '" 2>&1') $repo @{ PATH = $refuse + ';' + $script:CmdPath } 'gate-cmd-catch-refused.log'
    $calls = @(Get-Calls $refuse 'powershell')
    # No -ExecutionPolicy: the PC's policy decides whether the script runs (J123).
    $argv = @('-NoProfile', '-File', (Join-Path $repo 'crates\hbs_gate\catch-clauses.ps1'), 'tools/x.ps1')
    Record 'gate-cmd-catch-clauses-where-powershell-refuses' ($run.Code -eq 1 -and $calls.Count -eq 1 -and (Test-SameList $calls[0].Arguments $argv) -and
        [string]::Equals($calls[0].Cwd, $repo, [StringComparison]::OrdinalIgnoreCase) -and
        $run.Text.Contains("[gate]   tools/x.ps1: the catch clauses of 1 script(s) are not counted: powershell.exe ended with exit 1: $refusal") -and
        (& $last $run) -ceq "[gate] FAIL [format]: 1 source format problem(s) (listed above); the catch clause rule needs PowerShell's parser: run the gate on a PC where PowerShell runs scripts (ADR 0069, decision 7)") (
        "exit $($run.Code), calls $(@($calls | ForEach-Object { Format-Items $_.Arguments }) -join ' | '): $($run.Text)")
    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $psScope + '" 2>&1') $repo @{ PATH = $PSHOME + ';' + $script:CmdPath } 'gate-cmd-catch-counted.log'
    Record 'gate-cmd-catch-clauses-counted-by-powershell' ($run.Code -eq 1 -and $run.Text -match ('(?m)^\[gate\]   ' + (Get-CrowdedTryPattern 'tools/x.ps1' 2 3).Substring(1)) -and
        $run.Text -match '(?m)^\[gate\] Catch clauses: 1 changed script\(s\) under tools/ or ops/ parsed by PowerShell' -and
        (& $last $run) -ceq '[gate] FAIL [format]: 1 source format problem(s) (listed above)') "exit $($run.Code): $($run.Text)"
    [IO.File]::Delete($script)

    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $scope + '" 2>&1') $repo @{ CARGO_TARGET_DIR = 'D:\elsewhere' } 'gate-cmd-env-refused.log'
    Record 'gate-cmd-env-refused' ($run.Code -eq 3 -and $run.Text -match '(?m)^\[env\.cmd\] REFUSED: CARGO_TARGET_DIR is set' -and
        (& $last $run) -ceq '[gate.cmd] REFUSED: ops\env.cmd refused (its line is above); the gate did not start.' -and $run.Text -notmatch '\[gate\] ') "exit $($run.Code): $($run.Text)"
    # A source that does not compile: cargo fails, and the hbs-gate.exe of the first build is not
    # started. The source is put back afterwards: the gate cases run this gate.cmd again.
    $main = Join-Path $repo 'crates\hbs_gate\src\main.rs'
    $mainBytes = [IO.File]::ReadAllBytes($main)
    Add-Text $main "`nfn broken(`n"
    $run = Invoke-CmdLine ('tools\gate.cmd -Mode core -Scope "' + $scope + '" 2>&1') $repo @{} 'gate-cmd-build-failed.log'
    [IO.File]::WriteAllBytes($main, $mainBytes)
    Record 'gate-cmd-build-failure-refused' ($run.Code -eq 3 -and (Test-Path -LiteralPath $exe) -and $run.Text -notmatch '\[gate\] ' -and
        (& $last $run) -match '^\[gate\.cmd\] REFUSED: tools\\cargo\.cmd build -p hbs_gate --locked failed \(exit [1-9][0-9]*; its messages are above\); the gate did not start\.$') "exit $($run.Code): $($run.Text)"
    $script:GateCmd = [pscustomobject]@{ Repo = $repo; Exe = $exe; Trap = $Fixture.Trap }
}

function Test-TokenDirNonAscii($Fixture) {
    # Both sides name the same slot folder for a repository whose path is not ASCII, also when the
    # console's code page is the OEM one.
    $dir = Join-Path $Fixture.Base ('repo ' + $script:Hangul)
    New-FixtureRepo $dir
    $previous = [Console]::OutputEncoding
    try {
        [Console]::OutputEncoding = $script:Oem
        $ps = Get-HbsTokenDir $dir
    } catch { $ps = 'failed: ' + $_.Exception.Message } finally { [Console]::OutputEncoding = $previous }
    $helper = $Fixture.Helper
    try { $cs = $helper::GetTokenDir($dir) } catch { $cs = 'failed: ' + (Get-InnerMessage $_) }
    $expected = Join-Path $dir '.git\hbs-build-tokens'
    Record 'tokens-dir-same-on-both-sides-for-a-non-ascii-path' ([string]::Equals($ps, $expected, [StringComparison]::OrdinalIgnoreCase) -and [string]::Equals($cs, $expected, [StringComparison]::OrdinalIgnoreCase)) "ps1: $ps; helper: $cs"
}

# ---- app folder (ops\build-app.ps1, ops\build-app.cmd) --------------------------------------
# The gate checks that the layout both scripts declare is the one the code forms, and that their
# notices are those of the policy entry appFolder.notices, covering every file product source
# reads at compile time (Test-AppFolder, defined above from tools\gate.ps1); the cases here check
# that check on fixtures, then run the scripts. What they lay out is compared with the layout the
# gate reads from the code, each executable with the bin target that builds it (cargo metadata of
# this repository), and with the notices of the repository's policy entry. The scripts run in the
# cmd.exe fixture with stand-in cargo, rustup and rustc in the fixture profile; target\release\
# holds a stand-in file for every bin target, so nothing is compiled and nothing laid out is
# started.

function Get-RepositoryPackages {
    # The inputs of the gate's app folder check on this repository: the workspace packages (cargo
    # metadata --no-deps), its tracked and untracked, not ignored files, and the notices and manual
    # entries of its policy (tools\policy\layers.json, appFolder.notices and appFolder.manual).
    # These cases check the repository's own app folder, so they take its entries, as the gate
    # does; the gate cases' fixture policies stay hand-made.
    Push-Location -LiteralPath $script:Repo
    try {
        $json = @(Invoke-HbsCargo -Arguments @('metadata', '--no-deps', '--format-version', '1', '--locked') -LockDir (Get-HbsTokenDir $script:Repo) -Worktree $script:Repo -Capture) -join "`n"
    } finally { Pop-Location }
    $listed = Invoke-Native 'git' @('-C', $script:Repo, '-c', 'core.quotepath=false', 'ls-files', '--cached', '--others', '--exclude-standard') ''
    if ($listed.Code -ne 0) { throw "git ls-files failed in the repository: $($listed.Text)" }
    $files = @($listed.Text -split "`n" | ForEach-Object { $_.TrimEnd("`r") } | Where-Object { $_.Length -gt 0 -and (Test-Path -LiteralPath (Join-Path $script:Repo $_) -PathType Leaf) })
    $policy = [IO.File]::ReadAllText((Join-Path $script:Repo 'tools\policy\layers.json')) | ConvertFrom-Json
    $notices = $null
    if ($policy.PSObject.Properties['appFolder'] -and $policy.appFolder.PSObject.Properties['notices']) { $notices = $policy.appFolder.notices }
    $manual = $null
    if ($policy.PSObject.Properties['appFolder'] -and $policy.appFolder.PSObject.Properties['manual']) { $manual = $policy.appFolder.manual }
    return [pscustomobject]@{ Packages = @(($json | ConvertFrom-Json).packages); Files = $files; Notices = $notices; Manual = $manual }
}

$script:AppFolderSources = @('crates/hbs_files/src/places.rs', 'crates/hbs_files/src/fixtures/mod.rs', 'crates/hbs_files/src/product.rs',
    'crates/hbs_cli/src/install.rs', 'crates/hbstudio/src/inputs.rs', 'crates/hbstudio/src/assembly_flow.rs', 'crates/hbs_workspace/src/folders.rs',
    'crates/hbs_driver_std/src/load.rs', 'ops/build-app.ps1', 'ops/build-app.cmd', 'packs/calc/pack.toml')

function Get-NoticeInputs($Inputs, $Notices) {
    # The repository files the notice part of the check reads besides the scripts: the .rs files
    # under crates\*\src\ that call include_str! or include_bytes!, and the notices of the
    # repository's check ($Notices, Get-AppNotices).
    $readers = @($Inputs.Files | Where-Object {
        $_ -cmatch '^crates/[^/]+/src/' -and $_.EndsWith('.rs', [StringComparison]::OrdinalIgnoreCase) -and
            [IO.File]::ReadAllText((Join-Path $script:Repo $_)) -match 'include_(str|bytes)'
    })
    $inputs = Get-OrdinalSet (@($readers) + @($Notices.Files))
    return $inputs
}

function Get-ManualInputs($Inputs, $Manual) {
    # The repository files of the manual's folder ($Manual, Test-AppManual): the manual and its
    # pictures, which the manual part of the check reads or looks for.
    $found = Get-OrdinalSet @($Inputs.Files | Where-Object { $_.StartsWith("$($Manual.From)/", [StringComparison]::Ordinal) })
    return $found
}

function New-AppFolderFixture([string]$Name, [string[]]$Extra = @()) {
    # A folder with copies of the files the gate's app folder check reads (the product source
    # lines, the two scripts, the manifest of the product pack with a program and the repository
    # files $Extra, Get-NoticeInputs) and a stand-in for the manifest of a product pack: Dir and
    # Files.
    $dir = Join-Path $script:Root "app-folder\$Name"
    $copied = Get-OrdinalSet (@($script:AppFolderSources) + @($Extra))
    foreach ($relative in $copied) {
        $target = Join-Path $dir $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $relative), $target)
    }
    Write-Text (Join-Path $dir 'packs\std\pack.toml') "# stand-in`n"
    return [pscustomobject]@{ Dir = $dir; Files = @($copied) + @('packs/std/pack.toml') }
}

function Copy-NoticeSpec($Notices) {
    # A deep copy of the policy entry appFolder.notices that a case may change.
    return ($Notices | ConvertTo-Json -Depth 8 | ConvertFrom-Json)
}

function Edit-FixtureText([string]$Path, [string]$From, [string]$To) {
    # Replaces the one occurrence of $From in the file (bytes otherwise kept, CRLF too).
    $text = [IO.File]::ReadAllText($Path)
    $at = $text.IndexOf($From, [StringComparison]::Ordinal)
    if ($at -lt 0 -or $text.IndexOf($From, $at + 1, [StringComparison]::Ordinal) -ge 0) { throw "$Path does not hold '$From' exactly once; the app folder case must follow the file" }
    [IO.File]::WriteAllText($Path, $text.Substring(0, $at) + $To + $text.Substring($at + $From.Length), $script:Utf8)
}

function Assert-AppProblems([string]$Name, $Check, [string[]]$Patterns) {
    $text = @($Check.Problems) -join "`n"
    $ok = @($Check.Problems).Count -gt 0
    foreach ($pattern in $Patterns) { if ($text -notmatch $pattern) { $ok = $false } }
    Record $Name $ok "expected problems matching '$($Patterns -join "' and '")'; got: $($Check.Problems -join ' | ')"
}

function Test-AppFolderCases($Inputs, [string[]]$Extra) {
    # The gate's app folder check (Test-AppFolder of tools\gate.ps1) on copies of the files it
    # reads ($Extra: the readers and the notices, Get-NoticeInputs, and the manual's folder,
    # Get-ManualInputs) with the repository's notices and manual entries: it passes as they are,
    # and fails when the code or a script names another layout, when a notice is missing from a
    # script, the tree or the entry, when product source reads a file that no notice covers, and
    # when the manual is missing from the entry, a script or the tree or shows a picture its
    # folder does not hold.
    $packages = $Inputs.Packages
    $notices = $Inputs.Notices
    $manual = $Inputs.Manual
    $ps1 = 'ops/build-app.ps1'; $cmd = 'ops/build-app.cmd'
    $fixture = New-AppFolderFixture 'pass' $Extra
    $check = Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual
    Record 'app-folder-copies-pass' ($check.Problems.Count -eq 0 -and $check.Layout.Swept.Count -gt 0 -and @($check.Notices.Assets).Count -gt 0 -and $null -ne $check.Manual -and @($check.Manual.Pictures).Count -gt 0) "problems: $($check.Problems -join ' | '); swept $($check.Layout.Swept.Count); third-party files read $(@($check.Notices.Assets).Count); manual pictures $(if ($null -ne $check.Manual) { @($check.Manual.Pictures).Count } else { 'not read' })"

    $fixture = New-AppFolderFixture 'code-renames' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'crates\hbs_cli\src\install.rs') 'const SIM_HOST: &str = "hbs-sim.exe";' 'const SIM_HOST: &str = "hbs-simulator.exe";'
    Assert-AppProblems 'app-folder-code-renames-an-executable' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'no bin target of the workspace builds hbs-simulator\.exe', 'ops/build-app\.ps1 does not lay out hbs-simulator\.exe',
        'ops/build-app\.cmd lays out hbs-sim\.exe, which the code does not find in the app folder')

    $fixture = New-AppFolderFixture 'code-anchor' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'crates\hbs_files\src\places.rs') 'pub fn engine_path(executable: &Path)' 'pub fn engine_place(executable: &Path)'
    Assert-AppProblems 'app-folder-code-changes-a-read-line' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'crates/hbs_files/src/places\.rs forms the engine beside the app \(hbs_files::engine_path\) 0 time\(s\) in the form the gate reads')

    $fixture = New-AppFolderFixture 'code-new-exe' $Extra
    Write-Text (Join-Path $fixture.Dir 'crates\hbs_extra\src\lib.rs') "pub fn helper(exe: &std::path::Path) -> std::path::PathBuf {`n    exe.with_file_name(`"hbs-extra.exe`")`n}`n"
    Assert-AppProblems 'app-folder-code-forms-another-executable' (Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'crates/hbs_extra/src/lib.rs') $ps1 $cmd $notices $manual) @(
        'crates/hbs_extra/src/lib\.rs forms hbs-extra\.exe beside an executable, and the layout does not hold it')

    $fixture = New-AppFolderFixture 'ps1-lacks' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.ps1') "    [pscustomobject]@{ Package = 'hbs_driver_std'; Bin = 'hbs-driver-std' }`n" ''
    Assert-AppProblems 'app-folder-ps1-lacks-an-executable' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 does not lay out hbs-driver-std\.exe, which the code finds as the descriptor driver beside hbs\.exe')

    $fixture = New-AppFolderFixture 'cmd-package' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') 'set "_hbs_packages=hbstudio hbs_cli hbs_simhost ' 'set "_hbs_packages=hbstudio hbs_cli hbs_cli '
    Assert-AppProblems 'app-folder-cmd-names-another-package' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd builds bin hbs-sim with package hbs_cli; that bin target belongs to hbs_simhost')

    $fixture = New-AppFolderFixture 'cmd-folder' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') 'set "_hbs_folders=packs templates"' 'set "_hbs_folders=packs"'
    Assert-AppProblems 'app-folder-cmd-lacks-a-folder' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd does not copy templates\\, which the code finds as the templates beside hbs\.exe')

    $fixture = New-AppFolderFixture 'no-pack' $Extra
    Assert-AppProblems 'app-folder-product-pack-not-in-the-tree' (Test-AppFolder $fixture.Dir $packages @($fixture.Files | Where-Object { $_ -ne 'packs/std/pack.toml' }) $ps1 $cmd $notices $manual) @(
        'the product pack std \(hbs_files::PRODUCT_PACK_TABLE\) has no packs/std/pack\.toml in the tree')

    # The programs of product packs (hbs_files::PRODUCT_PROGRAM_PACKS): a script that does not
    # put one, one that builds it with another package or puts it into another pack, a program the
    # code names that no bin target builds or that is not bin/<bin>.exe, a manifest the tree lacks
    # or that does not name the program, and the program in the tree.
    $fixture = New-AppFolderFixture 'program-ps1-lacks' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.ps1') "    [pscustomobject]@{ Package = 'hbs_cmd_calc'; Bin = 'hbs-cmd-calc'; Pack = 'calc' }`n" ''
    Assert-AppProblems 'app-folder-ps1-lacks-a-pack-program' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 does not put hbs-cmd-calc\.exe into packs\\calc\\bin\\, the program bin/hbs-cmd-calc\.exe of the product pack calc \(hbs_files::PRODUCT_PROGRAM_PACKS\)')

    $fixture = New-AppFolderFixture 'program-cmd-package' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') 'set "_hbs_pack_programs=hbs_cmd_calc:hbs-cmd-calc:calc"' 'set "_hbs_pack_programs=hbs_cli:hbs-cmd-calc:std"'
    Assert-AppProblems 'app-folder-cmd-pack-program-of-another-package-and-pack' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd builds bin hbs-cmd-calc with package hbs_cli; that bin target belongs to hbs_cmd_calc',
        'ops/build-app\.cmd puts hbs-cmd-calc\.exe into packs\\std\\bin\\, which hbs_files::PRODUCT_PROGRAM_PACKS does not list as a program of the product pack std',
        'ops/build-app\.cmd does not put hbs-cmd-calc\.exe into packs\\calc\\bin\\')

    $fixture = New-AppFolderFixture 'program-not-built' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'crates\hbs_files\src\product.rs') '    programs: &["bin/hbs-cmd-calc.exe"],' '    programs: &["bin/hbs-cmd-calc.exe", "bin/hbs-cmd-sum.exe", "hbs-cmd-calc.exe"],'
    Assert-AppProblems 'app-folder-code-names-a-program-no-bin-builds' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'no bin target of the workspace builds hbs-cmd-sum\.exe, the program bin/hbs-cmd-sum\.exe of the product pack calc \(hbs_files::PRODUCT_PROGRAM_PACKS\)',
        'the product pack calc lists the program hbs-cmd-calc\.exe \(hbs_files::PRODUCT_PROGRAM_PACKS\), not bin/<bin>\.exe, where the scripts put a program')

    $fixture = New-AppFolderFixture 'program-manifest' $Extra
    Assert-AppProblems 'app-folder-program-pack-not-in-the-tree' (Test-AppFolder $fixture.Dir $packages @($fixture.Files | Where-Object { $_ -ne 'packs/calc/pack.toml' }) $ps1 $cmd $notices $manual) @(
        'the product pack calc \(hbs_files::PRODUCT_PROGRAM_PACKS\) has no packs/calc/pack\.toml in the tree')
    Write-Text (Join-Path $fixture.Dir 'packs\calc\pack.toml') "# stand-in`n"
    Assert-AppProblems 'app-folder-program-not-named-by-its-pack' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'packs/calc/pack\.toml does not name bin/hbs-cmd-calc\.exe, the program hbs_files::PRODUCT_PROGRAM_PACKS lists for it')
    Assert-AppProblems 'app-folder-program-in-the-tree' (Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'packs/calc/bin/hbs-cmd-calc.exe') $ps1 $cmd $notices $manual) @(
        'the tree holds packs/calc/bin/hbs-cmd-calc\.exe, the program the scripts put into the app folder from the build')

    # The notices. A notice taken out of one script, out of the tree or out of the policy entry.
    $fixture = New-AppFolderFixture 'notice-ps1-lacks' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.ps1') "    'crates/hbs_ui/assets/fonts/OFL-IBM.txt'`n" ''
    Assert-AppProblems 'app-folder-notice-ps1-lacks-one' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 does not lay out crates/hbs_ui/assets/fonts/OFL-IBM\.txt, a notice of the app folder \(policy appFolder\.notices\)')

    $fixture = New-AppFolderFixture 'notice-cmd-lacks' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') ' crates\hbs_ui\assets\lucide\LICENSE ' ' '
    Assert-AppProblems 'app-folder-notice-cmd-lacks-one' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd does not lay out crates/hbs_ui/assets/lucide/LICENSE, a notice of the app folder \(policy appFolder\.notices\)')

    $fixture = New-AppFolderFixture 'notice-not-in-tree' $Extra
    Assert-AppProblems 'app-folder-notice-not-in-the-tree' (Test-AppFolder $fixture.Dir $packages @($fixture.Files | Where-Object { $_ -ne 'crates/hbs_ui/assets/fonts/OFL-D2Coding.txt' }) $ps1 $cmd $notices $manual) @(
        'crates/hbs_ui/assets/fonts/OFL-D2Coding\.txt, a notice of the app folder \(policy appFolder\.notices\), is not in the tree')

    $fixture = New-AppFolderFixture 'notice-entry-lacks' $Extra
    $spec = Copy-NoticeSpec $notices
    $spec.assets = @($spec.assets | Where-Object { @($_.files) -notcontains 'crates/hbs_ui/assets/fonts/D2Coding.ttf' })
    Assert-AppProblems 'app-folder-notice-entry-lacks-a-font' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $spec $manual) @(
        'crates/hbs_ui/src/fonts\.rs:\d+: include_bytes! reads crates/hbs_ui/assets/fonts/D2Coding\.ttf, which no notice of the app folder covers \(policy appFolder\.notices\.assets\)',
        'ops/build-app\.ps1 lays out crates/hbs_ui/assets/fonts/OFL-D2Coding\.txt, which is not a notice of the app folder',
        'ops/build-app\.cmd lays out crates/hbs_ui/assets/fonts/OFL-D2Coding\.txt, which is not a notice of the app folder')

    # A third-party file more that product source reads: a font no entry covers fails; an icon in
    # the folder whose files the Lucide entry covers is covered.
    $fixture = New-AppFolderFixture 'asset-new-font' $Extra
    Write-Text (Join-Path $fixture.Dir 'crates\hbs_ui\src\extra.rs') "//! A face more.`npub const EXTRA: &[u8] = include_bytes!(`"../assets/fonts/Extra.ttf`");`n"
    Assert-AppProblems 'app-folder-asset-without-notice' (Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'crates/hbs_ui/src/extra.rs') $ps1 $cmd $notices $manual) @(
        'crates/hbs_ui/src/extra\.rs:2: include_bytes! reads crates/hbs_ui/assets/fonts/Extra\.ttf, which no notice of the app folder covers \(policy appFolder\.notices\.assets\) and which is in no place of the repository''s own')

    $fixture = New-AppFolderFixture 'asset-new-icon' $Extra
    Write-Text (Join-Path $fixture.Dir 'crates\hbs_ui\src\extra.rs') "//! An icon more.`npub const EXTRA: &[u8] = include_bytes!(`"../assets/lucide/anchor.svg`");`n"
    $check = Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'crates/hbs_ui/src/extra.rs') $ps1 $cmd $notices $manual
    Record 'app-folder-asset-covered-by-its-entry' ($check.Problems.Count -eq 0 -and @($check.Notices.Assets) -ccontains 'crates/hbs_ui/assets/lucide/anchor.svg') "problems: $($check.Problems -join ' | ')"

    $fixture = New-AppFolderFixture 'asset-unnamed' $Extra
    Write-Text (Join-Path $fixture.Dir 'crates\hbs_ui\src\extra.rs') "//! A read the scan cannot name.`npub const EXTRA: &[u8] = include_bytes!(concat!(`"../assets/`", `"x.ttf`"));`n"
    Assert-AppProblems 'app-folder-asset-read-not-named' (Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'crates/hbs_ui/src/extra.rs') $ps1 $cmd $notices $manual) @(
        'crates/hbs_ui/src/extra\.rs:2: include_bytes! argument is not one string literal, so the gate cannot tell which notice the file it reads needs')

    # An entry that covers nothing product source reads, a crate's NOTICE.md that is no notice,
    # the notices folder of a script, and the entry itself.
    $fixture = New-AppFolderFixture 'notice-entry-stale' $Extra
    $spec = Copy-NoticeSpec $notices
    $spec.assets = @($spec.assets) + @([pscustomobject]@{ files = @('crates/hbs_ui/assets/gone/*.png'); notices = @('crates/hbs_ui/NOTICE.md') })
    Assert-AppProblems 'app-folder-notice-entry-covers-nothing' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $spec $manual) @(
        'the policy entry appFolder\.notices\.assets names crates/hbs_ui/assets/gone/\*\.png, which no product source under crates/\*/src/ reads at compile time')

    $fixture = New-AppFolderFixture 'notice-crate' $Extra
    Write-Text (Join-Path $fixture.Dir 'crates\hbs_view_extra\NOTICE.md') "# Sources and notices`n"
    Assert-AppProblems 'app-folder-crate-notice-not-laid-out' (Test-AppFolder $fixture.Dir $packages (@($fixture.Files) + 'crates/hbs_view_extra/NOTICE.md') $ps1 $cmd $notices $manual) @(
        'crates/hbs_view_extra/NOTICE\.md is not a notice of the app folder \(policy appFolder\.notices\.sources\)')

    $fixture = New-AppFolderFixture 'notice-folder' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') 'set "_hbs_notice_folder=notices"' 'set "_hbs_notice_folder=licenses"'
    Assert-AppProblems 'app-folder-cmd-notices-elsewhere' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd lays out the notices in licenses\\, not in notices\\ \(policy appFolder\.notices\.folder\)')

    $fixture = New-AppFolderFixture 'notice-spec' $Extra
    Assert-AppProblems 'app-folder-no-notices-entry' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $null $manual) @(
        'the policy entry appFolder has no notices entry')
    $spec = Copy-NoticeSpec $notices
    $spec.PSObject.Properties.Remove('own')
    $spec.folder = 'a\b'
    Assert-AppProblems 'app-folder-notices-entry-shape' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $spec $manual) @(
        'the policy entry appFolder\.notices\.own must be a list of repository paths', "the policy entry appFolder\.notices\.folder must be one folder name, not 'a\\b'")

    # The folder of the license texts of the linked packages: both scripts copy the one the
    # entry names, the entry is there, and no other notice lies in that folder.
    $fixture = New-AppFolderFixture 'third-party-ps1' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.ps1') "`$thirdParty = 'third-party'" "`$thirdParty = 'licenses'"
    Assert-AppProblems 'app-folder-ps1-third-party-elsewhere' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 copies the license texts of the linked packages from licenses\\, not from third-party\\ \(policy appFolder\.notices\.thirdParty\.folder\)')
    $fixture = New-AppFolderFixture 'third-party-cmd' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') "set `"_hbs_third_party=third-party`"`r`n" ''
    Assert-AppProblems 'app-folder-cmd-names-no-third-party' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd sets _hbs_third_party 0 time\(s\) in the form the gate reads')
    $fixture = New-AppFolderFixture 'third-party-entry' $Extra
    $spec = Copy-NoticeSpec $notices
    $spec.PSObject.Properties.Remove('thirdParty')
    Assert-AppProblems 'app-folder-no-third-party-entry' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $spec $manual) @(
        'the policy entry appFolder\.notices has no thirdParty entry')
    $spec = Copy-NoticeSpec $notices
    $spec.repository = @($spec.repository) + @('third-party/README.md')
    Assert-AppProblems 'app-folder-notice-in-the-third-party-folder' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $spec $manual) @(
        'third-party/README\.md, a notice of the app folder \(policy appFolder\.notices\), lies in third-party/')

    # The manual (policy appFolder.manual, UXR-MAN): the entry, both scripts, the code's folder and
    # file, the manual in the tree and every picture it shows in its folder.
    $fixture = New-AppFolderFixture 'manual' $Extra
    $passed = Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual
    $pictures = @()
    if ($null -ne $passed.Manual) { $pictures = @($passed.Manual.Pictures) }
    $wanted = @(Get-ManualInputs $Inputs $manual | Where-Object { $_ -match '(?i)\.(?:png|jpe?g|gif|svg|webp|bmp)$' })
    Record 'app-folder-manual-shows-the-pictures-of-its-folder' ($passed.Problems.Count -eq 0 -and $pictures.Count -gt 0 -and (Test-SameList ([string[]]$pictures) ([string[]](Get-OrdinalSet $wanted)))) (
        "problems: $($passed.Problems -join ' | '); pictures shown $(Format-Items $pictures); picture files in the folder $(Format-Items $wanted)")
    Assert-AppProblems 'app-folder-no-manual-entry' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $null) @(
        'the policy entry appFolder has no manual entry, so nothing names the tree''s folder that the scripts copy to manual\\, where the app opens manual\\README\.md')
    Assert-AppProblems 'app-folder-manual-entry-shape' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices ([pscustomobject]@{ from = 'docs\manual' })) @(
        "the policy entry appFolder\.manual\.from must be a folder of the tree written with '/', not 'docs\\manual'")
    Assert-AppProblems 'app-folder-manual-entry-names-another-folder' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices ([pscustomobject]@{ from = 'docs/guide' })) @(
        'ops/build-app\.ps1 copies the manual from docs/manual/, not from docs/guide/ \(policy appFolder\.manual\.from\)',
        'ops/build-app\.cmd copies the manual from docs/manual/, not from docs/guide/',
        'docs/guide/README\.md, the manual the app opens as manual\\README\.md, is not in the tree')
    Assert-AppProblems 'app-folder-manual-not-in-the-tree' (Test-AppFolder $fixture.Dir $packages @($fixture.Files | Where-Object { $_ -cne 'docs/manual/README.md' }) $ps1 $cmd $notices $manual) @(
        'docs/manual/README\.md, the manual the app opens as manual\\README\.md, is not in the tree')
    if ($pictures.Count -gt 0) {
        Assert-AppProblems 'app-folder-manual-picture-not-in-the-tree' (Test-AppFolder $fixture.Dir $packages @($fixture.Files | Where-Object { $_ -cne $pictures[0] }) $ps1 $cmd $notices $manual) @(
            "docs/manual/README\.md:\d+ shows the picture $([regex]::Escape($pictures[0])), which is not in the tree")
    }
    # A link out of the folder is counted, and a picture out of it fails.
    Add-Text (Join-Path $fixture.Dir 'docs\manual\README.md') "`n[spec](../spec/ux.md)`n"
    $linked = Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual
    Record 'app-folder-manual-counts-a-link-out-of-its-folder' ($linked.Problems.Count -eq 0 -and $null -ne $linked.Manual -and $null -ne $passed.Manual -and $linked.Manual.Outside -eq $passed.Manual.Outside + 1) (
        "problems: $($linked.Problems -join ' | '); links out before $(if ($null -ne $passed.Manual) { $passed.Manual.Outside }), after $(if ($null -ne $linked.Manual) { $linked.Manual.Outside })")
    Add-Text (Join-Path $fixture.Dir 'docs\manual\README.md') "`n![a picture](../spec/shot.png)`n"
    Assert-AppProblems 'app-folder-manual-picture-out-of-its-folder' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'docs/manual/README\.md:\d+ shows the picture docs/spec/shot\.png, which lies outside docs/manual/, so the app folder''s manual\\ would lack it')

    $fixture = New-AppFolderFixture 'manual-ps1' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.ps1') "`$manualFolder = 'manual'`n" ''
    Assert-AppProblems 'app-folder-ps1-names-no-manual' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 names the manual \(\$manualFolder = ''\.\.\.''\) 0 time\(s\) in the form the gate reads')
    $fixture = New-AppFolderFixture 'manual-cmd' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'ops\build-app.cmd') 'set "_hbs_manual_from=docs\manual"' 'set "_hbs_manual_from=docs\guide"'
    Assert-AppProblems 'app-folder-cmd-copies-the-manual-from-another-folder' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.cmd copies the manual from docs/guide/, not from docs/manual/ \(policy appFolder\.manual\.from\)')
    $fixture = New-AppFolderFixture 'manual-code' $Extra
    Edit-FixtureText (Join-Path $fixture.Dir 'crates\hbstudio\src\assembly_flow.rs') '["manual", "README.md"]' '["help", "README.md"]'
    Assert-AppProblems 'app-folder-code-moves-the-manual' (Test-AppFolder $fixture.Dir $packages $fixture.Files $ps1 $cmd $notices $manual) @(
        'ops/build-app\.ps1 lays out the manual in manual\\, not in help\\, where the app opens help\\README\.md \(MANUAL_IN_APP_FOLDER\)',
        'ops/build-app\.cmd lays out the manual in manual\\, not in help\\')
}

# ---- third-party licenses (tools\third-party.ps1, third-party\) -----------------------------
# The gate checks that the folder third-party\ holds what tools\third-party.ps1 writes from
# Cargo.lock and the package sources (Get-ThirdParty and Test-ThirdParty, defined above from
# tools\gate.ps1). The cases take what cargo metadata and cargo tree report for this repository
# (offline, read only) and its policy entry, check the repository's folder, then change a copy
# of the folder, the lines cargo tree printed, a package's version or the policy entry, and
# expect the check to name what differs. Write-ThirdParty (defined above from
# tools\third-party.ps1) writes into a fixture folder.

function Get-RepositoryThirdParty($Layout, $Notices) {
    # The inputs of the third-party check on this repository: the packages of cargo metadata and
    # the workspace member ids, the roots of the layout $Layout, the lines cargo tree prints for
    # them, and the policy entry ($Notices.ThirdParty, Read-ThirdPartySpec). Offline.
    $roots = @(Get-ThirdPartyRoots $Layout)
    Push-Location -LiteralPath $script:Repo
    try {
        $lock = Get-HbsTokenDir $script:Repo
        $json = @(Invoke-HbsCargo -Arguments @('metadata', '--format-version', '1', '--all-features', '--locked', '--offline') -LockDir $lock -Worktree $script:Repo -Capture) -join "`n"
        $lines = @(Invoke-HbsCargo -Arguments (Get-ThirdPartyCommand $roots) -LockDir $lock -Worktree $script:Repo -Capture)
    } finally { Pop-Location }
    $metadata = $json | ConvertFrom-Json
    return [pscustomobject]@{ Packages = @($metadata.packages); Ids = [string[]]@($metadata.workspace_members); Roots = [string[]]$roots; Lines = [string[]]$lines; Third = $Notices.ThirdParty }
}

function Get-ThirdPartyCheck($Cargo, $Packages, [string[]]$Lines, $Third, [string]$Root, [string[]]$Files) {
    # What tools\third-party.ps1 would write for the cargo tree lines $Lines and the metadata
    # packages $Packages (with the roots and member ids of $Cargo, Get-RepositoryThirdParty) under
    # the policy entry $Third, and the check of the tree $Root (its files $Files) against it:
    # Problems, Expected (Get-ThirdParty) and Linked.
    $problems = New-Object 'Collections.Generic.List[string]'
    $linked = @(Read-LinkedPackages $Lines $Packages $Cargo.Ids $problems)
    $expected = Get-ThirdParty $Third $linked $Cargo.Roots $problems
    [void](Test-ThirdParty $Root $Files $Third $expected $problems)
    return [pscustomobject]@{ Problems = $problems.ToArray(); Expected = $expected; Linked = $linked }
}

function New-ThirdPartyFixture([string]$Name, [string]$Folder) {
    # A folder with a copy of the repository's folder $Folder at the same path: Dir and Files (the
    # copied files as repository paths).
    $dir = Join-Path $script:Root "third-party\$Name"
    Copy-Tree (Join-Path $script:Repo $Folder) (Join-Path $dir $Folder)
    return [pscustomobject]@{ Dir = $dir; Files = [string[]]@(Get-FolderFiles $dir) }
}

function Test-ThirdPartyCases($Inputs, $Layout, $Notices) {
    # The repository's folder is what the script writes; a package taken out of the list, another
    # version in the list or in Cargo.lock, a package more or less in Cargo.lock, a text taken
    # out of the folder or of its row, a text changed, a file more, another license, and each
    # broken declaration of borrowed texts fail with their sentences; the writer writes what the
    # check accepts, the same bytes twice, and refuses a link.
    $cargo = Get-RepositoryThirdParty $Layout $Notices
    $third = $cargo.Third
    $folder = $third.Folder
    $index = "$folder/README.md"
    $repoFiles = [string[]]@($Inputs.Files | Where-Object { $_.StartsWith($folder + '/', [StringComparison]::Ordinal) })
    $check = Get-ThirdPartyCheck $cargo $cargo.Packages $cargo.Lines $third $script:Repo $repoFiles
    $expected = $check.Expected
    $textless = @($expected.Rows | Where-Object { @($_.Files).Count -eq 0 })
    Record 'third-party-repository-holds-what-the-script-writes' ($check.Problems.Count -eq 0 -and $check.Linked.Count -gt 0 -and $expected.Texts -gt 0 -and $textless.Count -eq 0 -and
        @($repoFiles).Count -eq $expected.Files.Count) "problems: $($check.Problems -join ' | '); packages $($check.Linked.Count), texts $($expected.Texts), rows without a text $($textless.Count), files $(@($repoFiles).Count) of $($expected.Files.Count)"
    if ($check.Problems.Count -gt 0) { return }

    # A git source's symbolic link holds below vendor\ the file it names, and its row says so: the
    # Zed crates' LICENSE-APACHE is the Apache-2.0 text of the Zed repository's root, which the
    # repository also holds as the notice of the GPUI adaptations
    # (crates/hbs_ui/assets/LICENSE-GPUI-APACHE).
    $gpui = @($expected.Rows | Where-Object { $_.Name -ceq 'gpui' })
    $reference = [IO.File]::ReadAllBytes((Join-Path $script:Repo 'crates\hbs_ui\assets\LICENSE-GPUI-APACHE'))
    $ok = $gpui.Count -eq 1 -and @($gpui[0].Files).Count -eq 1 -and $gpui[0].Files[0].Name -ceq 'LICENSE-APACHE' -and $gpui[0].Files[0].Link -ceq 'LICENSE-APACHE' -and
        [Convert]::ToBase64String([byte[]]$expected.Files[$gpui[0].Files[0].Text]) -ceq [Convert]::ToBase64String($reference)
    Record 'third-party-git-link-read-as-the-file-it-names' $ok "gpui rows $($gpui.Count); $(if ($gpui.Count -eq 1) { @($gpui[0].Files | ForEach-Object { "$($_.Name) -> $($_.Text) (link '$($_.Link)')" }) -join ', ' })"

    # The package the list cases change: the first row with license files of its own whose name
    # appears once; its line in README.md; one of its texts.
    $seen = New-Object 'Collections.Generic.Dictionary[string,int]' ([StringComparer]::Ordinal)
    foreach ($each in $expected.Rows) { if ($seen.ContainsKey($each.Name)) { $seen[$each.Name] = $seen[$each.Name] + 1 } else { $seen[$each.Name] = 1 } }
    $row = @($expected.Rows | Where-Object { -not $_.Borrowed -and $seen[$_.Name] -eq 1 })[0]
    $label = "$($row.Name) $($row.Version)"
    $line = @($expected.Index.Split([char]"`n") | Where-Object { $_.StartsWith("| $($row.Name) | $($row.Version) | ", [StringComparison]::Ordinal) })[0]
    $text = $row.Files[0].Text
    $name = [regex]::Escape($row.Name); $version = [regex]::Escape($row.Version); $source = [regex]::Escape($row.Source)
    $fixed = [regex]::Escape($index)

    # The list: a package taken out, another version, another license, a text not named.
    $fixture = New-ThirdPartyFixture 'lacks-a-package' $folder
    Edit-FixtureText (Join-Path $fixture.Dir $index) ($line + "`n") ''
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir $fixture.Files $third $expected $problems)
    Assert-AppProblems 'third-party-list-lacks-a-package' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "the product executables link $name $version \($source\) \(Cargo\.lock\), which $fixed does not list")

    $fixture = New-ThirdPartyFixture 'other-version' $folder
    Edit-FixtureText (Join-Path $fixture.Dir $index) $line $line.Replace("| $($row.Version) |", "| 0.0.0-other |")
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir $fixture.Files $third $expected $problems)
    Assert-AppProblems 'third-party-list-names-another-version' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$fixed lists $name 0\.0\.0-other \($source\); Cargo\.lock has $name $version for the product executables")

    $fixture = New-ThirdPartyFixture 'other-license' $folder
    Edit-FixtureText (Join-Path $fixture.Dir $index) $line $line.Replace("| $($row.License) |", '| Other-1.0 |')
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir $fixture.Files $third $expected $problems)
    Assert-AppProblems 'third-party-list-gives-another-license' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$fixed gives $name $version the license 'Other-1\.0'; its manifest says '$([regex]::Escape($row.License))'")

    $fixture = New-ThirdPartyFixture 'row-lacks-a-text' $folder
    $link = $text.Substring($folder.Length + 1)
    $cell = @($line.Split([char]'|'))[5]
    $kept = [regex]::Replace($cell, '\[[^\]]*\]\(' + [regex]::Escape($link) + '\)(?: \([^)]*\))?(?:, )?', '')
    Edit-FixtureText (Join-Path $fixture.Dir $index) $line $line.Replace($cell, $kept)
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir $fixture.Files $third $expected $problems)
    Assert-AppProblems 'third-party-row-names-no-text' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$fixed does not name $([regex]::Escape($text)), the text of $([regex]::Escape($row.Files[0].Name)) for $name $version")

    # The texts: one taken out, one changed, a file more.
    $fixture = New-ThirdPartyFixture 'lacks-a-text' $folder
    [IO.File]::Delete((Join-Path $fixture.Dir $text.Replace('/', '\')))
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir @($fixture.Files | Where-Object { $_ -cne $text }) $third $expected $problems)
    Assert-AppProblems 'third-party-text-taken-out' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$([regex]::Escape($text)), the text of .*$([regex]::Escape($row.Files[0].Name)) of $name $version.*, is not in the tree")

    $fixture = New-ThirdPartyFixture 'text-changed' $folder
    $changed = Join-Path $fixture.Dir $text.Replace('/', '\')
    [IO.File]::WriteAllBytes($changed, [byte[]](@([IO.File]::ReadAllBytes($changed)) + @([byte]0x20)))
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir $fixture.Files $third $expected $problems)
    Assert-AppProblems 'third-party-text-changed' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$([regex]::Escape($text)) is not the bytes of .*$name $version.* in the package source")

    $fixture = New-ThirdPartyFixture 'file-more' $folder
    Write-Text (Join-Path $fixture.Dir "$folder\texts\0000000000000000.txt") "a text no package names`n"
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $fixture.Dir (@($fixture.Files) + "$folder/texts/0000000000000000.txt") $third $expected $problems)
    Assert-AppProblems 'third-party-file-more' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        "$([regex]::Escape($folder))/texts/0000000000000000\.txt is no file tools\\third-party\.ps1 writes \(no package names it\)")

    # Cargo.lock: a package less, a package more, another version (the metadata package of the
    # row with another version, at the same source folder).
    $lines = @($cargo.Lines | Where-Object { -not $_.StartsWith("$($row.Name) v$($row.Version)", [StringComparison]::Ordinal) })
    $lockCheck = Get-ThirdPartyCheck $cargo $cargo.Packages $lines $third $script:Repo $repoFiles
    Assert-AppProblems 'third-party-lock-links-a-package-less' $lockCheck @(
        "$fixed lists $name $version \($source\), which the product executables do not link \(Cargo\.lock\)")

    $linkedIds = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($package in $check.Linked) { [void]$linkedIds.Add([string]$package.id) }
    $more = @($cargo.Packages | Where-Object {
        -not $linkedIds.Contains([string]$_.id) -and [Array]::IndexOf($cargo.Ids, [string]$_.id) -lt 0 -and
            [string]$_.source -ceq 'registry+https://github.com/rust-lang/crates.io-index' -and (Test-Path -LiteralPath ([IO.Path]::GetDirectoryName([string]$_.manifest_path)))
    } | Sort-Object -Property name)[0]
    $lockCheck = Get-ThirdPartyCheck $cargo $cargo.Packages (@($cargo.Lines) + "$($more.name) v$($more.version)") $third $script:Repo $repoFiles
    Assert-AppProblems 'third-party-lock-links-a-package-more' $lockCheck @(
        "the product executables link $([regex]::Escape($more.name)) $([regex]::Escape($more.version)) \(crates\.io\) \(Cargo\.lock\), which $fixed does not list")

    $original = @($check.Linked | Where-Object { $_.name -ceq $row.Name })[0]
    $moved = $original.PSObject.Copy()
    $moved.version = '99.0.0'
    $packages = @(@($cargo.Packages | Where-Object { [string]$_.id -cne [string]$original.id }) + $moved)
    $lines = @($cargo.Lines | ForEach-Object { if ($_.StartsWith("$($row.Name) v$($row.Version)", [StringComparison]::Ordinal)) { "$($row.Name) v99.0.0" + $_.Substring("$($row.Name) v$($row.Version)".Length) } else { $_ } })
    $lockCheck = Get-ThirdPartyCheck $cargo $packages $lines $third $script:Repo $repoFiles
    Assert-AppProblems 'third-party-lock-has-another-version' $lockCheck @(
        "$fixed lists $name $version \($source\); Cargo\.lock has $name 99\.0\.0 for the product executables")

    # The policy entry: a package without a license file left out, one with license files named,
    # a license its manifest does not name, a lender that is not linked; the entry's shape.
    $first = @($third.Borrowed)[0]
    $borrower = @($expected.Rows | Where-Object { $_.Name -ceq $first.Packages[0] })[0]
    $rest = @(@($third.Borrowed) | Select-Object -Skip 1)
    $spec = [pscustomobject]@{ Folder = $folder; Borrowed = @(@([pscustomobject]@{ Packages = [string[]]@($first.Packages | Select-Object -Skip 1); From = $first.From; Texts = $first.Texts }) + $rest) }
    $specCheck = Get-ThirdPartyCheck $cargo $cargo.Packages $cargo.Lines $spec $script:Repo $repoFiles
    Assert-AppProblems 'third-party-no-license-file-and-no-declaration' $specCheck @(
        "$([regex]::Escape($borrower.Name)) $([regex]::Escape($borrower.Version)) \(crates\.io\) holds no license file in its source \(its manifest says license '$([regex]::Escape($borrower.License))'\), and the policy entry appFolder\.notices\.thirdParty\.borrowed names no text for it")

    $spec = [pscustomobject]@{ Folder = $folder; Borrowed = @(@([pscustomobject]@{ Packages = [string[]]@(@($first.Packages) + $first.From); From = $first.From; Texts = $first.Texts }) + $rest) }
    $specCheck = Get-ThirdPartyCheck $cargo $cargo.Packages $cargo.Lines $spec $script:Repo $repoFiles
    Assert-AppProblems 'third-party-declaration-for-a-package-with-license-files' $specCheck @(
        "the policy entry appFolder\.notices\.thirdParty\.borrowed names $([regex]::Escape($first.From)), whose source holds license files")

    $wrong = @(@($first.Texts)[0] | ForEach-Object { [pscustomobject]@{ File = $_.File; License = 'Other-1.0' } })
    $spec = [pscustomobject]@{ Folder = $folder; Borrowed = @(@([pscustomobject]@{ Packages = $first.Packages; From = $first.From; Texts = $wrong }) + $rest) }
    $specCheck = Get-ThirdPartyCheck $cargo $cargo.Packages $cargo.Lines $spec $script:Repo $repoFiles
    Assert-AppProblems 'third-party-declaration-of-another-license' $specCheck @(
        "takes $([regex]::Escape($wrong[0].File)) of $([regex]::Escape($first.From)) as the text of Other-1\.0, which the license '.*' of $([regex]::Escape($first.From)) .* does not name",
        "gives $([regex]::Escape($borrower.Name)) $([regex]::Escape($borrower.Version)) a text of Other-1\.0, which its license '$([regex]::Escape($borrower.License))' does not name")

    $spec = [pscustomobject]@{ Folder = $folder; Borrowed = @(@([pscustomobject]@{ Packages = $first.Packages; From = 'hbs-not-linked'; Texts = $first.Texts }) + $rest) }
    $specCheck = Get-ThirdPartyCheck $cargo $cargo.Packages $cargo.Lines $spec $script:Repo $repoFiles
    Assert-AppProblems 'third-party-declaration-from-a-package-not-linked' $specCheck @(
        'the policy entry appFolder\.notices\.thirdParty\.borrowed takes texts from hbs-not-linked, which the product executables do not link')

    $problems = New-Object 'Collections.Generic.List[string]'
    $none = Read-ThirdPartySpec $null $problems
    $shape = Read-ThirdPartySpec ([pscustomobject]@{ folder = 'a\b'; borrowed = @([pscustomobject]@{ packages = @('x'); from = 'y' }) }) $problems
    Assert-AppProblems 'third-party-entry-shape' ([pscustomobject]@{ Problems = $problems.ToArray() }) @(
        'the policy entry appFolder\.notices has no thirdParty entry', "the policy entry appFolder\.notices\.thirdParty\.folder must be one folder name, not 'a\\b'",
        'each entry of the policy entry appFolder\.notices\.thirdParty\.borrowed names its packages, the package they borrow from and its texts')
    Record 'third-party-entry-shape-gives-no-entry' ($null -eq $none -and $null -eq $shape) "none: $($null -eq $none); shape: $($null -eq $shape)"

    # The writer: over a folder with files more, it writes the files the check accepts and
    # removes the rest; again, it changes nothing; a link in the folder is refused untouched.
    $dir = Join-Path $script:Root 'third-party\write'
    Write-Text (Join-Path $dir "$folder\texts\stale.txt") "stale`n"
    Write-Text (Join-Path $dir "$folder\old\x.txt") "old`n"
    $first = Write-ThirdParty $dir $folder $expected.Files
    $listing = Get-Listing (Join-Path $dir $folder)
    $problems = New-Object 'Collections.Generic.List[string]'
    [void](Test-ThirdParty $dir ([string[]]@(Get-FolderFiles $dir)) $third $expected $problems)
    $second = Write-ThirdParty $dir $folder $expected.Files
    $ok = $first.Written -eq $expected.Files.Count -and $first.Removed -eq 2 -and $problems.Count -eq 0 -and $second.Written -eq 0 -and $second.Removed -eq 0 -and
        (Test-SameList (Get-Listing (Join-Path $dir $folder)) $listing) -and (Test-SameList $listing (Get-Listing (Join-Path $script:Repo $folder)))
    Record 'third-party-writer-writes-what-the-check-accepts' $ok "first: $($first.Written) written, $($first.Removed) removed; second: $($second.Written) written, $($second.Removed) removed; problems: $($problems -join ' | ')"

    $outside = Join-Path $script:Root 'third-party\outside'
    Write-Text (Join-Path $outside 'keep.txt') "keep`n"
    [void](New-Item -ItemType Junction -Path (Join-Path $dir "$folder\link") -Target $outside)
    $refused = ''
    try { [void](Write-ThirdParty $dir $folder $expected.Files) } catch { $refused = $_.Exception.Message }
    Record 'third-party-writer-refuses-a-link' ($refused -match 'is a link; the folder third-party\\ holds no link' -and (Test-Path -LiteralPath (Join-Path $outside 'keep.txt')) -and
        (Test-Path -LiteralPath (Join-Path $dir "$folder\link"))) "refused: $refused"
    [IO.Directory]::Delete((Join-Path $dir "$folder\link"))

    # A name that differs only in letter case from one the writer writes (review FN-F17): Windows
    # opens the two as one file, so README.MD would be taken for README.md and then removed as a
    # file more, and files would land under Texts\ or THIRD-PARTY\, which git and the gate keep
    # apart. Each is refused with its names before anything changes: a file, a folder below the
    # folder, the folder itself.
    $readmeBytes = [byte[]]$expected.Files[$index]
    $textName = $text.Substring($text.LastIndexOf([char]'/') + 1)
    $upper = $folder.ToUpperInvariant()
    $cases = @(
        [pscustomobject]@{ Name = 'file'; File = "$folder\README.MD"; Bytes = $readmeBytes; Clash = "$folder/README.MD differs only in letter case from $index, a name it writes" }
        [pscustomobject]@{ Name = 'folder'; File = "$folder\Texts\$textName"; Bytes = [byte[]]$expected.Files[$text]; Clash = "$folder/Texts differs only in letter case from $folder/texts, a name it writes" }
        [pscustomobject]@{ Name = 'top-folder'; File = "$upper\README.md"; Bytes = $readmeBytes; Clash = "$upper\ differs only in letter case from $folder\, the folder it writes" }
    )
    foreach ($case in $cases) {
        $caseDir = Join-Path $script:Root "third-party\case-$($case.Name)"
        Write-Bytes (Join-Path $caseDir $case.File) $case.Bytes
        $before = Get-Listing $caseDir
        $refused = ''
        try { [void](Write-ThirdParty $caseDir $folder $expected.Files) } catch { $refused = $_.Exception.Message }
        $after = Get-Listing $caseDir
        Record "third-party-writer-refuses-a-$($case.Name)-in-another-letter-case" ($refused.Contains($case.Clash) -and $refused.EndsWith(', then run again', [StringComparison]::Ordinal) -and
            (Test-SameList $after $before)) "refused: '$refused'; listing before $(Format-Items $before), after $(Format-Items $after)"
    }

    $run = Invoke-PsFile (Join-Path $script:Repo 'tools\third-party.ps1') @('now') $script:Repo @{} 'third-party-argument.log'
    Record 'third-party-script-takes-no-argument' ($run.Code -eq 2 -and $run.Text.TrimEnd() -ceq '[third-party] REFUSED: tools\third-party.ps1 takes no argument.') "exit $($run.Code): $($run.Text)"

    Test-ThirdPartyNetwork
}

function Get-CargoArguments([string]$Script, [string]$Command) {
    # The argument lists of the calls of $Command in tools\$Script, as written: an array of string
    # constants, or the list of Get-ThirdPartyCommand (defined above from tools\gate.ps1) for the
    # roots hbs_cli and hbstudio; $null for any other form.
    $tokens = $null
    $errors = $null
    $ast = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot $Script), [ref]$tokens, [ref]$errors)
    $calls = @($ast.FindAll({ param($node) $node -is [Management.Automation.Language.CommandAst] -and $node.GetCommandName() -ceq $Command }, $true))
    $lists = @()
    foreach ($call in $calls) {
        $value = $null
        for ($k = 1; $k -lt $call.CommandElements.Count; $k++) {
            $element = $call.CommandElements[$k]
            if ($element -is [Management.Automation.Language.CommandParameterAst]) { continue }
            if ($element.Extent.Text -match '^\(Get-ThirdPartyCommand ') { $value = [string[]]@(Get-ThirdPartyCommand @('hbs_cli', 'hbstudio')) }
            else { try { $value = [string[]]@($element.SafeGetValue()) } catch { $value = $null } }
            break
        }
        $lists += ,$value
    }
    return ,$lists
}

function Test-ThirdPartyNetwork {
    # What tools\README.md ("Third-party licenses", "Network") says of the network (review FN-F18,
    # then J98): tools\third-party.ps1 runs cargo only offline (its metadata command as the README
    # names it, and the cargo tree of the check); the gate's vendor stage runs cargo metadata once,
    # as the README names it, with --offline; the repository's .cargo\config.toml runs cargo offline.
    $readme = [regex]::Replace([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'README.md')), '\s+', ' ')
    $bullet = [regex]::Match($readme, '- \*\*Network\.\*\* .*?(?= - \*\*| ## |$)').Value
    $scriptCalls = Get-CargoArguments 'third-party.ps1' 'Invoke-HbsCargo'
    $gateCalls = Get-CargoArguments 'gate.ps1' 'Invoke-GateCargo'
    $metadata = @($scriptCalls | Where-Object { $null -ne $_ -and $_[0] -ceq 'metadata' })
    $tree = @($scriptCalls | Where-Object { $null -ne $_ -and $_[0] -ceq 'tree' })
    $offline = @($scriptCalls | Where-Object { $null -eq $_ -or [Array]::IndexOf([string[]]$_, '--offline') -lt 0 })
    $gate = @($gateCalls | Where-Object { $null -ne $_ -and $_[0] -ceq 'metadata' })
    $config = [IO.File]::ReadAllText((Join-Path $script:Repo '.cargo\config.toml'))
    $ok = $scriptCalls.Count -eq 2 -and $metadata.Count -eq 1 -and $tree.Count -eq 1 -and $offline.Count -eq 0 -and
        $readme.Contains('`cargo ' + ($metadata[0] -join ' ') + '`') -and $bullet.Contains('`tools\third-party.ps1` reaches none') -and
        $gate.Count -eq 1 -and [Array]::IndexOf([string[]]$gate[0], '--offline') -ge 0 -and $bullet.Contains('`cargo ' + ($gate[0] -join ' ') + '` runs with `--offline`') -and
        $config -cmatch '(?m)^\[net\]\noffline = true$'
    $shown = @(foreach ($list in @($scriptCalls) + @($gate)) { if ($null -eq $list) { '(not read)' } else { $list -join ' ' } })
    Record 'third-party-network-as-the-readme-says' $ok "script and gate metadata: $(Format-Items $shown); README bullet found: $($bullet.Length -gt 0); config offline: $($config -cmatch '(?m)^\[net\]\noffline = true$')"

    # tools\vendor.ps1: each of its cargo commands says --offline (cargo vendor, and cargo metadata
    # and cargo tree with its work folder in the place of vendor\ or on vendor\).
    $tokens = $null
    $errors = $null
    $ast = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'vendor.ps1'), [ref]$tokens, [ref]$errors)
    $calls = @($ast.FindAll({ param($node) $node -is [Management.Automation.Language.CommandAst] -and $node.GetCommandName() -ceq 'Invoke-HbsCargo' }, $true))
    $online = @($calls | Where-Object { $_.Extent.Text.IndexOf("'--offline'", [StringComparison]::Ordinal) -lt 0 -and $_.Extent.Text.IndexOf('Get-VendorTreeCommand', [StringComparison]::Ordinal) -lt 0 })
    Record 'vendor-script-runs-cargo-offline' ($calls.Count -eq 5 -and $online.Count -eq 0 -and [Array]::IndexOf((Get-VendorTreeCommand), '--offline') -ge 0) (
        "$($calls.Count) cargo call(s); without --offline: $(Format-Items @($online | ForEach-Object { $_.Extent.Text }))")
}

function Get-Listing([string]$Dir) {
    # Every folder (with a trailing \) and every file (with its SHA-256) below $Dir, as paths
    # relative to it, in ordinal order.
    $sha = [Security.Cryptography.SHA256]::Create()
    $items = New-Object 'Collections.Generic.List[string]'
    try {
        foreach ($folder in [IO.Directory]::GetDirectories($Dir, '*', [IO.SearchOption]::AllDirectories)) { $items.Add($folder.Substring($Dir.Length + 1) + '\') }
        foreach ($file in [IO.Directory]::GetFiles($Dir, '*', [IO.SearchOption]::AllDirectories)) {
            $items.Add($file.Substring($Dir.Length + 1) + ' ' + [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($file))).Replace('-', ''))
        }
    } finally { $sha.Dispose() }
    $array = $items.ToArray()
    [Array]::Sort($array, [StringComparer]::Ordinal)
    return ,$array
}

function Get-OrdinalSet([string[]]$Items) {
    $set = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    foreach ($item in $Items) { [void]$set.Add($item) }
    return ,([string[]]@($set))
}

function Get-NoticeListing($Notices) {
    # The listing (Get-Listing) the notices folder must have: each notice of $Notices (Get-AppNotices)
    # at its path, with the SHA-256 of the repository's file, and every folder above one; and the
    # repository's folder of the license texts of the linked packages ($Notices.ThirdParty), file
    # for file.
    $sha = [Security.Cryptography.SHA256]::Create()
    $items = New-Object 'Collections.Generic.SortedSet[string]' -ArgumentList ([StringComparer]::Ordinal)
    if ($null -ne $Notices.ThirdParty) {
        $folder = $Notices.ThirdParty.Folder
        [void]$items.Add($folder + '\')
        foreach ($item in (Get-Listing (Join-Path $script:Repo $folder))) { [void]$items.Add($folder + '\' + $item) }
    }
    try {
        foreach ($notice in @($Notices.Files)) {
            $relative = $notice.Replace('/', '\')
            [void]$items.Add($relative + ' ' + [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes((Join-Path $script:Repo $relative)))).Replace('-', ''))
            $cut = $relative.LastIndexOf([char]'\')
            while ($cut -gt 0) {
                [void]$items.Add($relative.Substring(0, $cut) + '\')
                $cut = $relative.LastIndexOf([char]'\', $cut - 1)
            }
        }
    } finally { $sha.Dispose() }
    return ,([string[]]@($items))
}

function Read-DebuggerDrivers([string]$Root) {
    # The debugger drivers each app folder script copies into the folder of a debugger pack
    # template (ops\build-app.ps1 $debuggerDrivers, ops\build-app.cmd _hbs_debuggers): Ps1 and Cmd,
    # each a list of { Package; Bin; Template } in the script's order ($null for a script whose
    # list is not read), and Problems.
    $problems = New-Object 'Collections.Generic.List[string]'
    $result = [pscustomobject]@{ Ps1 = $null; Cmd = $null; Problems = $problems }
    $text = [IO.File]::ReadAllText((Join-Path $Root 'ops\build-app.ps1'))
    $blocks = [regex]::Matches($text, '(?ms)^\$debuggerDrivers = @\(\r?\n(?<body>.*?)^\)')
    if ($blocks.Count -ne 1) { $problems.Add("ops/build-app.ps1 lists its debugger drivers (`$debuggerDrivers = @( ... )) $($blocks.Count) time(s), not once") }
    else {
        $entry = New-Object Text.RegularExpressions.Regex("^\s*\[pscustomobject\]@\{\s*Package\s*=\s*'(?<p>[^']+)'\s*;\s*Bin\s*=\s*'(?<b>[^']+)'\s*;\s*Template\s*=\s*'(?<t>[^']+)'\s*\}\s*$")
        $drivers = @()
        foreach ($line in ($blocks[0].Groups['body'].Value -split '\r?\n')) {
            if ($line.Trim().Length -eq 0 -or $line.Trim().StartsWith('#', [StringComparison]::Ordinal)) { continue }
            $m = $entry.Match($line)
            if ($m.Success) { $drivers += [pscustomobject]@{ Package = $m.Groups['p'].Value; Bin = $m.Groups['b'].Value; Template = $m.Groups['t'].Value } }
            else { $problems.Add("ops/build-app.ps1 has a line in its list of debugger drivers that is not read: $($line.Trim())") }
        }
        $result.Ps1 = $drivers
    }
    $text = [IO.File]::ReadAllText((Join-Path $Root 'ops\build-app.cmd'))
    $found = [regex]::Matches($text, '(?m)^set "_hbs_debuggers=(?<v>[^"\r\n]*)"\r?$')
    if ($found.Count -ne 1) { $problems.Add("ops/build-app.cmd sets _hbs_debuggers $($found.Count) time(s), not once") }
    else {
        $drivers = @()
        foreach ($triple in @($found[0].Groups['v'].Value.Split([char[]]@(' ', "`t"), [StringSplitOptions]::RemoveEmptyEntries))) {
            $parts = $triple.Split(':')
            if ($parts.Count -ne 3 -or @($parts | Where-Object { $_.Length -eq 0 }).Count -gt 0) { $problems.Add("ops/build-app.cmd names the debugger driver '$triple', not <package>:<bin>:<template>"); continue }
            $drivers += [pscustomobject]@{ Package = $parts[0]; Bin = $parts[1]; Template = $parts[2] }
        }
        $result.Cmd = $drivers
    }
    return $result
}

function Get-TemplateProblems($Drivers, $Layout, [string]$Root, [string[]]$Files) {
    # How the debugger drivers $Drivers (Read-DebuggerDrivers) differ from the workspace and the
    # templates of the tree $Root (its files $Files, repository paths): each bin target belongs to
    # its package (cargo metadata, $Layout.Bins); each template is a folder of templates\ whose
    # pack.toml lists <bin>.exe in files and runs it (run = { program = "<bin>.exe" }); and every
    # template whose pack.toml runs an executable that a bin target of the workspace builds is one
    # of $Drivers, with that bin. No bin or template twice.
    $problems = @()
    $bins = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    $templates = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($driver in @($Drivers)) {
        if (-not $bins.Add($driver.Bin)) { $problems += "the debugger driver $($driver.Bin) is listed twice" }
        if (-not $templates.Add($driver.Template)) { $problems += "the template $($driver.Template) is named for two debugger drivers" }
        $owner = $null
        if (-not $Layout.Bins.TryGetValue([string]$driver.Bin, [ref]$owner)) { $problems += "no bin target of the workspace builds $($driver.Bin).exe" }
        elseif (-not [string]::Equals($owner, [string]$driver.Package, [StringComparison]::Ordinal)) { $problems += "the bin target $($driver.Bin) belongs to $owner, not $($driver.Package)" }
        $manifest = "templates/$($driver.Template)/pack.toml"
        if ([Array]::IndexOf([string[]]$Files, $manifest) -lt 0) { $problems += "the tree has no $manifest"; continue }
        $text = [IO.File]::ReadAllText((Join-Path $Root $manifest.Replace('/', '\')))
        $exe = [regex]::Escape("`"$($driver.Bin).exe`"")
        if ($text -cnotmatch "(?m)^files = \[[^\]\r\n]*$exe") { $problems += "$manifest does not list $($driver.Bin).exe in files" }
        if ($text -cnotmatch "(?m)^run = \{ program = $exe \}\r?$") { $problems += "$manifest does not run $($driver.Bin).exe" }
    }
    foreach ($manifest in @($Files | Where-Object { $_ -cmatch '^templates/[^/]+/pack\.toml$' })) {
        $text = [IO.File]::ReadAllText((Join-Path $Root $manifest.Replace('/', '\')))
        foreach ($run in [regex]::Matches($text, '(?m)^run = \{ program = "(?<p>[^"]+)\.exe" \}\r?$')) {
            $template = $manifest.Split('/')[1]
            if ($Layout.Bins.ContainsKey($run.Groups['p'].Value) -and @(@($Drivers) | Where-Object { $_.Template -ceq $template -and $_.Bin -ceq $run.Groups['p'].Value }).Count -eq 0) {
                $problems += "$manifest runs $($run.Groups['p'].Value).exe, a bin target of the workspace, and no debugger driver of the scripts puts it there"
            }
        }
    }
    return $problems
}

# The text of DEV-BUILD.txt in the app folder of a dev build (both scripts write these bytes).
$script:DevMarkerText = "dev build: this app folder was laid out from the dev profile of cargo, target\debug\`r`nfor checks on this PC only, not for distribution`r`nops\package-app.ps1 and ops\package-app.cmd pack a release build`r`n"

function Get-AppProblems([string]$App, $Layout, [string]$Output, $Notices, $Drivers, [string]$Marker, $Manual) {
    # How the app folder $App differs from the layout the code finds and the notices of the policy
    # entry ($Notices, Get-AppNotices): names, kinds, the built files of the build's output folder
    # $Output, the copied folders and the notices with their bytes. templates\ is the tree's
    # templates\ with each debugger driver of $Drivers (Read-DebuggerDrivers) in its template's
    # folder, and the product pack place the tree's packs\ with each program of a product pack
    # ($Layout.Programs) at its path in its pack's folder, each the bytes of <Output>\<bin>.exe.
    # $Marker: the text DEV-BUILD.txt holds in a dev build; '' for a release build, whose folder
    # has no such file. $Manual (Test-AppManual): the manual's folder is a copy of the
    # repository's folder it names, with the manual and every picture it shows.
    if (-not (Test-Path -LiteralPath $App -PathType Container)) { return @('there is no target\app\') }
    $problems = @()
    $actual = [string[]]@([IO.Directory]::GetFileSystemEntries($App) | ForEach-Object { [IO.Path]::GetFileName($_) })
    $expected = [string[]]@(@($Layout.Entries | ForEach-Object { $_.Name }) + @($Notices.Folder) + @($Manual.Folder))
    if ($Marker) { $expected += 'DEV-BUILD.txt' }
    foreach ($name in $expected) { if ([Array]::IndexOf($actual, $name) -lt 0) { $problems += "it lacks $name" } }
    foreach ($name in $actual) { if ([Array]::IndexOf($expected, $name) -lt 0) { $problems += "it holds $name, which the code does not find" } }
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        foreach ($entry in $Layout.Entries) {
            $path = Join-Path $App $entry.Name
            if ($entry.Kind -eq 'file') {
                if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { continue }
                $built = Join-Path $Output $entry.Name
                if (-not (Test-Path -LiteralPath $built -PathType Leaf) -or [Convert]::ToBase64String([IO.File]::ReadAllBytes($path)) -cne [Convert]::ToBase64String([IO.File]::ReadAllBytes($built))) {
                    $problems += "$($entry.Name) is not the built $built"
                }
            } elseif (Test-Path -LiteralPath $path -PathType Container) {
                if (-not $entry.From) { continue }
                $got = Get-Listing $path
                $want = Get-Listing (Join-Path $script:Repo $entry.From)
                # The built files the scripts put into the copied folder: Path (below it) and Bin.
                $placed = @()
                if ([string]::Equals($entry.Name, 'templates', [StringComparison]::Ordinal)) {
                    $placed = @(@($Drivers) | ForEach-Object { [pscustomobject]@{ Path = "$($_.Template)\$($_.Bin).exe"; Bin = $_.Bin } })
                } elseif ([string]::Equals($entry.Name, [string]$Layout.Packs, [StringComparison]::Ordinal)) {
                    $placed = @(@($Layout.Programs) | ForEach-Object { [pscustomobject]@{ Path = "$($_.Pack)\$($_.Path.Replace('/', '\'))"; Bin = $_.Bin } })
                }
                if ($placed.Count -gt 0) {
                    foreach ($item in $placed) {
                        $built = Join-Path $Output ($item.Bin + '.exe')
                        if (-not (Test-Path -LiteralPath $built -PathType Leaf)) { $problems += "there is no built $built"; continue }
                        $want = @($want) + @("$($item.Path) " + [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($built))).Replace('-', ''))
                        # The folders above it that the repository's folder does not have.
                        $cut = $item.Path.LastIndexOf([char]'\')
                        while ($cut -gt 0) {
                            $above = $item.Path.Substring(0, $cut) + '\'
                            if (-not (@($want) -ccontains $above)) { $want = @($want) + @($above) }
                            $cut = $item.Path.LastIndexOf([char]'\', $cut - 1)
                        }
                    }
                    $want = [string[]]$want
                    [Array]::Sort($want, [StringComparer]::Ordinal)
                }
                if (-not (Test-SameList $got $want)) {
                    $problems += "$($entry.Name)\ is not a copy of the repository's $($entry.From)\ (with the debugger drivers in their templates' folders and the programs of product packs in their packs' folders) ($($got.Count) entries, $($want.Count) wanted)"
                }
            } else {
                $problems += "$($entry.Name) is not a folder"
            }
        }
    } finally { $sha.Dispose() }
    foreach ($id in $Layout.PackIds) {
        if (-not (Test-Path -LiteralPath (Join-Path $App "$($Layout.Packs)\$id\pack.toml") -PathType Leaf)) { $problems += "it lacks the product pack $($Layout.Packs)\$id\pack.toml" }
    }
    $noticePath = Join-Path $App $Notices.Folder
    if (Test-Path -LiteralPath $noticePath -PathType Container) {
        $got = Get-Listing $noticePath
        $want = Get-NoticeListing $Notices
        if (-not (Test-SameList $got $want)) {
            $problems += "$($Notices.Folder)\ does not hold the notices of the policy entry appFolder.notices at their paths ($($got.Count) entries, $($want.Count) wanted: $(Format-Items $want))"
        }
    } else {
        $problems += "$($Notices.Folder) is not a folder"
    }
    $manualPath = Join-Path $App $Manual.Folder
    if (Test-Path -LiteralPath $manualPath -PathType Container) {
        $got = Get-Listing $manualPath
        $want = Get-Listing (Join-Path $script:Repo $Manual.From.Replace('/', '\'))
        if (-not (Test-SameList $got $want)) { $problems += "$($Manual.Folder)\ is not a copy of the repository's $($Manual.From)/ ($($got.Count) entries, $($want.Count) wanted)" }
        foreach ($file in @(@($Manual.File) + @(@($Manual.Pictures) | ForEach-Object { $_.Substring($Manual.From.Length + 1) }))) {
            if (-not (Test-Path -LiteralPath (Join-Path $manualPath $file.Replace('/', '\')) -PathType Leaf)) { $problems += "it lacks $($Manual.Folder)\$($file.Replace('/', '\'))" }
        }
    } else {
        $problems += "$($Manual.Folder) is not a folder"
    }
    $markerPath = Join-Path $App 'DEV-BUILD.txt'
    if ($Marker -and (Test-Path -LiteralPath $markerPath -PathType Leaf)) {
        $bytes = [IO.File]::ReadAllBytes($markerPath)
        if ([Convert]::ToBase64String($bytes) -cne [Convert]::ToBase64String([Text.Encoding]::ASCII.GetBytes($Marker))) {
            $problems += "DEV-BUILD.txt holds other bytes: '$([Text.Encoding]::ASCII.GetString($bytes))'"
        }
    }
    return $problems
}

function Get-ManualPaths($Manual) {
    # The paths below the app folder (with \) of the manual and of each picture it shows
    # ($Manual, Test-AppManual): what the app folder and the portable ZIP must hold.
    $paths = @("$($Manual.Folder)\$($Manual.File)")
    foreach ($picture in @($Manual.Pictures)) { $paths += "$($Manual.Folder)\$($picture.Substring($Manual.From.Length + 1).Replace('/', '\'))" }
    return ,([string[]]$paths)
}

function Get-ListedLacks([string[]]$Listing, [string[]]$Paths) {
    # The paths of $Paths that the listing $Listing (Get-Listing, Get-ZipListing) holds no file at.
    return ,([string[]]@($Paths | Where-Object { $path = $_; @($Listing | Where-Object { $_.StartsWith("$path ", [StringComparison]::Ordinal) }).Count -ne 1 }))
}

function Get-BuildCallProblems($Calls, $Layout, $Drivers, [string[]]$Head = @('build', '-j', [string]$HbsCargoJobs, '--release', '--locked')) {
    # How the one cargo start differs from a build of the bin targets that make the layout's
    # executables and programs of product packs and the debugger drivers $Drivers, each with its
    # package, after the arguments
    # $Head (a release build with -j 4 in the multi-worktree arrangement by default; a dev build
    # without --release; as given elsewhere).
    $Calls = @($Calls)
    if ($Calls.Count -ne 1) { return @("cargo started $($Calls.Count) time(s), not once") }
    $arguments = [string[]]@($Calls[0].Arguments)
    $problems = @()
    $head = $Head
    if ($arguments.Count -lt $head.Count -or -not (Test-SameList ([string[]]$arguments[0..($head.Count - 1)]) $head)) { $problems += "cargo got $(Format-Items $arguments)" }
    $packages = @(); $bins = @(); $other = @()
    for ($k = $head.Count; $k -lt $arguments.Count; $k++) {
        if ($arguments[$k] -ceq '-p' -and $k + 1 -lt $arguments.Count) { $packages += $arguments[$k + 1]; $k++ }
        elseif ($arguments[$k] -ceq '--bin' -and $k + 1 -lt $arguments.Count) { $bins += $arguments[$k + 1]; $k++ }
        else { $other += $arguments[$k] }
    }
    $wantBins = @(); $wantPackages = @()
    foreach ($entry in @($Layout.Entries | Where-Object { $_.Kind -eq 'file' })) {
        $bin = $entry.Name.Substring(0, $entry.Name.Length - 4)
        if (-not $entry.Name.EndsWith('.exe', [StringComparison]::Ordinal) -or -not $Layout.Bins.ContainsKey($bin)) { $problems += "no bin target of the workspace builds $($entry.Name)"; continue }
        $wantBins += $bin
        $wantPackages += $Layout.Bins[$bin]
    }
    foreach ($driver in @($Drivers)) { $wantBins += $driver.Bin; $wantPackages += $driver.Package }
    foreach ($program in @($Layout.Programs)) { $wantBins += $program.Bin; $wantPackages += $program.Package }
    if (-not (Test-SameList (Get-OrdinalSet $bins) (Get-OrdinalSet $wantBins)) -or $bins.Count -ne (Get-OrdinalSet $bins).Count) { $problems += "cargo built the bins $(Format-Items $bins), not $(Format-Items (Get-OrdinalSet $wantBins))" }
    if (-not (Test-SameList (Get-OrdinalSet $packages) (Get-OrdinalSet $wantPackages))) { $problems += "cargo built the packages $(Format-Items $packages), not $(Format-Items (Get-OrdinalSet $wantPackages))" }
    if ($other.Count -gt 0) { $problems += "cargo got other arguments too: $(Format-Items $other)" }
    return $problems
}

function Invoke-OpsScript([string]$Name, [string]$Shell, $Fixture, [string[]]$Arguments, [hashtable]$Environment, [string]$LogName) {
    # One run of ops\<Name>.<Shell> of the fixture, from a folder below the tree's root: its exit
    # code, its output, its last [<Name>] line and (cmd) the calling session's folder after it.
    $cwd = Join-Path $Fixture.Repo 'sub dir'
    [void][IO.Directory]::CreateDirectory($cwd)
    $after = $cwd
    if ($Shell -eq 'ps1') {
        $run = Invoke-PsFile (Join-Path $Fixture.Repo "ops\$Name.ps1") $Arguments $cwd $Environment $LogName
        $code = $run.Code
    } else {
        $line = '"' + (Join-Path $Fixture.Repo "ops\$Name.cmd") + '"'
        foreach ($argument in $Arguments) { $line += ' ' + $argument }
        $run = Invoke-CmdLine ($line + ' & echo [exit=!errorlevel!] [cwd=!CD!]') $cwd $Environment $LogName -Delayed
        $tail = [regex]::Match($run.Text, '(?m)^\[exit=(\d+)\] \[cwd=(.*?)\] *$')
        $code = -1; $after = ''
        if ($tail.Success) { $code = [int]$tail.Groups[1].Value; $after = $tail.Groups[2].Value }
    }
    $lines = @($run.Text -split "`n" | Where-Object { $_.StartsWith("[$Name] ", [StringComparison]::Ordinal) })
    $last = ''
    if ($lines.Count -gt 0) { $last = $lines[$lines.Count - 1].TrimEnd() }
    return [pscustomobject]@{ Code = $code; Text = $run.Text; Last = $last; Cwd = $after }
}

function Invoke-BuildApp([string]$Shell, $Fixture, [string[]]$Arguments, [hashtable]$Environment, [string]$LogName) {
    return (Invoke-OpsScript 'build-app' $Shell $Fixture $Arguments $Environment $LogName)
}

function Test-DebuggerLinks($Layout, $Notices, $Drivers) {
    # The debugger drivers the app folder carries link no external package that the roots of
    # the layout do not link: so the license texts of notices\third-party\ (which the gate checks
    # for those roots) cover them too. cargo tree, offline, as the third-party check reads it.
    $cargo = Get-RepositoryThirdParty $Layout $Notices
    $packages = [string[]](Get-OrdinalSet ([string[]]@(@($Drivers) | ForEach-Object { $_.Package })))
    Push-Location -LiteralPath $script:Repo
    try {
        $lines = @(Invoke-HbsCargo -Arguments (Get-ThirdPartyCommand $packages) -LockDir (Get-HbsTokenDir $script:Repo) -Worktree $script:Repo -Capture)
    } finally { Pop-Location }
    $problems = New-Object 'Collections.Generic.List[string]'
    $covered = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($package in @(Read-LinkedPackages $cargo.Lines $cargo.Packages $cargo.Ids $problems)) { [void]$covered.Add("$($package.name) $($package.version) $($package.source)") }
    $linked = @(Read-LinkedPackages $lines $cargo.Packages $cargo.Ids $problems)
    $outside = @($linked | Where-Object { -not $covered.Contains("$($_.name) $($_.version) $($_.source)") } | ForEach-Object { "$($_.name) $($_.version)" })
    Record 'build-app-debugger-drivers-link-only-what-the-notices-cover' ($problems.Count -eq 0 -and $linked.Count -gt 0 -and $covered.Count -gt 0 -and $outside.Count -eq 0) "packages $(Format-Items $packages): $($linked.Count) linked, $($covered.Count) covered; not covered: $(Format-Items $outside); $($problems -join ' | ')"
}

function Test-BuildApp($Fixture) {
    $inputs = Get-RepositoryPackages
    $check = Test-AppFolder $script:Repo $inputs.Packages $inputs.Files 'ops/build-app.ps1' 'ops/build-app.cmd' $inputs.Notices $inputs.Manual
    $layout = $check.Layout
    $notices = $check.Notices
    $shown = @($layout.Entries | ForEach-Object { if ($_.Kind -eq 'folder') { $_.Name + '\' } else { $_.Name } })
    Record 'build-app-layout-read-from-the-code' ($check.Problems.Count -eq 0) ("layout $(Format-Items $shown), product packs $(Format-Items $layout.PackIds), executable names swept $($layout.Swept.Count), notices in $($notices.Folder)\ $(Format-Items $notices.Files), third-party files read $(@($notices.Assets).Count); " + ($check.Problems -join ' | '))
    if ($check.Problems.Count -gt 0) { return }
    $Fixture.Layout = $layout
    $Fixture.Notices = $notices
    $Fixture.Manual = $check.Manual
    Test-AppFolderCases $inputs (@(Get-NoticeInputs $inputs $notices) + @(Get-ManualInputs $inputs $check.Manual))
    Test-ThirdPartyCases $inputs $layout $notices

    # The debugger drivers: both scripts name the same ones, each a bin of its package that the
    # pack.toml of its template lists and runs, and every template that runs a workspace bin is
    # among them (ONB-2, IMP-003).
    $read = Read-DebuggerDrivers $script:Repo
    $drivers = $read.Ps1
    $named = @($read.Problems)
    if ($null -ne $read.Ps1 -and $null -ne $read.Cmd) {
        $ps1Names = [string[]]@($read.Ps1 | ForEach-Object { "$($_.Package):$($_.Bin):$($_.Template)" })
        $cmdNames = [string[]]@($read.Cmd | ForEach-Object { "$($_.Package):$($_.Bin):$($_.Template)" })
        if (-not (Test-SameList $ps1Names $cmdNames)) { $named += "ops/build-app.ps1 names $(Format-Items $ps1Names), ops/build-app.cmd $(Format-Items $cmdNames)" }
        $named += @(Get-TemplateProblems $drivers $layout $script:Repo $inputs.Files)
    }
    Record 'build-app-debugger-drivers-named-alike-and-run-by-their-templates' ($named.Count -eq 0 -and @($drivers).Count -gt 0) "drivers $(Format-Items @(@($drivers) | ForEach-Object { "$($_.Bin) in templates\$($_.Template)\" })); $($named -join ' | ')"
    # The same check on a template that runs another bin, and on one that lists none.
    $other = @(@($drivers) | ForEach-Object { [pscustomobject]@{ Package = $_.Package; Bin = $_.Bin; Template = $_.Template } })
    if ($other.Count -gt 0) { $other[0].Template = 'ascii_relay' }
    Assert-AppProblems 'build-app-debugger-driver-in-a-template-that-does-not-run-it' ([pscustomobject]@{ Problems = @(Get-TemplateProblems $other $layout $script:Repo $inputs.Files) }) @(
        'templates/ascii_relay/pack\.toml does not list hbs-driver-[a-z0-9]+\.exe in files', 'templates/[a-z0-9_]+/pack\.toml runs hbs-driver-[a-z0-9]+\.exe, a bin target of the workspace, and no debugger driver of the scripts puts it there')
    if ($named.Count -gt 0) { return }
    $Fixture.Drivers = $drivers
    Test-DebuggerLinks $layout $notices $drivers

    # The programs of product packs: the code names them, each script builds each with its
    # package and puts it into its pack's folder (the gate's check above), and their packages are
    # roots of the third-party list, so notices\third-party\ holds the license texts of what they
    # link.
    $programs = @($layout.Programs)
    $roots = [string[]]@(Get-ThirdPartyRoots $layout)
    $rootless = @($programs | Where-Object { [Array]::IndexOf($roots, [string]$_.Package) -lt 0 })
    Record 'build-app-pack-programs-read-from-the-code-and-among-the-roots' ($programs.Count -gt 0 -and $rootless.Count -eq 0 -and
        @($check.Scripts.Ps1.Programs).Count -eq $programs.Count -and @($check.Scripts.Cmd.Programs).Count -eq $programs.Count) (
        "programs $(Format-Items @($programs | ForEach-Object { "$($_.Pack)/$($_.Path) of $($_.Package)" })); roots $(Format-Items $roots)")

    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $release = Join-Path $repo 'target\release'
    $debug = Join-Path $repo 'target\debug'
    $app = Join-Path $repo 'target\app'
    foreach ($name in @($layout.Bins.Keys)) {
        Write-Text (Join-Path $release "$name.exe") "stand-in for $name.exe`n"
        Write-Text (Join-Path $debug "$name.exe") "dev stand-in for $name.exe`n"
    }
    # The notices the scripts copy, from the repository into the fixture tree, and the folder of
    # the license texts of the linked packages.
    foreach ($notice in @($notices.Files)) {
        $target = Join-Path $repo $notice.Replace('/', '\')
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy((Join-Path $script:Repo $notice.Replace('/', '\')), $target, $true)
    }
    $thirdParty = $notices.ThirdParty.Folder
    Copy-Tree (Join-Path $script:Repo $thirdParty) (Join-Path $repo $thirdParty)
    # The manual's folder (policy appFolder.manual), which the scripts copy whole.
    $manualFrom = $check.Manual.From.Replace('/', '\')
    Copy-Tree (Join-Path $script:Repo $manualFrom) (Join-Path $repo $manualFrom)
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    $rustcOk = "when -vV`nout rustc 1.98.1 (48a229cea 2026-09-01)`nout host: x86_64-pc-windows-msvc`nout release: 1.98.1`n"
    Set-Reply $bin 'rustup' "when toolchain list`nout $($script:Pinned)`nwhen show active-toolchain`nout $($script:Pinned) (overridden by '$repo\rust-toolchain.toml')`n"
    Set-Reply $bin 'rustc' $rustcOk
    Set-Reply $bin 'cargo' "when *`nexit 0`n"
    $outside = Join-Path $Fixture.Base 'outside the app'
    $kept = Join-Path $outside 'keep.txt'
    $okLine = '[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe'
    $devLine = '[build-app] OK: target\app\ is laid out from a dev build (not for distribution); start target\app\hbstudio.exe'

    $listings = @{}
    foreach ($shell in @('ps1', 'cmd')) {
        # A left-over app folder: a file, a folder that is no pack, and a junction to a folder outside
        # it. The run removes them and nothing outside target\app\.
        Write-Text (Join-Path $app 'left-over.txt') "x`n"
        Write-Text (Join-Path $app "packs\gone\pack.toml") "x`n"
        Write-Text $kept "keep`n"
        [void](New-Item -ItemType Junction -Path (Join-Path $app 'link') -Target $outside)
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell.log"
        $problems = @(Get-AppProblems $app $layout $release $notices $drivers '' $Fixture.Manual) + @(Get-BuildCallProblems @(Get-Calls $bin 'cargo') $layout $drivers)
        Record "build-app-$shell-lays-out-what-the-code-finds" ($run.Code -eq 0 -and $run.Last -ceq $okLine -and $problems.Count -eq 0) "exit $($run.Code); $($problems -join '; '); $($run.Text)"
        Record "build-app-$shell-removes-only-inside-the-app-folder" ((Test-Path -LiteralPath $kept -PathType Leaf) -and -not (Test-Path -LiteralPath (Join-Path $app 'link'))) "kept outside: $(Test-Path -LiteralPath $kept); link left: $(Test-Path -LiteralPath (Join-Path $app 'link'))"
        $listings[$shell] = Get-Listing $app
        if ($shell -eq 'cmd') { Record 'build-app-cmd-keeps-the-callers-folder' ([string]::Equals($run.Cwd, (Join-Path $repo 'sub dir'), [StringComparison]::OrdinalIgnoreCase)) "folder after the call: $($run.Cwd)" }
    }
    $same = Test-SameList $listings['ps1'] $listings['cmd']
    Record 'build-app-both-shells-lay-out-the-same-files' ($same -and $listings['ps1'].Count -gt 0) "ps1: $($listings['ps1'].Count) entries, cmd: $($listings['cmd'].Count) entries"
    # The manual the app opens (Help: Manual) and the pictures it shows are there in both.
    $manualPaths = Get-ManualPaths $Fixture.Manual
    $lackPs1 = Get-ListedLacks $listings['ps1'] $manualPaths
    $lackCmd = Get-ListedLacks $listings['cmd'] $manualPaths
    $lacks = @($lackPs1 | ForEach-Object { "ps1: $_" }) + @($lackCmd | ForEach-Object { "cmd: $_" })
    Record 'build-app-both-shells-lay-out-the-manual-and-its-pictures' ($manualPaths.Count -gt 1 -and $lacks.Count -eq 0) "wanted $(Format-Items $manualPaths); lacking $(Format-Items $lacks)"

    # The dev build (IMP-013): cargo's dev profile, the executables of target\debug\, the same
    # layout and DEV-BUILD.txt; a release build after it leaves no DEV-BUILD.txt.
    $devListings = @{}
    foreach ($shell in @('ps1', 'cmd')) {
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell $Fixture @('dev') $fakeProfile "build-app-$shell-dev.log"
        $problems = @(Get-AppProblems $app $layout $debug $notices $drivers $script:DevMarkerText $Fixture.Manual) + @(Get-BuildCallProblems @(Get-Calls $bin 'cargo') $layout $drivers @('build', '-j', [string]$HbsCargoJobs, '--locked'))
        Record "build-app-$shell-dev-lays-out-a-dev-build-that-says-so" ($run.Code -eq 0 -and $run.Last -ceq $devLine -and $problems.Count -eq 0) "exit $($run.Code); $($problems -join '; '); $($run.Text)"
        $devListings[$shell] = Get-Listing $app
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-after-dev.log"
        $problems = @(Get-AppProblems $app $layout $release $notices $drivers '' $Fixture.Manual)
        Record "build-app-$shell-release-after-dev-holds-no-dev-marker" ($run.Code -eq 0 -and $run.Last -ceq $okLine -and $problems.Count -eq 0 -and (Test-SameList (Get-Listing $app) $listings[$shell])) "exit $($run.Code); $($problems -join '; ')"
    }
    Record 'build-app-both-shells-lay-out-the-same-dev-files' ((Test-SameList $devListings['ps1'] $devListings['cmd']) -and $devListings['ps1'].Count -gt $listings['ps1'].Count) "ps1: $($devListings['ps1'].Count) entries, cmd: $($devListings['cmd'].Count) entries"

    # The failures leave target\app\ as it was and say why.
    # The last executable of the layout that a bin target builds (so the case runs also while the
    # code names one that none builds, which the cases above report).
    $missing = @($layout.Entries | Where-Object { $_.Kind -eq 'file' -and (Test-Path -LiteralPath (Join-Path $release $_.Name) -PathType Leaf) })[-1].Name
    $lastDriver = @($drivers)[-1]
    $lastProgram = @($programs)[-1]
    $refusal = "takes no argument (a release build) or the one argument dev (a dev build)."
    foreach ($shell in @('ps1', 'cmd')) {
        $before = Get-Listing $app
        Set-Reply $bin 'cargo' "when *`nexit 7`n"
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-build-fails.log"
        Record "build-app-$shell-build-failure-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: the build failed (tools\cargo.$shell exit 7); target\app\ was not changed." -and
            @(Get-Calls $bin 'cargo').Count -eq 1 -and (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"
        Set-Reply $bin 'cargo' "when *`nexit 0`n"

        $aside = Join-Path $Fixture.Base "$missing.aside"
        [IO.File]::Move((Join-Path $release $missing), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-not-built.log" } finally { [IO.File]::Move($aside, (Join-Path $release $missing)) }
        Record "build-app-$shell-missing-executable-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: the build left no target\release\$missing; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # A debugger driver the dev build did not leave, and a template the tree lacks.
        $driverExe = "$($lastDriver.Bin).exe"
        $aside = Join-Path $Fixture.Base "$driverExe.aside"
        [IO.File]::Move((Join-Path $debug $driverExe), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @('dev') $fakeProfile "build-app-$shell-no-debugger-driver.log" } finally { [IO.File]::Move($aside, (Join-Path $debug $driverExe)) }
        Record "build-app-$shell-missing-debugger-driver-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: the build left no target\debug\$driverExe; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"
        $template = "templates\$($lastDriver.Template)\pack.toml"
        $aside = Join-Path $Fixture.Base 'template.aside'
        [IO.File]::Move((Join-Path $repo $template), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-no-template.log" } finally { [IO.File]::Move($aside, (Join-Path $repo $template)) }
        Record "build-app-$shell-missing-debugger-template-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: this tree has no file $template; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # A program of a product pack the dev build did not leave, and its pack's manifest the
        # tree lacks.
        $programExe = "$($lastProgram.Bin).exe"
        $aside = Join-Path $Fixture.Base "$programExe.aside"
        [IO.File]::Move((Join-Path $debug $programExe), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @('dev') $fakeProfile "build-app-$shell-no-pack-program.log" } finally { [IO.File]::Move($aside, (Join-Path $debug $programExe)) }
        Record "build-app-$shell-missing-pack-program-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: the build left no target\debug\$programExe; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"
        $manifest = "$($layout.Packs)\$($lastProgram.Pack)\pack.toml"
        $aside = Join-Path $Fixture.Base 'pack.aside'
        [IO.File]::Move((Join-Path $repo $manifest), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-no-program-pack.log" } finally { [IO.File]::Move($aside, (Join-Path $repo $manifest)) }
        Record "build-app-$shell-missing-program-pack-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: this tree has no file $manifest; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # A notice the tree lacks: the run says which and leaves target\app\ as it was.
        $lacking = @($notices.Files)[-1].Replace('/', '\')
        $aside = Join-Path $Fixture.Base 'notice.aside'
        [IO.File]::Move((Join-Path $repo $lacking), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-no-notice.log" } finally { [IO.File]::Move($aside, (Join-Path $repo $lacking)) }
        Record "build-app-$shell-missing-notice-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: this tree has no file $lacking; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # The folder of the license texts of the linked packages, which the tree lacks: the same.
        $aside = Join-Path $Fixture.Base 'third-party.aside'
        [IO.Directory]::Move((Join-Path $repo $thirdParty), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-no-third-party.log" } finally { [IO.Directory]::Move($aside, (Join-Path $repo $thirdParty)) }
        Record "build-app-$shell-missing-third-party-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: this tree has no folder $thirdParty\; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # The manual the tree lacks: the same, naming the file.
        $lacking = "$manualFrom\$($check.Manual.File)"
        $aside = Join-Path $Fixture.Base 'manual.aside'
        [IO.File]::Move((Join-Path $repo $lacking), $aside)
        try { $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-no-manual.log" } finally { [IO.File]::Move($aside, (Join-Path $repo $lacking)) }
        Record "build-app-$shell-missing-manual-leaves-the-folder" ($run.Code -eq 1 -and $run.Last -ceq "[build-app] FAILED: this tree has no file $lacking; target\app\ was not changed." -and
            (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        Set-Reply $bin 'rustc' "when -vV`nout rustc 1.98.1 (48a229cea 2026-09-01)`nout host: x86_64-pc-windows-gnu`nout release: 1.98.1`n"
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell $Fixture @() $fakeProfile "build-app-$shell-refused.log"
        Set-Reply $bin 'rustc' $rustcOk
        Record "build-app-$shell-shell-check-refusal-builds-nothing" ($run.Code -eq 1 -and $run.Last.StartsWith('[build-app] REFUSED: ', [StringComparison]::Ordinal) -and $run.Last.EndsWith('; nothing was built.', [StringComparison]::Ordinal) -and
            $run.Text -match 'Wrong toolchain \(release: 1\.98\.1 / host: x86_64-pc-windows-gnu\)' -and @(Get-Calls $bin 'cargo').Count -eq 0 -and (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"

        # Another argument than dev is refused before anything runs: a word, an empty argument (""),
        # dev in other letters, and anything after dev, an empty one too (review FN-F19: cmd.exe's
        # %~1 drops the quotes of "", so the .cmd once took it for none and built).
        foreach ($case in @(
                [pscustomobject]@{ Name = "build-app-$shell-takes-no-argument"; Arguments = @('now') }
                [pscustomobject]@{ Name = "build-app-$shell-takes-no-empty-argument"; Arguments = @('""') }
                [pscustomobject]@{ Name = "build-app-$shell-takes-dev-in-lower-case-only"; Arguments = @('DEV') }
                [pscustomobject]@{ Name = "build-app-$shell-takes-nothing-after-dev"; Arguments = @('dev', 'dev') }
                [pscustomobject]@{ Name = "build-app-$shell-takes-no-empty-argument-after-dev"; Arguments = @('dev', '""') })) {
            Clear-Calls $bin
            $run = Invoke-BuildApp $shell $Fixture $case.Arguments $fakeProfile "$($case.Name).log"
            Record $case.Name ($run.Code -eq 2 -and $run.Last -ceq "[build-app] REFUSED: ops\build-app.$shell $refusal" -and
                @(Get-Calls $bin 'cargo').Count -eq 0 -and @(Get-Calls $bin 'rustc').Count -eq 0 -and (Test-SameList (Get-Listing $app) $before)) "exit $($run.Code): $($run.Text)"
        }
    }
    Test-PackageApp $Fixture $layout $notices $drivers
}

function Get-ZipListing([string]$Zip) {
    # The files of the ZIP $Zip as Get-Listing gives a folder's files (the path with \ and the
    # SHA-256), in ordinal order (Files), and the names of all its entries as written (Names).
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $sha = [Security.Cryptography.SHA256]::Create()
    $files = New-Object 'Collections.Generic.List[string]'
    $names = New-Object 'Collections.Generic.List[string]'
    $archive = [IO.Compression.ZipFile]::OpenRead($Zip)
    try {
        foreach ($entry in $archive.Entries) {
            $names.Add($entry.FullName)
            if ($entry.FullName.EndsWith('/', [StringComparison]::Ordinal)) { continue }
            $stream = $entry.Open()
            try { $hash = [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '') } finally { $stream.Dispose() }
            $files.Add($entry.FullName.Replace('/', '\') + ' ' + $hash)
        }
    } finally {
        $archive.Dispose()
        $sha.Dispose()
    }
    $array = $files.ToArray()
    [Array]::Sort($array, [StringComparer]::Ordinal)
    return [pscustomobject]@{ Files = [string[]]$array; Names = [string[]]$names.ToArray() }
}

function Get-FileListing([string]$Dir) {
    # The files of Get-Listing $Dir (no folder lines).
    $all = Get-Listing $Dir
    return ,([string[]]@($all | Where-Object { -not $_.EndsWith('\', [StringComparison]::Ordinal) }))
}

function New-PeImage([string[]]$Imports, [string[]]$Delayed, [bool]$Pe32, [int]$DelayAttributes) {
    # The bytes of a PE image made by hand, never started: a DOS header (MZ, the PE header at
    # 0x40), a COFF header (x64 or i386, one section), the optional header of PE32+ or, with $Pe32,
    # PE32 (16 data directories), and one section .rdata at RVA 0x1000, file offset 0x200, that
    # holds the import table (data directory 1) naming $Imports and the delay-load import table
    # (data directory 13) naming $Delayed, each ended by a zero descriptor, then the names. The
    # delay-load descriptors take the attributes $DelayAttributes; without bit 0 their name is a
    # virtual address (image base + RVA), as old PE32 linkers wrote it.
    $image = New-Object byte[] 0x400
    $put = { param([int]$At, [long]$Value, [int]$Size) [Array]::Copy([BitConverter]::GetBytes($Value), 0, $image, $At, $Size) }
    $image[0] = 0x4D; $image[1] = 0x5A
    & $put 0x3C 0x40 4
    & $put 0x40 0x00004550 4
    $optional = 0x58
    if ($Pe32) { $machine = 0x14C; $optionalSize = 224; $imageBase = 0x400000 } else { $machine = 0x8664; $optionalSize = 240; $imageBase = 0x140000000 }
    & $put 0x44 $machine 2
    & $put 0x46 1 2
    & $put 0x54 $optionalSize 2
    & $put 0x56 0x22 2
    if ($Pe32) {
        & $put $optional 0x10B 2
        & $put ($optional + 28) $imageBase 4
        & $put ($optional + 92) 16 4
        $directories = $optional + 96
    } else {
        & $put $optional 0x20B 2
        & $put ($optional + 24) $imageBase 8
        & $put ($optional + 108) 16 4
        $directories = $optional + 112
    }
    & $put ($optional + 32) 0x1000 4
    & $put ($optional + 36) 0x200 4
    $section = $optional + $optionalSize
    [Array]::Copy([Text.Encoding]::ASCII.GetBytes('.rdata'), 0, $image, $section, 6)
    & $put ($section + 8) 0x200 4
    & $put ($section + 12) 0x1000 4
    & $put ($section + 16) 0x200 4
    & $put ($section + 20) 0x200 4
    # The section: the import descriptors, the delay-load descriptors, then the names.
    $importRva = 0x1000
    $delayRva = $importRva + 20 * ($Imports.Count + 1)
    $nameRva = $delayRva + 32 * ($Delayed.Count + 1)
    $file = { param([int]$Rva) $Rva - 0x1000 + 0x200 }
    for ($i = 0; $i -lt $Imports.Count; $i++) {
        & $put ((& $file $importRva) + 20 * $i + 12) $nameRva 4
        [Array]::Copy([Text.Encoding]::ASCII.GetBytes($Imports[$i]), 0, $image, (& $file $nameRva), $Imports[$i].Length)
        $nameRva += $Imports[$i].Length + 1
    }
    for ($i = 0; $i -lt $Delayed.Count; $i++) {
        $at = (& $file $delayRva) + 32 * $i
        & $put $at $DelayAttributes 4
        $address = [long]$nameRva
        if (($DelayAttributes -band 1) -eq 0) { $address += $imageBase }
        & $put ($at + 4) $address 4
        [Array]::Copy([Text.Encoding]::ASCII.GetBytes($Delayed[$i]), 0, $image, (& $file $nameRva), $Delayed[$i].Length)
        $nameRva += $Delayed[$i].Length + 1
    }
    if ($Imports.Count -gt 0) {
        & $put ($directories + 8) $importRva 4
        & $put ($directories + 12) (20 * ($Imports.Count + 1)) 4
    }
    if ($Delayed.Count -gt 0) {
        & $put ($directories + 13 * 8) $delayRva 4
        & $put ($directories + 13 * 8 + 4) (32 * ($Delayed.Count + 1)) 4
    }
    return ,$image
}

function Test-RuntimeImports {
    # The C runtime check of ops\package-app.ps1 (REV-CRT) on hand-made images: Get-PeImports reads
    # the import table and the delay-load import table of PE32+ and PE32 (relative and virtual
    # addresses), in file order, and refuses what is not such an image; Test-RuntimeDll takes the
    # DLLs of the VC++ runtime and the UCRT in any case and no other DLL of Windows.
    $dir = Join-Path $script:Root 'runtime-imports'
    [void][IO.Directory]::CreateDirectory($dir)
    $cases = @(
        [pscustomobject]@{ Name = 'pe32plus'; Imports = [string[]]@('KERNEL32.dll', 'VCRUNTIME140.dll'); Delayed = [string[]]@('api-ms-win-crt-heap-l1-1-0.dll'); Pe32 = $false; Attributes = 1 }
        [pscustomobject]@{ Name = 'pe32-virtual'; Imports = [string[]]@('KERNEL32.dll'); Delayed = [string[]]@('ucrtbase.dll', 'USER32.dll'); Pe32 = $true; Attributes = 0 }
        [pscustomobject]@{ Name = 'none'; Imports = [string[]]@(); Delayed = [string[]]@(); Pe32 = $false; Attributes = 1 }
    )
    foreach ($case in $cases) {
        $path = Join-Path $dir "$($case.Name).exe"
        [IO.File]::WriteAllBytes($path, (New-PeImage $case.Imports $case.Delayed $case.Pe32 $case.Attributes))
        $want = [string[]]@(@($case.Imports) + @($case.Delayed))
        $got = [string[]](Get-PeImports $path)
        Record "runtime-imports-read-$($case.Name)" ($got.Count -eq $want.Count -and (($got -join '|') -ceq ($want -join '|'))) "read $(Format-Items $got), wanted $(Format-Items $want)"
    }
    # Not such an image: a text, a file cut before its section, a header without the PE signature,
    # an import table outside the section.
    $whole = New-PeImage ([string[]]@('VCRUNTIME140.dll')) ([string[]]@()) $false 1
    $cut = New-Object byte[] 0x200
    [Array]::Copy($whole, $cut, 0x200)
    $unsigned = [byte[]]$whole.Clone()
    $unsigned[0x40] = 0x58
    # The import table's RVA (data directory 1 of PE32+ at 0x58 + 112 + 8) past the one section.
    $outside = [byte[]]$whole.Clone()
    [Array]::Copy([BitConverter]::GetBytes([int]0x5000), 0, $outside, 0x58 + 112 + 8, 4)
    foreach ($bad in @(
            [pscustomobject]@{ Name = 'text'; Bytes = [Text.Encoding]::ASCII.GetBytes("stand-in for hbs.exe`n"); Reason = 'it has no MZ header' }
            [pscustomobject]@{ Name = 'cut'; Bytes = $cut; Reason = 'it ends before offset 528' }
            [pscustomobject]@{ Name = 'outside'; Bytes = $outside; Reason = 'the address 0x5000 lies in no section' }
            [pscustomobject]@{ Name = 'no-signature'; Bytes = $unsigned; Reason = 'it has no PE signature' })) {
        $path = Join-Path $dir "$($bad.Name).exe"
        [IO.File]::WriteAllBytes($path, [byte[]]$bad.Bytes)
        $message = ''
        try { [void](Get-PeImports $path) } catch { $message = $_.Exception.Message }
        Record "runtime-imports-refuse-$($bad.Name)" ($message.Contains($bad.Reason)) "message: '$message'"
    }
    # The C# stand-in program of the fixtures imports mscoree.dll only.
    $standIn = [string[]](Get-PeImports $script:StandInExe)
    Record 'runtime-imports-read-the-stand-in' (($standIn -join '|') -ceq 'mscoree.dll') "read $(Format-Items $standIn)"
    $runtime = @('VCRUNTIME140.dll', 'vcruntime140_1.dll', 'MSVCP140.dll', 'msvcp140_atomic_wait.dll', 'MSVCR120.dll', 'concrt140.dll', 'vccorlib140.dll',
        'ucrtbase.dll', 'UCRTBASED.DLL', 'api-ms-win-crt-runtime-l1-1-0.dll', 'API-MS-WIN-CRT-HEAP-L1-1-0.DLL')
    $windows = @('KERNEL32.dll', 'msvcrt.dll', 'mscoree.dll', 'api-ms-win-core-synch-l1-2-0.dll', 'bcryptprimitives.dll', 'ntdll.dll', 'USER32.dll', 'd3d11.dll')
    $missed = @($runtime | Where-Object { -not (Test-RuntimeDll $_) })
    $taken = @($windows | Where-Object { Test-RuntimeDll $_ })
    Record 'runtime-dll-names' ($missed.Count -eq 0 -and $taken.Count -eq 0) "runtime DLLs not taken: $(Format-Items $missed); Windows DLLs taken: $(Format-Items $taken)"
}

function Test-PackageApp($Fixture, $Layout, $Notices, $Drivers) {
    # ops\package-app.ps1 and ops\package-app.cmd (IMP-013, decision C of J112) in the cmd.exe
    # fixture after the build-app cases: each builds the release app folder through its build-app
    # (stand-in cargo), names the ZIP by the version of the fixture's Cargo.toml (7.8.9), writes it
    # and its SHA-256, unpacks it into target\dist\check\ and starts hbs.exe help there (the
    # stand-in program records the start). The ZIP holds the files of target\app\ with their
    # bytes, never a dev build's folder. The check reads the imports of each executable of the
    # copy (REV-CRT): every built executable is the C# stand-in program (it imports mscoree.dll
    # only), and a hand-made image that imports a DLL of the VC++ runtime or the UCRT fails it.
    Test-RuntimeImports
    $bin = $Fixture.Bin
    $repo = $Fixture.Repo
    $release = Join-Path $repo 'target\release'
    $app = Join-Path $repo 'target\app'
    $dist = Join-Path $repo 'target\dist'
    $check = Join-Path $dist 'check'
    $manifest = Join-Path $repo 'Cargo.toml'
    $original = [IO.File]::ReadAllText($manifest)
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    # hbs.exe of the build: a program that runs, so that the check can start it; and one that
    # runs and ends with exit 3.
    # The other executables: PE images, as a build leaves them, that import no runtime DLL.
    $hbs = Join-Path $release 'hbs.exe'
    $sim = Join-Path $release 'hbs-sim.exe'
    $texts = @{}
    foreach ($exe in [IO.Directory]::GetFiles($release, '*.exe')) {
        $texts[$exe] = [IO.File]::ReadAllBytes($exe)
        [IO.File]::Copy($script:StandInExe, $exe, $true)
    }
    if (-not $texts.ContainsKey($hbs) -or -not $texts.ContainsKey($sim)) { throw "The fixture's target\release\ lacks hbs.exe or hbs-sim.exe" }
    $gdbDriver = @(@($Drivers) | Where-Object { $_.Bin -ceq 'hbs-driver-gdb' })
    if ($gdbDriver.Count -ne 1) { throw 'The debugger drivers name hbs-driver-gdb not once' }
    $gdb = Join-Path $release 'hbs-driver-gdb.exe'
    $failing = Join-Path $Fixture.Base 'standin\exit3.exe'
    Write-Text (Join-Path $Fixture.Base 'standin\exit3.cs') "// Fixture program of tools/test-gate.ps1: ends with exit 3.`npublic static class ExitThree { public static int Main() { return 3; } }`n"
    $built = Invoke-Native $script:Csc @('/nologo', '/noconfig', "/out:$failing", (Join-Path $Fixture.Base 'standin\exit3.cs')) 'package-app-exit3-build.log'
    if ($built.Code -ne 0) { throw "The exit-3 program did not build: $($built.Text)" }
    Set-Reply $bin 'cargo' "when *`nexit 0`n"
    $zips = @{}
    try {
        foreach ($shell in @('ps1', 'cmd')) {
            $version = '7.8.9'
            $name = "hbstudio-$version.zip"
            $zip = Join-Path $dist $name
            # A dev build's app folder first: packing replaces it with a release build.
            $dev = Invoke-BuildApp $shell $Fixture @('dev') $fakeProfile "package-app-$shell-dev-first.log"
            Clear-Calls $bin
            $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell.log"
            $problems = @()
            if ($dev.Code -ne 0) { $problems += "the dev build before it failed: $($dev.Text)" }
            $appFiles = Get-FileListing $app
            if (Test-Path -LiteralPath $zip -PathType Leaf) {
                $listing = Get-ZipListing $zip
                if (-not (Test-SameList $listing.Files $appFiles)) { $problems += "the ZIP's files are not those of target\app\ ($($listing.Files.Count) and $($appFiles.Count))" }
                if (@($listing.Names | Where-Object { $_.Contains('\') }).Count -gt 0) { $problems += "an entry name holds \: $(Format-Items $listing.Names)" }
                if (@($listing.Files | Where-Object { $_.StartsWith('DEV-BUILD.txt ', [StringComparison]::Ordinal) }).Count -gt 0) { $problems += 'the ZIP holds DEV-BUILD.txt' }
                # The manual the app opens and the pictures it shows (UXR-MAN).
                $manualPaths = Get-ManualPaths $Fixture.Manual
                $lacks = Get-ListedLacks $listing.Files $manualPaths
                if ($manualPaths.Count -lt 2 -or $lacks.Count -gt 0) { $problems += "the ZIP lacks the manual or its pictures: $(Format-Items $lacks) of $(Format-Items $manualPaths)" }
                $want = (Get-Sha256Hex ([IO.File]::ReadAllBytes($zip))) + "  $name"
                $sums = "$zip.sha256"
                if (-not (Test-Path -LiteralPath $sums -PathType Leaf)) { $problems += "there is no $name.sha256" }
                elseif ([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($sums)) -cne $want) { $problems += "$name.sha256 holds '$([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($sums)))', not '$want'" }
                $zips[$shell] = $listing.Files
            } else {
                $problems += "there is no target\dist\$name"
            }
            $problems += @(Get-AppProblems $app $Layout $release $Notices $Drivers '' $Fixture.Manual)
            $problems += @(Get-BuildCallProblems @(Get-Calls $bin 'cargo') $Layout $Drivers)
            # The unpacked copy: the files of target\app\ (and the stand-in's record of its start),
            # where hbs.exe help was started once, in that folder.
            if (Test-Path -LiteralPath $check -PathType Container) {
                $checkFiles = Get-FileListing $check
                $unpacked = [string[]]@($checkFiles | Where-Object { -not $_.StartsWith('calls\', [StringComparison]::Ordinal) })
                if (-not (Test-SameList $unpacked $appFiles)) { $problems += "target\dist\check\ holds $($unpacked.Count) files, not the $($appFiles.Count) of target\app\" }
                $helped = @(Get-Calls $check 'hbs')
                if ($helped.Count -ne 1 -or -not (Test-SameList $helped[0].Arguments @('help')) -or -not [string]::Equals($helped[0].Cwd, $check, [StringComparison]::OrdinalIgnoreCase)) {
                    $problems += "hbs.exe was started $($helped.Count) time(s) in target\dist\check\, not once with help there: $(@($helped | ForEach-Object { "$(Format-Items $_.Arguments) in $($_.Cwd)" }) -join '; ')"
                }
            } else {
                $problems += 'there is no target\dist\check\'
            }
            $okLine = "[package-app] OK: target\dist\$name holds the app folder of a release build, version $version; its SHA-256 is in target\dist\$name.sha256"
            Record "package-app-$shell-packs-a-release-build-and-checks-the-zip" ($run.Code -eq 0 -and $run.Last -ceq $okLine -and $problems.Count -eq 0) "exit $($run.Code); $($problems -join '; '); $($run.Text)"
            if ($shell -eq 'cmd') { Record 'package-app-cmd-keeps-the-callers-folder' ([string]::Equals($run.Cwd, (Join-Path $repo 'sub dir'), [StringComparison]::OrdinalIgnoreCase)) "folder after the call: $($run.Cwd)" }
        }
        Record 'package-app-both-shells-pack-the-same-files' ($zips.Count -eq 2 -and (Test-SameList $zips['ps1'] $zips['cmd']) -and @($zips['ps1']).Count -gt 0) "ps1: $(@($zips['ps1']).Count) files, cmd: $(@($zips['cmd']).Count) files"

        foreach ($shell in @('ps1', 'cmd')) {
            # The version is the text of [workspace.package] version, and nothing else names the ZIP.
            [IO.File]::WriteAllText($manifest, $original.Replace('version = "7.8.9"', 'version = "7.8.10-rc.1+b2"'), $script:Utf8)
            $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-other-version.log"
            Record "package-app-$shell-names-the-zip-by-the-cargo-version" ($run.Code -eq 0 -and (Test-Path -LiteralPath (Join-Path $dist 'hbstudio-7.8.10-rc.1+b2.zip') -PathType Leaf) -and
                $run.Last -ceq '[package-app] OK: target\dist\hbstudio-7.8.10-rc.1+b2.zip holds the app folder of a release build, version 7.8.10-rc.1+b2; its SHA-256 is in target\dist\hbstudio-7.8.10-rc.1+b2.zip.sha256') "exit $($run.Code): $($run.Text)"
            [IO.File]::WriteAllText($manifest, $original.Replace('version = "7.8.9"', 'version = "7 8"'), $script:Utf8)
            $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-bad-version.log"
            Record "package-app-$shell-refuses-a-version-it-cannot-name-a-file-by" ($run.Code -eq 1 -and $run.Last -ceq "[package-app] FAILED: the version '7 8' of the tree's Cargo.toml has other characters than A-Z, a-z, 0-9 and . + -; nothing was packed.") "exit $($run.Code): $($run.Text)"
            [IO.File]::WriteAllText($manifest, $original.Replace("[workspace.package]`n", "[workspace.other]`n"), $script:Utf8)
            $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-no-version.log"
            Record "package-app-$shell-refuses-a-tree-without-a-version" ($run.Code -eq 1 -and $run.Last -ceq "[package-app] FAILED: the tree's Cargo.toml has no version line in [workspace.package]; nothing was packed.") "exit $($run.Code): $($run.Text)"
            [IO.File]::WriteAllText($manifest, $original, $script:Utf8)

            # A build that fails packs nothing.
            if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
            Set-Reply $bin 'cargo' "when *`nexit 7`n"
            $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-build-fails.log"
            Set-Reply $bin 'cargo' "when *`nexit 0`n"
            Record "package-app-$shell-build-failure-packs-nothing" ($run.Code -eq 1 -and $run.Last -ceq "[package-app] FAILED: ops\build-app.$shell ended with exit 1 (the lines above say why); nothing was packed." -and
                -not (Test-Path -LiteralPath $dist)) "exit $($run.Code): $($run.Text)"

            # hbs.exe of the unpacked copy ends with another exit code: the check fails and keeps
            # the copy.
            [IO.File]::Copy($failing, $hbs, $true)
            try { $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-help-fails.log" } finally { [IO.File]::Copy($script:StandInExe, $hbs, $true) }
            Record "package-app-$shell-check-fails-when-hbs-help-fails" ($run.Code -eq 1 -and $run.Last -ceq '[package-app] FAILED: target\dist\check\hbs.exe help did not end with exit 0 (exit 3); target\dist\check\ holds the unpacked copy.' -and
                (Test-Path -LiteralPath (Join-Path $check 'hbs.exe') -PathType Leaf)) "exit $($run.Code): $($run.Text)"

            # An executable of the copy that imports a DLL of the VC++ runtime or the UCRT (the
            # import table of hbs-sim.exe; the delay-load table of the gdb driver in its template's
            # folder): the check fails before hbs.exe starts and keeps the copy.
            $runtimeCases = @(
                [pscustomobject]@{ Name = 'import'; File = $sim; Image = (New-PeImage ([string[]]@('KERNEL32.dll', 'VCRUNTIME140.dll')) ([string[]]@()) $false 1); Listed = 'hbs-sim.exe' }
                [pscustomobject]@{ Name = 'delay-import'; File = $gdb; Image = (New-PeImage ([string[]]@('KERNEL32.dll')) ([string[]]@('api-ms-win-crt-runtime-l1-1-0.dll')) $false 1)
                    Listed = "templates\$($gdbDriver[0].Template)\hbs-driver-gdb.exe" })
            foreach ($case in $runtimeCases) {
                [IO.File]::WriteAllBytes($case.File, [byte[]]$case.Image)
                try { $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-runtime-$($case.Name).log" } finally { [IO.File]::Copy($script:StandInExe, $case.File, $true) }
                Record "package-app-$shell-check-fails-on-a-runtime-dll-$($case.Name)" ($run.Code -eq 1 -and
                    $run.Last -ceq "[package-app] FAILED: $($case.Listed) of target\dist\check\ import a DLL of the VC++ runtime or the UCRT (the C runtime is not linked statically); target\dist\check\ holds the unpacked copy." -and
                    (Test-Path -LiteralPath (Join-Path $check $case.Listed) -PathType Leaf) -and @(Get-Calls $check 'hbs').Count -eq 0) "exit $($run.Code): $($run.Text)"
            }
            if ($shell -eq 'ps1') {
                # The .ps1 reads the import tables: a file that is no PE image fails its check (the
                # .cmd looks for the names in the bytes only).
                Write-Text $sim "stand-in for hbs-sim.exe`n"
                try { $run = Invoke-OpsScript 'package-app' $shell $Fixture @() $fakeProfile "package-app-$shell-runtime-unreadable.log" } finally { [IO.File]::Copy($script:StandInExe, $sim, $true) }
                Record "package-app-$shell-check-fails-on-an-executable-it-cannot-read" ($run.Code -eq 1 -and
                    $run.Last -ceq '[package-app] FAILED: the imports of target\dist\check\hbs-sim.exe cannot be read (it has no MZ header); target\dist\check\ holds the unpacked copy.' -and
                    @(Get-Calls $check 'hbs').Count -eq 0) "exit $($run.Code): $($run.Text)"
            }

            # An argument is refused before anything runs.
            foreach ($case in @(
                    [pscustomobject]@{ Name = "package-app-$shell-takes-no-argument"; Argument = 'now' }
                    [pscustomobject]@{ Name = "package-app-$shell-takes-no-empty-argument"; Argument = '""' })) {
                Clear-Calls $bin
                $run = Invoke-OpsScript 'package-app' $shell $Fixture @($case.Argument) $fakeProfile "$($case.Name).log"
                Record $case.Name ($run.Code -eq 2 -and $run.Last -ceq "[package-app] REFUSED: ops\package-app.$shell takes no argument." -and
                    @(Get-Calls $bin 'cargo').Count -eq 0) "exit $($run.Code): $($run.Text)"
            }
        }
    } finally {
        [IO.File]::WriteAllText($manifest, $original, $script:Utf8)
        foreach ($exe in @($texts.Keys)) { [IO.File]::WriteAllBytes($exe, [byte[]]$texts[$exe]) }
    }
}

# ---- outside the multi-worktree arrangement (IMP-001, IMP-012) and the execution policy (IMP-010)
# A source bundle without .git (as from a ZIP of the tree) and a clone named hbstudio with no
# hbstudio-wt beside it (git clone's folder name), both copies of the cmd.exe fixture: there the
# setup, shell, cargo and app folder scripts work without the arrangement's rules (no hook, no build
# slot, no disk check, no -j 4) and the bundle without git. The policy cases of ops\setup.cmd run
# a copy of it whose one reg.exe line names a stand-in that answers from the case's values, so no
# registry is written; the real registry is only read, and compared with Get-ExecutionPolicy.

function Copy-TreeWithout([string]$From, [string]$To, [string[]]$Skip) {
    # Copies every file below $From to the same path below $To, but those below the top-level
    # folders $Skip.
    foreach ($file in [IO.Directory]::GetFiles($From, '*', [IO.SearchOption]::AllDirectories)) {
        $relative = $file.Substring($From.Length + 1)
        if ($Skip -contains $relative.Split('\')[0]) { continue }
        $target = Join-Path $To $relative
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::Copy($file, $target)
    }
}

function New-OtherTrees($Fixture) {
    # The bundle and the clone, from the fixture repository as Test-BuildApp leaves it (its scripts,
    # the toolchain file, the workspace, packs\, templates\, the notices and third-party\).
    $bundle = Join-Path $Fixture.Base 'bundle (no git)'
    Copy-TreeWithout $Fixture.Repo $bundle @('.git', 'target')
    $clone = Join-Path $Fixture.Base 'clone\hbstudio'
    New-FixtureRepo $clone 'topic'
    Copy-TreeWithout $Fixture.Repo $clone @('.git', 'target')
    $Fixture.Bundle = $bundle
    $Fixture.Clone = $clone
}

function Get-TreeState([string]$Dir) {
    # Every file below $Dir but those below target\, with its bytes (Get-Listing), and whether it
    # holds .git; for a repository also its local git configuration and its installed hook.
    $listing = @(Get-Listing $Dir | Where-Object { -not $_.StartsWith('target\', [StringComparison]::OrdinalIgnoreCase) })
    $git = 'no .git'
    if (Test-Path -LiteralPath (Join-Path $Dir '.git')) { $git = (Invoke-Native 'git' @('-C', $Dir, 'config', '--local', '--list') '').Text }
    return (($listing -join "`n") + "`n----`n" + $git)
}

function Test-SetupOtherTrees($Fixture) {
    $bin = $Fixture.Bin
    $tc = $script:Pinned
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    Set-Reply $bin 'rustc' "when *`nexit 0`n"
    $toolchains = "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`nout $tc`nwhen component list --installed --toolchain $tc`nout clippy-x86_64-pc-windows-msvc`nout rustfmt-x86_64-pc-windows-msvc`n"

    # The bundle: one line says it is not a git repository, and no line about git's settings or the
    # hook follows; the other checks are those of any tree, and the active toolchain is the
    # bundle's rust-toolchain.toml. Check and apply change nothing but target\hbs-setup\ (apply
    # with the toolchain in place has nothing to do, and runs no git).
    $bundle = $Fixture.Bundle
    Set-Reply $bin 'rustup' ($toolchains + "when show active-toolchain`nout $tc (overridden by '$bundle\rust-toolchain.toml')`n")
    $before = Get-TreeState $bundle
    foreach ($mode in @('check', 'apply')) {
        Clear-Calls $bin
        $line = 'ops\setup.cmd'
        if ($mode -eq 'apply') { $line = 'ops\setup.cmd apply' }
        $run = Invoke-CmdLine $line $bundle $fakeProfile "setup-cmd-bundle-$mode.log"
        $lines = @($run.Text -split "`n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -match '^\[setup\] (ok|missing|unchecked|info) ' })
        $items = @($lines | ForEach-Object { ($_.Substring(18) -split ':')[0] })
        $pass = @('git', 'rustup', 'toolchain', 'MSVC linker', 'fxc.exe', 'C# compiler', 'active toolchain', 'cargo-deny', 'execution policy', '.ps1 entry points', 'gate', 'cmd path')
        $want = $pass
        if ($mode -eq 'apply') { $want = $pass + $pass }
        $open = @($lines | Select-Object -Last $pass.Count | Where-Object { $_ -match '^\[setup\] (missing|unchecked) ' }).Count
        $ok = (Test-SameList $items $want) -and
            $lines[0] -ceq '[setup] info      git: this tree is not a git repository (it has no .git); git, the git settings and the hook are not checked' -and
            $run.Text -match ('(?m)^\[setup\] ok        active toolchain: ' + [regex]::Escape($tc) + ' \(overridden by ''' + [regex]::Escape("$bundle\rust-toolchain.toml") + '''\)$') -and
            $run.Text -notmatch '(?m)^> ' -and (($run.Code -eq 0) -eq ($open -eq 0)) -and -not (Test-Path -LiteralPath (Join-Path $bundle '.git'))
        Record "setup-cmd-bundle-$mode" $ok "exit $($run.Code), items $(Format-Items $items): $($run.Text)"
    }
    Record 'setup-cmd-bundle-changes-nothing' ([string]::Equals((Get-TreeState $bundle), $before, [StringComparison]::Ordinal)) 'a file outside target\ changed or appeared in the bundle'

    # The clone named hbstudio without hbstudio-wt beside it: git and its four settings are
    # checked, the hook is not needed (one info line says why), and apply sets the settings but
    # installs no hook.
    $clone = $Fixture.Clone
    Set-Reply $bin 'rustup' ($toolchains + "when show active-toolchain`nout $tc (overridden by '$clone\rust-toolchain.toml')`n")
    $hookLine = '[setup] info      hook: not needed: the commit hook keeps the rules of the multi-worktree arrangement only, and this repository is not that arrangement (no folder hbstudio-wt lies beside its main working tree ' + $clone + ')'
    $run = Invoke-CmdLine 'ops\setup.cmd' $clone $fakeProfile 'setup-cmd-clone-check.log'
    $lines = @($run.Text -split "`n" | ForEach-Object { $_.TrimEnd() })
    Record 'setup-cmd-clone-check' ($run.Code -eq 1 -and ($lines -ccontains $hookLine) -and $run.Text -match '(?m)^\[setup\] ok        git: git version ' -and
        $run.Text -match '(?m)^\[setup\] ok        git core\.autocrlf: false$' -and $run.Text -match '(?m)^\[setup\] missing   git core\.longpaths: not set, wants true\.') "exit $($run.Code): $($run.Text)"
    $run = Invoke-CmdLine 'ops\setup.cmd apply' $clone $fakeProfile 'setup-cmd-clone-apply.log'
    $config = (Invoke-FixtureGit $clone @('config', '--local', '--list')) -split "`n"
    $hook = Join-Path $clone '.git\hooks\pre-commit'
    $lines = @($run.Text -split "`n" | ForEach-Object { $_.TrimEnd() })
    Record 'setup-cmd-clone-apply-installs-no-hook' ((($config -ccontains 'core.longpaths=true') -and ($config -ccontains 'merge.conflictstyle=zdiff3')) -and -not (Test-Path -LiteralPath $hook) -and
        $run.Text -notmatch '(?m)^> copy ' -and $run.Text -match '(?m)^> git config --local core\.longpaths true$' -and @($lines | Where-Object { $_ -ceq $hookLine }).Count -eq 2) "hook installed: $(Test-Path -LiteralPath $hook): $($run.Text)"
}

function Get-RegReply([hashtable]$Values) {
    # The reply file of the reg.exe stand-in: for each value ops\setup.cmd asks for, the lines reg
    # query prints when the case holds it, else exit 1 (no such key or value).
    $asked = @(
        ,@('MachineEnable', 'HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell', 'EnableScripts', 'REG_DWORD', 'HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\PowerShell')
        ,@('MachinePolicy', 'HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell', 'ExecutionPolicy', 'REG_SZ', 'HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\PowerShell')
        ,@('UserEnable', 'HKCU\SOFTWARE\Policies\Microsoft\Windows\PowerShell', 'EnableScripts', 'REG_DWORD', 'HKEY_CURRENT_USER\SOFTWARE\Policies\Microsoft\Windows\PowerShell')
        ,@('UserPolicy', 'HKCU\SOFTWARE\Policies\Microsoft\Windows\PowerShell', 'ExecutionPolicy', 'REG_SZ', 'HKEY_CURRENT_USER\SOFTWARE\Policies\Microsoft\Windows\PowerShell')
        ,@('CurrentUser', 'HKCU\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell', 'ExecutionPolicy', 'REG_SZ', 'HKEY_CURRENT_USER\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell')
        ,@('LocalMachine', 'HKLM\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell', 'ExecutionPolicy', 'REG_SZ', 'HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell')
    )
    $text = New-Object Text.StringBuilder
    foreach ($entry in $asked) {
        [void]$text.Append("when query $($entry[1]) /v $($entry[2])`n")
        if ($Values.ContainsKey($entry[0])) { [void]$text.Append("out `nout $($entry[4])`nout     $($entry[2])    $($entry[3])    $($Values[$entry[0]])`nout `nexit 0`n") }
        else { [void]$text.Append("exit 1`n") }
    }
    [void]$text.Append("when *`nexit 1`n")
    return $text.ToString()
}

function Get-PolicyLines([string]$Text) {
    # The four lines of the execution policy, without their prefix: values, .ps1, gate, cmd path.
    $lines = @($Text -split "`n" | ForEach-Object { $_.TrimEnd() })
    $found = @()
    foreach ($item in @('execution policy', '.ps1 entry points', 'gate', 'cmd path')) {
        $prefix = '[setup] info      ' + $item + ': '
        $hit = @($lines | Where-Object { $_.StartsWith($prefix, [StringComparison]::Ordinal) })
        if ($hit.Count -eq 1) { $found += $hit[0].Substring($prefix.Length) } else { $found += "($($hit.Count) lines for $item)" }
    }
    return ,$found
}

function Test-SetupPolicy($Fixture) {
    $bin = $Fixture.Bin
    $setup = [IO.File]::ReadAllText((Join-Path $script:Repo 'ops\setup.cmd'))
    $seam = 'set "_hbs_reg=%SystemRoot%\System32\reg.exe"'
    $uses = @([regex]::Matches($setup, '"%_hbs_reg%" (\S+)') | ForEach-Object { $_.Groups[1].Value })
    $seams = ([regex]::Matches($setup, [regex]::Escape($seam))).Count
    # reg.exe is named once, and every use of it is a query: the script reads the registry only.
    Record 'setup-cmd-reads-the-registry-only' ($seams -eq 1 -and $uses.Count -ge 1 -and @($uses | Where-Object { $_ -cne 'query' }).Count -eq 0 -and
        ([regex]::Matches($setup, '(?i)\\reg\.exe"')).Count -eq 1) "reg.exe line $seams time(s); uses: $(Format-Items $uses)"
    if ($seams -ne 1) { return }
    $tree = Join-Path $Fixture.Base 'policy'
    $copy = Join-Path $tree 'ops\setup.cmd'
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $copy))
    [IO.File]::WriteAllText($copy, $setup.Replace($seam, 'set "_hbs_reg=' + (Join-Path $Fixture.Reg 'reg.exe') + '"'), (New-Object Text.ASCIIEncoding))
    Set-Reply $bin 'rustup' "when toolchain list`nout stable-x86_64-pc-windows-gnu (default)`n"
    $fakeProfile = @{ USERPROFILE = $Fixture.Profile }
    $default = 'the default of Windows, as no scope holds one'
    $bypass = 'a PowerShell started as powershell -ExecutionPolicy Bypass runs them'
    $group = 'also in a PowerShell started with -ExecutionPolicy Bypass: group policy comes first'
    $unsigned = ": the repository's scripts are not signed"
    $web = '; a script that carries the mark of the web, as from a downloaded ZIP, is refused until it is unblocked'
    $gateRuns = 'runs (powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1; no group policy sets a policy)'
    $elsewhere = '. On this PC build, test and run go by the cmd path; run the gate on another PC'
    $cmdPath = 'runs: the execution policy does not apply to ops\setup.cmd, ops\env.cmd, tools\cargo.cmd and ops\build-app.cmd'
    # Each case: the values reg answers, then the four lines. The mutation each catches: nothing set
    # read as allowed; group policy ignored or put below CurrentUser; UserPolicy below CurrentUser or
    # compared with letter case; EnableScripts 0 not Restricted; EnableScripts 1 without a value read
    # as a policy; a CurrentUser or LocalMachine policy taken for the gate's; LocalMachine before
    # CurrentUser; an unknown value judged; a group policy that allows taken as refusing.
    $cases = @(
        [pscustomobject]@{ Name = 'nothing-set'; Values = @{}
            Lines = @('MachinePolicy Undefined, UserPolicy Undefined, CurrentUser Undefined, LocalMachine Undefined', "refused at a PowerShell prompt (Restricted from $default); $bypass", $gateRuns) }
        [pscustomobject]@{ Name = 'machine-allsigned'; Values = @{ MachineEnable = '0x1'; MachinePolicy = 'AllSigned'; CurrentUser = 'RemoteSigned' }
            Lines = @('MachinePolicy AllSigned, UserPolicy Undefined, CurrentUser RemoteSigned, LocalMachine Undefined', "refused (AllSigned from MachinePolicy$unsigned), $group",
                "refused (AllSigned from MachinePolicy, which comes before -ExecutionPolicy Bypass$unsigned)$elsewhere") }
        [pscustomobject]@{ Name = 'user-allsigned'; Values = @{ UserEnable = '0x1'; UserPolicy = 'allsigned'; CurrentUser = 'Bypass' }
            Lines = @('MachinePolicy Undefined, UserPolicy allsigned, CurrentUser Bypass, LocalMachine Undefined', "refused (allsigned from UserPolicy$unsigned), $group",
                "refused (allsigned from UserPolicy, which comes before -ExecutionPolicy Bypass$unsigned)$elsewhere") }
        [pscustomobject]@{ Name = 'machine-scripts-off'; Values = @{ MachineEnable = '0x0'; MachinePolicy = 'Unrestricted' }
            Lines = @('MachinePolicy Restricted, UserPolicy Undefined, CurrentUser Undefined, LocalMachine Undefined', "refused (Restricted from MachinePolicy), $group",
                "refused (Restricted from MachinePolicy, which comes before -ExecutionPolicy Bypass)$elsewhere") }
        [pscustomobject]@{ Name = 'machine-on-without-a-policy'; Values = @{ MachineEnable = '0x1'; LocalMachine = 'RemoteSigned' }
            Lines = @('MachinePolicy Undefined, UserPolicy Undefined, CurrentUser Undefined, LocalMachine RemoteSigned', "run at a PowerShell prompt (RemoteSigned from LocalMachine)$web", $gateRuns) }
        [pscustomobject]@{ Name = 'local-machine-allsigned'; Values = @{ LocalMachine = 'AllSigned' }
            Lines = @('MachinePolicy Undefined, UserPolicy Undefined, CurrentUser Undefined, LocalMachine AllSigned', "refused at a PowerShell prompt (AllSigned from LocalMachine$unsigned); $bypass", $gateRuns) }
        [pscustomobject]@{ Name = 'current-user-before-local-machine'; Values = @{ CurrentUser = 'Bypass'; LocalMachine = 'AllSigned' }
            Lines = @('MachinePolicy Undefined, UserPolicy Undefined, CurrentUser Bypass, LocalMachine AllSigned', 'run at a PowerShell prompt (Bypass from CurrentUser)', $gateRuns) }
        [pscustomobject]@{ Name = 'machine-before-current-user'; Values = @{ MachineEnable = '0x1'; MachinePolicy = 'Unrestricted'; CurrentUser = 'AllSigned' }
            Lines = @('MachinePolicy Unrestricted, UserPolicy Undefined, CurrentUser AllSigned, LocalMachine Undefined', 'run at a PowerShell prompt (Unrestricted from MachinePolicy)',
                'runs (Unrestricted from MachinePolicy, which comes before -ExecutionPolicy Bypass)') }
        [pscustomobject]@{ Name = 'unknown-value'; Values = @{ CurrentUser = 'Sometimes' }
            Lines = @('MachinePolicy Undefined, UserPolicy Undefined, CurrentUser Sometimes, LocalMachine Undefined', "not judged: CurrentUser holds 'Sometimes', which is no execution policy PowerShell knows", $gateRuns) }
        [pscustomobject]@{ Name = 'user-remotesigned'; Values = @{ UserEnable = '0x1'; UserPolicy = 'RemoteSigned' }
            Lines = @('MachinePolicy Undefined, UserPolicy RemoteSigned, CurrentUser Undefined, LocalMachine Undefined', "run at a PowerShell prompt (RemoteSigned from UserPolicy)$web",
                "runs (RemoteSigned from UserPolicy, which comes before -ExecutionPolicy Bypass)$web") }
    )
    foreach ($case in $cases) {
        Set-Reply $Fixture.Reg 'reg' (Get-RegReply $case.Values)
        Clear-Calls $Fixture.Reg
        $run = Invoke-CmdLine 'ops\setup.cmd' $tree $fakeProfile "setup-cmd-policy-$($case.Name).log"
        $got = Get-PolicyLines $run.Text
        $want = @(($case.Lines[0] + " (the registry; a running PowerShell's own -ExecutionPolicy is not read)"), $case.Lines[1], $case.Lines[2], $cmdPath)
        $calls = @(Get-Calls $Fixture.Reg 'reg')
        $policyCalls = @($calls | Where-Object { $_.Arguments.Count -eq 4 -and $_.Arguments[0] -ceq 'query' -and $_.Arguments[1] -match 'PowerShell' })
        $ok = (Test-SameList $got $want) -and @($calls | Where-Object { $_.Arguments[0] -cne 'query' }).Count -eq 0 -and $policyCalls.Count -eq 6
        Record "setup-cmd-policy-$($case.Name)" $ok "got $(Format-Items $got); reg calls $($calls.Count) ($($policyCalls.Count) for the policy)"
    }

    # The real registry, read only: the values are those Windows PowerShell reads for each scope.
    $run = Invoke-CmdLine 'ops\setup.cmd' $Fixture.Repo $fakeProfile 'setup-cmd-policy-real.log'
    $got = (Get-PolicyLines $run.Text)[0]
    $scopes = @('MachinePolicy', 'UserPolicy', 'CurrentUser', 'LocalMachine')
    $want = (@($scopes | ForEach-Object { $_ + ' ' + [string](Get-ExecutionPolicy -Scope $_) }) -join ', ') + " (the registry; a running PowerShell's own -ExecutionPolicy is not read)"
    Record 'setup-cmd-policy-real-registry' ([string]::Equals($got, $want, [StringComparison]::OrdinalIgnoreCase)) "setup.cmd: $got; Get-ExecutionPolicy: $want"
}

function Test-CargoOtherTrees($Fixture) {
    # tools\cargo.cmd and tools\cargo.ps1 in the bundle and in the clone: one line says the tree is
    # not the arrangement and why, cargo gets the arguments as given (no -j 4 inserted, another -j
    # allowed, CARGO_BUILD_JOBS and CARGO_INCREMENTAL not set), no slot is taken and no helper is
    # built; cargo's exit code; the refusals that stay.
    $bin = $Fixture.Bin
    Set-Reply $bin 'cargo' "when build -p fail`nexit 7`nwhen *`nexit 0`n"
    $trees = @(
        [pscustomobject]@{ Name = 'bundle'; Dir = $Fixture.Bundle; Why = 'this tree has no .git' }
        [pscustomobject]@{ Name = 'clone'; Dir = $Fixture.Clone; Why = ('no folder hbstudio-wt lies beside its main working tree ' + $Fixture.Clone) }
    )
    $arguments = @('build', '-j', '2', '--features', 'a b', '-p', 'x', '--', 'c d', $script:Hangul)
    foreach ($tree in $trees) {
        foreach ($shell in @('cmd', 'ps1')) {
            $environment = @{ USERPROFILE = $Fixture.Profile; PATH = ($bin + ';' + $script:CmdPath) }
            $invoke = {
                param([string]$Line, [string[]]$Words, [hashtable]$Extra, [string]$Log)
                $all = @{} + $environment
                foreach ($key in @($Extra.Keys)) { $all[$key] = $Extra[$key] }
                if ($shell -eq 'cmd') { return Invoke-CmdLine ('tools\cargo.cmd ' + $Line).TrimEnd() $tree.Dir $all $Log }
                return Invoke-PsFile (Join-Path $tree.Dir 'tools\cargo.ps1') $Words $tree.Dir $all $Log
            }
            $note = "[cargo.$shell] not the multi-worktree arrangement ($($tree.Why)): cargo runs as given, with no build slot, no disk check and cargo's own jobs"
            Clear-Calls $bin
            $run = & $invoke ('build -j 2 --features "a b" -p x -- "c d" ' + $script:Hangul) @('build', '-j', '2', '--features', '"a b"', '-p', 'x', '--', '"c d"', $script:Hangul) @{} "cargo-$shell-$($tree.Name)-as-given.log"
            $calls = @(Get-Calls $bin 'cargo')
            $lines = @($run.Text -split "`n" | ForEach-Object { $_.TrimEnd() })
            $slots = Test-Path -LiteralPath (Join-Path $tree.Dir '.git\hbs-build-tokens')
            $ok = $run.Code -eq 0 -and $calls.Count -eq 1 -and (Test-SameList $calls[0].Arguments $arguments) -and $calls[0].Jobs -eq '-' -and $calls[0].Incremental -eq '-' -and
                ($lines -ccontains $note) -and $run.Text -notmatch '\[tokens\]' -and -not $slots -and -not (Test-Path -LiteralPath (Join-Path $tree.Dir 'target\hbs-tools'))
            Record "cargo-$shell-$($tree.Name)-runs-cargo-as-given" $ok ("exit $($run.Code); cargo got $(if ($calls.Count) { Format-Items $calls[0].Arguments } else { 'no call' })" +
                " jobs=$(if ($calls.Count) { $calls[0].Jobs }) incremental=$(if ($calls.Count) { $calls[0].Incremental }); slot folder: $($slots): $($run.Text)")
            Clear-Calls $bin
            $run = & $invoke 'build -p fail' @('build', '-p', 'fail') @{} "cargo-$shell-$($tree.Name)-exit-code.log"
            Record "cargo-$shell-$($tree.Name)-exit-code-is-cargos" ($run.Code -eq 7 -and @(Get-CallsWith $bin 'cargo' @('build', '-p', 'fail')).Count -eq 1) "exit $($run.Code): $($run.Text)"
            $refusals = @(
                ,@('', @(), @{}, 'No cargo arguments given\.')
                ,@('+nightly build', @('+nightly', 'build'), @{}, "Toolchain overrides \(\+nightly\) are not allowed; the tree's rust-toolchain\.toml selects the toolchain\.")
                ,@('build', @('build'), @{ CARGO_TARGET_DIR = 'D:\elsewhere' }, 'CARGO_TARGET_DIR is set \(D:\\elsewhere\); the tree builds into its own target folder\.')
                ,@('fmt', @('fmt'), @{ RUSTUP_TOOLCHAIN = 'stable' }, "RUSTUP_TOOLCHAIN is set \(stable\); the tree's rust-toolchain\.toml selects the toolchain\.")
            )
            $failures = @()
            foreach ($refusal in $refusals) {
                Clear-Calls $bin
                $run = & $invoke $refusal[0] $refusal[1] $refusal[2] ''
                $lines = @($run.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })
                if (-not ($run.Code -eq 2 -and $lines.Count -eq 1 -and $lines[0] -match ('^\[cargo\.' + $shell + '\] REFUSED: ' + $refusal[3] + ' *$') -and @(Get-Calls $bin 'cargo').Count -eq 0)) {
                    $failures += "'$($refusal[0])': exit $($run.Code): $($run.Text)"
                }
            }
            Record "cargo-$shell-$($tree.Name)-refusals" ($failures.Count -eq 0) ($failures -join ' | ')
        }
    }
}

function Test-BuildOtherTrees($Fixture) {
    # The shell scripts and the real cargo in the bundle, which has no .git and needs no git: env
    # with the real toolchain, tests and a run of the fixture program through both cargo scripts,
    # and the app folder laid out by both build-app scripts with stand-ins (cargo gets build
    # --release --locked with no -j 4).
    $bundle = $Fixture.Bundle
    foreach ($shell in @('cmd', 'ps1')) {
        $run = Invoke-EnvScript $shell $bundle $bundle @{} "env-$shell-bundle-real.log"
        Record "env-$shell-bundle-real-toolchain" ($run.Code -eq 0 -and $run.Lines.Count -eq 1 -and $run.Lines[0] -match ('^hbstudio env OK: release: 1\.98\.1, host: x86_64-pc-windows-msvc, cwd=' + [regex]::Escape($bundle) + '$')) "exit $($run.Code): $($run.Text)"
    }
    $run = Invoke-CmdLine 'tools\cargo.cmd test -q -p argdump' $bundle @{} 'cargo-cmd-bundle-real-test.log'
    Record 'cargo-cmd-bundle-real-test' ($run.Code -eq 0 -and $run.Text -match 'test result: ok\. 1 passed' -and $run.Text -match '\[cargo\.cmd\] not the multi-worktree arrangement \(this tree has no \.git\)') "exit $($run.Code): $($run.Text)"
    $saved = $env:PATH
    Push-Location -LiteralPath $bundle
    try {
        $env:PATH = (Join-Path $env:USERPROFILE '.cargo\bin') + ';' + $saved
        $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $bundle 'tools\cargo.ps1'), 'run', '-q', '-p', 'argdump', '--', 'a b') 'cargo-ps1-bundle-real-run.log'
    } finally {
        Pop-Location
        $env:PATH = $saved
    }
    $got = @($run.Text -split "`n" | Where-Object { $_ -match '^arg [0-9a-f]*$' } | ForEach-Object { ConvertFrom-Hex ($_.Substring(4)) })
    Record 'cargo-ps1-bundle-real-run' ($run.Code -eq 0 -and (Test-SameList $got @('a b')) -and $run.Text -match '\[cargo\.ps1\] not the multi-worktree arrangement \(this tree has no \.git\)') "exit $($run.Code), program got $(Format-Items $got): $($run.Text)"

    if ($null -eq $Fixture.Layout) { Record 'build-app-bundle' $false 'the layout was not read (build-app-layout-read-from-the-code)'; return }
    $bin = $Fixture.Bin
    $layout = $Fixture.Layout
    $release = Join-Path $bundle 'target\release'
    $app = Join-Path $bundle 'target\app'
    foreach ($name in @($layout.Bins.Keys)) { Write-Text (Join-Path $release "$name.exe") "stand-in for $name.exe`n" }
    Set-Reply $bin 'rustup' "when toolchain list`nout $($script:Pinned)`nwhen show active-toolchain`nout $($script:Pinned) (overridden by '$bundle\rust-toolchain.toml')`n"
    Set-Reply $bin 'rustc' "when -vV`nout rustc 1.98.1 (48a229cea 2026-09-01)`nout host: x86_64-pc-windows-msvc`nout release: 1.98.1`n"
    Set-Reply $bin 'cargo' "when *`nexit 0`n"
    foreach ($shell in @('ps1', 'cmd')) {
        Clear-Calls $bin
        $run = Invoke-BuildApp $shell ([pscustomobject]@{ Repo = $bundle }) @() @{ USERPROFILE = $Fixture.Profile } "build-app-$shell-bundle.log"
        $problems = @(Get-AppProblems $app $layout $release $Fixture.Notices $Fixture.Drivers '' $Fixture.Manual) + @(Get-BuildCallProblems @(Get-Calls $bin 'cargo') $layout $Fixture.Drivers @('build', '--release', '--locked'))
        Record "build-app-$shell-bundle-without-git" ($run.Code -eq 0 -and $run.Last -ceq '[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe' -and $problems.Count -eq 0 -and
            $run.Text -match ('\[cargo\.' + $shell + '\] not the multi-worktree arrangement \(this tree has no \.git\)') -and -not (Test-Path -LiteralPath (Join-Path $bundle '.git'))) "exit $($run.Code); $($problems -join '; '); $($run.Text)"
    }
}

function Test-CmdEntry {
    $fixture = New-CmdFixture
    try {
        Test-CmdStatic
        $where = Invoke-CmdLine 'where powershell.exe pwsh.exe' $fixture.Repo @{} 'cmd-path-where.log'
        $found = @($where.Text -split "`n" | Where-Object { $_ -match '\.exe *$' } | ForEach-Object { $_.Trim() })
        Record 'cmd-path-finds-only-the-trap' ((Test-SameList $found @((Join-Path $fixture.Trap 'powershell.exe'), (Join-Path $fixture.Trap 'pwsh.exe')))) $where.Text
        Test-EnvScripts $fixture
        Test-CargoCmd $fixture
        Test-HelperRules $fixture
        Test-HelperSlots $fixture
        Test-CmdSharing $fixture
        Test-SetupCmd $fixture
        Test-SetupPolicy $fixture
        Test-TokenDirNonAscii $fixture
        Test-BuildApp $fixture
        New-OtherTrees $fixture
        Test-SetupOtherTrees $fixture
        Test-CargoOtherTrees $fixture
        Test-BuildOtherTrees $fixture
        Test-CargoCmdReal $fixture
        Test-GateCmd $fixture
        $trapped = @(Get-ChildItem -LiteralPath (Join-Path $fixture.Trap 'calls') -ErrorAction SilentlyContinue)
        Record 'cmd-scripts-start-no-powershell' ($trapped.Count -eq 0) "started: $(@($trapped | ForEach-Object { $_.Name }) -join ', ')"
    } finally {
        Stop-FixtureProcesses $fixture.Base
    }
}

# ---- vendored sources (gate.ps1 "vendored sources", tools\vendor.ps1) -------------------------
# The gate's check of vendor\ and .cargo\config.toml (Test-VendorFiles, Test-VendorShape) on
# hand-made folders and texts; the steps of tools\vendor.ps1 that compose vendor\ (Get-VendorContent
# on a hand-made cargo vendor output, Get-LinkedBytes on a hand-made git repository) and the check
# accepting what they write; the repository's own vendor\; the script's argument. The vendor stage
# as a whole runs on a fixture workspace in Test-VendorGateCases (from Test-GateCases).

$script:VendorCommit = '0123456789abcdef0123456789abcdef01234567'
$script:VendorGit = "git+https://example.invalid/probe.git?rev=$($script:VendorCommit)#$($script:VendorCommit)"
$script:VendorSum = '1111111111111111111111111111111111111111111111111111111111111111'
$script:VendorLock = @'
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "hbs_text"
version = "0.1.0"
dependencies = [
 "probe_git",
 "probe_mit",
]

[[package]]
name = "probe_git"
version = "0.2.0"
source = "@GIT@"

[[package]]
name = "probe_mit"
version = "0.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "@SUM@"
'@
$script:VendorLock = $script:VendorLock.Replace("`r`n", "`n").Replace('@GIT@', $script:VendorGit).Replace('@SUM@', $script:VendorSum)
# .cargo\config.toml for that lock, by hand: the one git source after crates.io.
$script:VendorConfig = $script:FixtureCargoConfig.Replace('[source.vendored-sources]', (
        "[source.`"git+https://example.invalid/probe.git?rev=$($script:VendorCommit)`"]`ngit = `"https://example.invalid/probe.git`"`n" +
        "rev = `"$($script:VendorCommit)`"`nreplace-with = `"vendored-sources`"`n`n[source.vendored-sources]"))
$script:VendorMit = [ordered]@{ 'Cargo.toml' = "[package]`nname = `"probe_mit`"`nversion = `"0.0.1`"`nedition = `"2024`"`nlicense = `"MIT`"`n"
    'LICENSE' = "Fixture MIT text.`n"; 'src/lib.rs' = "//! Synthetic external crate.`npub fn probe() -> usize {`n    1`n}`n" }
$script:VendorGitFiles = [ordered]@{ 'Cargo.toml' = "[package]`nname = `"probe_git`"`nversion = `"0.2.0`"`nedition = `"2024`"`nlicense = `"MIT`"`n"
    'LICENSE' = "Fixture root license text.`n"; 'src/lib.rs' = "//! Synthetic external crate.`n" }

function New-VendorTree([string]$Name, [switch]$GitManifestOnly) {
    # A tree as tools\vendor.ps1 leaves it for $script:VendorLock, made by hand: probe_mit with its
    # sources and the lock's checksum; probe_git with its sources and LICENSE recorded as a link of
    # git, or (-GitManifestOnly) with its manifest and an empty stand-in for its library;
    # vendor\.gitignore and .cargo\config.toml.
    $dir = Join-Path $script:Root "vendor\$Name"
    Write-FixturePackage $dir 'probe_mit-0.0.1' $script:VendorMit $script:VendorSum
    if ($GitManifestOnly) { Write-FixturePackage $dir 'probe_git-0.2.0' ([ordered]@{ 'Cargo.toml' = $script:VendorGitFiles['Cargo.toml']; 'src/lib.rs' = '' }) '' }
    else { Write-FixturePackage $dir 'probe_git-0.2.0' $script:VendorGitFiles '' @{ 'LICENSE' = 'LICENSE-ROOT' } }
    Write-Text (Join-Path $dir 'vendor\.gitignore') $script:FixtureVendorIgnore
    Write-Text (Join-Path $dir '.cargo\config.toml') $script:VendorConfig
    return $dir
}

function Get-VendorCheck([string]$Dir, [string[]]$Hidden = @()) {
    # Test-VendorFiles on the tree $Dir as git would list it (every file below vendor\ but
    # $Hidden): Problems and Result.
    $files = @(Get-FolderFiles $Dir | Where-Object { $_.StartsWith('vendor/', [StringComparison]::Ordinal) -and [Array]::IndexOf($Hidden, $_) -lt 0 })
    $config = $null
    $configPath = Join-Path $Dir '.cargo\config.toml'
    if ([IO.File]::Exists($configPath)) { $config = [IO.File]::ReadAllText($configPath) }
    $problems = New-Object 'Collections.Generic.List[string]'
    $result = Test-VendorFiles $Dir $script:VendorLock ([string[]]$files) $config $problems
    return [pscustomobject]@{ Problems = $problems.ToArray(); Result = $result }
}

function New-VendorMetadata([string]$Dir, [string]$Base, [bool]$GitTest) {
    # What cargo metadata reports for $script:VendorLock with the packages in $Base below the tree
    # $Dir (vendor, or a cargo vendor output): the member hbs_text and the two packages, each
    # with its lib target (probe_git also a test target when $GitTest). Packages and Ids.
    $member = [pscustomobject]@{ id = 'path+file:///fixture/crates/hbs_text#0.1.0'; name = 'hbs_text'; version = '0.1.0'; source = $null; manifest_path = (Join-Path $Dir 'crates\hbs_text\Cargo.toml'); targets = @() }
    $packages = @($member)
    foreach ($spec in @(@('probe_mit', '0.0.1', 'registry+https://github.com/rust-lang/crates.io-index'), @('probe_git', '0.2.0', $script:VendorGit))) {
        $root = Join-Path $Dir "$Base\$($spec[0])-$($spec[1])"
        $targets = @([pscustomobject]@{ name = $spec[0]; kind = @('lib'); src_path = (Join-Path $root 'src\lib.rs') })
        if ($GitTest -and $spec[0] -ceq 'probe_git') { $targets += [pscustomobject]@{ name = 'probe'; kind = @('test'); src_path = (Join-Path $root 'tests\probe.rs') } }
        $packages += [pscustomobject]@{ id = "$($spec[2])#$($spec[0])@$($spec[1])"; name = $spec[0]; version = $spec[1]; source = $spec[2]; manifest_path = (Join-Path $root 'Cargo.toml'); targets = $targets }
    }
    return [pscustomobject]@{ Packages = $packages; Ids = [string[]]@($member.id) }
}

function Test-VendorCases {
    # Read-CargoLock and Get-VendorSource.
    $problems = New-Object 'Collections.Generic.List[string]'
    $locked = @(Read-CargoLock $script:VendorLock $problems)
    $git = Get-VendorSource $script:VendorGit
    $branch = Get-VendorSource 'git+https://example.invalid/b.git?branch=main#0123456789abcdef0123456789abcdef01234567'
    Record 'vendor-lock-and-sources-read' ($problems.Count -eq 0 -and $locked.Count -eq 3 -and $locked[0].Source -ceq '' -and $locked[1].Source -ceq $script:VendorGit -and
        $null -eq $locked[1].Checksum -and $locked[2].Checksum -ceq $script:VendorSum -and (Get-VendorSource $locked[2].Source).Kind -ceq 'registry' -and
        $git.Kind -ceq 'git' -and $git.Key -ceq "git+https://example.invalid/probe.git?rev=$($script:VendorCommit)" -and $git.Spec -ceq 'rev' -and
        $branch.Key -ceq 'git+https://example.invalid/b.git?branch=main' -and $null -eq (Get-VendorSource 'registry+https://example.invalid/index') -and
        $null -eq (Get-VendorSource 'sparse+https://index.crates.io/')) "problems $($problems -join ' | '); packages $($locked.Count); git $($git.Key)"
    Record 'vendor-config-is-the-text' ([string]::Equals((Format-VendorConfig @($git, $git) 'vendor'), $script:VendorConfig, [StringComparison]::Ordinal) -and
        [string]::Equals((Format-VendorConfig @() 'vendor'), $script:FixtureCargoConfig, [StringComparison]::Ordinal)) 'Format-VendorConfig differs from the text written out by hand'

    # .cargo-checksum.json: the one form, read back; any other text is no form.
    $sum = 'e' * 64
    $text = '{"files":{"a\"b":"' + $sum + '","src/lib.rs":"' + $script:EmptySha + '"},"links":{"LICENSE":"LICENSE-ROOT"},"package":"' + $script:VendorSum + '"}'
    $read = Read-VendorChecksum $text
    $files = New-Object 'Collections.Generic.SortedDictionary[string,string]' ([StringComparer]::Ordinal)
    $files['src/lib.rs'] = $script:EmptySha
    $files['a"b'] = $sum
    $links = New-Object 'Collections.Generic.SortedDictionary[string,string]' ([StringComparer]::Ordinal)
    $links['LICENSE'] = 'LICENSE-ROOT'
    Record 'vendor-checksum-form-round-trip' ($null -ne $read -and $read.Files.Count -eq 2 -and $read.Files['a"b'] -ceq $sum -and $read.Links['LICENSE'] -ceq 'LICENSE-ROOT' -and
        $read.Package -ceq $script:VendorSum -and [string]::Equals((Format-VendorChecksum $files $links $script:VendorSum), $text, [StringComparison]::Ordinal) -and
        [string]::Equals((Format-VendorChecksum $files @{} $null), ('{"files":{"a\"b":"' + $sum + '","src/lib.rs":"' + $script:EmptySha + '"},"package":null}'), [StringComparison]::Ordinal)) (
        "read: $($null -ne $read); formatted: $(Format-VendorChecksum $files $links $script:VendorSum)")
    $others = @(
        $text.Replace('":"', '": "'), ($text + "`n"), $text.Replace($sum, $sum.ToUpperInvariant()),
        ('{"files":{"src/lib.rs":"' + $script:EmptySha + '","a\"b":"' + $sum + '"},"package":null}'),
        ('{"files":{"a":"' + $sum + '","a":"' + $sum + '"},"package":null}'), ('{"package":null,"files":{}}'),
        ('{"$comment":"x","files":{},"package":null}'), ('{"files":{"a":"' + $sum.Substring(1) + '"},"package":null}'))
    $accepted = @($others | Where-Object { $null -ne (Read-VendorChecksum $_) })
    Record 'vendor-checksum-other-texts-are-no-form' ($accepted.Count -eq 0) "accepted: $(Format-Items $accepted)"

    # The check on a tree as the script leaves it, then each departure from it.
    $check = Get-VendorCheck (New-VendorTree 'accepts')
    Record 'vendor-check-accepts-the-layout' ($check.Problems.Count -eq 0 -and @($check.Result.Packages).Count -eq 2 -and @($check.Result.Git).Count -eq 1 -and
        $check.Result.Files -eq 6 -and @($check.Result.Packages | Where-Object { $_.Name -ceq 'probe_git' })[0].Links['LICENSE'] -ceq 'LICENSE-ROOT') "problems: $($check.Problems -join ' | '); files $($check.Result.Files)"
    $cases = @(
        [pscustomobject]@{ Name = 'one-byte-changed'; Hidden = @(); Change = { param($d) Edit-FixtureText (Join-Path $d 'vendor\probe_mit-0.0.1\src\lib.rs') '    1' '    2' }
            Patterns = @('vendor/probe_mit-0\.0\.1/src/lib\.rs does not have the bytes its \.cargo-checksum\.json lists \(SHA-256 [0-9a-f]{64}, listed [0-9a-f]{64}\)') }
        [pscustomobject]@{ Name = 'package-missing'; Hidden = @(); Change = { param($d) [IO.Directory]::Delete((Join-Path $d 'vendor\probe_mit-0.0.1'), $true) }
            Patterns = @('vendor/probe_mit-0\.0\.1/ is missing: Cargo\.lock names probe_mit 0\.0\.1 \(crates\.io\); run tools\\vendor\.ps1') }
        [pscustomobject]@{ Name = 'folder-more'; Hidden = @(); Change = { param($d) Write-Text (Join-Path $d 'vendor\stray-1.0.0\Cargo.toml') "[package]`n" }
            Patterns = @('vendor/stray-1\.0\.0/ is no package of Cargo\.lock: tools\\vendor\.ps1 removes it') }
        [pscustomobject]@{ Name = 'root-file-more'; Hidden = @(); Change = { param($d) Write-Text (Join-Path $d 'vendor\README.md') "x`n" }
            Patterns = @('vendor/README\.md is no file tools\\vendor\.ps1 writes') }
        [pscustomobject]@{ Name = 'file-not-listed'; Hidden = @(); Change = { param($d) Write-Text (Join-Path $d 'vendor\probe_mit-0.0.1\src\more.rs') "x`n" }
            Patterns = @('vendor/probe_mit-0\.0\.1/src/more\.rs is not listed in its \.cargo-checksum\.json') }
        [pscustomobject]@{ Name = 'listed-file-missing'; Hidden = @(); Change = { param($d) [IO.File]::Delete((Join-Path $d 'vendor\probe_git-0.2.0\src\lib.rs')) }
            Patterns = @('vendor/probe_git-0\.2\.0/src/lib\.rs is listed in its \.cargo-checksum\.json and is not in the tree') }
        [pscustomobject]@{ Name = 'package-checksum'; Hidden = @(); Change = { param($d) Write-FixturePackage $d 'probe_mit-0.0.1' $script:VendorMit ('2' * 64) }
            Patterns = @("vendor/probe_mit-0\.0\.1/\.cargo-checksum\.json gives the package checksum $('2' * 64); Cargo\.lock has $($script:VendorSum) for probe_mit 0\.0\.1") }
        [pscustomobject]@{ Name = 'not-the-form'; Hidden = @(); Change = { param($d) Edit-FixtureText (Join-Path $d 'vendor\probe_mit-0.0.1\.cargo-checksum.json') '{"files":{' '{ "files":{' }
            Patterns = @('vendor/probe_mit-0\.0\.1/\.cargo-checksum\.json is not in the form tools\\vendor\.ps1 writes') }
        [pscustomobject]@{ Name = 'links-of-a-crates-io-package'; Hidden = @(); Change = { param($d) Write-FixturePackage $d 'probe_mit-0.0.1' $script:VendorMit $script:VendorSum @{ 'LICENSE' = 'LICENSE-ROOT' } }
            Patterns = @('vendor/probe_mit-0\.0\.1/\.cargo-checksum\.json records LICENSE as a symbolic link of git, and probe_mit 0\.0\.1 does not come from a git source') }
        [pscustomobject]@{ Name = 'git-rules-file'; Hidden = @(); Change = { param($d) $files = [ordered]@{}; foreach ($k in $script:VendorMit.Keys) { $files[$k] = $script:VendorMit[$k] }; $files['.gitattributes'] = "* text`n"; Write-FixturePackage $d 'probe_mit-0.0.1' $files $script:VendorSum }
            Patterns = @('vendor/probe_mit-0\.0\.1/\.gitattributes would be read by git as rules for the files beside it') }
        [pscustomobject]@{ Name = 'hidden-by-git'; Hidden = @('vendor/probe_mit-0.0.1/LICENSE'); Change = { param($d) }
            Patterns = @('vendor/probe_mit-0\.0\.1/LICENSE is on disk, and git does not list it \(an ignore rule hides it\)') }
        [pscustomobject]@{ Name = 'ignore-missing'; Hidden = @(); Change = { param($d) [IO.File]::Delete((Join-Path $d 'vendor\.gitignore')) }
            Patterns = @('vendor/\.gitignore is missing: run tools\\vendor\.ps1') }
        [pscustomobject]@{ Name = 'config-missing'; Hidden = @(); Change = { param($d) [IO.File]::Delete((Join-Path $d '.cargo\config.toml')) }
            Patterns = @('\.cargo/config\.toml is missing: run tools\\vendor\.ps1') }
        [pscustomobject]@{ Name = 'config-without-the-git-source'; Hidden = @(); Change = { param($d) Write-Text (Join-Path $d '.cargo\config.toml') $script:FixtureCargoConfig }
            Patterns = @('\.cargo/config\.toml is not the text tools\\vendor\.ps1 writes for the sources of Cargo\.lock') }
        [pscustomobject]@{ Name = 'link-refused'; Hidden = @(); Change = { param($d) Write-Text (Join-Path $script:Root 'vendor\outside\x.txt') "x`n"; [void](New-Item -ItemType Junction -Path (Join-Path $d 'vendor\probe_mit-0.0.1\linked') -Target (Join-Path $script:Root 'vendor\outside')) }
            Patterns = @('vendor/probe_mit-0\.0\.1/linked is a link; vendor/ holds no link') }
    )
    foreach ($case in $cases) {
        $dir = New-VendorTree $case.Name
        & $case.Change $dir
        Assert-AppProblems "vendor-check-$($case.Name)" (Get-VendorCheck $dir $case.Hidden) $case.Patterns
    }

    # What cargo reads there: a package the build compiles keeps its sources, any other only its
    # manifest and empty stand-ins (Test-VendorShape, with what cargo metadata and cargo tree say).
    $shapeCases = @(
        [pscustomobject]@{ Name = 'accepts-the-layout'; Change = { param($d) }; Patterns = @() }
        [pscustomobject]@{ Name = 'code-of-a-package-not-built'; Change = { param($d) Write-FixturePackage $d 'probe_git-0.2.0' ([ordered]@{ 'Cargo.toml' = $script:VendorGitFiles['Cargo.toml']; 'src/lib.rs' = "pub fn x() {}`n" }) '' }
            Patterns = @('vendor/probe_git-0\.2\.0/src/lib\.rs is not empty: probe_git 0\.2\.0 is not compiled by the build of the workspace for x86_64-pc-windows-msvc') }
        [pscustomobject]@{ Name = 'file-more-of-a-package-not-built'; Change = { param($d) Write-FixturePackage $d 'probe_git-0.2.0' ([ordered]@{ 'Cargo.toml' = $script:VendorGitFiles['Cargo.toml']; 'LICENSE' = 'x'; 'src/lib.rs' = '' }) '' }
            Patterns = @('vendor/probe_git-0\.2\.0/LICENSE is more than tools\\vendor\.ps1 keeps of probe_git 0\.2\.0, which the build of the workspace for x86_64-pc-windows-msvc does not compile') }
        [pscustomobject]@{ Name = 'stand-in-missing'; Change = { param($d) Write-FixturePackage $d 'probe_git-0.2.0' ([ordered]@{ 'Cargo.toml' = $script:VendorGitFiles['Cargo.toml'] }) '' }
            Patterns = @('vendor/probe_git-0\.2\.0/src/lib\.rs is missing: probe_git 0\.2\.0 keeps the source of its lib target probe_git') }
        [pscustomobject]@{ Name = 'read-elsewhere'; Change = { param($d) }; Elsewhere = $true
            Patterns = @('cargo reads probe_mit 0\.0\.1 from .*elsewhere.*, not from vendor/probe_mit-0\.0\.1/ \(\.cargo/config\.toml\)') }
    )
    foreach ($case in $shapeCases) {
        $dir = New-VendorTree "shape-$($case.Name)" -GitManifestOnly
        & $case.Change $dir
        $check = Get-VendorCheck $dir
        $base = 'vendor'
        if ($case.PSObject.Properties['Elsewhere']) { $base = 'elsewhere' }
        $metadata = New-VendorMetadata $dir $base $false
        $problems = New-Object 'Collections.Generic.List[string]'
        $shape = Test-VendorShape $dir $check.Result $metadata.Packages $metadata.Ids @('hbs_text v0.1.0 (C:\fixture\crates\hbs_text)', 'probe_mit v0.0.1') $problems
        if ($case.Patterns.Count -eq 0) {
            Record "vendor-shape-$($case.Name)" ($check.Problems.Count -eq 0 -and $problems.Count -eq 0 -and $shape.Built -eq 1 -and $shape.Manifests -eq 1 -and $shape.StandIns -eq 1) (
                "check: $($check.Problems -join ' | '); shape: $($problems -join ' | '); built $($shape.Built), manifests $($shape.Manifests), stand-ins $($shape.StandIns)")
        } else {
            Assert-AppProblems "vendor-shape-$($case.Name)" ([pscustomobject]@{ Problems = @($check.Problems) + @($problems.ToArray()) }) $case.Patterns
        }
    }

    # The script's composition (Get-VendorContent) on a hand-made cargo vendor output: probe_mit,
    # which the build compiles, keeps every file; probe_git, which it does not, its manifest and an
    # empty stand-in for each target. Written with Write-ThirdParty, the check accepts it; a second
    # writing changes nothing.
    $compose = Join-Path $script:Root 'vendor\compose'
    $cargoDir = Join-Path $compose 'cargo'
    foreach ($pair in @(@('probe_mit-0.0.1', $script:VendorMit), @('probe_git-0.2.0', $script:VendorGitFiles))) {
        foreach ($path in $pair[1].Keys) { Write-Text (Join-Path $cargoDir "$($pair[0])\$($path.Replace('/', '\'))") $pair[1][$path] }
        Write-Text (Join-Path $cargoDir "$($pair[0])\.cargo-checksum.json") '{"$comment":"cargo vendor wrote its own; the script writes it anew","files":{},"package":null}'
    }
    Write-Text (Join-Path $cargoDir 'probe_git-0.2.0\tests\probe.rs') "#[test]`nfn probe() {}`n"
    $problems = New-Object 'Collections.Generic.List[string]'
    $metadata = New-VendorMetadata $compose 'cargo' $true
    $origins = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::Ordinal)
    $content = Get-VendorContent $cargoDir @(Read-CargoLock $script:VendorLock $problems) $metadata.Packages $metadata.Ids @('probe_mit v0.0.1') $origins $problems
    $tree = Join-Path $compose 'tree'
    Write-Text (Join-Path $tree '.cargo\config.toml') $script:VendorConfig
    $first = Write-ThirdParty $tree 'vendor' $content.Files
    $second = Write-ThirdParty $tree 'vendor' $content.Files
    $check = Get-VendorCheck $tree
    $shapeProblems = New-Object 'Collections.Generic.List[string]'
    $treeMetadata = New-VendorMetadata $tree 'vendor' $true
    $shape = Test-VendorShape $tree $check.Result $treeMetadata.Packages $treeMetadata.Ids @('probe_mit v0.0.1') $shapeProblems
    $gitFiles = @(Get-FolderFiles (Join-Path $tree 'vendor\probe_git-0.2.0'))
    Record 'vendor-script-writes-what-the-check-accepts' ($problems.Count -eq 0 -and $check.Problems.Count -eq 0 -and $shapeProblems.Count -eq 0 -and $content.Built -eq 1 -and
        $content.Manifests -eq 1 -and $content.StandIns -eq 2 -and $second.Written -eq 0 -and $second.Removed -eq 0 -and $first.Written -eq $content.Files.Count) (
        "compose: $($problems -join ' | '); check: $($check.Problems -join ' | '); shape: $($shapeProblems -join ' | '); built $($content.Built), manifests $($content.Manifests), stand-ins $($content.StandIns); written $($first.Written) then $($second.Written)")
    Record 'vendor-script-keeps-no-code-of-a-package-not-built' ((Test-SameList $gitFiles @('.cargo-checksum.json', 'Cargo.toml', 'src/lib.rs', 'tests/probe.rs')) -and
        (New-Object IO.FileInfo (Join-Path $tree 'vendor\probe_git-0.2.0\src\lib.rs')).Length -eq 0 -and (New-Object IO.FileInfo (Join-Path $tree 'vendor\probe_git-0.2.0\tests\probe.rs')).Length -eq 0 -and
        [IO.File]::ReadAllText((Join-Path $tree 'vendor\probe_mit-0.0.1\src\lib.rs')) -ceq $script:VendorMit['src/lib.rs']) "probe_git holds $(Format-Items $gitFiles)"

    # A symbolic link of git in cargo's checkout of a git source (Get-LinkedBytes): on Windows the
    # checkout holds the link's text; the script takes the bytes of the file it names in the same
    # commit and that file's repository path, and names a link to no file of the commit.
    $repo = Join-Path $script:Root 'vendor\git-source'
    New-FixtureRepo $repo
    [void](Invoke-FixtureGit $repo @('config', 'core.symlinks', 'false'))
    Write-Text (Join-Path $repo 'LICENSE-ROOT') "Fixture root license text.`n"
    Write-Text (Join-Path $repo 'pkg\Cargo.toml') "[package]`nname = `"probe_git`"`n"
    [void](Invoke-FixtureGit $repo @('add', 'LICENSE-ROOT', 'pkg/Cargo.toml'))
    foreach ($link in @(@('pkg/LICENSE', '../LICENSE-ROOT'), @('pkg/LICENSE-BROKEN', '../NOPE'))) {
        [IO.File]::WriteAllText((Join-Path $repo $link[0].Replace('/', '\')), $link[1], [Text.Encoding]::ASCII)
        $blob = (Invoke-FixtureGit $repo @('hash-object', '-w', $link[0])).Trim()
        [void](Invoke-FixtureGit $repo @('update-index', '--add', '--cacheinfo', "120000,$blob,$($link[0])"))
    }
    [void](Invoke-FixtureGit $repo @('commit', '-q', '-m', 'a package with links of git'))
    $problems = New-Object 'Collections.Generic.List[string]'
    $linked = Get-LinkedBytes (Join-Path $repo 'pkg') @('Cargo.toml', 'LICENSE', 'LICENSE-BROKEN') $problems
    $want = [IO.File]::ReadAllBytes((Join-Path $repo 'LICENSE-ROOT'))
    Record 'vendor-script-takes-the-file-a-git-link-names' ($linked.Count -eq 1 -and $linked.ContainsKey('LICENSE') -and $linked['LICENSE'].Target -ceq 'LICENSE-ROOT' -and
        [Convert]::ToBase64String([byte[]]$linked['LICENSE'].Bytes) -ceq [Convert]::ToBase64String($want) -and $problems.Count -eq 1 -and
        $problems[0] -match 'pkg/LICENSE-BROKEN in .* is a symbolic link in git to NOPE, which is not a file of the same commit') "linked $(Format-Items @($linked.Keys)); problems: $($problems -join ' | ')"

    # The repository: vendor\ and .cargo\config.toml are what the script writes, as far as the check
    # sees without cargo (the gate's vendor stage adds what cargo reads there).
    $listed = Invoke-Native 'git' @('-C', $script:Repo, 'ls-files', '-z', '--cached', '--others', '--exclude-standard', '--', 'vendor') ''
    $repoFiles = @($listed.Text.Split([char]0) | Where-Object { $_.Length -gt 0 -and [IO.File]::Exists((Join-Path $script:Repo $_)) })
    $problems = New-Object 'Collections.Generic.List[string]'
    $result = Test-VendorFiles $script:Repo ([IO.File]::ReadAllText((Join-Path $script:Repo 'Cargo.lock'))) ([string[]]$repoFiles) ([IO.File]::ReadAllText((Join-Path $script:Repo '.cargo\config.toml'))) $problems
    Record 'vendor-repository-holds-what-the-script-writes' ($listed.Code -eq 0 -and $problems.Count -eq 0 -and @($result.Packages).Count -gt 0 -and $result.Files -gt 0) (
        "problems: $(@($problems | Select-Object -First 5) -join ' | '); packages $(@($result.Packages).Count), files $($result.Files)")

    $run = Invoke-PsFile (Join-Path $script:Repo 'tools\vendor.ps1') @('now') $script:Repo @{} 'vendor-argument.log'
    Record 'vendor-script-takes-no-argument' ($run.Code -eq 2 -and $run.Text.TrimEnd() -ceq '[vendor] REFUSED: tools\vendor.ps1 takes no argument.') "exit $($run.Code): $($run.Text)"
}

function Test-VendorGateCases {
    # The gate's vendor stage on a fixture workspace (J98, acceptance 2): vendor\ as tools\vendor.ps1
    # lays it out passes the whole core gate; one changed byte, a package taken out, code in a
    # package the build does not compile, a .cargo\config.toml that is not the script's text, and a
    # change below vendor\ that the scope does not name with its own entry each fail. probe_mit is a
    # normal dependency of hbs_wire on every target, so its sources stay; probe_unix one on unix
    # targets only, so it keeps its manifest and an empty stand-in for its library.
    $dir = New-Case 'vendor'
    $mit = [ordered]@{ 'Cargo.toml' = "[package]`nname = `"probe_mit`"`nversion = `"0.0.0`"`nedition = `"2024`"`nlicense = `"MIT`"`n"; 'LICENSE' = "Fixture MIT text.`n"
        'src/lib.rs' = "//! Synthetic external crate.`npub fn probe() -> usize {`n    1`n}`n" }
    $unix = [ordered]@{ 'Cargo.toml' = "[package]`nname = `"probe_unix`"`nversion = `"0.0.0`"`nedition = `"2024`"`nlicense = `"MIT`"`n`n[lib]`npath = `"src/lib.rs`"`n"; 'src/lib.rs' = '' }
    Write-FixturePackage $dir 'probe_mit-0.0.0' $mit ''
    Write-FixturePackage $dir 'probe_unix-0.0.0' $unix ''
    Write-Text (Join-Path $dir 'vendor\.gitignore') $script:FixtureVendorIgnore
    Write-CrateManifest $dir 'hbs_wire' @('hbs_text', 'probe_mit') "`n[target.'cfg(unix)'.dependencies]`nprobe_unix = `"=0.0.0`"`n"
    $manifest = Join-Path $dir 'crates\hbs_wire\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('probe_mit = { path = "../probe_mit" }', 'probe_mit = "=0.0.0"'))
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $scope = Write-Scope $dir @('path vendor/**') -Permissive
    Assert-GatePass 'vendor-stage-passes' (Invoke-FixtureGate 'vendor-stage-passes' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        ('\[gate\] Vendored sources: vendor/ holds the 2 external package\(s\) of Cargo\.lock \(2 from crates\.io, 0 from 0 git source\(s\)\): 1 with their sources \(what a build of the ' +
            'workspace compiles for x86_64-pc-windows-msvc: normal, build and dev dependencies, all features\), 1 with their manifest and 1 empty stand-in\(s\)'),
        '\[gate\] Note: workspace-wide files changed \(.*file\(s\) below vendor/\)')

    $lib = Join-Path $dir 'vendor\probe_mit-0.0.0\src\lib.rs'
    Edit-FixtureText $lib '    1' '    2'
    Assert-GateFail 'vendor-stage-one-byte-changed' (Invoke-FixtureGate 'vendor-stage-one-byte-changed' $dir @('-Mode', 'core', '-Scope', $scope)) 'vendor' @(
        'vendor/probe_mit-0\.0\.0/src/lib\.rs does not have the bytes its \.cargo-checksum\.json lists')
    Edit-FixtureText $lib '    2' '    1'

    $aside = Join-Path $script:Root ('vendor-aside' + $script:RunTag)
    [IO.Directory]::Move((Join-Path $dir 'vendor\probe_mit-0.0.0'), $aside)
    Assert-GateFail 'vendor-stage-package-missing' (Invoke-FixtureGate 'vendor-stage-package-missing' $dir @('-Mode', 'core', '-Scope', $scope)) 'vendor' @(
        'vendor/probe_mit-0\.0\.0/ is missing: Cargo\.lock names probe_mit 0\.0\.0 \(crates\.io\); run tools\\vendor\.ps1')
    [IO.Directory]::Move($aside, (Join-Path $dir 'vendor\probe_mit-0.0.0'))

    Write-FixturePackage $dir 'probe_unix-0.0.0' ([ordered]@{ 'Cargo.toml' = $unix['Cargo.toml']; 'src/lib.rs' = "pub fn unix() {}`n" }) ''
    Assert-GateFail 'vendor-stage-code-of-a-package-not-built' (Invoke-FixtureGate 'vendor-stage-code-of-a-package-not-built' $dir @('-Mode', 'core', '-Scope', $scope)) 'vendor' @(
        'vendor/probe_unix-0\.0\.0/src/lib\.rs is not empty: probe_unix 0\.0\.0 is not compiled by the build of the workspace for x86_64-pc-windows-msvc')
    Write-FixturePackage $dir 'probe_unix-0.0.0' $unix ''

    $config = Join-Path $dir '.cargo\config.toml'
    Edit-FixtureText $config 'offline = true' 'offline = false'
    # (This scope names the changed .cargo/config.toml, a protected path, so that paths passes.)
    $configScope = Write-Scope $dir @('path vendor/**') -Permissive
    Assert-GateFail 'vendor-stage-config-not-the-text' (Invoke-FixtureGate 'vendor-stage-config-not-the-text' $dir @('-Mode', 'core', '-Scope', $configScope)) 'vendor' @(
        '\.cargo/config\.toml is not the text tools\\vendor\.ps1 writes for the sources of Cargo\.lock')
    Edit-FixtureText $config 'offline = false' 'offline = true'

    $wide = Write-Scope $dir @() -Permissive
    Assert-GateFailBoth 'paths-vendor-needs-its-own-entry' $dir @('-Mode', 'core', '-Scope', $wide) 'paths' @(
        "protected path not authorized: vendor/probe_mit-0\.0\.0/Cargo\.toml is below vendor/, which needs the scope entry 'path vendor/\*\*' itself")
}

# ---- gate cases -----------------------------------------------------------------------------

function Test-ListCases {
    # The cases whose fixtures or expected output involve the policy lists (names.json,
    # wire-fields.txt, wire-keys.txt, layers.json and the clippy configuration) and that stop
    # before the dependencies stage. They run once on the template from the repository and once
    # on a template from a source with other lists (New-OtherListsSource), and pass both times.
    $names = $script:FixtureNames

    # paths
    $dir = New-Case 'paths'
    Write-Text (Join-Path $dir 'notes.txt') "untracked note`n"
    Add-Text (Join-Path $dir 'crates\hbs_text\Cargo.toml') "# changed manifest`n"
    Write-Text (Join-Path $dir 'ops\new.ps1') "# new protected script`n"
    Write-Text (Join-Path $dir 'docs\committed.md') "committed after base`n"
    Write-Text (Join-Path $dir ('docs\' + $names.Name + '-plan.md')) "plan`n"
    [void](Invoke-FixtureGit $dir @('add', 'docs/committed.md'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'after base'))
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_text/src/**', 'path ops/**')
    $result = Invoke-FixtureGate 'paths-outside-and-protected' $dir @('-Mode', 'core', '-Scope', $scope)
    Test-SameThroughCmd 'paths-outside-and-protected' $result $dir @('-Mode', 'core', '-Scope', $scope) -Masked
    Assert-GateFail 'paths-outside-and-protected' $result 'paths' @(
        'outside scope: notes\.txt', 'outside scope: docs/committed\.md',
        "protected path not authorized: crates/hbs_text/Cargo\.toml needs an exact 'protected crates/hbs_text/Cargo\.toml' entry",
        'protected path not authorized: ops/new\.ps1 .*globs never cover protected paths')
    # A banned term in a file name is printed as '?' characters; the path still finds the file.
    Record 'paths-hide-banned-term-in-path' ($result.Text -notmatch [regex]::Escape($names.Name) -and
        $result.Text -match ('outside scope: docs/' + ('\?' * $names.Name.Length) + '-plan\.md')) 'the term was printed, or the masked path is missing'

    # layers: dependency direction, unknown crate, reach rule, pure external dependency, a path
    # package outside the workspace
    $dir = New-Case 'layers'
    Write-CrateManifest $dir 'hbs_script' @('hbs_text', 'hbs_catalog')
    Write-CrateManifest $dir 'hbs_files' @('hbs_link')
    Write-Text (Join-Path $dir 'crates\hbs_files\src\lib.rs') "//! Fixture.`npub fn files() -> usize {`n    hbs_link::field_len()`n}`n"
    Write-CrateManifest $dir 'hbs_extra' @()
    Write-Text (Join-Path $dir 'crates\hbs_extra\src\lib.rs') "//! Fixture.`npub fn extra() {}`n"
    Write-Text (Join-Path $dir 'extern\ext\Cargo.toml') "[package]`nname = `"probe_ext`"`nversion = `"0.0.0`"`nedition = `"2024`"`nlicense = `"MIT`"`n`n[workspace]`n"
    Write-Text (Join-Path $dir 'extern\ext\src\lib.rs') "//! Synthetic external crate.`n"
    Write-CrateManifest $dir 'hbs_text' @() "`n[dev-dependencies]`nprobe_ext = { path = `"../../extern/ext`" }`n"
    Add-Text (Join-Path $dir 'crates\hbs_text\Cargo.toml') "`n[build-dependencies]`nprobe_ext = { path = `"../../extern/ext`" }`n"
    Write-WorkspaceManifest $dir (@($script:Crates.Keys) + @('hbs_files', 'hbs_extra'))
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'layers-violations' (Invoke-FixtureGate 'layers-violations' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_script -> hbs_catalog \(normal\) is not allowed',
        'workspace crate hbs_extra is not in tools/policy/layers\.json',
        'hbs_link is linked only by hbs_cli: hbs_files -> hbs_link',
        'pure crate hbs_text has an external build dependency: probe_ext',
        'pure crate hbs_text has an external dev-dependency outside the policy list .*: probe_ext',
        'path package probe_ext \(extern/ext\) is not a workspace member; used by hbs_text')

    # API: pure crate through an alias, a module import, spawning outside hbs_rpc, an extern
    # block, device communication outside hbs_transport
    $dir = New-Case 'api'
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') "`nuse std::fs as f;`n`npub fn exists() -> bool {`n    f::metadata(`"x`").is_ok()`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_schema\src\lib.rs') "`nuse std::time as t;`n`npub fn later() -> t::Instant {`n    t::Instant::now()`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') ("`npub fn run() -> bool {`n    std::process::Command::new(`"x`").status().is_ok()`n}`n" +
        "`npub fn reach() -> bool {`n    std::net::TcpStream::connect(`"192.0.2.1:9`").is_ok()`n}`n" +
        "`nunsafe extern `"C`" {`n    fn system(command: *const u8) -> i32;`n}`n")
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`nuse std::process as p;`n`npub fn start() -> bool {`n    p::Command::new(`"x`").spawn().is_ok()`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'api-violations' (Invoke-FixtureGate 'api-violations' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_text: crates/hbs_text/src/lib\.rs:\d+: \[pure\] imports std::fs \(forbidden: std::fs\)',
        'hbs_schema: crates/hbs_schema/src/lib\.rs:\d+: \[pure\] imports module std::time',
        'hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: \[spawn\] uses std::process::Command::new',
        'hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: \[device\] uses std::net::TcpStream::connect',
        'hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: \[ffi\] extern block',
        'hbs_link: crates/hbs_link/src/lib\.rs:\d+: \[spawn\] uses std::process::Command::new')

    # API: a rule with testsFolder skip (the fixture's invoke-path, as the repository's) reads a
    # crate's src but not its tests folder, and not an excepted crate
    $dir = New-Case 'invoke'
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') "`npub fn open(call: hbs_wire::device::Invoke) {`n    call.into_parts()`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_rpc\tests\rpc.rs') "use hbs_wire::device::Invoke;`n`npub fn decodes(call: Invoke) {`n    call.into_parts();`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`npub mod device {`n    pub struct Invoke;`n`n    impl Invoke {`n        pub fn into_parts(self) {}`n    }`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'api-invoke-path' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'api-invoke-path' $result 'layers' @(
        'hbs_rpc: crates/hbs_rpc/src/lib\.rs:\d+: \[invoke-path\] uses hbs_wire::device::Invoke \(forbidden: hbs_wire::device::Invoke\)',
        'hbs_rpc: crates/hbs_rpc/src/lib\.rs:\d+: \[invoke-path\] forbidden identifier into_parts')
    Record 'api-invoke-path-skips-the-tests-folder' ($result.Text -notmatch 'crates/hbs_rpc/tests/' -and $result.Text -notmatch 'hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: \[invoke-path\]') (
        'the tests folder of hbs_rpc or the excepted crate hbs_wire was reported')
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    Write-Text $policyFile ([IO.File]::ReadAllText($policyFile).Replace('"testsFolder": "skip"', '"testsFolder": "sometimes"'))
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'api-tests-folder-mode-unknown' (Invoke-FixtureGate 'api-tests-folder-mode-unknown' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        "policy: api rule invoke-path has testsFolder 'sometimes'; it is 'skip' or 'scan'")

    # API: the one-text doors (the fixture's one-text-doors, as the repository's, package UXR-L3):
    # a door named by its path and through an alias of the type is refused outside the defining
    # crate and the named limit hbs_link; a tests folder is not read
    $dir = New-Case 'one-text-doors'
    Add-Text (Join-Path $dir 'crates\hbs_schema\src\lib.rs') ("`npub mod language {`n    pub struct LocalizedText;`n`n    impl LocalizedText {`n" +
        "        pub fn same(_text: String) -> Self {`n            LocalizedText`n        }`n    }`n}`n")
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`npub fn words() -> hbs_schema::language::LocalizedText {`n    hbs_schema::language::LocalizedText::same(String::new())`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_catalog\src\lib.rs') "`nuse hbs_schema::language::LocalizedText as Words;`n`npub fn said() -> Words {`n    Words::from(String::new())`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`npub fn kept() -> hbs_schema::language::LocalizedText {`n    hbs_schema::language::LocalizedText::same(String::new())`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_rpc\tests\rpc.rs') "#[test]`nfn hand_made() {`n    let _ = hbs_schema::language::LocalizedText::same(String::new());`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'api-one-text-doors' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'api-one-text-doors' $result 'layers' @(
        'hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: \[one-text-doors\] uses hbs_schema::language::LocalizedText::same \(forbidden: hbs_schema::language::LocalizedText::same\)',
        'hbs_catalog: crates/hbs_catalog/src/lib\.rs:\d+: \[one-text-doors\] uses hbs_schema::language::LocalizedText::from \(forbidden: hbs_schema::language::LocalizedText::from\)')
    Record 'api-one-text-doors-spares-the-limit-and-the-tests-folder' ($result.Text -notmatch 'hbs_link: crates/hbs_link/src/lib\.rs:\d+: \[one-text-doors\]' -and
        $result.Text -notmatch 'crates/hbs_rpc/tests/' -and $result.Text -notmatch 'hbs_schema: crates/hbs_schema/src/lib\.rs:\d+: \[one-text-doors\]') (
        'the named limit hbs_link, the defining crate hbs_schema or the tests folder of hbs_rpc was reported')

    # layers: one integration test target per crate (design 12 artifact policy); no crate is
    # exempt in the fixture policy
    $dir = New-Case 'integration-tests'
    Write-Text (Join-Path $dir 'crates\hbs_wire\tests\first.rs') "#[test]`nfn one() {}`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\tests\second.rs') "#[test]`nfn two() {}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'layers-two-integration-test-targets' (Invoke-FixtureGate 'layers-two-integration-test-targets' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_wire has 2 integration test targets \(first, second\); the artifact policy allows 1 per crate')

    # API: the six pure-crate bypass forms of the review, through the gate
    $dir = New-Case 'pure-bypass'
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') @'

// B1: precise capturing.
pub fn started() -> impl Sized + use<> {
    std::time::Instant::now()
}

// B2: a path right after a range operator.
pub fn pid() -> u32 {
    (..std::process::id()).end
}

// B3: the include macro under another name.
use std::include as inc;
inc!("extra.inc");

// B4: path attribute inside cfg_attr.
#[cfg_attr(all(), path = "hidden.inc")]
pub mod hidden;

// B5: a macro builds the alias; the root is followed by `!`.
macro_rules! alias {
    ($a:ident ! $b:ident) => {
        use $a::$b as fsys;
    };
}
alias!(std ! fs);
pub fn exists() -> bool {
    fsys::metadata("x").is_ok()
}

// B6: same with a leading dot.
macro_rules! imp {
    (. $a:ident) => {
        use $a as stdlib;
    };
}
imp!(.std);
pub fn cwd_known() -> bool {
    stdlib::env::current_dir().is_ok()
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_text\src\extra.inc') "pub fn read_all() -> bool {`n    std::fs::read(`"x`").is_ok()`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\src\hidden.inc') "pub fn spawn_thread() -> bool {`n    std::thread::spawn(|| ()).join().is_ok()`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_text/src/**')
    Assert-GateFail 'api-pure-bypass-forms' (Invoke-FixtureGate 'api-pure-bypass-forms' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_text: crates/hbs_text/src/lib\.rs:\d+: \[pure\] uses std::time::Instant::now',
        '\[pure\] uses std::process::id',
        '\[pure\] imports std::include \(forbidden',
        '\[pure\] attribute #\[path\]',
        '\[sources\] #\[path\] names "hidden\.inc"',
        '(?s)\[pure\] module path std is not followed by an item.*\[pure\] module path std is not followed by an item')

    # clippy configuration files
    $dir = New-Case 'clippy-config'
    Remove-Item -LiteralPath (Join-Path $dir 'crates\hbs_rpc\clippy.toml')
    Remove-Item -LiteralPath (Join-Path $dir 'crates\hbs_schema\clippy.toml')
    Copy-Item -LiteralPath (Join-Path $dir 'clippy.toml') -Destination (Join-Path $dir 'crates\hbs_text\clippy.toml') -Force
    Copy-Item -LiteralPath (Join-Path $dir 'clippy.toml') -Destination (Join-Path $dir 'crates\hbs_wire\clippy.toml')
    $template = Join-Path $dir 'tools\policy\clippy-pure.toml'
    Write-Text $template ((@([IO.File]::ReadAllText($template) -split "`n") | Where-Object { $_ -notmatch 'std::process::Command::status' }) -join "`n")
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'clippy-config-files' (Invoke-FixtureGate 'clippy-config-files' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_rpc may spawn processes, so crates/hbs_rpc/clippy\.toml must exist',
        'hbs_schema is pure, so crates/hbs_schema/clippy\.toml must exist',
        'crates/hbs_text/clippy\.toml must equal tools/policy/clippy-pure\.toml',
        'unexpected clippy configuration crates/hbs_wire/clippy\.toml',
        'the pure-ban block lacks the spawn-ban entry \{ path = "std::process::Command::status"')
    $dir = New-Case 'clippy-empty-ban'
    $root = Join-Path $dir 'clippy.toml'
    $kept = @(); $inside = $false
    foreach ($line in ([IO.File]::ReadAllText($root) -split "`n")) {
        if ($line -match '^# END spawn-ban') { $inside = $false }
        if (-not $inside) { $kept += $line }
        if ($line -match '^# BEGIN spawn-ban') { $inside = $true }
    }
    Write-Text $root ($kept -join "`n")
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'clippy-config-empty-spawn-ban' (Invoke-FixtureGate 'clippy-config-empty-spawn-ban' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'the spawn-ban block of clippy\.toml lists no entries')

    # scans
    $dir = New-Case 'scans'
    $mixed = $names.Name.Substring(0, 1).ToUpperInvariant() + $names.Name.Substring(1, 2) + $names.Name.Substring(3).ToUpperInvariant()
    Write-Text (Join-Path $dir 'docs\note.md') ("Mentions $mixed here.`n")
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') "`npub struct $($names.Identifier);`n"
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`npub const FIELD: &str = `"probe_field`";`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`n// AC1: probe cite 04 section 6.`npub const CITED: u8 = 1;`n"
    Write-Text (Join-Path $dir 'docs\env.md') ('Paths: C:' + '\Users\' + 'someone' + '\work and D:\x\' + 'App' + 'Data\Local' + "\y`n")
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'scans-names-wire-private' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'scans-names-wire-private' $result 'scans' @(
        'names: docs/note\.md:1: banned term', "names: crates/hbs_text/src/lib\.rs:\d+: banned term \($($names.IdentifierWhy)\)",
        "names: crates/hbs_wire/src/lib\.rs:\d+: banned term \($($names.CitationWhy)\)",
        'wire: crates/hbs_link/src/lib\.rs:\d+: wire field name', 'private: docs/env\.md:1: user-profile path', 'private: docs/env\.md:1: AppData path')
    Record 'scans-wire-allowed-in-hbs_wire' ($result.Text -notmatch 'wire: crates/hbs_wire') 'hbs_wire was flagged'
    Record 'scans-do-not-print-terms' ($result.Text -notmatch [regex]::Escape($names.Name) -and $result.Text -notmatch 'someone') 'a banned term or private name was printed'

    # scans: text in other encodings, binary files, text files that cannot be read, terms of
    # several words split by other white space, and a banned term in a file name
    $dir = New-Case 'scans-text'
    foreach ($folder in @('docs', 'assets')) { [void][IO.Directory]::CreateDirectory((Join-Path $dir $folder)) }
    $private = 'C:' + '\Users\' + 'someone' + '\work'
    $content = "Mentions $($names.Name) here.`nPath $private`n"
    # What Windows PowerShell 5.1 writes for '>' and Out-File: UTF-16 LE with a byte order mark.
    $content | Out-File -LiteralPath (Join-Path $dir 'docs\utf16le.md') -Encoding Unicode
    [IO.File]::WriteAllText((Join-Path $dir 'docs\utf16be.md'), $content, [Text.Encoding]::BigEndianUnicode)
    [IO.File]::WriteAllText((Join-Path $dir 'docs\utf8bom.md'), $content, (New-Object Text.UTF8Encoding($true)))
    [IO.File]::WriteAllBytes((Join-Path $dir 'docs\broken16.txt'), [byte[]](0xFF, 0xFE, 0x41, 0x00, 0x00, 0xD8, 0x42, 0x00))
    [IO.File]::WriteAllBytes((Join-Path $dir 'docs\latin1.txt'), [byte[]](0x63, 0x61, 0x66, 0xE9, 0x0A))
    # UTF-16 LE without a byte order mark and without a NUL byte (three Hangul syllables): not
    # binary, so read as UTF-8, which it is not.
    [IO.File]::WriteAllBytes((Join-Path $dir 'docs\nonul16.txt'), [byte[]](0x5C, 0xD5, 0x6D, 0xAD, 0xB4, 0xC5))
    # The same without a NUL byte, but valid UTF-8 by chance (three U+ACC3 syllables): read as
    # UTF-8 text (three U+00EC characters), so it is counted as text and passes.
    [IO.File]::WriteAllBytes((Join-Path $dir 'docs\utf8like16.txt'), [byte[]](0xC3, 0xAC, 0xC3, 0xAC, 0xC3, 0xAC))
    [IO.File]::WriteAllBytes((Join-Path $dir 'docs\huge.log'), [Text.Encoding]::ASCII.GetBytes((New-Object string ([char]'a', (8MB + 1)))))
    # Binary files: no byte order mark and a NUL byte anywhere. A font and an image header holding
    # the same text, and UTF-16 without a byte order mark (not guessed as text), are not read.
    $nameBytes = $script:Utf8.GetBytes($names.Name + ' ' + $private)
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\nobom16.txt'), (New-Object Text.UnicodeEncoding($false, $false)).GetBytes($content))
    # NUL bytes at the end, in an odd length, and single NUL bytes among ASCII text (a string
    # table, a capture); a NUL byte only after 8000 bytes that are not UTF-8; and a NUL byte at
    # the end of a file over 8 MB.
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\nul-end.bin'), [byte[]](0x68, 0x65, 0x6C, 0x6C, 0x00, 0x00))
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\odd.bin'), [byte[]](0x61, 0x00, 0x00, 0x00, 0x62))
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\strings.bin'), [byte[]](0x61, 0x62, 0x63, 0x00, 0x64, 0x65, 0x66, 0x0A))
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\capture.log'), [byte[]]([Text.Encoding]::ASCII.GetBytes("STATUS 1`r`n") + [byte[]](0x00) + [Text.Encoding]::ASCII.GetBytes("VALUE 42`r`n")))
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\late-nul.bin'), [byte[]]((,0xE9 * 9000) + 0x00))
    $big = [Text.Encoding]::ASCII.GetBytes((New-Object string ([char]'a', (8MB + 2))))
    $big[$big.Length - 1] = 0
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\huge.bin'), $big)
    $big = $null
    $font = [byte[]](0x00, 0x01, 0x00, 0x00, 0x00, 0x0C, 0x00, 0x80, 0x00, 0x03, 0x00, 0x40) + $nameBytes + [byte[]](0x00, 0x00, 0x01, 0x10)
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\font.ttf'), $font)
    $image = [byte[]](0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52) + $nameBytes
    [IO.File]::WriteAllBytes((Join-Path $dir 'assets\image.png'), $image)
    # The term of two Hangul words written split by two spaces, a tab and a line break; and the
    # citation form (a regex) split by a line break.
    $words = $names.Phrase -split ' '
    Write-Text (Join-Path $dir 'docs\spaced.md') ("intro`n" + ($words -join '  ') + "`n" + ($words -join "`t") + "`n" + ($words -join "`n") + "`nsee the probe cite`n04 later`n")
    Write-Text (Join-Path $dir ('docs\' + $names.Name + '-notes.md')) "Mentions $($names.Name) again.`n"
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'scans-text' $dir @('-Mode', 'core', '-Scope', $scope)
    $hidden = '\?' * $names.Name.Length
    $why = [regex]::Escape($names.PhraseWhy)
    Assert-GateFail 'scans-text-encodings' $result 'scans' @(
        'names: docs/utf16le\.md:1: banned term', 'private: docs/utf16le\.md:2: user-profile path',
        'names: docs/utf16be\.md:1: banned term', 'private: docs/utf16be\.md:2: user-profile path',
        'names: docs/utf8bom\.md:1: banned term', 'private: docs/utf8bom\.md:2: user-profile path',
        'text: docs/broken16\.txt: starts with a UTF-16 LE byte order mark but is not valid UTF-16 LE',
        'text: docs/latin1\.txt: not valid UTF-8 and no byte order mark',
        'text: docs/nonul16\.txt: not valid UTF-8 and no byte order mark',
        'text: docs/huge\.log: text over 8 MB',
        '\(\d+ text, \d+ binary and not read, 4 unreadable\)')
    Record 'scans-text-binary-not-read' ($result.Text -notmatch 'assets/' -and $result.Text -match '\(\d+ text, 9 binary and not read, \d+ unreadable\)') (
        "expected 9 binary files and none reported; $([regex]::Match($result.Text, '\[gate\] Scans: [^\r\n]*').Value); assets lines: " +
        (@($result.Text -split '\r?\n' | Where-Object { $_ -match 'assets/' }) -join ' | '))
    # Neither binary (9 above) nor unreadable (4 above): read as text and not reported.
    Record 'scans-text-utf16-valid-as-utf8' ($result.Text -notmatch 'utf8like16') "docs/utf8like16.txt was reported: $(@($result.Text -split '\r?\n' | Where-Object { $_ -match 'utf8like16' }) -join ' | ')"
    Assert-GateFail 'scans-text-terms-across-white-space' $result 'scans' @(
        "names: docs/spaced\.md:2: banned term \($why\)", "names: docs/spaced\.md:3: banned term \($why\)", "names: docs/spaced\.md:4: banned term \($why\)",
        "names: docs/spaced\.md:$(4 + $words.Count): banned term \($($names.CitationWhy)\)")
    Assert-GateFail 'scans-text-term-in-path' $result 'scans' @(
        "names: docs/$hidden-notes\.md: file path contains a banned term", "names: docs/$hidden-notes\.md:1: banned term")
    Record 'scans-text-do-not-print-terms' ($result.Text -notmatch [regex]::Escape($names.Name) -and $result.Text -notmatch 'someone') 'a banned term or private name was printed'

    # scans: wire keys (wire-keys.txt) are refused only as JSON keys, outside hbs_wire and the
    # crates the list excepts (here hbs_rpc, as in the repository's list); wire-fields.txt still
    # applies in an excepted crate. The fixture's lists hold exactly the names counted below.
    $dir = New-Case 'wire-keys'
    Add-Text (Join-Path $dir 'tools\policy\wire-keys.txt') "except hbs_rpc`nid`ntype`nvalue`n"
    $keyed = @'
pub const BODY: &str = r#"{"id": 1, "type": "x"}"#;
pub const ESCAPED: &str = "{\"value\":2}";

macro_rules! keys {
    ($($k:literal : $v:expr),*) => {
        [$(($k, $v)),*]
    };
}

pub fn pairs() -> [(&'static str, u8); 1] {
    keys!("value": 1)
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_link\src\keyed.rs') $keyed
    Write-Text (Join-Path $dir 'crates\hbs_link\src\plain.rs') "pub const ID: &str = `"id`";`npub const KIND: &str = `"type`";`npub const QUOTED: &str = `"say \`"value\`" here`";`n"
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`npub mod keyed;`npub mod plain;`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\src\keyed.rs') $keyed
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`npub mod keyed;`n"
    Write-Text (Join-Path $dir 'crates\hbs_rpc\src\keyed.rs') $keyed
    Write-Text (Join-Path $dir 'crates\hbs_rpc\src\field.rs') "pub const FIELD: &str = `"probe_field`";`n"
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') "`npub mod field;`npub mod keyed;`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'scans-wire-keys' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'scans-wire-keys' $result 'scans' @(
        'wire: crates/hbs_link/src/keyed\.rs:1: wire field name "id" as a JSON key in a string literal outside crates/hbs_wire',
        'wire: crates/hbs_link/src/keyed\.rs:2: wire field name "value" as a JSON key in a string literal',
        "wire: crates/hbs_link/src/keyed\.rs:\d+: wire field name `"value`" as a JSON key \(a string literal followed by ':'\)",
        '1 wire field names and 3 wire key names \(as keys also allowed in hbs_rpc\)', '4 wire field\(s\) outside hbs_wire')
    Record 'scans-wire-keys-words-and-hbs_wire-pass' ($result.Text -notmatch 'wire: crates/hbs_link/src/plain\.rs' -and $result.Text -notmatch 'wire: crates/hbs_wire') 'a free word, a quote that is not a key, or hbs_wire was flagged'
    Assert-GateFail 'scans-wire-keys-except-crate' $result 'scans' @('wire: crates/hbs_rpc/src/field\.rs:1: wire field name "probe_field" in a string literal outside crates/hbs_wire')
    Record 'scans-wire-keys-except-crate-passes-keys' ($result.Text -notmatch 'wire: crates/hbs_rpc/src/keyed\.rs') 'a key in hbs_rpc, which the list excepts, was refused'

    # scans: a wire name list entry that can never match is refused, and so is an exception that
    # is not 'except <crate>' with a workspace crate, or that stands in wire-fields.txt
    $dir = New-Case 'wire-list'
    Add-Text (Join-Path $dir 'tools\policy\wire-keys.txt') "two words`n`"quoted`"`nexcept hbs_nothing`nexcept hbs_link hbs_text`n"
    Add-Text (Join-Path $dir 'tools\policy\wire-fields.txt') "except hbs_link`n"
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'scans-wire-list-entry' (Invoke-FixtureGate 'scans-wire-list-entry' $dir @('-Mode', 'core', '-Scope', $scope)) 'scans' @(
        "tools/policy/wire-keys\.txt line \d+: 'two words' is not a name", "tools/policy/wire-keys\.txt line \d+: '`"quoted`"' is not a name",
        "tools/policy/wire-keys\.txt line \d+: 'except hbs_nothing' names no workspace crate",
        "tools/policy/wire-keys\.txt line \d+: 'except hbs_link hbs_text' is not 'except <crate>'",
        "tools/policy/wire-fields\.txt line \d+: 'except hbs_link' is not a name",
        '5 wire name list problem\(s\)')

    # scans: paths are compared ordinally. U+00AD (soft hyphen) is ignored by culture-aware
    # comparison, so these names would pass for crates/hbs_wire/, names.json and .rs.
    $dir = New-Case 'ordinal'
    $soft = [string][char]0x00AD
    Write-Text (Join-Path $dir ('crates\hbs_wi' + $soft + 're\src\lib.rs')) "pub const FIELD: &str = `"probe_field`";`n"
    Write-Text (Join-Path $dir ('tools\policy\na' + $soft + 'mes.json')) "{ `"note`": `"$($names.Name)`" }`n"
    Write-Text (Join-Path $dir ('docs\notes.r' + $soft + 's')) ("const F: &str = `"probe_field`"; // " + $names.Marker + "`n")
    Write-Text (Join-Path $dir 'crates\hbs_link\src\upper.RS') "pub const FIELD: &str = `"probe_field`";`n"
    $scope = Write-Scope $dir @("base $script:Base", 'path **', ('protected tools/policy/na' + $soft + 'mes.json'))
    $result = Invoke-FixtureGate 'scans-ordinal' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'scans-ordinal-paths' $result 'scans' @(
        'wire: crates/hbs_wi\u00ADre/src/lib\.rs:1: wire field name "probe_field"',
        'names: tools/policy/na\u00ADmes\.json:1: banned term',
        'wire: crates/hbs_link/src/upper\.RS:1: wire field name "probe_field"')
    Record 'scans-ordinal-rs-extension' ($result.Text -notmatch 'docs/notes\.r' -and $result.Text -match "stage-stub marker $($names.Marker) found 0 time") (
        "docs/notes.r<U+00AD>s was read as Rust; $([regex]::Match($result.Text, '\[gate\] Scans: [^\r\n]*').Value)")

    # No folder is excepted (ACC-7.1): a CR byte in a source file, a stray clippy configuration,
    # and a banned term and a wire field name under legacy/ fail at the same stage, for the same
    # reasons, as the same files under attic/, a folder that no rule names.
    $folderCases = @(
        [pscustomobject]@{ Stage = 'format'; Files = [ordered]@{ 'old.rs' = $script:Utf8.GetBytes("pub fn old() {}`r`n") }
            Patterns = @('LF required; CR byte found: legacy/old\.rs', 'FAIL \[format\]: 1 source format problem\(s\)') }
        [pscustomobject]@{ Stage = 'layers'; Files = [ordered]@{ 'clippy.toml' = $script:Utf8.GetBytes("# stray clippy configuration`n") }
            Patterns = @('unexpected clippy configuration legacy/clippy\.toml', 'FAIL \[layers\]: 1 layer violation\(s\)') }
        [pscustomobject]@{ Stage = 'scans'; Files = [ordered]@{
                'notes.md' = $script:Utf8.GetBytes("Old $($names.Identifier) notes.`n")
                'old.rs' = $script:Utf8.GetBytes("pub const FIELD: &str = `"probe_field`";`n") }
            Patterns = @("names: legacy/notes\.md:1: banned term \($($names.IdentifierWhy)\)",
                'wire: legacy/old\.rs:1: wire field name "probe_field" in a string literal outside crates/hbs_wire',
                'FAIL \[scans\]: 1 banned name\(s\), 1 wire field\(s\) outside hbs_wire \(listed above\)') }
    )
    foreach ($case in $folderCases) {
        $failures = @{}
        foreach ($folder in @('legacy', 'attic')) {
            $dir = New-Case "folder-$($case.Stage)-$folder"
            foreach ($name in @($case.Files.Keys)) {
                $path = Join-Path $dir "$folder\$name"
                [void][IO.Directory]::CreateDirectory((Split-Path -Parent $path))
                [IO.File]::WriteAllBytes($path, [byte[]]$case.Files[$name])
            }
            $scope = Write-Scope $dir @() -Permissive
            $result = Invoke-FixtureGate "folder-$($case.Stage)-$folder" $dir @('-Mode', 'core', '-Scope', $scope)
            if ($folder -eq 'legacy') { Assert-GateFail "no-folder-exception-$($case.Stage)" $result $case.Stage $case.Patterns }
            # The failure line and the details above it, with the folder's name taken out.
            $failures[$folder] = @($result.Text -split '\r?\n' | Where-Object { $_.StartsWith('[gate] FAIL [') -or $_.StartsWith('[gate]   ') } |
                ForEach-Object { $_.Replace("$folder/", '<folder>/') }) -join "`n"
        }
        Record "no-folder-exception-$($case.Stage)-as-elsewhere" ($failures['legacy'].Length -gt 0 -and [string]::Equals($failures['legacy'], $failures['attic'], [StringComparison]::Ordinal)) (
            "expected the same failure under legacy/ and attic/; legacy/: $($failures['legacy']) || attic/: $($failures['attic'])")
    }

    # scans: the stage-stub marker fails at stage end (full-pass shows it passing otherwise), and
    # so does the subset marker outside its stage-end crates: in another crate and in a .rs file
    # of no crate, not in the stage-end crate
    $dir = New-Case 'stage-end'
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') ("`n/// Skeleton error.`n#[derive(Debug)]`npub enum Stub {`n    " + $names.Marker + ",`n}`n" +
        "`n/// Subset boundary.`n#[derive(Debug)]`npub enum Subset {`n    " + $names.Subset + ",`n}`n")
    Add-Text (Join-Path $dir "crates\$($names.SubsetCrate)\src\lib.rs") ("`n/// Subset boundary.`n#[derive(Debug)]`npub enum Subset {`n    " + $names.Subset + ",`n}`n")
    Write-Text (Join-Path $dir 'docs\sample.rs') ("// " + $names.Subset + "`n")
    Format-Case $dir
    $result = Invoke-FixtureGate 'full-stage-end-marker' $dir @('-Mode', 'full', '-StageEnd')
    Assert-GateFail 'full-stage-end-marker' $result 'scans' @(
        "stage-end: crates/hbs_text/src/lib\.rs:\d+: stage-stub marker $($names.Marker)")
    $subsetLine = Get-LineOf (Join-Path $dir 'crates\hbs_text\src\lib.rs') $names.Subset
    Assert-GateFail 'full-stage-end-subset-marker' $result 'scans' @(
        "stage-end: crates/hbs_text/src/lib\.rs:${subsetLine}: subset marker $($names.Subset) in crate hbs_text; after this stage only $($names.SubsetCrate) may hold it",
        "stage-end: docs/sample\.rs:1: subset marker $($names.Subset) in no workspace crate",
        "Subset marker $($names.Subset) found 3 time\(s\), 2 outside \[$($names.SubsetCrate)\] \(refused at stage end\)",
        "2 subset marker\(s\) outside \[$($names.SubsetCrate)\] at stage end, 1 stage-stub marker\(s\) at stage end")
    Record 'full-stage-end-subset-marker-allowed-crate' ($result.Text -notmatch "crates/$($names.SubsetCrate)/src/lib\.rs") 'the subset marker of the stage-end crate was refused'

    # scans: with an empty stageEndCrates list (the repository's from the end of stage 7), the
    # subset marker fails at stage end in every crate, also in the one the fixture's list names;
    # the empty list itself is no names.json problem (the reason is the marker alone)
    $dir = New-Case 'stage-end-empty'
    $policy = Join-Path $dir 'tools\policy\names.json'
    $json = [IO.File]::ReadAllText($policy)
    $emptied = $json.Replace("`"stageEndCrates`": [`"$($names.SubsetCrate)`"]", '"stageEndCrates": []')
    if ([string]::Equals($emptied, $json, [StringComparison]::Ordinal)) { throw 'the stage-end-empty case no longer finds stageEndCrates in the fixture names.json' }
    Write-Text $policy $emptied
    $lib = Join-Path $dir "crates\$($names.SubsetCrate)\src\lib.rs"
    Add-Text $lib ("`n/// Subset boundary.`n#[derive(Debug)]`npub enum Subset {`n    " + $names.Subset + ",`n}`n")
    Format-Case $dir
    $result = Invoke-FixtureGate 'full-stage-end-empty-list' $dir @('-Mode', 'full', '-StageEnd')
    Assert-GateFail 'full-stage-end-subset-marker-empty-list' $result 'scans' @(
        "stage-end: crates/$($names.SubsetCrate)/src/lib\.rs:$(Get-LineOf $lib $names.Subset): subset marker $($names.Subset) in crate $($names.SubsetCrate); after this stage no crate may hold it",
        "Subset marker $($names.Subset) found 1 time\(s\), 1 outside \[\] \(refused at stage end\)",
        'FAIL \[scans\]: 1 subset marker\(s\) outside \[\] at stage end \(listed above\)')

    # scans: the proof pack's names (id, type, unit, command) in product source, in a file under
    # src/ that is not Rust, in the std pack's two places and in a fixtures folder written in
    # other letter case fail with file and line; a hit inside a longer one is not reported
    # twice. Test code (a #[cfg(test)] module, a file declared #[cfg(test)] and the file below
    # it), src/fixtures/, tests/, docs/ and the pack's own folder pass, and so do the words that
    # only contain a term. #[cfg(any(test, ..))] and a #[cfg(test)] function are not test code.
    $dir = New-Case 'proof-pack'
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') "`n/// Reads $($names.PackType) values.`npub const UNIT: &str = `"$($names.PackUnit)`";`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\src\notes.md') ("Group $($names.PackCommand) here.`nThe $($names.Pack)" + [char]0xD329 + " pack.`n" +
        "Words: $($names.Pack)s x$($names.PackUnit) $($names.PackUnit)2.`n")
    Write-Text (Join-Path $dir 'packs\std\types\meter.type.toml') "unit = `"$($names.PackUnit)`"`n"
    Write-Text (Join-Path $dir 'fixtures\s2\packs\std\pack.toml') "id = `"$($names.Pack)`"`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\src\Fixtures\x.rs') "// $($names.Pack)`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\src\fixtures\mod.rs') "//! $($names.Pack) fixture values.`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\tests\pack.rs') "// $($names.Pack) $($names.PackUnit) $($names.PackCommand)`n"
    Write-Text (Join-Path $dir 'docs\pack.md') "$($names.PackType) in $($names.PackUnit)`n"
    Write-Text (Join-Path $dir 'fixtures\s2\demo\fan.hbt') "$($names.PackCommand) $($names.PackUnit)`n"
    Add-Text (Join-Path $dir 'crates\hbs_schema\src\lib.rs') @"

pub mod product_part;

#[cfg(test)]
mod cases;

#[cfg(any(test, feature = "extra"))]
pub mod either {
    // $($names.Pack) where code also builds without test
}

#[cfg(test)]
pub fn helper() -> &'static str {
    "$($names.PackUnit)"
}

#[cfg(test)]
mod tests {
    // $($names.PackType) in a test module
}
"@
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\product_part.rs') "//! Product code that names $($names.Pack).`n"
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\cases.rs') "//! Test cases may name $($names.Pack) and $($names.PackUnit).`nmod deeper;`n"
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\cases\deeper.rs') "// $($names.PackCommand) below a test module`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'scans-proof-pack' $dir @('-Mode', 'core', '-Scope', $scope)
    $text = Join-Path $dir 'crates\hbs_text\src\lib.rs'
    $schema = Join-Path $dir 'crates\hbs_schema\src\lib.rs'
    $pack = "names the pack $($names.Pack): "
    $helperLine = Get-LineOf $schema ('"' + $names.PackUnit + '"')
    Assert-GateFail 'scans-proof-pack' $result 'scans' @(
        "pack: crates/hbs_text/src/lib\.rs:$(Get-LineOf $text $names.PackType): $pack'$([regex]::Escape($names.PackType))' \(fixture pack type\); allowed only in test code and crates/\*/src/fixtures/\*\*",
        "pack: crates/hbs_text/src/lib\.rs:$(Get-LineOf $text 'UNIT'): $pack'$($names.PackUnit)' \(fixture pack unit\)",
        "pack: crates/hbs_text/src/notes\.md:1: $pack'$($names.PackCommand)' \(fixture pack command\)",
        "pack: crates/hbs_text/src/notes\.md:2: $pack'$($names.Pack)' \(fixture pack id\)",
        "pack: packs/std/types/meter\.type\.toml:1: $pack'$($names.PackUnit)'",
        "pack: fixtures/s2/packs/std/pack\.toml:1: $pack'$($names.Pack)'",
        "pack: crates/hbs_wire/src/Fixtures/x\.rs:1: $pack'$($names.Pack)'",
        "pack: crates/hbs_schema/src/product_part\.rs:1: $pack'$($names.Pack)'",
        "pack: crates/hbs_schema/src/lib\.rs:$(Get-LineOf $schema 'where code also builds'): $pack'$($names.Pack)'",
        "pack: crates/hbs_schema/src/lib\.rs:${helperLine}: $pack'$($names.PackUnit)'",
        "Proof pack $($names.Pack): \d+ text file\(s\) read in \[crates/\*/src/\*\*, packs/\*\*, fixtures/s2/packs/std/\*\*\] outside \[crates/\*/src/fixtures/\*\*\]; 4 name\(s\) in test code allowed, 10 line\(s\) refused",
        "10 line\(s\) naming the pack $($names.Pack) \(listed above\)")
    $packLines = @($result.Text -split '\r?\n' | Where-Object { $_ -match '^\[gate\]   pack: ' })
    Record 'scans-proof-pack-allowed-places' ($packLines.Count -eq 10 -and $result.Text -notmatch "'$($names.Pack)' \(fixture pack id\)[^\r\n]*'$([regex]::Escape($names.PackType))'" -and
        $result.Text -notmatch "$([regex]::Escape($names.PackType))' \(fixture pack type\), '$($names.Pack)'") (
        "expected the ten refused lines above, each hit once (none from test code, src/fixtures/, tests/, docs/, the pack's folder or notes.md line 3), got: $($packLines -join ' | ')")

    # scans: names.json entries of the subset marker and the proof pack that could never work fail
    # before any file is read: a marker that is not one identifier, a stage-end crate that is no
    # workspace crate, a place that is no scope-style glob, a proof pack without terms; and both
    # entries missing
    $dir = New-Case 'scan-policy'
    $policy = Join-Path $dir 'tools\policy\names.json'
    $original = [IO.File]::ReadAllText($policy)
    $json = $original.Replace("`"stageEndCrates`": [`"$($names.SubsetCrate)`"]", "`"stageEndCrates`": [`"$($names.SubsetCrate)`", `"hbs_nothing`"]")
    $json = $json.Replace("`"name`": `"$($names.Subset)`"", "`"name`": `"Probe Subset`"")
    $json = $json.Replace('"places": ["crates/*/src/**"', '"places": ["/abs/**", "crates/*/src/**"')
    $json = [regex]::Replace($json, '(?s)"terms": \[\s*\{ "regex": "' + $names.Pack + '.*?"fixture pack command" \}\s*\]', '"terms": []')
    if ($json.Contains('fixture pack type')) { throw 'the scan-policy case no longer finds the proof pack terms of the fixture names.json' }
    Write-Text $policy $json
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'scans-names-json-markers' (Invoke-FixtureGate 'scans-names-json-markers' $dir @('-Mode', 'core', '-Scope', $scope)) 'scans' @(
        'tools/policy/names\.json: subsetMarker\.name must be one identifier',
        "tools/policy/names\.json: subsetMarker\.stageEndCrates names 'hbs_nothing', which is no workspace crate",
        "tools/policy/names\.json: proofPack\.places '/abs/\*\*': must be repository-relative",
        'tools/policy/names\.json: proofPack has no terms',
        '4 names\.json problem\(s\) \(listed above\)')
    $data = $original | ConvertFrom-Json
    [void]$data.PSObject.Properties.Remove('subsetMarker')
    [void]$data.PSObject.Properties.Remove('proofPack')
    Write-Text $policy (($data | ConvertTo-Json -Depth 10) + "`n")
    Assert-GateFail 'scans-names-json-markers-missing' (Invoke-FixtureGate 'scans-names-json-markers-missing' $dir @('-Mode', 'core', '-Scope', $scope)) 'scans' @(
        "tools/policy/names\.json: no 'subsetMarker' \(name and stageEndCrates\)",
        "tools/policy/names\.json: no 'proofPack' \(pack, places, except, terms\)",
        '2 names\.json problem\(s\) \(listed above\)')
}

# ---- third-party licenses on a fixture tree (gate.ps1 layers, tools\third-party.ps1) --------
# The layers stage runs the third-party check on what it reads itself: the cargo tree of the
# packages whose bin targets build the app folder's executables, the packages and members of the
# metadata, the tree's files; it reports each problem as "third-party: ..." and prints the line
# "[gate] Third-party licenses: ...". tools\third-party.ps1 takes the same steps and writes
# third-party\ only when every step succeeded. The cases above give those functions their inputs;
# these run both scripts whole (review C-F3, C-F4). The fixture is a gate case whose app folder
# layout has no problem: the members hbstudio and hbs_cli build the six executables the code finds,
# the product source lines the layout reads are text at their places (their crates are not
# members: the gate reads the lines, nothing compiles them), the two scripts lay out that layout,
# the notice is in the tree. The members link no external package, so third-party\ holds its
# README.md alone, which names the roots.

$script:ThirdPartyTreeLines = [ordered]@{
    'crates/hbs_files/src/places.rs' = @'
//! Fixture text of the app folder's places (tools/test-gate.ps1): the gate reads these lines.
pub const PRODUCT_PACKS: &str = "packs";

pub fn engine_path(executable: &Path) -> PathBuf {
    executable.with_file_name("hbs.exe")
}

pub fn app_places(executable: &Path) -> AppPlaces {
    AppPlaces {
        product_packs: executable.with_file_name(PRODUCT_PACKS),
    }
}
'@
    'crates/hbs_files/src/fixtures/mod.rs' = @'
//! Fixture text of the product pack place in the repository (tools/test-gate.ps1).
pub fn product_place() -> PathBuf {
    repository().join("packs")
}
'@
    'crates/hbs_files/src/product.rs' = @'
//! Fixture text of the product pack table (tools/test-gate.ps1).
pub const PRODUCT_PACK_TABLE: &[ExpectedPack] = &[ExpectedPack { id: "std" }];
pub const PRODUCT_PROGRAM_PACKS: &[ExpectedProgramPack] = &[];
'@
    'crates/hbs_cli/src/install.rs' = @'
//! Fixture text of the install layout (tools/test-gate.ps1): the gate reads these lines.
use hbs_files::PRODUCT_PACKS;

const SIM_HOST: &str = "hbs-sim.exe";

pub fn beside(executable: &Path) -> Install {
    Install {
        packs: executable.with_file_name(PRODUCT_PACKS),
        sim_host: executable.with_file_name(SIM_HOST),
        driver_std: executable.with_file_name("hbs-driver-std.exe"),
        templates: executable.with_file_name("templates"),
    }
}
'@
    'crates/hbstudio/src/inputs.rs' = @'
//! Fixture text of the app's places beside the engine (tools/test-gate.ps1).
pub fn conversation_places(engine: &Engine) -> Places {
    Places {
        knowledge_executable: engine.path().with_file_name("hbs-knowledge.exe"),
        operate_executable: engine.path().with_file_name("hbs-operate.exe"),
    }
}
'@
    'crates/hbstudio/src/assembly_flow.rs' = @'
//! Fixture text of the app's manual beside the engine (tools/test-gate.ps1).
pub const MANUAL_IN_APP_FOLDER: [&str; 2] = ["manual", "README.md"];

pub fn manual_in(engine: Option<&Path>) -> Option<PathBuf> {
    let folder = engine.and_then(std::path::Path::parent)?;
    let path = MANUAL_IN_APP_FOLDER
        .iter()
        .fold(folder.to_path_buf(), |path, part| path.join(part));
    Some(path)
}
'@
    'crates/hbs_workspace/src/folders.rs' = @'
//! Fixture text of the app's engine (tools/test-gate.ps1).
pub fn app_places(executable: &Path) -> Places {
    Places {
        engine: Arc::from(hbs_files::engine_path(executable)),
    }
}
'@
    'crates/hbs_driver_std/src/load.rs' = @'
//! Fixture text of the product packs beside the driver (tools/test-gate.ps1).
pub fn product_pack(install: &Path, expected: &ExpectedPack) -> PathBuf {
    install.join(hbs_files::PRODUCT_PACKS).join(expected.id)
}
'@
    'ops/build-app.ps1' = @'
# Fixture text of the app folder's layout (tools/test-gate.ps1): the gate reads these lists.
$executables = @(
    [pscustomobject]@{ Package = 'hbstudio'; Bin = 'hbstudio' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs-sim' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs-driver-std' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs-knowledge' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs-operate' }
)
$folders = @('packs', 'templates')
$noticeFolder = 'notices'
$notices = @(
    'LICENSE-MIT'
)
$thirdParty = 'third-party'
$packPrograms = @(
)
$manualFrom = 'docs/manual'
$manualFolder = 'manual'
$manualFile = 'README.md'
'@
    'packs/std/pack.toml' = "# stand-in`n"
    'docs/manual/README.md' = "# Manual`n"
    'LICENSE-MIT' = "Fixture license text.`n"
}

$script:ThirdPartyTreeCmd = @'
@echo off
rem Fixture text of the app folder's layout (tools/test-gate.ps1): the gate reads these lines.
set "_hbs_bins=hbstudio hbs hbs-sim hbs-driver-std hbs-knowledge hbs-operate"
set "_hbs_packages=hbstudio hbs_cli hbs_cli hbs_cli hbs_cli hbs_cli"
set "_hbs_folders=packs templates"
set "_hbs_notice_folder=notices"
set "_hbs_notices=LICENSE-MIT"
set "_hbs_third_party=third-party"
set "_hbs_pack_programs="
set "_hbs_manual_from=docs\manual"
set "_hbs_manual_folder=manual"
set "_hbs_manual_file=README.md"
'@

function New-ThirdPartyTree {
    # The gate case of the section above, committed: Dir and the policy text (Policy) its cases
    # change and restore.
    $dir = New-Case 'third-party-tree'
    foreach ($relative in $script:ThirdPartyTreeLines.Keys) { Write-Text (Join-Path $dir $relative.Replace('/', '\')) $script:ThirdPartyTreeLines[$relative] }
    # cmd.exe scripts are ASCII with CRLF line ends (the format stage).
    [IO.File]::WriteAllText((Join-Path $dir 'ops\build-app.cmd'), $script:ThirdPartyTreeCmd.Replace("`r`n", "`n").Replace("`n", "`r`n"), [Text.Encoding]::ASCII)
    foreach ($relative in @('ops\env.ps1', 'tools\third-party.ps1')) {
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent (Join-Path $dir $relative)))
        [IO.File]::Copy((Join-Path $script:Repo $relative), (Join-Path $dir $relative))
    }
    Write-CrateManifest $dir 'hbs_cli' @()
    foreach ($bin in @('hbs', 'hbs-sim', 'hbs-driver-std', 'hbs-knowledge', 'hbs-operate')) { Write-Text (Join-Path $dir "crates\hbs_cli\src\bin\$bin.rs") "fn main() {}`n" }
    Write-CrateManifest $dir 'hbstudio' @()
    Write-Text (Join-Path $dir 'crates\hbstudio\src\main.rs') "fn main() {}`n"
    Write-WorkspaceManifest $dir (@($script:Crates.Keys) + @('hbs_cli', 'hbstudio'))
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $policy = [IO.File]::ReadAllText($policyFile)
    $member = '"hbs_testkit": { "layer": "dev", "deps": [] }'
    $notices = '"notices": { "folder": "notices", "repository": ["LICENSE-MIT"], "sources": [], "assets": [], "own": ["crates/*/src/", "crates/*/tests/"], "thirdParty": { "folder": "third-party", "borrowed": [] } }'
    foreach ($anchor in @($member, '"testBins": {')) { if ($policy.IndexOf($anchor, [StringComparison]::Ordinal) -lt 0) { throw "the fixture policy has no $anchor; the third-party tree cases must follow it" } }
    $policy = $policy.Replace($member, $member + ",`n    " + '"hbstudio": { "layer": "exe", "deps": [] }')
    $policy = $policy.Replace('"testBins": {', '"appFolder": { "ps1": "ops/build-app.ps1", "cmd": "ops/build-app.cmd", "manual": { "from": "docs/manual" }, ' + $notices + ' },' + "`n  " + '"testBins": {')
    Write-Text $policyFile $policy
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'an app folder layout without problems'))
    return [pscustomobject]@{ Dir = $dir; Policy = $policy }
}

function Invoke-FixtureThirdParty([string]$Name, [string]$Dir) {
    # One run of the fixture's tools\third-party.ps1 as a person starts it: Code, Text and Last (its
    # last line).
    $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $Dir 'tools\third-party.ps1')) ($Name + $script:RunTag + '.log')
    $last = @($run.Text -split "`n" | Where-Object { $_.Trim().Length -gt 0 })[-1]
    return [pscustomobject]@{ Code = $run.Code; Text = $run.Text; Last = ([string]$last).TrimEnd() }
}

function Test-ThirdPartyTreeCases {
    $tree = New-ThirdPartyTree
    $dir = $tree.Dir
    $folder = Join-Path $dir 'third-party'
    $readme = Join-Path $folder 'README.md'
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $roots = 'a build of the packages hbs_cli, hbstudio compiles'

    # The script writes the folder: README.md, which names the roots and no package, and nothing
    # else (the stale text there before is removed).
    Write-Text (Join-Path $folder 'texts\stale.txt') "stale`n"
    $run = Invoke-FixtureThirdParty 'third-party-script-writes-the-folder' $dir
    $listing = Get-Listing $folder
    $text = ''
    if (Test-Path -LiteralPath $readme) { $text = [IO.File]::ReadAllText($readme) }
    $ok = $run.Code -eq 0 -and $run.Last -ceq '[third-party] OK: 1 file(s) written, 1 removed; the other files were already so' -and
        $run.Text -match '\[third-party\] third-party\\ lists 0 package\(s\) \(\) with 0 license text\(s\); 0 package\(s\) carry borrowed texts' -and
        $listing.Count -eq 1 -and $listing[0].StartsWith('README.md ', [StringComparison]::Ordinal) -and $text.Contains($roots) -and $text.Contains('**How many.** 0 packages')
    Record 'third-party-script-writes-the-folder' $ok "exit $($run.Code): $($run.Last); listing $(Format-Items $listing); roots named: $($text.Contains($roots)) (log: logs\third-party-script-writes-the-folder$($script:RunTag).log)"
    if (-not $ok) { return }
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'the third-party folder the script writes'))
    $head = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    $scope = Write-Scope $dir @("base $head", 'path third-party/**')

    # The gate's layers stage: the app folder line and the third-party line, and PASS.
    Assert-GatePass 'third-party-in-the-core-gate' (Invoke-FixtureGate 'third-party-in-the-core-gate' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        '\[gate\] App folder: ops/build-app\.ps1 and ops/build-app\.cmd lay out \[hbstudio\.exe, hbs\.exe, hbs-sim\.exe, hbs-driver-std\.exe, hbs-knowledge\.exe, hbs-operate\.exe, packs\\, templates\\\] as the code forms them',
        '\[gate\] Third-party licenses: third-party/ lists the 0 external package\(s\) that a build of \[hbs_cli, hbstudio\] links \(Cargo\.lock; .*\): ; 0 license text\(s\), each the bytes of a file of a package source, 1 file\(s\) compared',
        'the manual manual\\, a copy of docs/manual/ \(policy appFolder\.manual\): README\.md, which the app opens, and the 0 picture\(s\) it shows; 0 of its links lead out of docs/manual/')

    # The policy entry without the manual (UXR-MAN): layers fails and says what is missing.
    Write-Text $policyFile $tree.Policy.Replace('"manual": { "from": "docs/manual" }, ', '')
    $policyScope = Write-Scope $dir @("base $head", 'path third-party/**', 'protected tools/policy/layers.json')
    Assert-GateFail 'app-folder-manual-entry-missing-in-the-core-gate' (Invoke-FixtureGate 'app-folder-manual-entry-missing-in-the-core-gate' $dir @('-Mode', 'core', '-Scope', $policyScope)) 'layers' @(
        'app folder: the policy entry appFolder has no manual entry, so nothing names the tree''s folder that the scripts copy to manual\\')
    Write-Text $policyFile $tree.Policy
    $scope = Write-Scope $dir @("base $head", 'path third-party/**')

    # A file more in the folder: the gate names it as a third-party problem and fails layers.
    $more = Join-Path $folder 'texts\0000000000000000.txt'
    Write-Text $more "a text no package names`n"
    Assert-GateFail 'third-party-file-more-in-the-core-gate' (Invoke-FixtureGate 'third-party-file-more-in-the-core-gate' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'third-party: third-party/texts/0000000000000000\.txt is no file tools\\third-party\.ps1 writes \(no package names it\)')

    # The script stops before it writes when a step has a problem: the folder keeps the file more.
    Write-Text $more "a text no package names`n"
    $before = Get-Listing $folder
    Write-Text $policyFile $tree.Policy.Replace('"borrowed": []', '"borrowed": [ { "packages": ["probe_borrower"], "from": "probe_lender", "texts": [ { "file": "LICENSE", "license": "MIT" } ] } ]')
    $run = Invoke-FixtureThirdParty 'third-party-script-stops-on-a-problem' $dir
    $after = Get-Listing $folder
    Record 'third-party-script-stops-on-a-problem' ($run.Code -eq 1 -and $run.Last -ceq '[third-party] FAILED: 2 problem(s), listed above; third-party\ was not changed.' -and
        $run.Text -match '\[third-party\]   the policy entry appFolder\.notices\.thirdParty\.borrowed takes texts from probe_lender, which the product executables do not link' -and
        (Test-SameList $after $before)) "exit $($run.Code): $($run.Last); listing before $(Format-Items $before), after $(Format-Items $after)"
    Write-Text $policyFile $tree.Policy

    Write-Text $more "a text no package names`n"
    $before = Get-Listing $folder
    $places = Join-Path $dir 'crates\hbs_files\src\places.rs'
    Edit-FixtureText $places 'pub fn engine_path(executable: &Path)' 'pub fn engine_place(executable: &Path)'
    $run = Invoke-FixtureThirdParty 'third-party-script-stops-on-the-layout' $dir
    $after = Get-Listing $folder
    Record 'third-party-script-stops-on-the-layout' ($run.Code -eq 1 -and
        $run.Last -match '^\[third-party\] FAILED: the app folder''s layout has \d+ problem\(s\), listed above \(the gate''s layers stage reports them too\); third-party\\ was not changed\.$' -and
        $run.Text -match '\[third-party\]   crates/hbs_files/src/places\.rs forms the engine beside the app \(hbs_files::engine_path\) 0 time\(s\)' -and
        (Test-SameList $after $before)) "exit $($run.Code): $($run.Last); listing before $(Format-Items $before), after $(Format-Items $after)"
    Edit-FixtureText $places 'pub fn engine_place(executable: &Path)' 'pub fn engine_path(executable: &Path)'
    if (Test-Path -LiteralPath $more) { [IO.File]::Delete($more) }

    # README.md in another letter case (review FN-F17): the script names the two names, exits 1
    # and leaves the folder as it is (it took README.MD for README.md, then removed it as a file
    # more and said OK).
    $bytes = [IO.File]::ReadAllBytes($readme)
    $other = Join-Path $folder 'README.MD'
    [IO.File]::Delete($readme)
    [IO.File]::WriteAllBytes($other, $bytes)
    $before = Get-Listing $folder
    $run = Invoke-FixtureThirdParty 'third-party-script-refuses-another-letter-case' $dir
    $after = Get-Listing $folder
    Record 'third-party-script-refuses-another-letter-case' ($run.Code -eq 1 -and
        $run.Last -ceq '[third-party] FAILED: writing third-party\ failed: third-party/README.MD differs only in letter case from third-party/README.md, a name it writes (Windows opens the two names as one): rename or remove it, then run again' -and
        (Test-SameList $after $before)) "exit $($run.Code): $($run.Last); listing before $(Format-Items $before), after $(Format-Items $after)"
    if (Test-Path -LiteralPath $other) { [IO.File]::Delete($other) }
    [IO.File]::WriteAllBytes($readme, $bytes)

    # The roots and the members: a path package outside the workspace, with a bin target hbs, that
    # only a member which builds no executable uses. A list of every member's graph would name it
    # (a path package that is no member), and a layout of every package would have two hbs.exe.
    Write-Text (Join-Path $dir 'extern\ext\Cargo.toml') @'
[package]
name = "probe_ext"
version = "0.0.0"
edition = "2024"
license = "MIT"

[[bin]]
name = "hbs"
path = "src/main.rs"

[workspace]
'@
    Write-Text (Join-Path $dir 'extern\ext\src\lib.rs') "//! Synthetic external crate.`n"
    Write-Text (Join-Path $dir 'extern\ext\src\main.rs') "fn main() {}`n"
    Write-Text (Join-Path $dir 'crates\hbs_catalog\Cargo.toml') @'
[package]
name = "hbs_catalog"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
hbs_schema = { path = "../hbs_schema" }
probe_ext = { path = "../../extern/ext" }

[lints]
workspace = true
'@
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    $run = Invoke-FixtureThirdParty 'third-party-script-takes-the-roots-and-the-members' $dir
    $after = Get-Listing $folder
    Record 'third-party-script-takes-the-roots-and-the-members' ($run.Code -eq 0 -and $run.Last -ceq '[third-party] OK: 0 file(s) written, 0 removed; the other files were already so' -and
        $after.Count -eq 1 -and [IO.File]::ReadAllText($readme).Contains($roots)) "exit $($run.Code): $($run.Last); listing $(Format-Items $after)"
}

function Edit-NativeGateSource([string]$Dir, [string]$File, [string]$From, [string]$To) {
    # Changes one text of the fixture's copy of crates\hbs_gate (a faulty hbs-gate.exe for the
    # cases of tools\gate.ps1 that must not go on with it); refuses when the text is not there.
    $path = Join-Path $Dir "crates\hbs_gate\src\$File"
    $text = [IO.File]::ReadAllText($path)
    if (-not $text.Contains($From)) { throw "crates\hbs_gate\src\$File no longer holds the text a gate.ps1 entry case changes: $From" }
    Write-Text $path $text.Replace($From, $To)
}

function Test-GatePs1Entry {
    # tools\gate.ps1 as the entry that builds and runs hbs-gate.exe (tools\README.md, "Where each
    # stage runs"): a refusal before the executable starts is [gate.ps1] REFUSED and exit 3, with
    # what to do; it goes on only after exit 4 with a whole handoff file that names the stages of
    # the mode; and it deletes a handoff file of its own name that is there before the run.
    $dir = New-Case 'gate-ps1-entry'
    $scope = Write-Scope $dir @() -Permissive
    $arguments = @('-Mode', 'core', '-Scope', $scope)
    $refused = { param($run) @($run.Text -split '\r?\n' | Where-Object { $_.Trim().Length -gt 0 })[-1] }

    # A build of hbs-gate.exe that cannot start: CARGO_TARGET_DIR set, cargo not on PATH.
    $saved = $env:CARGO_TARGET_DIR
    try {
        $env:CARGO_TARGET_DIR = Join-Path $script:Root 'elsewhere'
        $run = Invoke-FixtureGate 'gate-ps1-refused-target-dir' $dir $arguments
    } finally { $env:CARGO_TARGET_DIR = $saved }
    $last = & $refused $run
    Record 'gate-ps1-refused-target-dir' ($run.Code -eq 3 -and $run.Text -notmatch '\[gate\] (START|FAIL|PASS)' -and
        $last -match '^\[gate\.ps1\] REFUSED: hbs-gate\.exe cannot be built: CARGO_TARGET_DIR is set .*run \.\\ops\\env\.ps1 in this shell first .*; the gate did not start\.$') "exit $($run.Code): $last"
    $savedPath = $env:PATH
    try {
        $env:PATH = (@($savedPath -split ';' | Where-Object { $_.Trim().Length -gt 0 -and -not (Test-Path -LiteralPath (Join-Path $_.Trim('"') 'cargo.exe')) }) -join ';')
        $run = Invoke-FixtureGate 'gate-ps1-refused-no-cargo' $dir $arguments
    } finally { $env:PATH = $savedPath }
    $last = & $refused $run
    Record 'gate-ps1-refused-no-cargo' ($run.Code -eq 3 -and $run.Text -notmatch '\[gate\] (START|FAIL|PASS)' -and
        $last -match '^\[gate\.ps1\] REFUSED: cargo is not on PATH, so hbs-gate\.exe cannot be built; .*run \.\\ops\\env\.ps1 in this shell first') "exit $($run.Code): $last"

    # A handoff file of this run's name that is there before the run is deleted first: the run
    # passes (hbs-gate.exe writes only a new file). The run starts in the PowerShell process that
    # made the file, so that its process id names it.
    $stale = Join-Path $dir "target\hbs-gate\handoff-{0}.txt"
    $command = "`$p = '$stale' -f `$PID; [void][IO.Directory]::CreateDirectory((Split-Path -Parent `$p)); [IO.File]::WriteAllText(`$p, 'stale'); " +
        "& '$(Join-Path $dir 'tools\gate.ps1')' -Mode core -Scope '$scope' -Tree '$dir'"
    $run = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', $command) 'gate-ps1-stale-handoff.log'
    $left = @(Get-ChildItem -LiteralPath (Join-Path $dir 'target\hbs-gate') -Filter 'handoff-*.txt' -ErrorAction SilentlyContinue)
    Assert-GatePass 'gate-ps1-stale-handoff-deleted-first' $run @('\[gate\] START links')
    Record 'gate-ps1-handoff-deleted-after' ($left.Count -eq 0) "left: $(@($left | ForEach-Object { $_.Name }) -join ', ')"

    # A faulty hbs-gate.exe (the fixture's copy changed): exit 0 with the file, exit 4 without
    # it, a file without its end record, a file without the stage records. None goes on.
    $faults = @(
        ,@('gate-ps1-native-exit-0', 'gate.rs', 'pub const EXIT_HANDED_OVER: u8 = 4;', 'pub const EXIT_HANDED_OVER: u8 = 0;', 'ended with exit 0 and no verdict')
        ,@('gate-ps1-native-no-handoff-file', 'gate.rs', 'match host.write(path, &bytes) {', 'match Ok::<(), std::io::Error>(()) {', 'ended with exit 4 and no verdict')
        ,@('gate-ps1-handoff-without-end', 'handoff.rs', 'records.record("end", &count);', 'let _ = count;', 'its last record is not end')
        ,@('gate-ps1-handoff-without-stages', 'handoff.rs', 'records.record("stage", stage);', 'let _ = stage;', 'names the stages \[\]; hbs-gate\.exe runs \[inputs, toolchain, paths, format\]')
    )
    foreach ($fault in $faults) {
        Edit-NativeGateSource $dir $fault[1] $fault[2] $fault[3]
        try {
            $run = Invoke-FixtureGate $fault[0] $dir $arguments
        } finally { Edit-NativeGateSource $dir $fault[1] $fault[3] $fault[2] }
        Assert-GateFail $fault[0] $run 'format' @($fault[4])
        Record "$($fault[0])-no-later-stage" ($run.Text -notmatch '\[gate\] START links') 'the gate went on after hbs-gate.exe'
    }

    # Test-ClippyConfig holds a crate of the set tool to the copy without the spawn-ban block, as
    # a crate of the set spawn (the fixture's hbs_gate is no member, so a member stands in).
    $dir = New-Case 'clippy-tool'
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $policy = [IO.File]::ReadAllText($policyFile)
    if (-not $policy.Contains('"tool": []')) { throw 'the fixture layer policy has no empty tool set for the clippy-tool case' }
    Write-Text $policyFile $policy.Replace('"tool": []', '"tool": ["hbs_wire"]')
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'clippy-config-tool-set' (Invoke-FixtureGate 'clippy-config-tool-set' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'hbs_wire may spawn processes, so crates/hbs_wire/clippy\.toml must exist: the root clippy\.toml without the spawn-ban block')
    Write-Text (Join-Path $dir 'crates\hbs_wire\clippy.toml') (Get-FixtureClippy).Spawn
    $scope = Write-Scope $dir @() -Permissive
    Assert-GatePass 'clippy-config-tool-set-copy-passes' (Invoke-FixtureGate 'clippy-config-tool-set-copy-passes' $dir @('-Mode', 'core', '-Scope', $scope)) @('\[gate\] Layers: ')
}

# ---- the executables the tests run, and clippy's two build folders ---------------------------

function Edit-FixtureGate([string]$Dir, [string]$From, [string]$To) {
    # A gate case's copy of tools\gate.ps1 with a defect; Restore-FixtureGate takes it out again.
    $gate = Join-Path $Dir 'tools\gate.ps1'
    $text = [IO.File]::ReadAllText($gate)
    if ($text.IndexOf($From, [StringComparison]::Ordinal) -lt 0) { throw "tools\gate.ps1 no longer holds the text a case changes: $From" }
    Write-Text $gate $text.Replace($From, $To)
}

function Restore-FixtureGate([string]$Dir) {
    [IO.File]::Copy((Join-Path $script:Template 'tools\gate.ps1'), (Join-Path $Dir 'tools\gate.ps1'), $true)
}

function Test-ExecutableCases {
    # tests: the executables the tests run are built in this run, from these sources, with all
    # features. hbs_rpc's test runs probe.exe of hbs_link, which it finds by name in target\debug\,
    # and takes it only when it says the version of crates\hbs_link\version.txt and "all" (built
    # with all features). hbs_link has no test of its own, so cargo test never builds probe.exe;
    # hbs_wire has one, so cargo test builds its bin and its example.
    $dir = New-Case 'executables'
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $none = '"testBins": { "map": {} }'
    $declared = '"testBins": { "map": { "hbs_rpc": ["hbs_link", "hbs_wire"] } }'
    Write-Text $policyFile ([IO.File]::ReadAllText($policyFile).Replace($none, $declared))
    $version = Join-Path $dir 'crates\hbs_link\version.txt'
    Write-Text $version "version-1`n"
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire') "`n[features]`nloud = []`n"
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') @'
fn main() {
    let features = if cfg!(feature = "loud") {
        "all"
    } else {
        "default"
    };
    println!("{} {features}", include_str!("../../version.txt").trim());
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_wire\src\main.rs') "fn main() {}`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\examples\shown.rs') "fn main() {}`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\tests\wire.rs') "#[test]`nfn the_field_has_a_name() {`n    assert_eq!(hbs_wire::PROBE_FIELD.len(), 11);`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_rpc\tests\rpc.rs') @'
//! Runs an executable of another package, found by its name beside this test's folder.
const VERSION: &str = include_str!("../../hbs_link/version.txt");

#[test]
fn the_probe_is_of_this_source_with_all_features() {
    let test = std::env::current_exe().expect("test executable");
    let folder = test
        .parent()
        .and_then(std::path::Path::parent)
        .expect("build folder");
    let output = std::process::Command::new(folder.join("probe.exe"))
        .output()
        .expect("probe.exe");
    let said = String::from_utf8(output.stdout).expect("text");
    assert_eq!(said.trim(), format!("{} all", VERSION.trim()));
}
'@
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $ran = 'test the_probe_is_of_this_source_with_all_features \.\.\. ok'
    $line = '(?m)^\[gate\] Executables for the tests: 3, each reported by cargo in this run with all features; built apart from the tests: \['

    # Full mode, nothing built before. The default-feature build leaves a probe.exe without the
    # feature; the test sees the one with it. No executable is built with all features before
    # cargo test builds them (GATE-SLIM).
    $result = Invoke-FixtureGate 'executables-full' $dir @('-Mode', 'full')
    Assert-GatePass 'executables-full-from-nothing' $result @(($line + 'hbs_link\]\r?$'), $ran,
        '(?m)^> cargo build -j 4 -p hbs_link --bins --examples --all-features --locked --message-format=json\r?$')
    Record 'executables-not-built-twice' ($result.Text -notmatch '(?m)^> cargo build .*--workspace.*--all-features') 'the gate built the executables of the whole workspace with all features apart from the tests'
    $checkedFirst = @([regex]::Matches($result.Text, '(?m)^\s*Checking hbs_text ')).Count

    # Full mode, with an older probe.exe there: the source of probe.exe changed, and it is built
    # again. hbs_wire's example has "test = true" now: cargo test builds it as a test only, so
    # hbs_wire is built apart too. Neither clippy pass checks a crate again that did not change.
    Write-Text $version "version-2`n"
    Write-CrateManifest $dir 'hbs_wire' @('hbs_text') "`n[[example]]`nname = `"shown`"`ntest = true`n"
    $result = Invoke-FixtureGate 'executables-full-again' $dir @('-Mode', 'full')
    Assert-GatePass 'executables-full-over-older-ones' $result @(($line + 'hbs_wire, hbs_link\]\r?$'), $ran)
    $checked = @([regex]::Matches($result.Text, '(?m)^\s*Checking hbs_text ')).Count
    $checkedChanged = @([regex]::Matches($result.Text, '(?m)^\s*Checking hbs_wire ')).Count
    Record 'clippy-passes-keep-their-results' ($checkedFirst -eq 2 -and $checked -eq 0 -and $checkedChanged -eq 2) (
        "expected hbs_text checked once per pass in the first run and not in the second, and the changed hbs_wire once per pass; got $checkedFirst, $checked and $checkedChanged")

    # A gate that does not build probe.exe (a defect put into this fixture's copy): full mode fails
    # although the default-feature build has just made one, and no test starts.
    $skip = { param($case) Edit-FixtureGate $case "    if (`$apart.Count -gt 0) {`n        # Bins and examples" "    if (`$false) {`n        # Bins and examples" }
    $refused = @('bin probe \(hbs_link\): cargo reported no build of it in this run', 'executable\(s\) that the tests may run were not built in this run \(listed above\); no test was started')
    & $skip $dir
    $result = Invoke-FixtureGate 'executables-full-not-built' $dir @('-Mode', 'full')
    Assert-GateFail 'executables-full-not-built' $result 'tests' ($refused + @('Executables built with default features: '))
    Record 'executables-full-not-built-no-test' ($result.Text -notmatch '(?m)^test result: ') 'a test ran before the executables were known to be built'
    Restore-FixtureGate $dir

    # Core mode. The base holds a newer source of probe.exe, so hbs_link is not selected; target\
    # holds an older probe.exe that works. With the defect the gate fails (with the older
    # probe.exe, then with none); without it, it builds probe.exe, over the older one and into a
    # target folder that holds nothing.
    Write-Text $version "version-3`n"
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'a probe that a test of another crate runs'))
    $probeBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') "`npub fn one() -> u8 {`n    1`n}`n"
    $scopeLines = @("base $probeBase", 'path crates/hbs_rpc/**', 'protected tools/gate.ps1')
    $selected = '(?m)^\[gate\] Selection: owners of changed files \[hbs_rpc\]; crate entries \[\]; readers of changed files \[\]; unresolved readers \[\]\r?$'
    $exe = Join-Path $dir 'target\debug\probe.exe'
    & $skip $dir
    $scope = Write-Scope $dir ($scopeLines + @('path tools/gate.ps1'))
    Record 'executables-core-older-one-there' ([IO.File]::Exists($exe)) "$exe is missing; the next case needs an older one"
    Assert-GateFail 'executables-core-older-not-rebuilt' (Invoke-FixtureGate 'executables-core-older' $dir @('-Mode', 'core', '-Scope', $scope)) 'tests' ($refused + @($selected))
    foreach ($old in @($exe, (Join-Path $dir 'target\debug\deps\probe.exe'))) { if ([IO.File]::Exists($old)) { [IO.File]::Delete($old) } }
    Assert-GateFail 'executables-core-missing-not-built' (Invoke-FixtureGate 'executables-core-missing' $dir @('-Mode', 'core', '-Scope', $scope)) 'tests' $refused
    Restore-FixtureGate $dir
    $apart = '(?m)^> cargo build -j 4 -p hbs_wire -p hbs_link --bins --examples --all-features --locked --message-format=json\r?$'
    Assert-GatePass 'executables-core-over-older-one' (Invoke-FixtureGate 'executables-core' $dir @('-Mode', 'core', '-Scope', $scope)) @($selected, $apart, ($line + 'hbs_wire, hbs_link\]\r?$'), $ran)
    Remove-Item -LiteralPath (Join-Path $dir 'target') -Recurse -Force
    $scope = Write-Scope $dir $scopeLines
    Assert-GatePass 'executables-core-from-nothing' (Invoke-FixtureGate 'executables-core-nothing' $dir @('-Mode', 'core', '-Scope', $scope)) @($selected, $apart, $ran)
}

function Test-ClippyCacheCases {
    # clippy: a clippy.toml put nearer to a crate that both passes have checked, whose source does
    # not change. cargo does not know of it (the crate's result names the root's clippy.toml); the
    # gate's mark of the clippy files makes cargo check again. hbs_script is an IO crate that reads
    # the clock, then becomes pure (the fixture policy drops the source scan, as in clippy-pure).
    $dir = New-Case 'clippy-nearer'
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $scanned = '"appliesTo": ["@pure"],'
    $pureSet = '"pure": ["hbs_text", "hbs_schema", "hbs_script", "hbs_catalog"],'
    $pureCrate = '"hbs_script": { "layer": "pure" }'
    $policyText = [IO.File]::ReadAllText($policyFile)
    foreach ($part in @($scanned, $pureSet, $pureCrate)) { if (-not $policyText.Contains($part)) { throw "the fixture layer policy no longer holds $part, which the clippy-nearer case changes" } }
    $policyText = $policyText.Replace($scanned, '"appliesTo": [],')
    Write-Text $policyFile $policyText.Replace($pureSet, '"pure": ["hbs_text", "hbs_schema", "hbs_catalog"],').Replace($pureCrate, '"hbs_script": { "layer": "io", "deps": ["hbs_text"] }')
    [IO.File]::Delete((Join-Path $dir 'crates\hbs_script\clippy.toml'))
    Add-Text (Join-Path $dir 'crates\hbs_script\src\lib.rs') "`npub fn clock() -> bool {`n    std::time::Instant::now().elapsed().is_zero()`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @('crate hbs_script') -Permissive
    Assert-GatePass 'clippy-nearer-before' (Invoke-FixtureGate 'clippy-nearer-before' $dir @('-Mode', 'core', '-Scope', $scope)) @('cargo test -j 4 -p hbs_script ')
    Write-Text $policyFile $policyText
    [IO.File]::Copy((Join-Path $dir 'tools\policy\clippy-pure.toml'), (Join-Path $dir 'crates\hbs_script\clippy.toml'))
    $scope = Write-Scope $dir @('crate hbs_script') -Permissive
    Assert-GateFail 'clippy-nearer-file-is-read' (Invoke-FixtureGate 'clippy-nearer' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'disallowed method `std::time::Instant::now`')
}

function Test-GateCases {
    $names = $script:FixtureNames

    # inputs (each case also through tools\gate.cmd: the same FAIL line, Assert-GateFailBoth)
    $dir = New-Case 'inputs'
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/**')
    Assert-GateFailBoth 'inputs-no-mode' $dir @('-Scope', $scope) 'inputs' @('Supply -Mode core')
    Assert-GateFailBoth 'inputs-core-without-scope' $dir @('-Mode', 'core') 'inputs' @('Core mode needs -Scope')
    Assert-GateFailBoth 'inputs-full-with-scope' $dir @('-Mode', 'full', '-Scope', $scope) 'inputs' @('Full mode takes no -Scope')
    Assert-GateFailBoth 'inputs-stage-end-in-core' $dir @('-Mode', 'core', '-Scope', $scope, '-StageEnd') 'inputs' @('only valid with -Mode full')
    $scope = Write-Scope $dir @('path crates/**')
    Assert-GateFailBoth 'scope-no-base' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('scope has no base entry')
    $scope = Write-Scope $dir @("base $script:Base", ('base ' + ('1' * 40)), 'path crates/**')
    Assert-GateFailBoth 'scope-two-bases' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('more than one base')
    $scope = Write-Scope $dir @("base $script:Base", 'paths crates/**', 'path crates/** extra')
    Assert-GateFailBoth 'scope-unknown-keyword' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @("unknown keyword 'paths'", "expected '<keyword> <value>'")
    $scope = Write-Scope $dir @("base $script:Base", 'path crates\hbs_text\**', 'path ../outside/**', 'path /crates/**', 'path C:/x')
    Assert-GateFailBoth 'scope-bad-globs' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('use forward slashes', "'\.\.' segment", 'no leading slash', 'no drive')
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/**', 'protected tools/*.ps1', 'protected crates/hbs_text/src/lib.rs')
    Assert-GateFailBoth 'scope-bad-protected' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('must be an exact path, not a glob', 'is not in the protected set')
    $scope = Write-Scope $dir @(('base ' + ('ab' * 20)), 'path crates/**')
    Assert-GateFailBoth 'scope-base-unknown' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('is not a commit')
    # A base in upper case is refused, as the scope file's rules say (until E-1 gate.ps1 took it).
    $scope = Write-Scope $dir @(('base ' + $script:Base.ToUpperInvariant()), 'path crates/**')
    Assert-GateFailBoth 'scope-base-upper-case' $dir @('-Mode', 'core', '-Scope', $scope) 'inputs' @('base must be a full 40-digit lowercase commit id')
    # -Tree names a folder inside the working tree, not its top level.
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/**')
    $result = Invoke-Native 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $dir 'tools\gate.ps1'), '-Mode', 'core', '-Scope', $scope,
        '-Tree', (Join-Path $dir 'crates')) 'inputs-tree-not-top-level.log'
    Assert-GateFail 'inputs-tree-not-top-level' $result 'inputs' @('-Tree must be the top-level folder of a git working tree')
    Test-SameThroughCmd 'inputs-tree-not-top-level' $result (Join-Path $dir 'crates') @('-Mode', 'core', '-Scope', $scope)

    Test-GatePs1Entry

    # toolchain: through tools\gate.ps1, which builds hbs-gate.exe with the GNU cargo first on
    # PATH, and through hbs-gate.exe of the cmd.exe fixture from cmd.exe with that PATH. Through
    # tools\gate.cmd the case does not arise: ops\env.cmd puts the cargo bin folder first on PATH,
    # where rustup takes the tree's pinned toolchain (and refuses another itself).
    # Not logged: the path lies in the user's rustup home.
    $gnu = Invoke-Native 'rustup' @('which', '--toolchain', 'stable-x86_64-pc-windows-gnu', 'rustc') ''
    if ($gnu.Code -ne 0 -or -not (Test-Path -LiteralPath $gnu.Text.Trim())) {
        Record 'toolchain-gnu-host' $false 'the GNU toolchain this case needs is missing (rustup which failed)'
    } else {
        $gnuBin = Split-Path -Parent $gnu.Text.Trim()
        $scope = Write-Scope $dir @("base $script:Base", 'path crates/**')
        $savedPath = $env:PATH
        try {
            $env:PATH = $gnuBin + ';' + $savedPath
            $result = Invoke-FixtureGate 'toolchain-gnu-host' $dir @('-Mode', 'core', '-Scope', $scope)
        } finally { $env:PATH = $savedPath }
        Assert-GateFail 'toolchain-gnu-host' $result 'toolchain' @('x86_64-pc-windows-gnu.*No build started')
        if ($null -eq $script:GateCmd) { Record 'toolchain-gnu-host-through-hbs-gate-exe' $false 'the gate.cmd fixture of Test-GateCmd is missing' }
        else {
            $native = Invoke-CmdLine ('"' + $script:GateCmd.Exe + '" -Mode core -Scope "' + $scope + '" -Tree "' + $dir + '" 2>&1') $script:GateCmd.Repo @{ PATH = $gnuBin + ';' + $script:CmdPath }
            $ps = Get-FailLines $result.Text
            $exe = Get-FailLines $native.Text
            Record 'toolchain-gnu-host-through-hbs-gate-exe' ($native.Code -eq 1 -and (Test-SameList $exe $ps) -and
                $exe[-1] -ceq '[gate] FAIL [toolchain]: Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started.') (
                "gate.ps1: $($ps -join ' | '); hbs-gate.exe (exit $($native.Code)): $($exe -join ' | ')")
        }
    }

    # paths: two changed paths that differ only in letter case are both checked
    $dir = New-Case 'paths-case'
    Write-Text (Join-Path $dir 'docs\case.md') "one file, two index entries`n"
    [void](Invoke-FixtureGit $dir @('add', 'docs/case.md'))
    $blob = (Invoke-FixtureGit $dir @('rev-parse', ':docs/case.md')).Trim()
    [void](Invoke-FixtureGit $dir @('update-index', '--add', '--cacheinfo', "100644,$blob,docs/Case.md"))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'two paths that differ only in case'))
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/**')
    Assert-GateFailBoth 'paths-differ-only-in-case' $dir @('-Mode', 'core', '-Scope', $scope) 'paths' @(
        '(?-i)outside scope: docs/Case\.md', '(?-i)outside scope: docs/case\.md', '2 changed path\(s\) not authorized')

    # links: a broken relative link and a missing anchor fail core and full mode with the file,
    # the line and the link; in core mode a broken link of a file that the change does not reach
    # is left out. With them fixed the gate passes.
    $dir = New-Case 'links'
    Write-Text (Join-Path $dir 'docs\old.md') "# Old`n`n[nowhere](nowhere.md)`n"
    [void](Invoke-FixtureGit $dir @('add', 'docs/old.md'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'a document with a broken link'))
    $linksBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    Write-Text (Join-Path $dir 'docs\guide.md') "# Guide`n`nSee [the other](other.md), [its part](other.md#part-two) and [code](../crates/hbs_text/src/lib.rs).`n"
    Write-Text (Join-Path $dir 'docs\other.md') "# Other`n`n## Part one`n"
    $scope = Write-Scope $dir @("base $linksBase", 'path docs/**')
    Assert-GateFail 'links-core-anchor' (Invoke-FixtureGate 'links-core-anchor' $dir @('-Mode', 'core', '-Scope', $scope)) 'links' @(
        "links: docs/guide\.md:3: 'other\.md#part-two': no heading #part-two in docs/other\.md",
        'Links: 2 of 3 Markdown file\(s\): every link of the 2 changed, and the links to a changed path in 0 other\(s\); 3 relative link\(s\) checked, 1 with an anchor',
        'FAIL \[links\]: 1 broken link\(s\) in 1 Markdown file\(s\)')
    Assert-GateFail 'links-full-every-file' (Invoke-FixtureGate 'links-full-every-file' $dir @('-Mode', 'full')) 'links' @(
        "links: docs/guide\.md:3: 'other\.md#part-two': no heading #part-two",
        "links: docs/old\.md:3: 'nowhere\.md': no file or folder docs/nowhere\.md in the tree",
        'FAIL \[links\]: 2 broken link\(s\) in 2 Markdown file\(s\)')
    Write-Text (Join-Path $dir 'docs\other.md') "# Other`n`n## Part one`n`n## Part two`n"
    Assert-GatePass 'links-core-pass' (Invoke-FixtureGate 'links-core-pass' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        'Links: 2 of 3 Markdown file\(s\): every link of the 2 changed, and the links to a changed path in 0 other\(s\); 3 relative link\(s\) checked, 1 with an anchor; 0 external',
        '\[gate\] Clippy: no crate selected', '\[gate\] PASS \(core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests\)')

    # app folder: with an appFolder entry in the policy the layers stage checks the layout of the
    # two scripts against the code and their notices against the entry, in core mode too; this
    # fixture has neither the code, the scripts nor the notice, so the license texts of the
    # linked packages are not checked
    $dir = New-Case 'app-folder'
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $policy = [IO.File]::ReadAllText($policyFile)
    $noticeEntry = '"notices": { "folder": "notices", "repository": ["LICENSE-MIT"], "sources": [], "assets": [], "own": ["crates/*/src/", "crates/*/tests/"], "thirdParty": { "folder": "third-party", "borrowed": [] } }'
    Write-Text $policyFile $policy.Replace('"testBins": {', '"appFolder": { "ps1": "ops/build-app.ps1", "cmd": "ops/build-app.cmd", ' + $noticeEntry + ' },' + "`n  " + '"testBins": {')
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'app-folder-in-the-core-gate' (Invoke-FixtureGate 'app-folder-in-the-core-gate' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        'app folder: crates/hbs_files/src/places\.rs is not there, so the engine beside the app \(hbs_files::engine_path\) is not read from it',
        'app folder: ops/build-app\.ps1 is not there', 'app folder: ops/build-app\.cmd is not there',
        'app folder: LICENSE-MIT, a notice of the app folder \(policy appFolder\.notices\), is not in the tree',
        'app folder: the license texts of the linked packages \(third-party/, policy appFolder\.notices\.thirdParty\) are not checked while the layout above has problems')
    Write-Text $policyFile $policy.Replace('"testBins": {', '"appFolder": { "ps1": "ops/build-app.ps1" },' + "`n  " + '"testBins": {')
    Assert-GateFail 'app-folder-entry-names-both-scripts' (Invoke-FixtureGate 'app-folder-entry-names-both-scripts' $dir @('-Mode', 'full')) 'layers' @(
        'app folder: the policy entry appFolder must name the two scripts \(ps1, cmd\)')
    Write-Text $policyFile $policy.Replace('"testBins": {', '"appFolder": { "ps1": "ops/build-app.ps1", "cmd": "ops/build-app.cmd" },' + "`n  " + '"testBins": {')
    Assert-GateFail 'app-folder-entry-names-the-notices' (Invoke-FixtureGate 'app-folder-entry-names-the-notices' $dir @('-Mode', 'full')) 'layers' @(
        'app folder: the policy entry appFolder has no notices entry')

    # app folder without problems: the third-party check of the layers stage and the whole of
    # tools\third-party.ps1 on a fixture tree (Test-ThirdPartyTreeCases)
    Test-ThirdPartyTreeCases

    # layers: a crate depends on a path package beside the tree, which no scan reads (review case
    # external-path-dep; the layers case has one inside the tree, under extern/)
    $dir = New-Case 'outside-package'
    $beside = 'beside-package' + $script:RunTag
    Write-Text (Join-Path $script:Root "$beside\old_plan\Cargo.toml") "[package]`nname = `"old_plan`"`nversion = `"0.0.0`"`nedition = `"2024`"`nlicense = `"MIT`"`n`n[workspace]`n"
    Write-Text (Join-Path $script:Root "$beside\old_plan\src\lib.rs") "//! Old crate.`npub struct $($names.Identifier);`n`npub fn old() -> usize {`n    0`n}`n"
    Write-CrateManifest $dir 'hbs_wire' @('hbs_text', 'old_plan')
    $manifest = Join-Path $dir 'crates\hbs_wire\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('old_plan = { path = "../old_plan" }', "old_plan = { path = `"../../../$beside/old_plan`" }"))
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`npub use old_plan::old;`n"
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'layers-outside-package' (Invoke-FixtureGate 'layers-outside-package' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        "path package old_plan \([^)]*\\$([regex]::Escape($beside))\\old_plan\) is not a workspace member; used by hbs_wire")

    # sources: a workspace crate compiles a file outside the repository through #[path] (review
    # case legacy-leak), in core and in full stage-end mode; the file holds a banned name and a
    # wire field name that no scan reads
    $dir = New-Case 'outside-path'
    $beside = 'beside-path' + $script:RunTag
    Write-Text (Join-Path $script:Root "$beside\old.rs") ("//! Old code beside the tree.`npub struct $($names.Identifier);`n`npub const RUNNER: &str = `"" + $names.Name + "`";`n`npub const FIELD: &str = `"probe_field`";`n")
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`n#[path = `"../../../../$beside/old.rs`"]`npub mod old;`n"
    Format-Case $dir
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_link/src/**')
    $named = '#\[path\] names "\.\./\.\./\.\./\.\./' + [regex]::Escape($beside) + '/old\.rs" \(outside the repository\)'
    Assert-GateFail 'sources-outside-path' (Invoke-FixtureGate 'sources-outside-path' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        ('hbs_link: crates/hbs_link/src/lib\.rs:\d+: \[sources\] ' + $named))
    Assert-GateFail 'sources-outside-path-full' (Invoke-FixtureGate 'sources-outside-path-full' $dir @('-Mode', 'full', '-StageEnd')) 'layers' @(
        ('\[sources\] ' + $named))

    # compiled sources (dep-info): data from outside the repository through a computed
    # include_str! path, a data file that .gitignore hides from the scans (read through a
    # literal path in the crate's own folder), and a module file that .gitignore hides; the
    # computed path makes hbs_wire an unresolved reader, which does not spare it this check
    $dir = New-Case 'compiled'
    $beside = 'beside-data' + $script:RunTag
    Write-Text (Join-Path $script:Root "$beside\old.txt") "old data`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\.gitignore') "secret.rs`nsecret.txt`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\src\secret.rs') "pub fn reach() -> bool {`n    std::net::TcpStream::connect(`"192.0.2.1:9`").is_ok()`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\src\secret.txt') "hidden data`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') ("`npub const OLD: &str = include_str!(concat!(env!(`"CARGO_MANIFEST_DIR`"), `"/../../../$beside/old.txt`"));`n" +
        "`npub const HIDDEN: &str = include_str!(`"secret.txt`");`n`npub mod secret;`n")
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'compiled-outside-and-unscanned' (Invoke-FixtureGate 'compiled-outside-and-unscanned' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        '\[gate\] Layers: ', 'Unresolved read: hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: include_str! argument is not one string literal',
        ('hbs_wire compiles [^\r\n]*\\' + [regex]::Escape($beside) + '\\old\.txt, which is not among the files the scans cover \(outside the repository, ignored by git, under target/ or below vendor/\)'),
        'hbs_wire compiles crates/hbs_wire/src/secret\.txt, which is not among the files the scans cover',
        'hbs_wire compiles crates/hbs_wire/src/secret\.rs, which its source scans do not read',
        'FAIL \[clippy\]: 3 compiled file\(s\) outside the scanned sources \(listed above\)')

    # clippy catches spawning through a function re-exported from hbs_rpc (the source scan cannot)
    $dir = New-Case 'clippy-spawn'
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') "`npub fn command(program: &str) -> std::process::Command {`n    std::process::Command::new(program)`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`npub fn start() -> bool {`n    hbs_rpc::command(`"probe`").spawn().is_ok()`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_rpc/src/**', 'path crates/hbs_link/src/**')
    Assert-GateFail 'clippy-spawn-through-rpc' (Invoke-FixtureGate 'clippy-spawn-through-rpc' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'disallowed method `std::process::Command::spawn`', '\[gate\] Layers: ')

    # clippy: an attribute cannot switch off a lint the gate relies on (review case spawn-allow)
    $dir = New-Case 'clippy-allow'
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') "`npub fn command(program: &str) -> std::process::Command {`n    std::process::Command::new(program)`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') @'

#[allow(clippy::disallowed_methods)]
pub fn start() -> bool {
    hbs_rpc::command("probe").spawn().is_ok()
}

#[allow(clippy::unwrap_used)]
pub fn first(values: &[u8]) -> u8 {
    *values.first().unwrap()
}

#[cfg_attr(not(test), allow(clippy::expect_used))]
pub fn second(values: &[u8]) -> u8 {
    *values.get(1).expect("two values")
}
'@
    Format-Case $dir
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_rpc/src/**', 'path crates/hbs_link/src/**')
    Assert-GateFail 'clippy-allow-is-refused' (Invoke-FixtureGate 'clippy-allow-is-refused' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'Clippy pass: non-test targets', 'allow\(clippy::disallowed_methods\) incompatible with previous forbid',
        'allow\(clippy::unwrap_used\) incompatible with previous forbid', 'allow\(clippy::expect_used\) incompatible with previous forbid')

    # clippy: the per-crate pure lists stand behind the scan (the fixture policy drops the scan rule)
    $dir = New-Case 'clippy-pure'
    $policyPath = Join-Path $dir 'tools\policy\layers.json'
    $policyText = [IO.File]::ReadAllText($policyPath)
    $withoutScan = $policyText.Replace('"appliesTo": ["@pure"],', '"appliesTo": [],')
    if ([string]::Equals($withoutScan, $policyText, [StringComparison]::Ordinal)) { throw 'the fixture layer policy has no pure rule in the form the clippy-pure case takes out' }
    Write-Text $policyPath $withoutScan
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') @'

pub fn sample() -> bool {
    let started = std::time::Instant::now();
    let _ = std::thread::spawn(|| ());
    println!("{started:?}");
    std::fs::read("x").is_ok()
}
'@
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'clippy-pure-lists' (Invoke-FixtureGate 'clippy-pure-lists' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'disallowed method `std::time::Instant::now`', 'disallowed method `std::thread::spawn`',
        'disallowed macro `std::println`', 'disallowed method `std::fs::read`')

    # clippy: a warning that -D warnings leaves (a clippy.toml path that does not resolve) fails
    $dir = New-Case 'clippy-warning'
    $template = Join-Path $dir 'tools\policy\clippy-pure.toml'
    Write-Text $template ([IO.File]::ReadAllText($template).Replace("disallowed-methods = [`n", "disallowed-methods = [`n    { path = `"std::fs::no_such_function`", reason = `"probe`" },`n"))
    foreach ($name in $script:PureCrates) { Copy-Item -LiteralPath $template -Destination (Join-Path $dir "crates\$name\clippy.toml") -Force }
    # The changed clippy.toml files select the pure crates.
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'clippy-config-warning' (Invoke-FixtureGate 'clippy-config-warning' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'hbs_text: warning: `std::fs::no_such_function` does not refer to a reachable function', 'clippy warning\(s\) left by -D warnings')

    # layers: fixture code (feature fixtures, src/fixtures/) is reached only from tests/ and from
    # inside src/fixtures/: a product path, an alias, a #[cfg(test)] module under src/ and a
    # crate:: path fail; the module declaration, tests/, src/fixtures/ calling the crate above,
    # and a variable, field or argument named fixtures pass.
    $dir = New-Case 'fixture-paths'
    Add-FixtureModules $dir
    Add-Text (Join-Path $dir 'crates\hbs_schema\src\lib.rs') @'

pub mod product;

pub fn direct() -> usize {
    hbs_text::fixtures::sample()
}

use hbs_text as text_crate;

pub fn aliased() -> usize {
    text_crate::fixtures::sample()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_is_four() {
        assert_eq!(fixtures::wide(), 4);
    }
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\product.rs') "pub fn own() -> usize {`n    crate::fixtures::wide()`n}`n"
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'fixture-paths' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'fixture-paths-refused' $result 'layers' @(
        'hbs_schema: crates/hbs_schema/src/lib\.rs:\d+: \[fixtures\] uses hbs_text::fixtures::sample outside tests/ and src/fixtures/',
        'hbs_schema: crates/hbs_schema/src/lib\.rs:\d+: \[fixtures\] uses text_crate::fixtures::sample outside',
        'hbs_schema: crates/hbs_schema/src/lib\.rs:\d+: \[fixtures\] uses fixtures::wide outside',
        'hbs_schema: crates/hbs_schema/src/product\.rs:2: \[fixtures\] uses crate::fixtures::wide outside')
    $fixtureLines = @($result.Text -split '\r?\n' | Where-Object { $_ -match '\[fixtures\]' })
    Record 'fixture-paths-allowed-places' ($fixtureLines.Count -eq 4) ("expected exactly the four refused paths (none from tests/, src/fixtures/, the module declarations " +
        "or names.rs), got: $($fixtureLines -join ' | ')")

    # The same crates without the refused paths pass the whole core gate (clippy and tests build
    # the fixture modules with --all-features).
    $dir = New-Case 'fixture-pass'
    Add-FixtureModules $dir
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GatePass 'fixture-paths-pass' (Invoke-FixtureGate 'fixture-paths-pass' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        'fixture paths checked in \d+ file\(s\) outside tests/ and src/fixtures/', 'cargo test -j 4 -p hbs_schema -p hbs_text|cargo test -j 4 -p hbs_text -p hbs_schema',
        '\[gate\] PASS \(core:')

    # layers: the default features, and a normal or build dependency, may not turn fixtures on;
    # a dev-dependency may. hbs_wire and hbs_link name hbs_text by another key (txt): a route
    # prints another crate's feature with the package's name (the manifest writes txt/extras)
    # and an optional dependency with the manifest's key (dep:txt), as tools\README.md says.
    $dir = New-Case 'fixture-features'
    Write-CrateManifest $dir 'hbs_text' @() "`n[features]`ndefault = [`"extras`"]`nextras = [`"fixtures`"]`nfixtures = []`n"
    Write-CrateManifest $dir 'hbs_script' @('hbs_text') "`n[features]`ndefault = [`"hbs_text/fixtures`"]`n"
    Write-CrateManifest $dir 'hbs_schema' @('hbs_text')
    $manifest = Join-Path $dir 'crates\hbs_schema\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('hbs_text = { path = "../hbs_text" }', 'hbs_text = { path = "../hbs_text", features = ["fixtures"] }'))
    Write-CrateManifest $dir 'hbs_catalog' @('hbs_schema') "`n[dev-dependencies]`nhbs_text = { path = `"../hbs_text`", features = [`"fixtures`"] }`n"
    Write-CrateManifest $dir 'hbs_wire' @() "`n[dependencies.txt]`npackage = `"hbs_text`"`npath = `"../hbs_text`"`n`n[features]`ndefault = [`"txt/extras`"]`n"
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire') ("`n[dependencies.txt]`npackage = `"hbs_text`"`npath = `"../hbs_text`"`noptional = true`nfeatures = [`"fixtures`"]`n" +
        "`n[features]`ndefault = [`"dep:txt`"]`n")
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'fixture-features' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'fixture-features-refused' $result 'layers' @(
        'hbs_text: its default features turn on fixtures \(default -> extras -> fixtures\)',
        'hbs_script: its default features turn on fixtures \(default -> hbs_text/fixtures\)',
        'hbs_schema -> hbs_text \(normal\) asks for features that turn on fixtures \(hbs_text/fixtures\); only dev-dependencies may')
    Record 'fixture-features-dev-dependency-passes' ($result.Text -notmatch 'hbs_catalog') 'the dev-dependency of hbs_catalog that asks for fixtures was refused'
    Assert-GateFail 'fixture-features-renamed-dependency' $result 'layers' @(
        'hbs_wire: its default features turn on fixtures \(default -> hbs_text/extras -> hbs_text/fixtures\)',
        'hbs_link: its default features turn on fixtures \(default -> dep:txt -> hbs_text/fixtures\)')
    Record 'fixture-features-renamed-dependency-by-package-name' ($result.Text -notmatch 'txt/') (
        "a route printed the manifest's key txt/ for another crate's feature: $(@($result.Text -split '\r?\n' | Where-Object { $_ -match 'txt/' }) -join ' | ')")

    # layers: routes to fixtures through other crates' features (review S1-T1 F2) and a bin that
    # requires fixtures (F1). hbs_text has no default features; its feature extras turns its
    # fixtures on. Refused: a normal dependency that asks for extras, default features that turn
    # on another crate's extras (directly and through a weak entry x?/extras), an optional
    # dependency asking for fixtures that the default features switch on, and the bin. Passes:
    # an optional dependency asking for fixtures that only the crate's own fixtures feature
    # switches on (how S1-C plans hbs_record).
    $dir = New-Case 'fixture-routes'
    Write-CrateManifest $dir 'hbs_text' @() "`n[features]`nextras = [`"fixtures`"]`nfixtures = []`n"
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire', 'hbs_text') ("`n[features]`nfixtures = [`"hbs_text/fixtures`"]`n" +
        "`n[[bin]]`nname = `"probe`"`npath = `"src/bin/probe.rs`"`nrequired-features = [`"fixtures`"]`n")
    $manifest = Join-Path $dir 'crates\hbs_link\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('hbs_text = { path = "../hbs_text" }', 'hbs_text = { path = "../hbs_text", features = ["extras"] }'))
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') "fn main() {}`n"
    Write-CrateManifest $dir 'hbs_wire' @('hbs_text') "`n[features]`ndefault = [`"hbs_text/extras`"]`n"
    Write-CrateManifest $dir 'hbs_schema' @() "`n[dependencies.hbs_text]`npath = `"../hbs_text`"`noptional = true`n`n[features]`ndefault = [`"hbs_text?/extras`"]`n"
    Write-CrateManifest $dir 'hbs_script' @() "`n[dependencies.hbs_text]`npath = `"../hbs_text`"`noptional = true`nfeatures = [`"fixtures`"]`n`n[features]`ndefault = [`"dep:hbs_text`"]`n"
    Write-CrateManifest $dir 'hbs_catalog' @('hbs_schema') "`n[dependencies.hbs_text]`npath = `"../hbs_text`"`noptional = true`nfeatures = [`"fixtures`"]`n`n[features]`nfixtures = [`"dep:hbs_text`"]`n"
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'fixture-routes' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'fixture-features-through-dependency-features' $result 'layers' @(
        'hbs_link -> hbs_text \(normal\) asks for features that turn on fixtures \(hbs_text/extras -> hbs_text/fixtures\); only dev-dependencies may',
        'hbs_wire: its default features turn on fixtures \(default -> hbs_text/extras -> hbs_text/fixtures\)',
        'hbs_schema: its default features turn on fixtures \(default -> hbs_text/extras -> hbs_text/fixtures\)',
        'hbs_script: its default features turn on fixtures \(default -> dep:hbs_text -> hbs_text/fixtures\)')
    Assert-GateFail 'fixture-features-bin-requires-fixtures' $result 'layers' @(
        'hbs_link: executable probe requires features that turn on fixtures \(fixtures\); an executable must build without fixture code')
    $routes = @($result.Text -split '\r?\n' | Where-Object { $_ -match 'turn on fixtures' })
    Record 'fixture-features-each-route-once' ($routes.Count -eq 5 -and $result.Text -notmatch 'hbs_catalog') (
        "expected the five routes above and none from hbs_catalog, got: $($routes -join ' | ')")

    # passing core case: a protected entry, owners plus a crate entry, a test module that allows
    # unwrap (tests may), the pure clippy lists resolving without warnings; the proof pack's
    # names in test code (an inline test module and a file declared #[cfg(test)]) and in a
    # fixtures folder pass
    $dir = New-Case 'core-pass'
    Add-Text (Join-Path $dir 'crates\hbs_schema\src\lib.rs') ("`npub fn twice(text: &str) -> usize {`n    width(text) * 2`n}`n`n#[cfg(test)]`nmod tests {`n    // A pack's unit such as $($names.PackUnit).`n    #[test]`n    fn twice_counts() {`n        assert_eq!(super::twice(`"a`"), 4);`n    }`n}`n`n#[cfg(test)]`n#[allow(clippy::unwrap_used)]`nmod helpers {`n    pub fn first(values: &[u8]) -> u8 {`n        *values.first().unwrap()`n    }`n`n    #[test]`n    fn first_value() {`n        assert_eq!(first(&[3]), 3);`n    }`n}`n" +
        "`n#[cfg(test)]`nmod pack_cases;`n")
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\pack_cases.rs') "//! Cases for the pack $($names.Pack).`n#[test]`nfn command_is_named() {`n    assert_eq!(`"$($names.PackCommand)`".len(), 10);`n}`n"
    Write-Text (Join-Path $dir 'crates\hbs_schema\src\fixtures\pack.txt') "$($names.PackType)`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') "`npub const OTHER: &str = `"other`";`n"
    Add-Text (Join-Path $dir 'crates\hbs_schema\Cargo.toml') "# reviewed manifest note`n"
    Format-Case $dir
    $scope = Write-Scope $dir @("base $script:Base", 'path crates/hbs_schema/src/**', 'path crates/hbs_wire/src/**', 'protected crates/hbs_schema/Cargo.toml', 'crate hbs_text')
    Assert-GatePass 'core-pass' (Invoke-FixtureGate 'core-pass' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        'Compile-time reads: 0 include_str!/include_bytes! call\(s\) in 0 crate\(s\); 0 unresolved',
        '(?m)^\[gate\] Selection: owners of changed files \[hbs_schema, hbs_wire\]; crate entries \[hbs_text\]; readers of changed files \[\]; unresolved readers \[\]\r?$',
        'cargo clippy -j 4 -p hbs_schema -p hbs_wire -p hbs_text --lib --bins --examples .*-F clippy::disallowed_methods .*-F clippy::unwrap_used',
        'cargo clippy -j 4 -p hbs_schema -p hbs_wire -p hbs_text --all-targets .*-F clippy::disallowed_methods .*-D clippy::unwrap_used',
        'Compiled sources: \d+ file\(s\) from \d+ dep-info file\(s\); all among the files the scans cover, every \.rs file scanned with its crate;',
        'cargo test -j 4 -p hbs_schema -p hbs_wire -p hbs_text',
        "Proof pack $($names.Pack): \d+ text file\(s\) read in .*; 3 name\(s\) in test code allowed, 0 line\(s\) refused",
        'Links: 0 of 0 Markdown file\(s\): every link of the 0 changed, and the links to a changed path in 0 other\(s\); 0 relative link\(s\) checked',
        '\[gate\] App folder: not checked \(no appFolder entry in the policy\)',
        'Layers: 7 workspace crate\(s\) checked', '\[gate\] PASS \(core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests\)')

    # tests: before the tests core mode builds the bins and the examples of the packages that
    # testBins lists for a selected crate. hbs_wire's test needs an example of hbs_link, which is
    # not selected (the example is in the case's base), so only that build makes it.
    $dir = New-Case 'test-executables'
    Write-Text (Join-Path $dir 'crates\hbs_link\examples\probe_example.rs') "fn main() {`n    assert_eq!(hbs_link::field_len(), 11);`n}`n"
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    Write-Text $policyFile ([IO.File]::ReadAllText($policyFile).Replace('"testBins": { "map": {} }', '"testBins": { "map": { "hbs_wire": ["hbs_link"] } }'))
    Format-Case $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'an example of hbs_link and a testBins entry'))
    $examplesBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    Write-Text (Join-Path $dir 'crates\hbs_wire\tests\example.rs') @'
//! The example of another package that core mode builds before the tests (testBins).
#[test]
fn the_example_of_hbs_link_is_built_before_the_tests() {
    let test = std::env::current_exe().expect("test executable");
    let folder = test
        .parent()
        .and_then(std::path::Path::parent)
        .expect("build folder");
    assert!(folder.join("examples").join("probe_example.exe").is_file());
}
'@
    Format-Case $dir
    $scope = Write-Scope $dir @("base $examplesBase", 'path crates/hbs_wire/**')
    Assert-GatePass 'tests-build-examples-of-test-packages' (Invoke-FixtureGate 'tests-build-examples-of-test-packages' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        '(?m)^\[gate\] Selection: owners of changed files \[hbs_wire\]; crate entries \[\]; readers of changed files \[\]; unresolved readers \[\]\r?$',
        '(?m)^> cargo build -j 4 -p hbs_link --bins --examples --all-features --locked --message-format=json\r?$',
        '(?m)^> cargo test -j 4 -p hbs_wire --all-features --locked --no-run --message-format=json\r?$',
        '(?m)^\[gate\] Executables for the tests: 1, each reported by cargo in this run with all features; built apart from the tests: \[hbs_link\]\r?$',
        '(?m)^> cargo test -j 4 -p hbs_wire --all-features --locked\r?$',
        'test the_example_of_hbs_link_is_built_before_the_tests \.\.\. ok')

    Test-ExecutableCases
    Test-ClippyCacheCases

    # compile-time reads: the core selection adds the crates whose source reads a changed file
    # (include_str!/include_bytes! with a literal path). The case adds hbs_ui and hbs_shell and
    # commits a new base in which these crates read files outside their code:
    #   hbs_ui     docs/spec/ux.md (src/ and tests/), its own assets/words.txt
    #   hbs_shell  docs/spec/ux.md (tests/), crates/hbs_ui/assets/words.txt (another crate's file)
    #   hbs_link   docs/Spec/UX.md (include_bytes!, the same file in other letter case)
    #   hbs_wire   docs/a.md (std::include_str!), b.md (a raw string), d.md (a ./ segment and a
    #              trailing comma), i.md (in another macro's arguments); it names docs/spec/ux.md
    #              only in a comment and in a string, which do not count
    $dir = New-Case 'reads'
    Write-WorkspaceManifest $dir (@($script:Crates.Keys) + @('hbs_ui', 'hbs_shell'))
    Write-CrateManifest $dir 'hbs_ui' @()
    Write-CrateManifest $dir 'hbs_shell' @('hbs_ui')
    Write-Text (Join-Path $dir 'docs\spec\ux.md') "ready`n"
    Write-Text (Join-Path $dir 'crates\hbs_ui\assets\words.txt') "one`ntwo`n"
    foreach ($name in @('a', 'b', 'd', 'i')) { Write-Text (Join-Path $dir "docs\$name.md") "$name`n" }
    Write-Text (Join-Path $dir 'crates\hbs_ui\src\lib.rs') @'
//! Fixture UI crate: reads the screen specification and its own word list at compile time.
pub const UX: &str = include_str!("../../../docs/spec/ux.md");
pub const WORDS: &str = include_str!("../assets/words.txt");
'@
    Write-Text (Join-Path $dir 'crates\hbs_ui\tests\ui.rs') @'
const UX: &str = include_str!("../../../docs/spec/ux.md");

#[test]
fn ui_reads_ux() {
    assert_eq!(hbs_ui::UX, UX);
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_shell\src\lib.rs') @'
//! Fixture shell crate: reads the word list of hbs_ui at compile time.
pub const WORDS: &str = include_str!("../../hbs_ui/assets/words.txt");

pub fn lines() -> usize {
    hbs_ui::UX.lines().count()
}
'@
    Write-Text (Join-Path $dir 'crates\hbs_shell\tests\shell.rs') @'
const UX: &str = include_str!("../../../docs/spec/ux.md");

#[test]
fn shell_reads_ux() {
    assert_eq!(hbs_shell::lines(), UX.lines().count());
    assert_eq!(hbs_shell::WORDS, hbs_ui::WORDS);
}
'@
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') "`npub const SPEC: &[u8] = include_bytes!(`"../../../docs/Spec/UX.md`");`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') @'

// include_str!("../../../docs/spec/ux.md") in a comment does not count.
pub const MENTION: &str = "include_str!(\"../../../docs/spec/ux.md\")";
pub const A: &str = std::include_str!("../../../docs/a.md");
pub const B: &[u8] = include_bytes!(r"../../../docs/b.md");
#[rustfmt::skip]
pub const D: &str = include_str!("../../../docs/./d.md",);

macro_rules! keep {
    ($e:expr) => {
        $e
    };
}

pub const I: &str = keep!(include_str!("../../../docs/i.md"));
'@
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'crates that read files at compile time'))
    $readsBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    $scope = Write-Scope $dir @("base $readsBase", 'path docs/**', 'path crates/hbs_ui/assets/**')
    # Only docs/spec/ux.md changes (acceptance 1 and 2 of S1-T3): hbs_ui and hbs_shell are
    # selected and their tests run, and so is hbs_link; hbs_wire, which reads other files and
    # names ux.md only in a comment and a string, is not, nor is any crate that reads nothing.
    Write-Text (Join-Path $dir 'docs\spec\ux.md') "ready`nchanged`n"
    $result = Invoke-FixtureGate 'reads-ux' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GatePass 'reads-ux-selects-its-readers' $result @(
        'Compile-time reads: 10 include_str!/include_bytes! call\(s\) in 4 crate\(s\); 0 unresolved',
        '(?m)^\[gate\] Selection: owners of changed files \[\]; crate entries \[\]; readers of changed files \[hbs_link \(docs/spec/ux\.md\), hbs_shell \(docs/spec/ux\.md\), hbs_ui \(docs/spec/ux\.md\)\]; unresolved readers \[\]\r?$',
        'cargo test -j 4 -p hbs_link -p hbs_shell -p hbs_ui --all-features', 'test ui_reads_ux \.\.\. ok', 'test shell_reads_ux \.\.\. ok',
        '(?m)^\[gate\] Compiled sources: \d+ file\(s\) from \d+ dep-info file\(s\); all among the files the scans cover, every \.rs file scanned with its crate; 8 compile-time read\(s\) of files outside their crate, each named in its source\r?$')
    $commands = @(Get-CargoCommands $result.Text)
    Record 'reads-ux-others-not-selected' ($commands.Count -eq 4 -and @($commands | Where-Object { $_ -match '-p hbs_(text|schema|script|catalog|rpc|wire)\b' }).Count -eq 0) (
        "expected four clippy and test commands (two passes, the build of the tests, the tests) without the crates that do not read docs/spec/ux.md, got: $($commands -join ' | ')")
    # The other forms of hbs_wire, and files inside crates: hbs_ui owns words.txt (not a reader of
    # it), hbs_shell reads it from another crate's directory.
    [void](Invoke-FixtureGit $dir @('checkout', '-q', '--', 'docs/spec/ux.md'))
    foreach ($name in @('a', 'b', 'd', 'i')) { Write-Text (Join-Path $dir "docs\$name.md") "$name changed`n" }
    Write-Text (Join-Path $dir 'crates\hbs_ui\assets\words.txt') "one`ntwo`nthree`n"
    $result = Invoke-FixtureGate 'reads-forms' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GatePass 'reads-forms-and-crate-files' $result @(
        '(?m)^\[gate\] Selection: owners of changed files \[hbs_ui\]; crate entries \[\]; readers of changed files \[hbs_shell \(crates/hbs_ui/assets/words\.txt\), hbs_wire \(docs/a\.md, docs/b\.md, docs/d\.md, docs/i\.md\)\]; unresolved readers \[\]\r?$',
        'cargo test -j 4 -p hbs_ui -p hbs_shell -p hbs_wire --all-features', 'test shell_reads_ux \.\.\. ok',
        '(?m)every \.rs file scanned with its crate; 7 compile-time read\(s\) of files outside their crate, each named in its source\r?$')

    # run-time reads (policy entry runReads, package UXR-FIN2): hbs_wire's test reads
    # docs/spec/glossary.md when it runs, which no compile-time read names. Declared in the policy,
    # a change of that file alone selects hbs_wire as its reader and runs that test. Then three
    # entries that fail layers: a crate whose source does not write the path (hbs_link), a file
    # the tree does not hold, a crate that is no workspace crate.
    $dir = New-Case 'run-reads'
    Write-Text (Join-Path $dir 'docs\spec\glossary.md') "one`n"
    Write-Text (Join-Path $dir 'crates\hbs_wire\tests\glossary.rs') @'
//! Reads the glossary when the test runs, not at compile time.
#[test]
fn the_glossary_is_read_when_the_test_runs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("docs/spec/glossary.md")).expect("the glossary");
    assert!(!text.is_empty());
}
'@
    $policyFile = Join-Path $dir 'tools\policy\layers.json'
    $declared = '"runReads": { "map": { "hbs_wire": ["docs/spec/glossary.md"] } },' + "`n  " + '"testBins": { "map": {} }'
    Write-Text $policyFile ([IO.File]::ReadAllText($policyFile).Replace('"testBins": { "map": {} }', $declared))
    Format-Case $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'a test that reads the glossary when it runs, declared'))
    $runBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    Write-Text (Join-Path $dir 'docs\spec\glossary.md') "one`ntwo`n"
    $scope = Write-Scope $dir @("base $runBase", 'path docs/**')
    Assert-GatePass 'run-reads-select-the-declared-reader' (Invoke-FixtureGate 'run-reads' $dir @('-Mode', 'core', '-Scope', $scope)) @(
        '(?m)^\[gate\] Run-time reads: 1 file\(s\) that the tests of 1 crate\(s\) read when they run \(policy entry runReads\)\r?$',
        '(?m)^\[gate\] Selection: owners of changed files \[\]; crate entries \[\]; readers of changed files \[hbs_wire \(docs/spec/glossary\.md\)\]; unresolved readers \[\]\r?$',
        'cargo test -j 4 -p hbs_wire --all-features', 'test the_glossary_is_read_when_the_test_runs \.\.\. ok')
    $wrong = '"runReads": { "map": { "hbs_wire": ["docs/spec/glossary.md", "docs/spec/absent.md"], "hbs_link": ["docs/spec/glossary.md"], "hbs_none": ["docs/spec/glossary.md"] } },' + "`n  " + '"testBins": { "map": {} }'
    Write-Text $policyFile ([IO.File]::ReadAllText($policyFile).Replace($declared, $wrong))
    $scope = Write-Scope $dir @("base $runBase", 'path docs/**', 'protected tools/policy/layers.json')
    Assert-GateFail 'run-reads-entries-that-do-not-hold' (Invoke-FixtureGate 'run-reads-wrong' $dir @('-Mode', 'core', '-Scope', $scope)) 'layers' @(
        "runReads: hbs_wire reads 'docs/spec/absent\.md', which is no file of the tree",
        "runReads: no \.rs file of hbs_link names 'docs/spec/glossary\.md', the read the entry declares",
        "runReads: 'hbs_none' is no workspace crate")

    # compile-time reads the scan cannot resolve (acceptance 3): an argument that is not one
    # string literal (concat!), a call in a macro_rules! body, a backslash, an absolute path and
    # one that leaves the repository (the last two under cfg(any()), never compiled). Each is
    # printed with its file and line. Such a crate is selected when a changed file is not a .rs
    # file, and not when only .rs files changed; the compiled-sources check leaves it out.
    $dir = New-Case 'reads-unresolved'
    foreach ($name in @('e', 'f', 'g', 'other')) { Write-Text (Join-Path $dir "docs\$name.md") "$name`n" }
    Add-Text (Join-Path $dir 'crates\hbs_rpc\src\lib.rs') @'

pub const E: &str = include_str!(concat!("../../../docs/", "e.md"));

macro_rules! notes {
    () => {
        include_str!("../../../docs/f.md")
    };
}

pub fn notes() -> &'static str {
    notes!()
}
'@
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') @'

pub const G: &str = include_str!("..\\..\\..\\docs\\g.md");

#[cfg(any())]
pub const ABSOLUTE: &str = include_str!("/fixture-absent.md");

#[cfg(any())]
pub const OUTSIDE: &str = include_str!("../../../../fixture-absent.md");
'@
    Format-Case $dir
    [void](Invoke-FixtureGit $dir @('add', '-A'))
    [void](Invoke-FixtureGit $dir @('commit', '-q', '-m', 'reads the scan cannot resolve'))
    $unresolvedBase = (Invoke-FixtureGit $dir @('rev-parse', 'HEAD')).Trim()
    $scope = Write-Scope $dir @("base $unresolvedBase", 'path docs/**', 'path crates/hbs_script/src/**')
    $rpc = Join-Path $dir 'crates\hbs_rpc\src\lib.rs'
    $link = Join-Path $dir 'crates\hbs_link\src\lib.rs'
    $lines = @(
        "hbs_rpc: crates/hbs_rpc/src/lib.rs:$(Get-LineOf $rpc 'concat!'): include_str! argument is not one string literal"
        "hbs_rpc: crates/hbs_rpc/src/lib.rs:$(Get-LineOf $rpc 'docs/f.md'): include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)"
        "hbs_link: crates/hbs_link/src/lib.rs:$(Get-LineOf $link 'g.md'): include_str! argument holds a backslash (the scan does not tell an escape from a raw string; write the path with /)"
        "hbs_link: crates/hbs_link/src/lib.rs:$(Get-LineOf $link '"/fixture-absent'): include_str! names `"/fixture-absent.md`", which is absolute or leaves the repository"
        "hbs_link: crates/hbs_link/src/lib.rs:$(Get-LineOf $link '"../../../../fixture-absent'): include_str! names `"../../../../fixture-absent.md`", which is absolute or leaves the repository"
    )
    Write-Text (Join-Path $dir 'docs\other.md') "other changed`n"
    $result = Invoke-FixtureGate 'reads-unresolved' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GatePass 'reads-unresolved-selected' $result (@(
        'Compile-time reads: 5 include_str!/include_bytes! call\(s\) in 2 crate\(s\); 5 unresolved \(the source does not name the file\)',
        '(?m)^\[gate\] Selection: owners of changed files \[\]; crate entries \[\]; readers of changed files \[\]; unresolved readers \[hbs_link, hbs_rpc\]\r?$',
        'Note: unresolved readers \[hbs_link, hbs_rpc\] selected: 1 changed file\(s\) are not \.rs files',
        'cargo test -j 4 -p hbs_link -p hbs_rpc --all-features',
        '(?m)every \.rs file scanned with its crate; 0 compile-time read\(s\) of files outside their crate, each named in its source \(not checked for the unresolved readers \[hbs_link, hbs_rpc\]\)\r?$') +
        @($lines | ForEach-Object { '(?m)^\[gate\] Unresolved read: ' + [regex]::Escape($_) + '\r?$' }))
    Record 'reads-unresolved-each-printed' (@($result.Text -split '\r?\n' | Where-Object { $_ -match '^\[gate\] Unresolved read: ' }).Count -eq 5) 'expected exactly five unresolved reads'
    [void](Invoke-FixtureGit $dir @('checkout', '-q', '--', 'docs/other.md'))
    Add-Text (Join-Path $dir 'crates\hbs_script\src\lib.rs') "`npub fn twice(text: &str) -> usize {`n    lines(text) * 2`n}`n"
    $result = Invoke-FixtureGate 'reads-unresolved-rust-only' $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GatePass 'reads-unresolved-not-selected-for-rust-changes' $result @(
        '(?m)^\[gate\] Selection: owners of changed files \[hbs_script\]; crate entries \[\]; readers of changed files \[\]; unresolved readers \[\]\r?$',
        'Note: unresolved readers \[hbs_link, hbs_rpc\] not selected: every changed file is a \.rs file',
        'cargo test -j 4 -p hbs_script --all-features')
    $commands = @(Get-CargoCommands $result.Text)
    Record 'reads-unresolved-rust-only-commands' ($commands.Count -eq 4 -and @($commands | Where-Object { $_ -match '-p hbs_(link|rpc)\b' }).Count -eq 0) (
        "expected four clippy and test commands (two passes, the build of the tests, the tests) without hbs_link and hbs_rpc, got: $($commands -join ' | ')")

    # compiled sources: a crate compiles a file outside it that none of its compile-time reads
    # names, through a renamed include_str! and through a macro of another crate; the core
    # selection could not see these reads, so clippy fails
    $dir = New-Case 'reads-unnamed'
    Write-Text (Join-Path $dir 'docs\spec\ux.md') "ready`n"
    Write-Text (Join-Path $dir 'docs\notes.md') "notes`n"
    Add-Text (Join-Path $dir 'crates\hbs_wire\src\lib.rs') @'

#[macro_export]
macro_rules! data {
    ($path:literal) => {
        include_str!($path)
    };
}
'@
    Add-Text (Join-Path $dir 'crates\hbs_link\src\lib.rs') @'

use std::include_str as text;

pub const UX: &str = text!("../../../docs/spec/ux.md");
pub const NOTES: &str = hbs_wire::data!("../../../docs/notes.md");
'@
    Format-Case $dir
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFail 'reads-unnamed-in-dep-info' (Invoke-FixtureGate 'reads-unnamed' $dir @('-Mode', 'core', '-Scope', $scope)) 'clippy' @(
        'Unresolved read: hbs_wire: crates/hbs_wire/src/lib\.rs:\d+: include_str! inside a macro_rules! body',
        'hbs_link compiles docs/spec/ux\.md, which no include_str!/include_bytes! in its source names',
        'hbs_link compiles docs/notes\.md, which no include_str!/include_bytes! in its source names',
        '2 compile-time read\(s\) that the source does not name \(listed above\)')

    # format
    $dir = New-Case 'format'
    $lib = Join-Path $dir 'crates\hbs_text\src\lib.rs'
    [IO.File]::WriteAllBytes($lib, $script:Utf8.GetBytes(([IO.File]::ReadAllText($lib)).Replace("`n", "`r`n")))
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFailBoth 'format-crlf' $dir @('-Mode', 'core', '-Scope', $scope) 'format' @('LF required; CR byte found: crates/hbs_text/src/lib\.rs')
    $dir = New-Case 'rustfmt'
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') "pub fn   badly_formatted( ) -> u8 {1}`n"
    $scope = Write-Scope $dir @() -Permissive
    Assert-GateFailBoth 'format-rustfmt' $dir @('-Mode', 'core', '-Scope', $scope) 'format' @('cargo fmt failed')
    # format: cmd.exe scripts are ASCII with CRLF line ends (in any letter case of .cmd, in any
    # folder); every other source keeps LF.
    $dir = New-Case 'format-cmd'
    Write-Bytes (Join-Path $dir 'tools\lf.cmd') $script:Utf8.GetBytes("@echo off`nexit /b 0`n")
    Write-Bytes (Join-Path $dir 'tools\cr.cmd') $script:Utf8.GetBytes("@echo off`r`nexit /b 0`r")
    Write-Bytes (Join-Path $dir 'tools\mixed.cmd') $script:Utf8.GetBytes("@echo off`r`nrem one line`nexit /b 0`r`n")
    Write-Bytes (Join-Path $dir 'ops\wide.cmd') $script:Utf8.GetBytes("@echo off`r`nrem " + $script:Hangul + "`r`n")
    Write-Bytes (Join-Path $dir 'docs\upper.CMD') $script:Utf8.GetBytes("@echo off`n")
    Write-Bytes (Join-Path $dir 'ops\good.cmd') $script:Utf8.GetBytes("@echo off`r`nexit /b 0`r`n")
    Write-Bytes (Join-Path $dir 'tools\policy\notes.cmd') $script:Utf8.GetBytes("@echo off`r`n")
    Write-Bytes (Join-Path $dir 'crates\hbs_text\src\crlf.ps1') $script:Utf8.GetBytes("# x`r`n")
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'format-cmd' $dir @('-Mode', 'core', '-Scope', $scope)
    Test-SameThroughCmd 'format-cmd-crlf-and-ascii' $result $dir @('-Mode', 'core', '-Scope', $scope)
    Assert-GateFail 'format-cmd-crlf-and-ascii' $result 'format' @(
        'CRLF required in cmd\.exe scripts; LF without CR found: tools/lf\.cmd', 'CRLF required in cmd\.exe scripts; CR without LF found: tools/cr\.cmd',
        'CRLF required in cmd\.exe scripts; LF without CR found: tools/mixed\.cmd', 'cmd\.exe scripts must be ASCII: ops/wide\.cmd',
        'CRLF required in cmd\.exe scripts; LF without CR found: docs/upper\.CMD', 'LF required; CR byte found: crates/hbs_text/src/crlf\.ps1',
        'FAIL \[format\]: 6 source format problem\(s\)')
    Record 'format-cmd-well-formed-pass' ($result.Text -notmatch 'good\.cmd' -and $result.Text -notmatch 'notes\.cmd') 'a well-formed .cmd file was reported'
    $dir = New-Case 'format-cmd-pass'
    Write-Bytes (Join-Path $dir 'ops\good.cmd') $script:Utf8.GetBytes("@echo off`r`nexit /b 0`r`n")
    Write-Bytes (Join-Path $dir 'tools\last.cmd') $script:Utf8.GetBytes("@echo off`r`nexit /b 0")
    $scope = Write-Scope $dir @() -Permissive
    Assert-GatePass 'format-cmd-passes' (Invoke-FixtureGate 'format-cmd-pass' $dir @('-Mode', 'core', '-Scope', $scope))
    # format: no try with three or more catch clauses in a .ps1 file under tools/ or ops/ (in any
    # letter case and folder below them), each named with file, line and count, and a script there
    # that does not parse; the tries with two clauses or fewer (nested, and words in comments and
    # strings) are not named, nor a script with three clauses outside tools/ and ops/. Core mode
    # counts the changed scripts only: the copies of the gate's own scripts in the fixture
    # (tools\gate.ps1, lib\tokens.ps1, ...) are not changed. Four problems in all.
    $dir = New-Case 'format-catch'
    Write-Text (Join-Path $dir 'tools\three.ps1') (Get-CatchScript 'Three')
    Write-Text (Join-Path $dir 'ops\lib\nested.PS1') (Get-CatchScript 'NestedRejected')
    Write-Text (Join-Path $dir 'tools\broken.ps1') (Get-CatchScript 'TwoParseErrors')
    Write-Text (Join-Path $dir 'tools\accepted.ps1') ((Get-CatchScript 'NestedAccepted') + (Get-CatchScript 'OneWithIs') + (Get-CatchScript 'WordsOnly'))
    Write-Text (Join-Path $dir 'crates\hbs_text\src\three.ps1') (Get-CatchScript 'Three')
    $scope = Write-Scope $dir @() -Permissive
    $result = Invoke-FixtureGate 'format-catch' $dir @('-Mode', 'core', '-Scope', $scope)
    # Through tools\gate.cmd too, from a PATH that finds PowerShell first: the rule needs it.
    Test-SameThroughCmd 'format-catch-clauses' $result $dir @('-Mode', 'core', '-Scope', $scope) @{ PATH = $PSHOME + ';' + $script:CmdPath }
    $lines = @((Get-CrowdedTryPattern 'tools/three.ps1' 2 3), (Get-CrowdedTryPattern 'ops/lib/nested.PS1' 3 4), (Get-CrowdedTryPattern 'ops/lib/nested.PS1' 5 3),
        ('^' + [regex]::Escape('tools/broken.ps1:4: does not parse as PowerShell (The Try statement is missing its Catch or Finally block and 1 more parse error(s))')))
    Assert-GateFail 'format-catch-clauses' $result 'format' (@($lines | ForEach-Object { '(?m)^\[gate\]   ' + $_.Substring(1) }) + @('FAIL \[format\]: 4 source format problem\(s\)'))
    Record 'format-catch-clauses-accepted-not-named' ($result.Text -notmatch 'accepted\.ps1' -and $result.Text -notmatch 'src/three\.ps1' -and $result.Text -notmatch 'tools/(gate|cargo)\.ps1|tools/lib/') (
        'a script the rule accepts or does not cover was named (log: logs\format-catch.log)')

    # dependencies: a forbidden license reaches cargo-deny through the metadata rewrite. The
    # package comes from vendor\ as tools\vendor.ps1 lays it out (the template's .cargo\config.toml
    # takes crates.io from there), because path packages outside the workspace fail the layers
    # stage. The vendor stage passes it: it checks the folder, cargo-deny the license.
    $dir = New-Case 'license'
    Write-FixturePackage $dir 'probe_gpl-0.0.0' ([ordered]@{ 'Cargo.toml' = "[package]`nname = `"probe_gpl`"`nversion = `"0.0.0`"`nedition = `"2024`"`nlicense = `"GPL-3.0-only`"`n"; 'src/lib.rs' = "//! Synthetic external crate.`n" }) ''
    Write-Text (Join-Path $dir 'vendor\.gitignore') $script:FixtureVendorIgnore
    Write-CrateManifest $dir 'hbs_wire' @('hbs_text', 'probe_gpl')
    $manifest = Join-Path $dir 'crates\hbs_wire\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('probe_gpl = { path = "../probe_gpl" }', 'probe_gpl = "=0.0.0"'))
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $scope = Write-Scope $dir @('path vendor/**') -Permissive
    Assert-GateFail 'dependencies-license' (Invoke-FixtureGate 'dependencies-license' $dir @('-Mode', 'core', '-Scope', $scope)) 'dependencies' @('(?s)rejected.*GPL-3\.0-only',
        '\[gate\] Vendored sources: vendor/ holds the 1 external package\(s\) of Cargo\.lock \(1 from crates\.io, 0 from 0 git source\(s\)\): 1 with their sources')

    Test-VendorGateCases

    # full mode: the stage-stub marker and a subset marker outside its stage-end crate pass
    # without -StageEnd (Test-ListCases has the stage-end cases). The crates have fixture modules
    # (hbs_text, hbs_schema) and an executable (probe in hbs_link, through hbs_wire on hbs_text)
    # that builds with default features, with fixtures off as cargo reports.
    $dir = New-Case 'full'
    Add-FixtureModules $dir
    $outside = "`n/// Skeleton error.`n#[derive(Debug)]`npub enum Stub {`n    " + $names.Marker + ",`n}`n`n/// Subset boundary.`n#[derive(Debug)]`npub enum Subset {`n    " + $names.Subset + ",`n}`n"
    Add-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') $outside
    Add-Text (Join-Path $dir "crates\$($names.SubsetCrate)\src\lib.rs") ("`n/// Subset boundary.`n#[derive(Debug)]`npub enum Subset {`n    " + $names.Subset + ",`n}`n")
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') "fn main() {`n    assert_eq!(hbs_link::field_len(), 11);`n}`n"
    Format-Case $dir
    Assert-GatePass 'full-pass' (Invoke-FixtureGate 'full-pass' $dir @('-Mode', 'full')) @(
        "marker $($names.Marker) found 1 time", "Subset marker $($names.Subset) found 2 time\(s\), 1 outside \[$($names.SubsetCrate)\]",
        'cargo clippy -j 4 --workspace --lib --bins --examples', 'cargo clippy -j 4 --workspace --all-targets',
        'Compile-time reads: 0 include_str!/include_bytes! call\(s\) in 0 crate\(s\); 0 unresolved', '(?m)^\[gate\] Selection: whole workspace\r?$',
        '(?m)every \.rs file scanned with its crate; 0 compile-time read\(s\) of files outside their crate, each named in its source\r?$',
        'cargo clippy -j 4 --workspace --lib --bins --examples --target-dir target/clippy-non-test --all-features ',
        'Executables to build with default features \(no --all-features\): probe \(hbs_link\)',
        '(?m)^> cargo build -j 4 --workspace --bins --locked --message-format=json\r?$',
        'Executables built with default features: probe \(hbs_link\); [1-9]\d* workspace crate\(s\) built, none with fixtures on; that build took [0-9.,]+ s',
        '(?m)^> cargo test -j 4 --workspace --all-features --locked --no-run --message-format=json\r?$',
        '(?m)^\[gate\] Executables for the tests: 1, each reported by cargo in this run with all features; built apart from the tests: \[hbs_link\]\r?$',
        '(?m)^> cargo test -j 4 --workspace --all-features --locked\r?$',
        '\[gate\] PASS \(full: inputs, toolchain, format, links, vendor, layers, scans, dependencies, clippy, tests\)')
    # The same tree without the stage-stub marker and the subset marker outside the stage-end
    # crate passes at stage end: the marker in the stage-end crate stays.
    $lib = Join-Path $dir 'crates\hbs_text\src\lib.rs'
    $libText = [IO.File]::ReadAllText($lib)
    if (-not $libText.Contains($outside)) { throw 'the full case no longer holds the markers it takes out for the stage-end run' }
    Write-Text $lib $libText.Replace($outside, '')
    Assert-GatePass 'full-stage-end-pass' (Invoke-FixtureGate 'full-stage-end-pass' $dir @('-Mode', 'full', '-StageEnd')) @(
        "marker $($names.Marker) found 0 time", "Subset marker $($names.Subset) found 1 time\(s\), 0 outside \[$($names.SubsetCrate)\]",
        '\[gate\] PASS \(full, stage-end: inputs, toolchain, format, links, vendor, layers, scans, dependencies, clippy, tests\)')

    # full mode: an executable that cargo skips in the default-feature build (its
    # required-features are off by default; none of them reaches fixtures, so layers passes)
    # fails, and is never reported as built (review S1-T1 F1)
    $dir = New-Case 'full-required'
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire') "`n[features]`nextra = []`n`n[[bin]]`nname = `"probe`"`npath = `"src/bin/probe.rs`"`nrequired-features = [`"extra`"]`n"
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') "fn main() {}`n"
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $result = Invoke-FixtureGate 'full-required-features' $dir @('-Mode', 'full')
    Assert-GateFail 'full-required-features' $result 'tests' @(
        'Executables to build with default features \(no --all-features\): probe \(hbs_link\)',
        'executable probe \(hbs_link\) was not built \(required-features \[extra\]\): cargo skips a bin whose required features are off',
        'the default-feature build of the executables did not show them building without fixture code \(1 problem')
    Record 'full-required-features-not-claimed' ($result.Text -notmatch 'Executables built with default features') 'the skipped executable was reported as built'

    # full mode: the build itself is judged by cargo's report, not only by the layers check.
    # With that check taken out of this fixture's gate, a normal dependency that asks for a
    # feature turning hbs_text's fixtures on (review S1-T1 F2) builds with default features and
    # still fails, because cargo reports hbs_text built with fixtures.
    $dir = New-Case 'full-fixtures-on'
    $gate = Join-Path $dir 'tools\gate.ps1'
    $gateText = [IO.File]::ReadAllText($gate)
    $call = "    `$errors += @(Test-FixtureFeatures `$model)`n"
    if (-not $gateText.Contains($call)) { throw 'tools\gate.ps1 no longer calls Test-FixtureFeatures the way the full-fixtures-on case removes it' }
    Write-Text $gate $gateText.Replace($call, '')
    Write-CrateManifest $dir 'hbs_text' @() "`n[features]`nextras = [`"fixtures`"]`nfixtures = []`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') ("//! Fixture pure crate (tier 0).`npub fn text_len(text: &str) -> usize {`n    text.len()`n}`n" +
        "`n#[cfg(feature = `"fixtures`")]`npub fn sample_value() -> usize {`n    7`n}`n")
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire', 'hbs_text')
    $manifest = Join-Path $dir 'crates\hbs_link\Cargo.toml'
    Write-Text $manifest ([IO.File]::ReadAllText($manifest).Replace('hbs_text = { path = "../hbs_text" }', 'hbs_text = { path = "../hbs_text", features = ["extras"] }'))
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') "fn main() {`n    let value = hbs_text::sample_value();`n    assert_eq!(value, 7);`n}`n"
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $result = Invoke-FixtureGate 'full-fixtures-on' $dir @('-Mode', 'full')
    Assert-GateFail 'full-default-build-fixtures-on' $result 'tests' @(
        '\[gate\] Layers: ', 'Executables to build with default features \(no --all-features\): probe \(hbs_link\)',
        'hbs_text \(lib target hbs_text\) was built with the features \[extras, fixtures\]; fixtures must stay off without --all-features',
        'the default-feature build of the executables did not show them building without fixture code')
    Record 'full-default-build-fixtures-on-not-claimed' ($result.Text -notmatch 'Executables built with default features') 'a build with fixtures on was reported as without them'
    # Review S1-T1 F5: the line before the build says only how the build is asked for. What it
    # turned on is known from cargo's report afterwards, so no earlier line says the build is
    # without fixtures (here it was built with them).
    $before = @($result.Text -split '\r?\n' | Where-Object { $_ -match '^\[gate\] Executables to build' })
    Record 'full-default-build-fixtures-on-no-claim-before-build' ($before.Count -eq 1 -and
        $before[0] -ceq '[gate] Executables to build with default features (no --all-features): probe (hbs_link)' -and $result.Text -notmatch 'without fixtures') (
        "lines before the build: $($before -join ' | '); lines saying 'without fixtures': $(@($result.Text -split '\r?\n' | Where-Object { $_ -match 'without fixtures' }) -join ' | ')")

    # full mode: an executable that builds only with the fixtures feature fails (the product
    # function it calls exists only behind the feature; no fixture path names it)
    $dir = New-Case 'full-features'
    Write-CrateManifest $dir 'hbs_text' @() "`n[features]`nfixtures = []`n"
    Write-Text (Join-Path $dir 'crates\hbs_text\src\lib.rs') ("//! Fixture pure crate (tier 0).`npub fn text_len(text: &str) -> usize {`n    text.len()`n}`n" +
        "`n#[cfg(feature = `"fixtures`")]`npub fn sample_value() -> usize {`n    7`n}`n")
    Write-CrateManifest $dir 'hbs_link' @('hbs_rpc', 'hbs_wire', 'hbs_text')
    Write-Text (Join-Path $dir 'crates\hbs_link\src\bin\probe.rs') "fn main() {`n    let value = hbs_text::sample_value();`n    assert_eq!(value, 7);`n}`n"
    Invoke-FixtureCargo $dir @('generate-lockfile', '--offline')
    Format-Case $dir
    $result = Invoke-FixtureGate 'full-default-features-build' $dir @('-Mode', 'full')
    Assert-GateFail 'full-default-features-build' $result 'tests' @(
        '\[gate\] Compiled sources: ',
        'Executables to build with default features \(no --all-features\): probe \(hbs_link\)', 'cannot find function .sample_value. in crate .hbs_text.',
        'cargo build --workspace --bins --locked \(default features, no --all-features\) failed \(exit \d+\): the executables must build without the fixtures feature')
    Record 'full-default-features-build-not-claimed' ($result.Text -notmatch 'Executables built with default features') 'a failed build was reported as built'

    # The runs through tools\gate.cmd above started no PowerShell but the one of the catch
    # clause case, whose PATH found the real one before the trap (Test-CmdEntry has the rest).
    if ($null -ne $script:GateCmd) {
        $trapped = @(Get-ChildItem -LiteralPath (Join-Path $script:GateCmd.Trap 'calls') -ErrorAction SilentlyContinue)
        Record 'gate-cmd-same-trees-start-no-powershell' ($trapped.Count -eq 0) "started: $(@($trapped | ForEach-Object { $_.Name }) -join ', ')"
    }
}

# ---- main -----------------------------------------------------------------------------------

$realToken = $null
$previousCeiling = $env:GIT_CEILING_DIRECTORIES
$previousConsoleEncoding = [Console]::OutputEncoding
try {
    [Console]::OutputEncoding = $script:Utf8
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'cargo is not on PATH; run .\ops\env.ps1 first.' }
    if (-not $script:Root.EndsWith('\target\gate-selftest')) { throw "Unexpected fixture root $script:Root" }
    if (Test-Path -LiteralPath $script:Root) { Remove-Item -LiteralPath $script:Root -Recurse -Force }
    [void][IO.Directory]::CreateDirectory($script:Logs)
    $env:GIT_CEILING_DIRECTORIES = $script:Root
    $realToken = Enter-HbsBuildToken -LockDir (Get-HbsTokenDir $script:Repo) -Worktree $script:Repo -Command 'tools/test-gate.ps1 (fixture builds)'

    Test-Scanner
    Test-MarkdownCases
    Test-CatchClauseCases
    Test-Tokens
    Test-Hook
    Test-WorktreeScript
    Test-ToolchainFile
    Test-ThisRepository
    Test-CmdEntry
    Test-VendorCases
    New-Template 'template' $script:Repo
    Test-ListCases
    Test-GateCases
    # The same list cases once more, on a template from a source whose policy lists differ from
    # the repository's (names added and taken out): whether they pass may not depend on the lists.
    $other = New-OtherListsSource
    New-Template 'template-other-lists' $other
    $script:RunTag = '.other-lists'
    try { Test-ListCases } finally { $script:RunTag = '' }
} catch {
    Record 'harness' $false $_.Exception.Message
} finally {
    Exit-HbsBuildToken $realToken
    $env:GIT_CEILING_DIRECTORIES = $previousCeiling
    [Console]::OutputEncoding = $previousConsoleEncoding
}

$summary = "$($script:Passed.Count) passed, $($script:Failed.Count) failed"
Write-Text (Join-Path $script:Logs 'summary.log') ((@($script:Passed | ForEach-Object { "ok   $_" }) + @($script:Failed | ForEach-Object { "FAIL $_" }) -join "`n") + "`n")
if ($script:Failed.Count -gt 0) {
    foreach ($failure in $script:Failed) { Write-Host "[test-gate]   $failure" }
    Write-Host "[test-gate] FAIL ($summary)"
    exit 1
}
Write-Host "[test-gate] PASS ($summary)"
exit 0

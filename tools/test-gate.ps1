# T001 mutation checks. Run only while this worktree is exclusively available.
# The mutations are never committed; original input bytes are restored per case.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Brief,
    [string]$Tree = (Get-Location).Path
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:ProbeRoot = (Resolve-Path -LiteralPath $Tree).ProviderPath.TrimEnd('\', '/')
$script:ProbeBrief = (Resolve-Path -LiteralPath $Brief).ProviderPath
$script:ProbeGate = Join-Path $script:ProbeRoot 'tools/gate.ps1'
$script:ProbeLogs = Join-Path $script:ProbeRoot 'target/gate-tests'
$script:ProbeUtf8 = New-Object Text.UTF8Encoding($false)
$script:ProbeResults = New-Object 'Collections.Generic.List[string]'
$script:ProbeOriginals = @{}
$outsidePath = Join-Path $script:ProbeRoot 'gate-outside-probe.txt'
$externalRoot = Join-Path $script:ProbeRoot 'target/review-probe/ext'
$externalManifest = Join-Path $externalRoot 'Cargo.toml'
$externalSource = Join-Path $externalRoot 'src/lib.rs'
$transitiveRoot = Join-Path $script:ProbeRoot 'target/review-probe/transitive'
$transitiveManifest = Join-Path $transitiveRoot 'Cargo.toml'
$transitiveSource = Join-Path $transitiveRoot 'src/lib.rs'
$outsideCreated = $false
$fixtureCreated = $false
$pushed = $false
$previousConsoleEncoding = [Console]::OutputEncoding

function Write-ProbeText([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText($Path, $Text.Replace("`r`n", "`n"), $script:ProbeUtf8)
}

function Restore-ProbeInputs {
    foreach ($path in $script:ProbeOriginals.Keys) {
        [IO.File]::WriteAllBytes($path, $script:ProbeOriginals[$path])
    }
}

function Get-ProbeOriginalText([string]$RelativePath) {
    return $script:ProbeUtf8.GetString($script:ProbeOriginals[(Join-Path $script:ProbeRoot $RelativePath)])
}

function Invoke-ProbeCommand([string]$Program, [string[]]$Arguments, [string]$LogName) {
    # PowerShell 5.1 represents redirected native stderr as ErrorRecord objects.
    # Capture them as text, then judge success by the native process exit code.
    $previousPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $lines = @(& $Program @Arguments 2>&1 | ForEach-Object {
            if ($_ -is [Management.Automation.ErrorRecord]) { $_.Exception.Message }
            else { $_.ToString() }
        })
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previousPreference
    }
    $text = $lines -join "`n"
    Write-ProbeText (Join-Path $script:ProbeLogs $LogName) ($text + "`n")
    return [pscustomobject]@{ Code = $code; Text = $text }
}

function Invoke-GateProbe([string]$Name, [string]$Stage, [string]$Reason, [bool]$ShouldPass = $false,
    [string]$InputBrief = $script:ProbeBrief, [string]$InputTree = $script:ProbeRoot,
    [string[]]$FixturePaths = @()) {
    if ($FixturePaths.Count -gt 0) {
        if (-not $ShouldPass) { throw 'Only positive probes may authorize fixture paths.' }
        $InputBrief = New-FixtureBrief $Name $InputBrief $FixturePaths
    }
    $arguments = @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script:ProbeGate,
        '-Tree', $InputTree
    )
    if ($InputBrief) { $arguments += @('-Brief', $InputBrief) }
    $result = Invoke-ProbeCommand 'powershell.exe' $arguments ($Name + '.log')
    if ($ShouldPass) {
        if ($result.Code -ne 0 -or $result.Text -notmatch '\[gate\] PASS ') {
            throw "$Name expected PASS; exit=$($result.Code). See $Name.log.`n$($result.Text)"
        }
    } else {
        $stagePattern = '\[gate\] FAIL \[' + [regex]::Escape($Stage) + '\]'
        if ($result.Code -eq 0 -or $result.Text -notmatch $stagePattern -or $result.Text -notmatch $Reason) {
            throw "$Name expected FAIL [$Stage] matching '$Reason'; exit=$($result.Code). See $Name.log.`n$($result.Text)"
        }
        if ($Name -eq 'gnu-host' -and $result.Text -match '\[gate\] START format') {
            throw 'GNU toolchain reached a build-related stage.'
        }
        if ($Stage -eq 'inputs' -and $result.Text -match '\[gate\] START toolchain') {
            throw 'Invalid gate input reached the toolchain stage.'
        }
    }
    $summary = "[test-gate] PASS $Name (exit=$($result.Code))"
    $script:ProbeResults.Add($summary)
    Write-Host $summary
}

function Prepare-ProbeLock([string]$Name) {
    # Only fixture preparation resolves a lock. Every gate call uses --locked.
    $result = Invoke-ProbeCommand 'cargo' @('generate-lockfile', '--offline') ($Name + '.prepare.log')
    if ($result.Code -ne 0) { throw "Fixture lock preparation failed for $Name.`n$($result.Text)" }
}

function New-FixtureBrief([string]$Name, [string]$InputBrief, [string[]]$Paths) {
    # Positive cases must reach PASS even when the task only authorizes tools/.
    # Extend a temporary copy with the exact fixture paths; negative path probes
    # and the final baseline always use the original brief unchanged.
    $text = [IO.File]::ReadAllText($InputBrief, [Text.Encoding]::UTF8)
    $none = -join @(@(0xC5C6, 0xC74C) | ForEach-Object { [char]$_ })
    $headings = @(
        (-join @(@(0xC218, 0xC815, 32, 0xAC00, 0xB2A5, 32, 0xACBD, 0xB85C) | ForEach-Object { [char]$_ }))
        (-join @(@(0xC774, 0xBC88, 0xC5D0, 32, 0xD5C8, 0xC6A9, 0xD558, 0xB294, 32, 0xBCF4, 0xD638, 32, 0xACBD, 0xB85C) | ForEach-Object { [char]$_ }))
    )
    foreach ($heading in $headings) {
        $pattern = '(?ms)^###[ \t]+' + [regex]::Escape($heading) + '[ \t]*\r?\n.*?(?=^#{1,3}[ \t]|\z)'
        if ([regex]::Matches($text, $pattern).Count -ne 1) { throw "Expected one '$heading' section." }
        $text = [regex]::Replace($text, $pattern, {
            param($m)
            $section = [regex]::Replace($m.Value, '(?m)^-[ \t]+' + $none + '[ \t]*\r?$', '')
            $section.TrimEnd() + "`n" + (($Paths | ForEach-Object { '- ' + $_ }) -join "`n") + "`n`n"
        })
    }
    $path = Join-Path $script:ProbeLogs ($Name + '.brief.md')
    Write-ProbeText $path $text
    return $path
}

function Set-ExternalLicense([string]$License, [bool]$Private = $false) {
    $licenseLine = ''
    if ($License) { $licenseLine = 'license = "' + $License + '"' }
    $publishLine = ''
    if ($Private) { $publishLine = 'publish = false' }
    Write-ProbeText $externalManifest @"
[package]
name = "probe_ext"
version = "0.0.0"
edition = "2024"
$licenseLine
$publishLine

[workspace]
"@
}

function Exclude-ExternalFixture {
    $manifest = Get-ProbeOriginalText 'Cargo.toml'
    if ([regex]::Matches($manifest, '(?m)^\[workspace\]\r?$').Count -ne 1 -or
        $manifest -match '(?m)^exclude\s*=') {
        throw 'The T001 fixture expects one [workspace] table and no existing exclude key.'
    }
    $manifest = [regex]::Replace($manifest, '(?m)^\[workspace\]\r?$',
        "[workspace]`nexclude = [`"target/review-probe`"]")
    Write-ProbeText (Join-Path $script:ProbeRoot 'Cargo.toml') $manifest
}

function Add-ExternalDependency([string]$RelativePath, [string]$Kind = 'normal', [string]$Target = '') {
    $manifest = Get-ProbeOriginalText $RelativePath
    $tableName = switch ($Kind) {
        'normal' { 'dependencies' }
        'build' { 'build-dependencies' }
        'dev' { 'dev-dependencies' }
        default { throw "Unsupported fixture dependency kind: $Kind" }
    }
    if ($Target) { $tableName = "target.'$Target'.$tableName" }
    $header = '[' + $tableName + ']'
    $table = '(?m)^' + [regex]::Escape($header) + '[ \t]*\r?$'
    $entry = 'probe_ext = { path = "../../target/review-probe/ext" }'
    $count = [regex]::Matches($manifest, $table).Count
    if ($count -gt 1) { throw "Duplicate $header tables in $RelativePath" }
    if ($count -eq 1) {
        $manifest = [regex]::Replace($manifest, $table, "$header`n$entry")
    } else {
        $manifest += "`n$header`n$entry`n"
    }
    Write-ProbeText (Join-Path $script:ProbeRoot $RelativePath) $manifest
}

function Add-RpcFixture([string]$Kind = 'normal', [string]$Target = '') {
    Exclude-ExternalFixture
    Add-ExternalDependency 'crates/hbs_rpc/Cargo.toml' $Kind $Target
}

function Add-RpcForbiddenGitFixture {
    # GPUI's non-Windows graph already locks this source. Reuse that exact pin
    # offline; making it a normal RPC dependency brings it into Windows too.
    # Its non-wasm implementation only re-exports std::thread (Apache-2.0 OR MIT).
    $lock = Get-ProbeOriginalText 'Cargo.lock'
    $packages = @([regex]::Matches($lock, '(?ms)^\[\[package\]\]\r?\n.*?(?=^\[\[package\]\]|\z)') |
        Where-Object { $_.Value -match '(?m)^name = "wasm_thread"\r?$' })
    if ($packages.Count -ne 1) { throw 'Expected one existing wasm_thread lock entry for the source fixture.' }
    $source = [regex]::Match($packages[0].Value,
        '(?m)^source = "git\+(https://github\.com/zed-industries/wasm_thread)\?rev=([0-9a-f]{40})#([0-9a-f]{40})"\r?$')
    if (-not $source.Success -or $source.Groups[2].Value -cne $source.Groups[3].Value) {
        throw 'The source fixture requires an existing full, resolved wasm_thread revision.'
    }
    $entry = 'wasm_thread = { git = "' + $source.Groups[1].Value + '", rev = "' + $source.Groups[2].Value + '" }'
    $manifest = Get-ProbeOriginalText 'crates/hbs_rpc/Cargo.toml'
    $table = '(?m)^\[dependencies\][ \t]*\r?$'
    if ([regex]::Matches($manifest, $table).Count -ne 1) {
        throw 'Expected one RPC [dependencies] table for the source fixture.'
    }
    $updated = [regex]::Replace($manifest, $table, "[dependencies]`n$entry")
    Write-ProbeText (Join-Path $script:ProbeRoot 'crates/hbs_rpc/Cargo.toml') $updated
    Write-ProbeText (Join-Path $script:ProbeLogs 'windows-forbidden-git-source.fixture.log') ($entry + "`n")
}

try {
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    if (Test-Path -LiteralPath $outsidePath) { throw "Probe path already exists: $outsidePath" }
    foreach ($path in @($externalManifest, $externalSource, $transitiveManifest, $transitiveSource)) {
        if (Test-Path -LiteralPath $path) { throw "Fixture path already exists: $path" }
    }
    foreach ($relative in @('Cargo.toml', 'Cargo.lock', 'crates/hbs_doc/Cargo.toml', 'crates/hbs_rpc/Cargo.toml',
        'crates/hbs_doc/src/lib.rs', 'ops/env.ps1')) {
        $path = Join-Path $script:ProbeRoot $relative
        $script:ProbeOriginals[$path] = [IO.File]::ReadAllBytes($path)
    }
    [void][IO.Directory]::CreateDirectory($script:ProbeLogs)
    [void][IO.Directory]::CreateDirectory((Join-Path $externalRoot 'src'))
    [void][IO.Directory]::CreateDirectory((Join-Path $transitiveRoot 'src'))
    $fixtureCreated = $true
    Write-ProbeText $externalSource "// Synthetic dependency with no Rust items.`n"
    Write-ProbeText $transitiveSource "// Synthetic transitive dependency with no Rust items.`n"
    Set-ExternalLicense 'MIT'
    Push-Location -LiteralPath $script:ProbeRoot
    $pushed = $true
    . (Join-Path $script:ProbeRoot 'ops/env.ps1')

    Invoke-GateProbe 'missing-brief' 'inputs' 'Supply -Brief' -InputBrief ''
    Invoke-GateProbe 'invalid-tree' 'inputs' '-Tree must be the repository root' -InputTree (Join-Path $script:ProbeRoot 'crates')
    $heading = -join @(@(0xC774, 0xBC88, 0xC5D0, 32, 0xD5C8, 0xC6A9, 0xD558, 0xB294, 32, 0xBCF4, 0xD638, 32, 0xACBD, 0xB85C) | ForEach-Object { [char]$_ })
    $sectionPattern = '(?ms)(^###[ \t]+' + [regex]::Escape($heading) + '[ \t]*\r?\n).*?(?=^#{1,3}[ \t]|\z)'
    $briefText = [IO.File]::ReadAllText($script:ProbeBrief, [Text.Encoding]::UTF8)
    if ([regex]::Matches($briefText, $sectionPattern).Count -ne 1) { throw 'Expected one protected-path section for input probe.' }
    $emptySectionBrief = Join-Path $script:ProbeLogs 'empty-protected-section.md'
    Write-ProbeText $emptySectionBrief ([regex]::Replace($briefText, $sectionPattern, { param($m) $m.Groups[1].Value + "`n" }))
    Invoke-GateProbe 'empty-protected-section' 'inputs' 'has no entries; use an explicit none entry' -InputBrief $emptySectionBrief

    $gnu = Invoke-ProbeCommand 'rustup' @('which', '--toolchain', 'stable-x86_64-pc-windows-gnu', 'rustc') 'gnu-host.prepare.log'
    if ($gnu.Code -ne 0) { throw "GNU host preparation failed.`n$($gnu.Text)" }
    $gnuRustc = $gnu.Text.Trim()
    if (-not (Test-Path -LiteralPath $gnuRustc -PathType Leaf)) { throw "GNU rustc missing: $gnuRustc" }
    $originalPath = $env:PATH
    try {
        $env:PATH = (Split-Path -Parent $gnuRustc) + ';' + $originalPath
        Invoke-GateProbe 'gnu-host' 'toolchain' 'x86_64-pc-windows-gnu.*No build started'
    } finally {
        $env:PATH = $originalPath
    }

    try {
        $outsideCreated = $true
        Write-ProbeText $outsidePath "Temporary outside-scope input.`n"
        Invoke-GateProbe 'outside-path' 'paths' 'Outside allowed paths: gate-outside-probe\.txt'
    } finally {
        if ($outsideCreated -and (Test-Path -LiteralPath $outsidePath)) { Remove-Item -LiteralPath $outsidePath }
        $outsideCreated = $false
        Restore-ProbeInputs
    }

    try {
        Write-ProbeText (Join-Path $script:ProbeRoot 'ops/env.ps1') ((Get-ProbeOriginalText 'ops/env.ps1') + "`n# Temporary protected-path probe.`n")
        Invoke-GateProbe 'protected-path' 'paths' 'Protected path not authorized by brief: ops/env\.ps1'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'MIT'
        Exclude-ExternalFixture
        Add-ExternalDependency 'crates/hbs_doc/Cargo.toml'
        Prepare-ProbeLock 'pure-external'
        Invoke-GateProbe 'pure-external' 'dependencies' 'R1: pure module hbs_doc has an external normal dependency: probe_ext'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'GPL-3.0-only'
        Add-RpcFixture
        Prepare-ProbeLock 'forbidden-license'
        Invoke-GateProbe 'forbidden-license' 'dependencies' '(?s)error\[rejected\].*GPL-3\.0-only'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'GPL-3.0-only' $true
        Add-RpcFixture
        Prepare-ProbeLock 'private-forbidden-license'
        Invoke-GateProbe 'private-forbidden-license' 'dependencies' '(?s)error\[rejected\].*GPL-3\.0-only.*probe_ext'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense '' $true
        Add-RpcFixture
        Prepare-ProbeLock 'private-unlicensed'
        Invoke-GateProbe 'private-unlicensed' 'dependencies' 'error\[unlicensed\]: probe_ext = 0\.0\.0 is unlicensed'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'MIT' $true
        Add-RpcFixture
        Prepare-ProbeLock 'private-allowed-license'
        Invoke-GateProbe 'private-allowed-license' '' '' $true -FixturePaths @('Cargo.toml', 'Cargo.lock', 'crates/hbs_rpc/Cargo.toml')
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'MIT' $true
        Write-ProbeText $externalManifest ([IO.File]::ReadAllText($externalManifest) + @'

[dependencies]
probe_transitive = { path = "../transitive" }
'@ + "`n")
        Write-ProbeText $transitiveManifest @'
[package]
name = "probe_transitive"
version = "0.0.0"
edition = "2024"
license = "GPL-3.0-only"
publish = false

[workspace]
'@
        Add-RpcFixture
        Prepare-ProbeLock 'private-transitive-license'
        Invoke-GateProbe 'private-transitive-license' 'dependencies' '(?s)error\[rejected\].*GPL-3\.0-only.*probe_transitive'
    } finally { Restore-ProbeInputs }

    try {
        Write-ProbeText (Join-Path $script:ProbeRoot 'crates/hbs_doc/src/lib.rs') ((Get-ProbeOriginalText 'crates/hbs_doc/src/lib.rs') + @'

pub fn probe(value: Option<u32>) -> u32 {
    value.unwrap()
}
'@ + "`n")
        Invoke-GateProbe 'production-unwrap' 'clippy' '(?m)^error: used `unwrap\(\)` on an `Option` value$'
    } finally { Restore-ProbeInputs }

    try {
        $source = Get-ProbeOriginalText 'crates/hbs_doc/src/lib.rs'
        [IO.File]::WriteAllBytes((Join-Path $script:ProbeRoot 'crates/hbs_doc/src/lib.rs'),
            $script:ProbeUtf8.GetBytes($source.Replace("`n", "`r`n")))
        Invoke-GateProbe 'crlf-source' 'format' 'LF required; CR byte found in source: crates/hbs_doc/src/lib\.rs'
    } finally { Restore-ProbeInputs }

    try {
        Write-ProbeText (Join-Path $script:ProbeRoot 'crates/hbs_doc/src/lib.rs') ((Get-ProbeOriginalText 'crates/hbs_doc/src/lib.rs') + @'

#[cfg(test)]
mod tests {
    #[test]
    fn unwrap_in_test_is_allowed() {
        let parsed = "7".parse::<u32>();
        assert_eq!(parsed.unwrap(), 7);
    }
}
'@ + "`n")
        Invoke-GateProbe 'test-unwrap' '' '' $true -FixturePaths @('crates/hbs_doc/src/lib.rs')
    } finally { Restore-ProbeInputs }

    # T049: filtering to Windows must retain every dependency kind on Windows,
    # while excluding the same license when it exists only on another OS.
    # A private external path crate also checks that target filtering cannot
    # undo the gate's exact-ID treatment of publication restrictions.
    $licenseTargets = @(
        @{ Name = 'unconditional'; Target = ''; Pass = $false }
        @{ Name = 'windows'; Target = 'cfg(windows)'; Pass = $false }
        @{ Name = 'macos'; Target = 'cfg(target_os = "macos")'; Pass = $true }
    )
    foreach ($kind in @('normal', 'build', 'dev')) {
        foreach ($case in $licenseTargets) {
            $name = "target-license-$kind-$($case.Name)"
            try {
                Set-ExternalLicense 'GPL-3.0-only' $true
                Add-RpcFixture $kind $case.Target
                Prepare-ProbeLock $name
                if ($case.Pass) {
                    Invoke-GateProbe $name '' '' $true -FixturePaths @('Cargo.toml', 'Cargo.lock', 'crates/hbs_rpc/Cargo.toml')
                } else {
                    Invoke-GateProbe $name 'dependencies' '(?s)error\[rejected\].*GPL-3\.0-only.*probe_ext'
                }
            } finally { Restore-ProbeInputs }
        }
    }

    try {
        Add-RpcForbiddenGitFixture
        Prepare-ProbeLock 'windows-forbidden-git-source'
        Invoke-GateProbe 'windows-forbidden-git-source' 'dependencies' '(?s)error\[source-not-allowed\].*wasm_thread'
    } finally { Restore-ProbeInputs }

    Invoke-GateProbe 'baseline' '' '' $true
    $summary = "[test-gate] PASS all $($script:ProbeResults.Count) cases; original source and lock bytes restored"
    $script:ProbeResults.Add($summary)
    Write-ProbeText (Join-Path $script:ProbeLogs 'summary.log') (($script:ProbeResults -join "`n") + "`n")
    Write-Host $summary
    exit 0
} catch {
    Write-Host "[test-gate] FAIL: $($_.Exception.Message)"
    exit 1
} finally {
    Restore-ProbeInputs
    if ($outsideCreated -and (Test-Path -LiteralPath $outsidePath)) { Remove-Item -LiteralPath $outsidePath }
    if ($fixtureCreated) {
        # Delete only the fixture files created above; never recursively remove paths.
        foreach ($path in @($externalManifest, $externalSource, $transitiveManifest, $transitiveSource)) {
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
    if ($pushed) { Pop-Location }
    [Console]::OutputEncoding = $previousConsoleEncoding
}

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
$externalRoot = Join-Path $script:ProbeLogs 'external'
$externalManifest = Join-Path $externalRoot 'Cargo.toml'
$externalSource = Join-Path $externalRoot 'src/lib.rs'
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

function Invoke-GateProbe([string]$Name, [string]$Stage, [string]$Reason, [bool]$ShouldPass = $false) {
    $result = Invoke-ProbeCommand 'powershell.exe' @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script:ProbeGate,
        '-Brief', $script:ProbeBrief, '-Tree', $script:ProbeRoot
    ) ($Name + '.log')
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

function Set-ExternalLicense([string]$License) {
    Write-ProbeText $externalManifest @"
[package]
name = "gate_external"
version = "0.0.0"
edition = "2024"
license = "$License"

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
        "[workspace]`nexclude = [`"target/gate-tests/external`"]")
    Write-ProbeText (Join-Path $script:ProbeRoot 'Cargo.toml') $manifest
}

try {
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    if (Test-Path -LiteralPath $outsidePath) { throw "Probe path already exists: $outsidePath" }
    foreach ($path in @($externalManifest, $externalSource)) {
        if (Test-Path -LiteralPath $path) { throw "Fixture path already exists: $path" }
    }
    foreach ($relative in @('Cargo.toml', 'Cargo.lock', 'crates/hbs_doc/Cargo.toml', 'crates/hbs_rpc/Cargo.toml',
        'crates/hbs_doc/src/lib.rs', 'ops/env.ps1')) {
        $path = Join-Path $script:ProbeRoot $relative
        $script:ProbeOriginals[$path] = [IO.File]::ReadAllBytes($path)
    }
    [void][IO.Directory]::CreateDirectory($script:ProbeLogs)
    [void][IO.Directory]::CreateDirectory((Join-Path $externalRoot 'src'))
    $fixtureCreated = $true
    Write-ProbeText $externalSource "// Local synthetic dependency for gate rejection tests.`n"
    Set-ExternalLicense 'MIT'
    Push-Location -LiteralPath $script:ProbeRoot
    $pushed = $true
    . (Join-Path $script:ProbeRoot 'ops/env.ps1')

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
        Write-ProbeText (Join-Path $script:ProbeRoot 'crates/hbs_doc/Cargo.toml') ((Get-ProbeOriginalText 'crates/hbs_doc/Cargo.toml') + @'

[dependencies]
gate_external = { path = "../../target/gate-tests/external" }
'@ + "`n")
        Prepare-ProbeLock 'pure-external'
        Invoke-GateProbe 'pure-external' 'dependencies' 'R1: pure module hbs_doc has an external normal dependency: gate_external'
    } finally { Restore-ProbeInputs }

    try {
        Set-ExternalLicense 'GPL-3.0-only'
        Exclude-ExternalFixture
        Write-ProbeText (Join-Path $script:ProbeRoot 'crates/hbs_rpc/Cargo.toml') ((Get-ProbeOriginalText 'crates/hbs_rpc/Cargo.toml') + @'

[dependencies]
gate_external = { path = "../../target/gate-tests/external" }
'@ + "`n")
        Prepare-ProbeLock 'forbidden-license'
        Invoke-GateProbe 'forbidden-license' 'dependencies' '(?s)error\[rejected\].*GPL-3\.0-only'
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
        Invoke-GateProbe 'test-unwrap' '' '' $true
    } finally { Restore-ProbeInputs }

    Invoke-GateProbe 'baseline' '' '' $true
    $script:ProbeResults.Add('[test-gate] PASS all 9 cases; original source and lock bytes restored')
    Write-ProbeText (Join-Path $script:ProbeLogs 'summary.log') (($script:ProbeResults -join "`n") + "`n")
    Write-Host '[test-gate] PASS all 9 cases; original source and lock bytes restored'
    exit 0
} catch {
    Write-Host "[test-gate] FAIL: $($_.Exception.Message)"
    exit 1
} finally {
    Restore-ProbeInputs
    if ($outsideCreated -and (Test-Path -LiteralPath $outsidePath)) { Remove-Item -LiteralPath $outsidePath }
    if ($fixtureCreated) {
        # Delete only the two files created above; never recursively remove paths.
        foreach ($path in @($externalManifest, $externalSource)) {
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
    if ($pushed) { Pop-Location }
    [Console]::OutputEncoding = $previousConsoleEncoding
}

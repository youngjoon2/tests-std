# Rebuild and capture the current Studio, one owned window at a time (ADR 0051).
[CmdletBinding()]
param(
    [string[]]$Scene,
    [ValidateSet('en','ko')][string[]]$Language = @('en','ko'),
    [ValidateSet('dark','light')][string[]]$Theme = @('dark','light')
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..\..')).Path
Push-Location -LiteralPath $root
$lock = $null
try {
    .\ops\env.ps1
    $timer = [Diagnostics.Stopwatch]::StartNew()
    .\tools\cargo.ps1 build --locked --offline --all-features -p hbstudio -p hbs_cli -p hbs_simhost --example uix_scenes --bin hbs --bin hbs-sim
    if ($LASTEXITCODE -ne 0) { throw "Scene build failed ($LASTEXITCODE)" }
    $exe = Join-Path $root 'target\debug\examples\uix_scenes.exe'
    $all = @(& $exe --list)
    if ($LASTEXITCODE -ne 0 -or $all.Count -eq 0) { throw 'Cannot list scenes' }
    if (-not $Scene) { $Scene = $all }
    foreach ($name in $Scene) {
        if ($all -cnotcontains $name) { throw "Unknown scene: $name" }
    }
    # New state on every invocation. Never clear a project or a prior capture session.
    $id = [string]([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())
    $batch = Join-Path $root "target\uix\sessions\$id"
    New-Item -ItemType Directory -Path $batch | Out-Null
    $shots = Join-Path $root 'target\uix\shots'
    [IO.Directory]::CreateDirectory($shots) | Out-Null
    # Keep rendered paths stable. The exclusive handle also protects simultaneous captures.
    $lock = [IO.File]::Open((Join-Path $root 'target\uix\capture.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    $workspace = Join-Path $root 'target\uix\workspace'
    if (Test-Path -LiteralPath $workspace) {
        $previous = Get-Item -Force -LiteralPath $workspace
        $archive = [IO.Path]::GetFullPath((Join-Path $batch 'previous-workspace'))
        if ($previous.FullName -ne $workspace -or ($previous.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
            -not $archive.StartsWith("$batch\", [StringComparison]::OrdinalIgnoreCase) -or
            -not (Test-Path -LiteralPath (Join-Path $workspace '.uix-capture'))) {
            throw 'Cannot archive an unowned capture workspace'
        }
        [IO.Directory]::Move($previous.FullName, $archive)
    }
    New-Item -ItemType Directory -Path $workspace | Out-Null
    [IO.File]::WriteAllText((Join-Path $workspace '.uix-capture'), 'UIX')
    $project = Join-Path $workspace 'bench-demo'
    Copy-Item -LiteralPath 'fixtures\s2\example' -Destination $project -Recurse -Force
    Copy-Item -LiteralPath 'packs' -Destination $workspace -Recurse
    if ($Scene -contains 'uc04-csv-table') {
        $csvProject = Join-Path $workspace 'csv-demo'
        Copy-Item -LiteralPath $project -Destination $csvProject -Recurse
        Copy-Item -LiteralPath 'fixtures\s7\csv\action-event.hbt' -Destination (Join-Path $csvProject 'tests\action-event.hbt')
        $csvPacks = Join-Path $workspace 'csv-packs'
        Copy-Item -LiteralPath 'packs' -Destination $csvPacks -Recurse
        $examplePack = Join-Path $csvPacks 'example'
        [IO.Directory]::CreateDirectory($examplePack) | Out-Null
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'csv-pack.toml') -Destination (Join-Path $examplePack 'pack.toml')
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'csv-map.toml') -Destination $examplePack
        Copy-Item -LiteralPath 'fixtures\s7\csv\pulse.type.toml' -Destination $examplePack
    }
    if ($Scene -contains 'uc04-problems') {
        $problemsProject = Join-Path $workspace 'problems-demo'
        Copy-Item -LiteralPath $project -Destination $problemsProject -Recurse
        Copy-Item -LiteralPath 'fixtures\s2\checks\unresolved_fail.hbt' -Destination (Join-Path $problemsProject 'tests\diagnostic.hbt')
    }
    $runs = Join-Path $project '.hbstudio\runs'
    $started = '20260101T000000Z'
    $runId = '00000001'
    $record = Join-Path $runs "$started-$runId"
    [IO.Directory]::CreateDirectory($record) | Out-Null
    # Fill only the two masked header fields. Keep the remaining JSONL bytes, including its final LF.
    $jsonl = [IO.File]::ReadAllText((Join-Path $root 'fixtures\s9\measurements\rails.run.jsonl'))
    $lineEnd = $jsonl.IndexOf("`n")
    $header = $jsonl.Substring(0, $lineEnd)
    if (-not $header.Contains('"run":"*"') -or -not $header.Contains('"started_utc":"*"')) {
        throw 'Expected the hand record to mask its run id and start time'
    }
    $header = $header.Replace('"run":"*"', ('"run":"{0}"' -f $runId))
    $header = $header.Replace('"started_utc":"*"', ('"started_utc":"{0}"' -f $started))
    [IO.File]::WriteAllText((Join-Path $record 'run.jsonl'), $header + $jsonl.Substring($lineEnd))
    $inputs = Join-Path $runs 'inputs'
    [IO.Directory]::CreateDirectory($inputs) | Out-Null
    $digests = foreach ($source in @(
        'fixtures\s9\measurements\rails.hbt'
        'fixtures\s1\project\duts\board_a.dut.toml'
        'fixtures\s1\project\duts\board_a.sim.toml'
        'fixtures\s1\types\supply.type.toml'
    )) {
        $digest = (Get-FileHash -Algorithm SHA256 -LiteralPath $source).Hash.ToLowerInvariant()
        Copy-Item -LiteralPath $source -Destination (Join-Path $inputs $digest)
        "sha256:$digest"
    }
    if (Compare-Object ($header | ConvertFrom-Json).inputs.in $digests -CaseSensitive) {
        throw 'The stored input hashes differ from the inputs declared by the hand record'
    }
    $count = 0
    foreach ($lang in $Language) {
        foreach ($mode in $Theme) {
            foreach ($name in $Scene) {
                & $exe $id $name $lang $mode
                if ($LASTEXITCODE -ne 0) { throw "Capture failed: $name $lang $mode ($LASTEXITCODE)" }
                $count++
            }
        }
    }
    if ($count -eq $all.Count * 4) {
        $html = @(
            '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>hbstudio scene captures</title>'
            '<style>body{font:16px system-ui;margin:24px;color:#232831}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,520px),1fr));gap:16px}figure{margin:0}img{width:100%;height:auto}figcaption{padding:4px 0 10px}section{margin-bottom:40px}</style>'
            '<h1>hbstudio scene captures</h1>'
            foreach ($name in $all) {
                "<section><h2>$name</h2><main>"
                foreach ($lang in @('en','ko')) {
                    foreach ($mode in @('dark','light')) {
                        $file = "$name-$lang-$mode.png"
                        "<figure><a href='$file'><img loading='lazy' src='$file' alt='$name $lang $mode'></a><figcaption>$lang &middot; One $mode</figcaption></figure>"
                    }
                }
                '</main></section>'
            }
            '</html>'
        )
        [IO.File]::WriteAllLines((Join-Path $shots 'index.html'), [string[]]$html)
    }
    Write-Host ("Captured {0} PNGs in {1:N1} s: {2}" -f $count,$timer.Elapsed.TotalSeconds,$shots)
} finally {
    if ($null -ne $lock) { $lock.Dispose() }
    Pop-Location
}

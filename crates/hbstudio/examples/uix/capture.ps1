# Rebuild and capture the current Studio, one owned window at a time (ADR 0051).
[CmdletBinding()]
param(
    [string[]]$Scene,
    [ValidateSet('en','ko')][string[]]$Language = @('en','ko'),
    [ValidateSet('dark','light')][string[]]$Theme = @('dark','light'),
    [ValidateSet(0,4,-2)][int[]]$Zoom = @(0,4,-2)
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
    $matrix = @(& $exe --list-variants)
    if ($LASTEXITCODE -ne 0 -or $matrix.Count -lt 2) { throw 'Cannot list scene variants' }
    $variants = @($matrix | ConvertFrom-Csv)
    $all = @($variants.Scene | Select-Object -Unique)
    if (-not $Scene) { $Scene = $all }
    foreach ($name in $Scene) {
        if ($all -cnotcontains $name) { throw "Unknown scene: $name" }
    }
    $selected = @($variants | Where-Object {
        $_.Scene -in $Scene -and $_.Language -in $Language -and $_.Theme -in $Theme -and [int]$_.Zoom -in $Zoom
    })
    if ($selected.Count -eq 0) { throw 'No shots match the requested scene, language, theme and zoom.' }
    # New state on every invocation. Never clear a project or a prior capture session.
    $id = [string]([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())
    $batch = Join-Path $root "target\uix\sessions\$id"
    New-Item -ItemType Directory -Path $batch | Out-Null
    $shots = Join-Path $root 'target\uix\shots'
    [IO.Directory]::CreateDirectory((Join-Path $root 'target\uix')) | Out-Null
    # Keep rendered paths stable. The exclusive handle also protects simultaneous captures.
    $lock = [IO.File]::Open((Join-Path $root 'target\uix\capture.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    # The gallery shows this invocation's captures only (J96 10): the shots of an earlier one go
    # before the first capture. The folder is the capture tool's own, under target\.
    if (Test-Path -LiteralPath $shots) {
        $old = Get-Item -Force -LiteralPath $shots
        if ($old.FullName -ne $shots -or ($old.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Cannot clear an unowned shots folder'
        }
        Remove-Item -LiteralPath $shots -Recurse -Force
    }
    [IO.Directory]::CreateDirectory($shots) | Out-Null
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
    # Each scene header is hand fixed; every event line comes from the original hand record.
    function Write-SceneRecord($runs, $folder, $headerName, $eventSource, $sourceFiles) {
        $record = Join-Path $runs $folder
        $inputs = Join-Path $runs 'inputs'
        [IO.Directory]::CreateDirectory($record) | Out-Null
        [IO.Directory]::CreateDirectory($inputs) | Out-Null
        $header = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "record-headers\$headerName"))
        $original = [IO.File]::ReadAllText((Join-Path $root $eventSource))
        $eventsStart = $original.IndexOf([char]10) + 1
        if ($eventsStart -eq 0 -or -not $header.EndsWith([char]10)) {
            throw "Hand record has no complete header: $folder"
        }
        [IO.File]::WriteAllText((Join-Path $record 'run.jsonl'), $header + $original.Substring($eventsStart))
        $digests = foreach ($file in $sourceFiles) {
            $digest = (Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash.ToLowerInvariant()
            Copy-Item -LiteralPath $file -Destination (Join-Path $inputs $digest) -Force
            "sha256:$digest"
        }
        if (Compare-Object ($header | ConvertFrom-Json).inputs.in $digests -CaseSensitive) {
            throw "Input hashes differ from the record: $folder"
        }
    }
    $boardInputs = @(
        'fixtures\s1\project\duts\board_a.dut.toml'
        'fixtures\s1\project\duts\board_a.sim.toml'
        'fixtures\s1\types\supply.type.toml'
    )
    Write-SceneRecord (Join-Path $project '.hbstudio\runs') '20260101T000000Z-00000001' 'rails.jsonl' 'fixtures\s9\measurements\rails.run.jsonl' (@('fixtures\s9\measurements\rails.hbt') + $boardInputs)
    if ($Scene -contains 'uc08-results') {
        $resultsParent = Join-Path $workspace 'results'
        [IO.Directory]::CreateDirectory($resultsParent) | Out-Null
        $resultsProject = Join-Path $resultsParent 'bench-demo'
        Copy-Item -LiteralPath $project -Destination $resultsProject -Recurse
        $resultRuns = Join-Path $resultsProject '.hbstudio\runs'
        $fanInputs = @(
            'fixtures\s2\demo\tests\fan.hbt'
            'fixtures\s2\demo\duts\rig_a.dut.toml'
            'fixtures\s2\demo\duts\rig_a.sim.toml'
            'fixtures\s2\demo\.hbstudio\packs\demo\types\fan.type.toml'
            'fixtures\s4\frozen-product\packs\std\types\supply.type.toml'
        )
        Write-SceneRecord $resultRuns '20260101T173100Z-00000002' 'fan.jsonl' 'fixtures\s2\demo\runs\demo_fan.run.jsonl' $fanInputs
        Write-SceneRecord $resultRuns '20260102T160500Z-00000003' 'stop.jsonl' 'crates\hbs_runs\src\fixtures\first-stop.run.jsonl' (@('fixtures\s7\stop\two.hbt') + $boardInputs)
    }
    if ($Scene -contains 'uc08-results-walk') {
        # The record walk's scene (package UXR-W3K): the rails record with its test file in the
        # project, so that the walk's line follows in the source.
        $walkParent = Join-Path $workspace 'results-walk'
        [IO.Directory]::CreateDirectory($walkParent) | Out-Null
        $walkProject = Join-Path $walkParent 'bench-demo'
        Copy-Item -LiteralPath $project -Destination $walkProject -Recurse
        Copy-Item -LiteralPath (Join-Path $root 'fixtures\s9\measurements\rails.hbt') -Destination (Join-Path $walkProject 'tests\rails.hbt')
    }
    $count = 0
    foreach ($shot in $selected) {
        & $exe $id $shot.Scene $shot.Language $shot.Theme $shot.Zoom
        if ($LASTEXITCODE -ne 0) { throw "Capture failed: $($shot.File) ($LASTEXITCODE)" }
        $count++
    }
    $html = @(
        '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>hbstudio scene captures</title>'
        '<style>body{font:16px system-ui;margin:24px;color:#232831}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,520px),1fr));gap:16px}figure{margin:0}img{width:100%;height:auto}figcaption{padding:4px 0 10px}section{margin-bottom:40px}</style>'
        '<h1>hbstudio scene captures</h1>'
        foreach ($name in $all) {
            $available = @($variants | Where-Object {
                $_.Scene -eq $name -and (Test-Path -LiteralPath (Join-Path $shots $_.File) -PathType Leaf)
            })
            if ($available.Count -eq 0) { continue }
            "<section><h2>$name</h2><main>"
            foreach ($shot in $available) {
                $file = $shot.File
                $label = "$($shot.Language) &middot; One $($shot.Theme)"
                $level = [int]$shot.Zoom
                if ($level -ne 0) {
                    $signed = if ($level -gt 0) { "+$level" } else { "$level" }
                    $label += " &middot; Zoom $signed (UI $(14 + $level), content $(15 + $level))"
                }
                "<figure><a href='$file'><img loading='lazy' src='$file' alt='$name $label'></a><figcaption>$label</figcaption></figure>"
            }
            '</main></section>'
        }
        '</html>'
    )
    [IO.File]::WriteAllLines((Join-Path $shots 'index.html'), [string[]]$html)
    Write-Host ("Captured {0} PNGs in {1:N1} s: {2}" -f $count,$timer.Elapsed.TotalSeconds,$shots)
} finally {
    if ($null -ne $lock) { $lock.Dispose() }
    Pop-Location
}

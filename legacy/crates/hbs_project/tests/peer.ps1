param([Parameter(Mandatory=$true)][string]$Root)
$ErrorActionPreference = 'Stop'
Move-Item -LiteralPath (Join-Path $Root 'outside\incoming') -Destination (Join-Path $Root 'parent\incoming')
Move-Item -LiteralPath (Join-Path $Root 'parent\rename-before') -Destination (Join-Path $Root 'parent\rename-after')
Move-Item -LiteralPath (Join-Path $Root 'outside\ancestor-incoming') -Destination (Join-Path $Root 'ancestor-incoming')
Move-Item -LiteralPath (Join-Path $Root 'ancestor-before') -Destination (Join-Path $Root 'ancestor-after')
exit 0

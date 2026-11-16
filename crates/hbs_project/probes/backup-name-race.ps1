# T038 design probe, NOT a product implementation or acceptance test.
# Run from the worktree after ops/env.ps1. All data is synthetic and temporary.
# API contract: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew
# Share contract: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
param()
$ErrorActionPreference = 'Stop'

$workspace = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\..'))
if ([IO.Path]::GetFullPath((Get-Location).Path) -ne $workspace) {
    throw 'Run this probe from its worktree root.'
}
$targetRoot = [IO.Path]::GetFullPath((Join-Path $workspace 'target'))
$probeRoot = [IO.Path]::GetFullPath((Join-Path $targetRoot ('t038-name-race-' + [Guid]::NewGuid().ToString('N'))))
if (-not $probeRoot.StartsWith($targetRoot + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Probe path escaped the worktree target directory.'
}
if (Test-Path -LiteralPath $probeRoot) { throw 'Probe path already exists.' }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class T038BackupNameRace {
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool ReplaceFileW(
        string original, string replacement, string backup, uint flags,
        IntPtr exclude, IntPtr reserved);
}
'@

New-Item -ItemType Directory -Path $probeRoot | Out-Null
$caseFolders = @()
$files = @()
$reservation = $null
try {
    foreach ($caseName in @('absent-at-check', 'reserved-share-delete', 'reserved-deny-delete')) {
        $caseRoot = Join-Path $probeRoot $caseName
        New-Item -ItemType Directory -Path $caseRoot | Out-Null
        $caseFolders += $caseRoot
        $original = Join-Path $caseRoot 'fake.csv'
        $replacement = Join-Path $caseRoot 'fake.csv.studio-tmp'
        $backup = Join-Path $caseRoot 'fake.csv.studio-backup'
        $files += @($original, $replacement, $backup)
        [IO.File]::WriteAllText($original, 'fake original')
        [IO.File]::WriteAllText($replacement, 'fake requested')

        if (Test-Path -LiteralPath $backup) { throw 'Expected absent backup name.' }
        if ($caseName -eq 'absent-at-check') {
            # Peer creates a file AFTER the caller checked the backup name.
            [IO.File]::WriteAllText($backup, 'fake foreign sentinel')
        } else {
            $sharing = [IO.FileShare]::ReadWrite
            if ($caseName -eq 'reserved-share-delete') {
                $sharing = $sharing -bor [IO.FileShare]::Delete
            }
            $reservation = [IO.File]::Open($backup, [IO.FileMode]::CreateNew, [IO.FileAccess]::ReadWrite, $sharing)
            if ($caseName -eq 'reserved-share-delete') {
                # Keeping the old handle alive does not reserve its pathname.
                [IO.File]::Delete($backup)
                [IO.File]::WriteAllText($backup, 'fake foreign sentinel')
            }
        }

        $success = [T038BackupNameRace]::ReplaceFileW(
            $original, $replacement, $backup, 0, [IntPtr]::Zero, [IntPtr]::Zero)
        # GetLastError is meaningful only on failure; never report a stale code.
        $failureCode = $null
        if (-not $success) { $failureCode = [Runtime.InteropServices.Marshal]::GetLastWin32Error() }
        if ($null -ne $reservation) { $reservation.Dispose(); $reservation = $null }
        $originalBytes = [IO.File]::ReadAllText($original)
        $backupBytes = [IO.File]::ReadAllText($backup)
        [PSCustomObject]@{
            case = $caseName
            success = $success
            win32 = $failureCode
            original = $originalBytes
            backup = $backupBytes
            replacementExists = [IO.File]::Exists($replacement)
        } | ConvertTo-Json -Compress

        if ($caseName -eq 'reserved-deny-delete') {
            if ($success -or $failureCode -ne 1175 -or $originalBytes -ne 'fake original') {
                throw 'Unexpected deny-delete observation; reassess the design evidence.'
            }
        } elseif (-not $success -or $backupBytes -ne 'fake original' -or $originalBytes -ne 'fake requested') {
            throw 'Unexpected collision observation; reassess the design evidence.'
        }
    }
} finally {
    if ($null -ne $reservation) { $reservation.Dispose() }
    # Delete only the exact synthetic names, without recursive shell deletion.
    foreach ($file in $files) {
        if ([IO.File]::Exists($file)) { [IO.File]::Delete($file) }
    }
    foreach ($folder in $caseFolders) { [IO.Directory]::Delete($folder, $false) }
    [IO.Directory]::Delete($probeRoot, $false)
}
if (Test-Path -LiteralPath $probeRoot) { throw 'Probe cleanup failed.' }
Write-Output 'probe cleanup: no remaining fixture directory'

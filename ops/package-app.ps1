# Pack the app folder of a release build into one portable ZIP with its SHA-256, and check the ZIP
# (IMP-013, the owner's decision C of judgment J112: a portable ZIP; no installer, no signature).
#
#   .\ops\package-app.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File ops\package-app.ps1
#
# ops\package-app.cmd does the same from cmd.exe. Everything it writes is below target\ of the tree
# it lies in (whatever the current folder), in this order:
#   1. Runs ops\build-app.ps1 with no argument: a release build laid out anew in target\app\. So
#      the ZIP always holds the release build of this tree as it is now, never a dev build (an app
#      folder of ops\build-app.ps1 dev is replaced, DEV-BUILD.txt with it). When it fails, nothing
#      is packed.
#   2. Reads the version: the value of version in [workspace.package] of the tree's Cargo.toml,
#      which every product executable reports as its own (CARGO_PKG_VERSION). Git is not asked, so
#      a tree without git has a version too. It must be made of the letters A-Z and a-z, the digits
#      and . + - only.
#   3. Writes target\dist\hbstudio-<version>.zip, the files of target\app\ at their paths with /
#      (no folder above them), and target\dist\hbstudio-<version>.zip.sha256: the SHA-256 of the
#      ZIP in 64 lowercase hex digits, two spaces and the ZIP's name, ASCII, no line end. A file of
#      either name that is there is replaced; nothing else in target\dist\ is touched.
#   4. Checks the ZIP: removes target\dist\check\ (that folder only) and unpacks the ZIP into it
#      anew; the unpacked files must be the files of target\app\, the same paths and the same bytes
#      (SHA-256); then target\dist\check\hbs.exe help, started there by its path, must end with
#      exit 0 (within 60 s). target\dist\check\ stays: it is the copy that was checked.
#
# No option, no setting, no environment variable of its own; no other output folder.
# Exit code: 0 when the ZIP is written and checked; 1 when the build, the version, the writing or
# the check fails, with a last line "[package-app] FAILED: ..." that says why; 2 when it is given
# an argument (it takes none, an empty one ("") among them).
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# How long hbs.exe help may take in the unpacked copy before the check fails (a code constant).
$helpLimitSeconds = 60

function Get-Reason($Record) {
    # The message of what a .NET call threw, without PowerShell's wrapper around it.
    $exception = $Record.Exception
    while ($exception -is [Management.Automation.MethodInvocationException] -and $null -ne $exception.InnerException) {
        $exception = $exception.InnerException
    }
    return $exception.Message
}

function Remove-Tree([IO.DirectoryInfo]$Folder) {
    # Removes $Folder and everything in it. A link (junction or symbolic link) is removed as a link
    # and never followed, so nothing outside $Folder is touched (as ops\build-app.ps1 does).
    $link = [IO.FileAttributes]::ReparsePoint
    $readOnly = [IO.FileAttributes]::ReadOnly
    if (($Folder.Attributes -band $link) -eq 0) {
        foreach ($entry in $Folder.GetFileSystemInfos()) {
            if ($entry -is [IO.DirectoryInfo]) {
                Remove-Tree $entry
                continue
            }
            if (($entry.Attributes -band $link) -eq 0 -and ($entry.Attributes -band $readOnly) -ne 0) {
                $entry.Attributes = $entry.Attributes -bxor $readOnly
            }
            $entry.Delete()
        }
    }
    $Folder.Delete()
}

function Get-Files([string]$Folder) {
    # The files below $Folder as paths relative to it with \, in ordinal order.
    $names = New-Object 'Collections.Generic.List[string]'
    foreach ($file in [IO.Directory]::GetFiles($Folder, '*', [IO.SearchOption]::AllDirectories)) {
        $names.Add($file.Substring($Folder.Length + 1))
    }
    $sorted = $names.ToArray()
    [Array]::Sort($sorted, [StringComparer]::Ordinal)
    return ,$sorted
}

function Get-Sha256([string]$Path) {
    # The SHA-256 of the file $Path in lowercase hex.
    $sha = [Security.Cryptography.SHA256]::Create()
    $stream = [IO.File]::OpenRead($Path)
    try {
        return (($sha.ComputeHash($stream) | ForEach-Object { $_.ToString('x2') }) -join '')
    } finally {
        $stream.Dispose()
        $sha.Dispose()
    }
}

if ($args.Count -gt 0) {
    Write-Host '[package-app] REFUSED: ops\package-app.ps1 takes no argument.'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
$app = Join-Path $root 'target\app'
$dist = Join-Path $root 'target\dist'
$check = Join-Path $dist 'check'
$code = 1
Push-Location -LiteralPath $root
try {
    # 1. The release build, laid out anew.
    & (Join-Path $root 'ops\build-app.ps1')
    $status = $LASTEXITCODE
    if ($status -ne 0) {
        throw "[package-app] FAILED: ops\build-app.ps1 ended with exit $status (the lines above say why); nothing was packed."
    }

    # 2. The version.
    $manifest = [IO.File]::ReadAllText((Join-Path $root 'Cargo.toml'))
    $found = [regex]::Matches($manifest, '(?m)^\[workspace\.package\]\r?\n(?:(?!\[)[^\r\n]*\r?\n)*?version = "(?<v>[^"\r\n]*)"\r?$')
    if ($found.Count -ne 1) {
        throw '[package-app] FAILED: the tree''s Cargo.toml has no version line in [workspace.package]; nothing was packed.'
    }
    $version = $found[0].Groups['v'].Value
    if ($version -cnotmatch '^[A-Za-z0-9.+-]+$') {
        throw "[package-app] FAILED: the version '$version' of the tree's Cargo.toml has other characters than A-Z, a-z, 0-9 and . + -; nothing was packed."
    }
    $name = "hbstudio-$version.zip"
    $zip = Join-Path $dist $name
    $sums = "$zip.sha256"

    # 3. The ZIP and its SHA-256.
    $files = Get-Files $app
    try {
        [void][IO.Directory]::CreateDirectory($dist)
        foreach ($path in @($zip, $sums)) {
            if (Test-Path -LiteralPath $path -PathType Container) { throw "target\dist\$([IO.Path]::GetFileName($path)) is a folder, not a file" }
            if (Test-Path -LiteralPath $path) { [IO.File]::Delete($path) }
        }
        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($relative in $files) {
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, (Join-Path $app $relative), $relative.Replace('\', '/'), [IO.Compression.CompressionLevel]::Optimal)
            }
        } finally {
            $archive.Dispose()
        }
        $hex = Get-Sha256 $zip
        [IO.File]::WriteAllText($sums, "$hex  $name", [Text.Encoding]::ASCII)
    } catch {
        throw "[package-app] FAILED: writing target\dist\$name failed: $(Get-Reason $_)"
    }
    Write-Host "[package-app] target\dist\$name ($($files.Count) files of target\app\)"
    Write-Host "[package-app] target\dist\$name.sha256 ($hex)"

    # 4. The check: unpacked into an empty folder, the same files and bytes, and hbs.exe help.
    try {
        if (Test-Path -LiteralPath $check -PathType Leaf) { throw 'target\dist\check is a file, not a folder' }
        if (Test-Path -LiteralPath $check) { Remove-Tree (New-Object IO.DirectoryInfo $check) }
        [void][IO.Directory]::CreateDirectory($check)
        [IO.Compression.ZipFile]::ExtractToDirectory($zip, $check)
    } catch {
        throw "[package-app] FAILED: unpacking target\dist\$name into target\dist\check\ failed: $(Get-Reason $_)"
    }
    $unpacked = Get-Files $check
    $differ = @()
    foreach ($relative in $files) {
        if ([Array]::BinarySearch($unpacked, $relative, [StringComparer]::Ordinal) -lt 0) { $differ += "$relative is missing"; continue }
        if ((Get-Sha256 (Join-Path $app $relative)) -cne (Get-Sha256 (Join-Path $check $relative))) { $differ += "$relative has other bytes" }
    }
    foreach ($relative in $unpacked) {
        if ([Array]::BinarySearch($files, $relative, [StringComparer]::Ordinal) -lt 0) { $differ += "$relative is not in target\app\" }
    }
    if ($differ.Count -gt 0) {
        throw "[package-app] FAILED: target\dist\check\ (the ZIP unpacked) is not target\app\: $($differ -join '; ')"
    }
    Write-Host "[package-app] target\dist\check\ (the ZIP unpacked: the $($files.Count) files of target\app\, the same bytes)"

    $hbs = Join-Path $check 'hbs.exe'
    $info = New-Object Diagnostics.ProcessStartInfo($hbs, 'help')
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.WorkingDirectory = $check
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    try {
        $process = [Diagnostics.Process]::Start($info)
    } catch {
        throw "[package-app] FAILED: target\dist\check\hbs.exe help did not end with exit 0 (it did not start: $(Get-Reason $_)); target\dist\check\ holds the unpacked copy."
    }
    try {
        $out = $process.StandardOutput.ReadToEndAsync()
        $err = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit($helpLimitSeconds * 1000)) {
            $process.Kill()
            throw "[package-app] FAILED: target\dist\check\hbs.exe help did not end with exit 0 (it did not end within $helpLimitSeconds s); target\dist\check\ holds the unpacked copy."
        }
        $process.WaitForExit()
        [void]$out.Result
        [void]$err.Result
        $helped = $process.ExitCode
    } finally {
        $process.Dispose()
    }
    if ($helped -ne 0) {
        throw "[package-app] FAILED: target\dist\check\hbs.exe help did not end with exit 0 (exit $helped); target\dist\check\ holds the unpacked copy."
    }
    Write-Host '[package-app] target\dist\check\hbs.exe help (exit 0)'
    Write-Host "[package-app] OK: target\dist\$name holds the app folder of a release build, version $version; its SHA-256 is in target\dist\$name.sha256"
    $code = 0
} catch {
    $message = $_.Exception.Message
    if (-not $message.StartsWith('[package-app] ', [StringComparison]::Ordinal)) {
        $message = "[package-app] FAILED: $message"
    }
    Write-Host $message
} finally {
    Pop-Location
}
exit $code

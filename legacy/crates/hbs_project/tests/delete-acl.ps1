param(
    [Parameter(Mandatory=$true)][string]$Root,
    [Parameter(Mandatory=$true)][ValidateSet('Deny', 'Restore')][string]$Mode,
    [Parameter(Mandatory=$true)][string]$FileName
)
$ErrorActionPreference = 'Stop'
# Rust creates and owns Root under its worktree target; only these two ACLs change.
$parent = Join-Path $Root 'parent'
$file = Join-Path $parent $FileName
$parentState = Join-Path $Root 'parent-dacl.txt'
$fileState = Join-Path $Root 'file-dacl.txt'
$access = [System.Security.AccessControl.AccessControlSections]::Access
# DACL-only SDDL preserves the existing owner, group and audit information.
# https://learn.microsoft.com/dotnet/api/system.security.accesscontrol.objectsecurity.setsecuritydescriptorsddlform
# https://learn.microsoft.com/dotnet/api/system.io.directory.setaccesscontrol
# https://learn.microsoft.com/dotnet/api/system.io.file.setaccesscontrol
if ($Mode -eq 'Restore') {
    if ([System.IO.File]::Exists($parentState)) {
        $acl = [System.IO.Directory]::GetAccessControl($parent, $access)
        $acl.SetSecurityDescriptorSddlForm([System.IO.File]::ReadAllText($parentState), $access)
        [System.IO.Directory]::SetAccessControl($parent, $acl)
    }
    if ([System.IO.File]::Exists($fileState)) {
        $acl = [System.IO.File]::GetAccessControl($file, $access)
        $acl.SetSecurityDescriptorSddlForm([System.IO.File]::ReadAllText($fileState), $access)
        [System.IO.File]::SetAccessControl($file, $acl)
    }
    exit 0
}
$parentAcl = [System.IO.Directory]::GetAccessControl($parent, $access)
$fileAcl = [System.IO.File]::GetAccessControl($file, $access)
[System.IO.File]::WriteAllText($parentState, $parentAcl.GetSecurityDescriptorSddlForm($access))
[System.IO.File]::WriteAllText($fileState, $fileAcl.GetSecurityDescriptorSddlForm($access))
$everyone = New-Object System.Security.Principal.SecurityIdentifier('S-1-1-0')
# Exact rights: DELETE (file), FILE_DELETE_CHILD (parent); no inherited deny,
# no SYNCHRONIZE denial and no ACLs outside this newly created fixture.
# https://learn.microsoft.com/dotnet/api/system.security.accesscontrol.filesystemrights
$fileRule = New-Object System.Security.AccessControl.FileSystemAccessRule($everyone, [System.Security.AccessControl.FileSystemRights]::Delete, [System.Security.AccessControl.AccessControlType]::Deny)
$parentRule = New-Object System.Security.AccessControl.FileSystemAccessRule($everyone, [System.Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles, [System.Security.AccessControl.AccessControlType]::Deny)
$fileAcl.AddAccessRule($fileRule)
$parentAcl.AddAccessRule($parentRule)
[System.IO.File]::SetAccessControl($file, $fileAcl)
[System.IO.Directory]::SetAccessControl($parent, $parentAcl)
exit 0

//! Windows handle-relative opens. All data reads/writes remain `std::fs::File` IO.
//!
//! These declarations use published C structures, not private NT layouts. RootDirectory
//! is always a borrowed, live filesystem directory handle and ObjectName is one component.

use std::ffi::{OsStr, OsString, c_void};
use std::fs::File;
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::ptr;

// Access, sharing, creation and option contracts:
// https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile
const FILE_LIST_DIRECTORY: u32 = 0x0001;
const FILE_READ_DATA: u32 = 0x0001;
const FILE_WRITE_DATA: u32 = 0x0002;
const FILE_READ_ATTRIBUTES: u32 = 0x0080;
const DELETE: u32 = 0x0001_0000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const FILE_SHARE_READ: u32 = 0x0001;
const FILE_SHARE_WRITE: u32 = 0x0002;
const FILE_CREATE: u32 = 0x0002;
const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0020;
const FILE_NON_DIRECTORY_FILE: u32 = 0x0040;
const FILE_DELETE_ON_CLOSE: u32 = 0x1000;
const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x0080;
const OBJ_CASE_INSENSITIVE: u32 = 0x0040;

// FileFullDirectoryInfo / FileFullDirectoryRestartInfo and their record layout:
// https://learn.microsoft.com/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class
// https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_full_dir_info
const FILE_FULL_DIRECTORY_INFO: i32 = 14;
const FILE_FULL_DIRECTORY_RESTART_INFO: i32 = 15;
// https://learn.microsoft.com/windows/win32/fileio/file-attribute-constants
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0010;
const FILE_ATTRIBUTE_DEVICE: u32 = 0x0040;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
// https://learn.microsoft.com/windows/win32/debug/system-error-codes--0-499-
const ERROR_NO_MORE_FILES: i32 = 18;

// ST-3: fixed working memory, independent of the directory size. 128 KiB fits the
// largest u16-counted component (65534 UTF-16 bytes), its header and alignment.
const DIRECTORY_BUFFER_BYTES: usize = 128 * 1024;

#[repr(C)]
struct FileFullDirInfo {
    next_entry_offset: u32,
    file_index: u32,
    creation_time: i64,
    last_access_time: i64,
    last_write_time: i64,
    change_time: i64,
    end_of_file: i64,
    allocation_size: i64,
    file_attributes: u32,
    file_name_length: u32,
    ea_size: u32,
    file_name: [u16; 1],
}

pub(super) struct DirectoryEntry {
    pub name: OsString,
    pub kind: crate::EntryKind,
    pub size: Option<u64>,
}

// https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_unicode_string
#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *mut u16,
}

// https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_object_attributes
#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root_directory: *mut c_void,
    object_name: *mut UnicodeString,
    attributes: u32,
    security_descriptor: *mut c_void,
    security_quality_of_service: *mut c_void,
}

// https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/ns-wdm-_io_status_block
#[repr(C)]
union IoStatus {
    status: i32,
    pointer: *mut c_void,
}

#[repr(C)]
struct IoStatusBlock {
    status: IoStatus,
    information: usize,
}

// FILE_ID_INFO embeds FILE_ID_128, which is exactly BYTE Identifier[16].
// https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_info
// https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-file_id_128
#[repr(C)]
struct FileIdInfo {
    volume_serial_number: u64,
    file_id: [u8; 16],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    // Signature and directory-relative semantics:
    // https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntopenfile
    fn NtOpenFile(
        handle: *mut *mut c_void,
        access: u32,
        attributes: *mut ObjectAttributes,
        status: *mut IoStatusBlock,
        share: u32,
        options: u32,
    ) -> i32;

    // Signature, FILE_CREATE and synchronous completion:
    // https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile
    fn NtCreateFile(
        handle: *mut *mut c_void,
        access: u32,
        attributes: *mut ObjectAttributes,
        status: *mut IoStatusBlock,
        allocation_size: *const i64,
        file_attributes: u32,
        share: u32,
        disposition: u32,
        options: u32,
        ea_buffer: *const c_void,
        ea_length: u32,
    ) -> i32;

    // https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-rtlntstatustodoserror
    fn RtlNtStatusToDosError(status: i32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    // FileIdInfo (0x12) returns FILE_ID_INFO. FileFullDirectoryInfo (14) and
    // FileFullDirectoryRestartInfo (15) return a FILE_FULL_DIR_INFO record chain.
    // https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex
    fn GetFileInformationByHandleEx(
        handle: *mut c_void,
        information_class: i32,
        information: *mut c_void,
        information_size: u32,
    ) -> i32;

    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle
    fn SetFileInformationByHandle(
        handle: *mut c_void,
        information_class: i32,
        information: *const c_void,
        information_size: u32,
    ) -> i32;
}

/// Inspect only the name, retaining a reference so its ID cannot be recycled.
/// Attributes-only access does not claim to pin the name or bypass data locks.
pub(super) fn inspect_entry(parent: &File, name: &OsStr) -> io::Result<File> {
    open_relative(parent, name, FILE_READ_ATTRIBUTES, 7, 0)
}

/// Pin the inspected name for deletion, WITHOUT requesting deletion at open.
/// READ_DATA (LIST_DIRECTORY for a directory) enforces ordinary sharing checks.
/// No backup intent, no following reparse points, and no content reads.
pub(super) fn pin_entry(parent: &File, name: &OsStr) -> io::Result<File> {
    open_relative(
        parent,
        name,
        DELETE | FILE_READ_DATA | FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ,
        0,
    )
}

/// Marks precisely the opened link for deletion, not a newly resolved pathname.
pub(super) fn dispose_entry(file: &File) -> io::Result<()> {
    // FILE_DISPOSITION_INFO is a single BOOLEAN (one byte), NOT a Win32 BOOL.
    // https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_disposition_info
    // FileDispositionInfo = 4; handle must have DELETE access. Closing the handle
    // removes this link. Other hardlink names/data survive (MS-FSA 2.1.5.15.3).
    // https://learn.microsoft.com/openspecs/windows_protocols/ms-fsa/386d9ec5-e0f6-4853-b175-c05be01419e0
    let delete: u8 = 1;
    // SAFETY: file is the live, uniquely owned DELETE-capable entry handle. The
    // synchronous call borrows one initialized byte with the documented layout.
    let ok = unsafe {
        SetFileInformationByHandle(file.as_raw_handle(), 4, (&delete as *const u8).cast(), 1)
    };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn native_error(status: i32) -> io::Error {
    // SAFETY: this function accepts every NTSTATUS value and does not dereference memory.
    let code = unsafe { RtlNtStatusToDosError(status) };
    io::Error::from_raw_os_error(code as i32)
}

fn finish_open(status: i32, handle: *mut c_void) -> io::Result<File> {
    if status < 0 {
        return Err(native_error(status));
    }
    // Every open below is synchronous; NT_SUCCESS therefore supplies a completed,
    // uniquely owned file handle. No wrapper adopts the borrowed parent handle.
    if handle.is_null() || handle.addr() == usize::MAX {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "native file open returned an invalid handle",
        ));
    }
    // SAFETY: a successful synchronous NtOpenFile/NtCreateFile transfers one owned file
    // handle to us. File closes it exactly once; no other code owns this returned handle.
    Ok(unsafe { File::from_raw_handle(handle) })
}

fn relative_name<T>(
    parent: &File,
    name: &OsStr,
    use_name: impl FnOnce(&mut ObjectAttributes) -> io::Result<T>,
) -> io::Result<T> {
    // UNICODE_STRING lengths are byte counts in u16. Limit allocation even for an
    // adversarial name, preserving unpaired UTF-16 units without lossy conversion.
    let mut units: Vec<u16> = name.encode_wide().take(u16::MAX as usize / 2 + 1).collect();
    if units.is_empty()
        || name == OsStr::new(".")
        || name == OsStr::new("..")
        || units.iter().any(|unit| matches!(*unit, 0 | 47 | 58 | 92))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "handle-relative file name must be one ordinary component",
        ));
    }
    let byte_count = u16::try_from(units.len() * 2).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "handle-relative file name is too long",
        )
    })?;
    let mut unicode = UnicodeString {
        length: byte_count,
        maximum_length: byte_count,
        buffer: units.as_mut_ptr(),
    };
    let mut attributes = ObjectAttributes {
        length: size_of::<ObjectAttributes>() as u32,
        root_directory: parent.as_raw_handle(),
        object_name: &mut unicode,
        // User-mode NtCreateFile documents zero or CASE_INSENSITIVE here. Do not rely
        // on undocumented combinations of OBJ_DONT_REPARSE and RootDirectory.
        attributes: OBJ_CASE_INSENSITIVE,
        security_descriptor: ptr::null_mut(),
        security_quality_of_service: ptr::null_mut(),
    };
    // The synchronous closure cannot outlive parent, unicode or its backing UTF-16 Vec.
    use_name(&mut attributes)
}

fn open_relative(
    parent: &File,
    name: &OsStr,
    access: u32,
    share: u32,
    options: u32,
) -> io::Result<File> {
    relative_name(parent, name, |attributes| {
        let mut handle = ptr::null_mut();
        let mut io_status = IoStatusBlock {
            status: IoStatus {
                pointer: ptr::null_mut(),
            },
            information: 0,
        };
        // SAFETY: parent is a borrowed live directory File. attributes and its counted,
        // single-component UTF-16 name remain live for the call. Both output pointers
        // target correctly aligned, writable C-layout storage. SYNCHRONIZE plus
        // SYNCHRONOUS_IO_NONALERT requests completed IO before that storage is released.
        let status = unsafe {
            NtOpenFile(
                &mut handle,
                access | SYNCHRONIZE,
                attributes,
                &mut io_status,
                share,
                options | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            )
        };
        finish_open(status, handle)
    })
}

/// Open the child entry itself. The caller must reject reparse points and non-directories
/// using the returned File's metadata before treating it as a directory.
pub(super) fn open_directory(
    parent: &File,
    name: &OsStr,
    workspace_root: bool,
    cleanup: bool,
    delete_on_close: bool,
) -> io::Result<File> {
    let access = FILE_LIST_DIRECTORY
        | FILE_READ_ATTRIBUTES
        | if cleanup || delete_on_close {
            DELETE
        } else {
            0
        };
    let share = FILE_SHARE_READ | if workspace_root { 0 } else { FILE_SHARE_WRITE };
    // FILE_DIRECTORY_FILE is unnecessary: inspect the returned metadata instead. This
    // avoids assuming it combines with options omitted from its documented allow-list.
    let options = if delete_on_close {
        FILE_DELETE_ON_CLOSE
    } else {
        0
    };
    open_relative(parent, name, access, share, options)
}

/// Exclusively creates a new regular file below a live directory handle. Returning File
/// keeps its name pinned while the caller writes the bytes through the standard library.
pub(super) fn create_file(parent: &File, name: &OsStr) -> io::Result<File> {
    create_relative_file(
        parent,
        name,
        FILE_WRITE_DATA | FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ,
    )
}

/// A conversation owns this new name until explicit disposal. Other readers and
/// writers may open it, but no caller can replace the name while this handle lives.
pub(super) fn create_snapshot(parent: &File, name: &OsStr) -> io::Result<File> {
    create_relative_file(
        parent,
        name,
        FILE_WRITE_DATA | FILE_READ_ATTRIBUTES | DELETE,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
    )
}

/// A newly created workspace marker can be disposed even if its content write fails.
pub(super) fn create_owned_file(parent: &File, name: &OsStr) -> io::Result<File> {
    create_relative_file(
        parent,
        name,
        FILE_WRITE_DATA | FILE_READ_ATTRIBUTES | DELETE,
        FILE_SHARE_READ,
    )
}

fn create_relative_file(parent: &File, name: &OsStr, access: u32, share: u32) -> io::Result<File> {
    relative_name(parent, name, |attributes| {
        let mut handle = ptr::null_mut();
        let mut io_status = IoStatusBlock {
            status: IoStatus {
                pointer: ptr::null_mut(),
            },
            information: 0,
        };
        // SAFETY: all structures and the counted component buffer are live, initialized,
        // correctly aligned C-layout values. parent remains borrowed. Optional allocation
        // and EA pointers are null with EA size zero. FILE_CREATE never opens/replaces an
        // existing entry. Synchronous flags keep output storage live until completion.
        let status = unsafe {
            NtCreateFile(
                &mut handle,
                access | SYNCHRONIZE,
                attributes,
                &mut io_status,
                ptr::null(),
                FILE_ATTRIBUTE_NORMAL,
                share,
                FILE_CREATE,
                FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
                ptr::null(),
                0,
            )
        };
        finish_open(status, handle)
    })
}

/// Open only this child entry for delete-on-close; it cannot traverse a reparse target.
/// The caller must already have authorized its deletion. Closing File performs cleanup.
pub(super) fn delete_file(parent: &File, name: &OsStr) -> io::Result<File> {
    open_relative(
        parent,
        name,
        DELETE | FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ,
        FILE_NON_DIRECTORY_FILE | FILE_DELETE_ON_CLOSE,
    )
}

/// Ordinary content read (no backup intent), anchored at a live directory object.
/// The caller inspects metadata and rejects links/non-files before reading any bytes.
pub(super) fn read_file(parent: &File, name: &OsStr) -> io::Result<File> {
    open_relative(
        parent,
        name,
        FILE_READ_DATA | FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ,
        0,
    )
}

/// Volume serial number plus the complete 128-bit file ID, with fixed byte encoding.
pub(super) fn identity(file: &File) -> io::Result<[u8; 24]> {
    let mut info = FileIdInfo {
        volume_serial_number: 0,
        file_id: [0; 16],
    };
    // SAFETY: file is a live filesystem File, not a pipe. The output is an initialized,
    // correctly aligned FILE_ID_INFO and the byte size matches exactly. Class 0x12 is
    // documented by GetFileInformationByHandleEx as returning this structure.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            0x12,
            (&mut info as *mut FileIdInfo).cast(),
            size_of::<FileIdInfo>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut bytes = [0; 24];
    bytes[..8].copy_from_slice(&info.volume_serial_number.to_le_bytes());
    bytes[8..].copy_from_slice(&info.file_id);
    Ok(bytes)
}

/// Streams entries of this directory object without resolving its pathname again.
/// The caller keeps the parent chain pinned, checks this handle's kind and opens
/// descendants relative to it. The query is not an atomic snapshot of concurrent edits.
pub(super) fn enumerate_directory(
    file: &File,
    mut visit: impl FnMut(DirectoryEntry),
) -> io::Result<()> {
    // MS-FSA 2.1.5.6.3 queries Open.File.DirectoryList, not a pathname or reparse target:
    // https://learn.microsoft.com/openspecs/windows_protocols/ms-fsa/fa8194e0-53ec-413b-8315-e8fa85396fd8
    // A u64 allocation satisfies the documented 8-byte record alignment. Reuse the
    // same bounded buffer; zeroing prevents stale data in its unused tail being parsed.
    let mut storage = vec![0_u64; DIRECTORY_BUFFER_BYTES / size_of::<u64>()];
    let mut information_class = FILE_FULL_DIRECTORY_RESTART_INFO;
    loop {
        storage.fill(0);
        // SAFETY: file is a borrowed live directory handle. storage is initialized,
        // writable, 8-byte aligned and exactly DIRECTORY_BUFFER_BYTES long. The
        // synchronous call writes a chain of the published FILE_FULL_DIR_INFO layout.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                information_class,
                storage.as_mut_ptr().cast(),
                DIRECTORY_BUFFER_BYTES as u32,
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_NO_MORE_FILES) {
                Ok(())
            } else {
                Err(error)
            };
        }
        // SAFETY: storage remains initialized and live, the byte count equals the
        // complete u64 allocation, and no mutable access occurs during parsing. The
        // API has no returned byte count, so every record is bounded by this slice and
        // the documented last-record marker (NextEntryOffset == 0).
        let bytes = unsafe {
            std::slice::from_raw_parts(storage.as_ptr().cast::<u8>(), DIRECTORY_BUFFER_BYTES)
        };
        parse_directory_page(bytes, &mut visit)?;
        information_class = FILE_FULL_DIRECTORY_INFO;
    }
}

fn invalid_directory_record() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "directory query returned an invalid entry record",
    )
}

fn directory_field<const N: usize>(bytes: &[u8], offset: usize) -> io::Result<[u8; N]> {
    let end = offset.checked_add(N).ok_or_else(invalid_directory_record)?;
    bytes
        .get(offset..end)
        .and_then(|field| field.try_into().ok())
        .ok_or_else(invalid_directory_record)
}

fn parse_directory_page(
    mut bytes: &[u8],
    visit: &mut impl FnMut(DirectoryEntry),
) -> io::Result<()> {
    // FileNameLength counts bytes, not characters; the fixed header ends at FileName,
    // not at sizeof(FILE_FULL_DIR_INFO), which can include trailing struct padding.
    // https://learn.microsoft.com/openspecs/windows_protocols/ms-fsa/fa8194e0-53ec-413b-8315-e8fa85396fd8
    const NAME_OFFSET: usize = offset_of!(FileFullDirInfo, file_name);
    loop {
        let next = u32::from_le_bytes(directory_field(
            bytes,
            offset_of!(FileFullDirInfo, next_entry_offset),
        )?) as usize;
        let name_length = u32::from_le_bytes(directory_field(
            bytes,
            offset_of!(FileFullDirInfo, file_name_length),
        )?) as usize;
        if name_length == 0 || !name_length.is_multiple_of(2) || name_length > u16::MAX as usize {
            return Err(invalid_directory_record());
        }
        let name_end = NAME_OFFSET
            .checked_add(name_length)
            .ok_or_else(invalid_directory_record)?;
        if next != 0 && (!next.is_multiple_of(8) || next < name_end || next >= bytes.len()) {
            return Err(invalid_directory_record());
        }
        let name_bytes = bytes
            .get(NAME_OFFSET..name_end)
            .ok_or_else(invalid_directory_record)?;
        let units: Vec<u16> = name_bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        if units.iter().any(|unit| matches!(*unit, 0 | 47 | 58 | 92)) {
            return Err(invalid_directory_record());
        }
        // Native enumeration includes these special directory references. They must
        // never become relative paths or be passed to the child-opening operation.
        if units != [46] && units != [46, 46] {
            let attributes = u32::from_le_bytes(directory_field(
                bytes,
                offset_of!(FileFullDirInfo, file_attributes),
            )?);
            let kind = if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                crate::EntryKind::Link
            } else if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                crate::EntryKind::Directory
            } else if attributes & FILE_ATTRIBUTE_DEVICE != 0 {
                crate::EntryKind::Other
            } else {
                crate::EntryKind::File
            };
            let size = if kind == crate::EntryKind::File {
                let end_of_file = i64::from_le_bytes(directory_field(
                    bytes,
                    offset_of!(FileFullDirInfo, end_of_file),
                )?);
                Some(u64::try_from(end_of_file).map_err(|_| invalid_directory_record())?)
            } else {
                None
            };
            visit(DirectoryEntry {
                // Windows names can contain unpaired UTF-16 units; preserve them.
                name: OsString::from_wide(&units),
                kind,
                size,
            });
        }
        if next == 0 {
            return Ok(());
        }
        bytes = bytes.get(next..).ok_or_else(invalid_directory_record)?;
    }
}

#[cfg(test)]
mod directory_record_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn directory_record_layout_matches_the_published_windows_abi() {
        // Independent expected offsets for the documented FILE_FULL_DIR_INFO C
        // layout; record() below deliberately does not serve as the ABI oracle.
        assert_eq!(size_of::<FileFullDirInfo>(), 72);
        assert_eq!(std::mem::align_of::<FileFullDirInfo>(), 8);
        assert_eq!(offset_of!(FileFullDirInfo, end_of_file), 40);
        assert_eq!(offset_of!(FileFullDirInfo, file_attributes), 56);
        assert_eq!(offset_of!(FileFullDirInfo, file_name_length), 60);
        assert_eq!(offset_of!(FileFullDirInfo, ea_size), 64);
        assert_eq!(offset_of!(FileFullDirInfo, file_name), 68);
    }

    fn record(name: &[u16], attributes: u32, size: i64, last: bool) -> Vec<u8> {
        let end = offset_of!(FileFullDirInfo, file_name) + name.len() * 2;
        let length = end.next_multiple_of(8);
        let mut bytes = vec![0; length];
        let next = if last { 0 } else { length as u32 };
        bytes[..4].copy_from_slice(&next.to_le_bytes());
        let start = offset_of!(FileFullDirInfo, file_attributes);
        bytes[start..start + 4].copy_from_slice(&attributes.to_le_bytes());
        let start = offset_of!(FileFullDirInfo, file_name_length);
        bytes[start..start + 4].copy_from_slice(&(name.len() as u32 * 2).to_le_bytes());
        let start = offset_of!(FileFullDirInfo, end_of_file);
        bytes[start..start + 8].copy_from_slice(&size.to_le_bytes());
        for (index, unit) in name.iter().enumerate() {
            let start = offset_of!(FileFullDirInfo, file_name) + index * 2;
            bytes[start..start + 2].copy_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn directory_records_preserve_names_and_stop_at_the_last_entry() {
        // T033 r4 criteria 4/11/19: no lossy name conversion, traversal references,
        // or parsing of zero-filled unused query-buffer bytes as another entry.
        let mut page = record(&[46], FILE_ATTRIBUTE_DIRECTORY, 0, false);
        page.extend(record(&[46, 46], FILE_ATTRIBUTE_DIRECTORY, 0, false));
        page.extend(record(&[0xd800, 97], FILE_ATTRIBUTE_NORMAL, 23, false));
        page.extend(record(
            &[98],
            FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY,
            41,
            false,
        ));
        page.extend(record(&[99], FILE_ATTRIBUTE_DIRECTORY, 0, false));
        page.extend(record(&[100], FILE_ATTRIBUTE_DEVICE, 0, true));
        page.extend([0; 200]);
        let mut entries = Vec::new();
        parse_directory_page(&page, &mut |entry| entries.push(entry)).unwrap();
        assert_eq!(entries.len(), 4);
        assert_eq!(
            entries[0].name.encode_wide().collect::<Vec<_>>(),
            [0xd800, 97]
        );
        assert_eq!(entries[0].kind, crate::EntryKind::File);
        assert_eq!(entries[0].size, Some(23));
        assert_eq!(entries[1].kind, crate::EntryKind::Link);
        assert_eq!(entries[1].size, None);
        assert_eq!(entries[2].kind, crate::EntryKind::Directory);
        assert_eq!(entries[2].size, None);
        assert_eq!(entries[3].kind, crate::EntryKind::Other);
        assert_eq!(entries[3].size, None);
    }

    #[test]
    fn directory_records_reject_invalid_bounds_and_components() {
        // T033 r4 criterion 11 and ER-5: every malformed record is an explicit
        // InvalidData error, including forged paths and signed-size corruption.
        let valid = record(&[97], FILE_ATTRIBUTE_NORMAL, 3, true);
        let mut bad_pages = vec![vec![], valid[..60].to_vec(), vec![0; 200]];
        for next in [1_u32, 64, 72, u32::MAX] {
            let mut page = valid.clone();
            page[..4].copy_from_slice(&next.to_le_bytes());
            bad_pages.push(page);
        }
        for length in [0_u32, 1, 10, u32::MAX] {
            let mut page = valid.clone();
            let start = offset_of!(FileFullDirInfo, file_name_length);
            page[start..start + 4].copy_from_slice(&length.to_le_bytes());
            bad_pages.push(page);
        }
        for unit in [0, 47, 58, 92] {
            bad_pages.push(record(&[97, unit, 98], FILE_ATTRIBUTE_NORMAL, 1, true));
        }
        bad_pages.push(record(&[97], FILE_ATTRIBUTE_NORMAL, -1, true));
        for page in bad_pages {
            let result = parse_directory_page(&page, &mut |_| {});
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
        }
    }
}

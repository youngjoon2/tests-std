//! Windows handle-relative opens. All data reads/writes remain `std::fs::File` IO.
//!
//! These declarations use published C structures, not private NT layouts. RootDirectory
//! is always a borrowed, live filesystem directory handle and ObjectName is one component.

use std::ffi::{OsStr, c_void};
use std::fs::File;
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::ptr;

// Access, sharing, creation and option contracts:
// https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile
const FILE_LIST_DIRECTORY: u32 = 0x0001;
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
    // FileIdInfo is class 0x12 and requires a FILE_ID_INFO output buffer.
    // https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex
    fn GetFileInformationByHandleEx(
        handle: *mut c_void,
        information_class: i32,
        information: *mut c_void,
        information_size: u32,
    ) -> i32;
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
                FILE_WRITE_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
                attributes,
                &mut io_status,
                ptr::null(),
                FILE_ATTRIBUTE_NORMAL,
                FILE_SHARE_READ,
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
        FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES,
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

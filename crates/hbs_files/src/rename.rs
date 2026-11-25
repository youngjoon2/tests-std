use std::{
    fs::File,
    io,
    mem::{offset_of, size_of},
    os::windows::{ffi::OsStrExt, io::AsRawHandle},
    path::Path,
};
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{FILE_RENAME_INFO, FileRenameInfo, SetFileInformationByHandle},
};

fn rename_info(target: &Path) -> io::Result<(Vec<usize>, u32)> {
    let name: Vec<u16> = target.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let name_bytes = name
        .len()
        .checked_mul(size_of::<u16>())
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(io::ErrorKind::InvalidInput)?;
    let bytes = offset_of!(FILE_RENAME_INFO, FileName)
        .checked_add(name_bytes as usize)
        .and_then(|n| n.checked_add(size_of::<u16>()))
        .and_then(|n| u32::try_from(n.max(size_of::<FILE_RENAME_INFO>())).ok())
        .ok_or(io::ErrorKind::InvalidInput)?;
    let mut storage = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
    let ptr = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: storage is pointer-aligned, zero-initialized, and contains space
    // for the fixed fields, the UTF-16 name and its trailing NUL. FileNameLength
    // excludes the terminator. The replace and root-directory fields stay zero.
    unsafe {
        (*ptr).FileNameLength = name_bytes;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*ptr).FileName).cast::<u16>(),
            name.len(),
        );
    }
    Ok((storage, bytes))
}

/// Renames the open file or directory without replacing an existing destination.
/// The caller holds the source with DELETE access and pins the destination's parents.
pub fn rename_handle_no_replace(file: &File, target: &Path) -> io::Result<()> {
    if !target.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let (storage, bytes) = rename_info(target)?;
    // SAFETY: storage owns an aligned FILE_RENAME_INFO for the call and file owns the handle.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileRenameInfo,
            storage.as_ptr().cast(),
            bytes,
        )
    }
    .map_err(system_error)
}

/// The system's own error: a Win32 code carried in an HRESULT (`0x8007xxxx`) becomes that
/// code, so that its kind is the standard one (`AlreadyExists` for an existing destination).
pub(crate) fn system_error(error: windows::core::Error) -> io::Error {
    let code = error.code().0 as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        io::Error::from(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_buffer_owns_its_utf16_terminator_at_every_alignment() {
        // The failed merge-gate target had 106 UTF-16 units. Its end was exactly
        // on an allocation word boundary on x64. No filesystem timing is involved.
        assert_eq!(
            rename_info(Path::new("C:/example/one\0two"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        let prefix = "C:/example/기록🧪/";
        for units in 106..110 {
            let target = format!(
                "{prefix}{}",
                "x".repeat(units - prefix.encode_utf16().count())
            );
            let (words, supplied) = rename_info(Path::new(&target)).unwrap();
            let bytes: Vec<_> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
            let start = offset_of!(FILE_RENAME_INFO, FileName);
            let name: Vec<_> = target.encode_utf16().flat_map(u16::to_ne_bytes).collect();
            let end = start + name.len();
            assert_eq!(
                bytes.get(end..end + 2),
                Some([0, 0].as_slice()),
                "missing terminator in allocation for {units} UTF-16 units"
            );
            let supplied = &bytes[..supplied as usize];
            assert_eq!(
                supplied.get(end..end + 2),
                Some([0, 0].as_slice()),
                "terminator outside supplied buffer"
            );
            assert_eq!(&supplied[start..end], name);
            let n = offset_of!(FILE_RENAME_INFO, FileNameLength);
            assert!(
                supplied[..n].iter().all(|&b| b == 0),
                "must not replace an existing destination"
            );
            assert_eq!(&supplied[n..n + 4], (name.len() as u32).to_ne_bytes());
        }
    }
}

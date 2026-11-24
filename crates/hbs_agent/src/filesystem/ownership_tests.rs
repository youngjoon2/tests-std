use super::*;
use ::windows::Win32::{Foundation::HANDLE, System::IO::DeviceIoControl};
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};

/// Give an empty test directory a mount point tag targeting its empty sibling.
/// The fixture only opens the tagged directory itself.
fn empty_junction(link: &Path, sibling: &Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    let target = fs::canonicalize(sibling)?;
    let name = target
        .to_str()
        .ok_or_else(|| Error::other("fixture path encoding"))?;
    let name = name.strip_prefix(r"\\?\").unwrap_or(name);
    let substitute: Vec<_> = format!(r"\??\{name}").encode_utf16().collect();
    let display: Vec<_> = name.encode_utf16().collect();
    let size = |n| {
        u16::try_from(n).map_err(|_| Error::new(ErrorKind::InvalidInput, "fixture path length"))
    };
    let names_len = (substitute.len() + display.len() + 2) * 2;
    let mut buffer = 0xa000_0003_u32.to_le_bytes().to_vec();
    for n in [
        8 + names_len,
        0,
        0,
        2 * substitute.len(),
        2 * (substitute.len() + 1),
        2 * display.len(),
    ] {
        buffer.extend_from_slice(&size(n)?.to_le_bytes());
    }
    for unit in substitute.into_iter().chain([0]).chain(display).chain([0]) {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }
    fs::create_dir(link)?;
    let entry = OpenOptions::new()
        .write(true)
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(link)?;
    let mut returned = 0;
    // SAFETY: SET_REPARSE_POINT uses this live, synchronous handle to an empty test directory.
    // The input carries two counted UTF-16 strings and stays live until the call returns.
    unsafe {
        DeviceIoControl(
            HANDLE(entry.as_raw_handle()),
            0x0009_00a4,
            Some(buffer.as_ptr().cast()),
            buffer.len() as u32,
            None,
            0,
            Some(&mut returned),
            None,
        )
    }
    .map_err(|error| Error::from_raw_os_error(error.code().0 & 0xffff))
}

#[test]
fn tagged_directory_fails_path_open_handle_validation_and_result_preflight() {
    let scratch = hbs_testkit::scratch_dir("agent-reparse-metadata");
    let empty = scratch.join("empty");
    let tagged = scratch.join("tagged");
    fs::create_dir(&empty).unwrap();
    empty_junction(&tagged, &empty).unwrap();
    let handle = OpenOptions::new()
        .read(true)
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(&tagged)
        .unwrap();
    assert_eq!(
        check_directory(&handle, &tagged).unwrap_err().kind,
        WorkspaceErrorKind::Link
    );
    drop(handle);
    assert_eq!(
        open_read(&tagged, true).unwrap_err().kind,
        WorkspaceErrorKind::Link
    );
    assert!(matches!(
        read_result(&tagged),
        Err(WorkspaceError {
            kind: WorkspaceErrorKind::Link,
            ..
        })
    ));
    fs::remove_dir(&tagged).unwrap();
    fs::remove_dir(&empty).unwrap();
    fs::remove_dir(scratch).unwrap();
}

#[test]
fn a_file_with_two_names_cannot_supply_proposal_bytes() {
    let scratch = hbs_testkit::scratch_dir("agent-link-count");
    let original = scratch.join("first");
    let alias = scratch.join("second");
    fs::write(&original, b"example").unwrap();
    fs::hard_link(&original, &alias).unwrap();
    assert!(matches!(
        read_result(&alias),
        Err(WorkspaceError {
            kind: WorkspaceErrorKind::Link,
            ..
        })
    ));
    fs::remove_file(alias).unwrap();
    assert!(matches!(read_result(&original), Ok(ReadResult::Bytes(bytes)) if bytes == b"example"));
    fs::remove_file(original).unwrap();
    fs::remove_dir(scratch).unwrap();
}

#[test]
fn an_intact_marker_from_a_different_directory_does_not_authorize_cleanup() {
    let scratch = hbs_testkit::scratch_dir("agent-marker-identity");
    let first = scratch.join("first");
    let second = scratch.join("other");
    for dir in [&first, &second] {
        fs::create_dir(dir).unwrap();
        crate::Workspace::prepare(dir, vec![]).unwrap();
    }
    let marker = second.join(WORKSPACE_MARKER);
    let original = fs::read(&marker).unwrap();
    fs::copy(first.join(WORKSPACE_MARKER), &marker).unwrap();
    let witness = second.join("example.txt");
    fs::write(&witness, b"preserve").unwrap();
    assert_eq!(
        crate::Workspace::cleanup(&second).unwrap_err().cause.kind,
        WorkspaceErrorKind::NotOwned
    );
    assert_eq!(fs::read(&witness).unwrap(), b"preserve");
    fs::write(marker, original).unwrap();
    crate::Workspace::cleanup(&second).unwrap();
    crate::Workspace::cleanup(&first).unwrap();
    fs::remove_dir(scratch).unwrap();
}

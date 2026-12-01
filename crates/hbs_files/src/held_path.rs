//! A file selected for an operation: its handle, and the handles of the folders of its final
//! path. The folders' handles are opened to read attributes only and do not keep a folder from
//! being renamed (judgment J101): the names are not held stable. What holds is "written where it
//! was checked, or refused", and it comes from asking the final names again once every handle
//! is open (`HeldPathError::NameChanged`); the assembly asks again by checking the path once
//! more right before it performs (contract 59, 4.1).
use std::fs::File;
use std::io::{self, Seek};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// Why a selected path was not held (contract 59, 4.4; judgment J85): the system's error, or
/// what the check found, each with its own words, never a Rust error kind standing for it. A
/// final location outside the caller's place is the caller's to judge ([`HeldPath::path`]).
#[derive(Debug)]
pub enum HeldPathError {
    /// A step the system refused, with its error: its text is the system's.
    System(io::Error),
    /// The final name of the file's folder, or of the file, changed while the path was
    /// checked: the name checked is not the name the handles hold.
    NameChanged,
    /// The path names a root: there is no parent folder to hold.
    NoParent,
    /// The path of a file not there yet has no file name.
    NoFileName,
    /// A name of the folder's final path is not a folder.
    NotAFolder,
}

impl HeldPathError {
    /// The cause in `lang`: the system's text as it writes it, or the check's words.
    pub fn cause_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::System(error) => error.to_string(),
            Self::NameChanged => lang
                .label(
                    "The name changed while it was checked",
                    "확인하는 동안 이름이 바뀜",
                )
                .to_owned(),
            Self::NoParent => lang
                .label("The path has no parent folder", "경로에 상위 폴더가 없음")
                .to_owned(),
            Self::NoFileName => lang
                .label("The path has no file name", "경로에 파일 이름이 없음")
                .to_owned(),
            Self::NotAFolder => lang
                .label(
                    "A part of the path is not a folder",
                    "경로의 한 부분이 폴더가 아님",
                )
                .to_owned(),
        }
    }
}

impl From<io::Error> for HeldPathError {
    fn from(error: io::Error) -> Self {
        Self::System(error)
    }
}

/// The selected file: its handle, or the system's error code of the file that was not there.
#[derive(Debug)]
enum Selected {
    Held(Mutex<File>),
    Absent { code: i32 },
}

#[derive(Debug)]
pub struct HeldPath {
    path: PathBuf,
    file: Selected,
    regular_file: bool,
    parent_exists: bool,
    _parents: Vec<File>,
}

impl HeldPath {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Borrow the validated handle at byte zero. More than one worker may read the selection.
    /// A selection that was not there answers the system's own "not found" of its open. Every
    /// error is the system's (judgment J85): a reader that panicked while it held the handle
    /// leaves no state of its own, since each borrow rewinds it first ([`lock`]).
    pub fn reader(&self) -> io::Result<MutexGuard<'_, File>> {
        let file = match &self.file {
            Selected::Held(file) => file,
            Selected::Absent { code } => return Err(io::Error::from_raw_os_error(*code)),
        };
        let mut reader = lock(file);
        reader.rewind()?;
        Ok(reader)
    }

    /// Whether the selected handle belongs to a regular file, as observed when opened.
    pub fn is_file(&self) -> bool {
        self.regular_file
    }

    pub fn parent_exists(&self) -> bool {
        self.parent_exists
    }

    pub fn existing(&self) -> bool {
        matches!(self.file, Selected::Held(_))
    }

    /// Follow the supplied name once. A comparing save also needs DELETE access to rename
    /// the selected file. No caller reads a byte until it has checked the returned location.
    #[cfg(windows)]
    pub fn open(path: &Path, for_save: bool) -> Result<Self, HeldPathError> {
        open_with(path, for_save, &mut final_name)
    }

    #[cfg(not(windows))]
    pub fn open(_: &Path, _: bool) -> Result<Self, HeldPathError> {
        Err(HeldPathError::System(io::ErrorKind::Unsupported.into()))
    }
}

/// [`HeldPath::open`] with the final names of its handles asked of `names` (the system's
/// [`final_name`] in the product), so a test can say another name at one of its steps.
#[cfg(windows)]
fn open_with(
    path: &Path,
    for_save: bool,
    names: &mut dyn FnMut(&File) -> io::Result<PathBuf>,
) -> Result<HeldPath, HeldPathError> {
    use std::fs::OpenOptions;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use windows::Win32::Storage::FileSystem::{
        DELETE, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ,
    };
    let open = |path: &Path, access: u32, flags: u32| {
        OpenOptions::new()
            .access_mode(access)
            .share_mode(FILE_SHARE_READ.0)
            .custom_flags(flags | FILE_FLAG_BACKUP_SEMANTICS.0)
            .open(path)
    };
    let absent = |at: &Path, error: &io::Error| {
        error.kind() == io::ErrorKind::NotFound
            && std::fs::symlink_metadata(at).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    };
    let file = match open(path, 0x8000_0000 | if for_save { DELETE.0 } else { 0 }, 0) {
        Ok(file) => Selected::Held(Mutex::new(file)),
        Err(error) => match error.raw_os_error() {
            Some(code) if absent(path, &error) => Selected::Absent { code },
            _ => return Err(error.into()),
        },
    };
    // A missing file can be published only into an existing directory.
    let parent = match &file {
        Selected::Held(file) => names(&lock(file))?.parent().map(Path::to_owned),
        Selected::Absent { .. } => path.parent().map(Path::to_owned),
    }
    .ok_or(HeldPathError::NoParent)?;
    let mut at = parent.as_path();
    let mut missing = Vec::new();
    let directory = loop {
        match open(at, FILE_READ_ATTRIBUTES.0, 0) {
            Ok(dir) => break dir,
            Err(error) if matches!(file, Selected::Absent { .. }) && absent(at, &error) => {
                // Nothing above is there: the system's answer of the last folder asked.
                let (Some(name), Some(up)) = (at.file_name(), at.parent()) else {
                    return Err(error.into());
                };
                missing.push(name);
                at = up;
            }
            Err(error) => return Err(error.into()),
        }
    };
    let physical = names(&directory)?;
    let mut parents = Vec::new();
    for part in physical.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let held = open(part, FILE_READ_ATTRIBUTES.0, FILE_FLAG_OPEN_REPARSE_POINT.0)?;
        holds_a_folder(held.metadata()?.file_attributes())?;
        parents.push(held);
    }
    if names(&directory)? != physical {
        return Err(HeldPathError::NameChanged);
    }
    let path = match &file {
        Selected::Held(file) => {
            let location = names(&lock(file))?;
            if location.parent() != Some(physical.as_path()) {
                return Err(HeldPathError::NameChanged);
            }
            location
        }
        Selected::Absent { .. } => {
            let mut dest = physical;
            dest.extend(missing.iter().rev());
            dest.join(path.file_name().ok_or(HeldPathError::NoFileName)?)
        }
    };
    let regular_file = match &file {
        Selected::Held(file) => lock(file).metadata()?.is_file(),
        Selected::Absent { .. } => false,
    };
    Ok(HeldPath {
        path,
        regular_file,
        file,
        parent_exists: missing.is_empty(),
        _parents: parents,
    })
}

/// The selected file's handle. A worker that panicked while it held it poisoned the lock, but
/// the handle keeps no state of the lock's: its position is rewound before every read
/// ([`HeldPath::reader`]). So the lock is taken as it is, and no error of this crate's own
/// words stands for the system's (judgment J85).
fn lock(file: &Mutex<File>) -> MutexGuard<'_, File> {
    file.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A name of the folder's final path, opened with these attributes, is held when it is a folder:
/// its handle is kept while the selection is, but it does not keep the folder from being renamed
/// (judgment J101); a change is found by asking the final names again (`NameChanged`). A folder
/// that is also a reparse point (a cloud placeholder, a volume mount point) is held as any other
/// (judgment J85): the final path the system gave is resolved already, and whether the location
/// is the caller's is judged on it.
#[cfg(windows)]
fn holds_a_folder(attributes: u32) -> Result<(), HeldPathError> {
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;
    if attributes & FILE_ATTRIBUTE_DIRECTORY.0 == 0 {
        return Err(HeldPathError::NotAFolder);
    }
    Ok(())
}

#[cfg(windows)]
fn final_name(file: &File) -> io::Result<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
    use windows::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{FILE_NAME_NORMALIZED, GetFinalPathNameByHandleW},
    };
    let mut buffer = vec![0u16; 260];
    loop {
        // SAFETY: file owns the handle for this call and buffer is a writable UTF-16 slice.
        let count = unsafe {
            GetFinalPathNameByHandleW(
                HANDLE(file.as_raw_handle()),
                &mut buffer,
                FILE_NAME_NORMALIZED,
            )
        } as usize;
        if count == 0 {
            return Err(io::Error::last_os_error());
        }
        if count < buffer.len() {
            return Ok(OsString::from_wide(&buffer[..count]).into());
        }
        buffer.resize(count + 1, 0);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use hbs_schema::language::Language;
    use std::fs;

    /// Judgment J85: a folder of the final path that is a reparse point and a folder (a cloud
    /// placeholder, a mount point) is held as any other folder; what is no folder is not
    /// (`NotAFolder`). Holding it does not keep its name (judgment J101). Catches the reparse
    /// point attribute refused again, and a file taken for a folder.
    #[test]
    fn a_folder_that_is_a_reparse_point_holds_the_names_below_it() {
        use windows::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        };
        assert!(holds_a_folder(FILE_ATTRIBUTE_DIRECTORY.0).is_ok());
        assert!(
            holds_a_folder(FILE_ATTRIBUTE_DIRECTORY.0 | FILE_ATTRIBUTE_REPARSE_POINT.0).is_ok()
        );
        for attributes in [FILE_ATTRIBUTE_ARCHIVE.0, FILE_ATTRIBUTE_REPARSE_POINT.0] {
            assert!(matches!(
                holds_a_folder(attributes),
                Err(HeldPathError::NotAFolder)
            ));
        }
    }

    /// Judgment J85: a final name that is another one when it is asked again (the folder's, then
    /// the file's) is `NameChanged`, said in both languages without a Rust error kind's words,
    /// and the same file asked with no change is held at its final name. Catches the second
    /// look at either name left out, and the refusal said as `invalid input parameter`.
    #[test]
    fn a_name_that_changes_while_it_is_checked_is_said_so() {
        let scratch = hbs_testkit::scratch_dir("held-name-EXAMPLE");
        let file = scratch.join("sample.hbt");
        fs::write(&file, b"EXAMPLE").unwrap();
        let held = HeldPath::open(&file, false).unwrap();
        assert!(held.existing() && held.is_file());
        assert_eq!(held.path().file_name(), file.file_name());
        let physical = held.path().parent().unwrap().to_owned();
        drop(held);
        // The asks in order: the file (its folder), the folder, the folder again, the file.
        for changed in [3, 4] {
            let mut asked = 0;
            let mut names = |handle: &File| {
                asked += 1;
                let name = final_name(handle)?;
                Ok(if asked == changed {
                    physical.join("moved").join(name.file_name().unwrap())
                } else {
                    name
                })
            };
            let refused = open_with(&file, false, &mut names).unwrap_err();
            assert!(matches!(refused, HeldPathError::NameChanged), "{refused:?}");
            assert_eq!(
                refused.cause_in(Language::Korean),
                "확인하는 동안 이름이 바뀜"
            );
            let english = refused.cause_in(Language::English);
            assert_eq!(english, "The name changed while it was checked");
            assert_ne!(
                english,
                io::Error::from(io::ErrorKind::InvalidInput).to_string()
            );
        }
        fs::remove_dir_all(scratch).unwrap();
    }

    /// A drive's root has no folder above it to hold: `NoParent`, in its own words. Catches a
    /// root held without its parent chain, or refused with a Rust error kind's text.
    #[test]
    fn a_drive_root_has_no_parent_to_hold() {
        let scratch = hbs_testkit::scratch_dir("held-root-EXAMPLE");
        let root = scratch.ancestors().last().unwrap().to_owned();
        let refused = HeldPath::open(&root, false).unwrap_err();
        assert!(matches!(refused, HeldPathError::NoParent), "{refused:?}");
        assert_eq!(
            refused.cause_in(Language::English),
            "The path has no parent folder"
        );
        fs::remove_dir_all(scratch).unwrap();
    }

    /// Review BB3-FN F11 (judgment J85): a reader that panicked while it held the selection
    /// leaves the next reader the same bytes from byte zero, not an error in this crate's own
    /// English (`file reader interrupted`) where the system's text belongs. Catches a poisoned
    /// lock answered with an error, and the panicked reader's position kept.
    #[test]
    fn a_reader_that_panicked_leaves_the_selection_readable() {
        use std::io::Read;
        let scratch = hbs_testkit::scratch_dir("held-poisoned-EXAMPLE");
        let file = scratch.join("sample.hbt");
        fs::write(&file, b"EXAMPLE bytes").unwrap();
        let held = HeldPath::open(&file, false).unwrap();
        std::thread::scope(|scope| {
            let panicked = scope
                .spawn(|| {
                    let mut reader = held.reader().unwrap();
                    let mut first = [0u8; 4];
                    reader.read_exact(&mut first).unwrap();
                    panic!("EXAMPLE reader panics while it holds the selection");
                })
                .join();
            assert!(panicked.is_err());
        });
        let mut bytes = Vec::new();
        held.reader().unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"EXAMPLE bytes");
        drop(held);
        fs::remove_dir_all(scratch).unwrap();
    }

    /// A selection that is not there is held by its parent; reading it answers the system's
    /// own "not found" of its open (its code and text), not a Rust error kind's words. Catches
    /// `ErrorKind::NotFound` standing for the system's answer.
    #[test]
    fn a_missing_selection_reads_as_the_systems_not_found() {
        let scratch = hbs_testkit::scratch_dir("held-missing-EXAMPLE");
        let held = HeldPath::open(&scratch.join("missing.hbt"), false).unwrap();
        assert!(!held.existing() && held.parent_exists() && !held.is_file());
        let error = held.reader().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.raw_os_error().is_some(), "{error:?}");
        assert_ne!(
            error.to_string(),
            io::Error::from(io::ErrorKind::NotFound).to_string()
        );
        drop(held);
        fs::remove_dir_all(scratch).unwrap();
    }
}

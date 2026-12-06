//! The handles of a staging folder (ADR 0060, 「안고 가는 위험」): each folder and file it makes
//! is held from the moment it is made until the staging is discarded, so that no other process
//! deletes, renames or writes it in between, and it is removed by its identity, never by what a
//! path names at that moment.
use crate::executable_pack::install::windows::{Identity, dispose, identity};
use crate::executable_pack::os;
use hbs_schema::{human_text, language::LocalizedText};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

const GENERIC_READ: u32 = 0x8000_0000;
/// `FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES`: what the folder install's pin asks of a folder.
const LIST_FOLDER: u32 = 0x0081;
/// `DELETE | FILE_READ_ATTRIBUTES`.
const DELETE: u32 = 0x0001_0080;
const SHARE_READ: u32 = 0x1;
const SHARE_ALL: u32 = 0x7;
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// A folder just made, held: readers may share it, no one may write, rename or delete it while
/// the handle is open. A link where the folder was made is refused, not followed.
pub(super) fn folder(path: &Path) -> Result<(File, Identity), LocalizedText> {
    let file = OpenOptions::new()
        .access_mode(LIST_FOLDER)
        .share_mode(SHARE_READ)
        .custom_flags(OPEN_REPARSE_POINT | BACKUP_SEMANTICS)
        .open(path)
        .map_err(os)?;
    let meta = file.metadata().map_err(os)?;
    if meta.file_attributes() & ATTRIBUTE_REPARSE_POINT != 0 || !meta.is_dir() {
        return Err(human_text!(
            "the staged folder is a link or no folder",
            "준비한 폴더가 링크이거나 폴더가 아니다"
        ));
    }
    let id = identity(&file)?;
    Ok((file, id))
}

/// Writes `bytes` into the new file `path` and holds it read-only. The file is made with
/// `create_new` and denies other writers and deletion from the start; after its writer is
/// closed it is opened again, denying the same, and must be the same file with the same bytes:
/// a change in the moment between the two handles is found, not read.
pub(super) fn file(
    path: &Path,
    bytes: &[u8],
    made: &mut Option<Identity>,
) -> Result<File, LocalizedText> {
    let mut writer = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(SHARE_READ)
        .open(path)
        .map_err(os)?;
    let id = identity(&writer)?;
    *made = Some(id);
    writer.write_all(bytes).map_err(os)?;
    drop(writer);
    let mut reader = OpenOptions::new()
        .access_mode(GENERIC_READ)
        .share_mode(SHARE_READ)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
        .map_err(os)?;
    let meta = reader.metadata().map_err(os)?;
    if meta.file_attributes() & ATTRIBUTE_REPARSE_POINT != 0
        || !meta.is_file()
        || identity(&reader)? != id
    {
        return Err(human_text!(
            "the staged file was replaced while it was written",
            "준비한 파일이 쓰는 동안 다른 파일로 바뀌었다"
        ));
    }
    if !same_bytes(&mut reader, bytes).map_err(os)? {
        return Err(human_text!(
            "the staged file changed while it was written",
            "준비한 파일의 내용이 쓰는 동안 바뀌었다"
        ));
    }
    Ok(reader)
}

/// Whether `file` holds exactly `bytes`, read in pieces.
fn same_bytes(file: &mut File, bytes: &[u8]) -> io::Result<bool> {
    let mut piece = vec![0u8; 64 * 1024];
    let mut at = 0;
    loop {
        let n = file.read(&mut piece)?;
        if n == 0 {
            return Ok(at == bytes.len());
        }
        if bytes.get(at..at + n) != Some(&piece[..n]) {
            return Ok(false);
        }
        at += n;
    }
}

/// Whether the held folder has become a link (a junction set on it while it was empty).
pub(super) fn is_link(file: &File) -> Result<bool, LocalizedText> {
    Ok(file.metadata().map_err(os)?.file_attributes() & ATTRIBUTE_REPARSE_POINT != 0)
}

/// Removes the folder or file at `path` if it is the one the staging made (`made`): the path is
/// opened without following a link, its identity compared, and it is deleted through that
/// handle. Gone already is done; another object there is left as it is and said.
pub(super) fn remove(path: &Path, made: &Identity) -> Result<(), LocalizedText> {
    let file = match OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(SHARE_ALL)
        .custom_flags(OPEN_REPARSE_POINT | BACKUP_SEMANTICS)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(os(e)),
    };
    if identity(&file)? != *made {
        return Err(human_text!(
            "not the folder or file the staging made · left as it is",
            "준비가 만든 폴더나 파일이 아니다 · 그대로 둔다"
        ));
    }
    dispose(file)
}

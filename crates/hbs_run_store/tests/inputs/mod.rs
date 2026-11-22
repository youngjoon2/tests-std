//! `store_input` (`hbs_run_store.md` 4): exact bytes under the hex of their digest, written
//! once and never overwritten.

use crate::support::{INPUTS, RUN, bytes, created, folder, names, out_in, remove, scratch, write};
use hbs_files::digest;
use hbs_run_store::StoreError;
use hbs_schema::Source;
use std::fs::{self, File};

/// Bytes an editor or a decoder could change: a byte order mark, CR LF, a NUL, bytes that are
/// not UTF-8, no LF at the end.
const AWKWARD: &[u8] = b"\xef\xbb\xbftest \"a\"\r\n\x00\xff\xfe\xed\x95";

/// The slip it catches: an input stored under another name than the 64 hex digits of its
/// digest (with `sha256:`, upper case, in the run folder), or with bytes changed on the way
/// (line ends, the byte order mark, a decoding).
#[test]
fn an_input_is_stored_under_its_digest_with_its_exact_bytes() {
    let scratch = scratch("input-exact");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let inputs = out.join(INPUTS);
    let mut expected = Vec::new();
    for input in [AWKWARD, b"".as_slice(), "시험 파일\n".as_bytes()] {
        let digest = digest(input);
        let path = inputs.join(digest.hex());
        assert_eq!(store.store_input(input, &digest), Ok(path.clone()));
        assert_eq!(bytes(&path), input);
        expected.push(digest.hex().to_owned());
    }
    expected.sort();
    assert_eq!(names(&inputs), expected);
    assert_eq!(names(store.folder()), ["run.jsonl"]);
    drop(store);
    remove(&scratch);
}

/// The slip it catches: storing an input that is already there by writing it again
/// (truncating and rewriting, or opening it for writing): the file is made read-only first,
/// so any write fails, and the second store must still succeed, in the same run and in the
/// next run of the same `out`.
#[test]
fn the_same_input_again_writes_nothing() {
    let scratch = scratch("input-again");
    let out = out_in(&scratch);
    let mut first = created(&out, RUN, Source::Simulated);
    let digest = digest(AWKWARD);
    let path = out.join(INPUTS).join(digest.hex());
    assert_eq!(first.store_input(AWKWARD, &digest), Ok(path.clone()));
    let mut permissions = match fs::metadata(&path) {
        Ok(metadata) => metadata.permissions(),
        Err(error) => panic!("{error}"),
    };
    permissions.set_readonly(true);
    if let Err(error) = fs::set_permissions(&path, permissions) {
        panic!("{error}");
    }
    assert_eq!(first.store_input(AWKWARD, &digest), Ok(path.clone()));
    let mut second = created(&out, "0000abce", Source::Simulated);
    assert_eq!(second.store_input(AWKWARD, &digest), Ok(path.clone()));
    assert_eq!(bytes(&path), AWKWARD);
    assert_eq!(names(&out.join(INPUTS)), [digest.hex()]);
    drop((first, second));
    remove(&scratch);
}

/// The slip it catches: a file under the input's name taken for the input without comparing
/// its bytes (a torn earlier write would pass for the whole input), or overwritten.
#[test]
fn other_bytes_under_the_name_are_exists_and_stay() {
    let scratch = scratch("input-other");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let digest = digest(AWKWARD);
    let path = out.join(INPUTS).join(digest.hex());
    let torn = &AWKWARD[..7];
    write(&path, torn);
    assert_eq!(
        store.store_input(AWKWARD, &digest),
        Err(StoreError::Exists { path: path.clone() })
    );
    assert_eq!(bytes(&path), torn);
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a store that trusts the digest it is given and files bytes under a
/// name that is not theirs, or writes something before it compares.
#[test]
fn bytes_without_the_given_digest_are_digest_mismatch_and_nothing_is_written() {
    let scratch = scratch("input-digest");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let given = digest(b"other bytes");
    assert_eq!(
        store.store_input(AWKWARD, &given),
        Err(StoreError::DigestMismatch {
            expected: given.clone(),
            actual: digest(AWKWARD),
        })
    );
    assert_eq!(names(&out.join(INPUTS)), Vec::<String>::new());
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a stored input that cannot be read taken as equal (or as other) bytes
/// instead of the read error with its path. The test locks the file so that reading it fails.
#[test]
fn a_stored_input_that_cannot_be_read_is_read_with_its_path() {
    let scratch = scratch("input-read");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let digest = digest(AWKWARD);
    let path = out.join(INPUTS).join(digest.hex());
    write(&path, AWKWARD);
    let locked = match File::open(&path) {
        Ok(file) => file,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = locked.lock() {
        panic!("locking {} failed: {error}", path.display());
    }
    match store.store_input(AWKWARD, &digest) {
        Err(StoreError::Read {
            path: reported,
            detail,
        }) => {
            assert_eq!(reported, path);
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }
    drop(locked);
    assert_eq!(store.store_input(AWKWARD, &digest), Ok(path.clone()));
    assert_eq!(bytes(&path), AWKWARD);
    drop(store);
    remove(&scratch);
}

/// The slip it catches: an input file that cannot be written reported as stored, or the
/// error without the input's path. The test removes the input folder under the open run, so
/// the file cannot be created.
#[test]
fn an_input_that_cannot_be_written_is_write_with_its_path() {
    let scratch = scratch("input-write");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let inputs = out.join(INPUTS);
    if let Err(error) = fs::remove_dir(&inputs) {
        panic!("{error}");
    }
    let digest = digest(AWKWARD);
    match store.store_input(AWKWARD, &digest) {
        Err(StoreError::Write { path, detail }) => {
            assert_eq!(path.parent(), Some(inputs.as_path()));
            let temporary = path.file_name().unwrap().to_str().unwrap();
            assert!(temporary.starts_with(".hbs-input-") && temporary.ends_with(".tmp"));
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert!(!inputs.exists());
    // The failure leaves nothing behind in the store: once the folder is back, storing works.
    folder(&inputs);
    assert_eq!(
        store.store_input(AWKWARD, &digest),
        Ok(inputs.join(digest.hex()))
    );
    drop(store);
    remove(&scratch);
}

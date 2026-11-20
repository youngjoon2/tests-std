//! `read_input` (`hbs_files.md` 4): exact bytes and their digest from a path with Hangul and
//! spaces (WU-4), the expected digest checked (HB-20), and a file that cannot be read. The
//! files are written into a scratch folder under `target\testkit\` by the test itself.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_bench::fixtures::{TEXT_DUT_BOARD_A, digest_dut_board_a};
use hbs_files::{InputError, InputFile, digest, read_input};
use hbs_schema::fixtures::digest as fake;
use hbs_testkit::scratch_dir;

/// A folder with Hangul and spaces in its name, inside a new scratch folder.
fn folder() -> (PathBuf, PathBuf) {
    let scratch = scratch_dir("files-input");
    let folder = scratch.join("입력 파일 폴더");
    if let Err(error) = fs::create_dir(&folder) {
        panic!("creating {} failed: {error}", folder.display());
    }
    (scratch, folder)
}

#[test]
fn the_exact_bytes_and_their_digest_are_read_from_a_hangul_path_with_spaces() {
    let (scratch, folder) = folder();
    let path = folder.join("보드 A.dut.toml");
    fs::write(&path, TEXT_DUT_BOARD_A).unwrap();
    let expected = InputFile {
        path: path.clone(),
        bytes: TEXT_DUT_BOARD_A.as_bytes().to_vec(),
        digest: digest_dut_board_a(),
    };
    assert_eq!(read_input(&path, None), Ok(expected.clone()));
    assert_eq!(read_input(&path, Some(&digest_dut_board_a())), Ok(expected));
    fs::remove_dir_all(scratch).unwrap();
}

/// A byte order mark, CRLF and bytes that are not UTF-8 come back as they are: nothing is
/// decoded or normalized.
#[test]
fn bytes_are_not_decoded_or_normalized() {
    let (scratch, folder) = folder();
    let path = folder.join("바이트 그대로.bin");
    let written: &[u8] = b"\xEF\xBB\xBFa = 1\r\nb = \xFF\r\n\x00";
    fs::write(&path, written).unwrap();
    let read = read_input(&path, None).unwrap();
    assert_eq!(read.bytes, written);
    assert_eq!(read.digest, digest(written));
    assert_ne!(read.digest, digest(b"a = 1\nb = \xFF\n\x00"));
    fs::remove_dir_all(scratch).unwrap();
}

/// Another expected digest: the read fails, names both digests and returns no bytes.
#[test]
fn another_expected_digest_is_a_mismatch() {
    let (scratch, folder) = folder();
    let path = folder.join("보드 A.dut.toml");
    fs::write(&path, TEXT_DUT_BOARD_A).unwrap();
    assert_eq!(
        read_input(&path, Some(&fake('a'))),
        Err(InputError::DigestMismatch {
            path: path.clone(),
            expected: fake('a'),
            actual: digest_dut_board_a(),
        })
    );
    // One byte more is another file.
    fs::write(&path, format!("{TEXT_DUT_BOARD_A}\n")).unwrap();
    match read_input(&path, Some(&digest_dut_board_a())) {
        Err(InputError::DigestMismatch {
            expected, actual, ..
        }) => {
            assert_eq!(expected, digest_dut_board_a());
            assert_ne!(actual, digest_dut_board_a());
        }
        other => panic!("not a mismatch: {other:?}"),
    }
    fs::remove_dir_all(scratch).unwrap();
}

/// A file that is not there and a folder: `Read` with the path as given and the system's
/// message.
#[test]
fn what_cannot_be_read_is_a_read_error_with_the_path_as_given() {
    let (scratch, folder) = folder();
    let missing = folder.join("없는 파일.dut.toml");
    for path in [missing.as_path(), folder.as_path()] {
        match read_input(path, Some(&digest_dut_board_a())) {
            Err(InputError::Read {
                path: reported,
                detail,
            }) => {
                assert_eq!(reported, path);
                assert!(!detail.is_empty());
            }
            other => panic!("{} was read: {other:?}", path.display()),
        }
    }
    fs::remove_dir_all(scratch).unwrap();
}

/// The path comes back as given, `.` segment included: no normalization.
#[test]
fn the_path_is_kept_as_given() {
    let (scratch, folder) = folder();
    fs::write(folder.join("보드 A.dut.toml"), TEXT_DUT_BOARD_A).unwrap();
    let given = folder.join(".").join("보드 A.dut.toml");
    let read = read_input(&given, None).unwrap();
    assert_eq!(read.path.as_os_str(), given.as_os_str());
    fs::remove_dir_all(scratch).unwrap();
}

/// The fixture files on disk, read with the digests their digest files list: every listed
/// value matches the bytes in the repository (`fixtures/s1/digests/*.txt`).
#[test]
fn the_files_listed_in_the_digest_files_read_with_their_listed_digests() {
    use hbs_bench::fixtures::TEXT_DIGESTS_DUTS;
    use hbs_catalog::fixtures::TEXT_DIGESTS_TYPES;
    use hbs_schema::Digest;
    use hbs_script::fixtures::TEXT_DIGESTS_TESTS;

    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let mut files = 0;
    for list in [TEXT_DIGESTS_TESTS, TEXT_DIGESTS_TYPES, TEXT_DIGESTS_DUTS] {
        let mut lines = list.lines();
        assert_eq!(lines.next(), Some("hbs-digests 1"));
        for line in lines {
            let (listed, path) = line.split_once("  ").unwrap();
            let listed = Digest::new(listed).unwrap();
            let mut on_disk = repository.clone();
            for segment in path.split('/') {
                on_disk.push(segment);
            }
            let read = read_input(&on_disk, Some(&listed)).unwrap();
            assert_eq!(read.digest, listed, "{path}");
            files += 1;
        }
    }
    assert_eq!(files, 8 + 1 + 4);
}

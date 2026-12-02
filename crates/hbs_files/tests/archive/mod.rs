//! The pack archive (ADR 0060, `hbs_files.md` 「팩 zip 설치」): the zips are made by hand
//! (`hbs_files::fixtures::zip`), one per rule, and each refusal leaves nothing in the staging
//! place.
#![cfg(test)]
use hbs_files::executable_pack::Files;
use hbs_files::executable_pack::INSTALL_MEMBERS_MAX;
use hbs_files::executable_pack::archive::{
    ARCHIVE_ENTRIES_MAX, ArchiveError, ENTRY_BYTES_MAX, Refusal, archive_digest, is_archive, stage,
};
use hbs_files::fixtures::zip::{ZipEntry, bomb, bomb_content, central, manifest, zip};
use hbs_schema::language::Language;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write(root: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = root.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

/// Nothing but what was there before: the place was never made, or it is empty.
fn untouched(place: &Path) -> bool {
    !place.exists() || fs::read_dir(place).unwrap().next().is_none()
}

fn listed(files: &[&str]) -> ZipEntry {
    ZipEntry::stored("pack.toml", &manifest(files))
}

/// `bytes` with the little-endian `value` written at `at`.
fn patched(bytes: &[u8], at: usize, value: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out[at..at + value.len()].copy_from_slice(value);
    out
}

/// Where the end record of `bytes` starts (no comment) and where its central directory starts.
fn ends(bytes: &[u8]) -> (usize, usize) {
    let end = bytes.len() - 22;
    let start = u32::from_le_bytes(bytes[end + 16..end + 20].try_into().unwrap());
    (end, start as usize)
}

/// A pack of three listed files in one archive (stored, DEFLATE of stored blocks, DEFLATE of the
/// fixed code, a folder entry), with its pack at the root and in one top folder, with sizes in
/// the local records and in data descriptors. Each stages exactly the listed files with their
/// bytes, reads as the same folder made by hand (the same pack digest), and discards to nothing.
/// Catches a wrong inflate, a dropped or renamed file, a prefix left on a name, the descriptor
/// read as data, and a staging folder left behind.
#[test]
fn a_checked_archive_stages_the_listed_files_and_reads_as_the_folder() {
    let root = hbs_testkit::scratch_dir("archive-good");
    let place = root.join("staging");
    let notes = b"listed notes\n".to_vec();
    let data: Vec<u8> = (0u8..=255).chain(b"tail".iter().copied()).collect();
    let run = bomb_content(100);
    let folder = root.join("by-hand");
    fs::create_dir_all(folder.join("sub")).unwrap();
    let pack_toml = manifest(&["notes.bin", "sub/data.bin", "run.bin"]);
    fs::write(folder.join("pack.toml"), &pack_toml).unwrap();
    fs::write(folder.join("notes.bin"), &notes).unwrap();
    fs::write(folder.join("sub/data.bin"), &data).unwrap();
    fs::write(folder.join("run.bin"), &run).unwrap();
    let by_hand = Files::for_install(&folder).unwrap().digest.clone();
    for (case, top, descriptor) in [
        ("root", "", false),
        ("top-folder", "example-1.0.0/", false),
        ("descriptor", "", true),
    ] {
        // Copies of length 258 at distance 1 that give exactly the declared size.
        let copies = ZipEntry {
            method: 8,
            data: bomb(100),
            ..ZipEntry::stored(&format!("{top}run.bin"), &run)
        };
        let mut entries = vec![
            ZipEntry::stored(&format!("{top}pack.toml"), &pack_toml),
            ZipEntry::deflated(&format!("{top}notes.bin"), &notes),
            ZipEntry::folder(&format!("{top}sub/")),
            ZipEntry::fixed(&format!("{top}sub/data.bin"), &data),
            copies,
        ];
        if !top.is_empty() {
            entries.insert(0, ZipEntry::folder(top));
        }
        for e in &mut entries {
            e.descriptor = descriptor;
        }
        let bytes = zip(&entries);
        let path = write(&root, &format!("{case}.zip"), &bytes);
        let staged = stage(&path, &hbs_files::digest(&bytes), &place).unwrap();
        assert!(staged.folder().starts_with(&place), "{case}");
        assert_eq!(fs::read(staged.folder().join("notes.bin")).unwrap(), notes);
        assert_eq!(
            fs::read(staged.folder().join("sub/data.bin")).unwrap(),
            data
        );
        assert_eq!(fs::read(staged.folder().join("run.bin")).unwrap(), run);
        let names: Vec<_> = fs::read_dir(staged.folder())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(
            names,
            ["notes.bin", "pack.toml", "run.bin", "sub"],
            "{case}"
        );
        let read = Files::for_install(staged.folder()).unwrap();
        assert_eq!(read.digest, by_hand, "{case}");
        drop(read);
        staged.discard().unwrap();
        assert!(untouched(&place), "{case}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// The cases of the acceptance criterion 2 (brief PKX), each one archive whose digest is the
/// stated one: path escapes, size bombs, files the manifest does not list, encryption, other
/// methods, and the zip's own rules. Each is refused with its own reason and the staging place
/// stays as it was. Catches a check that is skipped or comes after a write.
#[test]
fn each_refused_archive_names_its_reason_and_writes_nothing() {
    let root = hbs_testkit::scratch_dir("archive-refused");
    let place = root.join("staging");
    let notes = b"listed notes\n";
    let good = || vec![listed(&["notes.bin"]), ZipEntry::stored("notes.bin", notes)];
    let with = |change: &dyn Fn(&mut ZipEntry)| {
        let mut entries = good();
        change(&mut entries[1]);
        zip(&entries)
    };
    let name = |text: &'static str| move |e: &mut ZipEntry| e.name = text.as_bytes().to_vec();
    let named = |text: &str| text.to_owned();
    // Records that are not where the central directory says (two names on one record, a gap
    // before the central directory, bytes before the first record), and a local name that
    // differs from its central one. The local records of `good()` are the manifest's (30 bytes,
    // its name, its data) and then the notes' (30 bytes, its name, its data).
    let first_record = 30 + b"pack.toml".len() + good()[0].data.len();
    let records = first_record + 30 + b"notes.bin".len() + notes.len();
    let overlap = {
        let mut out = zip(&good())[..first_record].to_vec();
        central(&mut out, &good(), &[0, 0]);
        out
    };
    let gap = {
        let mut out = zip(&good())[..records].to_vec();
        out.extend_from_slice(b"EXAMPLE");
        central(&mut out, &good(), &[0, first_record as u32]);
        out
    };
    let prepended = {
        let mut out = b"EXAMPLE".to_vec();
        out.extend_from_slice(&zip(&good())[..records]);
        central(&mut out, &good(), &[7, 7 + first_record as u32]);
        out
    };
    let renamed_local = {
        let mut out = zip(&good());
        out[first_record + 30] = b'N';
        out
    };
    let mut over = vec![listed(&["a.bin", "b.bin", "c.bin", "d.bin", "e.bin"])];
    for n in ["a.bin", "b.bin", "c.bin", "d.bin", "e.bin"] {
        let mut e = ZipEntry::deflated(n, b"x");
        e.size = 60 * 1024 * 1024;
        over.push(e);
    }
    // F4 of the PKX review: the records around the central directory, each field a local record
    // and a descriptor must agree on, and the counts.
    let good_bytes = zip(&good());
    let (end, start) = ends(&good_bytes);
    let second = start + 46 + b"pack.toml".len();
    let ambiguous = {
        let mut out = patched(&good_bytes, end + 20, &22u16.to_le_bytes());
        out.extend_from_slice(&good_bytes[end..]);
        out
    };
    let located = {
        let mut out = good_bytes[..end].to_vec();
        out.extend_from_slice(&0x0706_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0; 16]);
        out.extend_from_slice(&good_bytes[end..]);
        out
    };
    let counted = {
        let n = (ARCHIVE_ENTRIES_MAX + 1) as u16;
        patched(
            &patched(&good_bytes, end + 8, &n.to_le_bytes()),
            end + 10,
            &n.to_le_bytes(),
        )
    };
    let many: Vec<ZipEntry> = (0..=INSTALL_MEMBERS_MAX)
        .map(|i| ZipEntry::stored(&format!("f{i}.bin"), b""))
        .collect();
    let described = {
        let mut entries = good();
        entries[1].descriptor = true;
        zip(&entries)
    };
    let descriptor = first_record + 30 + b"notes.bin".len() + notes.len();
    let zip64_extra = vec![1u8, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let mismatch = || Refusal::HeaderMismatch {
        name: named("notes.bin"),
    };
    let cases: Vec<(&str, Vec<u8>, Refusal)> = vec![
        ("two ends", ambiguous, Refusal::AmbiguousEnd),
        (
            "end on another disk",
            patched(&good_bytes, end + 4, &1u16.to_le_bytes()),
            Refusal::MultiDisk,
        ),
        (
            "directory on another disk",
            patched(&good_bytes, end + 6, &1u16.to_le_bytes()),
            Refusal::MultiDisk,
        ),
        (
            "entries on other disks",
            patched(&good_bytes, end + 8, &1u16.to_le_bytes()),
            Refusal::MultiDisk,
        ),
        (
            "entry on another disk",
            patched(&good_bytes, second + 34, &1u16.to_le_bytes()),
            Refusal::MultiDisk,
        ),
        (
            "over the entry count",
            counted,
            Refusal::TooManyEntries {
                count: ARCHIVE_ENTRIES_MAX + 1,
                limit: ARCHIVE_ENTRIES_MAX,
            },
        ),
        (
            "over the file count",
            zip(&many),
            Refusal::TooManyEntries {
                count: INSTALL_MEMBERS_MAX + 1,
                limit: INSTALL_MEMBERS_MAX,
            },
        ),
        ("zip64 locator", located, Refusal::Zip64),
        (
            "zip64 central extra",
            with(&|e| e.extra = zip64_extra.clone()),
            Refusal::Zip64,
        ),
        (
            "zip64 local extra",
            with(&|e| e.local_extra = zip64_extra.clone()),
            Refusal::Zip64,
        ),
        (
            "extra field past its end",
            with(&|e| e.extra = vec![0x99, 0x99, 10, 0, 1, 2]),
            Refusal::Layout {
                at: (second + 46 + b"notes.bin".len() + 14) as u64,
            },
        ),
        (
            "local flags",
            patched(&good_bytes, first_record + 6, &0x0002u16.to_le_bytes()),
            mismatch(),
        ),
        (
            "local method",
            patched(&good_bytes, first_record + 8, &8u16.to_le_bytes()),
            mismatch(),
        ),
        (
            "local crc",
            patched(&good_bytes, first_record + 14, &0u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "local compressed size",
            patched(&good_bytes, first_record + 18, &1u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "local size",
            patched(&good_bytes, first_record + 22, &1u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "described local crc",
            patched(&described, first_record + 14, &1u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "descriptor crc",
            patched(&described, descriptor + 4, &0u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "descriptor compressed size",
            patched(&described, descriptor + 8, &1u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "descriptor size",
            patched(&described, descriptor + 12, &1u32.to_le_bytes()),
            mismatch(),
        ),
        (
            "bytes after the stream",
            with(&|e| {
                let mut deflated = ZipEntry::deflated("notes.bin", notes);
                deflated.data.extend_from_slice(b"EXAMPLE");
                *e = deflated;
            }),
            Refusal::Corrupt {
                name: named("notes.bin"),
            },
        ),
        (
            "link mode of another system",
            with(&|e| e.external = (0o120_777 << 16) | 0x20),
            Refusal::Link {
                name: named("notes.bin"),
            },
        ),
        (
            "parent",
            with(&name("../notes.bin")),
            Refusal::Path {
                name: named("../notes.bin"),
            },
        ),
        (
            "inner parent",
            with(&name("sub/../../notes.bin")),
            Refusal::Path {
                name: named("sub/../../notes.bin"),
            },
        ),
        (
            "absolute",
            with(&name("/notes.bin")),
            Refusal::Path {
                name: named("/notes.bin"),
            },
        ),
        (
            "drive",
            with(&name("C:/notes.bin")),
            Refusal::Path {
                name: named("C:/notes.bin"),
            },
        ),
        (
            "backslash parent",
            with(&name("sub\\..\\..\\notes.bin")),
            Refusal::Path {
                name: named("sub\\..\\..\\notes.bin"),
            },
        ),
        (
            "backslash root",
            with(&name("\\notes.bin")),
            Refusal::Path {
                name: named("\\notes.bin"),
            },
        ),
        (
            "backslash drive",
            with(&name("C:\\notes.bin")),
            Refusal::Path {
                name: named("C:\\notes.bin"),
            },
        ),
        (
            "device name",
            with(&name("NUL.bin")),
            Refusal::Path {
                name: named("NUL.bin"),
            },
        ),
        (
            "unlisted file",
            zip(&[
                listed(&["notes.bin"]),
                ZipEntry::stored("notes.bin", notes),
                ZipEntry::stored("extra.bin", b"x"),
            ]),
            Refusal::Unlisted {
                name: named("extra.bin"),
            },
        ),
        (
            "unlisted folder",
            zip(&[
                listed(&["notes.bin"]),
                ZipEntry::stored("notes.bin", notes),
                ZipEntry::folder("empty/"),
            ]),
            Refusal::Unlisted {
                name: named("empty/"),
            },
        ),
        (
            "missing listed file",
            zip(&[
                listed(&["notes.bin", "other.bin"]),
                ZipEntry::stored("notes.bin", notes),
            ]),
            Refusal::Missing {
                name: named("other.bin"),
            },
        ),
        (
            "encrypted",
            with(&|e| e.flags = 0x0001),
            Refusal::Encrypted {
                name: named("notes.bin"),
            },
        ),
        (
            "strong encryption",
            with(&|e| e.flags = 0x0040),
            Refusal::Encrypted {
                name: named("notes.bin"),
            },
        ),
        (
            "aes",
            with(&|e| {
                e.flags = 0x0001;
                e.method = 99
            }),
            Refusal::Encrypted {
                name: named("notes.bin"),
            },
        ),
        (
            "bzip2",
            with(&|e| e.method = 12),
            Refusal::Method {
                name: named("notes.bin"),
                method: 12,
            },
        ),
        (
            "lzma",
            with(&|e| e.method = 14),
            Refusal::Method {
                name: named("notes.bin"),
                method: 14,
            },
        ),
        (
            "other flags",
            with(&|e| e.flags = 0x0020),
            Refusal::Flags {
                name: named("notes.bin"),
                flags: 0x0020,
            },
        ),
        (
            "stored over its size",
            with(&|e| e.size = 4),
            Refusal::Larger {
                name: named("notes.bin"),
                declared: 4,
            },
        ),
        (
            "stored under its size",
            with(&|e| e.size = 40),
            Refusal::Smaller {
                name: named("notes.bin"),
                declared: 40,
                actual: notes.len() as u64,
            },
        ),
        (
            "bomb",
            with(&|e| {
                e.method = 8;
                e.data = bomb(4000);
                e.size = 100
            }),
            Refusal::Larger {
                name: named("notes.bin"),
                declared: 100,
            },
        ),
        (
            "short stream",
            with(&|e| {
                e.method = 8;
                e.data = bomb(2);
                e.size = 1000;
                e.crc = 0
            }),
            Refusal::Smaller {
                name: named("notes.bin"),
                declared: 1000,
                actual: 517,
            },
        ),
        (
            "corrupt stream",
            with(&|e| {
                e.method = 8;
                e.data = vec![0x07];
                e.size = 1
            }),
            Refusal::Corrupt {
                name: named("notes.bin"),
            },
        ),
        (
            "over the entry limit",
            with(&|e| {
                e.method = 8;
                e.data = bomb(2);
                e.size = (ENTRY_BYTES_MAX + 1) as u32
            }),
            Refusal::EntryTooLarge {
                name: named("notes.bin"),
                size: ENTRY_BYTES_MAX + 1,
                limit: ENTRY_BYTES_MAX,
            },
        ),
        (
            "over the install limit",
            zip(&over),
            Refusal::TotalTooLarge {
                size: 5 * 60 * 1024 * 1024 + over[0].data.len() as u64,
                limit: hbs_files::executable_pack::INSTALL_BYTES_MAX,
            },
        ),
        (
            "crc",
            with(&|e| e.crc ^= 1),
            Refusal::Crc {
                name: named("notes.bin"),
            },
        ),
        (
            "unix link",
            with(&|e| {
                e.made_by = 0x031E;
                e.external = 0o120_777 << 16
            }),
            Refusal::Link {
                name: named("notes.bin"),
            },
        ),
        (
            "reparse point",
            with(&|e| e.external = 0x400),
            Refusal::Link {
                name: named("notes.bin"),
            },
        ),
        (
            "unix fifo",
            with(&|e| {
                e.made_by = 0x031E;
                e.external = 0o010_644 << 16
            }),
            Refusal::Special {
                name: named("notes.bin"),
            },
        ),
        (
            "folder with data",
            zip(&[
                listed(&["sub/notes.bin"]),
                {
                    let mut f = ZipEntry::folder("sub/");
                    f.data = b"x".to_vec();
                    f.size = 1;
                    f
                },
                ZipEntry::stored("sub/notes.bin", notes),
            ]),
            Refusal::Folder {
                name: named("sub/"),
            },
        ),
        (
            "duplicate",
            zip(&[
                listed(&["notes.bin"]),
                ZipEntry::stored("notes.bin", notes),
                ZipEntry::stored("NOTES.bin", notes),
            ]),
            Refusal::Duplicate {
                name: named("NOTES.bin"),
            },
        ),
        (
            "two folder spellings",
            zip(&[
                listed(&["Sub/a.bin", "sub/b.bin"]),
                ZipEntry::stored("Sub/a.bin", notes),
                ZipEntry::stored("sub/b.bin", notes),
            ]),
            Refusal::Duplicate {
                name: named("sub/b.bin"),
            },
        ),
        (
            "file and folder",
            zip(&[
                listed(&["notes.bin"]),
                ZipEntry::stored("notes.bin", notes),
                ZipEntry::stored("notes.bin/x", notes),
            ]),
            Refusal::FileFolder {
                name: named("notes.bin/x"),
            },
        ),
        (
            "name not marked utf-8",
            with(&|e| e.name = "n\u{f6}tes.bin".as_bytes().to_vec()),
            Refusal::NameEncoding {
                raw: "n\u{f6}tes.bin".as_bytes().to_vec(),
            },
        ),
        (
            "name marked and not utf-8",
            with(&|e| {
                e.name = b"n\xf6tes.bin".to_vec();
                e.flags = 0x0800
            }),
            Refusal::NameEncoding {
                raw: b"n\xf6tes.bin".to_vec(),
            },
        ),
        ("zip64 size", with(&|e| e.size = u32::MAX), Refusal::Zip64),
        (
            "two names on one record",
            overlap,
            Refusal::Layout { at: 0 },
        ),
        (
            "bytes before the central directory",
            gap,
            Refusal::Layout { at: records as u64 },
        ),
        (
            "bytes before the first record",
            prepended,
            Refusal::Layout { at: 7 },
        ),
        (
            "local name differs",
            renamed_local,
            Refusal::HeaderMismatch {
                name: named("notes.bin"),
            },
        ),
        (
            "no manifest",
            zip(&[ZipEntry::stored("notes.bin", notes)]),
            Refusal::NoManifest,
        ),
        (
            "two top folders",
            zip(&[
                ZipEntry::stored("a/pack.toml", &manifest(&["notes.bin"])),
                ZipEntry::stored("b/notes.bin", notes),
            ]),
            Refusal::NoManifest,
        ),
        ("not a zip", b"PK".to_vec(), Refusal::NotZip),
    ];
    for (case, bytes, expected) in cases {
        let path = write(&root, "case.zip", &bytes);
        let error = stage(&path, &hbs_files::digest(&bytes), &place).unwrap_err();
        assert_eq!(error, ArchiveError::Refused(expected), "{case}");
        assert!(untouched(&place), "{case}");
        fs::remove_file(path).unwrap();
    }
    // A manifest that does not decode is the manifest's own finding.
    let bytes = zip(&[ZipEntry::stored("pack.toml", b"id = \n")]);
    let path = write(&root, "case.zip", &bytes);
    let error = stage(&path, &hbs_files::digest(&bytes), &place).unwrap_err();
    assert!(
        matches!(error, ArchiveError::Refused(Refusal::Manifest { .. })),
        "{error:?}"
    );
    assert!(untouched(&place));
    fs::remove_dir_all(root).unwrap();
}

/// The stated digest comes before the zip is read: a mismatch names both values, even for an
/// archive the reader would refuse, and makes not even the staging place. Catches the digest
/// checked after the parse or after a write, and a mismatch that loses either value.
#[test]
fn the_stated_digest_is_checked_first_and_names_both_values() {
    let root = hbs_testkit::scratch_dir("archive-digest");
    let place = root.join("staging");
    let good = zip(&[
        listed(&["notes.bin"]),
        ZipEntry::stored("notes.bin", b"listed notes\n"),
    ]);
    let mut encrypted = vec![listed(&["notes.bin"]), ZipEntry::stored("notes.bin", b"x")];
    encrypted[1].flags = 1;
    let encrypted = zip(&encrypted);
    let stated = hbs_files::digest(b"EXAMPLE");
    for bytes in [good, encrypted] {
        let path = write(&root, "pack.zip", &bytes);
        assert_eq!(archive_digest(&path).unwrap(), hbs_files::digest(&bytes));
        assert_eq!(
            stage(&path, &stated, &place).unwrap_err(),
            ArchiveError::DigestMismatch {
                expected: stated.clone(),
                actual: hbs_files::digest(&bytes),
            }
        );
        assert!(!place.exists());
    }
    fs::remove_dir_all(root).unwrap();
}

/// The words of a refusal in both languages, written by hand (`ux.md` 3: `다이제스트 불일치`).
/// Catches the words in one language whatever the language asked for, and a value left out.
#[test]
fn the_refusals_are_said_in_each_language() {
    let expected = hbs_files::digest(b"EXAMPLE");
    let actual = hbs_files::digest(b"OTHER");
    let mismatch = ArchiveError::DigestMismatch {
        expected: expected.clone(),
        actual: actual.clone(),
    };
    assert_eq!(
        mismatch.message_in(Language::English),
        format!(
            "Digest mismatch: expected {}, actual {}",
            expected.as_str(),
            actual.as_str()
        )
    );
    assert_eq!(
        mismatch.message_in(Language::Korean),
        format!(
            "다이제스트 불일치: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        )
    );
    let unlisted = ArchiveError::Refused(Refusal::Unlisted {
        name: "extra.bin".into(),
    });
    assert_eq!(
        unlisted.message_in(Language::English),
        "pack archive refused: not listed by the manifest: extra.bin"
    );
    assert_eq!(
        unlisted.message_in(Language::Korean),
        "팩 아카이브 거부: 매니페스트가 나열하지 않음: extra.bin"
    );
}

/// An archive is a `.zip` that is not a folder; the folder install refuses one with words that
/// send it to the archive's path; a file another handle is writing is not read. Catches a folder
/// named `.zip` taken for an archive, and an archive read while it changes.
#[test]
fn an_archive_is_a_zip_file_read_only_while_no_one_writes_it() {
    let root = hbs_testkit::scratch_dir("archive-kind");
    let folder = root.join("folder.zip");
    fs::create_dir(&folder).unwrap();
    assert!(!is_archive(&folder));
    let bytes = zip(&[
        listed(&["notes.bin"]),
        ZipEntry::stored("notes.bin", b"listed notes\n"),
    ]);
    let file = write(&root, "PACK.ZIP", &bytes);
    assert!(is_archive(&file));
    assert_eq!(
        Files::for_install(&file).unwrap_err(),
        "a zip archive is not a pack folder · an archive installs with its expected digest"
    );
    let writer = fs::OpenOptions::new().append(true).open(&file).unwrap();
    let error = stage(&file, &hbs_files::digest(&bytes), &root.join("staging")).unwrap_err();
    assert!(matches!(error, ArchiveError::Read { .. }), "{error:?}");
    drop(writer);
    assert!(
        stage(&file, &hbs_files::digest(&bytes), &root.join("staging"))
            .unwrap()
            .discard()
            .is_ok()
    );
    fs::remove_dir_all(root).unwrap();
}

/// An archive of Windows PowerShell 5.1's `Compress-Archive`, kept as it wrote it
/// (`fixtures/s10/pack_archive/compress-archive.zip`, made from the folder `example-1.0.0` beside
/// it; its SHA-256 by `Get-FileHash`): its names have `\` between their parts, its pack is in one
/// top folder, and its entries are DEFLATE of the tool's own (dynamic Huffman) blocks. It stages
/// as the folder it was made from (the same pack digest). Catches the separator of that tool
/// refused or read into one name, and an inflate of the stored and fixed blocks only.
#[test]
fn an_archive_of_compress_archive_stages_as_the_folder_it_was_made_from() {
    const ZIP: &[u8] = include_bytes!("../../../../fixtures/s10/pack_archive/compress-archive.zip");
    let root = hbs_testkit::scratch_dir("archive-compress");
    let path = write(&root, "compress-archive.zip", ZIP);
    let stated = hbs_schema::Digest::new(
        "sha256:0e9845fbbae643f2d73f3cf2695e60d9753fe31bafc53a9e1cc09c133cb38cc7",
    )
    .unwrap();
    let staged = stage(&path, &stated, &root.join("staging")).unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .join("fixtures/s10/pack_archive/example-1.0.0");
    for file in ["pack.toml", "notes.txt", "sub/data.txt"] {
        assert_eq!(
            fs::read(staged.folder().join(file)).unwrap(),
            fs::read(folder.join(file)).unwrap(),
            "{file}"
        );
    }
    let read = Files::for_install(staged.folder()).unwrap().digest.clone();
    assert_eq!(read, Files::for_install(&folder).unwrap().digest);
    staged.discard().unwrap();
    assert!(untouched(&root.join("staging")));
    fs::remove_dir_all(root).unwrap();
}

/// A data descriptor without its signature (APPNOTE 4.3.9.3) is read as one with it. Catches the
/// unsigned form refused, or its twelve bytes read as the next record.
#[test]
fn a_descriptor_without_its_signature_is_read_too() {
    let root = hbs_testkit::scratch_dir("archive-descriptor");
    let place = root.join("staging");
    let notes = b"listed notes\n";
    let mut entries = vec![listed(&["notes.bin"]), ZipEntry::stored("notes.bin", notes)];
    entries[1].descriptor = true;
    let first_record = 30 + b"pack.toml".len() + entries[0].data.len();
    let signed = zip(&entries);
    let at = first_record + 30 + b"notes.bin".len() + notes.len();
    let mut bytes = signed[..at].to_vec();
    bytes.extend_from_slice(&signed[at + 4..at + 16]);
    central(&mut bytes, &entries, &[0, first_record as u32]);
    let path = write(&root, "unsigned.zip", &bytes);
    let staged = stage(&path, &hbs_files::digest(&bytes), &place).unwrap();
    assert_eq!(fs::read(staged.folder().join("notes.bin")).unwrap(), notes);
    staged.discard().unwrap();
    assert!(untouched(&place));
    fs::remove_dir_all(root).unwrap();
}

/// F1 of the PKX review: from the stage to the discard, a staged file cannot be written, deleted
/// or renamed by another handle, nor a staged folder renamed, while the folder install still
/// reads them; a staged value dropped without its discard removes what it made. Catches a
/// handle not kept (the window between the stage and the folder install's pin), a handle that
/// keeps readers out, and a drop that leaves the staging folder.
#[test]
fn the_staged_files_are_held_until_the_discard_and_a_drop_removes_them() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = hbs_testkit::scratch_dir("archive-held");
    let place = root.join("staging");
    let notes = b"listed notes\n";
    let bytes = zip(&[
        listed(&["sub/notes.bin"]),
        ZipEntry::folder("sub/"),
        ZipEntry::stored("sub/notes.bin", notes),
    ]);
    let path = write(&root, "pack.zip", &bytes);
    let staged = stage(&path, &hbs_files::digest(&bytes), &place).unwrap();
    let file = staged.folder().join("sub/notes.bin");
    let busy = |result: std::io::Result<()>| result.unwrap_err().raw_os_error() == Some(32);
    assert!(busy(
        fs::OpenOptions::new().write(true).open(&file).map(drop)
    ));
    assert!(busy(
        fs::OpenOptions::new()
            .access_mode(0x0001_0000)
            .share_mode(7)
            .open(&file)
            .map(drop)
    ));
    assert!(fs::remove_file(&file).is_err());
    assert!(fs::rename(&file, staged.folder().join("other.bin")).is_err());
    assert!(fs::rename(staged.folder().join("sub"), staged.folder().join("moved")).is_err());
    assert!(fs::rename(staged.folder(), root.join("moved")).is_err());
    assert_eq!(fs::read(&file).unwrap(), notes);
    let read = Files::for_install(staged.folder()).unwrap();
    assert_eq!(read.member("sub/notes.bin").unwrap().bytes, notes);
    drop(read);
    drop(staged);
    assert!(untouched(&place));
    fs::remove_dir_all(root).unwrap();
}

/// F4 of the PKX review: a write that fails after the stage made something removes what it made
/// and names the path. Here the second file's name is 300 characters: the reader's name rule
/// does not count characters, and NTFS makes no name longer than 255, so `pack.toml` is written
/// and the next file cannot be. Catches a failed write that leaves the staging folder or its
/// first file behind.
#[test]
fn a_write_that_fails_removes_what_the_stage_made() {
    let root = hbs_testkit::scratch_dir("archive-write-fails");
    let place = root.join("staging");
    let long = format!("{}.bin", "a".repeat(296));
    let bytes = zip(&[listed(&[&long]), ZipEntry::stored(&long, b"x")]);
    let path = write(&root, "pack.zip", &bytes);
    let error = stage(&path, &hbs_files::digest(&bytes), &place).unwrap_err();
    assert!(
        matches!(
            &error,
            ArchiveError::Staging { path, cleanup: None, .. } if path.ends_with(&long)
        ),
        "{error:?}"
    );
    assert!(untouched(&place));
    fs::remove_dir_all(root).unwrap();
}
/// F3 of the PKX review: staging folders that ended processes left behind are removed before a
/// new one is made, a staging in use is left as it is and does not stop the install, and nothing
/// else in the place is touched (another name, a file of that name). Catches a leftover that is
/// kept forever, one in use that is emptied, and a sweep that reaches past its own names.
#[test]
fn leftover_staging_folders_are_removed_and_one_in_use_is_left() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = hbs_testkit::scratch_dir("archive-sweep");
    let place = root.join("staging");
    let dead = place.join(".hbs-archive-1-1");
    fs::create_dir_all(dead.join("sub")).unwrap();
    fs::write(dead.join("a.bin"), b"x").unwrap();
    fs::write(dead.join("sub/b.bin"), b"x").unwrap();
    let in_use = place.join(".hbs-archive-2-7");
    fs::create_dir_all(&in_use).unwrap();
    fs::write(in_use.join("held.bin"), b"x").unwrap();
    let holder = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(in_use.join("held.bin"))
        .unwrap();
    let other = place.join(".hbs-install-3-1");
    fs::create_dir_all(&other).unwrap();
    fs::write(place.join(".hbs-archive-file"), b"x").unwrap();
    let bytes = zip(&[
        listed(&["notes.bin"]),
        ZipEntry::stored("notes.bin", b"listed notes\n"),
    ]);
    let path = write(&root, "pack.zip", &bytes);
    let staged = stage(&path, &hbs_files::digest(&bytes), &place).unwrap();
    assert!(!dead.exists());
    assert_eq!(fs::read(in_use.join("held.bin")).unwrap(), b"x");
    assert!(other.is_dir());
    assert!(place.join(".hbs-archive-file").is_file());
    staged.discard().unwrap();
    drop(holder);
    stage(&path, &hbs_files::digest(&bytes), &place)
        .unwrap()
        .discard()
        .unwrap();
    assert!(!in_use.exists());
    let mut left: Vec<String> = fs::read_dir(&place)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(left, [".hbs-archive-file", ".hbs-install-3-1"]);
    fs::remove_dir_all(root).unwrap();
}

/// F2 of the PKX review: the words of a refusal say a name with control characters in their
/// escaped form and cut a long one with its length, both languages. Catches the escape byte
/// written as it is and words that grow with the name.
#[test]
fn a_refusal_says_a_long_name_with_escapes_and_within_its_limit() {
    let name = [b"\x1b[2J".as_slice(), &[b'a'; 60_000]].concat();
    let refused = ArchiveError::Refused(Refusal::Path {
        name: String::from_utf8(name).unwrap(),
    });
    for lang in [Language::English, Language::Korean] {
        let words = refused.message_in(lang);
        assert!(words.len() < 2 * 1024, "{}", words.len());
        assert!(!words.contains('\u{1b}'));
        assert!(words.contains("⟨U+001B⟩[2Jaaa"));
        assert!(words.contains("60004"));
    }
}

/// F5 of the PKX review: no workspace manifest but `hbs_files`'s declares a decompression crate of
/// the lock, by its name or by another (`package = "..."`, or a key of the workspace's table that
/// stands for one). The api rule `inflate-in-files` sees the paths of the code, so a dependency
/// renamed in a manifest is named in code by a name it does not know; this reads the manifests.
/// Catches a second way to inflate opened by a manifest alone.
#[test]
fn no_other_manifest_declares_a_decompression_crate() {
    const DECODERS: [&str; 9] = [
        "miniz_oxide",
        "miniz-oxide",
        "flate2",
        "zune-inflate",
        "zune_inflate",
        "fdeflate",
        "zlib-rs",
        "zlib_rs",
        "libz-sys",
    ];
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let names = |line: &str| DECODERS.iter().any(|d| line.contains(&format!("\"{d}\"")));
    let key = |line: &str| {
        line.split(['=', '.'])
            .next()
            .unwrap_or("")
            .trim()
            .to_owned()
    };
    let lines = |path: &Path| -> Vec<String> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| l.split('#').next().unwrap_or("").trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    };
    // The workspace table's keys that stand for a decoder: its own name, or another with
    // `package` naming one.
    let mut keys: Vec<String> = DECODERS.iter().map(|d| (*d).to_owned()).collect();
    for line in lines(&repository.join("Cargo.toml")) {
        if names(&line) {
            keys.push(key(&line));
        }
    }
    let mut checked = 0;
    for entry in fs::read_dir(repository.join("crates")).unwrap() {
        let folder = entry.unwrap().path();
        let manifest = folder.join("Cargo.toml");
        if folder.ends_with("hbs_files") || !manifest.is_file() {
            continue;
        }
        for line in lines(&manifest) {
            assert!(
                !names(&line) && !keys.contains(&key(&line)),
                "{}: {line}",
                manifest.display()
            );
        }
        checked += 1;
    }
    assert!(checked > 40, "{checked}");
}

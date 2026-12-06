//! Package UXR-L1 (`ux.md` 13.1): the refusals this crate words itself are English/Korean pairs,
//! driven through their real failure paths. Each Korean text has no English prose before its
//! raw marker ([`english_prose`]), and the English is the words of before where a caller or a
//! record reads them.

use std::path::Path;

use hbs_files::debugger_layout::{Layout, settings_paired};
use hbs_files::executable_pack::archive::{ArchiveError, Refusal, stage};
use hbs_files::{ImageError, elf_object, image_segments, parse_toml};
use hbs_schema::TreeKind;
use hbs_schema::language::Language::{English, Korean};

use crate::support::english_prose;

fn clean(korean: &str, values: &[&str]) {
    assert_eq!(english_prose(korean, values), None, "{korean}");
}

/// Broken ELF and Intel HEX images, through `image_segments` and `elf_object`: the detail of
/// each refusal in English is the `detail` the value holds, and in Korean other words with no
/// English prose. Catches a Korean detail reverted to the English sentence, and a detail left
/// out of the pairs (its Korean would be its English).
#[test]
fn image_refusals_say_their_detail_in_each_language() {
    let cases: [(Result<(), ImageError>, &str); 7] = [
        (
            image_segments(b"\x7FELF\x03", None, None).map(drop),
            "the class is neither 32 nor 64 bits",
        ),
        (
            image_segments(b"\x7FELF", None, None).map(drop),
            "the ELF header is short",
        ),
        (
            image_segments(b":ZZ", None, None).map(drop),
            "not a hexadecimal digit",
        ),
        // 00 + 00 + 00 + 01 + FE is FF, not 0.
        (
            image_segments(b":00000001FE\n", None, None).map(drop),
            "the checksum does not match",
        ),
        // A data record with no data, then the end of the bytes.
        (
            image_segments(b":0000000000\n", None, None).map(drop),
            "the end-of-file record (type 01) is missing",
        ),
        // Type 0A, checksum F6.
        (
            image_segments(b":0000000AF6\n", None, None).map(drop),
            "a record type other than 00 to 05 is not read",
        ),
        (
            elf_object(b"\x7FELF\x03", "state").map(drop),
            "unsupported ELF class",
        ),
    ];
    for (answer, english) in cases {
        let error = answer.unwrap_err();
        let ImageError::Malformed { detail, .. } = &error else {
            panic!("not malformed: {error:?}");
        };
        assert_eq!(detail, english);
        assert_eq!(error.detail_in(English), Some(english));
        let korean = error.detail_in(Korean).unwrap();
        assert_ne!(korean, english);
        clean(korean, &[]);
    }
    assert_eq!(ImageError::Empty.detail_in(Korean), None);
}

/// Broken target layouts and debugger settings: the `String` answer is the pair's English, the
/// English of a syntax error keeps its form of before, and the Korean has no English prose.
/// Catches a Korean text reverted to the English one, and the two answers drifting apart.
#[test]
fn target_layout_refusals_are_said_in_each_language() {
    for (bytes, english) in [
        (
            b"version = 2\n".as_slice(),
            "unsupported target layout version",
        ),
        (
            b"version = 1\nextra = 1\n".as_slice(),
            "unknown layout declaration extra",
        ),
        (
            b"version = 1\n[breakpoint]\nkind = \"other\"\nsize = 1\n".as_slice(),
            "unknown breakpoint kind",
        ),
        (
            b"version = 1\n[register.pc]\nnumber = 1\nbytes = 4\nwritable = false\n".as_slice(),
            "layout bool pc missing",
        ),
    ] {
        let refused = Layout::read_paired(bytes).unwrap_err();
        assert_eq!(refused.english, english);
        assert_eq!(Layout::read(bytes).unwrap_err(), english);
        assert_ne!(refused.korean, refused.english);
        clean(&refused.korean, &[]);
    }
    let syntax = Layout::read_paired(b"version = [").unwrap_err();
    assert!(
        syntax.english.starts_with("target layout syntax: Syntax {"),
        "{}",
        syntax.english
    );
    assert!(
        syntax
            .korean
            .starts_with("타깃 배치 문법 오류: TOML 문법 오류"),
        "{}",
        syntax.korean
    );
    assert!(
        syntax.korean.contains(" · 해석기 원문: "),
        "{}",
        syntax.korean
    );
    clean(&syntax.korean, &[]);
    let undeclared =
        settings_paired(&[("speed".to_owned(), TreeKind::Bool(true))], &[]).unwrap_err();
    assert_eq!(undeclared.english, "undeclared debugger setting");
    clean(&undeclared.korean, &[]);
}

/// A TOML syntax error names the parser's words with the one raw marker in each language.
/// Catches the old marker forms (`parser message`, `파서 원문`).
#[test]
fn a_toml_syntax_error_has_the_parser_raw_marker() {
    let error = parse_toml(b"a = ").unwrap_err();
    let english = error.message_in(English);
    let korean = error.message_in(Korean);
    assert!(english.contains(" · Parser raw text: "), "{english}");
    assert!(korean.contains(" · 해석기 원문: "), "{korean}");
    clean(&korean, &[]);
}

/// The refusals of a pack archive in each language: a size of one byte is `1 byte`, and the
/// staging's own words (here an archive path that is not absolute, refused before anything is
/// read) are a pair. Catches `1 bytes`, and the staging's words in English in the Korean.
#[test]
fn archive_refusals_are_said_in_each_language() {
    let smaller = ArchiveError::Refused(Refusal::Smaller {
        name: "a.bin".to_owned(),
        declared: 2,
        actual: 1,
    });
    assert_eq!(
        smaller.message_in(English),
        "pack archive refused: declared size 2 bytes, actual 1 byte: a.bin"
    );
    assert_eq!(
        smaller.message_in(Korean),
        "팩 아카이브 거부: 선언 크기 2바이트, 실제 1바이트: a.bin"
    );
    let error = stage(
        Path::new("relative.zip"),
        &hbs_files::digest(b"EXAMPLE"),
        Path::new("staging"),
    )
    .unwrap_err();
    assert!(matches!(error, ArchiveError::Read { .. }), "{error:?}");
    assert_eq!(
        error.message_in(English),
        "pack archive relative.zip: the archive path must be absolute and contain no relative components"
    );
    clean(&error.message_in(Korean), &["relative.zip"]);
}

/// The refusals of a pack folder read and install in each language, through the real reads:
/// a zip given as a folder, two names of one letter case, a listed file that is not there (the
/// system's words after the raw marker), a manifest over its limit, a name the pack does not
/// list, and an install over an installed version. The `String` answers are the pairs' English,
/// as before. Catches a Korean text reverted to the English one, the raw marker left out, and
/// the `String` answer drifting from the pair.
#[cfg(windows)]
#[test]
fn pack_folder_refusals_are_said_in_each_language() {
    use hbs_files::executable_pack::{Files, InstallRefusal};
    use std::fs;
    fn manifest(folder: &Path, listed: &[&str]) {
        let mut files = String::from("\"pack.toml\"");
        for name in listed {
            files.push_str(&format!(",\"{name}\""));
        }
        fs::create_dir_all(folder).unwrap();
        fs::write(
            folder.join("pack.toml"),
            format!(
                "id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{files}]\n"
            ),
        )
        .unwrap();
    }
    let root = hbs_testkit::scratch_dir("uxr-pack-words");
    let shown = root.display().to_string();

    let zip = root.join("pack.zip");
    fs::write(&zip, b"PK").unwrap();
    let refused = Files::for_install_paired(&zip).unwrap_err();
    assert_eq!(
        refused.english,
        "a zip archive is not a pack folder · an archive installs with its expected digest"
    );
    assert_eq!(Files::for_install(&zip).unwrap_err(), refused.english);
    clean(&refused.korean, &[]);

    let cases = root.join("cases");
    manifest(&cases, &["Part.txt", "part.txt"]);
    let refused = Files::for_install_paired(&cases).unwrap_err();
    assert_eq!(
        refused.english,
        "file path that cannot be installed · part.txt"
    );
    clean(&refused.korean, &[]);

    let absent = root.join("absent");
    manifest(&absent, &["absent.bin"]);
    let refused = Files::read_paired(&absent).unwrap_err();
    assert!(
        refused.english.starts_with("pin pack path · OS raw text: "),
        "{}",
        refused.english
    );
    assert!(
        refused
            .korean
            .starts_with("팩 경로를 고정하지 못함 · 운영체제 원문: "),
        "{}",
        refused.korean
    );
    assert_eq!(Files::read(&absent).unwrap_err(), refused.english);

    let large = root.join("large");
    fs::create_dir_all(&large).unwrap();
    fs::write(large.join("pack.toml"), vec![b'#'; 1_048_577]).unwrap();
    let refused = Files::read_paired(&large).unwrap_err();
    assert_eq!(Files::read(&large).unwrap_err(), refused.english);
    assert!(
        refused.korean.starts_with("팩 매니페스트: "),
        "{}",
        refused.korean
    );
    clean(&refused.korean, &[&shown]);

    let source = root.join("source");
    manifest(&source, &["notes.bin"]);
    fs::write(source.join("notes.bin"), b"listed").unwrap();
    let pack = Files::for_install_paired(&source).unwrap();
    let refused = pack.member_paired("other.bin").unwrap_err();
    assert_eq!(
        refused.english,
        "file is not listed by this pack: other.bin"
    );
    clean(&refused.korean, &[]);
    let user = root.join("user");
    pack.install_to(&user).unwrap();
    let installed = pack.install_to(&user).unwrap_err();
    assert!(matches!(installed, InstallRefusal::Installed { .. }));
    assert_eq!(
        installed.to_string(),
        "conflicts with an installed version of the pack"
    );
    assert_eq!(installed.text().english, installed.to_string());
    assert_ne!(installed.text().korean, installed.text().english);
    clean(&installed.text().korean, &[]);
    drop(pack);
    fs::remove_dir_all(root).unwrap();
}

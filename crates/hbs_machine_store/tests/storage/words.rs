//! Package UXR-L1 (`ux.md` 13.1): the store's errors from real failures are said in each
//! language. The store's own words are pairs, the JSON parser's and the system's words stand
//! after the raw marker, and no Korean text has English prose before its marker.

use std::fs;

use hbs_machine_store::fixtures;
use hbs_machine_store::format::FileKind;
use hbs_machine_store::read::{StoreError, StoreRoot, TrustReader};
use hbs_machine_store::write::MachineStore;
use hbs_schema::language::Language::{English, Korean};

use super::scratch;

const TRUST: &str = include_str!("../../../../fixtures/s3/store/trust.json");
const LOCKS: &str = include_str!("../../../../fixtures/s3/store/locks.json");

/// The first two English words in a row (two or more ASCII letters each, a space between)
/// before the raw marker `원문:`, outside quoted spans, with `values` (paths) taken out.
fn english_prose(korean: &str, values: &[&str]) -> Option<String> {
    let mut text = korean.split("원문:").next().unwrap_or(korean).to_owned();
    for value in values {
        text = text.replace(value, " ");
    }
    let mut kept = String::new();
    let mut open: Option<char> = None;
    for c in text.chars() {
        match open {
            Some(close) if c == close => open = None,
            Some(_) => {}
            None if matches!(c, '`' | '"' | '\'') => open = Some(c),
            None => kept.push(c),
        }
    }
    let word = |token: &str| token.len() >= 2 && token.chars().all(|c| c.is_ascii_alphabetic());
    let tokens: Vec<&str> = kept.split(' ').collect();
    tokens
        .windows(2)
        .find(|pair| word(pair[0]) && word(pair[1]))
        .map(|pair| format!("{} {}", pair[0], pair[1]))
}

fn said(error: &StoreError, root: &StoreRoot) -> (String, String) {
    let english = error.message_in(English);
    let korean = error.message_in(Korean);
    let shown = root.as_path().display().to_string();
    assert_eq!(english_prose(&korean, &[&shown]), None, "{korean}");
    (english, korean)
}

/// Broken trust files read through the trust reader: the store's own detail in each language
/// after the file, the parser's words after its raw marker. Catches a Korean detail reverted to
/// the English one, a detail of one text for both languages, and the raw marker left out or in
/// an old form (`parser message`).
#[test]
fn format_errors_of_a_broken_store_file_are_said_in_each_language() {
    let (folder, root) = scratch();
    fs::create_dir_all(root.as_path()).unwrap();
    let path = root.as_path().join(FileKind::Trust.filename());
    let shown = path.display().to_string();
    let admission = &TRUST[TRUST.find('[').unwrap() + 1..TRUST.rfind(']').unwrap()];
    let cases = [
        (
            "{\"store_revision\":1}\n".to_owned(),
            "missing member admissions",
            "멤버 없음: admissions",
        ),
        (
            TRUST.replace("\"project\"", "\"elsewhere\""),
            "unknown pack location elsewhere",
            "알 수 없는 팩 자리: elsewhere",
        ),
        (
            TRUST.replace(
                "\"interpreter_path\":null",
                "\"interpreter_path\":null,\"extra\":1",
            ),
            "unknown member extra",
            "알 수 없는 멤버: extra",
        ),
        (
            format!("{{\"store_revision\":1,\"admissions\":[{admission},{admission}]}}\n"),
            "repeated trust key",
            "중복된 허용 키",
        ),
    ];
    for (text, english, korean) in cases {
        fs::write(&path, text.as_bytes()).unwrap();
        let Err(error) = TrustReader::open(root.clone()) else {
            panic!("a broken trust file was read: {text}");
        };
        assert!(matches!(error, StoreError::Malformed { .. }), "{error:?}");
        let words = said(&error, &root);
        assert_eq!(
            words,
            (
                format!("{shown} · {english}"),
                format!("{shown} · {korean}")
            )
        );
    }
    fs::write(&path, b"{").unwrap();
    let Err(error) = TrustReader::open(root.clone()) else {
        panic!("a file that is not JSON was read");
    };
    let (english, korean) = said(&error, &root);
    assert!(
        english.starts_with(&format!("{shown} · Parser raw text: ")),
        "{english}"
    );
    assert!(
        korean.starts_with(&format!("{shown} · 해석기 원문: ")),
        "{korean}"
    );
    fs::remove_dir_all(folder).unwrap();
}

/// A lock address that is not a normal form, a conflict of the writer, and a file the system
/// cannot read: each in its language, the address's fault in words (not a `Debug` form), the
/// system's words after the raw marker. Catches a `Debug` form in the words, a Korean conflict
/// reverted to English, and the system's words without their marker.
#[test]
fn lock_conflict_and_system_errors_are_said_in_each_language() {
    let (folder, root) = scratch();
    fs::create_dir_all(root.as_path()).unwrap();
    let locks = root.as_path().join(FileKind::Locks.filename());
    fs::write(&locks, LOCKS.replace("192.0.2.1", "example.invalid")).unwrap();
    let Err(error) = MachineStore::open_writer(root.clone()) else {
        panic!("a lock address that is a host name was read");
    };
    assert!(matches!(error, StoreError::Malformed { .. }), "{error:?}");
    let (english, korean) = said(&error, &root);
    let shown = locks.display().to_string();
    assert!(
        english.starts_with(&format!("{shown} · lock address: ")),
        "{english}"
    );
    assert!(
        !english.contains('{') && !english.contains("HostName"),
        "{english}"
    );
    assert!(
        korean.starts_with(&format!("{shown} · 잠금 주소: ")),
        "{korean}"
    );
    fs::remove_file(&locks).unwrap();

    let store = MachineStore::open_writer(root.clone()).unwrap();
    let entry = fixtures::trust_record().entries.remove(0);
    let error = store.disable_current_pack(&entry).unwrap_err();
    assert!(matches!(error, StoreError::Conflict { .. }), "{error:?}");
    let trust = root.as_path().join(FileKind::Trust.filename());
    let shown = trust.display().to_string();
    assert_eq!(
        said(&error, &root),
        (
            format!("{shown} · pack admission changed"),
            format!("{shown} · 팩 허용이 바뀌었다")
        )
    );

    // A folder where the trust file should be: the system refuses to read it as a file.
    fs::create_dir_all(&trust).unwrap();
    let Err(error) = TrustReader::open(root.clone()) else {
        panic!("a folder was read as the trust file");
    };
    assert!(matches!(error, StoreError::Io { .. }), "{error:?}");
    let (english, korean) = said(&error, &root);
    assert!(
        english.starts_with(&format!("{shown} · OS raw text: ")),
        "{english}"
    );
    assert!(
        korean.starts_with(&format!("{shown} · 운영체제 원문: ")),
        "{korean}"
    );
    fs::remove_dir_all(folder).unwrap();
}

//! The settings surface of row a2 (`hbs_workspace.md` 27.20, 27.21): the types and calls of the
//! writes (their stage stub is `tests/settings_write`'s), and the excerpt of a broken settings
//! file, which works: its rule (`hbs_files::excerpt` at the start of the parser's range), its
//! equality (the line and the column), and a real read of the two broken texts of the
//! fixtures, which gives the places of `broken_cases()`.

use std::sync::Arc;

use gpui::{AppContext, Context, TestAppContext};
use hbs_text::ByteRange;
use hbs_workspace::fixtures::broken_cases;
use hbs_workspace::{
    BrokenFile, PatchError, SETTINGS_FILE, SettingFault, SettingKey, SettingValue, Settings,
    SettingsError, SettingsEvent, SettingsFile, Stored, WriteRefusal,
};

use super::value;
use crate::support::{Recorder, Scratch, app_folders};

#[test]
fn the_write_types_are_comparable_values() {
    value::<SettingsError>();
    value::<WriteRefusal>();
    value::<PatchError>();
    let refusals = [
        SettingsError::FileNotUsable,
        SettingsError::NotRead,
        SettingsError::Invalid(SettingFault::NotAbsolutePath),
        SettingsError::WrongKind,
    ];
    for (i, a) in refusals.iter().enumerate() {
        for (j, b) in refusals.iter().enumerate() {
            assert_eq!(i == j, a == b, "{a:?} {b:?}");
        }
    }
    let patch = Stored::No(WriteRefusal::Patch(PatchError::NotAScalar));
    assert_ne!(patch, Stored::No(WriteRefusal::ChangedOnDisk));
}

/// `set` and `reset` with the argument and answer types the contract lists.
type SetCall = fn(
    &mut Settings,
    SettingKey,
    SettingValue,
    &mut Context<Settings>,
) -> Result<(), SettingsError>;
type ResetCall = fn(&mut Settings, SettingKey, &mut Context<Settings>) -> Result<(), SettingsError>;

#[test]
fn the_writes_have_their_listed_signatures() {
    let _: SetCall = Settings::set;
    let _: ResetCall = Settings::reset;
}

/// The excerpt is `hbs_files::excerpt` at the start of the range: the line and the column from
/// 1 (the byte order mark not counted, a CRLF's line feed a column after its carriage return)
/// and the line's text without its line break. No range, or a start that is no place of the
/// text, gives none; `new` never has one.
#[test]
fn a_broken_file_of_bytes_has_the_excerpt_of_contract_23() {
    let bytes = "\u{feff}a = 1\r\n한글 = \"x\r\nb = 2\r\n".as_bytes();
    // Byte 19 is the opening quote on line 2: the BOM (3), `a = 1` (5), CRLF (2), `한글`
    // (6 bytes, two columns), ` = ` (3).
    let quote = ByteRange { start: 19, end: 20 };
    let broken = BrokenFile::from_bytes(bytes, Some(quote), "parser text");
    let excerpt = match broken.excerpt() {
        Some(excerpt) => excerpt,
        None => panic!("no excerpt"),
    };
    assert_eq!((excerpt.line, excerpt.column), (2, 6));
    assert_eq!(excerpt.text, "한글 = \"x");
    assert!(!excerpt.cut_head && !excerpt.cut_tail);
    assert_eq!(broken.range(), Some(quote));
    assert_eq!(broken.detail(), "parser text");

    assert_eq!(BrokenFile::from_bytes(bytes, None, "x").excerpt(), None);
    // Byte 1 is inside the byte order mark: no place of the text.
    let inside = ByteRange { start: 1, end: 2 };
    assert_eq!(
        BrokenFile::from_bytes(bytes, Some(inside), "x").excerpt(),
        None
    );
    assert_eq!(BrokenFile::new(Some(quote), "x").excerpt(), None);
}

/// Two broken files are equal when their excerpts name one line and column; the parser's range
/// and text and the excerpt's text are not compared. With and without an excerpt they differ;
/// two without are equal.
#[test]
fn broken_files_compare_by_the_place_of_their_excerpt() {
    let one = b"x = 1\nx = 2\n";
    let other = b"y = 9\ny = 8\n";
    let second_line = |bytes: &[u8], start: usize, detail: &str| {
        BrokenFile::from_bytes(
            bytes,
            Some(ByteRange {
                start,
                end: start + 1,
            }),
            detail.to_owned(),
        )
    };
    let a = second_line(one, 6, "duplicate key `x`");
    let b = second_line(other, 6, "another text");
    assert_eq!(a, b, "the same line and column");
    assert_ne!(a.excerpt(), b.excerpt(), "the texts differ");
    let c = second_line(one, 8, "duplicate key `x`");
    assert_ne!(a, c, "another column");
    let d = second_line(one, 0, "duplicate key `x`");
    assert_ne!(a, d, "another line");
    assert_ne!(
        a,
        BrokenFile::new(Some(ByteRange { start: 6, end: 7 }), "x")
    );
    assert_eq!(
        BrokenFile::new(None, "a"),
        BrokenFile::new(Some(ByteRange { start: 0, end: 1 }), "b")
    );
    assert_eq!(SettingsFile::Broken(a.clone()), SettingsFile::Broken(b));
    assert_ne!(SettingsFile::Broken(a), SettingsFile::Broken(c));
}

/// A read of each broken text of the fixtures is `Broken` with the excerpt `broken_cases()`
/// gives: the place the parser names, counted by the rule of contract 23, and that line's
/// text. The parser's own text is shown, so it is not empty.
#[gpui::test]
fn a_read_of_a_broken_file_gives_its_excerpt(cx: &mut TestAppContext) {
    for case in broken_cases() {
        let scratch = Scratch::new("ws2b-broken");
        let folders = app_folders(&scratch);
        if let Err(error) = std::fs::write(folders.roaming.join(SETTINGS_FILE), case.text) {
            panic!("writing the settings file failed: {error}");
        }
        let settings = cx.new(|cx| Settings::new(Ok(folders.clone()), cx));
        let events = Recorder::<SettingsEvent>::new(&settings, cx);
        cx.run_until_parked();
        let snapshot = match events.take().as_slice() {
            [SettingsEvent::Changed(snapshot)] => Arc::clone(snapshot),
            other => panic!("{}: not one read: {other:?}", case.name),
        };
        let broken = match &snapshot.file {
            SettingsFile::Broken(broken) => broken.clone(),
            other => panic!("{}: not broken: {other:?}", case.name),
        };
        let excerpt = match broken.excerpt() {
            Some(excerpt) => excerpt,
            None => panic!("{}: no excerpt", case.name),
        };
        assert_eq!(
            (excerpt.line, excerpt.column, excerpt.text.as_str()),
            (case.line, case.column, case.excerpt),
            "{}",
            case.name
        );
        assert!(!excerpt.cut_head && !excerpt.cut_tail, "{}", case.name);
        assert!(!broken.detail().is_empty(), "{}", case.name);
        scratch.finish();
    }
}

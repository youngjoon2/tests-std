//! Judgment J91 (review FU3 lens A re-review R-F1, R-F2): the host locations in the engine's own
//! words, named as the caller names them. Hand words in the forms the engine writes: its
//! diagnostic line (`hbs: <path>: <operation>: <system's text>`), a value's `Debug` form (the
//! catch-all refusal's detail), a final name (`\\?\…`), a line of JSON, a network share.
use super::{Places, engine_words_with_paths};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// The words with each found path named `<n>` by the order it was found, and the paths found.
fn placed(words: &str) -> (String, Vec<PathBuf>) {
    let found = RefCell::new(Vec::new());
    let show = |path: &Path| {
        found.borrow_mut().push(path.to_path_buf());
        format!("<{}>", found.borrow().len())
    };
    let words = engine_words_with_paths(words, &show);
    (words, found.into_inner())
}

/// Each form of a host path the engine writes is found whole and named, and the system's text
/// beside it stays. Catches a path left as written (as is, `Debug`-escaped, JSON-escaped, a
/// final name, a share), a final name split at its drive's colon, a path cut short so that a
/// folder name of it stays, and the system's text after it taken into the path.
#[test]
fn each_form_of_a_host_path_in_the_engines_words_is_named_whole() {
    let cases: [(&str, &str, &[&str]); 9] = [
        (
            r"hbs: C:\EXAMPLE\machine\trust.json: read: EXAMPLE system text (os error 5)",
            "hbs: <1>: read: EXAMPLE system text (os error 5)",
            &[r"C:\EXAMPLE\machine\trust.json"],
        ),
        (
            r#"Machine(Io { file: "C:\\EXAMPLE\\machine\\trust.json", operation: "read", detail: "EXAMPLE system text (os error 5)" })"#,
            r#"Machine(Io { file: "<1>", operation: "read", detail: "EXAMPLE system text (os error 5)" })"#,
            &[r"C:\EXAMPLE\machine\trust.json"],
        ),
        (
            r"hbs: \\?\C:\EXAMPLE\project\tests\a.hbt: 다이제스트가 다르다: 기대 aaaa, 읽은 바이트 bbbb",
            "hbs: <1>: 다이제스트가 다르다: 기대 aaaa, 읽은 바이트 bbbb",
            &[r"\\?\C:\EXAMPLE\project\tests\a.hbt"],
        ),
        (
            r#"["\\\\?\\C:\\EXAMPLE\\runs\\r1","EXAMPLE0001"]"#,
            r#"["<1>","EXAMPLE0001"]"#,
            &[r"\\?\C:\EXAMPLE\runs\r1"],
        ),
        (
            r"hbs: \\192.0.2.1\share\a.hbt: could not read file: EXAMPLE",
            "hbs: <1>: could not read file: EXAMPLE",
            &[r"\\192.0.2.1\share\a.hbt"],
        ),
        (
            r"쓸 수 없음(C:\EXAMPLE\Program Files\a.hbt) 그리고 C:/EXAMPLE/b.hbt.",
            "쓸 수 없음(<1>) 그리고 <2>.",
            &[r"C:\EXAMPLE\Program Files\a.hbt", r"C:\EXAMPLE/b.hbt"],
        ),
        (
            r"C:\EXAMPLE\a (copy).hbt, D:\EXAMPLE\b.hbt; \\?\UNC\192.0.2.1\share\c",
            "<1>, <2>; <3>",
            &[
                r"C:\EXAMPLE\a (copy).hbt",
                r"D:\EXAMPLE\b.hbt",
                r"\\?\UNC\192.0.2.1\share\c",
            ],
        ),
        (
            r#"Store(Create { path: "C:\\EXAMPLE\\\u{d55c}\\runs", detail: "EXAMPLE" })"#,
            r#"Store(Create { path: "<1>", detail: "EXAMPLE" })"#,
            &["C:\\EXAMPLE\\\u{d55c}\\runs"],
        ),
        (
            r#"["C:\\EXAMPLE\\\ud55c\\\ud83d\ude00\\x.hbt\n"]"#,
            r#"["<1>\n"]"#,
            &["C:\\EXAMPLE\\\u{d55c}\\\u{1f600}\\x.hbt"],
        ),
    ];
    for (words, expected, paths) in cases {
        let (shown, found) = placed(words);
        assert_eq!(shown, expected, "{words}");
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        assert_eq!(found, paths, "{words}");
    }
}

/// Words that hold no absolute host path stay as they are, and the caller is asked nothing.
/// Catches a relative path, a time, a key and its value, a web address or an escape of a quoted
/// string taken for a host path (the words would lose what they say).
#[test]
fn words_without_a_host_path_stay_as_they_are() {
    for words in [
        "hbs: tests/example.hbt: could not read file: EXAMPLE",
        r"hbs: tests\example.hbt:3:1: invalid TOML: expected `=`",
        r#"Toml { path: "tests\\a.hbt", detail: "..\\b" }"#,
        "Code 102 · 12:30 · ratio 1:2",
        "file:EXAMPLE https://192.0.2.1/x ab:\\c",
        r#"detail: "EXAMPLE\n\"quoted\"""#,
        r"\\ \\- \\",
    ] {
        let (shown, found) = placed(words);
        assert_eq!(shown, words);
        assert!(found.is_empty(), "{words}: {found:?}");
    }
}

/// A path whose name runs into words without a colon is named whole with them: no part of the
/// host path stays. Catches a path cut at a space, which would leave its folders' names.
#[test]
fn a_path_followed_by_words_is_named_with_them() {
    let (shown, found) =
        placed(r"hbs: C:\EXAMPLE\a.hbt and C:\EXAMPLE\b.hbt are in different projects");
    assert_eq!(shown, "hbs: <1> <2>");
    assert_eq!(
        found,
        [
            PathBuf::from(r"C:\EXAMPLE\a.hbt and"),
            PathBuf::from(r"C:\EXAMPLE\b.hbt are in different projects"),
        ]
    );
    assert!(!shown.contains("EXAMPLE"));
}

/// A place put in a quoted string is quoted as that string spells it. Catches a backslash of a
/// relative place left single in a `Debug` form (the form would read another text).
#[test]
fn a_place_in_a_quoted_path_is_spelled_as_the_string_spells_it() {
    let show = |_: &Path| r#"tests\a "b".hbt"#.to_owned();
    assert_eq!(
        engine_words_with_paths(r#"Text { path: "C:\\EXAMPLE\\a.hbt" }"#, &show),
        r#"Text { path: "tests\\a \"b\".hbt" }"#
    );
}

/// A person's screen shows the engine's words as written: [`Places::Written`] neither asks for a
/// place nor changes a byte, and a value is shown by its path. Catches the screen's words named
/// by places.
#[test]
fn written_words_are_the_engines_own() {
    let words = r#"hbs: \\?\C:\EXAMPLE\a.hbt: "C:\\EXAMPLE\\\u{d55c}""#;
    assert_eq!(Places::Written.engine(words), words);
    assert_eq!(
        Places::Written.path(Path::new(r"\\?\C:\EXAMPLE\a.hbt")),
        r"\\?\C:\EXAMPLE\a.hbt"
    );
    let show = |_: &Path| "PLACE".to_owned();
    assert_eq!(Places::Shown(&show).engine(words), r#"hbs: PLACE: "PLACE""#);
    assert_eq!(Places::Shown(&show).path(Path::new(r"C:\EXAMPLE")), "PLACE");
}

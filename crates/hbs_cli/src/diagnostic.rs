//! The diagnostic lines of the error stream (`hbs_cli.md` 7.3, design 6.9) and the human
//! position of a byte of a file.

use std::path::{Path, PathBuf};

use hbs_schema::{Diagnostic, DiagnosticData, Digest, LimitNote, Severity};
use hbs_text::{Position, TextDocument};

/// The position of byte `offset` of `document`.
///
/// Every range a diagnostic of the crates below holds lies on character boundaries of the
/// document it was found in (contracts 13 to 17 and 43 build their ranges from that text), so a
/// position that cannot be computed is a broken invariant of those crates (ER-5).
pub(crate) fn place(document: &TextDocument, offset: usize) -> Position {
    match document.position(offset) {
        Some(position) => position,
        None => unreachable!("byte {offset} of a diagnostic is no character boundary of its file"),
    }
}

/// The position of the first byte that is not UTF-8, `valid_up_to`, in the text before it: the
/// end of that text. `valid_up_to` comes from `std::str::from_utf8` (`TextError`, `TomlError`),
/// so the bytes before it are UTF-8 (a broken invariant otherwise, ER-5).
pub(crate) fn utf8_place(bytes: &[u8], valid_up_to: usize) -> Position {
    let before = bytes
        .get(..valid_up_to)
        .and_then(|before| TextDocument::parse(before).ok());
    match before.and_then(|document| document.position(valid_up_to)) {
        Some(position) => position,
        None => unreachable!("the {valid_up_to} bytes before the first invalid one are UTF-8"),
    }
}

/// How many of `diagnostics` have severity `error` (the `<n>` of the `Decode` row of 8.2).
pub(crate) fn count_errors(diagnostics: &[Diagnostic]) -> usize {
    diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count()
}

/// One diagnostic as one line: `<경로>:<줄>:<칸> <심각도>[<종류>] <메시지>`, without the line
/// end. An unresolved diagnostic of the kind `unresolved` is written `unresolved` alone (design
/// 6.9). The diagnostic's data goes at the end of the line, so that the limit's name and the
/// value's origin (HB-12), the role of a safe order and the earlier file are not left to the
/// message's words (`hbs_cli.md` 7.3). `files` are the files the data may name by digest: the
/// test files of the run and the files their closures read, in load order.
pub(crate) fn line(
    path: &Path,
    document: &TextDocument,
    diagnostic: &Diagnostic,
    files: &[(Digest, PathBuf)],
) -> String {
    let at = place(document, diagnostic.range.start);
    let severity = diagnostic.severity.as_str();
    let kind = diagnostic.kind.0;
    let head = if diagnostic.severity == Severity::Unresolved && kind == severity {
        severity.to_owned()
    } else {
        format!("{severity}[{kind}]")
    };
    let mut line = format!(
        "{}:{}:{} {head} {}",
        path.display(),
        at.line,
        at.column,
        diagnostic.message_in(crate::presentation::language())
    );
    line.push_str(&data(&diagnostic.data, files));
    line
}

/// What the data of a diagnostic adds at the end of its line (`hbs_cli.md` 7.3): nothing, or a
/// space and one bracket.
fn data(data: &DiagnosticData, files: &[(Digest, PathBuf)]) -> String {
    match data {
        // The name of the profile is not added: the plan's words of every finding about a
        // listed profile name it (`dut-value-missing` and the role findings by their own
        // sentence, a value's finding such as `limit-exceeded` by `DUT profile <name>: ` before
        // the kind's sentence, FX-DOC1 request 6b), so the line of design 6.9 keeps its form.
        DiagnosticData::None | DiagnosticData::Profile { limit: None, .. } => String::new(),
        DiagnosticData::Limit(note)
        | DiagnosticData::Profile {
            limit: Some(note), ..
        } => limit(note),
        DiagnosticData::SafeOrder { profile, role } => {
            crate::console_format!(
                " (profile {}, role {})",
                " (프로필 {}, 역할 {})",
                profile.as_str(),
                role.as_str()
            )
        }
        DiagnosticData::File { input } => match files.iter().find(|(digest, _)| digest == input) {
            Some((_, path)) => {
                crate::console_format!(" (previous file {})", " (앞 파일 {})", path.display())
            }
            None => unreachable!(
                "the data of a diagnostic names {}, no file that was read",
                input.as_str()
            ),
        },
        // `DiagnosticData` is `#[non_exhaustive]`: data a later contract adds is shown as
        // there, not dropped.
        _ => unknown_data(data),
    }
}

/// Data of a variant this build does not know, in the one form of `ux.md` 3: ` (이 버전이 모르는
/// 값 <its Debug text>)` (FB-2: the value is shown with it; S2-CG decisions 13).
fn unknown_data(data: &dyn std::fmt::Debug) -> String {
    crate::console_format!(
        " (Value unknown to this version {data:?})",
        " (이 버전이 모르는 값 {data:?})"
    )
}

/// ` (한계 <limit> <bound>, <from> <got>)`.
fn limit(note: &LimitNote) -> String {
    crate::console_format!(
        " (limit {} {}, {} {})",
        " (한계 {} {}, {} {})",
        note.limit,
        note.bound,
        note.from,
        note.got
    )
}

#[cfg(test)]
mod tests {
    //! The form of the lines of `hbs_cli.md` 7.3. The slips these catch: another separator, a
    //! column counted in bytes, the kind of an unresolved name written twice, and data (a limit
    //! note, the role of a safe order, the earlier file) left to the message's own words.

    use std::path::{Path, PathBuf};

    use hbs_schema::{
        Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, LimitNote, Name, Quantity,
        Severity, UnitTable,
    };
    use hbs_text::{ByteRange, Position, TextDocument};

    use super::{line, unknown_data, utf8_place};

    fn fake_digest(digit: char) -> Digest {
        Digest::new(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    fn note() -> LimitNote {
        let units = UnitTable::product();
        LimitNote {
            limit: "rail.vbat.max".to_owned(),
            limit_kind: name("voltage"),
            bound: Quantity::parse("16 V", &units).unwrap(),
            got: Quantity::parse("20V", &units).unwrap(),
            from: "arg:voltage".to_owned(),
        }
    }

    /// A finding whose words are one text in both languages, so that the line's form is what
    /// the tests below hold.
    fn finding(severity: Severity, kind: &'static str, start: usize) -> Diagnostic {
        Diagnostic::paired(
            severity,
            Layer::Binding,
            DiagnosticKind(kind),
            ByteRange {
                start,
                end: start + 1,
            },
            hbs_schema::language::LocalizedText::raw("the message".to_owned()),
            DiagnosticData::None,
        )
    }

    #[test]
    fn a_line_has_the_place_the_severity_the_kind_and_the_message() {
        crate::presentation::korean_transcript();
        // Line 2 starts at byte 7 ("전원\n" is two three-byte scalars and LF); byte 9 is its
        // third scalar: column 3. Counted in bytes from the file's start it would be 10.
        let document = TextDocument::parse("전원\nab가c".as_bytes()).unwrap();
        let path = Path::new(r"프로젝트 폴더\tests\pass.hbt");
        let shown = |diagnostic: &Diagnostic| line(path, &document, diagnostic, &[]);
        assert_eq!(
            shown(&finding(Severity::Warning, "window-from-send", 9)),
            r"프로젝트 폴더\tests\pass.hbt:2:3 warning[window-from-send] the message"
        );
        assert_eq!(
            shown(&finding(Severity::Unresolved, "unresolved", 0)),
            r"프로젝트 폴더\tests\pass.hbt:1:1 unresolved the message"
        );
        assert_eq!(
            shown(&finding(Severity::Unresolved, "role-unknown", 0)),
            r"프로젝트 폴더\tests\pass.hbt:1:1 unresolved[role-unknown] the message"
        );
        assert_eq!(
            shown(&finding(Severity::Error, "unresolved", 0)),
            r"프로젝트 폴더\tests\pass.hbt:1:1 error[unresolved] the message"
        );
    }

    #[test]
    fn a_limit_note_ends_the_line_with_the_limit_and_the_origin_of_the_value() {
        crate::presentation::korean_transcript();
        let document = TextDocument::parse(b"main.set voltage=20V limit=2A\n").unwrap();
        let mut diagnostic = finding(Severity::Error, "limit-exceeded", 17);
        diagnostic.data = DiagnosticData::Limit(note());
        assert_eq!(
            line(Path::new("a.hbt"), &document, &diagnostic, &[]),
            "a.hbt:1:18 error[limit-exceeded] the message (한계 rail.vbat.max 16 V, arg:voltage 20 V)"
        );
    }

    // Slips: the limit of a finding against a listed profile left to the message (HB-12), the
    // name of the profile added to the line of design 6.9 (`boot.messages`), the role of a
    // safe order or the profile it is about left out (review F17), the earlier file named by
    // the first file's path whatever its digest, or by the digest instead of the path.
    #[test]
    fn the_data_of_a_finding_ends_its_line_as_section_7_3_writes_it() {
        crate::presentation::korean_transcript();
        let document = TextDocument::parse(b"uses supply main\n").unwrap();
        let files = [
            (fake_digest('a'), PathBuf::from(r"시험 폴더\a.hbt")),
            (fake_digest('b'), PathBuf::from(r"시험 폴더\b.hbt")),
        ];
        let shown = |data: DiagnosticData| {
            let mut diagnostic = finding(Severity::Error, "kind", 5);
            diagnostic.data = data;
            line(Path::new("b.hbt"), &document, &diagnostic, &files)
        };
        assert_eq!(
            shown(DiagnosticData::Profile {
                profile: name("ecu_b"),
                limit: Some(note()),
            }),
            "b.hbt:1:6 error[kind] the message (한계 rail.vbat.max 16 V, arg:voltage 20 V)"
        );
        assert_eq!(
            shown(DiagnosticData::Profile {
                profile: name("ecu_b"),
                limit: None,
            }),
            "b.hbt:1:6 error[kind] the message"
        );
        assert_eq!(
            shown(DiagnosticData::SafeOrder {
                profile: name("ecu_a"),
                role: name("fan"),
            }),
            "b.hbt:1:6 error[kind] the message (프로필 ecu_a, 역할 fan)"
        );
        assert_eq!(
            shown(DiagnosticData::File {
                input: fake_digest('b'),
            }),
            r"b.hbt:1:6 error[kind] the message (앞 파일 시험 폴더\b.hbt)"
        );
        assert_eq!(
            shown(DiagnosticData::File {
                input: fake_digest('a'),
            }),
            r"b.hbt:1:6 error[kind] the message (앞 파일 시험 폴더\a.hbt)"
        );
        assert_eq!(
            shown(DiagnosticData::None),
            "b.hbt:1:6 error[kind] the message"
        );
    }

    #[test]
    fn the_first_byte_that_is_not_utf8_is_placed_after_the_text_before_it() {
        crate::presentation::korean_transcript();
        assert_eq!(
            utf8_place(b"uses supply main\n\xC3\x28", 17),
            Position { line: 2, column: 1 }
        );
        assert_eq!(
            utf8_place(b"\xEA\xB0\x80a\xE2", 4),
            Position { line: 1, column: 3 }
        );
        assert_eq!(utf8_place(b"\xFF", 0), Position { line: 1, column: 1 });
    }

    /// Data of a variant this build does not know (`DiagnosticData` is `#[non_exhaustive]`) ends
    /// the line in the one form of `ux.md` 3, with the value's `Debug` text; a known value stands
    /// in for it, since no unknown variant can be made here (the stage-wide review's contract
    /// problem 2). Slips: the old words without the value (`이 판이 모르는 데이터`), a colon
    /// between the words and the value, the bracket without its space.
    #[test]
    fn data_this_build_does_not_know_is_shown_with_its_debug_text() {
        crate::presentation::korean_transcript();
        assert_eq!(
            unknown_data(&DiagnosticData::None),
            " (이 버전이 모르는 값 None)"
        );
    }
}

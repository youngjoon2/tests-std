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
        diagnostic.message
    );
    line.push_str(&data(&diagnostic.data, files));
    line
}

/// What the data of a diagnostic adds at the end of its line (`hbs_cli.md` 7.3): nothing, or a
/// space and one bracket.
fn data(data: &DiagnosticData, files: &[(Digest, PathBuf)]) -> String {
    match data {
        // The name of the profile is not added: the line of design 6.9 (`dut-value-missing`,
        // `boot.messages`) has this form and its words name the profile.
        DiagnosticData::None | DiagnosticData::Profile { limit: None, .. } => String::new(),
        DiagnosticData::Limit(note)
        | DiagnosticData::Profile {
            limit: Some(note), ..
        } => limit(note),
        DiagnosticData::SafeOrder { profile, role } => {
            format!(" (프로필 {}, 역할 {})", profile.as_str(), role.as_str())
        }
        DiagnosticData::File { input } => match files.iter().find(|(digest, _)| digest == input) {
            Some((_, path)) => format!(" (앞 파일 {})", path.display()),
            None => unreachable!(
                "the data of a diagnostic names {}, no file that was read",
                input.as_str()
            ),
        },
        // `DiagnosticData` is `#[non_exhaustive]`: data a later contract adds is shown as
        // there, not dropped.
        _ => " (이 판이 모르는 데이터)".to_owned(),
    }
}

/// ` (한계 <limit> <bound>, <from> <got>)`.
fn limit(note: &LimitNote) -> String {
    format!(
        " (한계 {} {}, {} {})",
        note.limit, note.bound, note.from, note.got
    )
}

/// The diagnostics of the files of a run, in the order `hbs_cli.md` 7.3 writes them: the test
/// file, the DUT profile, the model, the type files in load order.
#[derive(Default)]
pub(crate) struct Shown {
    /// The test file with its digest: its diagnostics are the plan's once the plan is built,
    /// else the script's.
    test: Option<(Digest, File)>,
    /// The other files, in the order they were read.
    others: Vec<File>,
}

/// One file's diagnostics with the text their positions are counted in.
struct File {
    path: PathBuf,
    document: TextDocument,
    diagnostics: Vec<Diagnostic>,
}

impl Shown {
    /// The diagnostics of the test file, whose bytes have `digest`. A later call replaces the
    /// earlier ones: the plan's diagnostics hold the script's, and no diagnostic is written
    /// twice.
    pub(crate) fn test(
        &mut self,
        path: &Path,
        digest: &Digest,
        document: &TextDocument,
        diagnostics: &[Diagnostic],
    ) {
        self.test = Some((
            digest.clone(),
            File {
                path: path.to_path_buf(),
                document: document.clone(),
                diagnostics: diagnostics.to_vec(),
            },
        ));
    }

    /// The diagnostics of the next file that is not the test file.
    pub(crate) fn file(
        &mut self,
        path: &Path,
        document: TextDocument,
        diagnostics: Vec<Diagnostic>,
    ) {
        self.others.push(File {
            path: path.to_path_buf(),
            document,
            diagnostics,
        });
    }

    /// Every line, in order. The data of a diagnostic names a file by the digest of a test
    /// file (stage 1 reads one test file and no closure).
    pub(crate) fn lines(&self) -> Vec<String> {
        let files: Vec<(Digest, PathBuf)> = self
            .test
            .iter()
            .map(|(digest, file)| (digest.clone(), file.path.clone()))
            .collect();
        self.test
            .iter()
            .map(|(_, file)| file)
            .chain(&self.others)
            .flat_map(|file| {
                file.diagnostics
                    .iter()
                    .map(|diagnostic| line(&file.path, &file.document, diagnostic, &files))
            })
            .collect()
    }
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

    use super::{Shown, line, utf8_place};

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

    fn finding(severity: Severity, kind: &'static str, start: usize) -> Diagnostic {
        Diagnostic {
            severity,
            layer: Layer::Binding,
            kind: DiagnosticKind(kind),
            range: ByteRange {
                start,
                end: start + 1,
            },
            message: "the message".to_owned(),
            data: DiagnosticData::None,
        }
    }

    #[test]
    fn a_line_has_the_place_the_severity_the_kind_and_the_message() {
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

    // Slip: the files `Shown` gives its lines leave out the test file, so the earlier file of
    // a `role-conflict` is not named by its path.
    #[test]
    fn the_earlier_file_of_a_finding_is_the_test_file_with_that_digest() {
        let document = TextDocument::parse(b"a\n").unwrap();
        let mut conflict = finding(Severity::Error, "role-conflict", 0);
        conflict.data = DiagnosticData::File {
            input: fake_digest('c'),
        };
        let mut shown = Shown::default();
        shown.test(
            Path::new(r"tests\pass.hbt"),
            &fake_digest('c'),
            &document,
            &[conflict],
        );
        assert_eq!(
            shown.lines(),
            [r"tests\pass.hbt:1:1 error[role-conflict] the message (앞 파일 tests\pass.hbt)"]
        );
    }

    #[test]
    fn the_test_file_comes_first_and_its_later_diagnostics_replace_the_earlier() {
        let document = TextDocument::parse(b"a\nb\n").unwrap();
        let mut shown = Shown::default();
        shown.test(
            Path::new("t.hbt"),
            &fake_digest('a'),
            &document,
            &[finding(Severity::Error, "x", 0)],
        );
        shown.file(
            Path::new("d.dut.toml"),
            document.clone(),
            vec![finding(Severity::Warning, "y", 2)],
        );
        shown.test(
            Path::new("t.hbt"),
            &fake_digest('a'),
            &document,
            &[finding(Severity::Warning, "z", 2)],
        );
        assert_eq!(
            shown.lines(),
            [
                "t.hbt:2:1 warning[z] the message",
                "d.dut.toml:2:1 warning[y] the message"
            ]
        );
    }

    #[test]
    fn the_first_byte_that_is_not_utf8_is_placed_after_the_text_before_it() {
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
}

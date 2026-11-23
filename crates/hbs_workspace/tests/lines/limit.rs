//! The line-length limit of opening (`hbs_workspace.md` 27.18, GD-21, ADR 0029): a line whose
//! content is `LINE_MAX_BYTES` opens and one byte more does not, with the number of the first
//! such line; the line break and the byte order mark are not content, a lone CR is; the size
//! comes first and UTF-8 before the line length; `reload` follows the same rule and a failed
//! reload changes nothing. The long lines are built from their length; the expected numbers are
//! written by hand.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_workspace::fixtures::FILE_NAMES;
use hbs_workspace::{ChangeCause, DocumentEvent, Documents, LINE_MAX_BYTES, OpenError};

use crate::documents::{changed, open, request_open, snapshot};
use crate::documents2::reload;
use crate::support::{EventLog, Scratch, documents};

/// `length` bytes of `a`.
fn run(length: usize) -> Vec<u8> {
    vec![b'a'; length]
}

/// The bytes of `parts`, one after another.
fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// Opens `path` and returns the error of the one `OpenFailed`, or `None` for the one `Opened`.
fn open_error(
    documents: &Entity<Documents>,
    events: &EventLog,
    path: &Path,
    cx: &mut TestAppContext,
) -> Option<OpenError> {
    let request = request_open(documents, path, cx);
    cx.run_until_parked();
    match events.take().as_slice() {
        [
            DocumentEvent::Opened {
                request: answered, ..
            },
        ] if *answered == request => None,
        [
            DocumentEvent::OpenFailed {
                request: answered,
                error,
                ..
            },
        ] if *answered == request => Some(error.clone()),
        other => panic!("unexpected events {other:?}"),
    }
}

fn too_long(line: usize, bytes: u64) -> Option<OpenError> {
    Some(OpenError::LineTooLong {
        line,
        bytes,
        limit: 65_536,
    })
}

/// The limit and one byte more, the number of the first line over it, what is and is not
/// content, and the order of the three open rules.
#[gpui::test]
fn a_line_of_the_limit_opens_and_one_byte_more_does_not(cx: &mut TestAppContext) {
    assert_eq!(LINE_MAX_BYTES, 65_536);
    let bom: &[u8] = b"\xEF\xBB\xBF";
    let cases: Vec<(&str, Vec<u8>, Option<OpenError>)> = vec![
        ("a line of the limit", joined(&[&run(65_536), b"\n"]), None),
        (
            "one byte more",
            joined(&[&run(65_537), b"\n"]),
            too_long(1, 65_537),
        ),
        (
            "the first line over the limit is named",
            joined(&[b"short\n", &run(65_537), b"\n", &run(70_000), b"\n"]),
            too_long(2, 65_537),
        ),
        (
            "a CR LF is not content",
            joined(&[&run(65_536), b"\r\n", b"b\r\n"]),
            None,
        ),
        (
            "the byte order mark is not content",
            joined(&[bom, &run(65_536), b"\n"]),
            None,
        ),
        (
            "the byte order mark and one byte more",
            joined(&[bom, &run(65_537), b"\n"]),
            too_long(1, 65_537),
        ),
        (
            "a last line without a line break",
            joined(&[b"x\n", &run(65_537)]),
            too_long(2, 65_537),
        ),
        (
            "a lone CR between two runs is content",
            joined(&[&run(40_000), b"\r", &run(40_000), b"\n"]),
            too_long(1, 80_001),
        ),
        (
            "a lone CR is content",
            joined(&[&run(65_536), b"\r"]),
            too_long(1, 65_537),
        ),
        (
            "UTF-8 comes before the line length",
            joined(&[&run(65_537), b"\n", b"\xC0\n"]),
            Some(OpenError::InvalidUtf8 {
                valid_up_to: 65_538,
                error_len: Some(1),
            }),
        ),
        (
            "the size comes first",
            run(2_097_153),
            Some(OpenError::TooLarge {
                bytes: 2_097_153,
                limit: 2_097_152,
            }),
        ),
    ];
    for (name, bytes, expected) in cases {
        let scratch = Scratch::new("ws2b-line-limit");
        let path = scratch.write(&FILE_NAMES, &bytes);
        let (documents, events) = documents(cx);
        assert_eq!(
            open_error(&documents, &events, &path, cx),
            expected,
            "{name}"
        );
        if expected.is_none() {
            assert_eq!(
                documents.read_with(cx, |documents, _| documents.ids().len()),
                1
            );
        } else {
            assert!(documents.read_with(cx, |documents, _| documents.ids().is_empty()));
        }
        scratch.finish();
    }
}

/// `reload` reads under the same rule: a file that now holds a line one byte over the limit is
/// `ReloadFailed` with `LineTooLong`, and the document keeps its snapshot (the same `Arc`); a
/// line of the limit reloads.
#[gpui::test]
fn a_reload_follows_the_line_rule(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-line-reload");
    let path = scratch.write(&FILE_NAMES, b"main.on\n");
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let before = snapshot(&documents, id, cx);

    fs::write(&path, joined(&[b"main.on\n", &run(65_537), b"\n"])).unwrap();
    assert_eq!(
        reload(&documents, &events, id, cx),
        [DocumentEvent::ReloadFailed {
            id,
            error: OpenError::LineTooLong {
                line: 2,
                bytes: 65_537,
                limit: 65_536
            }
        }]
    );
    assert!(Arc::ptr_eq(&before, &snapshot(&documents, id, cx)));

    let limit = joined(&[b"main.on\n", &run(65_536), b"\n"]);
    fs::write(&path, &limit).unwrap();
    let mut ended = reload(&documents, &events, id, cx);
    assert_eq!(ended.pop(), Some(DocumentEvent::Reloaded { id }));
    let changes = changed(ended, id);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].text.as_bytes(), limit.as_slice());
    assert_eq!(
        changes[0].last_change.map(|change| change.cause),
        Some(ChangeCause::Reload)
    );
    scratch.finish();
}

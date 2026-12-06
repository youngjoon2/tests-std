//! Package UXR-NAV (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9;
//! `hbs_workspace.md` 27.50, 27.51): the project search (text and references) and go to
//! declaration over hand-made folders and the regression project of the generality review.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_text::{ByteRange, Patch, TextDocument};
use hbs_workspace::{
    AnalysisEvent, Declaration, DocumentId, EditMerge, Freshness, NameKind, OpenError,
    ProjectSearch, SEARCH_LINES_MAX, SearchPhase, SearchQuery, SearchRefusal, SearchReport,
    SearchText, SkipReason, literal_matches,
};

use crate::support::{Recorder, Scratch, Services, copy_folder, product_place};

fn services(scratch: &Scratch, root: &Path, cx: &mut TestAppContext) -> Services {
    let services = Services::new(&product_place(scratch), cx);
    cx.run_until_parked();
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    services
}

fn search_of(services: &Services, cx: &mut TestAppContext) -> Entity<ProjectSearch> {
    services
        .analysis
        .read_with(cx, |analysis, _| analysis.project_search())
}

fn report(search: &Entity<ProjectSearch>, cx: &mut TestAppContext) -> Arc<SearchReport> {
    let snapshot = search.read_with(cx, |search, _| search.snapshot());
    match &snapshot.report {
        Some(report) => Arc::clone(report),
        None => panic!("the search has a report: {snapshot:?}"),
    }
}

fn find_text(
    search: &Entity<ProjectSearch>,
    query: &str,
    case_sensitive: bool,
    cx: &mut TestAppContext,
) -> Result<(), SearchRefusal> {
    let asked = search.update(cx, |search, cx| search.find_text(query, case_sensitive, cx));
    cx.run_until_parked();
    asked
}

/// `(relative path, line, line text, matched texts)` of every line of `report`.
fn lines(report: &SearchReport) -> Vec<(String, u32, String, Vec<String>)> {
    report
        .files
        .iter()
        .flat_map(|file| {
            file.lines.iter().map(move |line| {
                (
                    file.relative.to_string(),
                    line.number,
                    line.text.to_string(),
                    line.ranges
                        .iter()
                        .map(|range| line.text[range.clone()].to_owned())
                        .collect(),
                )
            })
        })
        .collect()
}

fn open(services: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
    let asked = services
        .documents
        .update(cx, |documents, cx| documents.open(path, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let found = services.documents.read_with(cx, |documents, _| {
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| *snapshot.path == *path)
        })
    });
    match found {
        Some(id) => id,
        None => panic!("{} did not open", path.display()),
    }
}

fn append(services: &Services, id: DocumentId, text: &str, cx: &mut TestAppContext) {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    let Some(snapshot) = snapshot else {
        panic!("the document is open");
    };
    let end = snapshot.text.as_bytes().len();
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(
            id,
            snapshot.revision,
            &[Patch {
                range: ByteRange { start: end, end },
                text: text.to_owned(),
            }],
            EditMerge::NewStep,
            cx,
        )
    });
    assert!(edited.is_ok(), "{edited:?}");
    cx.run_until_parked();
}

/// A list of one range.
fn one(range: std::ops::Range<usize>) -> Vec<std::ops::Range<usize>> {
    std::iter::once(range).collect()
}

/// The literal rule: `.*` is two scalars to find, case folds scalar by scalar only when asked,
/// matches do not overlap, and the search starts where it is told. Catches a query read as a
/// pattern, a fold applied while case matters, overlapping matches.
#[test]
fn the_query_is_matched_as_written() {
    let found = |text: &str, query: &str, case: bool| -> Vec<std::ops::Range<usize>> {
        literal_matches(text, 0, query, case).collect()
    };
    assert_eq!(found("a.*b ab aXXb", ".*", true), one(1..3));
    assert_eq!(found("A.B a.b aXb", "a.b", false), [0..3, 4..7]);
    assert_eq!(found("A.B a.b aXb", "a.b", true), one(4..7));
    assert_eq!(found("aaaa", "aa", true), [0..2, 2..4]);
    assert_eq!(found("abc", "", true), Vec::<std::ops::Range<usize>>::new());
    assert_eq!(
        literal_matches("ab ab", 1, "ab", true).collect::<Vec<_>>(),
        one(3..5)
    );
}

/// 「프로젝트에서 찾기」: every listed file is searched in its saved bytes or its editor text,
/// `.*` is found as written and not as a pattern, a file that is not UTF-8 is counted with its
/// reason and never as a file without a match, and the lines are cut at the bound with `cut`
/// said. Catches a regular expression, an unread file dropped silently, a cut list shown whole.
#[gpui::test]
fn find_in_project_reads_the_query_as_written(cx: &mut TestAppContext) {
    let scratch = Scratch::new("search-text");
    let root = scratch.root().join("project");
    scratch.write(&["project", "a.hbt"], b"test A\n  wait 1 s  # x .* y\n");
    scratch.write(&["project", "notes", "b.txt"], b"A.B a.b aXb\nnothing\n");
    scratch.write(&["project", "c.bin"], &[0xff, 0xfe, 0x00, 0x2e, 0x2a]);
    let many: String = (0..SEARCH_LINES_MAX + 3)
        .map(|i| format!("hit {i}\n"))
        .collect();
    scratch.write(&["project", "many.txt"], many.as_bytes());
    let services = services(&scratch, &root, cx);
    let search = search_of(&services, cx);

    assert_eq!(find_text(&search, ".*", true, cx), Ok(()));
    let found = report(&search, cx);
    assert_eq!(
        lines(&found),
        [(
            "a.hbt".to_owned(),
            2,
            "  wait 1 s  # x .* y".to_owned(),
            vec![".*".to_owned()]
        )]
    );
    assert!(!found.cut);
    assert_eq!(found.files[0].source, SearchText::Disk);
    let skipped: Vec<_> = found
        .skipped
        .iter()
        .map(|skip| {
            (
                skip.path.file_name().map(|name| name.to_os_string()),
                &skip.why,
            )
        })
        .collect();
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    assert_eq!(skipped[0].0.as_deref(), Some(std::ffi::OsStr::new("c.bin")));
    assert!(matches!(
        skipped[0].1,
        SkipReason::NotRead(OpenError::InvalidUtf8 { .. })
    ));
    assert_eq!(
        found.query,
        SearchQuery::Text {
            query: Arc::from(".*"),
            case_sensitive: true
        }
    );

    assert_eq!(find_text(&search, "a.b", false, cx), Ok(()));
    assert_eq!(
        lines(&report(&search, cx)),
        [(
            "notes/b.txt".to_owned(),
            1,
            "A.B a.b aXb".to_owned(),
            vec!["A.B".to_owned(), "a.b".to_owned()]
        )]
    );

    assert_eq!(find_text(&search, "hit", true, cx), Ok(()));
    let found = report(&search, cx);
    assert_eq!(found.lines, SEARCH_LINES_MAX);
    assert!(found.cut);

    assert_eq!(find_text(&search, "", true, cx), Err(SearchRefusal::Query));
    let phase = search.read_with(cx, |search, _| search.snapshot().phase.clone());
    assert_eq!(phase, SearchPhase::Refused(SearchRefusal::Query));
    drop(services);
    scratch.finish();
}

/// An open document is searched in the editor's text, and the result is `낡음` once the
/// document changes; it is not run again by itself (the same result stays). Catches the saved
/// bytes searched for an open document, a result that stays `현재` after an edit, a search run
/// again silently.
#[gpui::test]
fn an_edit_makes_the_result_stale_and_nothing_runs_again(cx: &mut TestAppContext) {
    let scratch = Scratch::new("search-stale");
    let root = scratch.root().join("project");
    let file = scratch.write(&["project", "a.hbt"], b"test A\n  wait 1 s\n");
    let services = services(&scratch, &root, cx);
    let search = search_of(&services, cx);
    let id = open(&services, &file, cx);
    append(&services, id, "# needle\n", cx);
    assert_eq!(find_text(&search, "needle", true, cx), Ok(()));
    let first = report(&search, cx);
    assert_eq!(lines(&first).len(), 1);
    assert!(matches!(first.files[0].source, SearchText::Editor { .. }));
    let freshness = search.read_with(cx, |search, _| search.snapshot().freshness);
    assert_eq!(freshness, Some(Freshness::Current));
    append(&services, id, "# more\n", cx);
    let after = search.read_with(cx, |search, _| search.snapshot());
    assert_eq!(after.freshness, Some(Freshness::Stale));
    assert!(
        after
            .report
            .as_ref()
            .is_some_and(|report| Arc::ptr_eq(report, &first))
    );
    assert_eq!(after.phase, SearchPhase::Idle);
    drop(services);
    scratch.finish();
}

/// The regression project of the generality review, copied, with a test file of its own that
/// declares a group `shutdown` too.
fn multi_profile(scratch: &Scratch) -> PathBuf {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    let project = copy_folder(scratch, &fixture, "project");
    scratch.write(
        &["project", "tests", "own.hbt"],
        b"uses supply main\ngroup shutdown\n  wait 1 s\ntest Own\n  call shutdown\n",
    );
    project
}

fn set_profile(services: &Services, dut: &Path, cx: &mut TestAppContext) {
    services.context.update(cx, |context, cx| {
        context.set(Some(Arc::from(dut)), None, None, cx);
    });
    cx.run_until_parked();
}

fn read(path: &Path) -> Arc<TextDocument> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("{}: {error}", path.display()),
    };
    match TextDocument::parse(&bytes) {
        Ok(text) => Arc::new(text),
        Err(error) => panic!("{error:?}"),
    }
}

/// The offset of the `n`th (from 0) `needle` in `text`.
fn offset_of(text: &TextDocument, needle: &str, n: usize) -> usize {
    match text.as_str().match_indices(needle).nth(n) {
        Some((at, _)) => at,
        None => panic!("no {needle} {n}"),
    }
}

/// 「쓰는 곳 찾기」: the uses of `commands/common.hbt`'s `shutdown` are the `call shutdown` lines
/// the binding resolves to it, in every test file the project check checks; the file whose own
/// group of that name its call resolves to has no use, and no `group` line is a use. Catches a
/// search by letters (the other `shutdown`), a declaration listed as a use, a file left out.
#[gpui::test]
fn find_references_lists_the_lines_the_binding_joins(cx: &mut TestAppContext) {
    let scratch = Scratch::new("search-references");
    let project = multi_profile(&scratch);
    let services = services(&scratch, &project, cx);
    set_profile(&services, &project.join("duts").join("nova_a.dut.toml"), cx);
    let search = search_of(&services, cx);
    let all_boards = project.join("tests").join("all_boards.hbt");
    let text = read(&all_boards);
    let offset = offset_of(&text, "call shutdown", 0) + "call ".len() + 2;
    let asked = search.update(cx, |search, cx| {
        search.find_references(Arc::from(all_boards.as_path()), text, offset, cx)
    });
    assert_eq!(asked, Ok(()));
    cx.run_until_parked();
    let found = report(&search, cx);
    assert_eq!(
        found.query,
        SearchQuery::References {
            kind: NameKind::Group,
            name: Arc::from("shutdown")
        }
    );
    let found_lines = lines(&found);
    assert!(!found_lines.is_empty());
    for (file, _, line, ranges) in &found_lines {
        assert!(
            line.trim_start().starts_with("call shutdown"),
            "{file}: {line}"
        );
        assert_eq!(ranges, &["shutdown".to_owned()]);
        assert_ne!(file, "tests/own.hbt");
        assert!(file.starts_with("tests/"), "{file}");
    }
    let files: Vec<&str> = found_lines.iter().map(|(file, ..)| file.as_str()).collect();
    assert!(files.contains(&"tests/all_boards.hbt"), "{files:?}");
    assert!(files.contains(&"tests/nova_can.hbt"), "{files:?}");

    // An edit of a file the search read makes the result `낡음`; nothing runs again.
    let nova_can = open(&services, &project.join("tests").join("nova_can.hbt"), cx);
    let before = report(&search, cx);
    append(
        &services,
        nova_can,
        "# edited
",
        cx,
    );
    let after = search.read_with(cx, |search, _| search.snapshot());
    assert_eq!(after.freshness, Some(Freshness::Stale));
    assert!(
        after
            .report
            .as_ref()
            .is_some_and(|report| Arc::ptr_eq(report, &before))
    );
    assert_eq!(after.phase, SearchPhase::Idle);

    // From the file with its own `shutdown`: only its own call.
    let own = project.join("tests").join("own.hbt");
    let text = read(&own);
    let offset = offset_of(&text, "shutdown", 1);
    let asked = search.update(cx, |search, cx| {
        search.find_references(Arc::from(own.as_path()), text, offset, cx)
    });
    assert_eq!(asked, Ok(()));
    cx.run_until_parked();
    assert_eq!(
        lines(&report(&search, cx)),
        [(
            "tests/own.hbt".to_owned(),
            5,
            "  call shutdown".to_owned(),
            vec!["shutdown".to_owned()]
        )]
    );

    // A caret on a keyword has no uses to find: the search refuses, nothing is made.
    let text = read(&own);
    let asked = search.update(cx, |search, cx| {
        search.find_references(Arc::from(own.as_path()), text, 0, cx)
    });
    assert_eq!(asked, Ok(()));
    cx.run_until_parked();
    let phase = search.read_with(cx, |search, _| search.snapshot().phase.clone());
    assert_eq!(phase, SearchPhase::Refused(SearchRefusal::NoName));
    drop(services);
    scratch.finish();
}

/// Asks for the declaration at `offset` of the open document `id` and gives the answer.
fn declaration(
    services: &Services,
    id: DocumentId,
    offset: usize,
    cx: &mut TestAppContext,
) -> Declaration {
    let events: Recorder<AnalysisEvent> = Recorder::new(&services.analysis, cx);
    let revision = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id))
        .map(|snapshot| snapshot.revision);
    let Some(revision) = revision else {
        panic!("the document is open");
    };
    let asked = services.analysis.update(cx, |analysis, cx| {
        analysis.declaration(id, revision, offset, cx)
    });
    let request = match asked {
        Ok(request) => request,
        Err(error) => panic!("{error:?}"),
    };
    cx.run_until_parked();
    let answers: Vec<_> = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Declaration(answer) if answer.request == request => Some(answer),
            _ => None,
        })
        .collect();
    assert_eq!(answers.len(), 1, "one answer");
    answers[0].declaration.clone()
}

/// The line (from 1) and the path of a found declaration.
fn found(declaration: &Declaration) -> (PathBuf, u32, String) {
    match declaration {
        Declaration::Found { place, .. } => {
            let line = place.text.lines()[place.line as usize - 1].content;
            (
                place.path.to_path_buf(),
                place.line,
                place.text.as_str()[line.start..line.end].to_owned(),
            )
        }
        other => panic!("not found: {other:?}"),
    }
}

/// 「선언으로 가기」 in the open test file: a call goes to the group line of the imported command
/// file, `dut.boot` to the profile's procedure file, a role to its `[role.…]` line in the profile
/// that wrote it (nova_a extends nova_base: the ancestor's line), a `$dut.` value to the key of
/// the ancestor's file, and a keyword has no declaration. Without a profile a role is
/// `NeedsProfile`. Catches a place in the leaf for an inherited item, a role resolved without a
/// profile, a keyword given a place.
#[gpui::test]
fn go_to_declaration_follows_the_binding_and_the_profile_chain(cx: &mut TestAppContext) {
    let scratch = Scratch::new("declaration");
    let project = multi_profile(&scratch);
    let services = services(&scratch, &project, cx);
    let all_boards = project.join("tests").join("all_boards.hbt");
    let id = open(&services, &all_boards, cx);
    let text = read(&all_boards);

    let role = offset_of(&text, "main.current", 0);
    assert!(matches!(
        declaration(&services, id, role, cx),
        Declaration::NeedsProfile {
            kind: NameKind::Role,
            ..
        }
    ));

    set_profile(&services, &project.join("duts").join("nova_a.dut.toml"), cx);
    let call = offset_of(&text, "call shutdown", 0) + "call ".len();
    let (path, line, written) = found(&declaration(&services, id, call, cx));
    assert!(path.ends_with("commands/common.hbt"), "{}", path.display());
    assert_eq!((line, written.as_str()), (1, "group shutdown"));

    let boot = offset_of(&text, "call dut.boot", 0) + "call dut.".len();
    let (path, _, written) = found(&declaration(&services, id, boot, cx));
    assert!(path.ends_with("duts/nova.proc.hbt"), "{}", path.display());
    assert_eq!(written, "group boot");

    let (path, _, written) = found(&declaration(&services, id, role, cx));
    assert!(
        path.ends_with("duts/nova_base.dut.toml"),
        "{}",
        path.display()
    );
    assert_eq!(written, "[role.main]");

    let value = offset_of(&text, "$dut.var.idle_lo", 0) + "$dut.var.".len();
    let (path, _, written) = found(&declaration(&services, id, value, cx));
    assert!(
        path.ends_with("duts/nova_base.dut.toml"),
        "{}",
        path.display()
    );
    assert!(written.starts_with("idle_lo"), "{written}");

    let keyword = offset_of(&text, "wait 300 ms", 0) + 1;
    assert_eq!(
        declaration(&services, id, keyword, cx),
        Declaration::NoDeclaration
    );
    drop(services);
    scratch.finish();
}

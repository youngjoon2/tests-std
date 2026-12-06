//! Package FX-PRJ (FR-UXA-45, FR-GAP-19): the project section of the panel. On request it shows
//! every test file of the example project, each with the text it was checked in, apart from the
//! open documents' live rows; its header says the scope and the input generations; a change of
//! the context makes it `낡음` without clearing it or checking again; a finding's row asks for its
//! line in the text it was checked in, and a line that could not be reached is said.

use super::frame;
use crate::support::Harness;
use gpui::{Entity, Focusable, TestAppContext};
use hbs_schema::language::LocalizedText;
use hbs_text::{ByteRange, Patch, TextDocument};
use hbs_ui::UiAppearance;
use hbs_view_problems::{
    CHECK_PROJECT, LayerRecord, ProblemsScope, ProblemsServices, ProblemsView, create_problems,
    over_limit_text_in, project_generations_in, project_header_in, project_refusal_text_in,
};
use hbs_workspace::{
    CheckLayer, CheckedText, EditMerge, Freshness, IoFailure, LayerReason, NavLineEvent,
    ProjectCheckKey, ProjectCheckPhase, ProjectCheckRefusal, Target,
};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

/// The example project with `tests/suite.hbt` open and its text replaced, unsaved, by the
/// analysis fixture's text (a `window-not-attached` warning on line 5).
pub(super) fn open_suite(cx: &mut TestAppContext) -> Harness<ProblemsView> {
    open_suite_looking(cx).0
}

/// [`open_suite`] with the window's look, whose language a test changes.
fn open_suite_looking(cx: &mut TestAppContext) -> (Harness<ProblemsView>, Entity<UiAppearance>) {
    let look: Rc<RefCell<Option<Entity<UiAppearance>>>> = Rc::default();
    let kept = look.clone();
    let mut h = Harness::open(cx, &["tests/suite.hbt"], move |_, s, a, w, c| {
        *kept.borrow_mut() = Some(a.clone());
        create_problems(
            ProblemsServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    });
    let id = h.ids[0];
    let documents = h.services.documents.clone();
    h.cx.update(|_, cx| {
        let Some(snapshot) = documents.read(cx).snapshot(id) else {
            panic!("suite.hbt is open");
        };
        let replaced = documents.update(cx, |d, cx| {
            d.edit(
                id,
                snapshot.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: snapshot.text.as_bytes().len(),
                    },
                    text: hbs_workspace::fixtures::ANALYSIS_TEXT.to_owned(),
                }],
                EditMerge::NewStep,
                cx,
            )
        });
        assert!(replaced.is_ok(), "{replaced:?}");
    });
    h.draw();
    let Some(look) = look.borrow_mut().take() else {
        panic!("the panel was made with a look");
    };
    (h, look)
}

/// The pair a refused line answer carries: the record has no such line.
fn no_such_line() -> LocalizedText {
    LocalizedText {
        english: "The record has no such line".to_owned(),
        korean: "기록에 해당 줄이 없음".to_owned(),
    }
}

/// A line request the navigator was asked: the path, the text the line is in, the line.
type LineAsked = (Arc<Path>, Arc<TextDocument>, u32);

/// The name of `path` relative to the example's `tests` or `commands` folder.
fn tail(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .rev()
        .take(2)
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    format!("{}/{}", parts[1], parts[0])
}

/// The section shows nothing but its header before a check; the check's answer is every test
/// file of the example, the open one in the editor's text with its live finding and the others
/// in their saved bytes, with the scope and the input generations in the header and `현재`. The
/// open documents' rows hold the open file alone. A DUT profile chosen afterwards makes the
/// report `낡음`; it is kept and not checked again. Catches: open files only (FR-UXA-45), the
/// project's rows mixed into the open documents', an open file checked in its saved bytes, a
/// stale report shown current, cleared or run again by itself.
#[gpui::test]
fn the_project_section_shows_the_report_apart_from_the_open_documents(cx: &mut TestAppContext) {
    let mut h = open_suite(cx);
    let suite = h.ids[0];
    let before = frame(&mut h).project;
    assert_eq!(before.header.as_ref(), "프로젝트");
    assert_eq!(
        (before.files, before.generations, before.freshness),
        (None, None, None)
    );
    assert_eq!(before.phase, ProjectCheckPhase::Idle);
    assert_eq!(frame(&mut h).scope, ProblemsScope::OpenDocuments);
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    let running = frame(&mut h);
    assert_eq!(running.scope, ProblemsScope::Project);
    let running = running.project;
    assert_eq!(running.phase, ProjectCheckPhase::Running);
    assert_eq!(running.message.as_deref(), Some("찾는 중"));
    assert_eq!(running.message_icon, Some(hbs_ui::icons::Icon::Search));
    h.draw();
    let shown = frame(&mut h);
    let project = shown.project.clone();
    assert_eq!(project.header.as_ref(), "프로젝트 · 파일 9개");
    assert!(
        shown.painted.is_empty(),
        "the open documents' rows are not shown"
    );
    assert!(!project.painted.is_empty());
    super::assert_layer_alignment(&mut h, &project.painted);
    assert!(
        project
            .generations
            .as_deref()
            .is_some_and(|g| g.starts_with("검사한 때 입력 세대 ") && g.contains(" · 문맥 세대 ")),
        "{:?}",
        project.generations
    );
    assert_eq!(project.freshness, Some(Freshness::Current));
    assert_eq!(project.message, None);
    let Some(files) = project.files.clone() else {
        panic!("the report's files");
    };
    assert_eq!(
        files.iter().map(|f| tail(&f.path)).collect::<Vec<_>>(),
        [
            "commands/power.hbt",
            "tests/boot.hbt",
            "tests/pair_a.hbt",
            "tests/pair_b.hbt",
            "tests/s1_boot.hbt",
            "tests/s2_flash.hbt",
            "tests/s3_cycle.hbt",
            "tests/stream_faults.hbt",
            "tests/suite.hbt",
        ]
    );
    for file in files.iter() {
        let editor =
            matches!(file.source, CheckedText::Editor { document, .. } if document == suite);
        assert_eq!(
            editor,
            tail(&file.path) == "tests/suite.hbt",
            "{:?}",
            file.path
        );
        let Some(layers) = &file.layers else {
            panic!("{:?} was read", file.path);
        };
        assert!(matches!(
            layers[CheckLayer::Bench.index()],
            LayerRecord::Unavailable {
                reason: LayerReason::NoDutProfile,
                freshness: Freshness::Current
            }
        ));
    }
    let suite_rows = &files[8].rows;
    assert!(
        suite_rows
            .iter()
            .any(|r| r.kind.as_ref() == "window-not-attached" && r.line == 5),
        "{suite_rows:?}"
    );
    // The open documents' rows: the open file alone.
    let open = shown.files.unwrap_or_default();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].document, suite);
    let painted: Vec<(String, Option<String>)> = project
        .painted
        .iter()
        .map(|r| {
            (
                r.label.as_deref().unwrap_or_default().to_owned(),
                r.detail.as_deref().map(str::to_owned),
            )
        })
        .collect();
    assert!(
        painted
            .iter()
            .any(|(label, detail)| label.ends_with("power.hbt")
                && detail.as_deref() == Some("디스크의 파일")),
        "{painted:?}"
    );
    assert!(
        painted
            .iter()
            .any(|(label, _)| label == "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)"),
        "{painted:?}"
    );
    // J81 1: a current layer's summary shows no freshness word (`ux.md` 3: the panel's current
    // layer leaves out `현재` and its icon), as in the open documents' rows. Catches the
    // ` · 현재` after the counts of before package FU3-FIX-B.
    let summaries: Vec<&String> = painted
        .iter()
        .map(|(label, _)| label)
        .filter(|label| label.starts_with("텍스트: ") || label.starts_with("레지스트리: "))
        .collect();
    assert!(!summaries.is_empty(), "{painted:?}");
    assert!(
        summaries
            .iter()
            .all(|label| !label.contains("현재") && label.contains("문제 ")),
        "{summaries:?}"
    );
    // A profile chosen after the check.
    let profile: Arc<Path> = {
        let Some(path) = files[1].path.parent().and_then(Path::parent) else {
            panic!("the example's folder");
        };
        Arc::from(path.join("duts").join("ecu_a.dut.toml").as_path())
    };
    let context = h.services.context.clone();
    h.cx.update(|_, cx| {
        context.update(cx, |c, cx| {
            c.set(Some(profile), None, Some(Target::Simulation), cx)
        })
    });
    h.draw();
    let stale = frame(&mut h).project;
    assert_eq!(stale.freshness, Some(Freshness::Stale));
    assert_eq!(stale.phase, ProjectCheckPhase::Idle);
    assert_eq!(stale.generations, project.generations, "the same report");
    let Some(kept) = stale.files else {
        panic!("the stale report is kept");
    };
    assert_eq!(kept.len(), 9);
    assert!(kept.iter().all(|f| f.freshness == Freshness::Stale));
    assert!(
        stale
            .painted
            .iter()
            .filter(|r| r.depth == 1 && r.label.as_deref().is_some_and(|l| l.contains(": ")))
            .all(|r| r.label.as_deref().is_some_and(|l| l.ends_with("낡음"))
                || r.detail.as_deref().is_some_and(|d| d.ends_with("낡음"))),
        "{:?}",
        stale.painted
    );
    // Back to the open documents: their live rows, the project's hidden.
    h.update(|v, w, cx| v.set_scope(ProblemsScope::OpenDocuments, w, cx));
    h.draw();
    let back = frame(&mut h);
    assert_eq!(back.scope, ProblemsScope::OpenDocuments);
    assert!(
        back.files
            .as_ref()
            .is_some_and(|files| files
                .iter()
                .flat_map(|f| f.rows.iter())
                .any(|finding| finding.kind.as_ref() == "window-not-attached"
                    && back.painted.iter().any(|r| r.detail.as_deref()
                        == Some(format!("{}:{}", finding.line, finding.column).as_str())
                        && r.label.as_deref() == Some(finding.message.as_ref())))),
        "{:?}",
        back.painted
    );
    assert!(back.project.painted.is_empty());
}

/// Enter on a finding's row of the project section asks the navigator for that line in the text
/// the file was checked in (the assembly opens the file and finds the line in the text it
/// holds), and the answer that the line could not be reached is the section's line. Catches: a
/// row that goes nowhere, a request made with the bytes on disk of a file checked in its editor
/// text, a refusal not shown.
#[gpui::test]
fn a_project_finding_asks_for_its_line_in_the_text_it_was_checked_in(cx: &mut TestAppContext) {
    let mut h = open_suite(cx);
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    h.draw();
    let project = frame(&mut h).project;
    let Some(files) = project.files else {
        panic!("the report's files");
    };
    let row = files[8]
        .rows
        .iter()
        .position(|r| r.kind.as_ref() == "window-not-attached")
        .unwrap_or_else(|| panic!("{:?}", files[8].rows));
    let requests: Rc<RefCell<Vec<LineAsked>>> = Rc::default();
    let numbers = Rc::new(RefCell::new(Vec::new()));
    let (sink, number_sink) = (requests.clone(), numbers.clone());
    let navigator = h.services.navigator.clone();
    let _keep = h.cx.update(|_, cx| {
        cx.subscribe(&navigator, move |_, event: &NavLineEvent, _| {
            if let NavLineEvent::Requested {
                number,
                path,
                recorded,
                line,
            } = event
            {
                sink.borrow_mut()
                    .push((path.clone(), recorded.clone(), *line));
                number_sink.borrow_mut().push(*number);
            }
        })
    });
    let tree = h.update(|v, _, _| v.project_tree());
    h.cx.update(|window, cx| {
        let focus = tree.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        let selected = tree.update(cx, |t, cx| {
            t.select(&format!("project:8:finding:{row}"), cx)
        });
        assert_eq!(selected, Ok(()));
    });
    h.draw();
    let selected = frame(&mut h)
        .project
        .painted
        .into_iter()
        .find(|r| r.selected)
        .expect("selected project finding");
    let finding = &files[8].rows[row];
    assert_eq!(selected.label.as_deref(), Some(finding.message.as_ref()));
    let place = format!("{}:{}", finding.line, finding.column);
    assert_eq!(selected.detail.as_deref(), Some(place.as_str()));
    let pos =
        h.cx.debug_bounds(Box::leak(
            format!("tree-detail-{}", selected.index).into_boxed_str(),
        ))
        .unwrap();
    let body =
        h.cx.debug_bounds(Box::leak(
            format!("tree-label-{}", selected.index).into_boxed_str(),
        ))
        .unwrap();
    assert!((pos.size.width - gpui::px(52.)).abs() <= gpui::px(1.) && pos.right() < body.left());
    h.cx.simulate_keystrokes("enter");
    h.draw();
    let editor = h.cx.update(|_, cx| {
        h.services
            .documents
            .read(cx)
            .snapshot(h.ids[0])
            .map(|s| s.text.clone())
    });
    {
        let asked = requests.borrow();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].0, files[8].path);
        assert_eq!(Some(&asked[0].1), editor.as_ref());
        assert_eq!(asked[0].2, 5);
    }
    let Some(number) = numbers.borrow().first().copied() else {
        panic!("a request was made");
    };
    h.cx.update(|_, cx| {
        navigator.update(cx, |n, cx| n.answer_line(number, Err(no_such_line()), cx))
    });
    h.draw();
    let answered = frame(&mut h).project;
    assert_eq!(answered.message.as_deref(), Some("기록에 해당 줄이 없음"));
    assert_eq!(answered.message_icon, Some(hbs_ui::icons::Icon::Warning));
}

/// Why a project finding's line could not be reached stays the section's line after the
/// window's language changes, and is then said in the new language (review I9, ACC-7.25).
/// Catches the answer's reason kept as the text of the language of the moment it came (the
/// Korean line still shown in English), and the language observer's remaking of the rows wiping
/// it.
#[gpui::test]
fn an_unreached_project_line_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let (mut h, look) = open_suite_looking(cx);
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    h.draw();
    let Some(files) = frame(&mut h).project.files else {
        panic!("the report's files");
    };
    let row = files[8]
        .rows
        .iter()
        .position(|r| r.kind.as_ref() == "window-not-attached")
        .unwrap_or_else(|| panic!("{:?}", files[8].rows));
    let numbers = Rc::new(RefCell::new(Vec::new()));
    let sink = numbers.clone();
    let navigator = h.services.navigator.clone();
    let _keep = h.cx.update(|_, cx| {
        cx.subscribe(&navigator, move |_, event: &NavLineEvent, _| {
            if let NavLineEvent::Requested { number, .. } = event {
                sink.borrow_mut().push(*number);
            }
        })
    });
    assert_eq!(h.update(|v, _, cx| v.go_to_project(8, row, cx)), Ok(()));
    let Some(number) = numbers.borrow().first().copied() else {
        panic!("a request was made");
    };
    h.cx.update(|_, cx| {
        navigator.update(cx, |n, cx| n.answer_line(number, Err(no_such_line()), cx))
    });
    h.draw();
    assert_eq!(
        frame(&mut h).project.message.as_deref(),
        Some("기록에 해당 줄이 없음")
    );
    h.cx.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    h.draw();
    let shown = frame(&mut h).project;
    assert_eq!(
        shown.message.as_deref(),
        Some("The record has no such line")
    );
    assert_eq!(shown.message_icon, Some(hbs_ui::icons::Icon::Warning));
    assert!(
        h.cx.debug_bounds(Box::leak(
            hbs_ui::text_selector("The record has no such line").into_boxed_str()
        ))
        .is_some()
    );
    assert!(
        h.cx.debug_bounds(Box::leak(
            hbs_ui::text_selector("기록에 해당 줄이 없음").into_boxed_str()
        ))
        .is_none()
    );
}

/// The section's new labels in both languages (`ux.md` 3: the state words are the declared
/// ones; the rest are labels), each named by the contract (`hbs_view_problems.md` 1.1).
/// Catches a label left in one language, or one the contract does not name.
#[test]
fn the_project_section_words_are_in_both_languages() {
    use hbs_ui::UiLanguage::{English, Korean};
    const CONTRACT: &str = include_str!("../../../../docs/interfaces/hbs_view_problems.md");
    for (english, korean) in [
        CHECK_PROJECT,
        hbs_view_problems::PROJECT,
        hbs_view_problems::CHECKED_EDITOR,
        hbs_view_problems::CHECKED_DISK,
        hbs_view_problems::PROJECT_NO_TEST_FILES,
    ] {
        for word in [english, korean] {
            assert!(CONTRACT.contains(&format!("`{word}`")), "{word}");
        }
    }
    assert_eq!(CHECK_PROJECT, ("Check project", "프로젝트 검사"));
    assert_eq!(project_header_in(English, None), "Project");
    assert_eq!(project_header_in(Korean, Some(3)), "프로젝트 · 파일 3개");
    assert_eq!(project_header_in(English, Some(3)), "Project · 3 files");
    let key = ProjectCheckKey {
        inputs: 4,
        registry: None,
        context: 2,
    };
    assert_eq!(
        project_generations_in(Korean, &key),
        "검사한 때 입력 세대 4 · 레지스트리 없음 · 문맥 세대 2"
    );
    assert_eq!(
        project_generations_in(English, &key),
        "Checked at input generation 4 · no registry · context generation 2"
    );
    assert_eq!(
        over_limit_text_in(Korean, 500, 7),
        "테스트 파일이 상한 500개를 넘음: 검사하지 않은 파일 7개"
    );
    assert_eq!(
        over_limit_text_in(English, 500, 7),
        "More test files than the limit of 500: 7 files not checked"
    );
    assert_eq!(
        project_refusal_text_in(Korean, &ProjectCheckRefusal::Scanning),
        "쓸 수 없음(폴더를 훑는 중)"
    );
    assert_eq!(
        project_refusal_text_in(English, &ProjectCheckRefusal::NoFolder),
        "Unavailable (no folder open)"
    );
    let failure = IoFailure {
        kind: std::io::ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: "denied".to_owned(),
    };
    assert_eq!(
        project_refusal_text_in(Korean, &ProjectCheckRefusal::FolderUnreadable(failure)),
        "쓸 수 없음(폴더를 읽지 못함: 운영체제 원문: denied)"
    );
}

//! Numbered result navigation through the real document service and the windowless shell.
use super::{caret, line_id, line_start, open, shell, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};
use gpui::TestAppContext;
use hbs_text::{LineId, TextDocument};
use hbs_workspace::{DocumentId, NavLineEvent, NavRequestId, NavTarget, OpenError};
use std::{path::Path, sync::Arc};

type Answer = Result<(DocumentId, LineId), hbs_schema::language::LocalizedText>;
fn recorded(text: &str) -> Arc<TextDocument> {
    Arc::new(TextDocument::parse(text.as_bytes()).unwrap())
}
fn answer(events: &[NavLineEvent], number: NavRequestId) -> Answer {
    let mut matching = events.iter().filter_map(|e| match e {
        NavLineEvent::Answered { number: id, result } if *id == number => Some(result.clone()),
        _ => None,
    });
    let result = matching.next().expect("missing numbered answer");
    assert!(matching.next().is_none(), "the request answered twice");
    result
}
fn request(h: &mut AppHarness, path: &Path, old: Arc<TextDocument>, line: u32) -> Answer {
    let nav = h.read(|app, _| app.models().navigator().clone());
    let replies = h.record::<_, NavLineEvent>(&nav);
    let number = nav.update(&mut h.cx, |nav, cx| {
        nav.request_line(Arc::from(path), old, line, cx)
    });
    h.settle();
    answer(&replies.take(), number)
}
#[gpui::test]
fn a_recorded_path_with_a_parent_segment_reveals_the_existing_source_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("result-path-alias");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let original = scratch.project_path("target.hbt");
    scratch.write(&original, b"# inserted\n# first\n# destination\n");
    scratch.write(&scratch.project_path("sub/anchor.txt"), b"");
    let doc = open(&mut h, &scratch, "target.hbt", NavTarget::Start);
    let tab = h.read(|a, _| a.tab_of(doc).unwrap());
    super::run_title(&mut h, "보기: 단계");
    let shell = shell(&h);
    assert_eq!(
        h.cx.read(|cx| shell.read(cx).subview(&tab)),
        hbs_shell::SubviewId::new(hbstudio::SUBVIEW_STEPS)
    );
    let alias = scratch.project_path("sub/../target.hbt");
    assert_ne!(alias, original);
    let expected = line_id(&text(&h, doc), 3);
    assert_eq!(
        request(&mut h, &alias, recorded("# first\n# destination\n"), 2),
        Ok((doc, expected))
    );
    h.cx.read(|cx| {
        let s = shell.read(cx);
        assert_eq!(s.tabs().len(), 1);
        assert_eq!(s.active_tab(), Some(tab.clone()));
        assert_eq!(
            s.subview(&tab),
            hbs_shell::SubviewId::new(hbstudio::SUBVIEW_SOURCE)
        );
    });
    assert_eq!(caret(&h, doc), line_start(&text(&h, doc), 3));
    scratch.finish();
}
#[gpui::test]
fn simultaneous_line_requests_keep_their_numbers_and_the_latest_caret(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("result-overlap");
    let mut h = start_scenario(cx, &scratch, None);
    for name in ["one.hbt", "two.hbt"] {
        scratch.write(&scratch.project_path(name), b"# first\n# second\n");
    }
    let first = open(&mut h, &scratch, "one.hbt", NavTarget::Start);
    let second = open(&mut h, &scratch, "two.hbt", NavTarget::Start);
    let nav = h.read(|app, _| app.models().navigator().clone());
    let replies = h.record::<_, NavLineEvent>(&nav);
    let old = recorded("# first\n# second\n");
    let (a, b) = nav.update(&mut h.cx, |nav, cx| {
        let a = nav.request_line(scratch.project_path("one.hbt").into(), old.clone(), 2, cx);
        let b = nav.request_line(scratch.project_path("two.hbt").into(), old, 2, cx);
        (a, b)
    });
    h.settle();
    let answers = replies.take();
    assert_ne!(a, b);
    // The window's language is the default, English (ADR 0037 A.2).
    assert_eq!(
        answer(&answers, a).unwrap_err().english,
        "A newer navigation request exists"
    );
    assert_eq!(
        answer(&answers, b),
        Ok((second, line_id(&text(&h, second), 2)))
    );
    assert_eq!(caret(&h, first), line_start(&text(&h, first), 1));
    assert_eq!(caret(&h, second), line_start(&text(&h, second), 2));
    assert_eq!(
        h.cx.read(|cx| shell(&h).read(cx).active_tab()),
        h.read(|a, _| a.tab_of(second))
    );
    scratch.finish();
}
#[gpui::test]
fn an_unrelated_document_open_cannot_answer_the_recorded_request(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("result-unrelated-open");
    let mut h = start_scenario(cx, &scratch, None);
    let wanted = scratch.project_path("wanted.hbt");
    let other = scratch.project_path("other.hbt");
    scratch.write(&wanted, b"# first\n# second\n");
    scratch.write(&other, b"# unrelated\n");
    let (nav, docs) = h.read(|a, _| {
        (
            a.models().navigator().clone(),
            a.models().documents().clone(),
        )
    });
    let replies = h.record::<_, NavLineEvent>(&nav);
    let opens = h.record::<_, hbs_workspace::DocumentEvent>(&docs);
    let (number, unrelated) = h.cx.update(|cx| {
        let number = nav.update(cx, |n, cx| {
            n.request_line(
                wanted.as_path().into(),
                recorded("# first\n# second\n"),
                2,
                cx,
            )
        });
        let other = docs.update(cx, |d, cx| d.open(&other, cx)).unwrap();
        (number, other)
    });
    h.settle();
    let doc = super::document_at(&h, &wanted);
    let other_id = super::document_at(&h, &other);
    assert_ne!(doc, other_id);
    assert!(opens.take().iter().any(|event|matches!(event,hbs_workspace::DocumentEvent::Opened{request,id} if *request==unrelated && *id==other_id)));
    assert_eq!(
        answer(&replies.take(), number),
        Ok((doc, line_id(&text(&h, doc), 2)))
    );
    assert_eq!(caret(&h, doc), line_start(&text(&h, doc), 2));
    scratch.finish();
}
#[gpui::test]
fn recorded_navigation_answers_with_the_open_gone_and_comparison_causes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("result-causes");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let relative = Path::new("relative.hbt");
    assert_eq!(
        request(&mut h, relative, recorded("x"), 1)
            .unwrap_err()
            .korean,
        crate::support::korean::open_failed_text(relative, &OpenError::NotAbsolute)
    );
    let missing = scratch.project_path("missing.hbt");
    let documents = h.read(|app, _| app.models().documents().clone());
    let opens = h.record::<_, hbs_workspace::DocumentEvent>(&documents);
    let failed = request(&mut h, &missing, recorded("x"), 1).unwrap_err();
    let source = opens
        .take()
        .into_iter()
        .find_map(|e| match e {
            hbs_workspace::DocumentEvent::OpenFailed { path, error, .. } => {
                Some(crate::support::korean::open_failed_text(&path, &error))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(failed.korean, source);
    let path = scratch.project_path("changed.hbt");
    scratch.write(&path, b"kept\n");
    assert_eq!(
        request(&mut h, &path, recorded("gone\nkept\n"), 1)
            .unwrap_err()
            .korean,
        "사라짐"
    );
    assert_eq!(
        request(&mut h, &path, recorded("kept\n"), 0)
            .unwrap_err()
            .korean,
        "기록에 해당 줄이 없음"
    );
    let limit_path = scratch.project_path("large.hbt");
    scratch.write(&limit_path, "a\n".repeat(2049).as_bytes());
    let limit = request(&mut h, &limit_path, recorded(&"b\n".repeat(2049)), 1).unwrap_err();
    assert!(
        limit.korean.starts_with("쓸 수 없음(비교 한도)"),
        "{limit:?}"
    );
    scratch.finish();
}

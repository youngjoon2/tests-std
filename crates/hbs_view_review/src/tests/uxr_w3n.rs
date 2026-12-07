//! Package UXR-W3N (ADR 0072 decision 3, `hbs_view_review.md` 「계약 변경 UXR-C4」, ACC-7.48):
//! the selection that follows the answers, the list line with its lines and its first mark, [원문
//! 줄로 가기] and the question of [모두 거절].
use super::*;

/// The base of the hand review: three steps, one changed line each.
const BASE: &[u8] =
    b"test Example\n  step A\n    wait 1 s\n  step B\n    wait 2 s\n  step C\n    wait 3 s\n";
/// The proposal: each step's line changed (three fragments); the second one weakens an observer
/// and energizes (two marks), and step C gets a line inserted after its own.
const TARGET: &[u8] = b"test Example\n  step A\n    wait 5 s\n  step B\n    wait 6 s\n  step C\n    wait 3 s\n    wait 7 s\n";

/// A model whose review is the hand proposal of `target` over [`BASE`] for the attachment 1
/// (`example.hbt`), and a review panel over it in a window, in Korean.
fn review_of(
    target: &'static [u8],
) -> (
    TestAppContext,
    Entity<Assist>,
    Entity<ReviewPanel>,
    VisualTestContext,
) {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        install_keymap(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let model = app.new(Assist::new);
    let review = review_snapshot(1, "example.hbt", target);
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE\peer.exe").into()),
            codex: Err(()),
            copilot: Err(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        a.opened(&t, cx);
        let turn = a.begin_prompt("review".into(), cx).unwrap();
        assert!(a.finish_reviewed_turn(&turn, &acp::StopReason::EndTurn, review, cx));
    });
    let m = model.clone();
    let window = app.open_window(size(px(620.), px(720.)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        ReviewPanel::new(m, appearance, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let cx = VisualTestContext::from_window(window.into(), &app);
    (app, model, panel, cx)
}

/// The review of the one file `name` (attachment `id`) whose base is [`BASE`] and whose proposal
/// is `target`; the fragment that writes `wait 6 s` has two risks.
fn review_snapshot(id: u64, name: &str, target: &'static [u8]) -> ReviewSnapshot {
    let base = TextBuffer::new(TextDocument::parse(BASE).unwrap());
    let doc = ReviewedDocument::prepare(
        Proposal {
            id: AttachmentId(id),
            base_revision: base.revision(),
            base: base.snapshot(),
            target: Arc::new(TextDocument::parse(target).unwrap()),
        },
        ReviewKind::Script,
        |text| {
            let mut result = Assessment::default();
            if text.as_bytes().windows(8).any(|s| s == b"wait 6 s") {
                for kind in [ImpactKind::Observer, ImpactKind::Energize] {
                    result.risks.push(Impact {
                        kind,
                        subject: "example".into(),
                        before: None,
                        after: None,
                    });
                }
            }
            Ok(result)
        },
    )
    .unwrap();
    ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(id),
        name: name.to_owned().into(),
        comparison: Ok(doc),
    }])
}

fn selected(panel: &Entity<ReviewPanel>, cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|_, cx| panel.read(cx).list.read(cx).selected())
}

/// What a panel emitted, in order.
type Seen<T> = Rc<RefCell<Vec<T>>>;

fn actions_of(
    panel: &Entity<ReviewPanel>,
    cx: &mut VisualTestContext,
) -> (Seen<ReviewAction>, Seen<ReviewPrompt>) {
    let actions = Rc::new(RefCell::new(Vec::new()));
    let prompts = Rc::new(RefCell::new(Vec::new()));
    cx.update(|_, cx| {
        let (seen, asked) = (actions.clone(), prompts.clone());
        panel.update(cx, |_, cx| {
            cx.subscribe(panel, move |_, _, e: &ReviewAction, _| {
                seen.borrow_mut().push(e.clone())
            })
            .detach();
            cx.subscribe(panel, move |_, _, e: &ReviewPrompt, _| {
                asked.borrow_mut().push(e.clone())
            })
            .detach();
        });
    });
    (actions, prompts)
}

/// ACC-7.48 (the selection): the review opens with its first fragment chosen and [수락] on; an
/// answer to a middle fragment chooses the one that came into its place, an answer to the last
/// the one before, and the focus stays where it was. A review that changes for another reason
/// (another file's proposal put before it) keeps the chosen fragment though its index moved.
/// Catches a selection cleared after an answer (the old behaviour), a detail that shows the first
/// fragment with nothing chosen, a selection that takes the focus, and one kept by index.
#[test]
fn the_first_fragment_is_chosen_and_an_answer_chooses_the_next() {
    let (_app, model, panel, mut cx) = review_of(TARGET);
    cx.run_until_parked();
    assert_eq!(selected(&panel, &mut cx), Some(0));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.update(|_, cx| {
        let frame = panel.read(cx).frame(cx);
        acceptance(&frame, 0) == Some((true, false))
    }));
    // [수락] is drawn enabled: no reason is painted for it.
    let drawn = cx.update(|_, cx| panel.read(cx).painted_text());
    assert!(
        !drawn.iter().any(|t| t.contains("검토 조각을 고르세요")),
        "{drawn:?}"
    );
    // The person answers the middle fragment with the focus on [거절].
    cx.update(|w, cx| {
        let list = panel.read(cx).list.clone();
        list.update(cx, |l, cx| l.select(1, cx).unwrap());
        let reject = panel.read(cx).buttons[1].clone();
        reject.focus(w, cx);
    });
    press(&mut cx, "ctrl-alt-z");
    assert_eq!(cx.update(|_, cx| model.read(cx).review().rows.len()), 2);
    assert_eq!(selected(&panel, &mut cx), Some(1), "the next fragment");
    assert!(cx.update(|w, cx| panel.read(cx).buttons[1].is_focused(w)));
    let kept = cx.update(|_, cx| model.read(cx).review().rows[1].unit);
    assert_eq!(kept, Some(2), "the third fragment came into the place");
    // The last one answered: the one before is chosen.
    press(&mut cx, "ctrl-alt-z");
    assert_eq!(selected(&panel, &mut cx), Some(0));
    assert!(cx.update(|w, cx| panel.read(cx).buttons[1].is_focused(w)));
    // Another file's proposal before it: the same fragment stays chosen at its new index.
    let shown = cx.update(|_, cx| model.read(cx).review());
    let mut next = review_snapshot(2, "other.hbt", TARGET);
    let mut rows = next.rows.to_vec();
    let files = next.files.len();
    rows.extend(shown.rows.iter().cloned().map(|mut row| {
        row.file += files;
        row
    }));
    next.files = next
        .files
        .iter()
        .chain(shown.files.iter())
        .cloned()
        .collect();
    next.rows = rows.into();
    cx.update(|_, cx| model.update(cx, |m, cx| assert!(m.publish_review(&shown, next, cx))));
    cx.run_until_parked();
    assert_eq!(selected(&panel, &mut cx), Some(3));
    let key = cx.update(|_, cx| model.read(cx).review().entry_key(3));
    assert_eq!(key, shown.entry_key(0));
}

/// ACC-7.48 (the list line): the three fragments of one file are rows of `{파일} · {줄 범위}`,
/// told apart by their lines, and the fragment with two marks shows the first with its icon and
/// `외 1`; a row without a mark shows none. The detail is the chosen fragment's. Catches a row of
/// the file's name alone, a mark of the second kind first, and a count of the other marks
/// missing.
#[test]
fn the_list_lines_name_their_lines_and_their_first_mark() {
    let (_app, _model, panel, mut cx) = review_of(TARGET);
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    for place in ["· 3줄", "· 5줄", "· 8줄 추가"] {
        let selector = hbs_ui::text_selector(place);
        assert!(
            cx.debug_bounds(Box::leak(selector.into_boxed_str()))
                .is_some(),
            "{place}"
        );
    }
    assert!(
        cx.debug_bounds("review-row-mark:triangle-alert.svg:관측 약화 외 1")
            .is_some()
    );
    let frame = cx.update(|_, cx| panel.read(cx).frame(cx));
    assert_eq!(
        first_mark(hbs_ui::UiLanguage::English, &frame.rows[1].notes),
        Some((
            "Weaker observation and 1 more".to_owned(),
            hbs_ui::icons::Icon::Warning
        ))
    );
    assert_eq!(
        first_mark(hbs_ui::UiLanguage::Korean, &frame.rows[0].notes),
        None
    );
}

/// ACC-7.48 ([원문 줄로 가기]): the chosen fragment goes to its file at the line it first changes,
/// an inserting fragment to the line before its insertion; a new file's proposal has no source and
/// the button is off with that reason, as it is with nothing chosen. Catches a go to the first
/// line of the file, to the proposal's line instead of the document's, and a new file that goes
/// somewhere.
#[test]
fn go_to_source_names_the_documents_first_changed_line() {
    let (_app, _model, panel, mut cx) = review_of(TARGET);
    let (actions, _) = actions_of(&panel, &mut cx);
    cx.run_until_parked();
    for (row, line) in [(0, 3), (1, 5), (2, 7)] {
        cx.update(|_, cx| {
            let list = panel.read(cx).list.clone();
            list.update(cx, |l, cx| l.select(row, cx).unwrap());
            panel.update(cx, |p, cx| p.go_to_source(cx));
        });
        assert!(
            matches!(
                actions.borrow().last(),
                Some(ReviewAction::GoToSource { file: AttachmentId(1), line: l }) if *l == line
            ),
            "row {row}"
        );
    }
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("text:원문 줄로 가기").is_some());
    let frame = cx.update(|_, cx| panel.read(cx).frame(cx));
    assert_eq!(source_refusal(&frame, Some(0)), None);
    assert_eq!(
        source_refusal(&frame, None).map(|p| p.korean),
        Some("검토 조각을 고르세요")
    );
    let mut with_file = (*frame).clone();
    with_file.new_files = Arc::from([NewFileRow {
        origin: None,
        card: 1,
        target: "tests/new.hbt".into(),
        source: "legacy/new.csv".into(),
        text: Arc::new(TextDocument::parse(b"test New\n").unwrap()),
        analysed: true,
        notes: Arc::from([]),
        selectable: true,
        individual: false,
        stale: false,
    }]);
    assert_eq!(
        source_refusal(&with_file, Some(3)).map(|p| p.korean),
        Some("새 파일의 제안에는 원문이 없음")
    );
    assert_eq!(with_file.source_line(3), None);
}

/// ACC-7.48 ([모두 거절]): the key opens the question that counts what is discarded, first focus
/// and Escape on [취소], and nothing is discarded before it is answered; [취소] discards nothing;
/// a review changed after the question is not discarded and a notice says so; the answer to the
/// question of the counts still shown is the discard. The policy of the key is
/// `confirmation-follows`. Catches a discard without the question, a question without the counts,
/// a confirmation of a changed review that discards, and the old `free` policy.
#[test]
fn reject_all_asks_with_the_counts_before_anything_is_discarded() {
    let (_app, model, panel, mut cx) = review_of(TARGET);
    let (actions, prompts) = actions_of(&panel, &mut cx);
    cx.run_until_parked();
    cx.update(|w, cx| panel.read(cx).focus_handle(cx).focus(w, cx));
    press(&mut cx, "shift-alt-z");
    let asked = prompts.borrow().last().cloned().unwrap();
    assert_eq!(asked.spec.title(), "제안을 모두 버림");
    assert_eq!(asked.spec.message(), "조각 3개를 버린다. 되돌릴 수 없다.");
    assert_eq!((asked.spec.initial(), asked.spec.cancel()), (0, 0));
    assert_eq!(asked.spec.choices()[1].as_ref(), "모두 거절");
    assert_eq!(cx.update(|_, cx| model.read(cx).review().rows.len()), 3);
    assert!(cx.update(|_, cx| panel.update(cx, |p, cx| p.answer_reject_all(&asked.id, 0, cx))));
    assert!(actions.borrow().is_empty());
    // Asked again; then one fragment is rejected before the answer.
    cx.update(|_, cx| panel.update(cx, |p, cx| p.ask_reject_all(cx)));
    let asked = prompts.borrow().last().cloned().unwrap();
    cx.update(|w, cx| panel.read(cx).list.read(cx).focus_handle(cx).focus(w, cx));
    press(&mut cx, "ctrl-alt-z");
    assert!(cx.update(|_, cx| panel.update(cx, |p, cx| p.answer_reject_all(&asked.id, 1, cx))));
    assert!(matches!(
        actions.borrow().as_slice(),
        [ReviewAction::Notice(phrase)] if phrase.korean == "물은 뒤에 검토가 바뀌어 아무것도 버리지 않음"
    ));
    assert_eq!(cx.update(|_, cx| model.read(cx).review().rows.len()), 2);
    // The question of what is shown, confirmed: the discard of that review.
    cx.update(|_, cx| panel.update(cx, |p, cx| p.ask_reject_all(cx)));
    let asked = prompts.borrow().last().cloned().unwrap();
    assert_eq!(asked.spec.message(), "조각 2개를 버린다. 되돌릴 수 없다.");
    assert!(cx.update(|_, cx| panel.update(cx, |p, cx| p.answer_reject_all(&asked.id, 1, cx))));
    let shown = cx.update(|_, cx| model.read(cx).review());
    assert!(matches!(
        actions.borrow().last(),
        Some(ReviewAction::RejectAll { basis }) if Arc::ptr_eq(basis, &shown)
    ));
    // An answer to a question that is not open does nothing.
    assert!(!cx.update(|_, cx| panel.update(cx, |p, cx| p.answer_reject_all(&asked.id, 1, cx))));
    let policy = REVIEW_KEYS
        .iter()
        .find(|(id, ..)| *id == "review.reject_all")
        .map(|(_, _, policy, ..)| *policy);
    assert_eq!(policy, Some("confirmation-follows"));
}

/// The words of the question in each language: counts of 0 left out, English singular at 1.
/// Catches a count of 0 said, a plural `1 fragments`, and the other language's words.
#[test]
fn the_question_counts_fragments_and_new_files_in_each_language() {
    assert_eq!(
        reject_all_question(2, 1).map(|t| t.to_string()),
        [
            "2 fragments and 1 new file are discarded. This cannot be undone.".to_owned(),
            "조각 2개와 새 파일 1개를 버린다. 되돌릴 수 없다.".to_owned()
        ]
    );
    assert_eq!(
        reject_all_question(1, 0)[0].as_ref(),
        "1 fragment is discarded. This cannot be undone."
    );
    assert_eq!(
        reject_all_question(0, 3)[1].as_ref(),
        "새 파일 3개를 버린다. 되돌릴 수 없다."
    );
}

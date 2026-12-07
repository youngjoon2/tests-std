use super::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use hbs_assist::{
    Agent, AgentInputs, AttachmentId, Proposal, ReviewFile, acp,
    proposal::{Assessment, ReviewKind, ReviewedDocument},
};
use hbs_plan::impact::{Impact, ImpactKind};
use hbs_text::{TextBuffer, TextDocument};
use std::{cell::RefCell, path::Path, rc::Rc};

/// Binds the review's default keys as the assembly's apply function builds them (contract change
/// KEY-C).
fn install_keymap(cx: &mut App) {
    let bindings: Vec<KeyBinding> = REVIEW_KEYS
        .iter()
        .map(|(id, keys, _, _, _)| key_binding(id, keys, CONTEXT, cx).unwrap())
        .collect();
    cx.bind_keys(bindings);
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.update(|w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
    });
    cx.run_until_parked();
}
#[test]
fn risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk() {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        install_keymap(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let model = app.new(Assist::new);
    let base = TextBuffer::new(
        TextDocument::parse(b"test Example\n  step A\n    wait 1 s\n  step B\n    wait 2 s\n")
            .unwrap(),
    );
    let doc = ReviewedDocument::prepare(
        Proposal {
            id: AttachmentId(1),
            base_revision: base.revision(),
            base: base.snapshot(),
            target: Arc::new(
                TextDocument::parse(
                    b"test Example\n  step A\n    wait 5 s\n  step B\n    wait 6 s\n",
                )
                .unwrap(),
            ),
        },
        ReviewKind::Script,
        |text| {
            let mut result = Assessment::default();
            if text.as_bytes().windows(8).any(|s| s == b"wait 6 s") {
                result.risks.push(Impact {
                    kind: ImpactKind::Observer,
                    subject: "example".into(),
                    before: None,
                    after: None,
                });
            }
            Ok(result)
        },
    )
    .unwrap();
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(1),
        name: "example.hbt".into(),
        comparison: Ok(doc),
    }]);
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
        ReviewPanel::new(m, appearance, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    let actions = Rc::new(RefCell::new(Vec::new()));
    cx.update(|_, cx| {
        let seen = actions.clone();
        panel.update(cx, |_, cx| {
            cx.subscribe(&panel, move |_, _, e: &ReviewAction, _| {
                seen.borrow_mut().push(e.clone())
            })
            .detach()
        });
        panel
            .read(cx)
            .list
            .clone()
            .update(cx, |l, cx| l.select(1, cx).unwrap());
    });
    cx.run_until_parked();
    let count = model.read_with(&app, |model, _| model.review().entries());
    let heading = hbs_ui::text_selector(&format!("Changes {count} · Claude · turn 1"));
    assert!(
        cx.debug_bounds(Box::leak(heading.into_boxed_str()))
            .is_some()
    );
    for (lang, expected) in [
        (hbs_ui::UiLanguage::English, "Weaker observation"),
        (hbs_ui::UiLanguage::Korean, "관측 약화"),
    ] {
        cx.update(|w, cx| {
            let appearance = panel.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            panel.update(cx, |_, cx| cx.notify());
            w.refresh();
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert!(
                panel
                    .read(cx)
                    .painted_text()
                    .iter()
                    .any(|s| s.as_ref() == expected)
            );
        });
        assert!(cx.debug_bounds("review-detail").is_some());
    }
    cx.update(|w, cx| panel.read(cx).focus_handle(cx).focus(w, cx));
    press(&mut cx, "alt-y");
    assert!(actions.borrow().is_empty());
    assert!(cx.update(|_, cx| panel.read(cx).confirmation.is_some()));
    press(&mut cx, "escape");
    assert!(cx.update(|_, cx| panel.read(cx).confirmation.is_none()));
    press(&mut cx, "alt-y");
    cx.update(|w, cx| panel.update(cx, |v, cx| v.confirm(w, cx)));
    cx.run_until_parked();
    assert!(matches!(
        actions.borrow().as_slice(),
        [ReviewAction::Accept {
            row: 1,
            confirmed: true,
            ..
        }]
    ));
    let basis = cx.update(|_, cx| model.read(cx).review());
    press(&mut cx, "shift-alt-y");
    assert!(matches!(
        actions.borrow().last(),
        Some(ReviewAction::AcceptAll { .. })
    ));
    cx.update(|w, cx| {
        let list = panel.read(cx).list.clone();
        list.update(cx, |l, cx| l.select(0, cx).unwrap());
        list.read(cx).focus_handle(cx).focus(w, cx);
    });
    press(&mut cx, "ctrl-alt-z");
    cx.run_until_parked();
    cx.update(|_, cx| {
        panel.update(cx, |v, cx| v.bulk(cx));
        let remaining = model.read(cx).review();
        assert!(!remaining.bulk_available);
        assert_eq!(remaining.rows.len(), 1);
        assert_eq!(remaining.rows[0].unit, Some(1));
        model.update(cx, |m, cx| assert!(!m.reject_review(&basis, None, cx)));
    });
    cx.run_until_parked();
    assert_eq!(actions.borrow().len(), 2);
    // Rejecting all asks first (contract change UXR-C4): nothing is discarded by the key.
    press(&mut cx, "shift-alt-z");
    assert!(!cx.update(|_, cx| model.read(cx).review().rows.is_empty()));
}

/// FR-UXB-17, FR-ALL-24: the review shows each fragment line by line, a removed line with `-`
/// and an added one with `+` and their line numbers, and the list tells two fragments of one
/// file apart by their lines. Catches the two blocks `변경 전`/`제안` compared by eye and two
/// list rows that both say only `example.hbt`.
#[test]
fn fragments_of_one_file_are_told_apart_and_compared_line_by_line() {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        install_keymap(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let model = app.new(Assist::new);
    let base = TextBuffer::new(
        TextDocument::parse(b"test Example\n  step A\n    wait 1 s\n  step B\n    wait 2 s\n")
            .unwrap(),
    );
    let doc = ReviewedDocument::prepare(
        Proposal {
            id: AttachmentId(1),
            base_revision: base.revision(),
            base: base.snapshot(),
            target: Arc::new(
                TextDocument::parse(
                    b"test Example\n  step A\n    wait 5 s\n  step B\n    wait 6 s\n    wait 7 s\n",
                )
                .unwrap(),
            ),
        },
        ReviewKind::Script,
        |_| Ok(Assessment::default()),
    )
    .unwrap();
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(1),
        name: "example.hbt".into(),
        comparison: Ok(doc),
    }]);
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
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("text:example.hbt").is_some());
    cx.update(|_, cx| {
        panel
            .read(cx)
            .list
            .clone()
            .update(cx, |l, cx| l.select(1, cx).unwrap());
    });
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let drawn = cx.update(|_, cx| panel.read(cx).painted_text());
    for line in [
        "5줄 → 5–6줄",
        "- 5      wait 2 s",
        "+ 5      wait 6 s",
        "+ 6      wait 7 s",
    ] {
        assert!(
            drawn.iter().any(|t| t.as_ref() == line),
            "{line}: {drawn:?}"
        );
    }
    assert!(
        !drawn.iter().any(|t| t.as_ref() == "- 3      wait 1 s"),
        "the other fragment's lines: {drawn:?}"
    );
    // A pure insertion and a removal say so.
    let added = hbs_assist::RowChanges {
        before: None,
        after: Some((4, 4)),
        lines: Arc::from([]),
    };
    assert_eq!(place_text(hbs_ui::UiLanguage::Korean, &added), "4줄 추가");
    assert_eq!(
        place_text(
            hbs_ui::UiLanguage::English,
            &hbs_assist::RowChanges {
                before: Some((2, 3)),
                after: None,
                lines: Arc::from([]),
            }
        ),
        "lines 2–3 removed"
    );
}

/// BB-X-6 (FR judgment 「BB-X」; `hbs_view_review.md`, the detail of a fragment): catches a
/// detail that makes the text and the element of every changed line of the chosen fragment in
/// each render. One fragment changes 600 lines (1200 lines of comparison); with it chosen, a
/// render paints the place line and only the few changed lines the bounded detail shows, its
/// first ones; scrolling the detail shows its last line, still with only a few painted. Before
/// BB-FG every render painted all 1200.
#[test]
fn a_fragment_of_many_lines_draws_only_the_lines_in_view() {
    const LINES: usize = 600;
    let mut app = TestAppContext::single();
    app.update(|cx| {
        install_keymap(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let model = app.new(Assist::new);
    let text = |wait: &str| {
        let mut text = String::from("test Example\n  step A\n");
        for _ in 0..LINES {
            text.push_str(&format!("    wait {wait} s\n"));
        }
        text
    };
    let base = TextBuffer::new(TextDocument::parse(text("1").as_bytes()).unwrap());
    let doc = ReviewedDocument::prepare(
        Proposal {
            id: AttachmentId(1),
            base_revision: base.revision(),
            base: base.snapshot(),
            target: Arc::new(TextDocument::parse(text("2").as_bytes()).unwrap()),
        },
        ReviewKind::Script,
        |_| Ok(Assessment::default()),
    )
    .unwrap();
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(1),
        name: "example.hbt".into(),
        comparison: Ok(doc),
    }]);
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
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.run_until_parked();
    let rows = cx.update(|_, cx| panel.read(cx).frame(cx).rows.len());
    assert_eq!(rows, 1, "one fragment");
    cx.update(|_, cx| {
        panel
            .read(cx)
            .list
            .clone()
            .update(cx, |l, cx| l.select(0, cx).unwrap());
    });
    cx.run_until_parked();
    let changes = cx.update(|_, cx| panel.read(cx).row_changes(0, cx).unwrap());
    assert_eq!(changes.lines.len(), 2 * LINES);
    let painted = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let drawn = cx.update(|_, cx| panel.read(cx).painted_text());
        let lines: Vec<String> = drawn
            .iter()
            .filter(|t| t.starts_with("- ") || t.starts_with("+ "))
            .map(|t| t.to_string())
            .collect();
        (drawn, lines)
    };
    let (drawn, lines) = painted(&mut cx);
    assert!(drawn.iter().any(|t| t.as_ref() == "3–602줄"), "{drawn:?}");
    let detail = cx.debug_bounds("review-detail-lines").unwrap();
    let visible_bound = (f32::from(detail.size.height) / 10.0).ceil() as usize + 2;
    assert!(
        (1..=visible_bound).contains(&lines.len()),
        "{} changed lines painted",
        lines.len()
    );
    assert_eq!(lines[0], "- 3      wait 1 s");
    let detail = cx
        .debug_bounds("review-detail-lines")
        .unwrap_or_else(|| panic!("the detail's lines were not drawn"));
    cx.simulate_event(gpui::ScrollEvent {
        position: detail.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-1_000_000.))),
        ..Default::default()
    });
    let (_, lines) = painted(&mut cx);
    let detail = cx.debug_bounds("review-detail-lines").unwrap();
    let visible_bound = (f32::from(detail.size.height) / 10.0).ceil() as usize + 2;
    assert!(
        (1..=visible_bound).contains(&lines.len()),
        "{} changed lines painted",
        lines.len()
    );
    assert_eq!(
        lines.last().map(String::as_str),
        Some("+ 602      wait 2 s")
    );
}

/// A2 (contract 59, 4.4 (b); `hbs_view_review.md` 「AI 조작: 새 파일의 제안」): the row of a new
/// file and its source line in both languages, and the entry that may be accepted is told by
/// its own flags after the review's rows. Catches the words of another language, a source line
/// without its card or its source, and a new file's entry read as a row's.
#[test]
fn a_new_file_row_and_its_source_are_in_each_language() {
    let file = NewFileRow {
        origin: None,
        card: 3,
        target: "tests/old.hbt".into(),
        source: "legacy/old.csv".into(),
        text: Arc::new(TextDocument::parse(b"test Old\n").unwrap()),
        analysed: true,
        notes: Arc::from([]),
        selectable: true,
        individual: true,
        stale: false,
    };
    use hbs_ui::UiLanguage::{English, Korean};
    assert_eq!(new_file_text(English, &file), "New file tests/old.hbt");
    assert_eq!(new_file_text(Korean, &file), "새 파일 tests/old.hbt");
    assert_eq!(
        new_file_source_text(English, &file),
        "AI operation card 3 · import legacy/old.csv"
    );
    assert_eq!(
        new_file_source_text(Korean, &file),
        "AI 조작 카드 3 · 가져오기 legacy/old.csv"
    );
    let review = ReviewSnapshot {
        new_files: Arc::from([file]),
        ..ReviewSnapshot::default()
    };
    assert_eq!(
        review_headings(&review)[0].as_ref(),
        "Changes 1 · Unknown (proposal origin unavailable)"
    );
    assert_eq!(acceptance(&review, 0), Some((true, true)));
    assert_eq!(acceptance(&review, 1), None);
}

/// Package AIC-STALE (`hbs_view_review.md` 「AI 조작: 새 파일의 제안」): [수락] of a new file
/// whose analysis is `낡음` says that its analysis is stale, in each language; a current one
/// that cannot be accepted says that it cannot, and no entry chosen asks for one. The word is the
/// freshness word. Catches a stale new file told as a changed document (it has none) or as one
/// that merely cannot be accepted, and a stale word of another language or another axis.
#[test]
fn a_stale_new_file_says_its_analysis_is_stale() {
    use hbs_ui::UiLanguage::{English, Korean};
    let file = |stale: bool| NewFileRow {
        origin: None,
        card: 1,
        target: "tests/old.hbt".into(),
        source: "legacy/old.csv".into(),
        text: Arc::new(TextDocument::parse(b"test Old\n").unwrap()),
        analysed: true,
        notes: Arc::from([]),
        selectable: false,
        individual: false,
        stale,
    };
    let review = |stale: bool| ReviewSnapshot {
        new_files: Arc::from([file(stale)]),
        ..ReviewSnapshot::default()
    };
    assert_eq!(acceptance(&review(true), 0), Some((false, false)));
    assert_eq!(
        accept_refusal(Korean, &review(true), Some(0)),
        "분석이 낡음"
    );
    assert_eq!(
        accept_refusal(English, &review(true), Some(0)),
        "stale analysis"
    );
    assert_eq!(
        accept_refusal(Korean, &review(false), Some(0)),
        "수락할 수 없는 조각"
    );
    assert_eq!(
        accept_refusal(Korean, &review(true), None),
        "검토 조각을 고르세요"
    );
    assert_eq!((stale_word(Korean), stale_word(English)), ("낡음", "Stale"));
}

#[gpui::test]
fn five_proposed_files_show_the_review_list_vertical_scrollbar(cx: &mut TestAppContext) {
    let model = cx.new(Assist::new);
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new("C:/EXAMPLE/peer.exe").into()),
            codex: Err(()),
            copilot: Err(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(cx, |model, cx| {
        let ticket = model.ask_to_launch(line, cx).unwrap();
        model.accept_launch(&ticket, cx).unwrap();
        model.opened(&ticket, cx);
    });
    let source = model.clone();
    let (panel, view) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        ReviewPanel::new(source, look, cx)
    });
    for count in [4, 5, 1] {
        let review = ReviewSnapshot::prepare(
            (0..count)
                .map(|i| ReviewFile {
                    id: AttachmentId(i),
                    name: format!("changes-{i}.hbt").into(),
                    comparison: Err(hbs_assist::proposal::ReviewRefusal::RedactedProfile),
                })
                .collect(),
        );
        view.update(|_, cx| {
            model.update(cx, |model, cx| {
                let turn = model.begin_prompt("review".into(), cx).unwrap();
                assert!(model.finish_reviewed_turn(&turn, &acp::StopReason::EndTurn, review, cx));
            })
        });
        view.run_until_parked();
        let frame = view.update(|window, cx| {
            window.draw(cx).clear(cx);
            let panel = panel.read(cx);
            assert_eq!(panel.frame(cx).entries(), count as usize);
            panel.list.read(cx).scrollbar_frame()
        });
        assert_eq!(
            frame.is_some_and(|f| f.content > f.viewport),
            count > 4,
            "count {count}"
        );
    }
}

/// BB3-UI F1 (`ux.md` 4, J57: a region whose content overflows shows the kit's bar in each
/// direction it overflows): the changed lines of a fragment taller than the detail show the
/// vertical bar, a line wider than the detail the horizontal bar, both over the lines' own place;
/// a fragment of two short lines shows neither; and a detail lower than its parts shows its own
/// vertical bar. Catches the lines that scrolled without a bar and the wide line that was cut
/// without one before.
#[test]
fn overflowing_fragment_lines_and_a_low_detail_show_the_kit_bars() {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        install_keymap(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let model = app.new(Assist::new);
    let base = format!(
        "test Example\n  step A\n{}  step B\n    wait 3 s\n",
        "    wait 1 s\n".repeat(60)
    );
    let target = format!(
        "test Example\n  step A\n{}    wait 2 s # {}\n  step B\n    wait 4 s\n",
        "    wait 2 s\n".repeat(60),
        "x".repeat(300)
    );
    let base = TextBuffer::new(TextDocument::parse(base.as_bytes()).unwrap());
    let doc = ReviewedDocument::prepare(
        Proposal {
            id: AttachmentId(1),
            base_revision: base.revision(),
            base: base.snapshot(),
            target: Arc::new(TextDocument::parse(target.as_bytes()).unwrap()),
        },
        ReviewKind::Script,
        |_| Ok(Assessment::default()),
    )
    .unwrap();
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(1),
        name: "example.hbt".into(),
        comparison: Ok(doc),
    }]);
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
        ReviewPanel::new(m, appearance, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    let show = |cx: &mut VisualTestContext, row: usize| {
        cx.update(|_, cx| {
            panel
                .read(cx)
                .list
                .clone()
                .update(cx, |l, cx| l.select(row, cx).unwrap());
        });
        cx.run_until_parked();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        cx.update(|_, cx| {
            let panel = panel.read(cx);
            let bars = panel
                .lines
                .as_ref()
                .map(|l| [l.bars[0].frame(), l.bars[1].frame()]);
            (bars, panel.detail_bar.frame())
        })
    };
    let (bars, detail) = show(&mut cx, 0);
    let [vertical, horizontal] = bars.expect("the fragment's lines are shown");
    let vertical = vertical.expect("121 lines scroll down with a bar");
    let horizontal = horizontal.expect("a 300-character line scrolls across with a bar");
    assert!(vertical.content > vertical.viewport, "{vertical:?}");
    assert!(horizontal.content > horizontal.viewport, "{horizontal:?}");
    let lines = cx.debug_bounds("review-detail-lines").unwrap();
    for track in [vertical.track, horizontal.track] {
        assert!(
            track.left() >= lines.left() - px(0.5)
                && track.right() <= lines.right() + px(0.5)
                && track.top() >= lines.top() - px(0.5)
                && track.bottom() <= lines.bottom() + px(0.5),
            "{track:?} outside {lines:?}"
        );
    }
    assert!(detail.is_none(), "the detail holds its parts");
    let (bars, _) = show(&mut cx, 1);
    assert!(
        bars.is_some_and(|bars| bars.iter().all(Option::is_none)),
        "two short lines fit"
    );
    // A window so low that the detail is lower than the least height of its lines.
    let (_, _) = show(&mut cx, 0);
    let top = cx.debug_bounds("review-detail").unwrap().top();
    let row = cx.update(|_, cx| {
        panel
            .read(cx)
            .appearance
            .read(cx)
            .snapshot()
            .metrics
            .row_height()
    });
    cx.simulate_resize(size(px(620.), top + px(row / 2.)));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let detail = cx.update(|_, cx| panel.read(cx).detail_bar.frame());
    assert!(
        detail.is_some_and(|f| f.content > f.viewport),
        "a low detail scrolls down with a bar: {detail:?}"
    );
}

/// Package FU3-UI (owner check 3, the mock's review: the fragment's head `padding: 4px 12px 4px
/// 30px` with a muted `line 24`, and `.diffl` lines whose bands span the pane): the chosen
/// fragment's place is in the secondary size, 30 DIP in; its comparison lines run across the
/// detail's whole width. At UI 14 and 18. Catches the body-size place 12 DIP in and the lines
/// inset 12 DIP on both sides of before.
#[test]
fn the_fragment_head_is_secondary_and_its_lines_run_across_the_detail() {
    for base_size in [14, 18] {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let model = app.new(Assist::new);
        let base = TextBuffer::new(
            TextDocument::parse(b"test Example\n  step A\n    wait 1 s\n").unwrap(),
        );
        let doc = ReviewedDocument::prepare(
            Proposal {
                id: AttachmentId(1),
                base_revision: base.revision(),
                base: base.snapshot(),
                target: Arc::new(
                    TextDocument::parse(b"test Example\n  step A\n    wait 5 s\n").unwrap(),
                ),
            },
            ReviewKind::Script,
            |_| Ok(Assessment::default()),
        )
        .unwrap();
        let review = ReviewSnapshot::prepare(vec![ReviewFile {
            id: AttachmentId(1),
            name: "example.hbt".into(),
            comparison: Ok(doc),
        }]);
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
            appearance.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(base_size).unwrap();
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx);
                a.set_language(hbs_ui::UiLanguage::English, cx);
            });
            ReviewPanel::new(m, appearance, cx)
        });
        let panel = window.root(&mut app).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), &app);
        cx.run_until_parked();
        cx.update(|_, cx| {
            panel
                .read(cx)
                .list
                .clone()
                .update(cx, |l, cx| l.select(0, cx).unwrap());
        });
        cx.run_until_parked();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let scale = base_size as f32 / 14.;
        let detail = cx.debug_bounds("review-detail").unwrap();
        let lines = cx.debug_bounds("review-detail-lines").unwrap();
        assert!(
            (lines.left() - detail.left()).abs() <= px(0.5)
                && (detail.right() - lines.right()).abs() <= px(0.5),
            "{lines:?} in {detail:?}"
        );
        let place = cx.debug_bounds("review-fragment-place").unwrap();
        assert!(
            // One wide step inside the start line (package UXR-VIS).
            (place.left() - detail.left() - px((12. * scale).round() + (16. * scale).round()))
                .abs()
                <= px(0.5),
            "{place:?}"
        );
        let secondary = cx.update(|w, _| {
            w.text_system()
                .shape_line(
                    "line 3".into(),
                    px(base_size as f32 * 0.78),
                    &[gpui::TextRun {
                        len: "line 3".len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        });
        assert!(
            (place.size.width - secondary).abs() <= px(1.),
            "{place:?} for {secondary:?}"
        );
    }
}

mod uxr_w3n;

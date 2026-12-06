//! Package UXR-RUN2 (contract change UXR-C2, ADR 0071 decision 4, `ux.md` 7 「판정 행과 실패
//! 훑기」 and the results panel's [요구]): a verdict row's one-line meaning and what it compared,
//! the failure keys on a line that is `사라짐`, the tooltip of [실패만 보기], and the history row
//! whose names give their room first.
use super::*;
use hbs_view_results::RecordAction;

const KO: hbs_ui::UiLanguage = hbs_ui::UiLanguage::Korean;

/// The source line `k` of the hand text [`numbered`] makes.
fn source_line(k: u32) -> String {
    format!("expect main.v_{k} == $dut.x")
}

/// A text of `count` numbered lines, each [`source_line`] indented.
fn numbered(count: u32) -> String {
    (1..=count)
        .map(|k| format!("  {}\n", source_line(k)))
        .collect()
}

/// The pass record with its first test's first line given `verdict` (the test's own verdict
/// stays: the line is the record's one failure when it fails) and its test file's bytes stored
/// as `text` at `path`.
fn record(path: &Path, text: &str, verdict: Verdict) -> RunResults {
    let p = fixtures::pass_results();
    let mut result = p.result().clone();
    let test = &mut result.tests[0];
    test.lines[0].verdict = verdict;
    let step = test.step.clone();
    let mut h = p.header().clone();
    h.inputs
        .iter_mut()
        .find(|i| i.input == step.input)
        .unwrap_or_else(|| panic!("hand record does not declare its test input"))
        .path = path.to_string_lossy().into_owned();
    let stored = TextDocument::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    RunResults::new(
        Arc::new(h),
        Arc::new(result),
        RecordedDetails {
            verdicts: p.verdicts().to_vec().into(),
            end_states: p.end_states().to_vec().into(),
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([StoredText {
            digest: step.input.clone(),
            text: Ok(Arc::new(stored)),
        }]),
    )
}

/// The drawn record rows, sorted: (index, label).
fn drawn(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<(usize, String)> {
    v.update(|_, cx| {
        let mut rows: Vec<(usize, String)> = view
            .read(cx)
            .frame()
            .visible_rows
            .iter()
            .map(|r| (r.index, r.label.as_deref().unwrap_or_default().to_owned()))
            .collect();
        rows.sort();
        rows
    })
}

/// Selects the drawn record row `index` with the keys, as a person does.
fn select(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, index: usize) {
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("home");
    for _ in 0..index {
        v.simulate_keystrokes("down");
    }
    draw(v);
}

/// `ux.md` 7 「판정 행과 실패 훑기」 (ACC-7.36): a verdict row says its word's one-line meaning in
/// the details when it is selected and under its words in its tooltip, in the window's language
/// (the glossary's words in Korean, their pair in English); a judging line's row shows the
/// expected side (its source as the run read it, `$dut.x` as written: the record carries no
/// compared value) and the observed value side by side in one row of the details. Catches a
/// meaning in the other language or missing from the tooltip, a value made up for `$dut.x`, and
/// the two sides on two rows.
#[gpui::test]
fn a_verdict_row_says_its_meaning_and_what_it_compared(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-uxr-run2-meaning");
    let path = root.join("boot.hbt");
    let text = numbered(40);
    fs::write(&path, &text).unwrap();
    for (lang, meaning, observed_key) in [
        (
            KO,
            "통과: 증거 구간이 판정 구간 안에 통째로 들어갔다",
            "관측",
        ),
        (
            hbs_ui::UiLanguage::English,
            "Passed: The evidence interval lay wholly inside the judgment interval",
            "Observed",
        ),
    ] {
        let (mut v, view, _) = crate::support::open_in(cx, lang);
        show_quietly(&mut v, &view, record(&path, &text, Verdict::Pass));
        let rows = drawn(&mut v, &view);
        // The first judging line's row: its words are its source line.
        let line = fixtures::pass_results().result().tests[0].lines[0]
            .step
            .line;
        let (index, _) = rows
            .iter()
            .find(|(_, label)| label.ends_with(&source_line(line)))
            .unwrap_or_else(|| panic!("no row of line {line}: {rows:#?}"))
            .clone();
        let tooltip = v
            .update(|_, cx| view.read(cx).record_tooltip(index))
            .unwrap_or_else(|| panic!("no tooltip"));
        assert!(tooltip.ends_with(&format!("\n{meaning}")), "{tooltip}");
        select(&mut v, &view, index);
        let selector = |text: &str| -> &'static str {
            Box::leak(hbs_ui::text_selector(text).into_boxed_str())
        };
        assert!(
            v.debug_bounds(selector(meaning)).is_some(),
            "{lang:?}: the meaning is not in the details"
        );
        let compared = v
            .debug_bounds("verdict-details-compared")
            .unwrap_or_else(|| panic!("{lang:?}: no compared row"));
        let expected = v
            .debug_bounds(selector(&source_line(line)))
            .unwrap_or_else(|| panic!("{lang:?}: the expected side is not the source line"));
        let observed = v.debug_bounds("verdict-details-observed").unwrap();
        assert!(
            compared.contains(&expected.center()) && compared.contains(&observed.center()),
            "{lang:?}: {expected:?} and {observed:?} are not on the row {compared:?}"
        );
        assert!(expected.right() <= observed.left(), "side by side");
        assert_eq!(expected.top().round(), observed.top().round(), "one row");
        assert!(
            v.debug_bounds(selector(observed_key)).is_some(),
            "{lang:?}: no key {observed_key}"
        );
        drop(v);
    }
    fs::remove_dir_all(root).unwrap();
}

/// Contract tidy UXR-C3 (package UXR-FIN2, glossary chapter 3 「미평가(끝의 낱말)」): a line a
/// person's stop cut says the meaning of the end's row under its words, in the window's
/// language, never the earlier failure's. Catches a cut line with no meaning line, and one told
/// it did not run because of a failure.
#[gpui::test]
fn a_line_an_end_cut_says_the_meaning_of_the_end_word(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-uxr-fin2-cut");
    let path = root.join("boot.hbt");
    let text = numbered(40);
    fs::write(&path, &text).unwrap();
    let cut = Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::Stopped);
    for lang in [KO, hbs_ui::UiLanguage::English] {
        let model = match lang {
            hbs_ui::UiLanguage::English => hbs_schema::language::Language::English,
            hbs_ui::UiLanguage::Korean => hbs_schema::language::Language::Korean,
        };
        let meaning = format!(
            "{}: {}",
            hbs_runs::verdict_word_in(model, cut.kind()),
            hbs_runs::verdict_meaning_in(model, cut).unwrap_or_else(|| panic!("no meaning"))
        );
        let (mut v, view, _) = crate::support::open_in(cx, lang);
        show_quietly(&mut v, &view, record(&path, &text, cut));
        let rows = drawn(&mut v, &view);
        let line = fixtures::pass_results().result().tests[0].lines[0]
            .step
            .line;
        let (index, _) = rows
            .iter()
            .find(|(_, label)| label.ends_with(&source_line(line)))
            .unwrap_or_else(|| panic!("no row of line {line}: {rows:#?}"))
            .clone();
        let tooltip = v
            .update(|_, cx| view.read(cx).record_tooltip(index))
            .unwrap_or_else(|| panic!("no tooltip"));
        assert!(
            tooltip.ends_with(&format!(
                "
{meaning}"
            )),
            "{tooltip}"
        );
        assert!(
            !tooltip.contains("앞의 실패 때문에") && !tooltip.contains("did not run because of"),
            "{tooltip}"
        );
        drop(v);
    }
    fs::remove_dir_all(root).unwrap();
}

/// `ux.md` 7 「판정 행과 실패 훑기」 (ACC-7.36): with a failing line whose line is `사라짐` in the
/// open document, the next failure selects the row, goes to no line and says `사라짐`; a line that
/// is `같음` goes there. Catches a failure key that moves the caret to another line when the
/// record's line is gone, and one that says nothing.
#[gpui::test]
fn the_next_failure_on_a_gone_line_selects_the_row_and_says_so(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-uxr-run2-gone");
    let path = root.join("boot.hbt");
    let text = numbered(40);
    fs::write(&path, &text).unwrap();
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let keep = v.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &ResultsEvent, _| {
            let ResultsEvent::Notice(s) = event;
            sink.borrow_mut().push(s.korean.clone());
        })
    });
    show(&mut v, &view, record(&path, &text, Verdict::Fail));
    let doc = svc.documents();
    v.update(|_, cx| doc.update(cx, |d, cx| d.open(&path, cx)))
        .unwrap();
    draw(&mut v);
    let line = fixtures::pass_results().result().tests[0].lines[0]
        .step
        .line;
    // The failing line goes out of the document: its line is `사라짐`.
    let gone: String = text
        .lines()
        .enumerate()
        .filter(|(i, _)| *i + 1 != line as usize)
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    v.update(|_, cx| {
        doc.update(cx, |d, cx| {
            let s = d.snapshot(d.ids()[0]).unwrap();
            d.edit(
                s.id,
                s.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: s.text.as_bytes().len(),
                    },
                    text: gone,
                }],
                EditMerge::NewStep,
                cx,
            )
        })
    })
    .unwrap();
    draw(&mut v);
    let failing = v.update(|_, cx| {
        let frame = view.read(cx).frame();
        frame
            .shown
            .unwrap()
            .rows
            .iter()
            .position(|row| row.step.line == line && row.verdict == Verdict::Fail)
            .unwrap()
    });
    let link = v.update(|_, cx| {
        view.read(cx).frame().shown.unwrap().rows[failing]
            .link
            .clone()
    });
    assert_eq!(link, LinkState::Gone);
    let before = probe.requests.borrow().len();
    let done = v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::NextFailure, cx)));
    draw(&mut v);
    assert!(done.is_ok(), "{:?}", done.err().map(|e| e.text_in(KO)));
    assert_eq!(probe.requests.borrow().len(), before, "no line request");
    assert_eq!(notices.borrow().last().map(String::as_str), Some("사라짐"));
    let selected = v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .find(|r| r.selected)
            .and_then(|r| r.label.as_deref().map(str::to_owned))
    });
    assert!(
        selected
            .as_deref()
            .is_some_and(|label| label.contains("실패") && label.ends_with(&source_line(line))),
        "{selected:?}"
    );
    drop(keep);
    drop(v);
    fs::remove_dir_all(root).unwrap();
}

/// `ux.md` 7: the tooltip of [실패만 보기] names the four verdicts it keeps, in the window's
/// language. Catches a tooltip that names other verdicts than the rows it keeps (`미평가` among
/// them, or `중단` left out).
#[gpui::test]
fn the_failures_only_tooltip_names_the_verdicts_it_keeps(cx: &mut TestAppContext) {
    let (mut v, view, _) = crate::support::open(cx);
    assert_eq!(
        v.update(|_, cx| view.read(cx).failures_only_tooltip())
            .as_ref(),
        "실패만 보기 · 남기는 판정: 실패, 판정 불가, 오류, 중단"
    );
    let (mut v, view, _) = crate::support::open_in(cx, hbs_ui::UiLanguage::English);
    assert_eq!(
        v.update(|_, cx| view.read(cx).failures_only_tooltip())
            .as_ref(),
        "Failures only · Verdicts kept: Failed, Indeterminate, Error, Aborted"
    );
}

/// `ux.md` 7, the results panel (ACC-7.36): in a history column too narrow for a row of long
/// names, the test file's and the DUT's names give their room (each still showing its start),
/// while the date, the time, `UTC` and the source word stay whole; the whole row is the names'
/// tooltip (the kit's test sees the names whole in a row with room). Catches the date or the
/// source word cut while a name still has room, and a name cut to nothing.
#[gpui::test]
fn a_narrow_history_row_shortens_its_names_first(cx: &mut TestAppContext) {
    let file = "a-test-file-with-a-rather-long-name-for-one-history-row.hbt";
    let dut = "a_dut_profile_with_a_very_long_name_indeed";
    let (mut v, view, services, look) = crate::support::open_looking(cx, KO);
    let body = v.update(|_, cx| look.read(cx).snapshot().metrics.body_size());
    let mut history = fixtures::history();
    let hbs_runs::HistoryState::Ready(entries) = &mut history.history else {
        panic!("ready hand history required");
    };
    let mut entries = entries.to_vec();
    entries.truncate(1);
    for entry in entries.iter_mut() {
        let mut header = (**entry.header.as_ref().unwrap()).clone();
        header.dut.name = hbs_schema::Name::new(dut).unwrap();
        header
            .inputs
            .iter_mut()
            .find(|i| i.kind == hbs_record::InputKind::Test)
            .unwrap()
            .path = format!("tests/{file}");
        entry.header = Some(Arc::new(header));
    }
    history.history = hbs_runs::HistoryState::Ready(entries.into());
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |s, cx| fixtures::publish(s, history, cx))
    });
    draw(&mut v);
    draw(&mut v);
    let label = v.update(|_, cx| {
        view.read(cx).frame().history_rows[0]
            .label
            .as_deref()
            .unwrap()
            .to_owned()
    });
    assert_eq!(
        label,
        format!("2026-01-01 00:00 UTC · {file} · 시뮬레이션 · {dut}")
    );
    let column = v.debug_bounds("results-history-column").unwrap();
    let width = |v: &mut VisualTestContext, text: &str| {
        v.update(|w, _| {
            w.text_system()
                .shape_line(
                    text.to_owned().into(),
                    gpui::px(body),
                    &[gpui::TextRun {
                        len: text.len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        })
    };
    for (part, words) in [(0, "2026-01-01 00:00 UTC · "), (1, " · 시뮬레이션 · ")] {
        let selector: &'static str =
            Box::leak(format!("tree-label-fixed-0-{part}").into_boxed_str());
        let bounds = v
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("no fixed part {part}"));
        let natural = width(&mut v, words);
        assert!(
            (bounds.size.width - natural).abs() <= gpui::px(1.),
            "{words:?} is {:?} of {natural:?}",
            bounds.size.width
        );
        assert!(
            bounds.right() <= column.right() + gpui::px(0.5),
            "{words:?}"
        );
    }
    for (part, name) in [(0, file), (1, dut)] {
        let selector: &'static str =
            Box::leak(format!("tree-label-name-0-{part}").into_boxed_str());
        let bounds = v
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("no name part {part}"));
        assert!(
            bounds.size.width < width(&mut v, name) && bounds.size.width >= gpui::px(20.),
            "{name}: {bounds:?}"
        );
    }
    let tooltip = v
        .update(|_, cx| view.read(cx).history_tooltip(0))
        .unwrap()
        .to_string();
    assert!(tooltip.contains(file) && tooltip.contains(dut), "{tooltip}");
}

/// [`show`] without its first message check (the record's rows are made in the background).
fn show_quietly(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, record: RunResults) {
    v.update(|w, cx| {
        view.update(cx, |r, cx| {
            r.show(Path::new("C:/example/run").into(), Arc::new(record), w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(v);
    draw(v);
}

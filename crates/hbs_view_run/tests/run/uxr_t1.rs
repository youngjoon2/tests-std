//! Package UXR-T1 (`ux.md` 7.2 「멈춘 자리의 이름」, 「멈춘 까닭」): the names of a halt and what
//! stopped it as rows with cells, the source a verdict line expected as the run read it, the jump
//! to a row's line and the copy of a row. Hand values in both languages; no engine.
use super::fx_live::{halted, line, named, station};
use super::*;
use gpui::{Entity, Modifiers, SharedString};
use hbs_runs::{
    BindingEntry, BindingKind, BindingState, ComputedInput, DebugState, Inspection, Known,
    RunsSnapshot,
};
use hbs_schema::{Digest, Origin, Source, StepRef};
use hbs_ui::UiLanguage::{self, English, Korean};
use hbs_view_run::{InspectRow, InspectRowKind, RunPanel, RunPanelEvent};
use hbs_workspace::NavLineEvent;

/// The bytes of `crate::support::open`'s test file, and their SHA-256 worked out by hand.
const BYTES: &str = "test First\n  wait 2 ms\n";
const DIGEST: &str = "sha256:cca1f81a48fe2c47924f3b402bb1804c48eb6e6754745ca8aac90fa519929a45";

fn panel(
    cx: &mut TestAppContext,
    lang: UiLanguage,
) -> (VisualTestContext, Entity<RunPanel>, RunServices) {
    crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(lang, c));
        create_run_panel(s, a, 0, w, c)
    })
}

fn publish(v: &mut VisualTestContext, s: &RunServices, snapshot: RunsSnapshot) {
    v.update(|_, cx| {
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, station(Source::Simulated), cx)
        });
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx));
    });
    draw(v);
}

fn rows(v: &mut VisualTestContext, p: &Entity<RunPanel>) -> Arc<[InspectRow]> {
    v.update(|_, cx| p.read(cx).inspect_rows(cx))
}

fn cells(rows: &[InspectRow], kind: InspectRowKind) -> Vec<Vec<String>> {
    rows.iter()
        .filter(|row| row.kind == kind)
        .map(|row| row.cells.iter().map(ToString::to_string).collect())
        .collect()
}

/// [`named`] with two names more: a computed value with an input, and a value state the engine
/// sent no value for.
fn names_of_every_state() -> Inspection {
    let mut inspection = named(Source::Simulated);
    if let Some((names, _)) = inspection.bindings.as_mut() {
        let entry = |name: &str, at: u32| BindingEntry {
            kind: Known::Known(BindingKind::Let),
            name: name.into(),
            step: line(at),
            state: Known::Known(BindingState::Value),
            value: None,
            origin: None,
            computed_from: None,
            not_known: false,
            why: None,
        };
        let computed = |name: &str, at: u32, not_known: bool| BindingEntry {
            value: Some(fixtures::spelled(&hbs_schema::Value::Int(7))),
            origin: Some(Known::Known(Origin::Computed)),
            computed_from: Some(vec![ComputedInput {
                arg: hbs_schema::fixtures::name("of"),
                origin: Origin::Measured,
                not_known,
            }]),
            ..entry(name, at)
        };
        names.push(computed("sum", 18, false));
        names.push(computed("weak", 19, true));
        names.push(entry("bare", 20));
    }
    inspection
}

/// Acceptance 1. Every name of a halt is a row of five cells in the plan's order, as `ux.md` 7.2
/// words them: name with kind, value with its unit (the three reasons of a name without one, the
/// masked one, the "not known" word beside `알 수 없음`, `알 수 없음` for a value not sent), origin
/// (`계산` alone, its inputs in the row's text; what was not known stays), source, line; the verdict
/// line has seven. The tables are drawn with their heads and cells. The slips: a value of 0 or an
/// empty cell for a name without one, an origin in a row without a value, a cell in the other
/// column, one language only, the old lines still drawn.
#[gpui::test]
fn every_cell_of_the_names_and_the_stop_cause_is_worded_in_both_languages(cx: &mut TestAppContext) {
    let simulated = [
        (Korean, "시뮬레이션", "측정", "없음(계획이 적은 값)"),
        (
            English,
            "Simulation",
            "Measurement",
            "None (written in the plan)",
        ),
    ];
    for (lang, source, measured, plan) in simulated {
        let (mut v, p, s) = panel(cx, lang);
        publish(
            &mut v,
            &s,
            halted(false, DebugState::AtFailure, Some(names_of_every_state())),
        );
        let shown = rows(&mut v, &p);
        let at = |n: u32| {
            lang.select(
                format!("example.hbt · line {n}"),
                format!("example.hbt · {n}줄"),
            )
        };
        let word = |english: &str, korean: &str| lang.select(english.to_owned(), korean.to_owned());
        let expected: Vec<[String; 5]> = [
            ("supply · let", "3.30 V".to_owned(), measured.to_owned(), 6),
            ("channel · for each", "2".into(), plan.into(), 7),
            ("copy · let", "2".into(), plan.into(), 8),
            (
                "current · let",
                word(
                    "Unavailable (not reached yet)",
                    "쓸 수 없음(아직 닿지 않음)",
                ),
                String::new(),
                10,
            ),
            (
                "limit · let",
                word(
                    "Unavailable (gave no value · failed)",
                    "쓸 수 없음(값을 내지 못함 · 실패)",
                ),
                String::new(),
                14,
            ),
            (
                "reply · let",
                word(
                    "Unavailable (gave no value · error)",
                    "쓸 수 없음(값을 내지 못함 · 오류)",
                ),
                String::new(),
                15,
            ),
            (
                "seed · let",
                word(
                    "Unavailable (sensitive reading · value masked)",
                    "쓸 수 없음(민감한 읽기 · 값 가림)",
                ),
                String::new(),
                16,
            ),
            (
                "mode · let",
                word("unknown · Unknown", "unknown · 알 수 없음"),
                word("Setpoint readback", "설정값 되읽기"),
                17,
            ),
            ("sum · let", "7".into(), word("Computed", "계산"), 18),
            (
                "weak · let",
                "7".into(),
                word(
                    "Computed (from Measurement) · Input value Unknown",
                    "계산(측정에서) · 근원 값 알 수 없음",
                ),
                19,
            ),
            (
                "bare · let",
                word("Unknown", "알 수 없음"),
                String::new(),
                20,
            ),
        ]
        .into_iter()
        .map(|(name, value, origin, n)| [name.to_owned(), value, origin, source.to_owned(), at(n)])
        .collect();
        assert_eq!(cells(&shown, InspectRowKind::Name), expected);
        let sum = shown
            .iter()
            .find(|row| row.text.starts_with("sum"))
            .unwrap();
        assert_eq!(
            sum.text.to_string(),
            format!(
                "sum · let · 7 · {} · {source} · {}",
                word("Computed (from Measurement)", "계산(측정에서)"),
                at(18)
            )
        );
        assert_eq!(
            cells(&shown, InspectRowKind::Stop),
            [[format!("{} · {}", word("Failed", "실패"), at(11))]]
        );
        assert_eq!(
            cells(&shown, InspectRowKind::Verdict),
            [[
                word("Failed", "실패"),
                word(
                    "Unavailable (executed bytes unavailable)",
                    "쓸 수 없음(실행한 바이트 없음)"
                ),
                "0.120 A".into(),
                measured.into(),
                source.into(),
                word("Virtual · 400 ns..400 ns", "가상 · 400 ns..400 ns"),
                at(11),
            ]]
        );
        // Drawn: the cause first, each section's head, and the cells of a row side by side.
        let mut top = v.debug_bounds("inspect-row-0").unwrap().top();
        for (english, korean) in [("Expected", "기대"), ("Observed", "관측"), ("Value", "값")]
        {
            let title = hbs_ui::text_selector(lang.label(english, korean));
            assert!(
                v.debug_bounds(Box::leak(title.into_boxed_str())).is_some(),
                "{english}"
            );
        }
        for (row, count) in [(1, 7), (2, 5), (12, 5)] {
            let mut right = gpui::px(0.);
            for cell in 0..count {
                let selector = format!("inspect-row-{row}-{cell}");
                let bounds = v
                    .debug_bounds(Box::leak(selector.clone().into_boxed_str()))
                    .unwrap_or_else(|| panic!("{selector}"));
                assert!(bounds.left() >= right, "{selector}");
                assert!(cell > 0 || bounds.top() > top, "{selector}");
                right = bounds.right();
                top = bounds.top();
            }
        }
    }
}

/// The text run's halt: [`named`]'s cause at line 2 of the test file of `crate::support::open`,
/// whose bytes the run started with.
fn run_of_the_file(v: &mut VisualTestContext, s: &RunServices) -> RunsSnapshot {
    let path = v.update(|_, cx| {
        let documents = s.documents().read(cx);
        documents.snapshot(documents.ids()[0]).unwrap().path.clone()
    });
    let digest = Digest::new(DIGEST).unwrap();
    let step = StepRef {
        input: digest.clone(),
        ..line(2)
    };
    let mut inspection = named(Source::Simulated);
    let stopped = inspection.stopped_by.as_mut().unwrap();
    stopped.step = Some(step.clone());
    stopped.verdicts[0].step = step;
    let mut snapshot = halted(false, DebugState::AtFailure, Some(inspection));
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let request = Arc::make_mut(&mut run.request);
    request.file = hbs_runs::RunInputFile { path, digest };
    request.inputs = Arc::from([request.file.clone()]);
    snapshot
}

/// Replaces the whole text of the open test file, without saving it.
fn edit(v: &mut VisualTestContext, s: &RunServices, text: &str) {
    v.update(|_, cx| {
        s.documents().update(cx, |d, cx| {
            let id = d.ids()[0];
            let held = d.snapshot(id).unwrap();
            d.edit(
                id,
                held.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: held.text.as_bytes().len(),
                    },
                    text: text.into(),
                }],
                EditMerge::NewStep,
                cx,
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
        })
    });
    draw(v);
}

fn expected(v: &mut VisualTestContext, p: &Entity<RunPanel>) -> String {
    let rows = rows(v, p);
    cells(&rows, InspectRowKind::Verdict)[0][1].clone()
}

/// Acceptance 3. The expected cell is the source of the line as the run read it. Edited after the
/// run started, the document's new text is not shown as the run's; edited before and not saved,
/// the saved bytes the run read are; when neither the document nor the file has the run's bytes,
/// the cell says it cannot show them. The slips: the line of the text now, a line of the open
/// document or of the file whose bytes are not the run's.
#[gpui::test]
fn the_expected_source_is_the_runs_and_never_a_later_text(cx: &mut TestAppContext) {
    const OTHER: &str = "test First\n  wait 9 ms\n";
    // Edited while the run stands at the halt.
    let (mut v, p, s) = panel(cx, Korean);
    let halt = run_of_the_file(&mut v, &s);
    publish(&mut v, &s, halt.clone());
    assert_eq!(expected(&mut v, &p), "wait 2 ms");
    edit(&mut v, &s, OTHER);
    publish(&mut v, &s, halt);
    assert_eq!(expected(&mut v, &p), "wait 2 ms");
    // Edited before the run is seen; the file still has the run's bytes.
    let (mut v, p, s) = panel(cx, Korean);
    edit(&mut v, &s, OTHER);
    let halt = run_of_the_file(&mut v, &s);
    let path = halt.current.as_ref().unwrap().request.file.path.clone();
    publish(&mut v, &s, halt.clone());
    assert_eq!(expected(&mut v, &p), "wait 2 ms");
    // The file changed too.
    let (mut v, p, s) = panel(cx, Korean);
    edit(&mut v, &s, OTHER);
    let halt = run_of_the_file(&mut v, &s);
    let changed = halt.current.as_ref().unwrap().request.file.path.clone();
    assert_ne!(changed, path);
    fs::write(&changed, OTHER).unwrap();
    publish(&mut v, &s, halt);
    assert_eq!(expected(&mut v, &p), "쓸 수 없음(실행한 바이트 없음)");
    assert_eq!(fs::read_to_string(&*path).unwrap(), BYTES);
}

fn press(v: &mut VisualTestContext, keys: &str) {
    v.simulate_keystrokes(keys);
    draw(v);
}

fn click(v: &mut VisualTestContext, row: usize, count: usize) {
    let selector = Box::leak(format!("inspect-row-{row}").into_boxed_str());
    let at = v
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector}"));
    let position = gpui::point(at.left() + gpui::px(30.), at.center().y);
    v.simulate_event(gpui::MouseDownEvent {
        position,
        modifiers: Modifiers::none(),
        button: gpui::MouseButton::Left,
        click_count: count,
        first_mouse: false,
    });
    v.simulate_event(gpui::MouseUpEvent {
        position,
        modifiers: Modifiers::none(),
        button: gpui::MouseButton::Left,
        click_count: count,
    });
    draw(v);
}

/// A jump the panel asked the host for: its number, file, line and the text the run read.
type Asked = (hbs_workspace::NavRequestId, Arc<Path>, u32, String);

/// Acceptance 2, the panel's share. A press selects a row, the list keys move the selection over
/// both sections, Ctrl+C copies the row's own words, Enter and a double press ask the host for
/// the row's line in the file the run read with the text it read; a press alone asks for nothing.
/// An answer that did not reach the line is said once, with the line. A row without a line, and
/// one whose file no input of the run is, are refused with their reason. The slips: a jump on a
/// single press, the line of another row, a copy of the cells of another row, an answer to
/// another request said, a refusal in silence.
#[gpui::test]
fn enter_and_a_double_press_go_to_the_rows_line_and_ctrl_c_copies_it(cx: &mut TestAppContext) {
    let (mut v, p, s) = panel(cx, Korean);
    let mut halt = run_of_the_file(&mut v, &s);
    publish(&mut v, &s, halt.clone());
    let asked: Rc<RefCell<Vec<Asked>>> = Rc::default();
    let said: Rc<RefCell<Vec<String>>> = Rc::default();
    let _subscriptions = v.update(|_, cx| {
        let (asked, said) = (asked.clone(), said.clone());
        [
            cx.subscribe(&s.navigator(), move |_, e: &NavLineEvent, _| {
                if let NavLineEvent::Requested {
                    number,
                    path,
                    recorded,
                    line,
                } = e
                {
                    asked.borrow_mut().push((
                        *number,
                        path.clone(),
                        *line,
                        recorded.as_str().to_owned(),
                    ));
                }
            }),
            cx.subscribe(&p, move |_, e: &RunPanelEvent, _| {
                if let RunPanelEvent::Notice(text) = e {
                    said.borrow_mut().push(text.korean.clone());
                }
            }),
        ]
    });
    let selected = |v: &mut VisualTestContext| v.update(|_, cx| p.read(cx).inspect_selected(cx));
    let file = halt.current.as_ref().unwrap().request.file.path.clone();
    click(&mut v, 0, 1);
    assert_eq!(selected(&mut v), Some(0));
    press(&mut v, "down");
    assert_eq!(selected(&mut v), Some(1));
    assert!(asked.borrow().is_empty(), "{:?}", asked.borrow());
    // Ctrl+C: the words of the selected row.
    let text: SharedString = rows(&mut v, &p)[1].text.clone();
    assert!(text.contains("기대 wait 2 ms · 관측 0.120 A"), "{text}");
    press(&mut v, "ctrl-c");
    let copied = v.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied.as_deref(), Some(text.as_ref()));
    // Enter and a double press.
    press(&mut v, "enter");
    click(&mut v, 0, 2);
    let requests: Vec<_> = asked
        .borrow()
        .iter()
        .map(|(_, path, line, text)| (path.clone(), *line, text.clone()))
        .collect();
    let wanted = (file.clone(), 2, BYTES.to_owned());
    assert_eq!(requests, [wanted.clone(), wanted]);
    // The host's answers: the first request's is superseded and says nothing, the last one's is
    // said with its line.
    let why = |text: &str| hbs_schema::language::LocalizedText {
        english: text.into(),
        korean: text.into(),
    };
    let numbers: Vec<_> = asked.borrow().iter().map(|(n, ..)| *n).collect();
    for (number, answer) in numbers.into_iter().zip(["앞의 답", "사라짐"]) {
        v.update(|_, cx| {
            s.navigator()
                .update(cx, |n, cx| n.answer_line(number, Err(why(answer)), cx))
        });
    }
    draw(&mut v);
    assert_eq!(*said.borrow(), ["selected.hbt · 2줄 · 사라짐"]);
    said.borrow_mut().clear();
    // The last name, whose file is no input of the run; then a cause without a line.
    press(&mut v, "end");
    press(&mut v, "enter");
    assert_eq!(*said.borrow(), ["쓸 수 없음(파일 알 수 없음)"]);
    let run = Arc::make_mut(halt.current.as_mut().unwrap());
    let debug = Arc::make_mut(run.debug.as_mut().unwrap());
    let stopped = debug.inspection.as_mut().unwrap().stopped_by.as_mut();
    stopped.unwrap().step = None;
    publish(&mut v, &s, halt);
    press(&mut v, "home");
    press(&mut v, "enter");
    assert_eq!(said.borrow().last().unwrap(), "쓸 수 없음(줄 알 수 없음)");
    assert_eq!(asked.borrow().len(), 2);
}

/// The rows of the next halt keep the selection on the same name, and a key brings a row below
/// the panel into view. The slips: a selection left on another name when a row comes above it, a
/// selected row scrolled out of sight.
#[gpui::test]
fn the_selection_stays_on_its_name_and_in_view(cx: &mut TestAppContext) {
    let (mut v, p, s) = panel(cx, Korean);
    v.simulate_resize(gpui::size(gpui::px(800.), gpui::px(220.)));
    let halt = |state| halted(false, state, Some(named(Source::Simulated)));
    publish(&mut v, &s, halt(DebugState::AtFailure));
    click(&mut v, 0, 1);
    press(&mut v, "end");
    let shown = rows(&mut v, &p);
    let last = shown.len() - 1;
    assert!(shown[last].text.starts_with("mode · let"));
    let selector = Box::leak(format!("inspect-row-{last}").into_boxed_str());
    let row = v.debug_bounds(selector).unwrap();
    let panel = v.debug_bounds("run-tabs-column").unwrap();
    assert!(
        row.top() >= panel.top() && row.bottom() <= panel.bottom(),
        "{row:?} in {panel:?}"
    );
    // A breakpoint's halt has no cause: the names stand two rows higher.
    publish(&mut v, &s, halt(DebugState::AtBreakpoint));
    let selected = v.update(|_, cx| p.read(cx).inspect_selected(cx));
    assert_eq!(selected, Some(last - 2));
    assert!(rows(&mut v, &p)[last - 2].text.starts_with("mode · let"));
}

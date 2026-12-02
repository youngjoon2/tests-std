//! Package CALC-G (ADR 0059; `hbs_view_results.md` and `hbs_runs.md`, P2-C): the origin of a
//! computed value with its inputs in the rows of the results view, in their tooltips and in the
//! record walk. The hand record `hbs_runs::fixtures::COMPUTED_RECORD` (version 5) is put in a
//! run folder and opened from disk.
use super::fx_ui2e::{has, open_record, record_folder};
use super::*;
use hbs_view_results::RecordAction;

/// Every row of the shown record with its tooltip, in order: the rows tree draws only what fits,
/// so the rows are paged through.
fn rows_with_tooltips(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
) -> Vec<(String, Option<String>)> {
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("home");
    draw(v);
    let mut rows: Vec<(usize, String, Option<String>)> = Vec::new();
    let mut stalled = 0;
    for _ in 0..100 {
        let before = rows.len();
        let drawn = v.update(|_, cx| view.read(cx).frame().visible_rows);
        for row in drawn.iter() {
            if !rows.iter().any(|(index, ..)| *index == row.index) {
                let tooltip = v
                    .update(|_, cx| view.read(cx).record_tooltip(row.index))
                    .map(|t| t.to_string());
                rows.push((
                    row.index,
                    row.label.as_deref().unwrap_or_default().to_owned(),
                    tooltip,
                ));
            }
        }
        stalled = if rows.len() == before { stalled + 1 } else { 0 };
        if stalled >= 3 {
            break;
        }
        v.simulate_keystrokes("pagedown");
        draw(v);
        draw(v);
    }
    rows.sort_by_key(|(index, ..)| *index);
    rows.into_iter()
        .map(|(_, label, tooltip)| (label, tooltip))
        .collect()
}

/// The tooltip of the row whose words are `label`.
fn tooltip_of(rows: &[(String, Option<String>)], label: &str) -> Option<String> {
    rows.iter()
        .find(|(row, _)| row == label)
        .unwrap_or_else(|| panic!("no row {label}: {rows:#?}"))
        .1
        .clone()
}

/// Acceptance (the origin column, `계산(측정에서)`): a `let` row and a judging line's evidence
/// say the origins of the computed value's inputs, once each in the axis's order; a value of
/// plan values only is `계산`; the tooltip names each argument with its origin a line each; an
/// input that was the 「unknown」 word is said so, in the row and on its argument's line; the
/// indeterminate lines keep `판정 불가(약한 근거)` and their tooltips name the weak arguments.
/// Both languages. Catches the bare `계산` of before CALC-G, inputs in the record's order, a
/// tooltip without the arguments, the 「unknown」 input left out, a list made up for the value of
/// plan values only, and inputs said on a measured value's row.
#[gpui::test]
fn a_computed_value_shows_the_origins_of_its_inputs(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-computed");
    let folder = record_folder(&root, "00000007", fixtures::COMPUTED_RECORD);
    struct Expected {
        lets: [&'static str; 5],
        p_inputs: &'static str,
        evidence: [(&'static str, &'static str); 3],
        weak: [&'static str; 2],
    }
    let korean = Expected {
        lets: [
            "let v · 읽기 main.voltage · 값 12 V · 출처 측정 · 기록 · 사건 2 · 시뮬레이션 · 측정 · 0..0 ns · 가상",
            "let dv · 코드 명령 calc.abs_diff@1 · 출력 value · 값 0.1 V · 출처 계산(측정에서) · 기록 · 사건 4 · 시뮬레이션",
            "let p · 코드 명령 calc.power@1 · 출력 value · 값 6 W · 출처 계산(설정값 되읽기 · 측정에서) · 기록 · 사건 7 · 시뮬레이션",
            "let r · 코드 명령 calc.ratio@1 · 출력 value · 값 75 % · 출처 계산 · 기록 · 사건 9 · 시뮬레이션",
            "let q · 이름 복사 $p · 값 6 W · 출처 계산(설정값 되읽기 · 측정에서) · 기록 · 사건 10 · 시뮬레이션",
        ],
        p_inputs: "\nvoltage · 설정값 되읽기\ncurrent · 측정",
        evidence: [
            (
                "근거 · 0.1 V",
                "사건 5 · 시뮬레이션 · 값 0.1 V · 출처 계산(측정에서) · 표본 1 · 가장 긴 간격 알 수 없음\na · 측정",
            ),
            (
                "근거 · 알 수 없음",
                "사건 11 · 시뮬레이션 · 값 알 수 없음 · 출처 계산(설정값 되읽기에서) · 근원 값 알 수 없음 · 표본 1 · 가장 긴 간격 알 수 없음\nstate · 설정값 되읽기 · 값 알 수 없음",
            ),
            (
                "근거 · 알 수 없음",
                "사건 12 · 시뮬레이션 · 값 알 수 없음 · 출처 계산(지령(미확인) · 측정에서) · 표본 1 · 가장 긴 간격 알 수 없음\na · 지령(미확인)\nb · 측정",
            ),
        ],
        weak: [
            "시뮬레이션 실행 · 판정 불가(약한 근거) · 10줄",
            "시뮬레이션 실행 · 판정 불가(약한 근거) · 11줄",
        ],
    };
    let english = Expected {
        lets: [
            "let v · Reading main.voltage · Value 12 V · Origin Measurement · Record · event 2 · Simulation · Measurement · 0..0 ns · Virtual",
            "let dv · Code command calc.abs_diff@1 · Output value · Value 0.1 V · Origin Computed (from Measurement) · Record · event 4 · Simulation",
            "let p · Code command calc.power@1 · Output value · Value 6 W · Origin Computed (from Setpoint readback · Measurement) · Record · event 7 · Simulation",
            "let r · Code command calc.ratio@1 · Output value · Value 75 % · Origin Computed · Record · event 9 · Simulation",
            "let q · Name copy $p · Value 6 W · Origin Computed (from Setpoint readback · Measurement) · Record · event 10 · Simulation",
        ],
        p_inputs: "\nvoltage · Setpoint readback\ncurrent · Measurement",
        evidence: [
            (
                "evidence · 0.1 V",
                "Event 5 · Simulation · Value 0.1 V · Origin Computed (from Measurement) · Samples 1 · Longest gap unknown\na · Measurement",
            ),
            (
                "evidence · Unknown",
                "Event 11 · Simulation · Value Unknown · Origin Computed (from Setpoint readback) · Input value Unknown · Samples 1 · Longest gap unknown\nstate · Setpoint readback · Value Unknown",
            ),
            (
                "evidence · Unknown",
                "Event 12 · Simulation · Value Unknown · Origin Computed (from Commanded (unconfirmed) · Measurement) · Samples 1 · Longest gap unknown\na · Commanded (unconfirmed)\nb · Measurement",
            ),
        ],
        weak: [
            "Simulation run · Indeterminate (Weak evidence) · line 10",
            "Simulation run · Indeterminate (Weak evidence) · line 11",
        ],
    };
    for (lang, expected) in [
        (hbs_ui::UiLanguage::Korean, korean),
        (hbs_ui::UiLanguage::English, english),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = rows_with_tooltips(&mut v, &view);
        let labels: Vec<String> = rows.iter().map(|(label, _)| label.clone()).collect();
        for line in expected.lets.iter().chain(&expected.weak) {
            assert!(has(&labels, line), "{lang:?} {line}: {rows:#?}");
        }
        // The tooltip of a computed `let` names its arguments, a line each; a measured value's
        // row and a value of plan values only name none.
        let [v_row, dv, p, r, q] = expected.lets;
        assert_eq!(
            tooltip_of(&rows, p),
            Some(format!("{p}{}", expected.p_inputs)),
            "{lang:?}"
        );
        assert_eq!(
            tooltip_of(&rows, q),
            Some(format!("{q}{}", expected.p_inputs)),
            "{lang:?}"
        );
        assert!(
            tooltip_of(&rows, dv)
                .is_some_and(|t| t.ends_with("\na · 측정") || t.ends_with("\na · Measurement")),
            "{lang:?}: {rows:#?}"
        );
        assert_eq!(tooltip_of(&rows, v_row), None, "{lang:?}");
        assert_eq!(tooltip_of(&rows, r), None, "{lang:?}");
        // The evidence of the judging lines, in record order, with their arguments.
        let evidence: Vec<&Option<String>> = rows
            .iter()
            .filter(|(label, _)| expected.evidence.iter().any(|(row, _)| row == label))
            .map(|(_, tooltip)| tooltip)
            .collect();
        let wanted: Vec<Option<String>> = expected
            .evidence
            .iter()
            .map(|(_, tooltip)| Some((*tooltip).to_owned()))
            .collect();
        assert_eq!(
            evidence.into_iter().cloned().collect::<Vec<_>>(),
            wanted,
            "{lang:?}: {rows:#?}"
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance (the record walk): standing at a computed `let` (the copy `q` of line 9; the walk
/// stands at a line's first event, so at line 7 on its `command_value`) the walk's position line
/// says its origin with its inputs, the row's words. Catches a walk that keeps the bare `계산`.
#[gpui::test]
fn the_record_walk_at_a_computed_let_names_its_inputs_origins(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-computed-walk");
    let folder = record_folder(&root, "00000007", fixtures::COMPUTED_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &folder);
    let mut said = None;
    let mut stood = Vec::new();
    for _ in 0..20 {
        v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::StepIn, cx)))
            .unwrap_or_else(|e| panic!("{e:?} after {stood:?}"));
        draw(&mut v);
        let frame = v.update(|_, cx| view.read(cx).frame());
        stood.push((
            frame.position.as_ref().map(|p| p.number),
            frame.position_words.clone(),
        ));
        if frame.position.map(|p| p.number) == Some(10) {
            said = frame.position_words.map(|w| w.to_string());
            break;
        }
    }
    let said = said.unwrap_or_else(|| panic!("the walk did not stand at event 10: {stood:?}"));
    assert!(
        said.ends_with(
            " · let q · 이름 복사 $p · 값 6 W · 출처 계산(설정값 되읽기 · 측정에서) · 기록 · 사건 10 · 시뮬레이션"
        ),
        "{said}"
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

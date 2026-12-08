#[gpui::test]
fn result_tree_gives_failures_and_every_recorded_end_their_distinct_words(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::Focusable;
    use hbs_runs::{RecordedDetails, RunResults};
    use std::{collections::BTreeMap, sync::Arc};
    let (mut visual, view, _) = crate::support::open(cx);
    use hbs_record::{EndState, FileResult};
    use hbs_runs::fixtures::pass_results;
    use hbs_ui::icons::Icon;
    let pass = pass_results();
    let mut folded = pass.result().clone();
    let test = &mut folded.tests[0];
    test.setup_failed = true;
    test.cleanup_failed = true;
    test.engine_released = true;
    test.file_setup_failed = true;
    let digest = test.step.input.clone();
    folded.files.push(FileResult {
        input: digest.clone(),
        setup_failed: true,
        cleanup_failed: true,
        engine_released: true,
        slot_overruns: Vec::new(),
        setup: None,
        teardown: None,
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    });
    let ends = [
        EndState::Confirmed,
        EndState::Commanded,
        EndState::Failed,
        EndState::Unknown,
    ]
    .map(|state| {
        let mut end = pass.end_states()[0].clone();
        end.channel.state = state;
        end
    });
    let known = RunResults::new(
        Arc::new(pass.header().clone()),
        Arc::new(folded),
        RecordedDetails {
            end_states: ends.into(),
            ..Default::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    super::show(&mut visual, &view, known);
    visual.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    let mut labels = BTreeMap::new();
    for key in ["home", "pagedown", "end"] {
        visual.simulate_keystrokes(key);
        super::draw(&mut visual);
        let rows = visual.update(|_, cx| view.read(cx).frame().visible_rows);
        for row in rows.iter() {
            if let Some(label) = &row.label {
                labels.insert(label.to_string(), row.icon);
            }
        }
    }
    for word in ["준비 실패", "정리 실패", "엔진이 해제", "파일 준비 실패"] {
        let text = format!("Power on draws nominal current · {word}");
        assert!(labels.get(&text) == Some(&Some(Icon::Warning)), "{text}");
    }
    for word in ["정리 실패", "엔진이 해제", "파일 준비 실패"] {
        let text = format!("{} · {word}", digest.as_str());
        assert!(labels.get(&text) == Some(&Some(Icon::Warning)), "{text}");
    }
    for word in ["확인됨", "지령됨(확인 불가)", "실패", "알 수 없음"] {
        let prefix = format!("main · 1 · {word} · 시뮬레이션 · 사건 ");
        assert!(
            labels
                .iter()
                .any(|(text, icon)| text.starts_with(&prefix) && *icon == Some(Icon::Info)),
            "{prefix}"
        );
    }
}

#[gpui::test]
fn a_recorded_arm_refusal_keeps_the_reason_time_and_clock(cx: &mut gpui::TestAppContext) {
    use hbs_record::{ArmEvent, ArmState};
    use hbs_runs::{RecordedDetails, RunResults, fixtures::pass_results};
    use hbs_schema::{ClockName, Detail, Nanos};
    use hbs_ui::icons::Icon;
    use std::sync::Arc;

    let (mut visual, view, _) = crate::support::open(cx);
    for (reason, word) in [
        (
            Some(Detail {
                kind: "confirmation".into(),
                text: Some("승인하지 않음".into()),
            }),
            "무장 거부 · confirmation · 엔진 원문: 승인하지 않음 · 기록 · 42 ns · 엔진",
        ),
        (None, "무장 거부 · 알 수 없음 · 기록 · 42 ns · 엔진"),
    ] {
        let mut folded = hbs_record::fixtures::result_nothing();
        folded.arm_refusal = Some(ArmEvent {
            state: ArmState::Refused,
            reason,
            at: Nanos(42),
            clock: ClockName::Engine,
        });
        let result = RunResults::new(
            Arc::new(pass_results().header().clone()),
            Arc::new(folded),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from([]),
        );
        super::show(&mut visual, &view, result);
        let visible = visual.update(|_, cx| view.read(cx).frame().visible_rows);
        assert!(
            visible
                .iter()
                .any(|row| row.label.as_deref() == Some(word) && row.icon == Some(Icon::Warning)),
            "{word}"
        );
    }
}

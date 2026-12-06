//! FX-UI2 (judgment 96): the results and the history show the run's context from its record
//! header (FR-UXB-9) and the causes of node errors and refused calls (FR-GAP-7).
use super::*;
use hbs_record::{
    ActionEvent, ActionOutcome, LimitRefusal, LineLimitNote, LineQuantity, NodeErrorEvent,
    NodePhase, PackItem, PackRef, RefusalError,
};
use hbs_runs::RecordedProblem;
use hbs_schema::{Detail, Digest, Name, Quantity, TypeName, UnitTable};

fn labels(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<String> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .filter_map(|r| r.label.as_ref().map(|l| l.to_string()))
            .collect()
    })
}

#[gpui::test]
fn an_opened_record_shows_its_dut_files_selection_flags_and_pack_states(cx: &mut TestAppContext) {
    let (mut v, view, _) = crate::support::open(cx);
    let pass = fixtures::pass_results();
    let mut header = pass.header().clone();
    header.flags = vec!["debug".into(), "development_pack".into()];
    header.selection.tests = vec!["Banner".into()];
    header.packs = vec![PackItem::Pack(PackRef {
        id: TypeName::new("example").unwrap(),
        version: "1.0.0".into(),
        digest: Digest::new(&format!("sha256:{}", "d".repeat(64))).unwrap(),
        state: "development".into(),
    })];
    let profile = header
        .inputs
        .iter()
        .find(|i| i.kind == hbs_record::InputKind::Dut)
        .unwrap()
        .path
        .clone();
    let test = header
        .inputs
        .iter()
        .find(|i| i.kind == hbs_record::InputKind::Test)
        .unwrap()
        .path
        .clone();
    let name = header.dut.name.as_str().to_owned();
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(pass.result().clone()),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([]),
    );
    show(&mut v, &view, record);
    let rows = super::fx_ui2e::panel_rows(&mut v, &view, true);
    for expected in [
        format!("DUT 프로필 · {name} · {profile}"),
        format!("테스트 파일 · {test}"),
        "선택 · 테스트 Banner".to_owned(),
        "플래그 · 디버그 실행, 개발 중인 팩".to_owned(),
        "팩 · example 1.0.0 · 개발 중".to_owned(),
    ] {
        assert!(rows.contains(&expected), "{expected}: {rows:?}");
    }
    v.update(|w, cx| view.read(cx).detail_focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("end");
    draw(&mut v);
    let pack = v.update(|_, cx| {
        view.read(cx)
            .frame()
            .detail_rows
            .iter()
            .find(|r| r.label.as_deref() == Some("팩 · example 1.0.0 · 개발 중"))
            .and_then(|r| r.icon)
    });
    // A pack used as it was not permitted does not look like a permitted one.
    assert_eq!(pack, Some(hbs_ui::icons::Icon::Warning));
}

#[gpui::test]
fn history_rows_name_the_dut_files_and_selection_of_each_run(cx: &mut TestAppContext) {
    let (mut visual, view, services) = crate::support::open(cx);
    let history = fixtures::history();
    let hbs_runs::HistoryState::Ready(entries) = &history.history else {
        panic!("ready hand history required");
    };
    let header = entries[0].header.clone().unwrap();
    visual.update(|_, cx| {
        services
            .runs()
            .update(cx, |s, cx| fixtures::publish(s, history, cx));
    });
    draw(&mut visual);
    let frame = visual.update(|_, cx| view.read(cx).frame());
    let test = header
        .inputs
        .iter()
        .find(|i| i.kind == hbs_record::InputKind::Test)
        .unwrap()
        .path
        .clone();
    assert!(
        visual
            .update(|_, cx| view.read(cx).history_tooltip(0))
            .unwrap()
            .ends_with(&format!(
                "DUT {} · {test} · 선택 · 모든 테스트",
                header.dut.name.as_str()
            ))
    );
    assert!(
        frame.history_rows[0]
            .label
            .as_ref()
            .unwrap()
            .ends_with(header.dut.name.as_str())
    );
    assert!(
        frame.history_rows[1]
            .label
            .as_ref()
            .unwrap()
            .ends_with("DUT 알 수 없음")
    );
}

#[gpui::test]
fn node_errors_and_refused_calls_show_their_line_and_cause(cx: &mut TestAppContext) {
    let (mut v, view, _) = crate::support::open(cx);
    let pass = fixtures::pass_results();
    let input = pass.header().inputs[0].input.clone();
    let step = |line| hbs_schema::StepRef {
        input: input.clone(),
        line,
        path: vec![],
    };
    let volts = |text| LineQuantity::Known(Quantity::parse(text, &UnitTable::product()).unwrap());
    let refusal = RefusalError::LimitRefused(vec![LimitRefusal::BelowRatingMin(LineLimitNote {
        limit: "rating.voltage".into(),
        limit_kind: Name::new("voltage").unwrap(),
        bound: volts("6 V"),
        got: volts("2 V"),
        from: "arg:voltage".into(),
    })]);
    let problems = [
        RecordedProblem::NodeError {
            number: 32,
            source: Source::Simulated,
            event: NodeErrorEvent {
                step: step(7),
                phase: NodePhase::Wait,
                cause: Detail {
                    kind: "value_unavailable".into(),
                    text: Some("example unresolved expression".into()),
                },
                value: None,
            },
        },
        RecordedProblem::Refused {
            number: 9,
            source: Source::Simulated,
            action: ActionEvent {
                step: step(4),
                role: Name::new("main").unwrap(),
                verb: Name::new("set").unwrap(),
                args: vec![],
                t: None,
                clock: None,
                outcome: ActionOutcome::Refused(refusal.clone()),
                below_min: vec![],
                detail: None,
                engine_release: false,
            },
            refusal,
        },
    ];
    let record = RunResults::new(
        Arc::new(pass.header().clone()),
        Arc::new(pass.result().clone()),
        RecordedDetails {
            problems: problems.into(),
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    show(&mut v, &view, record);
    let rows = labels(&mut v, &view);
    for expected in [
        "노드 오류 · 7줄 · wait · value_unavailable · 엔진 원문: example unresolved expression · 기록 · 사건 32 · 시뮬레이션",
        "가드 거부 · 4줄 · main.set · 정격 하한 미만 · rating.voltage · 2 V < 6 V · arg:voltage · 기록 · 사건 9 · 시뮬레이션",
    ] {
        assert!(rows.iter().any(|r| r == expected), "{expected}: {rows:?}");
    }
}

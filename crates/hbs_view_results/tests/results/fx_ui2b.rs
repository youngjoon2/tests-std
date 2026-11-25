//! FX-UI2b (judgment 96): a cause row (a node error, a refused call) goes to its line as a
//! result row does (FR-GAP-7), and every row names the file of its line (FR-UXB-26).
use super::*;
use hbs_record::{NodeErrorEvent, NodePhase};
use hbs_runs::RecordedProblem;
use hbs_schema::Detail;

/// The hand pass record, its test input at `path` with the bytes `old`, and one node error on
/// line 3 of that input.
fn with_cause(path: &Path, old: &str) -> RunResults {
    let p = fixtures::pass_results();
    let step = p.result().tests[0].step.clone();
    let mut h = p.header().clone();
    h.inputs
        .iter_mut()
        .find(|i| i.input == step.input)
        .unwrap_or_else(|| panic!("hand record does not declare its test input"))
        .path = path.to_string_lossy().into_owned();
    let old = TextDocument::parse(old.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    let problems = [RecordedProblem::NodeError {
        number: 32,
        source: Source::Simulated,
        event: NodeErrorEvent {
            step: hbs_schema::StepRef {
                line: 3,
                ..step.clone()
            },
            phase: NodePhase::Wait,
            cause: Detail {
                kind: "value_unavailable".into(),
                text: None,
            },
            value: None,
        },
    }];
    RunResults::new(
        Arc::new(h),
        Arc::new(p.result().clone()),
        RecordedDetails {
            problems: problems.into(),
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([StoredText {
            digest: step.input,
            text: Ok(Arc::new(old)),
        }]),
    )
}

/// Catches a cause row that Enter does not take to its line (FR-GAP-7: before, only a result
/// row asked the navigator for its line) and a row detail without its file (FR-UXB-26).
#[gpui::test]
fn enter_on_a_cause_row_asks_for_its_line_and_every_row_names_its_file(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-cause-line");
    let path = root.join("cause.hbt");
    let old = "test First\n  main.on\n  wait until main.ready timeout 1 s\n";
    fs::write(&path, old).unwrap();
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    show(&mut v, &view, with_cause(&path, old));
    let rows = v.update(|_, cx| view.read(cx).frame().visible_rows);
    let cause = rows
        .iter()
        .position(|r| {
            r.label
                .as_deref()
                .is_some_and(|l| l.starts_with("노드 오류 · 줄 3 · "))
        })
        .unwrap_or_else(|| panic!("no cause row: {rows:?}"));
    assert_eq!(
        rows[cause].detail.as_deref(),
        Some("cause.hbt · 줄 3 · 문서가 열려 있지 않음")
    );
    let first = v.update(|_, cx| view.read(cx).frame().shown.unwrap().rows[0].clone());
    assert_eq!(first.file.as_deref(), Some("cause.hbt"));
    assert!(
        rows.iter().any(|r| r.detail.as_deref()
            == Some(&format!("cause.hbt · 줄 {} · 문서가 열려 있지 않음", first.step.line)[..])),
        "{rows:?}"
    );
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("home");
    for _ in 0..rows[cause].index {
        v.simulate_keystrokes("down");
    }
    v.simulate_keystrokes("enter");
    v.run_until_parked();
    let requests = probe.requests.borrow().clone();
    assert_eq!(
        requests.len(),
        1,
        "Enter on the cause row asked for no line"
    );
    assert_eq!(requests[0].path.as_ref(), path.as_path());
    assert_eq!(requests[0].line, 3);
    assert_eq!(requests[0].recorded.as_bytes(), old.as_bytes());
    // While the answer is awaited the row says it is looking, then it links to the open line.
    v.update(|_, cx| svc.documents().update(cx, |d, cx| d.open(&path, cx)))
        .unwrap();
    draw(&mut v);
    let link = v.update(|_, cx| view.read(cx).frame().shown.unwrap().causes[0].link.clone());
    assert!(matches!(link, LinkState::Same(_)), "{link:?}");
    fs::remove_dir_all(root).unwrap();
}

//! T090: real child double, never a real hilbench installation. Uses the existing
//! repository TS-11/12 supervisor unchanged; no production double dependency.
use super::*;
use crate::knowledge::{KnowledgeProfile, KnowledgeSource, LoadedKnowledge};
use hbs_debug::{Location, Operation, PauseReason, PendingStop};
use hbs_hilbench as hb;
#[path = "../../../fixtures/live_run.rs"]
mod fixture_input;

#[path = "../../../../hbs_hilbench_double/tests/support/bounded.rs"]
mod bounded;
#[path = "../../../../hbs_hilbench_double/tests/support/directory.rs"]
mod directory;

fn loaded(exe: &Path, workspace: &Path) -> Arc<LoadedKnowledge> {
    let query = |query| {
        bounded::block_on(
            hb::Request::new(Some(exe.into()), workspace.into(), query)
                .unwrap()
                .execute(),
        )
        .unwrap()
    };
    let hb::Reply::Capabilities(capabilities) = query(hb::Query::Capabilities) else {
        panic!()
    };
    let hb::Reply::Catalog(catalog) = query(hb::Query::Catalog) else {
        panic!()
    };
    let hb::Reply::KbStatus(kb) = query(hb::Query::KbStatus) else {
        panic!()
    };
    let snapshot = Arc::new(hb::KnowledgeSnapshot::new(capabilities, catalog, kb).unwrap());
    Arc::new(LoadedKnowledge {
        source: KnowledgeSource {
            executable: exe.into(),
            root: workspace.into(),
            default_location: false,
            profile: KnowledgeProfile::Unsupported,
        },
        catalog: Arc::new(snapshot.catalog().clone()),
        snapshot,
        surrogate: Some("job-debug".into()),
        contracts: hb::DebugFeature::Start.contracts().to_vec(),
    })
}
fn view(model: &RunModel, id: RunId) -> Arc<LiveRunSnapshot> {
    model
        .observer()
        .snapshot()
        .records
        .into_iter()
        .find(|r| r.id == id)
        .unwrap()
        .debug
        .unwrap()
}
fn paused(model: &RunModel, id: RunId, tc: u64, sequence: u64, reason: PauseReason) {
    let view = view(model, id);
    assert_eq!(
        view.position.location,
        Location::SlotBoundary(hbs_plan::SlotKey { tc, sequence })
    );
    let state = view.snapshot.as_ref().unwrap();
    assert_eq!(state.reason, Some(reason));
    assert_eq!(state.paused_ms.as_ref().unwrap().as_str(), "4200");
    assert_eq!(state.max_pause_ms.as_ref().unwrap().as_str(), "600000");
    assert!(view.error.is_none());
    assert!(view.events_stopped.is_none());
}

#[test]
fn proposal_double_entry_step_continue_breakpoint_pause_and_terminal() {
    if bounded::supervise() {
        return;
    }
    let fixture = Fixture::new();
    // The MCP contract takes ordinary drive paths. The shared filesystem-only
    // fixture uses verbatim canonical paths; give this client its explicit path spelling.
    let fixture_root = std::path::absolute(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(fixture.root.file_name().unwrap()),
    )
    .unwrap();
    let workspace = fixture_root.join("workspace");
    let target =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/hbs_hilbench_double.exe");
    let exe = fixture_root.join("hbs_hilbench_double-job-debug.exe");
    fs::copy(&target, &exe).expect("build the workspace double before this contract test");
    // The double scenario's documented fake slots; no hardware values.
    fs::write(workspace.join("fake.csv"), fixture_input::CSV).unwrap();
    let file = crate::open_file(&workspace.join("fake.csv")).unwrap();
    let input = MockRun {
        script: file.disk.path().to_owned(),
        bench_config: None,
        elf_path: None,
        report: None,
    };
    let disk = file.disk;
    let editor = Editor::new(file.document);
    let (mut model, driver) = RunModel::open(workspace.clone(), Some(&fixture.directory()));
    model.set_debug_knowledge(Some(loaded(&exe, &workspace)));
    let mut pool = LocalPool::new();
    pool.spawner().spawn_local(driver).unwrap();
    pool.run_until(model.connect(Some(exe))).unwrap();
    assert!(model.debug_support().is_available());
    let options = fixture_input::options();
    let id = pool
        .run_until(model.start_debug(
            &disk,
            editor.document(),
            stamp(&editor),
            input,
            options,
            Duration::ZERO,
        ))
        .unwrap();
    paused(&model, id, 1, 1, PauseReason::Entry);
    assert!(!view(&model, id).received_breakpoints.as_ref().unwrap()[1].verified);
    pool.run_until(model.poll_job(Duration::ZERO)).unwrap();
    let mut previous = view(&model, id).after_seq.clone();
    pool.run_until(model.debug_control(id, Operation::StepOver))
        .unwrap();
    assert_eq!(
        view(&model, id).snapshot.as_ref().unwrap().pending_stop,
        Some(PendingStop::Slot)
    );
    pool.run_until(model.poll_job(Duration::from_secs(1)))
        .unwrap();
    paused(&model, id, 1, 2, PauseReason::Step);
    assert!(view(&model, id).after_seq > previous);
    previous = view(&model, id).after_seq.clone();
    pool.run_until(model.debug_control(id, Operation::Continue))
        .unwrap();
    pool.run_until(model.poll_job(Duration::from_secs(2)))
        .unwrap();
    paused(&model, id, 2, 1, PauseReason::Breakpoint);
    assert!(view(&model, id).after_seq > previous);
    pool.run_until(model.debug_control(id, Operation::Continue))
        .unwrap();
    pool.run_until(model.debug_control(id, Operation::Pause))
        .unwrap();
    assert_eq!(
        view(&model, id).snapshot.as_ref().unwrap().pending_stop,
        Some(PendingStop::Slot)
    );
    let pending = model
        .request_debug_breakpoints(
            id,
            &DebugDocument::csv(editor.snapshot()),
            &[
                BreakpointInput::Slot(hbs_plan::SlotKey { tc: 3, sequence: 1 }),
                BreakpointInput::Slot(hbs_plan::SlotKey { tc: 9, sequence: 9 }),
            ],
        )
        .unwrap();
    let reply = pool.run_until(pending);
    model.finish_debug_control(reply).unwrap();
    pool.run_until(model.poll_job(Duration::from_secs(3)))
        .unwrap();
    paused(&model, id, 2, 2, PauseReason::PauseRequest);
    pool.run_until(model.debug_control(id, Operation::Continue))
        .unwrap();
    pool.run_until(model.poll_job(Duration::from_secs(4)))
        .unwrap();
    paused(&model, id, 3, 1, PauseReason::Breakpoint);
    pool.run_until(model.debug_control(id, Operation::Continue))
        .unwrap();
    pool.run_until(model.poll_job(Duration::from_secs(5)))
        .unwrap();
    let end = view(&model, id);
    assert_eq!(end.position.location, Location::JobEnd);
    assert_eq!(end.after_seq.as_str(), "30");
    assert_eq!(end.events.len(), 30);
    assert_eq!(end.dropped_events, 0);
    assert!(
        end.events
            .iter()
            .enumerate()
            .all(|(i, event)| event.seq.as_str() == (i + 1).to_string())
    );
    assert!(end.events.iter().any(|e| e.source_line.is_some()));
    assert!(end.events_stopped.is_none());
    assert!(!model.query_due(Duration::from_secs(90)));
    let record = model.record(id).unwrap();
    let data: Value =
        serde_json::from_str(record.snapshot.as_ref().unwrap().data.as_str()).unwrap();
    assert_eq!(data["placeholder-control-count"], 7);
    assert!(
        !end.events_evidence
            .arguments
            .as_ref()
            .unwrap()
            .contains("wait_ms")
    );
    pool.run_until(model.close()).unwrap();
    drop(model);
    drop(pool);
}

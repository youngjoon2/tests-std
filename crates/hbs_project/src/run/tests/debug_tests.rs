use super::*;
use crate::knowledge::{KnowledgeProfile, KnowledgeSource, LoadedKnowledge};
use hbs_debug::{Location, Operation, SlotBreakpoints};
use hbs_hilbench as hb;

#[derive(Default)]
pub(super) struct DebugPeer {
    pub starts: Vec<hb::DebugOptions>,
    pub controls: Vec<(JobId, hb::DebugControl)>,
    pub control_replies: VecDeque<(hb::DebugControlOutcome, Option<Message>)>,
    pub event_requests: Vec<(JobId, hb::DebugEventsRequest)>,
    pub event_replies: VecDeque<hb::DebugEventsOutcome>,
    pub missing_tools: bool,
}
impl DebugPeer {
    pub fn availability(&self, capabilities: &hb::Capabilities) -> hb::DebugAvailability {
        let data: Value = serde_json::from_str(include_str!(
            "../../../../hbs_hilbench/fixtures/debug-tools.json"
        ))
        .unwrap();
        let tools = hbs_rpc::mcp::ToolList {
            tools: if self.missing_tools {
                vec![]
            } else {
                data["tools"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| serde_json::value::RawValue::from_string(v.to_string()).unwrap())
                    .collect()
            },
            pages: vec![],
        };
        hb::DebugAvailability::assess(capabilities, &tools)
    }
}
pub(super) fn debug_record(
    record: JobRecord,
    feature: hb::DebugFeature,
    availability: hb::DebugAvailability,
) -> hb::DebugRecord {
    hb::DebugRecord {
        feature,
        workspace: record.workspace,
        protocol_version: record.protocol_version,
        tool: record.tool,
        arguments: record.arguments,
        availability,
    }
}
fn decode(query: hb::Query, bytes: &[u8]) -> hb::Reply {
    query
        .decode(&hbs_rpc::Output {
            stdout: bytes.into(),
            stderr: vec![],
            exit: hbs_rpc::Exit { code: Some(0) },
        })
        .unwrap()
}
fn knowledge(features: Value, exe: PathBuf) -> Arc<LoadedKnowledge> {
    let hb::Reply::Capabilities(caps) = decode(
        hb::Query::Capabilities,
        json!({"schema":1,"features":features})
            .to_string()
            .as_bytes(),
    ) else {
        panic!()
    };
    let hb::Reply::Catalog(catalog) = decode(
        hb::Query::Catalog,
        include_bytes!("../../../../hbs_hilbench/fixtures/catalog.json"),
    ) else {
        panic!()
    };
    let hb::Reply::KbStatus(kb) = decode(
        hb::Query::KbStatus,
        include_bytes!("../../../../hbs_hilbench/fixtures/kb-status.json"),
    ) else {
        panic!()
    };
    let snapshot = Arc::new(hb::KnowledgeSnapshot::new(caps, catalog, kb).unwrap());
    Arc::new(LoadedKnowledge {
        source: KnowledgeSource {
            executable: exe,
            root: "C:/FAKE-ONLY".into(),
            default_location: false,
            profile: KnowledgeProfile::Unsupported,
        },
        catalog: Arc::new(snapshot.catalog().clone()),
        snapshot,
        surrogate: None,
        contracts: vec![],
    })
}
fn features() -> Value {
    json!({"debug_control":{"schema":1,"pause_points":["slot_start"],"modes":["mock"]}})
}
fn enable(h: &mut Harness) {
    h.model.set_debug_knowledge(Some(knowledge(
        features(),
        r"C:\FAKE-ONLY\fake-hilbench.exe".into(),
    )));
}
fn options() -> DebugStart {
    DebugStart {
        pause_on_entry: true,
        breakpoints: vec![],
    }
}
fn debug_value(state: &str, pause: u64, last: u64) -> Value {
    json!({"state":state,"pause_seq":pause,"next_slot":{"tc":1,"sequence":1},"pending_stop":"none","paused_ms":4200,"max_pause_ms":600000,"breakpoints":[],"last_event_seq":last})
}
fn started_debug(value: Option<Value>) -> StartOutcome {
    let mut data = json!({"job_id":job_id().as_str(),"status":"running"});
    if let Some(debug) = value {
        data["debug"] = debug;
    }
    StartOutcome::decode(&data_message(data))
}
fn job_debug(state: &str, value: Value) -> GetJobOutcome {
    GetJobOutcome::decode(
        &data_message(json!({"status":state,"debug":value})),
        &job_id(),
    )
}
fn event(seq: u64, tc: Value, sequence: Value) -> hb::DebugEvent {
    hb::DebugEvent {
        seq: hb::DebugNumber::new(seq),
        t_ms: hb::DebugNumber::new(17),
        kind: hb::DebugEventKind::SlotStarted,
        fields: [("tc".into(), raw(tc)), ("sequence".into(), raw(sequence))].into(),
        source_line: Some(raw(json!({"fake":"opaque"}))),
        raw: raw(json!({"fake_event":seq})),
    }
}
fn page(events: Vec<hb::DebugEvent>) -> hb::DebugEventsOutcome {
    hb::DebugEventsOutcome::Events(hb::DebugEvents {
        last_seq: hb::DebugNumber::new(
            events
                .last()
                .map(|e| e.seq.as_str().parse().unwrap())
                .unwrap_or(0),
        ),
        events,
        more: false,
        data: raw(json!({"fake":"events"})),
    })
}
fn start(h: &mut Harness, disk: &DiskSnapshot, editor: &Editor, input: MockRun) -> RunId {
    h.pool
        .run_until(h.model.start_debug(
            disk,
            editor.document(),
            stamp(editor),
            input,
            options(),
            Duration::ZERO,
        ))
        .unwrap()
}
fn view(h: &Harness, id: RunId) -> Arc<LiveRunSnapshot> {
    h.model
        .observer()
        .snapshot()
        .records
        .into_iter()
        .find(|r| r.id == id)
        .unwrap()
        .debug
        .unwrap()
}
fn control_reply(value: Value) -> (hb::DebugControlOutcome, Option<Message>) {
    let message = data_message(json!({"status":"running","debug":value}));
    (
        hb::DebugControlOutcome::decode(&message, &job_id()),
        Some(message),
    )
}

#[test]
fn support_preserves_each_reason_and_document_start_requirements() {
    let fixture = Fixture::new();
    let (disk, mut editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::KnowledgeAbsent
    ));
    enable(&mut h);
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::NotConnected
    ));
    h.connect();
    assert!(
        h.model
            .debug_start_availability(&disk, editor.document())
            .is_ok()
    );
    h.model
        .set_debug_knowledge(Some(knowledge(features(), "C:/FAKE-OTHER.exe".into())));
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::ExecutableMismatch { .. }
    ));
    h.model.set_debug_knowledge(Some(knowledge(
        json!({}),
        r"C:\FAKE-ONLY\fake-hilbench.exe".into(),
    )));
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::Client(hb::DebugAvailability {
            result: Err(hb::DebugUnavailableReason::CapabilityAbsent),
            ..
        })
    ));
    let mut no_mock = features();
    no_mock["debug_control"]["modes"] = json!(["hardware"]);
    h.model.set_debug_knowledge(Some(knowledge(
        no_mock,
        r"C:\FAKE-ONLY\fake-hilbench.exe".into(),
    )));
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::Client(hb::DebugAvailability {
            result: Err(hb::DebugUnavailableReason::MockAbsent),
            ..
        })
    ));
    enable(&mut h);
    h.plan().debug.missing_tools = true;
    enable(&mut h);
    assert!(matches!(
        h.model.debug_support(),
        DebugSupport::Client(hb::DebugAvailability {
            result: Err(hb::DebugUnavailableReason::Tool { .. }),
            ..
        })
    ));
    h.plan().debug.missing_tools = false;
    enable(&mut h);
    edit(&mut editor);
    assert!(matches!(
        h.model.debug_start_availability(&disk, editor.document()),
        Err(RunError::UnsavedChanges)
    ));
    editor.undo().unwrap();
    fs::write(disk.path(), b"fake changed externally").unwrap();
    assert!(matches!(
        h.model.debug_start_availability(&disk, editor.document()),
        Err(RunError::ExternalChange(_))
    ));
    fs::write(disk.path(), SOURCE).unwrap();
    h.plan().starts.push_back(started_debug(None));
    let id = start(&mut h, &disk, &editor, input);
    assert!(
        matches!(h.model.debug_start_availability(&disk, editor.document()), Err(RunError::Blocked(run)) if run == id)
    );
    assert_eq!(view(&h, id).position.location, Location::LiveUnknown);
}

#[test]
fn query_timing_cursor_terminal_drain_and_snapshot_fields_use_observations_only() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 0))));
    let id = start(&mut h, &disk, &editor, input);
    let initial = view(&h, id);
    assert_eq!(
        initial.position.location,
        Location::SlotBoundary(hbs_plan::SlotKey { tc: 1, sequence: 1 })
    );
    assert_eq!(initial.document_matches, Some(true));
    assert_eq!(
        initial
            .snapshot
            .as_ref()
            .unwrap()
            .paused_ms
            .as_ref()
            .unwrap()
            .as_str(),
        "4200"
    );
    assert_eq!(
        h.model
            .debug_session(id)
            .unwrap()
            .plan()
            .inputs
            .document_source
            .as_bytes(),
        SOURCE
    );
    h.plan().gets.extend([
        job_debug("running", debug_value("paused", 1, 0)),
        job_debug("running", debug_value("running", 1, 1)),
        job_debug("passed", debug_value("running", 1, 2)),
    ]);
    h.plan().debug.event_replies.extend([
        page(vec![event(1, json!(1), json!(1))]),
        page(vec![event(2, json!(1), json!(1))]),
    ]);
    h.plan().summaries.push_back(Err(unknown()));
    assert!(h.poll(0));
    assert!(!h.poll(999));
    assert!(h.plan().debug.event_requests.is_empty());
    assert!(h.poll(1000));
    assert!(!h.poll(1999));
    assert!(h.poll(2000));
    assert!(!h.poll(9000));
    assert_eq!(h.plan().get_ids.len(), 3);
    let peer = h.plan();
    assert_eq!(
        peer.debug
            .event_requests
            .iter()
            .map(|(_, r)| r.after_seq.as_str())
            .collect::<Vec<_>>(),
        ["0", "1"]
    );
    assert!(
        peer.debug
            .event_requests
            .iter()
            .all(|(_, r)| r.wait_ms.is_none() && r.limit.is_none())
    );
    drop(peer);
    let snapshot = view(&h, id);
    assert_eq!(snapshot.position.location, Location::JobEnd);
    assert_eq!(snapshot.events.len(), 2);
    assert_eq!(snapshot.terminal.as_ref().unwrap().status, "passed");
    assert!(snapshot.events_stopped.is_none());
}

#[test]
fn rejected_event_batch_stops_only_events_and_bad_slot_tokens_stay_raw() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan().starts.push_back(started_debug(None));
    let id = start(&mut h, &disk, &editor, input);
    h.plan()
        .gets
        .extend((0..3).map(|_| job_debug("running", debug_value("running", 1, 3))));
    h.plan().debug.event_replies.push_back(page(vec![
        event(1, json!("1"), json!(1)),
        event(3, json!(1), json!(1)),
    ]));
    assert!(h.poll(0));
    assert!(h.poll(1000));
    assert!(h.poll(2000));
    let snapshot = view(&h, id);
    assert!(matches!(
        snapshot.events_stopped,
        Some(DebugError::Session(
            hbs_debug::LiveError::EventSequence { .. }
        ))
    ));
    assert_eq!(snapshot.after_seq.as_str(), "0");
    assert!(snapshot.events.is_empty());
    assert_eq!(h.plan().debug.event_requests.len(), 1);
    for token in [json!("1"), json!(-1), json!(1.5)] {
        let source = event(1, token, json!(1));
        let moved = super::super::debug_bridge::event(&source).unwrap();
        assert!(moved.slot.is_none());
        assert_eq!(moved.raw, source.raw.as_str());
        assert_eq!(moved.fields.len(), 2);
        assert_eq!(
            moved.source_line.as_deref(),
            source.source_line.as_ref().map(|r| r.as_str())
        );
    }
}

#[test]
fn typed_event_slot_keeps_large_tokens_and_missing_fields_unlocated() {
    let message = Message::parse(
        json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":include_str!("../../../../hbs_hilbench/fixtures/debug-event-slot.json")}],"isError":false}})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    let hb::DebugEventsOutcome::Events(mut page) =
        hb::DebugEventsOutcome::decode(&message, &hb::DebugNumber::new(0))
    else {
        panic!()
    };
    let source = &mut page.events[0];
    let moved = super::super::debug_bridge::event(source).unwrap();
    let slot = moved.slot.unwrap();
    assert_eq!(slot.tc.as_str(), "184467440737095516160");
    assert_eq!(slot.sequence.as_str(), "184467440737095516161");
    assert_eq!(moved.raw, source.raw.as_str());
    assert_eq!(
        moved.source_line.as_deref(),
        source.source_line.as_ref().map(|raw| raw.as_str())
    );
    for name in ["tc", "sequence"] {
        source.fields.remove(name);
        let moved = super::super::debug_bridge::event(source).unwrap();
        assert!(moved.slot.is_none());
        assert_eq!(moved.raw, source.raw.as_str());
        assert_eq!(moved.fields.len(), source.fields.len());
        for field in moved.fields {
            assert_eq!(field.raw, source.fields[&field.name].as_str());
        }
    }
}

#[test]
fn invalid_number_rejects_whole_snapshot_and_preserves_cause() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 0))));
    let id = start(&mut h, &disk, &editor, input);
    let GetJobOutcome::Snapshot(mut bad) = job_debug("running", debug_value("paused", 2, 8)) else {
        panic!()
    };
    bad.debug.as_mut().unwrap().next_slot.as_mut().unwrap().tc = "-1".into();
    h.plan().gets.push_back(GetJobOutcome::Snapshot(bad));
    assert!(h.poll(0));
    let s = view(&h, id);
    assert_eq!(s.snapshot.as_ref().unwrap().pause_seq.as_str(), "1");
    assert!(
        matches!(&s.error, Some(DebugError::Translation(e)) if e.token == "-1" && e.field == "슬롯 TC 번호")
    );
    assert!(h.plan().debug.event_requests.is_empty());
}

#[test]
fn controls_correlate_unknown_is_not_resent_and_stop_uses_existing_cancel() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 0))));
    let id = start(&mut h, &disk, &editor, input);
    assert!(h.model.request_debug_control(id, Operation::Pause).is_err());
    assert!(
        h.model
            .request_debug_control(id, Operation::StepIn)
            .is_err()
    );
    assert!(h.plan().debug.controls.is_empty());
    h.plan()
        .debug
        .control_replies
        .push_back((hb::DebugControlOutcome::Unknown(unknown()), None));
    h.pool
        .run_until(h.model.debug_control(id, Operation::StepOver))
        .unwrap();
    let s = view(&h, id);
    assert!(matches!(
        s.last_control.as_ref().unwrap().outcome,
        Some(hbs_debug::ControlOutcome::Unknown { .. })
    ));
    assert_eq!(
        s.position.location,
        Location::SlotBoundary(hbs_plan::SlotKey { tc: 1, sequence: 1 })
    );
    assert!(
        h.model
            .request_debug_control(id, Operation::StepOver)
            .is_err()
    );
    h.plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 1, 0)));
    h.poll(0);
    assert!(
        h.model
            .request_debug_control(id, Operation::Continue)
            .is_err()
    );
    h.plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 2, 0)));
    h.poll(1000);
    let message = message(
        json!({"schema_version":1,"ok":false,"error":{"code":"stale_pause","message":"fake stale"}}),
    );
    h.plan().debug.control_replies.push_back((
        hb::DebugControlOutcome::decode(&message, &job_id()),
        Some(message.clone()),
    ));
    h.pool
        .run_until(h.model.debug_control(id, Operation::Continue))
        .unwrap();
    let s = view(&h, id);
    let Some(hbs_debug::ControlOutcome::Rejected(rejection)) =
        &s.last_control.as_ref().unwrap().outcome
    else {
        panic!()
    };
    assert_eq!(rejection.kind, hbs_debug::RejectionKind::StalePause);
    assert_eq!(rejection.code, "stale_pause");
    assert_eq!(rejection.message, "fake stale");
    assert_eq!(rejection.raw, message.raw());
    assert!(h.model.request_debug_control(id, Operation::Stop).is_err());
    h.plan().cancels.push_back(CancelOutcome::Accepted {
        data: raw(json!({})),
    });
    h.pool.run_until(h.model.cancel(id)).unwrap();
    assert!(matches!(
        h.model.request_cancel(id),
        Err(RunError::AlreadyRequested)
    ));
    assert_eq!(h.plan().cancel_ids.len(), 1);
    assert_eq!(h.plan().debug.controls.len(), 2);
}

#[test]
fn current_row_breakpoints_translate_once_and_never_rebind_execution_plan() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    let mut loaded = h.model.debug_knowledge.as_deref().unwrap().clone();
    let mut action = hbs_catalog::Command::new("FakeAction", hbs_catalog::Evidence::Confirmed);
    action.kind = hbs_catalog::Knowledge::known(hbs_catalog::CommandKind::Action);
    loaded.catalog = Arc::new(hbs_catalog::Catalog::new(
        hbs_catalog::Versions {
            runner: hbs_catalog::Knowledge::NotProvided,
            catalog: hbs_catalog::Knowledge::NotProvided,
            kb: hbs_catalog::Knowledge::NotProvided,
        },
        vec![action],
    ));
    h.model.set_debug_knowledge(Some(Arc::new(loaded)));
    h.connect();
    h.plan()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 0))));
    let id = start(&mut h, &disk, &editor, input);
    let current = DebugDocument::csv(Arc::new(Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n9,9,FakeAction,,,changed\n?,bad,FakeAction,,,unplaced\n",
    )));
    let rows = current.document.rows();
    assert!(
        matches!(h.model.request_debug_breakpoints(id, &current, &[BreakpointInput::Row(rows[1].id)]), Err(RunError::Debug(e)) if matches!(*e, DebugError::RowUnplaced { .. }))
    );
    assert!(h.plan().debug.controls.is_empty());
    let mut accepted = debug_value("paused", 1, 0);
    accepted["breakpoints"] = json!([{"tc":9,"sequence":9,"verified":false}]);
    h.plan()
        .debug
        .control_replies
        .push_back(control_reply(accepted));
    let pending = h
        .model
        .request_debug_breakpoints(id, &current, &[BreakpointInput::Row(rows[0].id)])
        .unwrap();
    let reply = h.pool.run_until(pending);
    h.model.finish_debug_control(reply).unwrap();
    let s = view(&h, id);
    assert_eq!(s.document_matches, Some(false));
    assert!(!s.received_breakpoints.as_ref().unwrap()[0].verified);
    assert!(s.breakpoint_difference.as_ref().unwrap().matches());
    assert_eq!(
        s.breakpoint_resolutions[0].target,
        hbs_debug::LiveBreakpointTarget::AbsentFromExecutionCopy
    );
    assert_eq!(
        h.model
            .debug_session(id)
            .unwrap()
            .plan()
            .inputs
            .document_source
            .as_bytes(),
        SOURCE
    );
    assert!(
        matches!(&h.plan().debug.controls[0].1, hb::DebugControl::SetBreakpoints(keys) if keys[0].tc.as_str() == "9" && keys[0].sequence.as_str() == "9")
    );
}

#[test]
fn reconnect_keeps_cursor_and_pause_but_reopened_service_replays_from_zero() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 1))));
    let id = start(&mut h, &disk, &editor, input);
    h.plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 1, 1)));
    h.plan()
        .debug
        .event_replies
        .push_back(page(vec![event(1, json!(1), json!(1))]));
    h.poll(0);
    h.plan().end = Some(EndReason::StdoutClosed);
    assert!(!h.model.query_due(Duration::from_secs(100)));
    assert_eq!(
        view(&h, id).snapshot.as_ref().unwrap().state,
        Some(hbs_debug::LiveState::Paused)
    );
    assert!(matches!(
        h.model.observer().snapshot().debug_support,
        DebugSupport::NotConnected
    ));
    h.plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 1, 2)));
    h.plan()
        .debug
        .event_replies
        .push_back(page(vec![event(2, json!(1), json!(1))]));
    h.pool
        .run_until(h.model.reconnect(
            Some(r"C:\FAKE-ONLY\fake-hilbench.exe".into()),
            id,
            Duration::from_secs(2),
        ))
        .unwrap();
    assert_eq!(h.plan().debug.event_requests[1].1.after_seq.as_str(), "1");
    assert_eq!(h.plan().start_inputs.len(), 1);
    drop(h);
    let mut reopened = Harness::new(&fixture, "workspace");
    assert!(reopened.model.record(id).unwrap().debug_start.is_some());
    enable(&mut reopened);
    reopened
        .plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 1, 2)));
    reopened.plan().debug.event_replies.push_back(page(vec![
        event(1, json!(1), json!(1)),
        event(2, json!(1), json!(1)),
    ]));
    reopened
        .pool
        .run_until(reopened.model.reconnect(
            Some(r"C:\FAKE-ONLY\fake-hilbench.exe".into()),
            id,
            Duration::ZERO,
        ))
        .unwrap();
    assert_eq!(
        reopened.plan().debug.event_requests[0].1.after_seq.as_str(),
        "0"
    );
    assert_eq!(view(&reopened, id).document_matches, None);
    assert!(reopened.plan().start_inputs.is_empty());
}

#[test]
fn debug_start_three_results_keep_existing_intent_and_retention_rules() {
    for outcome in [
        started_debug(None),
        StartOutcome::NotStarted(JobRejection {
            code: "busy".into(),
            message: "fake busy".into(),
        }),
        StartOutcome::Unknown(unknown()),
    ] {
        let fixture = Fixture::new();
        let (disk, editor, input) = fixture.input("workspace");
        let mut h = Harness::new(&fixture, "workspace");
        enable(&mut h);
        h.connect();
        h.plan().starts.push_back(outcome.clone());
        let (send, receive) = oneshot::channel();
        h.plan().start_release = Some(receive);
        let observer = h.model.observer();
        let path = h.persisted_path();
        let mut pending = Box::pin(h.model.start_debug(
            &disk,
            editor.document(),
            stamp(&editor),
            input,
            options(),
            Duration::ZERO,
        ));
        assert!(pending.as_mut().now_or_never().is_none());
        let intent: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(intent["runs"][0]["phase"], "intent");
        assert_eq!(intent["runs"][0]["debug_start"]["entry_pause"], true);
        assert!(matches!(
            observer.snapshot().records[0].start,
            StartState::Requesting
        ));
        send.send(()).unwrap();
        let id = h.pool.run_until(pending).unwrap();
        let record = h.model.record(id).unwrap();
        match outcome {
            StartOutcome::Started(_) => assert!(matches!(record.start, StartState::Started)),
            StartOutcome::NotStarted(_) => assert!(!record.retained),
            StartOutcome::Unknown(_) => assert!(record.blocks_start()),
        }
        assert_eq!(h.plan().start_inputs.len(), 1);
    }
}

#[test]
fn authoring_debug_uses_generated_csv_and_keeps_source_bytes() {
    use crate::service::Project;
    use gpui::{AppContext, TestAppContext};
    let fixture = Fixture::new();
    let workspace = fixture.workspace("workspace");
    let source = "tc 1\r\n  slot 1\r\n    FakeRun\r\n";
    let csv = hbs_script::Document::parse(source.as_bytes())
        .unwrap()
        .generate()
        .unwrap();
    fs::write(workspace.join("fake.hbtc"), source).unwrap();
    fs::write(workspace.join("fake.csv"), &csv.bytes).unwrap();
    let cx = TestAppContext::single();
    let project = cx.update(|cx| cx.new(|cx| Project::new(workspace, cx)));
    let task = cx.update(|cx| project.update(cx, |p, cx| p.open_authoring("fake.hbtc".into(), cx)));
    cx.run_until_parked();
    let document = task.now_or_never().unwrap().unwrap();
    let snapshot = cx.read(|cx| document.read(cx).snapshot().clone());
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan().starts.push_back(started_debug(None));
    let input = MockRun {
        script: snapshot.artifact.path.clone(),
        bench_config: None,
        elf_path: None,
        report: None,
    };
    let id = h
        .pool
        .run_until(
            h.model
                .start_authoring_debug(&snapshot, input, options(), Duration::ZERO),
        )
        .unwrap();
    assert_eq!(
        h.model
            .record(id)
            .unwrap()
            .source
            .authoring
            .as_ref()
            .unwrap()
            .bytes
            .as_ref(),
        source.as_bytes()
    );
    assert_eq!(
        h.model
            .debug_session(id)
            .unwrap()
            .plan()
            .inputs
            .document_source
            .as_bytes(),
        csv.bytes
    );
    assert_eq!(h.plan().start_inputs[0].script, snapshot.artifact.path);
    let current = DebugDocument::authoring(&snapshot).unwrap();
    h.model.observe_debug_document(id, Some(&current)).unwrap();
    assert_eq!(view(&h, id).document_matches, Some(true));
}

#[test]
fn format_three_reads_old_versions_and_preserves_exact_initial_set() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan().starts.push_back(started_debug(None));
    let id = start(&mut h, &disk, &editor, input);
    let mut value = codec::encode(h.model.workspace(), h.model.records(), 2).unwrap();
    assert_eq!(value["format"], 3);
    value["runs"][0]["debug_start"]["initial_slots"] = json!([[9, 9]]);
    let records = codec::decode(&value, h.model.workspace()).unwrap().0;
    assert_eq!(
        records[0].debug_start.as_ref().unwrap().breakpoints,
        SlotBreakpoints::new([hbs_plan::SlotKey { tc: 9, sequence: 9 }])
    );
    assert_eq!(records[0].id, id);
    for invalid in [
        json!([[9, 9], [9, 9]]),
        json!([[1, -1]]),
        json!([[1, 1.0]]),
        Value::Null,
    ] {
        let mut invalid_value = value.clone();
        invalid_value["runs"][0]["debug_start"]["initial_slots"] = invalid;
        assert!(codec::decode(&invalid_value, h.model.workspace()).is_err());
    }
    for format in [1, 2] {
        value["format"] = json!(format);
        assert!(codec::decode(&value, h.model.workspace()).is_err());
        let mut old = value.clone();
        old["runs"][0]
            .as_object_mut()
            .unwrap()
            .remove("debug_start");
        assert!(
            codec::decode(&old, h.model.workspace()).unwrap().0[0]
                .debug_start
                .is_none()
        );
    }
}

#[test]
fn gpui_service_publishes_live_state_on_executor_time_without_idle_polling() {
    use crate::run_service::RunService;
    use gpui::TestAppContext;
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let peer = Arc::new(Mutex::new(FakeState::default()));
    peer.lock()
        .unwrap()
        .starts
        .push_back(started_debug(Some(debug_value("paused", 1, 0))));
    peer.lock()
        .unwrap()
        .gets
        .extend((0..2).map(|_| job_debug("running", debug_value("paused", 1, 0))));
    let (model, driver) = RunModel::with_backend(
        fixture.workspace("workspace"),
        Some(&fixture.directory()),
        Box::new(FakeBackend(peer.clone())),
    );
    let cx = TestAppContext::single();
    let opening = cx.update(|cx| RunService::from_model(model, driver, cx));
    cx.run_until_parked();
    let service = opening.now_or_never().unwrap();
    let task = cx.update(|cx| {
        service.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model.set_debug_knowledge(Some(knowledge(
                        features(),
                        r"C:\FAKE-ONLY\fake-hilbench.exe".into(),
                    )));
                    model
                        .connect(Some(r"C:\FAKE-ONLY\fake-hilbench.exe".into()))
                        .await
                        .unwrap();
                    model
                        .start_debug(
                            &disk,
                            editor.document(),
                            stamp(&editor),
                            input,
                            options(),
                            Duration::ZERO,
                        )
                        .await
                        .unwrap()
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    let id = task.now_or_never().unwrap().unwrap();
    let clock = cx.update(|cx| cx.background_executor().clone());
    let origin = clock.now();
    for (advance, expected_queries) in [(0, 1), (999, 1), (1, 2)] {
        cx.executor().advance_clock(Duration::from_millis(advance));
        let now = clock.now().duration_since(origin);
        let task = cx.update(|cx| {
            service.read(cx).execute(
                move |model| Box::pin(async move { model.poll_job(now).await.unwrap() }),
                cx,
            )
        });
        cx.run_until_parked();
        task.now_or_never().unwrap().unwrap();
        assert_eq!(peer.lock().unwrap().get_ids.len(), expected_queries);
    }
    cx.executor().advance_clock(Duration::from_secs(50));
    cx.run_until_parked();
    assert_eq!(
        peer.lock().unwrap().get_ids.len(),
        2,
        "service has no autonomous timer"
    );
    cx.read(|cx| {
        let snapshot = service.read(cx).snapshot();
        assert!(snapshot.debug_support.is_available());
        let run = snapshot
            .records
            .iter()
            .find(|r| r.id == id)
            .unwrap()
            .debug
            .as_ref()
            .unwrap();
        assert_eq!(
            run.position.location,
            Location::SlotBoundary(hbs_plan::SlotKey { tc: 1, sequence: 1 })
        );
        assert_eq!(
            run.snapshot
                .as_ref()
                .unwrap()
                .paused_ms
                .as_ref()
                .unwrap()
                .as_str(),
            "4200"
        );
    });
    cx.update(|_| drop(service));
    cx.run_until_parked();
}

#[test]
fn absent_initial_breakpoints_do_not_become_an_empty_sent_set() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    h.plan().starts.push_back(started());
    let id = h.start(&disk, &editor, input);
    h.plan()
        .gets
        .push_back(job_debug("running", debug_value("paused", 1, 8)));
    assert!(h.poll(0));
    let record = h.model.record(id).unwrap();
    assert!(matches!(
        record.debug_error,
        Some(DebugError::InitialBreakpointsAbsent)
    ));
    assert!(record.debug.is_none());
    assert!(record.snapshot.as_ref().unwrap().debug.is_some());
    assert!(h.plan().debug.event_requests.is_empty());
    assert!(h.model.query_due(Duration::from_secs(1)));
}

#[test]
fn live_setup_error_keeps_the_accepted_job_and_start_block() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    enable(&mut h);
    h.connect();
    // The IO client's opaque JobId permits empty text; the live session rejects it.
    h.plan()
        .starts
        .push_back(StartOutcome::decode(&data_message(
            json!({"job_id":"","status":"running"}),
        )));
    let id = start(&mut h, &disk, &editor, input);
    let record = h.model.record(id).unwrap();
    assert!(matches!(record.start, StartState::Started));
    assert_eq!(record.job.as_ref().unwrap().as_str(), "");
    assert!(record.blocks_start());
    assert!(matches!(
        record.debug_error,
        Some(DebugError::Session(hbs_debug::LiveError::EmptyJobId))
    ));
    let value: Value = serde_json::from_slice(&fs::read(h.persisted_path()).unwrap()).unwrap();
    assert_eq!(value["runs"][0]["phase"], "job");
    assert_eq!(h.plan().debug.starts.len(), 1);
}

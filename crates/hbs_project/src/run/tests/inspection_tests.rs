use super::*;
use crate::inspection::*;
use crate::knowledge::LoadedKnowledge;
use crate::revision::Freshness;
use crate::rowlink::{LinkRoute, RowLink, Unlinked};
use crate::run_service::RunService;
use crate::service::{DocumentCommand, DocumentSnapshot, Project};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_hilbench::{InspectDiagnostic, InspectOutcome, InspectTruncation, UnavailableReason};
#[path = "../../../fixtures/inspection.rs"]
mod fixture;

#[derive(Default)]
pub(super) struct InspectionPeer {
    pub replies: fixture::Replies,
    pub unavailable: Option<Unavailable>,
}
impl InspectionPeer {
    pub fn available(&self, _path: &Path) -> Result<(), Unavailable> {
        self.unavailable.clone().map_or(Ok(()), Err)
    }
    pub fn request(&mut self, path: PathBuf) -> Result<hbs_hilbench::InspectPending, Unavailable> {
        self.available(&path)?;
        Ok(self.replies.request(path))
    }
    pub fn close(&mut self) {
        self.replies.close();
    }
}

fn target(disk: DiskSnapshot, editor: &Editor, identity: RevisionStamp) -> InspectionTarget {
    InspectionTarget::Csv(DocumentSnapshot {
        stamp: identity,
        document: editor.snapshot(),
        saved_document: editor.snapshot(),
        disk: Arc::new(disk),
        dirty: false,
        can_undo: false,
        can_redo: false,
        saving: false,
    })
}

#[test]
fn inspection_uses_one_session_and_job_finishes_while_inspect_waits() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let target = target(disk.clone(), &editor, stamp(&editor));
    let mut h = Harness::new(&fixture, "workspace");
    assert!(matches!(
        h.model.inspection_availability(&target),
        Err(InspectionUnavailable::Connection(_))
    ));
    assert!(h.plan().inspections.replies.paths.is_empty());
    h.connect();
    h.plan().starts.push_back(started());
    let run = h.start(&disk, &editor, input);
    let pending = h.model.request_inspection(&target, None).unwrap();
    // This query, its terminal and the summary must finish before the reply is released.
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("passed")));
    h.plan().summaries.push_back(Ok(summary(None)));
    assert!(h.poll(0));
    assert!(h.model.record(run).unwrap().terminal_observed());
    assert_eq!(h.plan().connections.len(), 1);
    assert_eq!(
        h.plan().inspections.replies.paths,
        vec![disk.path().to_path_buf()]
    );
    h.plan().inspections.replies.respond(fixture::MIXED);
    let cx = TestAppContext::single();
    let result = cx.update(|cx| pending.complete(cx.background_executor()));
    cx.run_until_parked();
    let result = result.now_or_never().unwrap();
    assert_eq!(result.stamp, target.current().unwrap().0);
    assert_eq!(result.value.source.bytes.as_ref(), SOURCE);
    assert!(matches!(
        result.value.links.original.outcome,
        InspectOutcome::Inspection(_)
    ));
}

#[test]
fn inspection_reconnect_finishes_old_pending_without_resending() {
    let fixture = Fixture::new();
    let (disk, editor, _) = fixture.input("workspace");
    let target = target(disk, &editor, stamp(&editor));
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    let pending = h.model.request_inspection(&target, None).unwrap();
    h.connect();
    let cx = TestAppContext::single();
    let completed = cx.update(|cx| pending.complete(cx.background_executor()));
    cx.run_until_parked();
    let result = completed.now_or_never().unwrap();
    assert!(result.value.unknown());
    assert!(matches!(
        result.value.links.original.outcome,
        InspectOutcome::Mcp(hbs_rpc::mcp::McpError::NoResponse(EndReason::StdoutClosed))
    ));
    assert_eq!(h.plan().inspections.replies.paths.len(), 1);
    assert_eq!(h.plan().connections.len(), 2);
}

struct Consumer {
    cx: TestAppContext,
    project: Entity<Project>,
    document: Entity<crate::service::OpenDocument>,
    service: Entity<InspectionService>,
    id: DocumentId,
    peer: fixture::Injected,
    files: Fixture,
}
impl Consumer {
    fn new() -> Self {
        let files = Fixture::new();
        fs::write(files.workspace("workspace").join("fake.csv"), fixture::CSV).unwrap();
        let cx = TestAppContext::single();
        let project = cx.update(|cx| cx.new(|cx| Project::new(files.workspace("workspace"), cx)));
        let opening = cx.update(|cx| project.update(cx, |p, cx| p.open("fake.csv".into(), cx)));
        cx.run_until_parked();
        let document = opening.now_or_never().unwrap().unwrap();
        let peer = fixture::Injected::default();
        let service = cx
            .update(|cx| cx.new(|cx| InspectionService::with_backend(Arc::new(peer.clone()), cx)));
        let id = cx.update(|cx| {
            service.update(cx, |s, cx| {
                s.track(InspectionDocument::Csv(document.clone()), cx)
            })
        });
        cx.run_until_parked();
        Self {
            cx,
            project,
            document,
            service,
            id,
            peer,
            files,
        }
    }
    fn state(&self) -> InspectionState {
        self.cx
            .read(|cx| self.service.read(cx).state(&self.id).unwrap().clone())
    }
    fn snapshot(&self) -> DocumentSnapshot {
        self.cx.read(|cx| self.document.read(cx).snapshot().clone())
    }
    fn request(&self) {
        self.cx
            .update(|cx| self.service.update(cx, |s, cx| s.request(&self.id, cx)))
            .unwrap();
        self.cx.run_until_parked();
    }
    fn reply(&self, bytes: &[u8]) {
        self.peer.0.lock().unwrap().replies.respond(bytes);
        self.cx.run_until_parked();
    }
    fn command(&self, command: DocumentCommand) -> Arc<crate::service::OperationReceipt> {
        let operation = self.cx.read(|cx| self.document.read(cx).submit(command));
        self.cx.run_until_parked();
        operation.now_or_never().unwrap().unwrap()
    }
    fn edit(&self) {
        let snapshot = self.snapshot();
        let end = snapshot.document.as_bytes().len();
        self.command(DocumentCommand::Edit {
            base: Some(snapshot.stamp),
            edits: vec![Edit::Replace {
                span: Span { start: end, end },
                text: "# fake edit\n".into(),
            }],
        });
    }
}

#[test]
fn consumer_preserves_original_order_links_and_studio_analysis_then_marks_stale() {
    let c = Consumer::new();
    let initial = c.snapshot();
    let analysis = c.cx.read(|cx| {
        c.document
            .read(cx)
            .derived()
            .read(cx)
            .last_applied()
            .unwrap()
            .analysis
            .clone()
    });
    assert!(matches!(
        c.state().availability,
        InspectionAvailability::Available
    ));
    c.request();
    assert_eq!(c.state().phase(), InspectionPhase::InProgress);
    assert!(matches!(
        c.cx.update(|cx| c.service.update(cx, |s, cx| s.request(&c.id, cx))),
        Err(InspectionUnavailable::InProgress)
    ));
    assert_eq!(c.peer.0.lock().unwrap().replies.paths.len(), 1);
    c.reply(fixture::MIXED);
    let state = c.state();
    let result = state.result.unwrap();
    assert_eq!(result.stamp, initial.stamp);
    assert_eq!(state.freshness, Some(Freshness::Current));
    assert_eq!(
        result
            .value
            .links
            .original
            .response
            .as_ref()
            .unwrap()
            .raw()
            .as_bytes(),
        fixture::MIXED
    );
    let InspectOutcome::Inspection(inspection) = &result.value.links.outcome else {
        panic!()
    };
    assert_eq!(inspection.errors.len(), 5);
    assert_eq!(inspection.errors[0], inspection.errors[4]);
    assert!(matches!(&inspection.errors[0], InspectDiagnostic::Text(text) if text == "fake text"));
    assert!(
        inspection
            .errors
            .iter()
            .all(|error| error.source() == "hilbench 검사(inspect)")
    );
    assert_eq!(inspection.truncation, InspectTruncation::Truncated);
    assert_eq!(
        inspection.command_samples.as_ref().unwrap().as_str(),
        r#"{"opaque":[null,1e-999]}"#
    );
    assert_eq!(result.value.limitation(), inspection.limitation());
    assert!(matches!(
        result.value.links.links[0],
        RowLink::Unlinked(Unlinked::TextDiagnostic)
    ));
    assert!(matches!(
        result.value.links.links[2],
        RowLink::Unlinked(Unlinked::LocationMissing)
    ));
    let RowLink::Lookup(lookup) = &result.value.links.links[1] else {
        panic!()
    };
    assert!(matches!(
        lookup,
        Ok(hbs_doc::IndexedRowLookup::Ambiguous { .. })
    ));
    assert!(Arc::ptr_eq(
        &analysis,
        &c.cx.read(|cx| c
            .document
            .read(cx)
            .derived()
            .read(cx)
            .last_applied()
            .unwrap()
            .analysis
            .clone())
    ));
    let before = c.state();
    assert_eq!(
        before
            .current_links(&initial.stamp)
            .unwrap()
            .source
            .current_state,
        crate::rowlink::CurrentDocument::SameBytes
    );
    c.edit();
    let current = c.snapshot();
    // Even a retained old UI snapshot cannot offer old current IDs at a new stamp.
    assert!(before.current_links(&current.stamp).is_none());
    let state = c.state();
    assert_eq!(state.freshness, Some(Freshness::Stale));
    assert!(Arc::ptr_eq(state.result.as_ref().unwrap(), &result));
    assert_eq!(
        state
            .current_links(&current.stamp)
            .unwrap()
            .source
            .current_state,
        crate::rowlink::CurrentDocument::DifferentBytes
    );
    assert!(
        matches!(state.availability, InspectionAvailability::Unavailable(InspectionUnavailable::Source(ref error)) if matches!(error.as_ref(), RunError::UnsavedChanges))
    );
    c.request();
    assert_eq!(c.peer.0.lock().unwrap().replies.paths.len(), 1);
    assert_eq!(fs::read(initial.disk.path()).unwrap(), fixture::CSV);
    c.command(DocumentCommand::Save);
    let saved = c.snapshot();
    c.request();
    // A pending replacement retains the previous result without changing its bytes.
    assert_eq!(
        c.state().result.unwrap().value.source.bytes.as_ref(),
        fixture::CSV
    );
    c.reply(fixture::NOT_TRUNCATED);
    let result = c.state().result.unwrap();
    assert_eq!(result.stamp, saved.stamp);
    assert_eq!(
        result.value.source.bytes.as_ref(),
        saved.document.as_bytes()
    );
    assert_eq!(c.state().freshness, Some(Freshness::Current));
}

#[test]
fn consumer_keeps_all_outcome_kinds_truncation_unknown_and_no_retry() {
    let c = Consumer::new();
    for bytes in [
        fixture::NOT_TRUNCATED,
        fixture::UNKNOWN_TRUNCATION,
        fixture::BUSY,
        fixture::UNKNOWN_CODE,
        fixture::TOOL_FAILURE,
        fixture::INVALID,
    ] {
        c.request();
        c.reply(bytes);
        let result = c.state().result.unwrap();
        assert_eq!(
            result
                .value
                .links
                .original
                .response
                .as_ref()
                .unwrap()
                .raw()
                .as_bytes(),
            bytes
        );
        assert!(!result.value.limitation().is_empty());
        assert!(!result.value.links.contracts.is_empty());
        match bytes {
            value if value == fixture::NOT_TRUNCATED => assert!(
                matches!(&result.value.links.outcome, InspectOutcome::Inspection(value) if value.truncation == InspectTruncation::NotTruncated)
            ),
            value if value == fixture::UNKNOWN_TRUNCATION => assert!(
                matches!(&result.value.links.outcome, InspectOutcome::Inspection(value) if value.truncation == InspectTruncation::Unknown)
            ),
            value if value == fixture::BUSY => assert!(
                matches!(&result.value.links.outcome, InspectOutcome::Envelope { code, message } if code == "busy" && message == "fake busy")
            ),
            value if value == fixture::UNKNOWN_CODE => assert!(
                matches!(&result.value.links.outcome, InspectOutcome::Envelope { code, .. } if code == "fake_future_code")
            ),
            value if value == fixture::TOOL_FAILURE => assert!(matches!(
                &result.value.links.outcome,
                InspectOutcome::ToolFailure { .. }
            )),
            _ => assert!(matches!(
                &result.value.links.outcome,
                InspectOutcome::Invalid(_)
            )),
        }
    }
    c.request();
    c.peer.0.lock().unwrap().replies.reject();
    c.cx.run_until_parked();
    assert_eq!(c.state().phase(), InspectionPhase::Result);
    let rejected = c.state().result.unwrap();
    assert!(
        matches!(&rejected.value.links.original.outcome, InspectOutcome::Mcp(hbs_rpc::mcp::McpError::Rejected { response, .. }) if response.raw().as_bytes() == fixture::RPC_REJECTED)
    );
    c.request();
    c.peer.0.lock().unwrap().replies.close();
    c.cx.run_until_parked();
    assert_eq!(c.state().phase(), InspectionPhase::Unknown);
    assert_eq!(c.peer.0.lock().unwrap().replies.paths.len(), 8);
    c.cx.run_until_parked();
    assert_eq!(c.peer.0.lock().unwrap().replies.paths.len(), 8);
    assert!(
        c.state()
            .result
            .unwrap()
            .value
            .input_notice()
            .contains("메모리")
    );
}

#[test]
fn inspection_external_change_and_original_client_reasons_send_nothing() {
    let fixture = Fixture::new();
    let (disk, editor, _) = fixture.input("workspace");
    let target = target(disk.clone(), &editor, stamp(&editor));
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    for reason in [
        UnavailableReason::ToolAbsent,
        UnavailableReason::File(hbs_hilbench::InspectPathProblem::OutsideWorkspace),
    ] {
        let error = Unavailable {
            reason: Box::new(reason),
            workspace: fixture.workspace("workspace"),
            requested_path: Some(disk.path().into()),
            tool_list: Some(Arc::new(hbs_rpc::mcp::ToolList {
                tools: vec![],
                pages: vec![
                    Message::parse(
                        br#"{"jsonrpc":"2.0","id":9,"result":{"tools":[],"opaque":"fake list"}}"#,
                    )
                    .unwrap(),
                ],
            })),
            contracts: Feature::Inspect.contracts(),
        };
        h.plan().inspections.unavailable = Some(error.clone());
        for observed in [
            h.model.inspection_availability(&target).unwrap_err(),
            match h.model.request_inspection(&target, None) {
                Err(error) => error,
                Ok(_) => panic!(),
            },
        ] {
            let InspectionUnavailable::Client(observed) = observed else {
                panic!()
            };
            assert_eq!(format!("{:?}", observed), format!("{:?}", error));
        }
    }
    h.plan().inspections.unavailable = None;
    fs::write(disk.path(), b"# changed outside\n").unwrap();
    assert!(
        matches!(h.model.inspection_availability(&target), Err(InspectionUnavailable::Source(error)) if matches!(error.as_ref(), RunError::ExternalChange(_)))
    );
    assert!(h.model.request_inspection(&target, None).is_err());
    assert_eq!(fs::read(disk.path()).unwrap(), b"# changed outside\n");
    assert!(h.plan().inspections.replies.paths.is_empty());
}

fn knowledge(executable: PathBuf) -> Arc<LoadedKnowledge> {
    use crate::knowledge::{KnowledgeProfile, KnowledgeSource};
    use hbs_hilbench::{KnowledgeSnapshot, Query, Reply};
    let decode = |query: Query, bytes: &[u8]| {
        query
            .decode(&hbs_rpc::Output {
                stdout: bytes.to_vec(),
                stderr: vec![],
                exit: hbs_rpc::Exit { code: Some(0) },
            })
            .unwrap()
    };
    let Reply::Capabilities(caps) = decode(Query::Capabilities, fixture::CAPABILITIES) else {
        panic!()
    };
    let Reply::Catalog(catalog) = decode(
        Query::Catalog,
        include_bytes!("../../../../hbs_hilbench/fixtures/catalog.json"),
    ) else {
        panic!()
    };
    let Reply::KbStatus(kb) = decode(
        Query::KbStatus,
        include_bytes!("../../../../hbs_hilbench/fixtures/kb-status.json"),
    ) else {
        panic!()
    };
    let snapshot = Arc::new(KnowledgeSnapshot::new(caps, catalog, kb).unwrap());
    Arc::new(LoadedKnowledge {
        source: KnowledgeSource {
            executable,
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

#[test]
fn inspection_p4_is_bound_to_the_connected_executable_at_send_time() {
    let files = Fixture::new();
    fs::write(files.workspace("workspace").join("fake.csv"), fixture::CSV).unwrap();
    let (disk, editor, _) = files.input("workspace");
    let target = target(disk, &editor, stamp(&editor));
    let mut h = Harness::new(&files, "workspace");
    h.connect();
    let cx = TestAppContext::single();
    for (loaded, p4) in [
        (None, false),
        (Some(knowledge("C:/FAKE-ONLY/different.exe".into())), false),
        (
            Some(knowledge(r"C:\FAKE-ONLY\fake-hilbench.exe".into())),
            true,
        ),
    ] {
        let pending = h
            .model
            .request_inspection(&target, loaded.as_deref())
            .unwrap();
        h.plan().inspections.replies.respond(fixture::LOCATED);
        let result = cx.update(|cx| pending.complete(cx.background_executor()));
        cx.run_until_parked();
        let result = result.now_or_never().unwrap();
        if p4 {
            assert!(matches!(result.value.links.route, LinkRoute::SourceLocator));
            assert!(matches!(
                result.value.links.links[0],
                RowLink::SourceLine { .. }
            ));
        } else {
            assert!(matches!(result.value.links.route, LinkRoute::Lookup(_)));
            match loaded {
                None => assert!(matches!(
                    result.value.support,
                    InspectionLocatorSupport::KnowledgeAbsent
                )),
                Some(_) => assert!(matches!(
                    result.value.support,
                    InspectionLocatorSupport::ExecutableMismatch { .. }
                )),
            }
        }
    }
}

#[test]
fn authoring_inspection_keeps_both_files_and_reuses_all_authoring_gates() {
    use crate::authoring::{ArtifactState, PlanError};
    let c = Consumer::new();
    let path = c.files.workspace("workspace").join("auth.hbtc");
    fs::write(&path, fixture::AUTHORING).unwrap();
    fs::write(path.with_extension("csv"), fixture::AUTHORING_CSV).unwrap();
    let opening = c.cx.update(|cx| {
        c.project
            .update(cx, |p, cx| p.open_authoring("auth.hbtc".into(), cx))
    });
    c.cx.run_until_parked();
    let document = opening.now_or_never().unwrap().unwrap();
    let snapshot = c.cx.read(|cx| document.read(cx).snapshot().clone());
    assert!(matches!(snapshot.artifact.state, ArtifactState::Matches));
    let id = c.cx.update(|cx| {
        c.service.update(cx, |s, cx| {
            s.track(InspectionDocument::Authoring(document.clone()), cx)
        })
    });
    c.cx.run_until_parked();
    c.cx.update(|cx| c.service.update(cx, |s, cx| s.request(&id, cx)))
        .unwrap();
    c.cx.run_until_parked();
    c.reply(fixture::MIXED);
    let state =
        c.cx.read(|cx| c.service.read(cx).state(&id).unwrap().clone());
    let result = state.result.unwrap();
    assert_eq!(result.stamp, snapshot.plan.as_ref().unwrap().stamp);
    assert_eq!(result.value.source.path, snapshot.artifact.path);
    assert_eq!(result.value.source.bytes.as_ref(), fixture::AUTHORING_CSV);
    let source = result.value.source.authoring.as_ref().unwrap();
    assert_eq!(source.path, snapshot.disk.path());
    assert_eq!(source.bytes.as_ref(), fixture::AUTHORING);
    assert_eq!(
        c.peer.0.lock().unwrap().replies.paths,
        vec![snapshot.artifact.path.clone()]
    );
    let mut h = Harness::new(&c.files, "workspace");
    h.connect();
    let mut changed = snapshot.clone();
    changed.dirty = true;
    assert!(
        matches!(h.model.inspection_availability(&InspectionTarget::Authoring(changed)), Err(InspectionUnavailable::Source(error)) if matches!(error.as_ref(), RunError::Authoring(error) if matches!(error.as_ref(), AuthoringRunError::UnsavedSource)))
    );
    let mut changed = snapshot.clone();
    let mut artifact = (*changed.artifact).clone();
    artifact.state = ArtifactState::Missing;
    changed.artifact = Arc::new(artifact);
    let observed = changed.artifact.clone();
    assert!(
        matches!(h.model.inspection_availability(&InspectionTarget::Authoring(changed)), Err(InspectionUnavailable::Source(error)) if matches!(error.as_ref(), RunError::Authoring(error) if matches!(error.as_ref(), AuthoringRunError::Artifact(actual) if Arc::ptr_eq(actual, &observed))))
    );
    let mut changed = snapshot.clone();
    changed.plan = Err(Arc::new(PlanError::Diagnostics(
        hbs_script::Document::from_text("tc\n")
            .generate()
            .unwrap_err(),
    )));
    assert!(
        matches!(h.model.inspection_availability(&InspectionTarget::Authoring(changed)), Err(InspectionUnavailable::Source(error)) if matches!(error.as_ref(), RunError::Authoring(error) if matches!(error.as_ref(), AuthoringRunError::NoPlan(_))))
    );
    fs::write(&path, b"# outside source change\n").unwrap();
    assert!(
        matches!(h.model.inspection_availability(&InspectionTarget::Authoring(snapshot)), Err(InspectionUnavailable::Source(error)) if matches!(error.as_ref(), RunError::Authoring(error) if matches!(error.as_ref(), AuthoringRunError::SourceChanged(_))))
    );
    assert!(h.plan().inspections.replies.paths.is_empty());
}

#[test]
fn inspection_response_publishes_while_run_service_is_blocked_in_job_response() {
    let c = Consumer::new();
    let peer = Arc::new(Mutex::new(FakeState::default()));
    let (model, driver) = RunModel::with_backend(
        c.files.workspace("workspace"),
        Some(&c.files.directory()),
        Box::new(FakeBackend(peer.clone())),
    );
    let model_owner = Arc::downgrade(&model.owner);
    let opening = c.cx.update(|cx| RunService::from_model(model, driver, cx));
    c.cx.run_until_parked();
    let run = opening.now_or_never().unwrap();
    let connected = c.cx.update(|cx| {
        run.read(cx).execute(
            |model| Box::pin(model.connect(Some("C:/FAKE-ONLY/fake.exe".into()))),
            cx,
        )
    });
    c.cx.run_until_parked();
    connected.now_or_never().unwrap().unwrap().unwrap();
    let service = c.cx.update(|cx| run.update(cx, |r, cx| r.inspections(cx)));
    assert_eq!(
        service,
        c.cx.update(|cx| run.update(cx, |r, cx| r.inspections(cx)))
    );
    let id = c.cx.update(|cx| {
        service.update(cx, |s, cx| {
            s.track(InspectionDocument::Csv(c.document.clone()), cx)
        })
    });
    c.cx.run_until_parked();
    c.cx.update(|cx| service.update(cx, |s, cx| s.request(&id, cx)))
        .unwrap();
    c.cx.run_until_parked();
    assert_eq!(peer.lock().unwrap().inspections.replies.paths.len(), 1);
    let (release, wait) = oneshot::channel();
    peer.lock().unwrap().start_release = Some(wait);
    peer.lock().unwrap().starts.push_back(started());
    let snapshot = c.snapshot();
    let starting = c.cx.update(|cx| {
        run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model
                        .start(
                            &snapshot.disk,
                            &snapshot.document,
                            snapshot.stamp,
                            MockRun {
                                script: snapshot.disk.path().into(),
                                bench_config: None,
                                elf_path: None,
                                report: None,
                            },
                            Duration::ZERO,
                        )
                        .await
                })
            },
            cx,
        )
    });
    c.cx.run_until_parked();
    assert_eq!(peer.lock().unwrap().start_inputs.len(), 1);
    peer.lock()
        .unwrap()
        .inspections
        .replies
        .respond(fixture::MIXED);
    c.cx.run_until_parked();
    let state = c.cx.read(|cx| service.read(cx).state(&id).unwrap().clone());
    assert_eq!(state.phase(), InspectionPhase::Result);
    assert_eq!(
        state
            .current_links(&c.snapshot().stamp)
            .unwrap()
            .source
            .current_state,
        crate::rowlink::CurrentDocument::SameBytes
    );
    assert_eq!(
        state
            .result
            .unwrap()
            .value
            .links
            .original
            .response
            .as_ref()
            .unwrap()
            .raw()
            .as_bytes(),
        fixture::MIXED
    );
    assert_eq!(peer.lock().unwrap().connections.len(), 1);
    release.send(()).unwrap();
    c.cx.run_until_parked();
    starting.now_or_never().unwrap().unwrap().unwrap();
    // Entity destruction is processed at an App update boundary, before removing
    // the fixture directory containing the run store's exclusive lock.
    c.cx.update(|_| {
        drop(service);
        drop(run);
    });
    c.cx.run_until_parked();
    assert!(
        model_owner.upgrade().is_none(),
        "run owner and store lock released"
    );
}

#[test]
fn late_inspection_keeps_sent_bytes_after_edit_and_external_write_and_notifies() {
    let c = Consumer::new();
    let notifications = std::rc::Rc::new(std::cell::Cell::new(0));
    let counts = notifications.clone();
    let _observe =
        c.cx.update(|cx| cx.observe(&c.service, move |_, _| counts.set(counts.get() + 1)));
    let original = c.snapshot();
    c.request();
    c.edit();
    fs::write(original.disk.path(), b"# replaced after request\n").unwrap();
    c.reply(fixture::MIXED);
    let state = c.state();
    assert!(notifications.get() > 0);
    assert_eq!(state.phase(), InspectionPhase::Result);
    assert_eq!(state.freshness, Some(Freshness::Stale));
    let result = state.result.unwrap();
    assert_eq!(result.stamp, original.stamp);
    assert_eq!(result.value.source.bytes.as_ref(), fixture::CSV);
    assert_eq!(result.value.links.source.bytes.as_ref(), fixture::CSV);
    assert_eq!(c.peer.0.lock().unwrap().replies.paths.len(), 1);
    let current = c.snapshot();
    let state = c.state();
    let links = state.current_links(&current.stamp).unwrap();
    for row in links.source.document.as_ref().unwrap().rows() {
        assert!(links.source.row(row.id).unwrap().current_row.is_none());
    }
    c.cx.update(|cx| c.service.update(cx, |s, cx| s.untrack(&c.id, cx)));
    assert!(c.cx.read(|cx| c.service.read(cx).state(&c.id).is_none()));
    let id = c.cx.update(|cx| {
        c.service.update(cx, |s, cx| {
            s.track(InspectionDocument::Csv(c.document.clone()), cx)
        })
    });
    c.cx.run_until_parked();
    assert_eq!(id, c.id);
    assert_eq!(c.state().phase(), InspectionPhase::Idle);
    assert!(c.state().result.is_none());
}

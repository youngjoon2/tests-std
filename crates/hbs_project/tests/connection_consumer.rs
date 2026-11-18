#![allow(clippy::unwrap_used, clippy::expect_used)]
//! C2's fixture is compiled as an external consumer, using only public model APIs.
use futures::FutureExt;
use gpui::AppContext;
use hbs_project::{
    connection::*,
    run::{ConnectionState, DebugSupport, DisconnectReason, RunError, backend::*},
    service::Project,
    settings::{SettingsCommand, SettingsProblem},
};
use std::sync::{Arc, atomic::Ordering};

#[path = "../fixtures/connection.rs"]
pub mod fixture;
use fixture::Harness;

#[test]
fn newly_opened_service_receives_knowledge_published_before_its_creation() {
    use hbs_project::{knowledge::KnowledgeSupply, workspace::Workspace};
    let t = Harness::default();
    t.ready();
    let queries = fixture::knowledge::Queries::default();
    let (workspace, knowledge, project) = t.cx.update(|cx| {
        let workspace = cx.new(|_| Workspace::default());
        let knowledge = cx.new(|cx| {
            KnowledgeSupply::with_backend(
                t.settings.clone(),
                workspace.clone(),
                Arc::new(queries.clone()),
                cx,
            )
        });
        let project = cx.new(|cx| Project::new(t.tree.0.join("other-workspace"), cx));
        workspace.update(cx, |w, cx| w.set_project(Some(project.clone()), cx));
        (workspace, knowledge, project)
    });
    t.cx.run_until_parked();
    for _ in 0..3 {
        queries.succeed(true);
        t.cx.run_until_parked();
    }
    t.cx.read(|cx| {
        assert!(knowledge.read(cx).snapshot().loaded.is_some());
        assert!(project.read(cx).run().is_none());
    });
    let peer = fixture::Peer::default();
    let injected = peer.clone();
    let connection = t.cx.update(|cx| {
        cx.new(|cx| {
            ConnectionService::with_backend(
                t.settings.clone(),
                workspace,
                knowledge.clone(),
                &t.locations,
                Arc::new(move || Box::new(injected.clone())),
                cx,
            )
        })
    });
    t.cx.read(|cx| {
        assert!(matches!(
            connection.read(cx).snapshot().status,
            ConnectionStatus::Unavailable(ConnectionUnavailable::Opening)
        ))
    });
    t.cx.run_until_parked();
    let run = t.cx.read(|cx| connection.read(cx).run().unwrap().clone());
    let inspections = t.cx.update(|cx| run.update(cx, |r, cx| r.inspections(cx)));
    t.cx.read(|cx| {
        assert!(Arc::ptr_eq(
            inspections.read(cx).knowledge().unwrap(),
            knowledge.read(cx).snapshot().loaded.as_ref().unwrap()
        ));
        assert!(matches!(
            run.read(cx).snapshot().debug_support,
            DebugSupport::NotConnected
        ));
    });
    assert_eq!(peer.connections(), 0);
}

#[test]
fn fault_then_stream_end_keeps_original_reason_and_bounded_events() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let error = TransportError {
        kind: TransportErrorKind::InvalidUtf8,
        operation: "FAKE read".into(),
        detail: "FAKE bytes".into(),
        path: None,
        excerpt: vec![0xff, 0xfe],
    };
    for _ in 0..20 {
        t.peer.event(McpEvent::Transport(TransportEvent::Stderr(
            b"FAKE stderr".to_vec(),
        )));
    }
    t.peer
        .event(McpEvent::Transport(TransportEvent::Fault(error.clone())));
    t.cx.run_until_parked();
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
    t.peer.stream_end();
    t.cx.run_until_parked();
    let snapshot = t.snapshot();
    assert!(
        matches!(snapshot.status, ConnectionStatus::Disconnected(DisconnectReason::StreamEnded { last_fault: Some(ref actual) }) if actual == &error)
    );
    let connection = snapshot.connection.unwrap();
    assert_eq!(connection.events.len(), 16);
    assert_eq!(connection.discarded_events, 5);
    assert!(
        matches!(connection.events.last().unwrap().as_ref(), McpEvent::Transport(TransportEvent::Fault(actual)) if actual == &error)
    );
}

#[test]
fn disconnect_and_close_preserve_job_status_source_and_durable_bytes() {
    use hbs_project::run::{JobState, MockRun, Observation, StartState};
    let t = Harness::default();
    let project = t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let file = t.tree.0.join("workspace/FAKE.csv");
    std::fs::write(&file, hbs_project::fixtures::PLAIN_TC).unwrap();
    let opened =
        t.cx.update(|cx| project.update(cx, |p, cx| p.open(file.clone(), cx)));
    t.cx.run_until_parked();
    let document = opened.now_or_never().unwrap().unwrap();
    let source = t.cx.read(|cx| document.read(cx).snapshot().clone());
    let run = t.run();
    let receipt = t.cx.read(|cx| {
        run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model
                        .start(
                            &source.disk,
                            &source.document,
                            source.stamp,
                            MockRun {
                                script: file,
                                bench_config: None,
                                elf_path: None,
                                report: None,
                            },
                            std::time::Duration::ZERO,
                        )
                        .await
                })
            },
            cx,
        )
    });
    t.cx.run_until_parked();
    let id = receipt.now_or_never().unwrap().unwrap().unwrap();
    let directory = t.snapshot().state_directory.unwrap();
    let stored = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .unwrap();
    let bytes = std::fs::read(&stored).unwrap();
    let before = t.cx.read(|cx| run.read(cx).snapshot().records[0].clone());
    assert_eq!(before.id, id);
    assert!(matches!(before.start, StartState::Started));
    assert!(
        matches!(&before.status, Some(status) if status.state == JobState::Running && status.raw == "running")
    );
    t.peer.end(EndReason::StdoutClosed);
    t.cx.run_until_parked();
    for close in [false, true] {
        if close {
            t.disconnect().unwrap();
            t.cx.run_until_parked();
        }
        t.cx.read(|cx| {
            let snapshot = run.read(cx).snapshot();
            assert_eq!(snapshot.records.len(), 1);
            let kept = &snapshot.records[0];
            assert_eq!(kept.id, before.id);
            assert_eq!(kept.job, before.job);
            assert_eq!(kept.status, before.status);
            assert_eq!(kept.source.bytes, before.source.bytes);
            assert_eq!(kept.start_evidence.response, before.start_evidence.response);
            assert!(kept.retained && !kept.terminal_observed());
            assert!(!kept.cancel_attempted && !kept.summary_attempted);
            if close {
                assert_eq!(kept.observation, Observation::Stopped);
            }
        });
        assert_eq!(std::fs::read(&stored).unwrap(), bytes);
    }
    assert_eq!(t.peer.0.lock().unwrap().starts, 1);
}

#[test]
fn project_replacement_during_opening_and_connection_never_revives_old_session() {
    let t = Harness::default();
    t.setting(SettingsCommand::Reload);
    t.path("FAKE-a.exe");
    let (old, current) = t.cx.update(|cx| {
        let old = cx.new(|cx| Project::new(t.tree.0.join("workspace"), cx));
        let current = cx.new(|cx| Project::new(t.tree.0.join("other-workspace"), cx));
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(old.clone()), cx));
        assert!(matches!(
            t.connection.update(cx, |c, cx| c.connect(cx)),
            Err(ConnectionUnavailable::Opening)
        ));
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(current.clone()), cx));
        (old, current)
    });
    let weak = old.downgrade();
    drop(old);
    t.cx.run_until_parked();
    assert!(weak.upgrade().is_none());
    assert_eq!(
        t.snapshot().workspace,
        Some(t.tree.0.join("other-workspace"))
    );
    let gate = t.peer.hold_prepare();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let weak = t.run().downgrade();
    drop(current);
    t.cx.update(|cx| t.workspace.update(cx, |w, cx| w.set_project(None, cx)));
    t.cx.run_until_parked();
    assert!(weak.upgrade().is_none());
    assert!(gate.send(()).is_err());
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Unavailable(ConnectionUnavailable::NoProject)
    ));
    assert!(t.snapshot().executable.is_none());
    assert_eq!(t.peer.connections(), 1);
}

#[test]
fn no_project_opening_checking_and_bad_setting_reject_without_connecting() {
    let t = Harness::default();
    assert!(matches!(t.connect(), Err(ConnectionUnavailable::NoProject)));
    let p =
        t.cx.update(|cx| cx.new(|cx| Project::new(t.tree.0.join("workspace"), cx)));
    t.cx.update(|cx| {
        assert!(p.read(cx).run().is_none()); // Project alone has no implicit opening.
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(p.clone()), cx));
        assert!(matches!(
            t.connection.update(cx, |c, cx| c.connect(cx)),
            Err(ConnectionUnavailable::Opening)
        ));
    });
    t.cx.run_until_parked();
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Unavailable(ConnectionUnavailable::SettingChecking)
    ));
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::SettingChecking)
    ));
    t.setting(SettingsCommand::Reload);
    let reason =
        t.cx.read(|cx| {
            t.settings
                .read(cx)
                .snapshot()
                .path(hbs_project::settings::SettingKey::Hilbench)
                .cloned()
        })
        .unwrap();
    let hbs_project::settings::PathState::Unavailable { path, reason } = reason else {
        panic!()
    };
    assert!(
        matches!(t.connect(), Err(ConnectionUnavailable::SettingUnavailable { path: actual_path, reason: actual, .. }) if actual_path == path && actual == reason)
    );
    assert_eq!(t.peer.connections(), 0);
    assert_eq!(t.peer.0.lock().unwrap().closes, 0);
    assert_eq!(t.opens.load(Ordering::SeqCst), 1);
    assert_eq!(
        t.snapshot().state_directory,
        Some(t.tree.0.join("FAKE-local/hbstudio/run-state"))
    );
    assert!(t.snapshot().state_directory.unwrap().is_dir());
}

#[test]
fn connection_transitions_follow_service_events_and_preserve_recent_faults() {
    let t = Harness::default();
    t.ready();
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::NotConnected
    ));
    let prepare = t.peer.hold_prepare();
    t.connect().unwrap();
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connecting));
    t.cx.run_until_parked();
    t.cx.read(|cx| {
        assert!(matches!(
            t.run().read(cx).connection().state,
            ConnectionState::Connected
        ))
    });
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connecting)); // prepare has not returned
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::InProgress(ConnectionAction::Connect))
    ));
    assert_eq!(t.peer.connections(), 1);
    assert_eq!(
        t.peer.0.lock().unwrap().connections[0],
        (
            Some(t.tree.0.join("FAKE-a.exe")),
            t.tree.0.join("workspace")
        )
    );
    prepare.send(()).unwrap();
    t.cx.run_until_parked();
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::Unchecked);
    t.peer.end(EndReason::StdoutClosed); // independent signal; stream stays open
    t.cx.run_until_parked();
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Disconnected(DisconnectReason::Transport(EndReason::StdoutClosed))
    ));
    assert!(t.peer.0.lock().unwrap().events.is_some());
    assert_eq!(t.peer.connections(), 1);
    assert_eq!(t.snapshot().integration_notice, "연동 미검증");
    assert!(!t.snapshot().contracts.is_empty());
}

#[test]
fn raw_connect_and_prepare_failures_remain_without_retry() {
    for prepare_failure in [false, true] {
        let t = Harness::default();
        t.ready();
        let error = fixture::Peer::failure(t.tree.0.join("workspace"));
        let expected = RunError::Unavailable(Box::new(error.clone())).to_string();
        if prepare_failure {
            t.peer.0.lock().unwrap().prepare_error = Some(error);
        } else {
            t.peer.0.lock().unwrap().connect_error = Some(error);
        }
        t.connect().unwrap();
        t.cx.run_until_parked();
        let snapshot = t.snapshot();
        assert!(matches!(
            snapshot.status,
            ConnectionStatus::Unavailable(ConnectionUnavailable::Operation(_))
        ));
        assert_eq!(snapshot.failure.unwrap().description, expected);
        assert_eq!(t.peer.connections(), 1);
        // Unrelated settings notifications cannot silently clear or retry the error.
        t.setting(SettingsCommand::Reload);
        assert_eq!(t.snapshot().failure.unwrap().description, expected);
        assert_eq!(t.peer.connections(), 1);
        t.connect().unwrap(); // only the next explicit user attempt sends again
        t.cx.run_until_parked();
        assert_eq!(t.peer.connections(), 2);
        assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
        assert!(t.snapshot().failure.is_none());
    }
}

#[test]
fn surrogate_is_scoped_to_session_executable_and_retained_across_other_knowledge() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::Unchecked);
    t.knowledge(true);
    assert_eq!(
        t.snapshot().surrogate,
        SurrogateStatus::Declared("fake-query-complete".into())
    );
    t.path("FAKE-b.exe");
    assert!(t.snapshot().applies_on_reconnect);
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
    t.knowledge(false);
    assert_eq!(
        t.snapshot().surrogate,
        SurrogateStatus::Declared("fake-query-complete".into())
    );
    assert_eq!(t.peer.connections(), 1);
    t.connect().unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().executable, Some(t.tree.0.join("FAKE-b.exe")));
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::NotDeclared);
    assert!(!t.snapshot().applies_on_reconnect);
    t.path("FAKE-missing.exe");
    assert!(t.snapshot().applies_on_reconnect);
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::SettingUnavailable { .. })
    ));
    assert_eq!(t.peer.connections(), 2);
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::NotDeclared);
    assert_eq!(t.snapshot().integration_notice, "연동 미검증");
}

#[test]
fn same_executable_reload_changes_marker_but_none_does_not_erase_it() {
    let t = Harness::default();
    t.ready();
    t.knowledge(true);
    t.connect().unwrap();
    t.cx.run_until_parked();
    assert!(matches!(
        t.snapshot().surrogate,
        SurrogateStatus::Declared(_)
    ));
    t.reload_knowledge();
    t.knowledge(false);
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::NotDeclared);
    t.reload_knowledge();
    t.queries.respond(b"FAKE malformed capabilities");
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::NotDeclared);
    assert_eq!(t.peer.connections(), 1);
}

#[test]
fn other_executable_knowledge_does_not_certify_unchecked_session() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    t.path("FAKE-b.exe");
    t.knowledge(true); // obsolete A query completes and is discarded
    t.knowledge(true); // current B publication
    assert_eq!(t.snapshot().surrogate, SurrogateStatus::Unchecked);
    assert_eq!(t.peer.connections(), 1);
}

#[test]
fn cooperative_close_stays_pending_and_serializes_later_run_operations() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let release = t.peer.hold_close();
    let closes = t.peer.0.lock().unwrap().closes;
    t.disconnect().unwrap();
    t.cx.run_until_parked();
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Disconnecting
    ));
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::InProgress(
            ConnectionAction::Disconnect
        ))
    ));
    assert!(matches!(
        t.disconnect(),
        Err(ConnectionUnavailable::InProgress(
            ConnectionAction::Disconnect
        ))
    ));
    assert_eq!(t.peer.0.lock().unwrap().closes, closes + 1);
    let run = t.run();
    let exe = t.tree.0.join("FAKE-a.exe");
    let queued = t.cx.read(|cx| {
        run.read(cx).execute(
            move |m| Box::pin(async move { m.connect(Some(exe)).await }),
            cx,
        )
    });
    t.cx.run_until_parked();
    assert_eq!(t.peer.connections(), 1); // queued behind the unfinished cooperative close
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Disconnecting
    ));
    release.send(()).unwrap();
    t.cx.run_until_parked();
    queued.now_or_never().unwrap().unwrap().unwrap();
    assert_eq!(t.peer.connections(), 2);
    assert!(matches!(t.snapshot().status, ConnectionStatus::Connected));
}

#[test]
fn close_completion_and_error_keep_original_connection_evidence() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let error = TransportError {
        kind: TransportErrorKind::Write,
        operation: "FAKE close".into(),
        detail: "FAKE original cause".into(),
        path: Some("C:/FAKE/pipe".into()),
        excerpt: vec![0xff, 0x00, 0x42],
    };
    t.peer.0.lock().unwrap().close_error = Some(error.clone());
    t.disconnect().unwrap();
    t.cx.run_until_parked();
    let failure = t.snapshot().failure.unwrap();
    assert_eq!(
        failure.description,
        RunError::Close(error.clone()).to_string()
    );
    assert!(
        matches!(&failure.cause, ConnectionFailureCause::Run(RunError::Close(actual)) if actual == &error)
    );
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Unavailable(ConnectionUnavailable::Operation(_))
    ));
    t.disconnect().unwrap();
    t.cx.run_until_parked();
    assert!(matches!(
        t.snapshot().status,
        ConnectionStatus::Disconnected(DisconnectReason::Transport(EndReason::StdoutClosed))
    ));
    assert_eq!(t.snapshot().connection.unwrap().events.len(), 1);
    assert_eq!(t.peer.connections(), 1);
}

#[test]
fn location_error_retains_the_cause_without_opening_storage() {
    let t = Harness::new(|_| Err(SettingsProblem::location("FAKE known-folder failure")));
    t.project("workspace");
    assert!(
        matches!(t.snapshot().status, ConnectionStatus::Unavailable(ConnectionUnavailable::Location(ref e)) if e.message == "FAKE known-folder failure")
    );
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::Location(_))
    ));
    assert!(t.snapshot().state_directory.is_none());
    assert_eq!(t.opens.load(Ordering::SeqCst), 0);
    assert_eq!(t.peer.connections(), 0);
}

#[test]
fn unusable_and_workspace_contained_directories_preserve_storage_errors() {
    for inside in [false, true] {
        let t = Harness::new(|tree| Ok(tree.join(if inside { "workspace" } else { "FAKE-a.exe" })));
        t.ready();
        let ConnectionStatus::Unavailable(ConnectionUnavailable::Storage(error)) =
            t.snapshot().status
        else {
            panic!()
        };
        assert!(error.path.is_some());
        assert!(!error.reason.is_empty());
        if inside {
            assert!(error.reason.contains("outside the workspace"));
            assert!(!t.tree.0.join("workspace/hbstudio").exists());
        }
        assert!(matches!(
            t.connect(),
            Err(ConnectionUnavailable::Storage(_))
        ));
        assert_eq!(t.peer.connections(), 0);
    }
}

#[test]
fn duplicate_workspace_lease_is_unavailable_and_new_project_releases_old_owner() {
    let t = Harness::default();
    let old = t.ready();
    let weak_project = old.downgrade();
    let weak_run = t.run().downgrade();
    let other =
        t.cx.update(|cx| cx.new(|cx| Project::new(t.tree.0.join("workspace"), cx)));
    let directory = t.snapshot().state_directory;
    let receipt = t.cx.update(|cx| {
        other.update(cx, |p, cx| {
            p.open_run_with_backend(directory, Box::new(fixture::Peer::default()), cx)
        })
    });
    t.cx.run_until_parked();
    let duplicate = receipt.now_or_never().unwrap().unwrap();
    t.cx.read(|cx| {
        assert!(
            duplicate
                .read(cx)
                .snapshot()
                .storage_error
                .as_ref()
                .unwrap()
                .reason
                .contains("acquire workspace lease")
        )
    });
    t.cx.update(|cx| {
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(other.clone()), cx))
    });
    t.cx.run_until_parked();
    assert!(
        matches!(t.snapshot().status, ConnectionStatus::Unavailable(ConnectionUnavailable::Storage(ref error)) if error.reason.contains("acquire workspace lease"))
    );
    assert!(matches!(
        t.connect(),
        Err(ConnectionUnavailable::Storage(_))
    ));
    drop(duplicate);
    drop(other);
    drop(old);
    t.project("other-workspace");
    t.cx.run_until_parked();
    assert!(weak_project.upgrade().is_none());
    assert!(weak_run.upgrade().is_none());
    assert_eq!(t.opens.load(Ordering::SeqCst), 2);
    assert_eq!(
        t.snapshot().workspace,
        Some(t.tree.0.join("other-workspace"))
    );
    assert_eq!(t.peer.connections(), 0);
}

#[test]
fn knowledge_some_other_some_none_reaches_inspection_and_debug() {
    let t = Harness::default();
    t.ready();
    t.connect().unwrap();
    t.cx.run_until_parked();
    let run = t.run();
    let inspections = t.cx.update(|cx| run.update(cx, |r, cx| r.inspections(cx)));
    let check = || {
        t.cx.read(|cx| {
            let supplied = &t.supply.read(cx).snapshot().loaded;
            let received = inspections.read(cx).knowledge();
            assert_eq!(supplied.is_some(), received.is_some());
            if let Some(supplied) = supplied {
                assert!(Arc::ptr_eq(supplied, received.unwrap()));
            }
        })
    };
    check();
    t.cx.read(|cx| {
        assert!(matches!(
            run.read(cx).snapshot().debug_support,
            DebugSupport::KnowledgeAbsent
        ))
    });
    t.knowledge(false);
    check();
    t.cx.read(|cx| {
        assert!(matches!(
            run.read(cx).snapshot().debug_support,
            DebugSupport::Client(_)
        ))
    });
    t.path("FAKE-b.exe");
    check(); // None is forwarded during source change
    t.cx.read(|cx| {
        assert!(matches!(
            run.read(cx).snapshot().debug_support,
            DebugSupport::KnowledgeAbsent
        ))
    });
    t.knowledge(true);
    check();
    t.cx.read(|cx| assert!(matches!(&run.read(cx).snapshot().debug_support, DebugSupport::ExecutableMismatch { knowledge, connected: Some(exe) } if knowledge == &t.tree.0.join("FAKE-b.exe") && exe == &t.tree.0.join("FAKE-a.exe"))));
    t.reload_knowledge();
    t.queries.respond(b"FAKE failure");
    t.cx.run_until_parked();
    check();
    t.cx.read(|cx| {
        assert!(matches!(
            run.read(cx).snapshot().debug_support,
            DebugSupport::KnowledgeAbsent
        ))
    });
}

#[test]
fn late_construction_forwards_current_knowledge_to_already_opened_service() {
    let t = Harness::default();
    let project = t.ready();
    t.knowledge(true);
    let prior = t.run();
    let next = t.cx.update(|cx| {
        cx.new(|cx| {
            ConnectionService::new(
                t.settings.clone(),
                t.workspace.clone(),
                t.supply.clone(),
                &t.locations,
                cx,
            )
        })
    });
    t.cx.run_until_parked();
    t.cx.read(|cx| assert_eq!(next.read(cx).run(), Some(&prior)));
    let inspections =
        t.cx.update(|cx| prior.update(cx, |r, cx| r.inspections(cx)));
    t.cx.read(|cx| {
        assert!(Arc::ptr_eq(
            inspections.read(cx).knowledge().unwrap(),
            t.supply.read(cx).snapshot().loaded.as_ref().unwrap()
        ))
    });
    assert_eq!(t.peer.connections(), 0);
    t.cx.read(|cx| assert_eq!(project.read(cx).run(), Some(&prior)));
}

#[test]
fn connection_text_covers_every_local_rejection_and_preserves_failure_evidence() {
    use hbs_project::{
        run::StoreError, run_service::RunServiceError, service::ServiceError, settings::ItemState,
    };
    let failure = Arc::new(ConnectionFailure {
        action: ConnectionAction::Disconnect,
        cause: ConnectionFailureCause::Service(RunServiceError::Closed),
        description: "FAKE original failure".into(),
    });
    let cases = [
        (ConnectionUnavailable::NoProject, "프로젝트 없음"),
        (ConnectionUnavailable::Opening, "실행 기록을 여는 중"),
        (
            ConnectionUnavailable::Location(SettingsProblem::location("FAKE location")),
            "상태 폴더 위치를 얻지 못함: FAKE location",
        ),
        (
            ConnectionUnavailable::Storage(Arc::new(StoreError {
                path: Some("C:/FAKE/state".into()),
                reason: "FAKE lease".into(),
                raw: Some(vec![0xff]),
            })),
            "상태 저장소 오류: FAKE lease · 경로: C:/FAKE/state",
        ),
        (
            ConnectionUnavailable::SettingChecking,
            "hilbench 실행 파일 설정 확인 중",
        ),
        (
            ConnectionUnavailable::SettingUnavailable {
                path: Some("C:/FAKE/runner.exe".into()),
                reason: "FAKE missing".into(),
                item: Box::new(ItemState::Empty),
            },
            "hilbench 실행 파일 설정 사용 불가: FAKE missing · 경로: C:/FAKE/runner.exe",
        ),
        (
            ConnectionUnavailable::MissingSetting,
            "hilbench 실행 파일 설정 제공 안 됨",
        ),
        (
            ConnectionUnavailable::InProgress(ConnectionAction::Connect),
            "연결 중",
        ),
        (
            ConnectionUnavailable::InProgress(ConnectionAction::Disconnect),
            "끊는 중",
        ),
        (
            ConnectionUnavailable::OpenFailed(ServiceError::Closed),
            "실행 서비스 열기 실패: 서비스 닫힘",
        ),
        (
            ConnectionUnavailable::Operation(failure.clone()),
            "끊기 실패",
        ),
    ];
    for (reason, expected) in cases {
        assert_eq!(reason.to_string(), expected);
        assert_eq!(
            ConnectionStatus::Unavailable(reason).to_string(),
            format!("사용 불가({expected})")
        );
    }
    let t = Harness::default();
    let mut snapshot = t.snapshot();
    snapshot.failure = Some(failure.clone());
    let text = snapshot.text();
    assert!(
        text.details
            .contains(&"끊기 실패 원문: FAKE original failure".into())
    );
    assert!(Arc::ptr_eq(snapshot.failure.as_ref().unwrap(), &failure));
    assert!(matches!(
        failure.cause,
        ConnectionFailureCause::Service(RunServiceError::Closed)
    ));
    assert!(text.details.contains(&"실행 파일: 제공 안 됨".into()));
    assert!(
        text.details
            .iter()
            .any(|line| line.starts_with("근거 계약 ID: HC-"))
    );
}

#[test]
fn connection_text_tracks_six_statuses_surrogates_and_retains_raw_operation_error() {
    let t = Harness::default();
    assert_eq!(t.snapshot().text().status, "사용 불가(프로젝트 없음)");
    t.ready();
    assert_eq!(t.snapshot().text().status, "연결 안 됨");
    let prepare = t.peer.hold_prepare();
    t.connect().unwrap();
    assert_eq!(t.snapshot().text().status, "연결 중");
    t.cx.run_until_parked();
    prepare.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().text().status, "연결됨");
    assert_eq!(
        t.snapshot().text().surrogate.as_deref(),
        Some("대역 여부 확인 안 됨")
    );
    t.knowledge(true);
    assert_eq!(
        t.snapshot().text().surrogate.as_deref(),
        Some("대역 fake-query-complete")
    );
    t.reload_knowledge();
    t.knowledge(false);
    assert_eq!(t.snapshot().text().surrogate, None);
    let close = t.peer.hold_close();
    t.disconnect().unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().text().status, "끊는 중");
    close.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().text().status, "끊김(전송 끝: 표준 출력 닫힘)");
    let error = fixture::Peer::failure(t.tree.0.join("workspace"));
    let expected = RunError::Unavailable(Box::new(error.clone())).to_string();
    t.peer.0.lock().unwrap().prepare_error = Some(error);
    t.connect().unwrap();
    t.cx.run_until_parked();
    let snapshot = t.snapshot();
    assert_eq!(snapshot.text().status, "사용 불가(연결 실패)");
    assert!(
        snapshot
            .text()
            .details
            .contains(&format!("연결 실패 원문: {expected}"))
    );
    assert_eq!(snapshot.failure.unwrap().description, expected);
}

#[test]
fn connection_text_describes_disconnect_variants_and_all_event_shapes() {
    use hbs_project::{inspection::InspectionMessage, run::ConnectionSnapshot};
    let t = Harness::default();
    let fault = TransportError {
        kind: TransportErrorKind::Read,
        operation: "FAKE read".into(),
        detail: "FAKE failure".into(),
        path: None,
        excerpt: vec![0xff],
    };
    let cases = [
        (
            DisconnectReason::Transport(EndReason::StdoutClosed),
            "끊김(전송 끝: 표준 출력 닫힘)",
        ),
        (
            DisconnectReason::Transport(EndReason::OwnerDropped),
            "끊김(전송 끝: 연결 소유자 해제)",
        ),
        (
            DisconnectReason::Transport(EndReason::Fault(fault.clone())),
            "끊김(전송 끝: 전송 오류: FAKE read: FAKE failure · 경로: 제공 안 됨)",
        ),
        (
            DisconnectReason::StreamEnded { last_fault: None },
            "끊김(사건 스트림 끝)",
        ),
        (
            DisconnectReason::StreamEnded {
                last_fault: Some(fault.clone()),
            },
            "끊김(사건 스트림 끝 · 마지막 전송 오류: FAKE read: FAKE failure · 경로: 제공 안 됨)",
        ),
        (DisconnectReason::DriverDropped, "끊김(사건 구동기 해제)"),
    ];
    for (reason, expected) in cases {
        assert_eq!(ConnectionStatus::Disconnected(reason).to_string(), expected);
    }
    let message = InspectionMessage::parse(br#"{"jsonrpc":"2.0","method":"FAKE","id":1}"#).unwrap();
    let events = vec![
        McpEvent::Transport(TransportEvent::Message(message.clone())),
        McpEvent::Transport(TransportEvent::Stderr(b"FAKE\nstderr".to_vec())),
        McpEvent::Transport(TransportEvent::StderrDropped(Default::default())),
        McpEvent::Transport(TransportEvent::Fault(fault.clone())),
        McpEvent::Transport(TransportEvent::Ended(EndReason::StdoutClosed)),
        McpEvent::ServerRequest {
            request: message.clone(),
            reply: Ok(()),
        },
        McpEvent::ServerRequest {
            request: message.clone(),
            reply: Err(fault.clone()),
        },
        McpEvent::RequestAfterClose(message.clone()),
        McpEvent::InvalidServerMessage {
            message,
            field: "FAKE field",
        },
    ];
    let mut snapshot = t.snapshot();
    snapshot.connection = Some(ConnectionSnapshot {
        state: ConnectionState::Connected,
        events: events.into_iter().map(Arc::new).collect(),
        discarded_events: 7,
    });
    let text = snapshot.text();
    let expected = [
        "메시지 수신:",
        "표준 오류 수신: FAKE stderr",
        "표준 오류 유실:",
        "전송 오류:",
        "전송 끝:",
        "서버 요청:",
        "서버 요청:",
        "닫힌 뒤 서버 요청:",
        "서버 메시지 형태 오류(",
    ];
    let details = text.details;
    let offset = details
        .iter()
        .position(|line| line.starts_with("메시지 수신:"))
        .unwrap();
    for (line, prefix) in details[offset..].iter().zip(expected) {
        assert!(line.starts_with(prefix), "{line}");
        assert!(!line.contains('\n'));
    }
    assert!(details.contains(&"최근 사건 기록에서 앞선 7개 제외됨".into()));
    assert!(
        details
            .iter()
            .any(|line| line.contains("로컬 쓰기 완료(서버 수신 여부 미확정)"))
    );
    assert!(
        details
            .iter()
            .any(|line| line.contains("쓰기 실패: FAKE read"))
    );
    let raw = snapshot.connection.unwrap();
    assert_eq!(raw.events.len(), 9);
    assert!(
        matches!(raw.events[1].as_ref(), McpEvent::Transport(TransportEvent::Stderr(bytes)) if bytes == b"FAKE\nstderr")
    );
}

#[test]
fn inspection_text_covers_availability_categories_and_preserves_paths() {
    use hbs_project::{inspection::*, run::ConnectionSnapshot};
    let connection = ConnectionSnapshot {
        state: ConnectionState::Dormant,
        events: Vec::new(),
        discarded_events: 0,
    };
    let cases = [
        (
            InspectionUnavailable::Connection(Box::new(connection)),
            "사용 불가(연결): 연결 안 됨",
        ),
        (
            InspectionUnavailable::Source(Box::new(RunError::UnsavedChanges)),
            "저장하지 않은 편집 있음: 저장 후 검사",
        ),
        (
            InspectionUnavailable::Source(Box::new(RunError::ScriptMismatch)),
            "사용 불가(원천): 요청 파일과 열린 문서가 다름",
        ),
        (InspectionUnavailable::InProgress, "사용 불가(진행 중)"),
        (InspectionUnavailable::NotTracked, "사용 불가(등록 안 됨)"),
        (
            InspectionUnavailable::ServiceClosed,
            "사용 불가(서비스 닫힘)",
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(value.to_string(), expected);
    }
    let mut error = fixture::Peer::failure("C:/FAKE/workspace".into());
    error.reason = Box::new(UnavailableReason::ToolAbsent);
    let value = InspectionUnavailable::Client(Box::new(error));
    assert_eq!(
        value.to_string(),
        "사용 불가(도구·경로): 검사 도구 제공 안 됨"
    );
    assert_eq!(
        value.details()[0],
        "요청 경로: C:/FAKE-rejected/request.csv · 작업공간: C:/FAKE/workspace"
    );
    assert!(value.details()[1].starts_with("근거 계약 ID: HC-"));
}

#[test]
fn file_failure_text_retains_io_cause_path_operation_and_optional_os_code() {
    use hbs_project::{
        Detection, FileError, FileErrorKind, inspection::InspectionUnavailable,
        service::ServiceError,
    };
    for code in [Some(1234), None] {
        let error = FileError {
            path: "C:/FAKE/source.csv".into(),
            operation: "FAKE read operation",
            kind: FileErrorKind::Io {
                code,
                message: "FAKE original IO cause".into(),
            },
        };
        let opening =
            ConnectionUnavailable::OpenFailed(ServiceError::File(error.clone())).to_string();
        let inspection = InspectionUnavailable::Source(Box::new(RunError::ExternalChange(
            Box::new(Detection::Unreadable(error)),
        )))
        .to_string();
        assert!(opening.starts_with("실행 서비스 열기 실패:"));
        assert!(inspection.starts_with("사용 불가(바깥 변경):"));
        for text in [opening, inspection] {
            assert!(text.contains("C:/FAKE/source.csv"));
            assert!(text.contains("FAKE read operation"));
            assert!(text.contains("FAKE original IO cause"));
            assert!(text.contains(if code.is_some() {
                "OS 코드 1234"
            } else {
                "OS 코드 제공 안 됨"
            }));
            assert!(!text.contains("Io {"));
        }
    }
}

#[test]
fn inspection_text_covers_tool_and_path_rejection_variants_without_debug_names() {
    use hbs_project::{
        inspection::*,
        run::{JobState, JobStatus},
    };
    let fault = TransportError {
        kind: TransportErrorKind::Read,
        operation: "FAKE read".into(),
        detail: "FAKE failure".into(),
        path: None,
        excerpt: Vec::new(),
    };
    let cases = [
        (
            UnavailableReason::MissingExecutable,
            "hilbench 실행 파일 제공 안 됨",
        ),
        (
            UnavailableReason::Workspace(InspectPathProblem::Relative),
            "작업 폴더 오류: 절대 경로가 아님",
        ),
        (
            UnavailableReason::File(InspectPathProblem::OutsideWorkspace),
            "요청 파일 오류: 작업 폴더 밖의 경로",
        ),
        (
            UnavailableReason::Execution(fault),
            "실행 실패: FAKE read: FAKE failure · 경로: 제공 안 됨",
        ),
        (
            UnavailableReason::Mcp(InspectionMcpError::NotReady),
            "MCP 초기화 안 됨",
        ),
        (
            UnavailableReason::Shape(InspectionDecodeError::EmptyStdout),
            "표준 출력이 비어 있음",
        ),
        (UnavailableReason::ToolAbsent, "검사 도구 제공 안 됨"),
        (
            UnavailableReason::AmbiguousTool,
            "검사 도구가 여럿이라 선택할 수 없음",
        ),
        (
            UnavailableReason::ArgumentAbsent("FAKE_arg".into()),
            "도구 인자 제공 안 됨: FAKE_arg",
        ),
        (
            UnavailableReason::MissingRequired(vec!["FAKE_a".into(), "FAKE_b".into()]),
            "필수 인자 값 제공 안 됨: FAKE_a, FAKE_b",
        ),
        (
            UnavailableReason::InputPath {
                argument: "FAKE_path".into(),
                problem: InspectPathProblem::WorkspaceItself,
            },
            "인자 FAKE_path의 경로 오류: 파일 대신 작업 폴더를 지정함",
        ),
        (
            UnavailableReason::UnsupportedRequired(vec!["FAKE_arg".into()]),
            "지원하지 않는 필수 인자: FAKE_arg",
        ),
        (UnavailableReason::NotPrepared, "도구 준비 안 됨"),
        (
            UnavailableReason::PreparationAlreadyStarted,
            "도구 준비를 이미 시작함",
        ),
        (
            UnavailableReason::JobNotTerminal(JobStatus {
                raw: "FAKE-state".into(),
                state: JobState::Unknown,
            }),
            "job 종료가 관찰되지 않음: FAKE-state",
        ),
    ];
    for (reason, expected) in cases {
        let mut error = fixture::Peer::failure("C:/FAKE/workspace".into());
        error.reason = Box::new(reason);
        assert_eq!(
            InspectionUnavailable::Client(Box::new(error)).to_string(),
            format!("사용 불가(도구·경로): {expected}")
        );
    }
    for (problem, expected) in [
        (InspectPathProblem::Empty, "빈 경로"),
        (
            InspectPathProblem::NonUnicode,
            "유니코드로 표현할 수 없는 경로",
        ),
        (InspectPathProblem::DevicePath, "장치 경로는 지원하지 않음"),
        (
            InspectPathProblem::AmbiguousComponent,
            "모호한 경로 구성 요소",
        ),
        (InspectPathProblem::EscapesRoot, "루트를 벗어나는 경로"),
    ] {
        let mut error = fixture::Peer::failure("C:/FAKE/workspace".into());
        error.reason = Box::new(UnavailableReason::File(problem));
        assert_eq!(
            InspectionUnavailable::Client(Box::new(error)).to_string(),
            format!("사용 불가(도구·경로): 요청 파일 오류: {expected}")
        );
    }
}

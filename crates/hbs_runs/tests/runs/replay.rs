use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{ClientEvent, PeerInfo, RefusalData, launch};
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const BOOT: [&str; 3] = [
    "5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
    "6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7",
    "1bfc09da25479a04bdbdb88da72502417e5bca36bdcf94a59e5f64a983005e6d",
];
const STOP: [&str; 3] = [
    "c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e",
    "3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c",
    "819d9885f5121711493f988b062f245b65e86b1239a1ad880c095f632b7815d2",
];
const REFUSED: [&str; 3] = [
    "32c87acebc5c31a8520e33ddc70800e8a895794a7fda15b256d2fdefaa5d5a8b",
    STOP[1],
    "93320466931d9b0a960d7a463670d19a9ed5478a2feda7c5605cae777cc4fcca",
];
fn request(scratch: &Path, hashes: [&str; 3]) -> RunRequest {
    let digest = |hash: &str| {
        Digest::new(&format!("sha256:{hash}"))
            .unwrap_or_else(|| panic!("invalid hand digest {hash}"))
    };
    let file = RunInputFile {
        path: scratch.join("test.hbt").into(),
        digest: digest(hashes[0]),
    };
    let profile = RunInputFile {
        path: scratch.join("example.dut.toml").into(),
        digest: digest(hashes[1]),
    };
    RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest(hashes[2]),
        out: scratch.into(),
    }
}
#[gpui::test]
async fn six_replay_outcomes_keep_their_own_acknowledgements_and_record_boundaries(
    cx: &mut TestAppContext,
) {
    if supervise(
        "runs::replay::six_replay_outcomes_keep_their_own_acknowledgements_and_record_boundaries",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let root = hbs_testkit::scratch_dir("runs-six");
    for (key, script) in &support::SCRIPTS[1..7] {
        let scratch = root.join(key);
        let executable = support::replay(&scratch, script);
        let (mut control, mut events) = launch(&executable)
            .await
            .unwrap_or_else(|error| panic!("{error:?}"));
        control
            .handshake(PeerInfo {
                name: "hbstudio".into(),
                version: "test".into(),
            })
            .await
            .unwrap_or_else(|error| panic!("{error:?}"));
        let exit = control.process_exit();
        let handle = Rc::new(RefCell::new(control));
        let service = cx.new(Runs::new);
        let mut snapshots = cx.events(&service);
        let receiving = service.clone();
        let latest = Rc::new(RefCell::new(None));
        let observed = latest.clone();
        let engine_stop = *key == "refused";
        let pump = cx.spawn(move |mut app| async move {
            while let Some(event) = events
                .next_event()
                .await
                .unwrap_or_else(|error| panic!("{error:?}"))
            {
                if let ClientEvent::Progress(progress) = &event {
                    *observed.borrow_mut() = Some(progress.clone());
                }
                if engine_stop && let ClientEvent::Finished(end) = &event {
                    let debug = DebugChanged {
                        run: end.run.clone(),
                        target: Known::Known(hbs_engine_client::Target::Simulated),
                        token: 1,
                        state: Known::Known(DebugState::StopRequested),
                        frames: vec![],
                        step: None,
                        at: None,
                        until: None,
                        inspection: None,
                    };
                    receiving
                        .update(&mut app, |s, cx| {
                            s.receive(4, &ClientEvent::Debug(Arc::new(debug)), cx)
                        })
                        .unwrap();
                }
                receiving
                    .update(&mut app, |s, cx| s.receive(4, &event, cx))
                    .unwrap_or_else(|error| panic!("{error:?}"));
            }
        });
        let hashes = match *key {
            "stop" => STOP,
            "refused" => REFUSED,
            "digest" => [
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                BOOT[1],
                BOOT[2],
            ],
            _ => BOOT,
        };
        let id = service
            .update(cx, |s, cx| {
                s.start(
                    support::session(4),
                    handle.clone(),
                    request(&scratch, hashes),
                    cx,
                )
            })
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(
            service.update(cx, |s, cx| s.start(
                support::session(4),
                handle.clone(),
                request(&scratch, hashes),
                cx
            )),
            Err(RunError::Busy)
        );
        let mut phases = Vec::new();
        let mut seen_frames = Vec::new();
        let mut sent_stop = false;
        let outcome = loop {
            let RunsEvent::Changed(snapshot) = snapshots
                .next()
                .await
                .unwrap_or_else(|| panic!("run snapshots ended"))
            else {
                continue;
            };
            let run = snapshot
                .current
                .as_ref()
                .unwrap_or_else(|| panic!("expected a current run"));
            phases.push(run.phase);
            if run.phase == Phase::Running && !run.frames.is_empty() {
                seen_frames.push(run.frames.clone());
                if *key == "stop" && !sent_stop {
                    sent_stop = true;
                    // The authoritative replay contains one outer frame. With the peer now
                    // waiting for stop, drive the model's typed receiver through both stacks.
                    let mut progress = latest
                        .borrow()
                        .clone()
                        .unwrap_or_else(|| panic!("no original progress"));
                    let mut group = progress.frames[0].clone();
                    group.kind = Known::Known(FrameKind::Group);
                    group.title = "prepare".into();
                    group.step.line = 6;
                    group.step.path.push(hbs_schema::ScopeSeg::Call(6));
                    group.iteration = vec![2];
                    let mut inner = group.clone();
                    inner.kind = Known::Known(FrameKind::Step);
                    inner.title = "measure".into();
                    inner.step.line = 8;
                    inner.step.path.push(hbs_schema::ScopeSeg::Step(1));
                    progress.frames.extend([group, inner]);
                    let report = ClientEvent::Progress(progress.clone());
                    service
                        .update(cx, |s, cx| s.receive(3, &report, cx))
                        .unwrap_or_else(|e| panic!("old generation: {e:?}"));
                    assert_eq!(
                        service
                            .read_with(cx, |s, _| s.snapshot())
                            .current
                            .as_ref()
                            .map(|r| r.frames.len()),
                        Some(1)
                    );
                    service
                        .update(cx, |s, cx| s.receive(4, &report, cx))
                        .unwrap_or_else(|e| panic!("current progress: {e:?}"));
                    let nested = service.read_with(cx, |s, _| s.snapshot());
                    assert_eq!(
                        nested.current.as_ref().map(|r| r.frames.as_ref()),
                        Some(progress.frames.as_slice())
                    );

                    service
                        .update(cx, |s, cx| s.stop(id, cx))
                        .unwrap_or_else(|error| panic!("{error:?}"));
                    assert_eq!(
                        service
                            .update(cx, |s, cx| s.request_debug_control(
                                id,
                                0,
                                hbs_engine_client::DebugOperation::StepOver,
                                None,
                                cx
                            ))
                            .err(),
                        Some(RunError::StopAlreadyRequested)
                    );
                    assert_eq!(
                        service.update(cx, |s, cx| s.stop(id, cx)),
                        Err(RunError::StopAlreadyRequested)
                    );
                }
            }
            if let Some(outcome) = &run.outcome {
                break outcome.clone();
            }
        };
        assert_eq!(phases.first(), Some(&Phase::Starting));
        assert_eq!(phases.last(), Some(&Phase::Ended));
        match *key {
            "boot" => {
                assert_eq!(outcome.cause, EndCause::Finished);
                assert_eq!(outcome.exit, Some(hbs_record::ExitCode::Clean));
                assert_eq!(seen_frames[0][0].title, "Power-on boot check");
            }
            "refused" => {
                assert!(phases.contains(&Phase::StopRequested));
                assert_eq!(outcome.cause, EndCause::Finished);
                assert_eq!(outcome.exit, Some(hbs_record::ExitCode::Errored));
                assert!(phases.contains(&Phase::Running));
            }
            "stop" => {
                assert_eq!(outcome.cause, EndCause::Stopped);
                assert!(phases.contains(&Phase::StopRequested));
            }
            "digest" => {
                assert!(
                    matches!(&outcome.cause,EndCause::Refused(refusal) if matches!(refusal.reason,RefusalData::DigestMismatch{..}) && !refusal.message.is_empty())
                );
                assert!(!phases.contains(&Phase::Running));
            }
            "engine_lost" => {
                assert!(matches!(outcome.cause, EndCause::EngineEnded(_)));
                assert!(phases.contains(&Phase::Running));
                assert!(outcome.exit.is_none());
            }
            "outcome_unknown" => {
                assert!(matches!(outcome.cause, EndCause::OutcomeUnknown(_)));
                assert!(outcome.exit.is_none());
                assert!(!phases.contains(&Phase::Running));
            }
            other => panic!("{other}"),
        }
        if *key == "outcome_unknown" {
            let folder = scratch.join("20260110T000000Z-0000000a");
            fs::create_dir(&folder).unwrap_or_else(|e| panic!("history folder: {e}"));
            fs::write(
                folder.join("run.jsonl"),
                include_bytes!("../../../../fixtures/s1/runs/pass.run.jsonl"),
            )
            .unwrap_or_else(|e| panic!("history record: {e}"));
            service
                .update(cx, |s, cx| s.read_history(&scratch, cx))
                .unwrap_or_else(|e| panic!("history request: {e:?}"));
            loop {
                let next = snapshots
                    .next()
                    .await
                    .unwrap_or_else(|| panic!("history stream ended"));
                if let RunsEvent::Changed(state) = next {
                    let entries = match &state.history {
                        HistoryState::Ready(entries) => entries,
                        HistoryState::Failed { out, detail } => {
                            panic!(
                                "could not read recovery history {}: {detail:?}",
                                out.display()
                            )
                        }
                        _ => continue,
                    };
                    assert_eq!(entries.len(), 1);
                    assert_eq!(entries[0].folder.as_ref(), folder);
                    assert!(matches!(
                        entries[0].state,
                        EntryState::Recorded {
                            complete: true,
                            exit: hbs_record::ExitCode::Clean
                        }
                    ));
                    assert!(matches!(
                        state
                            .current
                            .as_ref()
                            .and_then(|r| r.outcome.as_ref())
                            .map(|o| &o.cause),
                        Some(EndCause::OutcomeUnknown(_))
                    ));
                    break;
                }
            }
        }
        // The peer answers with a masked directory and creates no actual record.
        assert!(outcome.results.is_err());
        let lost = matches!(*key, "engine_lost" | "outcome_unknown");
        if !lost {
            let shutdown = handle.borrow_mut().shutdown();
            shutdown.await.unwrap_or_else(|error| panic!("{error:?}"));
            handle.borrow().close();
        }
        pump.await;
        assert_eq!(
            exit.await.unwrap_or_else(|error| panic!("{error:?}")),
            Some(if lost { 1 } else { 0 })
        );
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&executable))
            .unwrap_or_else(|error| panic!("{error:?}"));
        let sent = journal
            .lines()
            .skip(1)
            .map(|line| {
                hbs_wire::control::mask_transcript_line(line)
                    .unwrap_or_else(|error| panic!("{error:?}"))
            })
            .collect::<Vec<_>>();
        let expected = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>();
        if *key == "engine_lost" {
            // The peer exits immediately after writing progress; a credit racing its exit
            // may fail to reach the journal (the N transcript contains no expected credit).
            assert!(sent.starts_with(&expected.iter().map(|s| s.to_string()).collect::<Vec<_>>()));
        } else {
            assert_eq!(sent, expected);
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|error| panic!("{error:?}"));
}

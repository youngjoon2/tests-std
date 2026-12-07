//! FX-LIVE fix round 1 (the review's F2), the run model's share: over the replay peer of the hand
//! bench transcript `fixtures/s9/live/manual.transcript`, a debug run held at its failure takes
//! the halt's inspection again at the halt's token in place of the one it had, keeps the halt
//! itself (its token, its state, its receipt time), and the continue with that token goes. The
//! masked journal must equal the transcript's request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{BenchControl, PeerInfo, launch};
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::control::{ManualAt, ManualKind, ManualRequest, ManualTarget};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/live/manual.transcript");
const GENERATION: u64 = 1;

/// The transcript's bench run: its test file, profile and digest by hand, bench connection 7.
fn request(scratch: &Path) -> RunRequest {
    let digest = |fill: &str| {
        Digest::new(&format!("sha256:{}", fill.repeat(64)))
            .unwrap_or_else(|| panic!("invalid hand digest {fill}"))
    };
    let file = RunInputFile {
        path: scratch.join("test.hbt").into(),
        digest: digest("a"),
    };
    let profile = RunInputFile {
        path: scratch.join("example.dut.toml").into(),
        digest: digest("c"),
    };
    RunRequest {
        target: RunTarget::Bench { session: 7 },
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest("b"),
        out: scratch.into(),
    }
}

/// The transcript's manual call of `member` of `role` at the halt (token 2) of the engine's run
/// `run`, at the bench connection's revision 4. The journal check holds it to the hand bytes.
fn manual(run: &str, role: &str, kind: ManualKind, member: &str) -> ManualRequest {
    ManualRequest {
        session: 7,
        revision: 4,
        at: ManualAt::Halted {
            run: run.into(),
            token: 2,
        },
        target: ManualTarget::Role(role.into()),
        kind: Known::Known(kind),
        member: member.into(),
        args: Vec::new(),
        values: None,
    }
}

/// The first published run view that `ready` accepts. A control error fails the test.
async fn observed(
    snapshots: &mut futures::channel::mpsc::UnboundedReceiver<RunsEvent>,
    what: &str,
    ready: impl Fn(&RunView) -> bool,
) -> Arc<RunView> {
    loop {
        match snapshots
            .next()
            .await
            .unwrap_or_else(|| panic!("run events ended before {what}"))
        {
            RunsEvent::Changed(snapshot) => {
                if let Some(run) = snapshot.current.as_ref().filter(|run| ready(run)) {
                    return run.clone();
                }
            }
            RunsEvent::ControlError { detail, .. } => {
                panic!("control error before {what}: {detail:?}")
            }
            _ => {}
        }
    }
}

fn held_roles(run: &RunView) -> Option<Vec<String>> {
    let debug = run.debug.as_ref()?;
    let inspection = debug.inspection.as_ref()?;
    Some(inspection.held.iter().map(|h| h.role.clone()).collect())
}

/// The slips: the inspection again dropped by the model (the panel left with the pair the
/// engine no longer holds), taken as a new position (its receipt time renewed, or the halt's
/// state and token replaced), or applied to the halt of another token.
#[gpui::test]
async fn a_halts_inspection_again_replaces_the_halts_and_keeps_the_halt(cx: &mut TestAppContext) {
    if supervise(
        "runs::live::a_halts_inspection_again_replaces_the_halts_and_keeps_the_halt",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-live");
    let executable = support::replay(&scratch, SCRIPT);
    let (mut control, mut events) = launch(&executable)
        .await
        .unwrap_or_else(|error| panic!("{error:?}"));
    control
        .handshake_bench(PeerInfo {
            name: "hbstudio".into(),
            version: "test".into(),
        })
        .await
        .unwrap_or_else(|error| panic!("{error:?}"));
    let exit = control.process_exit();
    let handle = Rc::new(RefCell::new(control));
    let service = cx.new(Runs::new);
    service.update(cx, |s, _| s.inspect_debug_halts());
    let mut snapshots = cx.events(&service);
    let receiving = service.clone();
    let pump = cx.spawn(move |mut app| async move {
        while let Some(event) = events
            .next_event()
            .await
            .unwrap_or_else(|error| panic!("{error:?}"))
        {
            receiving
                .update(&mut app, |s, cx| s.receive(GENERATION, &event, cx))
                .unwrap_or_else(|error| panic!("{error:?}"));
        }
    });
    let id = service
        .update(cx, |s, cx| {
            s.start_debug(
                support::session(GENERATION),
                handle.clone(),
                request(&scratch),
                Vec::new(),
                true,
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    let halt = observed(&mut snapshots, "the halt", |run| {
        held_roles(run).is_some_and(|roles| roles == ["cooler"])
    })
    .await;
    let at = halt.debug.clone().unwrap_or_else(|| panic!("no halt"));
    assert_eq!(at.state, Known::Known(DebugState::AtFailure));
    let engine_run = at.run.clone();
    let stop =
        handle
            .borrow_mut()
            .manual(&manual(&engine_run, "cooler", ManualKind::Invoke, "stop"));
    stop.await.unwrap_or_else(|error| panic!("{error:?}"));
    let stopped = observed(&mut snapshots, "the inspection without the pair", |run| {
        held_roles(run).is_some_and(|roles| roles.is_empty())
    })
    .await;
    let now = stopped.debug.clone().unwrap_or_else(|| panic!("no halt"));
    assert_eq!(
        (
            now.token,
            now.state.clone(),
            now.step.clone(),
            now.at.clone()
        ),
        (at.token, at.state.clone(), at.step.clone(), at.at.clone())
    );
    assert_eq!(stopped.debug_received, halt.debug_received);
    assert_eq!(stopped.phase, halt.phase);
    let read = handle
        .borrow_mut()
        .manual(&manual(&engine_run, "probe", ManualKind::Read, "state"));
    read.await.unwrap_or_else(|error| panic!("{error:?}"));
    let with_state = observed(&mut snapshots, "the target's state", |run| {
        run.debug
            .as_ref()
            .and_then(|d| d.inspection.as_ref())
            .is_some_and(|i| i.targets.iter().any(|t| t.state.is_some()))
    })
    .await;
    assert_eq!(with_state.debug.as_ref().map(|d| d.token), Some(at.token));
    let accepted = service.update(cx, |s, cx| {
        s.request_debug_control(id, at.token, DebugOperation::Continue, None, cx)
            .unwrap_or_else(|error| panic!("continue at the halt's token: {error:?}"))
    });
    accepted
        .await
        .unwrap_or_else(|error| panic!("continue reply: {error:?}"));
    let ended = observed(&mut snapshots, "the end of the run", |run| {
        run.outcome.is_some()
    })
    .await;
    assert_eq!(ended.phase, Phase::Ended);
    let shutdown = handle.borrow_mut().shutdown();
    shutdown.await.unwrap_or_else(|error| panic!("{error:?}"));
    handle.borrow().close();
    pump.await;
    assert_eq!(
        exit.await.unwrap_or_else(|error| panic!("{error:?}")),
        Some(0)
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
    let expected = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>();
    assert_eq!(sent, expected);
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

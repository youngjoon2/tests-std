//! Package UXR-W3J (contract change UXR-C4), the run model's share: over the replay peer of the
//! hand transcript `fixtures/s16/control/values.transcript`, a model that names its debug halts
//! asks for the values with the inspection, and its run view carries the names of the breakpoint
//! and the failure's names and stopping verdict as the engine sent them. The masked journal must
//! equal the transcript's request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{PeerInfo, launch};
use hbs_runs::*;
use hbs_schema::{Digest, ScopeSeg, StepRef};
use hbs_testkit::{Limits, Role, supervise};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("../../../../fixtures/s16/control/values.transcript");
const GENERATION: u64 = 1;

fn digest(fill: &str) -> Digest {
    Digest::new(&format!("sha256:{}", fill.repeat(64)))
        .unwrap_or_else(|| panic!("invalid hand digest {fill}"))
}

/// The transcript's simulated run: its test file, profile and digest by hand.
fn request(scratch: &Path) -> RunRequest {
    let file = RunInputFile {
        path: scratch.join("test.hbt").into(),
        digest: digest("a"),
    };
    let profile = RunInputFile {
        path: scratch.join("example.dut.toml").into(),
        digest: digest("c"),
    };
    RunRequest {
        target: RunTarget::Simulated,
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest("b"),
        out: scratch.into(),
    }
}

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

/// The names of the run view's halt and their states.
fn names(run: &RunView) -> Option<Vec<(String, Known<BindingState>)>> {
    let (names, _) = run.debug.as_ref()?.inspection.as_ref()?.bindings.clone()?;
    Some(names.into_iter().map(|b| (b.name, b.state)).collect())
}

/// The slips: `values` not asked (the journal's start differs from the transcript's), the names
/// or the stopping verdict dropped by the model, the breakpoint's names kept at the failure.
#[gpui::test]
async fn a_model_that_names_its_halts_asks_for_the_values_and_keeps_them(cx: &mut TestAppContext) {
    if supervise(
        "runs::values::a_model_that_names_its_halts_asks_for_the_values_and_keeps_them",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-values");
    let executable = support::replay(&scratch, SCRIPT);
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
    service.update(cx, |s, _| {
        s.inspect_debug_halts();
        s.name_debug_halts();
    });
    let mut snapshots = cx.events(&service);
    let receiving = service.clone();
    let _pump = cx.spawn(move |mut app| async move {
        while let Ok(Some(event)) = events.next_event().await {
            if receiving
                .update(&mut app, |s, cx| s.receive(GENERATION, &event, cx))
                .is_err()
            {
                break;
            }
        }
    });
    let breakpoint = StepRef {
        input: digest("a"),
        line: 9,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    };
    let id = service
        .update(cx, |s, cx| {
            s.start_debug(
                support::session(GENERATION),
                handle.clone(),
                request(&scratch),
                vec![breakpoint],
                true,
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    let value = Known::Known(BindingState::Value);
    let at_break = observed(&mut snapshots, "the breakpoint's names", |run| {
        names(run).is_some()
    })
    .await;
    assert_eq!(
        names(&at_break).unwrap_or_default(),
        [
            ("supply".to_owned(), value.clone()),
            ("channel".to_owned(), value.clone()),
            ("current".to_owned(), Known::Known(BindingState::Empty)),
        ]
    );
    let token = at_break.debug.as_ref().map_or(0, |d| d.token);
    let accepted = service.update(cx, |s, cx| {
        s.request_debug_control(id, token, DebugOperation::Continue, None, cx)
            .unwrap_or_else(|error| panic!("continue at the breakpoint: {error:?}"))
    });
    accepted
        .await
        .unwrap_or_else(|error| panic!("continue reply: {error:?}"));
    let at_failure = observed(&mut snapshots, "the failure's cause", |run| {
        run.debug
            .as_ref()
            .and_then(|d| d.inspection.as_ref())
            .is_some_and(|i| i.stopped_by.is_some())
    })
    .await;
    let names_now = names(&at_failure).unwrap_or_default();
    assert_eq!(names_now[2], ("current".to_owned(), value));
    let stopped = at_failure
        .debug
        .as_ref()
        .and_then(|d| d.inspection.as_ref())
        .and_then(|i| i.stopped_by.clone())
        .unwrap_or_else(|| panic!("no cause"));
    assert_eq!(stopped.cause, Known::Known(StopCause::Failure));
    assert_eq!(stopped.verdicts.len(), 1);
    let token = at_failure.debug.as_ref().map_or(0, |d| d.token);
    let stop = service.update(cx, |s, cx| {
        s.request_debug_control(id, token, DebugOperation::Stop, None, cx)
            .unwrap_or_else(|error| panic!("stop at the failure: {error:?}"))
    });
    stop.await
        .unwrap_or_else(|error| panic!("stop reply: {error:?}"));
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
    // The script ends with the stop's answer: the peer ends at the end of its input.
    handle.borrow().close();
    exit.await.unwrap_or_else(|error| panic!("{error:?}"));
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

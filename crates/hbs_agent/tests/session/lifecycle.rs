use super::{LIMITS, peer};
use futures::{StreamExt, executor::block_on};
use hbs_agent::acp::*;
use hbs_testkit::{Role, supervise};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn expand(script: &str, cwd: &Path) -> std::io::Result<String> {
    Ok(script.replace("%EDIT_DIR%", &serde_json::to_string(cwd)?))
}

async fn start(script: &str) -> std::io::Result<(Client, Events, PathBuf)> {
    let cwd = std::env::current_dir()?;
    let exe = cwd.join("example-agent.exe");
    let test = std::env::current_exe()?;
    let bin = test
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| std::io::Error::other("missing test binary directory"))?;
    fs::copy(bin.join("hbs-peer.exe"), &exe)?;
    fs::write(peer::script_path(&exe), expand(script, &cwd)?)?;
    let (client, events) = Client::launch(Launch {
        executable: exe.clone(),
        args: vec![],
        environment: vec![],
        workspace: cwd,
        confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
    })
    .await
    .map_err(|error| std::io::Error::other(format!("peer launch: {error:?}")))?;
    Ok((client, events, exe))
}

fn journal(exe: &Path, script: &str) -> std::io::Result<()> {
    let script = expand(script, &std::env::current_dir()?)?;
    let parse = serde_json::from_str::<serde_json::Value>;
    let expected = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(parse)
        .collect::<Result<Vec<_>, _>>()?;
    let actual = fs::read_to_string(peer::journal_path(exe))?;
    assert_eq!(
        actual
            .lines()
            .map(serde_json::from_str::<serde_json::Value>)
            .collect::<Result<Vec<_>, _>>()?,
        expected
    );
    Ok(())
}

async fn next(events: &mut Events) -> Event {
    while let Some(event) = events.next().await {
        if !matches!(event, Event::Transport(TransportEvent::Message(_))) {
            return event;
        }
    }
    panic!("scripted peer ended before the expected session event")
}
#[test]
fn protocol_mismatch_keeps_the_raw_version_and_reclaims_the_child() {
    if supervise(
        "session::lifecycle::protocol_mismatch_keeps_the_raw_version_and_reclaims_the_child",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    block_on(async {
        let script = include_str!("../../../../fixtures/s6/acp/version-refusal.script");
        let (mut client, _, exe) = start(script).await.unwrap();
        let err = client.initialize().unwrap().await.unwrap_err();
        assert!(matches!(err.kind,ErrorKind::VersionMismatch{received} if received.get()=="2"));
        assert!(matches!(err.cleanup, Some(Ok(_))));
        journal(&exe, script).unwrap();
    });
}
#[test]
fn authentication_required_keeps_the_advertised_methods_and_reclaims_the_child() {
    if supervise(
        "session::lifecycle::authentication_required_keeps_the_advertised_methods_and_reclaims_the_child",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    block_on(async {
        let script = include_str!("../../../../fixtures/s6/acp/login-required.script");
        let (mut client, _, exe) = start(script).await.unwrap();
        let init = client.initialize().unwrap().await.unwrap();
        assert!(init.auth_methods.unwrap().get().contains("Example login"));
        let err = client
            .new_session(SessionOptions::default())
            .unwrap()
            .await
            .unwrap_err();
        assert!(matches!(
            err.kind,
            ErrorKind::Rejected {
                operation: Operation::NewSession,
                authentication_required: true
            }
        ));
        assert!(matches!(err.cleanup, Some(Ok(_))));
        journal(&exe, script).unwrap();
    });
}
#[test]
fn eof_during_an_open_turn_is_a_lost_response_with_process_cleanup() {
    if supervise(
        "session::lifecycle::eof_during_an_open_turn_is_a_lost_response_with_process_cleanup",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    block_on(async {
        let script = include_str!("../../../../fixtures/s6/acp/turn-eof.script");
        let (mut client, mut events, exe) = start(script).await.unwrap();
        client.initialize().unwrap().await.unwrap();
        client
            .new_session(SessionOptions::default())
            .unwrap()
            .await
            .unwrap();
        let block = serde_json::value::to_raw_value(&hbs_wire::acp::prompt_text("Review")).unwrap();
        let error = client.prompt(&[block]).unwrap().await.unwrap_err();
        assert!(matches!(error.kind, ErrorKind::NoResponse(_)));
        assert!(matches!(error.cleanup, Some(Ok(_))));
        let mut ended = false;
        while let Some(event) = events.next().await {
            if matches!(event, Event::Transport(TransportEvent::Ended(_))) {
                ended = true;
                break;
            }
        }
        assert!(ended);
        journal(&exe, script).unwrap();
    });
}
#[test]
fn only_live_one_time_choices_can_be_answered_and_every_refusal_reaches_the_peer() {
    if supervise(
        "session::lifecycle::only_live_one_time_choices_can_be_answered_and_every_refusal_reaches_the_peer",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    block_on(async {
        let script = include_str!("../../../../fixtures/s6/acp/permission-lifecycle.script");
        let (mut client, mut events, exe) = start(script).await.unwrap();
        client.initialize().unwrap().await.unwrap();
        client
            .new_session(SessionOptions::default())
            .unwrap()
            .await
            .unwrap();
        let block = serde_json::value::to_raw_value(&hbs_wire::acp::prompt_text("Review")).unwrap();
        let turn = client.prompt(&[block]).unwrap();
        assert!(matches!(
            next(&mut events).await,
            Event::UnsupportedRequest {
                written: Ok(()),
                ..
            }
        ));
        let Event::Permission {
            permission,
            resolution: Resolution::AwaitingDecision,
        } = next(&mut events).await
        else {
            panic!("missing one-time choice")
        };
        assert!(matches!(
            next(&mut events).await,
            Event::DuplicateRequest(_)
        ));
        assert!(matches!(
            client.decide(permission.token, Decision::Select("allow_always".into())),
            Err(Error {
                kind: ErrorKind::OptionNotSelectable,
                ..
            })
        ));
        let reply = client
            .decide(permission.token, Decision::Reject)
            .unwrap()
            .await;
        assert!(matches!(reply,DecisionResult::Replied(reply) if reply.written.is_ok()));
        assert!(matches!(
            next(&mut events).await,
            Event::Permission {
                resolution: Resolution::Rejected {
                    reason: Denial::OutsideWorkspace,
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            next(&mut events).await,
            Event::Permission {
                resolution: Resolution::NoRejectOption {
                    reason: Some(Denial::UnknownKind),
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            next(&mut events).await,
            Event::Permission {
                resolution: Resolution::TurnCancelled(_),
                ..
            }
        ));
        assert_eq!(turn.await.unwrap().stop_reason, StopReason::Cancelled);
        assert!(matches!(
            next(&mut events).await,
            Event::InactivePermission {
                written: Ok(()),
                ..
            }
        ));
        client.close().await.unwrap();
        journal(&exe, script).unwrap();
    });
}

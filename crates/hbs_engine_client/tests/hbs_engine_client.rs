//! Contract 33d public surface and independently scripted engine behavior.

#![cfg(test)]

mod protocol;
mod real;
mod replay;
mod support;

use futures::{executor::block_on, future::BoxFuture};
use hbs_engine_client::*;
use std::path::Path;

type EventReply<'a> = BoxFuture<'a, Result<Option<ClientEvent>, ClientError>>;

#[test]
fn the_public_surface_keeps_the_model_independent_of_rpc_io() {
    let _: fn(&Path) -> Reply<(EngineControl, ControlEvents)> = launch;
    let _: fn(&mut EngineControl, PeerInfo) -> Reply<Initialized> = EngineControl::handshake;
    let _: fn(&mut EngineControl, StartRequest) -> Reply<StartOutcome> = EngineControl::start;
    let _: fn(&mut EngineControl, &str) -> Reply<StopRequested> = EngineControl::stop;
    let _: fn(&EngineControl) -> Reply<()> = EngineControl::heartbeat;
    let _: fn(&mut EngineControl) -> Reply<()> = EngineControl::shutdown;
    let _: fn(&EngineControl) = EngineControl::close;
    let _: for<'a> fn(&'a mut ControlEvents) -> EventReply<'a> = ControlEvents::next_event;
    let _: fn(StartOutcome) = all_start_outcomes;
    assert_eq!(HEARTBEAT_INTERVAL_MS, 500);
}

#[test]
fn invalid_paths_fail_without_a_fallback_executable() {
    let scratch = hbs_testkit::scratch_dir("engine-client-contract");
    let missing = scratch.join("no-engine.exe");
    assert!(matches!(
        block_on(launch(&missing)),
        Err(ClientError::Launch(hbs_rpc::Error {
            kind: hbs_rpc::ErrorKind::MissingExecutable,
            ..
        }))
    ));
    assert!(matches!(
        block_on(launch(Path::new(""))),
        Err(ClientError::Launch(hbs_rpc::Error {
            kind: hbs_rpc::ErrorKind::RelativeExecutable,
            ..
        }))
    ));
    assert!(matches!(
        block_on(launch(Path::new("hbs.exe"))),
        Err(ClientError::Launch(hbs_rpc::Error {
            kind: hbs_rpc::ErrorKind::RelativeExecutable,
            ..
        }))
    ));
    assert!(!missing.exists());
    assert_eq!(std::fs::read_dir(&scratch).unwrap().count(), 0);
    std::fs::remove_dir(&scratch).unwrap();
}

fn all_start_outcomes(outcome: StartOutcome) {
    // Exhaustiveness and these bindings pin the three public data shapes at compile time.
    match outcome {
        StartOutcome::Started(value) => {
            let _: Started = value;
        }
        StartOutcome::NotStarted(value) => {
            let _: NotStarted = value;
        }
        StartOutcome::OutcomeUnknown { reason } => {
            let _: EngineEnd = reason;
        }
    }
}

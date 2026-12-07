use super::*;
use std::{os::windows::io::AsRawHandle, time::Duration};
use windows::Win32::{Foundation::HANDLE, System::Threading::GetExitCodeProcess};

#[test]
fn releasing_safe_owners_delivers_eof_without_forcing_the_child() {
    if supervised(
        "transport::safe_eof::releasing_safe_owners_delivers_eof_without_forcing_the_child",
    ) {
        return;
    }
    test(async {
        for action in ["close", "drop"] {
            let mut peer = Fixture::start("eof_exit", Termination::SafeOnEof).await;
            assert_eq!(
                peer.conn().reap_within(Duration::ZERO),
                Reaped::StillRunning
            );
            {
                let mut wait = Box::pin(peer.conn().wait());
                assert_eq!(wait_until(&mut wait, Duration::ZERO), Err(Elapsed));
            }
            assert!(!peer.eof.is_set());
            match action {
                "drop" => drop(peer.connection.take()),
                _ => peer.conn().close_stdin(),
            }
            peer.eof.wait();
            assert!(alive(&peer.processes[0]));
            peer.release.set();
            if peer.connection.is_some() {
                assert_eq!(peer.conn().wait().await.unwrap().code, Some(37));
            }
            ended(&peer.processes[0]);
            assert_eq!(
                std::fs::read(peer.cwd.join("eof.txt")).unwrap(),
                b"stdin EOF"
            );
        }
    });
}

#[test]
fn dropping_safe_events_never_forces_the_child_and_wait_keeps_the_self_exit() {
    if supervised(
        "transport::safe_eof::dropping_safe_events_never_forces_the_child_and_wait_keeps_the_self_exit",
    ) {
        return;
    }
    test(async {
        let (eof, release) = (Signal::new(), Signal::new());
        let mut launch = spec("eof_exit", Termination::SafeOnEof);
        env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        let (connection, mut events) = connect(launch).await.unwrap();
        let child = handle(connection.pid());
        for _ in 0..3 {
            events.next().await.unwrap();
        }
        drop(events);
        assert!(alive(&child));
        connection.close_stdin();
        eof.wait();
        assert!(alive(&child));
        release.set();
        assert_eq!(connection.wait().await.unwrap().code, Some(37));
    });
}

/// SIM-REAP: a child that exited while another member of its job has not
/// ended is `Unsettled` with its exit, never `StillRunning` and never
/// `Exited`; with that member's end it is `Exited`. While the child itself
/// runs it is `StillRunning`, whatever else its job holds. The member's end is
/// held by the test and the child's exit is awaited, so the limit is zero and
/// nothing depends on time. The slips: the exited child said to run (the limit
/// looked at alone), the exit alone taken for the end of the job (a driver's
/// locks would be released with a member left), a running child said to have
/// exited.
#[test]
fn an_exited_child_is_unsettled_until_the_other_members_of_its_job_ended() {
    if supervised(
        "transport::safe_eof::an_exited_child_is_unsettled_until_the_other_members_of_its_job_ended",
    ) {
        return;
    }
    test(async {
        for policy in [Termination::SafeOnEof, Termination::OwnedTree] {
            let mut peer = Fixture::start("eof_exit", policy).await;
            let member = hbs_testkit::hold_member(peer.conn().pid());
            peer.conn().close_stdin();
            peer.eof.wait();
            assert!(alive(&peer.processes[0]));
            assert_eq!(
                peer.conn().reap_within(Duration::ZERO),
                Reaped::StillRunning
            );
            peer.release.set();
            let exit = peer.conn().process_exit().await.unwrap();
            assert_eq!(exit.code, Some(37));
            let unsettled = Reaped::Unsettled {
                exit,
                failure: None,
            };
            assert_eq!(peer.conn().reap_within(Duration::ZERO), unsettled);
            // Looking changed nothing.
            assert_eq!(peer.conn().reap_within(Duration::ZERO), unsettled);
            member.release();
            assert_eq!(
                peer.conn().reap_within(Duration::from_secs(60)),
                Reaped::Exited(exit)
            );
        }
    });
}

#[test]
fn explicit_safe_termination_waits_for_every_descendant() {
    if supervised("transport::safe_eof::explicit_safe_termination_waits_for_every_descendant") {
        return;
    }
    test(async {
        let mut peer = Fixture::start("tree", Termination::SafeOnEof).await;
        let descendant = peer.message().await;
        let params: serde_json::Value =
            serde_json::from_str(descendant.field("params").unwrap().get()).unwrap();
        peer.track(params["pid"].as_u64().unwrap() as u32);
        assert!(peer.processes.iter().all(alive));
        peer.conn().terminate().await.unwrap();
        assert!(peer.processes.iter().all(|process| !alive(process)));
    });
}

#[test]
fn abrupt_owner_exit_preserves_safe_children_and_kills_owned_children() {
    if supervised(
        "transport::safe_eof::abrupt_owner_exit_preserves_safe_children_and_kills_owned_children",
    ) {
        return;
    }
    test(async {
        for mode in ["safe_owner_exit", "owned_eof_owner_exit"] {
            let mut peer = Fixture::start(mode, Termination::Cooperative).await;
            let child = peer.message().await;
            let params: serde_json::Value =
                serde_json::from_str(child.field("params").unwrap().get()).unwrap();
            peer.track(params["pid"].as_u64().unwrap() as u32);
            peer.conn().close_stdin();
            ended(&peer.processes[0]);
            if mode == "safe_owner_exit" {
                peer.eof.wait();
                assert!(alive(&peer.processes[1]));
                peer.release.set();
            }
            ended(&peer.processes[1]);
            assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
            let mut code = 0;
            unsafe {
                GetExitCodeProcess(HANDLE(peer.processes[1].as_raw_handle()), &mut code).unwrap();
            }
            if mode == "safe_owner_exit" {
                assert_eq!(code, 37);
            } else {
                assert_ne!(code, 37);
            }
        }
    });
}

use super::*;

#[test]
fn launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods() {
    if supervised(
        "transport::reserve::launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods",
    ) {
        return;
    }
    test(async {
        for reserve in [8, 15] {
            for extra in [false, true] {
                let (eof, release) = (Signal::new(), Signal::new());
                let mut launch = spec("reserve_flood", Termination::SafeOnEof);
                env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
                env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
                let (mut connection, mut events) =
                    connect_device(launch, DevicePolicy { classify, reserve })
                        .await
                        .unwrap();
                // At reserve 15 the two libtest prelude lines can themselves be
                // lossy. Drain through ready before starting the measured flood.
                loop {
                    match events.next().await.unwrap() {
                        Event::Message(message) => {
                            assert_eq!(message.field("method").unwrap().get(), "\"ready\"");
                            break;
                        }
                        Event::Fault(error) => assert_eq!(error.kind, ErrorKind::InvalidJson),
                        Event::Dropped(_) => {}
                        event => panic!("unexpected prelude: {event:?}"),
                    }
                }
                let params = raw(&format!("[{reserve},{extra}]"));
                let reply = connection.request("start", Some(&params)).unwrap().await;
                if extra {
                    assert!(matches!(
                        reply,
                        Err(RequestError::NoResponse(EndReason::Fault(Error {
                            kind: ErrorKind::QueueFull,
                            ..
                        })))
                    ));
                } else {
                    reply.unwrap();
                    assert!(connection.end_reason().is_none());
                    connection.close_stdin();
                }
                eof.wait();
                release.set();
                assert_eq!(connection.wait().await.unwrap().code, Some(0));
                let mut reported = 0;
                let (mut logs, mut faults, mut bytes, mut normals, mut ends) =
                    (0, 0, 0, Vec::new(), 0);
                while let Some(event) = events.next().await {
                    match event {
                        Event::Message(message) => {
                            if message.field("method").unwrap().get() == "\"log\"" {
                                logs += 1;
                            } else {
                                normals.push(message.field("params").unwrap().get().to_owned());
                            }
                        }
                        Event::Fault(error) => {
                            if extra && error.kind == ErrorKind::QueueFull {
                                ends += 1;
                            } else {
                                assert_eq!(error.kind, ErrorKind::InvalidJson);
                                faults += 1;
                            }
                        }
                        Event::Dropped(count) => {
                            assert!(!count.overflowed);
                            logs += count.messages;
                            faults += count.faults;
                        }
                        Event::Stderr(chunk) => bytes += chunk.len() as u64,
                        Event::StderrDropped(loss) => {
                            assert!(!loss.overflowed);
                            reported += loss.bytes;
                        }
                        Event::Ended(_) => ends += 1,
                    }
                }
                let total = connection.stderr_loss();
                assert!(!total.overflowed && reported <= total.bytes);
                assert_eq!(
                    (logs, faults, bytes + total.bytes, ends),
                    (32, 32, peer::STDERR_BURST_BYTES as u64, 1)
                );
                assert_eq!(
                    normals,
                    (0..reserve)
                        .map(|index| format!("[{index}]"))
                        .collect::<Vec<_>>()
                );
            }
        }
    });
}

#[test]
fn served_reserve_keeps_normal_events_after_lossy_and_malformed_floods() {
    if supervised(
        "transport::reserve::served_reserve_keeps_normal_events_after_lossy_and_malformed_floods",
    ) {
        return;
    }
    use std::{io::Write, os::windows::process::CommandExt, process::Stdio};
    use windows::Win32::System::Threading::CREATE_NO_WINDOW;
    for reserve in [8, 15] {
        for extra in [0, 1] {
            let mut child = native_fixture_command(&format!("serve_reserve_{reserve}_{extra}"))
                .creation_flags(CREATE_NO_WINDOW.0)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut input = child.stdin.take().unwrap();
            for _ in 0..32 {
                input
                    .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"log\"}\nmalformed\n")
                    .unwrap();
            }
            for index in 0..reserve + extra {
                writeln!(
                    input,
                    r#"{{"jsonrpc":"2.0","method":"normal","params":[{index}]}}"#
                )
                .unwrap();
            }
            drop(input);
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

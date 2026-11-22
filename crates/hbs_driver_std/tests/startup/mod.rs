use std::{path::Path, time::Duration};

const LINES: &str = include_str!("data/startup.lines");

#[test]
fn missing_arguments_are_refused_then_the_process_ends() {
    // Mutation: silently succeeds, changes the closed error kind, drops the id, or hangs.
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };
    if hbs_testkit::supervise(
        "startup::missing_arguments_are_refused_then_the_process_ends",
        limits,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let lines: Vec<_> = LINES.split_inclusive('\n').collect();
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[0], "hbs-driver-startup 1\n");
    assert!(!LINES.contains('\r'));
    let result = hbs_testkit::run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs-driver-std")),
        &[],
        &std::env::current_dir().unwrap(),
        lines[1].as_bytes(),
        limits,
    );
    assert_eq!(result.exit_code, Some(2));
    // RPC writes its envelope keys in lexical order; body order is the wire contract's.
    assert_eq!(result.stdout, lines[2].as_bytes());
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing --descriptor"));
}

#[test]
fn startup_eof_and_wrong_first_message_have_no_success_reply() {
    // Mutation: startup errors become successful initialization or wait for another request.
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };
    if hbs_testkit::supervise(
        "startup::startup_eof_and_wrong_first_message_have_no_success_reply",
        limits,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let cwd = std::env::current_dir().unwrap();
    let lines: Vec<_> = LINES.split_inclusive('\n').collect();
    let cases: &[(&[u8], &str)] = &[
        (b"", "initialize input ended or failed"),
        (lines[3].as_bytes(), "initialize request required"),
        (lines[4].as_bytes(), "initialize must be first"),
    ];
    for (input, reason) in cases {
        let result = hbs_testkit::run_bounded(
            Path::new(env!("CARGO_BIN_EXE_hbs-driver-std")),
            &[],
            &cwd,
            input,
            limits,
        );
        assert_eq!(result.exit_code, Some(74));
        assert!(result.stdout.is_empty());
        assert!(
            std::str::from_utf8(&result.stderr)
                .unwrap()
                .contains(reason)
        );
    }
}

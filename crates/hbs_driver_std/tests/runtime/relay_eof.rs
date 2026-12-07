use super::*;
use hbs_wire::device::{Body, SafePlan, SafePlanEntry};

/// The hand cases of `relay-eof.cases`, in file order: the family, the channel of the pending
/// read, its query bytes and the eight (channel, safe bytes) steps.
type EofCase = (
    &'static str,
    &'static str,
    &'static str,
    Vec<(&'static str, &'static str)>,
);

fn eof_cases() -> Vec<EofCase> {
    let mut lines = include_str!("../../../../fixtures/s4/transport/relay-eof.cases").lines();
    assert_eq!(lines.next(), Some("hbs-relay-eof 1"));
    let mut cases = Vec::new();
    while let Some(case) = lines.next() {
        let case: Vec<_> = case.split('|').collect();
        let [family, read_channel, query] = case[..] else {
            panic!("bad case {case:?}")
        };
        let steps: Vec<_> = lines
            .by_ref()
            .take(8)
            .map(|line| line.split_once('|').unwrap())
            .collect();
        assert_eq!(steps.len(), 8);
        cases.push((family, read_channel, query, steps));
    }
    cases
}

/// One supervised case per family of the hand file (package LOAD-9): the two families ran one
/// after another in one case of 30 s before, which the load of other builds and tests brought
/// near its limit. The file holds exactly these two families, so none is left unrun.
fn eof_finishes_all_eight_channels(test: &str, wanted: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let cases = eof_cases();
    assert_eq!(
        cases.iter().map(|case| case.0).collect::<Vec<_>>(),
        ["ascii_relay", "hex_relay"]
    );
    let Some((family, read_channel, query, steps)) =
        cases.into_iter().find(|case| case.0 == wanted)
    else {
        panic!("no hand case for {wanted}")
    };
    let layout = Layout::new(family);
    for pending in [false, true] {
        let mut process = layout.start();
        initialize(&mut process, &layout.hash);
        open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
        assert!(reply(&mut process, 2).contains(data("device_opened")));
        let plan = SafePlan {
            device: "d1".into(),
            revision: 1,
            plan: steps
                .iter()
                .map(|(channel, _)| SafePlanEntry {
                    endpoint: "ep1".into(),
                    channel: (*channel).into(),
                    target: "close".into(),
                    delay_ms: 0,
                    grace_ms: 0,
                    session_id: None,
                })
                .collect(),
        };
        send(
            &mut process,
            3,
            "device.safe_plan",
            plan.encode().unwrap().get(),
        );
        assert!(reply(&mut process, 3).contains(data("stored_ok")));
        if pending {
            invoke(&mut process, 4, "state", read_channel, "{}");
            tunnel_write(&mut process, query);
        }
        // finish closes stdin and joins the child and its two pipe readers. No RPC event
        // is consumed or tunnel reply supplied after EOF; all evidence is inspected below.
        let ended = process.finish();
        let diagnostics = String::from_utf8(ended.stderr).unwrap();
        assert_eq!(
            ended.exit_code,
            Some(0),
            "{family} pending={pending}: {diagnostics}"
        );
        let stdout = String::from_utf8(ended.stdout).unwrap();
        let packets: Vec<_> = stdout
            .lines()
            .filter(|line| line.contains(data("tunnel_notice")))
            .collect();
        // The testkit retains the complete stdout, including the barrier query, if any.
        assert_eq!(
            packets.len(),
            steps.len() + usize::from(pending),
            "{stdout}"
        );
        for (actual, (_, expected)) in packets[usize::from(pending)..].iter().zip(&steps) {
            assert!(
                actual.contains(&data("tunnel_bytes").replace("@EXPECTED@", expected)),
                "{actual}"
            );
        }
        let trace: Vec<_> = diagnostics
            .lines()
            .filter(|line| line.starts_with("hbs-adapter: eof-safe "))
            .collect();
        let mut expected: Vec<_> = (1..=8)
            .map(|n| format!("hbs-adapter: eof-safe d1 {n} close commanded"))
            .collect();
        expected.push("hbs-adapter: eof-safe end".into());
        assert_eq!(trace, expected, "{family} pending={pending}");
    }
    layout.remove();
}

#[test]
fn ascii_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit() {
    eof_finishes_all_eight_channels(
        "runtime::relay_eof::ascii_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit",
        "ascii_relay",
    );
}

#[test]
fn hex_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit() {
    eof_finishes_all_eight_channels(
        "runtime::relay_eof::hex_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit",
        "hex_relay",
    );
}

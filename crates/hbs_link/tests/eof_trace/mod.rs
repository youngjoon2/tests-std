use super::*;
fn item(channel: &str, verb: &str) -> device::SafePlanEntry {
    device::SafePlanEntry {
        endpoint: "relay".into(),
        channel: channel.into(),
        target: verb.into(),
        delay_ms: 0,
        grace_ms: 0,
        session_id: None,
    }
}
#[test]
fn only_ordered_complete_command_evidence_accepts_eof_with_exit_zero() {
    let plan = [item("8", "open"), item("7", "close")];
    const A: &str = "hbs-adapter: eof-safe d 1 open commanded\n";
    const B: &str = "hbs-adapter: eof-safe d 2 close commanded (unavailable): raw reply absent\n";
    const END: &str = "hbs-adapter: eof-safe end\n";
    assert!(
        eof_trace(
            [A, "other diagnostic\n", B, END].concat().as_bytes(),
            "d",
            &plan
        )
        .is_ok()
    );
    for wrong in [
        [B, A, END].concat(),
        [A, END].concat(),
        [A, B].concat(),
        [A, B, END, END].concat(),
        [A, &B.replace("close commanded", "close not commanded"), END].concat(),
        [A, B, END.trim_end()].concat(),
    ] {
        let detail = eof_trace(wrong.as_bytes(), "d", &plan).expect_err("bad trace was accepted");
        assert!(detail.english.contains(&wrong) && detail.korean.contains(&wrong));
    }
    assert!(
        eof_trace(
            b"hbs-adapter: eof-safe d empty plan\nhbs-adapter: eof-safe end\n",
            "d",
            &[]
        )
        .is_ok()
    );
    assert!(eof_trace(END.as_bytes(), "d", &[]).is_err());
}

use super::*;
use hbs_wire::device::Method;

fn opened(layout: &Layout) -> Started {
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(&mut process, layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut process, "4f0d");
    tunnel_input(&mut process, "0d");
    assert!(reply(&mut process, 2).contains(data("device_opened")));
    safe_plan(&mut process, "ep1", "bus_off");
    process
}

fn subscribe(process: &mut Started, id: u32, name: &str) {
    send(
        process,
        id,
        Method::DeviceSubscribe.as_str(),
        &data("subscribe_alarm").replace("alarm", name),
    );
    assert!(reply(process, id).contains(data("has_result")));
}

fn wire_lines(process: &mut Started, count: usize) -> Vec<String> {
    (0..count).map(|_| line(process)).collect()
}

#[test]
fn bel_is_a_framed_rejection_but_partial_or_unsolicited_bel_loses_association() {
    if hbs_testkit::supervise(
        "runtime::slcan::bel_is_a_framed_rejection_but_partial_or_unsolicited_bel_loses_association",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("slcan_can");
    let mut p = opened(&layout);
    invoke(&mut p, 4, "state", "ep1", "{}");
    tunnel_write(&mut p, "660d");
    tunnel_input(&mut p, "07");
    let lines = wire_lines(&mut p, 2);
    assert!(
        lines.iter().any(|l| l.contains(Method::Log.as_str())
            && l.contains("received_hex=07")
            && l.contains("SLCAN BEL")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(
            |l| l.contains(data("reply_id").replace("@ID@", "4").as_str())
                && l.contains("rejected")
        ),
        "{lines:?}"
    );
    invoke(&mut p, 5, "state", "ep1", "{}");
    tunnel_write(&mut p, "660d");
    tunnel_input(&mut p, "664f07");
    let response = reply(&mut p, 5);
    assert!(
        response.contains("outcome_unknown") && response.contains("664f07"),
        "{response}"
    );
    invoke(&mut p, 6, "state", "ep1", "{}");
    let response = reply(&mut p, 6);
    assert!(
        response.contains("response association was lost"),
        "{response}"
    );
    finish(p);

    let mut p = opened(&layout);
    subscribe(&mut p, 4, "frame");
    tunnel_input(&mut p, "07");
    let log = line(&mut p);
    assert!(
        log.contains(Method::Log.as_str())
            && log.contains("unsolicited SLCAN BEL")
            && log.contains("received_hex=07"),
        "{log}"
    );
    invoke(&mut p, 5, "state", "ep1", "{}");
    let response = reply(&mut p, 5);
    assert!(
        response.contains("response association was lost"),
        "{response}"
    );
    finish(p);
    layout.remove();
}

#[test]
fn interleaved_can_frames_do_not_answer_the_safe_write_or_the_independent_readback() {
    if hbs_testkit::supervise(
        "runtime::slcan::interleaved_can_frames_do_not_answer_the_safe_write_or_the_independent_readback",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("slcan_can");
    let mut p = opened(&layout);
    send(&mut p, 4, Method::DeviceSafe.as_str(), data("safe_request"));
    tunnel_write(&mut p, "430d");
    // RTR with DLC 8 carries no octets. It must be counted even without a subscription.
    tunnel_input(&mut p, "72313233380d0d");
    let lines = wire_lines(&mut p, 2);
    assert!(
        lines.iter().any(|l| l.contains(Method::Log.as_str())
            && l.contains("unclaimed CAN frame 1 received_hex=72313233380d")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains(data("safe_commanded"))),
        "{lines:?}"
    );
    subscribe(&mut p, 5, "frame");
    subscribe(&mut p, 6, "log");
    invoke(&mut p, 7, "state", "ep1", "{}");
    tunnel_write(&mut p, "660d");
    // Standard data, followed by the independent 'f' reply.
    tunnel_input(&mut p, "743132333145460d6643362d2d300d");
    let lines = wire_lines(&mut p, 3);
    let events: Vec<_> = lines
        .iter()
        .filter(|l| l.contains(Method::DeviceEvent.as_str()))
        .collect();
    assert_eq!(events.len(), 2, "{lines:?}");
    for id in ["s1", "s2"] {
        assert!(
            events
                .iter()
                .any(|l| l.contains(id) && l.contains(data("adapter_clock"))),
            "{lines:?}"
        );
    }
    let reply_id = data("reply_id").replace("@ID@", "7");
    assert!(
        lines
            .iter()
            .any(|l| l.contains(&reply_id) && l.contains(data("invoke_done")) && l.contains("off")),
        "{lines:?}"
    );
    finish(p);
    layout.remove();
}

/// The three opens of a safe-only open and of two refused normal opens, one supervised case each
/// (package LOAD-9): they ran one after another in one case of 30 s before, which the load of
/// other builds and tests brought near its limit.
fn initialized(test: &str) -> Option<(Layout, Started)> {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return None;
    }
    let layout = Layout::patient("slcan_can");
    let mut p = layout.start();
    assert!(initialize(&mut p, &layout.hash).contains(data("has_result")));
    Some((layout, p))
}

#[test]
fn a_safe_only_open_skips_bus_on() {
    let Some((layout, mut p)) = initialized("runtime::slcan::a_safe_only_open_skips_bus_on") else {
        return;
    };
    let body = data("open")
        .replace("@DRIVER@", &layout.driver)
        .replace("@ADDRESS@", "tunnel:EXAMPLE0001")
        .replace("@EXTRA@", "")
        .replace("normal", "safe_only");
    send(&mut p, 2, Method::DeviceOpen.as_str(), &body);
    assert!(reply(&mut p, 2).contains(data("device_opened")));
    finish(p);
    layout.remove();
}

#[test]
fn a_bel_refusing_the_normal_open_preserves_the_controller_byte() {
    let Some((layout, mut p)) =
        initialized("runtime::slcan::a_bel_refusing_the_normal_open_preserves_the_controller_byte")
    else {
        return;
    };
    open(&mut p, &layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut p, "4f0d");
    tunnel_input(&mut p, "07");
    let frames = wire_lines(&mut p, 2);
    assert!(
        frames.iter().any(|l| l.contains(data("has_error"))
            && l.contains("normal open was rejected")
            && l.contains("received_hex=07")),
        "{frames:?}"
    );
    send(&mut p, 100, Method::Shutdown.as_str(), "{}");
    assert!(reply(&mut p, 100).contains(data("empty_result")));
    assert_eq!(p.finish().exit_code, Some(0));
    layout.remove();
}

#[test]
fn an_unconfirmed_bus_state_after_the_normal_open_keeps_the_controller_bytes() {
    let Some((layout, mut p)) = initialized(
        "runtime::slcan::an_unconfirmed_bus_state_after_the_normal_open_keeps_the_controller_bytes",
    ) else {
        return;
    };
    open(&mut p, &layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut p, "4f0d");
    tunnel_input(&mut p, "3f0d");
    let response = reply(&mut p, 2);
    assert!(
        response.contains("outcome_unknown")
            && response.contains("bus state unconfirmed")
            && response.contains("3f0d"),
        "{response}"
    );
    send(&mut p, 100, Method::Shutdown.as_str(), "{}");
    assert!(reply(&mut p, 100).contains(data("empty_result")));
    assert_eq!(p.finish().exit_code, Some(0));
    layout.remove();
}

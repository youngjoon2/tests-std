use super::*;
fn report(session: u64, revision: Option<u64>, closed: bool) -> Arc<BenchObservation> {
    Arc::new(BenchObservation {
        idle_time: None,
        session,
        revision,
        closed,
        state: Known::Known(BenchPhase::SafeUnconfirmed),
        fingerprint: None,
        devices: Vec::new(),
        channels: Vec::new(),
        permit: None,
        evidence: Vec::new(),
        detail: None,
    })
}
#[test]
fn an_unsolicited_loss_cannot_be_replaced_by_a_late_reply_or_another_session() {
    let mut data = BenchSnapshot {
        connection: Some(7),
        ..Default::default()
    };
    assert!(data.observed(report(7, Some(2), false)));
    assert!(!data.publish(report(7, Some(1), true)));
    assert!(!data.publish(report(7, None, true)));
    assert!(!data.observed(report(6, Some(9), true)));
    assert_eq!(data.connection, Some(7));
    assert_eq!(data.observation.as_ref().unwrap().revision, Some(2));
    assert!(data.observed(report(7, Some(3), true)));
    assert_eq!(data.connection, None);
    assert!(data.observation.as_ref().unwrap().closed);
}
#[test]
fn close_notice_before_its_reply_is_terminal_and_a_preconnect_notice_waits_for_the_right_session() {
    let mut data = BenchSnapshot {
        pending: Some(BenchOperation::Connect),
        ..Default::default()
    };
    assert!(!data.observed(report(9, Some(4), false)));
    data.answered(BenchOperation::Connect, None, report(9, Some(1), false));
    assert_eq!(data.connection, Some(9));
    assert_eq!(data.observation.as_ref().unwrap().revision, Some(4));
    assert!(data.observed(report(9, Some(7), true)));
    data.answered(BenchOperation::Close, Some(9), report(9, Some(6), false));
    assert!(data.error.is_none() && !data.stale && data.connection.is_none());
    assert_eq!(data.observation.as_ref().unwrap().revision, Some(7));
    data.answered(BenchOperation::Arm, Some(9), report(10, Some(8), false));
    assert!(matches!(
        data.error.as_deref(),
        Some(BenchFault::SessionMismatch {
            expected: Some(9),
            ..
        })
    ));
    assert!(data.observation.as_ref().unwrap().closed);
}

#[test]
fn an_unrelated_revision_cannot_restart_an_idle_clock_and_closing_removes_it() {
    let mut data = BenchSnapshot::default();
    let mut r = (*report(7, Some(1), false)).clone();
    r.state = Known::Known(BenchPhase::Armed);
    r.idle_time = Some(BenchIdleTime {
        observed_ns: 1_000,
        deadline_ns: 20_000,
    });
    assert!(data.publish(Arc::new(r.clone())));
    let original = data.idle_received.unwrap();
    let earlier = original
        .checked_sub(std::time::Duration::from_secs(1))
        .unwrap();
    data.idle_received = Some(earlier);
    r.revision = Some(2);
    r.detail = Some("예시 관찰".into());
    assert!(data.publish(Arc::new(r.clone())));
    assert_eq!(data.idle_received, Some(earlier));
    r.revision = Some(3);
    r.idle_time = None;
    r.closed = true;
    assert!(data.publish(Arc::new(r)));
    assert!(data.idle_received.is_none());
}

#[test]
fn switching_wiring_requires_current_confirmation_of_each_wired_channel() {
    let mut state = BenchSnapshot {
        connection: Some(7),
        ..Default::default()
    };
    let mut r = (*report(7, Some(1), false)).clone();
    r.state = Known::Known(BenchPhase::SafeConfirmed);
    let mut channel = BenchChannel {
        device: "device".into(),
        endpoint: "one".into(),
        channel: "1".into(),
        role: None,
        outcome: None,
        detail: None,
    };
    r.channels.push(channel.clone());
    let permits_switch = |state: &mut BenchSnapshot, r: &BenchObservation| {
        state.observation = Some(Arc::new(r.clone()));
        state.outgoing_wiring_confirmed()
    };
    assert!(!permits_switch(&mut state, &r));
    channel.role = Some("supply".into());
    channel.endpoint = "two".into();
    r.channels.push(channel);
    assert!(!permits_switch(&mut state, &r));
    r.channels[1].outcome = Some(Known::Known(ChannelOutcome::Confirmed));
    assert!(permits_switch(&mut state, &r));
    r.channels[0].role = Some("relay".into());
    assert!(!permits_switch(&mut state, &r));
    r.channels[0].outcome = Some(Known::Known(ChannelOutcome::Confirmed));
    state.stale = true;
    assert!(!permits_switch(&mut state, &r));
    state.stale = false;
    r.session += 1;
    assert!(!permits_switch(&mut state, &r));
}

#[test]
fn window_close_requires_a_fresh_closed_observation_for_every_channel_including_unwired_ones() {
    let mut bench = BenchSnapshot::default();
    let mut sample = (*report(7, Some(3), true)).clone();
    sample.state = Known::Known(BenchPhase::SafeConfirmed);
    let mut ch = BenchChannel {
        device: "relay".into(),
        endpoint: "out".into(),
        channel: "A".into(),
        role: Some("switch".into()),
        outcome: Some(Known::Known(ChannelOutcome::Confirmed)),
        detail: None,
    };
    bench.observation = Some(Arc::new(sample.clone()));
    assert_eq!(bench.window_close_session(), Some(7));
    sample.channels.push(ch.clone());
    ch.role = None;
    ch.channel = "B".into();
    sample.channels.push(ch);
    for outcome in [
        None,
        Some(Known::Known(ChannelOutcome::Commanded)),
        Some(Known::Known(ChannelOutcome::Failed)),
        Some(Known::Known(ChannelOutcome::Unknown)),
        Some(Known::Unrecognized("example".into())),
    ] {
        sample.channels[1].outcome = outcome;
        bench.observation = Some(Arc::new(sample.clone()));
        assert_eq!(bench.window_close_session(), Some(7));
        assert!(!bench.close_confirmed(7));
    }
    sample.channels[1].outcome = Some(Known::Known(ChannelOutcome::Confirmed));
    bench.observation = Some(Arc::new(sample.clone()));
    assert!(bench.close_confirmed(7));
    assert!(!bench.close_confirmed(8));
    assert_eq!(bench.window_close_session(), None);
    bench.stale = true;
    assert!(!bench.close_confirmed(7));
    bench.stale = false;
    sample.closed = false;
    bench.observation = Some(Arc::new(sample));
    assert!(!bench.close_confirmed(7));
}

#[test]
fn monitor_history_distinguishes_transport_gaps_reported_loss_and_its_own_eviction() {
    use hbs_engine_client::{ClientEvent, MonitorUpdate};
    use hbs_engine_client::{ClockName, Nanos};
    let mut state = BenchSnapshot::default();
    state.answered(BenchOperation::Connect, None, report(5, Some(1), false));
    let push = |s: &mut BenchSnapshot, session, sequence, lost| {
        s.observe_monitor(&ClientEvent::Monitor(Arc::new(MonitorUpdate {
            session: hbs_engine_client::MonitorSession::Bench(session),
            sequence,
            lost,
            at: Nanos(sequence),
            clock: Known::Known(ClockName::Engine),
            readings: vec![],
            device: None,
            issues: vec![],
            console: (0..sequence % 3)
                .map(|n| format!("example {sequence}.{n}"))
                .collect(),
        })))
    };
    assert!(!push(&mut state, 4, 40, 90));
    assert!(push(&mut state, 5, 2, 7));
    let old = state.monitor.clone();
    assert!(!push(&mut state, 5, 2, 400));
    for n in 4..=131 {
        assert!(push(&mut state, 5, n, 0));
    }
    assert_eq!(
        (
            state.monitor.missing_batches,
            state.monitor.reported_loss,
            state.monitor.evicted
        ),
        (2, 7, 1)
    );
    assert_eq!(state.monitor.batches.len(), 128);
    assert_eq!(state.monitor.batches.front().unwrap().sequence, 4);
    // UXR-C4: the two lines of the batch evicted (number 2), not the batches missing or the loss
    // reported; the lines kept in the batches' and the lines' order with their batch's facts.
    assert_eq!(state.monitor.console_evicted, 2);
    let kept: Vec<_> = state.monitor.console_lines().collect();
    assert_eq!(
        kept[..3]
            .iter()
            .map(|l| (l.sequence, l.at, l.text))
            .collect::<Vec<_>>(),
        [
            (4, Nanos(4), "example 4.0"),
            (5, Nanos(5), "example 5.0"),
            (5, Nanos(5), "example 5.1"),
        ]
    );
    assert_eq!(
        (
            kept[0].clock,
            kept[0].device,
            kept.len(),
            kept[kept.len() - 1].text
        ),
        (&Known::Known(ClockName::Engine), None, 129, "example 131.1")
    );
    assert_eq!(old.batches.len(), 1);
    assert_eq!(old.batches[0].console, ["example 2.0", "example 2.1"]);
    assert_eq!(old.console_evicted, 0);
    state.answered(BenchOperation::Connect, None, report(6, Some(1), false));
    assert!(!push(&mut state, 5, 140, 2));
    assert_eq!(
        state.monitor.session,
        Some(hbs_engine_client::MonitorSession::Bench(6))
    );
    assert!(state.monitor.batches.is_empty());
}

#[test]
fn changing_connections_in_one_engine_preserves_every_unconfirmed_close_without_extending_authority()
 {
    let mut b = BenchSnapshot::default();
    b.start_generation(12);
    for session in [7, 8, 9] {
        b.answered(
            BenchOperation::Connect,
            None,
            report(session, Some(1), false),
        );
        let mut end = (*report(session, Some(2), true)).clone();
        let outcome = if session == 9 {
            ChannelOutcome::Confirmed
        } else {
            ChannelOutcome::Failed
        };
        end.state = Known::Known(if session == 9 {
            BenchPhase::SafeConfirmed
        } else {
            BenchPhase::SafeUnconfirmed
        });
        end.channels.push(BenchChannel {
            device: format!("device{session}"),
            endpoint: "relay".into(),
            channel: "one".into(),
            role: None,
            outcome: Some(Known::Known(outcome)),
            detail: Some(format!("last evidence {session}")),
        });
        b.answered(BenchOperation::Close, Some(session), Arc::new(end));
    }
    assert!(b.current_close_confirmed(9));
    assert!(!b.close_confirmed(9));
    assert_eq!(b.window_close_target(), Some((12, 9)));
    assert!(b.connection.is_none() && !b.can_request_safety());
    let english = b.close_review(|en, _| en, 9, "Last bench observation");
    assert!(
        english.contains("Engine 12 · Bench 7 · Safety unconfirmed · Stale"),
        "{english}"
    );
    assert!(english.contains("device9.relay.one · Confirmed"));
    let evidence = b.close_review(|_, ko| ko, 9, "마지막 벤치 관찰");
    for session in [7, 8] {
        assert!(evidence.contains(&format!("device{session}.relay.one · 실패")));
        assert!(evidence.contains(&format!("last evidence {session}")));
    }
    assert!(evidence.contains("device9.relay.one · 확인됨"));
    b.start_generation(13);
    assert_eq!(b.window_close_target(), Some((12, 8)));
    assert!(b.observation.is_none() && b.files.is_none() && b.pending.is_none());
}

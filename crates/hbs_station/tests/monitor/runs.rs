//! FX-SIMMON (FR judgment 97): the monitor of a simulation run beside the bench connection's,
//! and which of the two the monitor shows. The station's own state, without an engine: the
//! events are the client's, as the engine session's event loop gives them.
use super::*;
use crate::{EngineUnavailable, SessionState};
use hbs_engine_client::{ClockName, Nanos};

fn station() -> StationSnapshot {
    StationSnapshot {
        engine: Err(EngineUnavailable::NoPlace),
        session: SessionState::Ready,
        bench: BenchSnapshot::default(),
        generation: 1,
        run_monitor: None,
        monitor_shown: MonitorShown::Bench,
    }
}

fn batch(session: MonitorSession, sequence: u64, line: &str) -> ClientEvent {
    ClientEvent::Monitor(Arc::new(MonitorUpdate {
        session,
        sequence,
        at: Nanos(sequence),
        clock: Known::Known(ClockName::Virtual),
        readings: vec![],
        device: None,
        console: vec![line.into()],
        issues: vec![],
        lost: 0,
    }))
}

fn run(id: &str) -> MonitorSession {
    MonitorSession::Run(id.into())
}

fn lines(monitor: &MonitorSnapshot) -> Vec<String> {
    monitor
        .batches
        .iter()
        .flat_map(|b| b.console.iter().cloned())
        .collect()
}

/// A run's first batch opens its monitor and the monitor shows it; its later batches join it;
/// a batch it already has or an older one changes nothing. The slips: a run batch dropped
/// because no bench connection is current (the bench rule applied to a run), a run's values
/// shown under the bench connection, a repeated batch taken twice.
#[test]
fn a_runs_first_batch_opens_its_monitor_and_the_monitor_shows_it() {
    let mut s = station();
    assert!(matches!(s.monitor(), ShownMonitor::Bench(_)));
    assert!(s.observe_monitor(1, &batch(run("00000001"), 1, "first")));
    assert!(s.observe_monitor(1, &batch(run("00000001"), 2, "second")));
    assert!(!s.observe_monitor(1, &batch(run("00000001"), 2, "again")));
    let ShownMonitor::Run(shown) = s.monitor() else {
        panic!("the run's values are not shown");
    };
    assert_eq!((shown.generation, &*shown.run), (1, "00000001"));
    assert_eq!(shown.monitor.session, Some(run("00000001")));
    assert_eq!(lines(&shown.monitor), ["first", "second"]);
    assert!(s.bench.monitor.batches.is_empty());
}

/// The run's values stay after its engine session ended and a new one started, until another
/// session's first batch: a bench connection's first batch shows the connection, and a late
/// batch of the run then does not take the monitor back. Another run's first batch replaces the
/// run's monitor, whose batches never join the new one's. The slips: the run's values cleared
/// with a new engine generation (before the next values came), two runs' batches in one strip,
/// a monitor that flips back to an older session on its late batch.
#[test]
fn the_values_stay_until_another_sessions_first_batch_and_sessions_never_join() {
    let mut s = station();
    assert!(s.observe_monitor(1, &batch(run("00000001"), 1, "run one")));
    s.generation = 2;
    s.bench.start_generation(2);
    assert!(matches!(s.monitor(), ShownMonitor::Run(r) if lines(&r.monitor) == ["run one"]));
    // A bench connection of the new engine: its first batch shows it.
    s.bench.connection = Some(4);
    s.bench.monitor = Arc::new(MonitorSnapshot::for_session(MonitorSession::Bench(4)));
    assert!(matches!(s.monitor(), ShownMonitor::Run(_)));
    assert!(s.observe_monitor(2, &batch(MonitorSession::Bench(4), 1, "bench")));
    let ShownMonitor::Bench(bench) = s.monitor() else {
        panic!("the bench connection's first values do not show it");
    };
    assert_eq!(lines(bench), ["bench"]);
    // A batch of the run of before, as its engine session's loop would still deliver one.
    assert!(s.observe_monitor(1, &batch(run("00000001"), 2, "late")));
    assert!(matches!(s.monitor(), ShownMonitor::Bench(_)));
    // A new run: its first batch replaces the run monitor and shows it.
    assert!(s.observe_monitor(2, &batch(run("00000002"), 1, "run two")));
    let ShownMonitor::Run(shown) = s.monitor() else {
        panic!("the new run is not shown");
    };
    assert_eq!((shown.generation, &*shown.run), (2, "00000002"));
    assert_eq!(lines(&shown.monitor), ["run two"]);
    // The same id in another engine session is another run.
    assert!(s.observe_monitor(3, &batch(run("00000002"), 1, "run two again")));
    let ShownMonitor::Run(shown) = s.monitor() else {
        panic!("the run of the third engine session is not shown");
    };
    assert_eq!(shown.generation, 3);
    assert_eq!(lines(&shown.monitor), ["run two again"]);
}

fn reading(role: &str, field: &str, text: &str) -> MonitorReading {
    MonitorReading {
        role: role.into(),
        reading: "line".into(),
        field: field.into(),
        value: Some(hbs_engine_client::EvidenceValue::Text(text.into())),
        origin: Known::Known(hbs_schema::Origin::Measured),
        source: Known::Known(hbs_schema::Source::Simulated),
        clock: Known::Known(ClockName::Virtual),
        interval: None,
    }
}

/// FX-LIVE: the monitor of one run, whichever the monitor shows, and the last value of each
/// field its batches hold. A run of another engine session or id, and a bench connection of
/// another generation, have none. The slips: the shown monitor given for another run's, a run
/// found by its id alone, an older value kept over a newer one, a field lost to another's.
#[test]
fn a_runs_monitor_and_its_last_values_are_found_by_their_session() {
    let mut s = station();
    let mut first = batch(run("00000001"), 1, "first");
    let mut second = batch(run("00000001"), 2, "second");
    if let (ClientEvent::Monitor(a), ClientEvent::Monitor(b)) = (&mut first, &mut second) {
        Arc::make_mut(a).readings =
            vec![reading("uart", "text", "BOOT"), reading("bus", "id", "1")];
        Arc::make_mut(b).readings = vec![reading("uart", "text", "READY")];
    }
    assert!(s.observe_monitor(1, &first));
    assert!(s.observe_monitor(1, &second));
    let of = |generation, run| MonitorOf::Run { generation, run };
    let monitor = s.monitor_of(&of(1, "00000001")).unwrap();
    let last: Vec<_> = monitor
        .last_readings()
        .into_iter()
        .map(|r| (r.role.as_str(), r.value.clone()))
        .collect();
    assert_eq!(
        last,
        [
            (
                "bus",
                Some(hbs_engine_client::EvidenceValue::Text("1".into()))
            ),
            (
                "uart",
                Some(hbs_engine_client::EvidenceValue::Text("READY".into()))
            ),
        ]
    );
    assert!(s.monitor_of(&of(2, "00000001")).is_none());
    assert!(s.monitor_of(&of(1, "00000002")).is_none());
    s.bench.connection = Some(5);
    s.bench.monitor = Arc::new(MonitorSnapshot::for_session(MonitorSession::Bench(5)));
    assert!(s.monitor_of(&MonitorOf::Bench(5)).is_some());
    assert!(s.monitor_of(&MonitorOf::Bench(4)).is_none());
}

/// A bench batch keeps the bench rule: only the current connection's is taken, into the bench
/// monitor, and it never opens a run monitor. The slip: a bench batch of an old connection
/// shown because the run monitor's rule took it.
#[test]
fn a_bench_batch_keeps_the_bench_rule() {
    let mut s = station();
    s.bench.connection = Some(5);
    s.bench.monitor = Arc::new(MonitorSnapshot::for_session(MonitorSession::Bench(5)));
    assert!(!s.observe_monitor(1, &batch(MonitorSession::Bench(4), 1, "old")));
    assert!(s.run_monitor.is_none());
    assert!(s.observe_monitor(1, &batch(MonitorSession::Bench(5), 1, "current")));
    assert!(matches!(s.monitor(), ShownMonitor::Bench(m) if lines(m) == ["current"]));
}

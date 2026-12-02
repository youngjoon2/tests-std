//! Publish a hand-authored session to the view tests without launching a process.
use super::*;

pub fn publish(station: &mut Station, snapshot: StationSnapshot, cx: &mut Context<Station>) {
    station.snapshot = Arc::new(snapshot);
    cx.emit(StationEvent::Changed(station.snapshot()));
}

pub use hbs_engine_client::{DiscoveryResult, mask_transcript_line};
mod bench;
pub use bench::{BenchAnswer, BenchBarrier, BenchCall};

/// Attaches the hand-driven peer to the model without opening any OS resource.
pub fn attach_bench(
    station: &mut Station,
    generation: u64,
    peer: BenchBarrier,
    cx: &mut Context<Station>,
) {
    station.bench_port = Some(Rc::new(RefCell::new(peer)));
    let snap = Arc::make_mut(&mut station.snapshot);
    snap.generation = generation;
    snap.session = SessionState::Ready;
    snap.bench.start_generation(generation);
    cx.emit(StationEvent::Changed(station.snapshot()));
}

/// Model a stalled Studio foreground while leaving its two control pipes
/// open. The real engine's own heartbeat deadline drives the next event.
pub fn withhold_foreground_heartbeat(station: &mut crate::Station) {
    station.heartbeat.take();
}

/// Package LOAD-3: the foreground heartbeat of the session `Ready` now, timed by `interval`
/// instead of the foreground executor's timer. The send is the product's, on the foreground:
/// one heartbeat each time `interval` resolves while that generation is `Ready`, and the first
/// failed send ends it. Under gpui's test executor the timer's clock moves only while the test
/// thread parks (or by `advance_clock`), and a real engine's lease is 3 s of real time; a test
/// with a real engine gives a real-time interval here. Returns whether a session was `Ready`
/// (without one nothing changes).
pub fn time_heartbeat<F: Future<Output = ()> + 'static>(
    station: &mut Station,
    interval: impl Fn() -> F + 'static,
    cx: &mut Context<Station>,
) -> bool {
    let Some((generation, control)) = station.ready_control() else {
        return false;
    };
    station.heartbeat_every(
        generation,
        move || control.borrow().heartbeat(),
        interval,
        cx,
    );
    true
}

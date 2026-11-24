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

//! Publish a hand-authored session to the view tests without launching a process.
use super::*;

pub fn publish(station: &mut Station, snapshot: StationSnapshot, cx: &mut Context<Station>) {
    station.snapshot = Arc::new(snapshot);
    cx.emit(StationEvent::Changed(station.snapshot()));
}

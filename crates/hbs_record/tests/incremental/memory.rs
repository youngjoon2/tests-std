//! Allocator observations for the source's previous event, including accidental deep clones.
//! Delegates unchanged pointers/layouts to System. No IO, clock, spawned thread or dependency.

use hbs_record::*;
use hbs_schema::{ClockName, Detail, Nanos, Source};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

std::thread_local! {
    static LIVE: Cell<usize> = const { Cell::new(0) };
}
struct Observed;
#[global_allocator]
static ALLOCATOR: Observed = Observed;

// Safety: no allocation is substituted; System owns every pointer and layout passed through.
unsafe impl GlobalAlloc for Observed {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // Safety: the caller supplied the valid GlobalAlloc layout.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            // During TLS destruction there is no source observation to update.
            let _ = LIVE.try_with(|live| live.set(live.get().wrapping_add(layout.size())));
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        let _ = LIVE.try_with(|live| live.set(live.get().wrapping_sub(layout.size())));
        // Safety: pointer/layout are forwarded exactly once to their allocating System.
        unsafe { System.dealloc(pointer, layout) };
    }
}

/// Catches retaining the previous Event, including a clone of its large irrelevant payload.
#[test]
fn the_source_observes_previous_event_storage_released_before_the_next_line() {
    let header = fixtures::events_pass().remove(0);
    let mut fold = RecordFold::new(&header).unwrap();
    let baseline = LIVE.with(Cell::get);
    for n in 1..128 {
        // The source checks before producing another event, rather than only at final drop.
        assert_eq!(LIVE.with(Cell::get), baseline);
        let event = Event {
            n,
            source: Source::Simulated,
            body: EventBody::Connection(ConnectionEvent {
                connection: "example".into(),
                action: ConnectionAction::Lost,
                at: Nanos(n),
                clock: ClockName::Engine,
                detail: Some(Detail {
                    kind: "kept".into(),
                    text: Some("x".repeat(65536)),
                }),
            }),
            redacted: None,
        };
        fold.push(&event).unwrap();
        drop(event);
        assert_eq!(LIVE.with(Cell::get), baseline);
    }
    let result = fold.finish().unwrap();
    assert!(!result.complete);
}

//! BB-X-4 (judgment 「BB-X」; `hbs_station.md` "기록부의 읽기"): every read of this PC's
//! energization ledger is numbered when it begins (`begin_ledger_read`), and the station's last
//! read is, of the reads given, the one that began last, whichever order they end in and
//! whether one failed. A read that ends late never takes away the channels a later read found,
//! nor "안전 상태로" without a connection.
use super::*;
use hbs_station::{LedgerChannel, LedgerReading, StationEvent};
use std::{cell::Cell, rc::Rc, sync::Arc};

fn found() -> LedgerReading {
    let channel = |channel: &str, role: &str| LedgerChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
    };
    LedgerReading::Read(Arc::from([channel("1", "main"), channel("2", "aux")]))
}

fn empty() -> LedgerReading {
    LedgerReading::Read(Arc::from([]))
}

fn failed() -> LedgerReading {
    LedgerReading::Failed(Arc::new(hbs_schema::human_text!("EXAMPLE", "예시")))
}

/// What the station shows of its last read: the reading, whether the status bar draws [안전
/// 상태로] without a connection, and whether a press of it goes without one.
fn shown(
    station: &gpui::Entity<Station>,
    cx: &mut TestAppContext,
) -> (Option<LedgerReading>, bool, bool) {
    station.read_with(cx, |s, _| {
        let b = s.snapshot().bench.clone();
        (b.ledger.clone(), b.safety_offered(), b.recovery_available())
    })
}

/// The number of `Changed` events the station sends from now on.
fn changes(
    station: &gpui::Entity<Station>,
    cx: &mut TestAppContext,
) -> (Rc<Cell<usize>>, gpui::Subscription) {
    let count = Rc::new(Cell::new(0));
    let seen = count.clone();
    let subscription = cx.update(|cx| {
        cx.subscribe(station, move |_, event: &StationEvent, _| {
            if matches!(event, StationEvent::Changed(_)) {
                seen.set(seen.get() + 1);
            }
        })
    });
    (count, subscription)
}

/// Catches a station that takes whichever read ends last (BB-X-4: an earlier read of an empty
/// ledger that ends after a later read found channels took them away, and "안전 상태로" without
/// a connection with them), one that orders reads by their end instead of their begin, and one
/// where a failed read ends the order. Two reads begin, the earlier and the later; for each pair
/// of what they found (an empty ledger, a failed read, channels) and for both orders in which
/// they end, the station's last read is the later read's, and the earlier one that ends after
/// it is refused (`false`) and sends no event.
#[gpui::test]
fn the_read_that_began_last_stays_whichever_order_the_reads_end_in(cx: &mut TestAppContext) {
    let pairs = [
        (empty(), found()),
        (failed(), found()),
        (found(), empty()),
        (found(), failed()),
        (empty(), failed()),
        (failed(), empty()),
    ];
    for (earlier_found, later_found) in pairs {
        for later_ends_first in [true, false] {
            let station = cx.new(|cx| Station::new(None, cx));
            let earlier = station.update(cx, |s, cx| s.begin_ledger_read(cx)).unwrap();
            let later = station.update(cx, |s, cx| s.begin_ledger_read(cx)).unwrap();
            assert!(earlier < later);
            let (events, _subscription) = changes(&station, cx);
            if later_ends_first {
                assert!(station.update(cx, |s, cx| {
                    s.note_ledger_read(later, later_found.clone(), cx)
                }));
                cx.run_until_parked();
                let sent = events.get();
                assert!(!station.update(cx, |s, cx| {
                    s.note_ledger_read(earlier, earlier_found.clone(), cx)
                }));
                cx.run_until_parked();
                assert_eq!(events.get(), sent, "a refused read sent an event");
            } else {
                assert!(station.update(cx, |s, cx| {
                    s.note_ledger_read(earlier, earlier_found.clone(), cx)
                }));
                assert!(station.update(cx, |s, cx| {
                    s.note_ledger_read(later, later_found.clone(), cx)
                }));
            }
            let expected = match &later_found {
                LedgerReading::Read(channels) if channels.is_empty() => (false, false),
                LedgerReading::Read(_) => (true, true),
                LedgerReading::Failed(_) => (true, false),
            };
            let (ledger, offered, available) = shown(&station, cx);
            assert_eq!(
                (ledger.as_ref(), offered, available),
                (Some(&later_found), expected.0, expected.1),
                "earlier {earlier_found:?}, later {later_found:?}, later ends first {later_ends_first}"
            );
        }
    }
}

/// Catches a read that ended at once (`note_ledger`, the store location that is itself an
/// error) which a read that began before it can still replace when that one ends: it began after
/// every read begun so far. A read that begins after it is taken as usual.
#[gpui::test]
fn a_read_that_ends_at_once_is_later_than_every_read_begun_before_it(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let before = station.update(cx, |s, cx| s.begin_ledger_read(cx)).unwrap();
    station.update(cx, |s, cx| s.note_ledger(found(), cx));
    assert!(!station.update(cx, |s, cx| s.note_ledger_read(before, empty(), cx)));
    assert_eq!(shown(&station, cx), (Some(found()), true, true));
    let after = station.update(cx, |s, cx| s.begin_ledger_read(cx)).unwrap();
    assert!(before < after);
    assert!(station.update(cx, |s, cx| s.note_ledger_read(after, empty(), cx)));
    assert_eq!(shown(&station, cx), (Some(empty()), false, false));
}

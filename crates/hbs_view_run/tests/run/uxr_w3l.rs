//! UXR-C4 (ACC-7.46, `ux.md` 7.2 「콘솔」): the Output tab shows every console line the run's
//! monitor keeps and says how many it no longer keeps.
use super::*;
use gpui::{Bounds, Entity, Pixels, ScrollDelta, ScrollEvent, TouchPhase, point, px};
use hbs_schema::{ClockName, Nanos};
use hbs_station::{
    EngineUnavailable, Known, StationSnapshot,
    monitor::{MonitorSession, MonitorShown, MonitorSnapshot, MonitorUpdate, RunMonitor},
};
use hbs_ui::UiLanguage::{English, Korean};

/// The monitor of the run `example` of engine session 1, holding the batches `batches`, each of
/// twenty lines `line <batch>.<n>`, after `evicted` lines it no longer keeps.
fn station(batches: std::ops::RangeInclusive<u64>, evicted: u64) -> StationSnapshot {
    station_of(batches, 20, evicted)
}

/// [`station`] with `lines` lines in each batch.
fn station_of(batches: std::ops::RangeInclusive<u64>, lines: u64, evicted: u64) -> StationSnapshot {
    let session = MonitorSession::Run("example".into());
    let monitor = MonitorSnapshot {
        session: Some(session.clone()),
        batches: batches
            .map(|sequence| {
                Arc::new(MonitorUpdate {
                    session: session.clone(),
                    sequence,
                    at: Nanos(sequence * 100),
                    clock: Known::Known(ClockName::Virtual),
                    readings: vec![],
                    device: None,
                    console: (0..lines).map(|n| format!("line {sequence}.{n}")).collect(),
                    issues: vec![],
                    lost: 0,
                })
            })
            .collect(),
        console_evicted: evicted,
        opened: 1,
        ..MonitorSnapshot::default()
    };
    StationSnapshot {
        engine: Err(EngineUnavailable::NoPlace),
        session: SessionState::Ready,
        bench: hbs_station::BenchSnapshot::default(),
        generation: 1,
        run_monitor: Some(Arc::new(RunMonitor {
            generation: 1,
            run: "example".into(),
            monitor: Arc::new(monitor),
        })),
        monitor_shown: MonitorShown::Run,
    }
}

/// The run's monitor of `state`, to change.
fn monitor_of(state: &mut StationSnapshot) -> &mut MonitorSnapshot {
    let run = Arc::make_mut(state.run_monitor.as_mut().unwrap());
    Arc::make_mut(&mut run.monitor)
}

struct Shown {
    v: VisualTestContext,
    panel: Entity<hbs_view_run::RunPanel>,
    services: hbs_view_run::RunServices,
    look: Entity<hbs_ui::UiAppearance>,
}
impl Shown {
    /// The Output tab of the run, in Korean.
    fn open(cx: &mut TestAppContext, state: StationSnapshot) -> Self {
        let mut look = None;
        let (v, panel, services) = crate::support::open(cx, |_, s, a, w, c| {
            look = Some(a.clone());
            create_run_panel(s, a, 0, w, c)
        });
        let mut shown = Self {
            v,
            panel,
            services,
            look: look.unwrap(),
        };
        let (panel, runs) = (shown.panel.clone(), shown.services.runs().clone());
        shown.v.update(|_, cx| {
            panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx));
            runs.update(cx, |r, cx| {
                fixtures::publish(r, fixtures::paused_debug(false), cx)
            });
        });
        shown.give(state);
        shown
    }
    fn give(&mut self, state: StationSnapshot) {
        let station = self.services.station().clone();
        self.v.update(|_, cx| {
            station.update(cx, |st, cx| hbs_station::fixtures::publish(st, state, cx))
        });
        draw(&mut self.v);
    }
    fn at(&mut self, text: &str) -> Option<Bounds<Pixels>> {
        self.v
            .debug_bounds(Box::leak(hbs_ui::text_selector(text).into_boxed_str()))
    }
    /// The lines drawn, of the batches `batches`.
    fn drawn(&mut self, batches: std::ops::RangeInclusive<u64>) -> Vec<(u64, u64)> {
        batches
            .flat_map(|b| (0..20).map(move |n| (b, n)))
            .filter(|(b, n)| self.at(&format!("line {b}.{n}")).is_some())
            .collect()
    }
    /// Scrolls the tab by `rows` of its rows, up when negative.
    fn scroll(&mut self, rows: f32) {
        let tab = self.v.debug_bounds("run-output").expect("the Output tab");
        self.v.simulate_event(ScrollEvent {
            position: tab.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-24. * rows))),
            modifiers: Default::default(),
            touch_phase: TouchPhase::Moved,
            source: Default::default(),
        });
        draw(&mut self.v);
    }
}

/// Sixty kept lines: each is drawn when it is scrolled to, and only those in view are drawn. The
/// tab opens at the end and the kit's bar shows there is more. The slips: the last eight lines
/// (the bound before), every row built, a tab that opens at the first line.
#[gpui::test]
fn every_kept_line_is_in_the_list_and_only_those_in_view_are_drawn(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station(1..=3, 0));
    let tab = s.v.debug_bounds("run-output").unwrap();
    let room = (tab.size.height / px(24.)).ceil() as usize + 1;
    let end = s.drawn(1..=3);
    assert!(end.contains(&(3, 19)), "{end:?}");
    assert!((9..=room).contains(&end.len()), "{room}: {end:?}");
    let panel = s.panel.clone();
    assert!(
        s.v.update(|_, cx| panel.read(cx).output_scrollbar(cx))
            .is_some()
    );
    let mut seen = std::collections::BTreeSet::from_iter(end);
    for _ in 0..80 {
        s.scroll(-1.);
        let now = s.drawn(1..=3);
        assert!(now.len() <= room, "{now:?}");
        seen.extend(now);
    }
    assert_eq!(seen.len(), 60, "{seen:?}");
    assert!(
        s.at("line 1.0")
            .is_some_and(|b| b.top() < tab.top() + px(24.))
    );
    assert!(s.at("보관 범위 밖 · 앞의 출력 0줄").is_none());
}

/// New lines follow at the end; a person reading further up keeps the same line where it is,
/// also when the bound evicts the first batch above it and the first row begins to say so. The
/// slips: the list jumping to the end while a person reads, staying behind at the end, and the
/// rows sliding up by the lines that left.
#[gpui::test]
fn new_lines_follow_at_the_end_and_leave_a_reader_in_place(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station(1..=5, 0));
    s.give(station(1..=6, 0));
    assert!(s.at("line 6.19").is_some(), "the end is followed");
    s.scroll(-45.);
    let read = s.drawn(1..=6)[2];
    assert!((3..=5).contains(&read.0), "{read:?}");
    let name = format!("line {}.{}", read.0, read.1);
    let place = s.at(&name).unwrap();
    s.give(station(1..=7, 0));
    assert_eq!(s.at(&name), Some(place), "new lines at the end");
    s.give(station(2..=8, 20));
    assert_eq!(s.at(&name), Some(place), "twenty lines left above");
    s.give(station(3..=9, 40));
    assert_eq!(s.at(&name), Some(place), "twenty more left above");
    assert!(s.at("line 9.19").is_none());
    s.scroll(400.);
    s.give(station(4..=10, 60));
    assert!(s.at("line 10.19").is_some(), "followed again at the end");
}

/// The first row says how many lines the bound evicted, in each language's form, also when no
/// line is kept (that is no empty output). Lines the engine lost are not among them. Another
/// run's console begins at its end. The slips: the evicted lines not said or said as nothing, the
/// loss added to them, the English plural of one, the empty state in their place.
#[gpui::test]
fn the_first_row_says_how_many_lines_are_no_longer_kept(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station(3..=3, 40));
    s.scroll(-100.);
    let head = s.at("보관 범위 밖 · 앞의 출력 40줄").expect("the head row");
    let first = s.at("line 3.0").expect("the first kept line");
    assert!(head.top() < first.top());
    let look = s.look.clone();
    s.v.update(|_, cx| look.update(cx, |a, cx| a.set_language(English, cx)));
    draw(&mut s.v);
    assert!(
        s.at("Outside the kept range · 40 earlier output lines")
            .is_some()
    );
    let mut lossy = station(3..=3, 1);
    let monitor = monitor_of(&mut lossy);
    monitor.missing_batches = 5;
    monitor.reported_loss = 7;
    Arc::make_mut(&mut monitor.batches[0]).console.clear();
    s.give(lossy);
    assert!(
        s.at("Outside the kept range · 1 earlier output line")
            .is_some()
    );
    assert!(s.v.debug_bounds("empty-state:No recorded output").is_none());
    s.v.update(|_, cx| look.update(cx, |a, cx| a.set_language(Korean, cx)));
    draw(&mut s.v);
    assert!(s.at("보관 범위 밖 · 앞의 출력 1줄").is_some());
    let mut silent = station(3..=3, 0);
    Arc::make_mut(&mut monitor_of(&mut silent).batches[0])
        .console
        .clear();
    s.give(silent);
    assert!(s.v.debug_bounds("empty-state:기록된 출력 없음").is_some());
}

/// A pressed line is chosen and Ctrl+C copies it as received; the arrow keys move the choice, Home
/// brings the first kept line into view with the row above it, End the last. The choice stays on
/// its line while older ones leave, and goes when its own leaves. The slips: the line copied with
/// the row's other words, another line copied after an eviction, a key that moves nothing.
#[gpui::test]
fn a_line_is_chosen_and_copied_as_received(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station(2..=4, 20));
    let copied = |s: &mut Shown| {
        s.v.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into())));
        s.v.simulate_keystrokes("ctrl-c");
        s.v.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap()
    };
    let place = s.at("line 4.17").unwrap().center();
    s.v.simulate_click(place, Default::default());
    assert_eq!(copied(&mut s), "line 4.17");
    s.v.simulate_keystrokes("down");
    assert_eq!(copied(&mut s), "line 4.18");
    s.v.simulate_keystrokes("pageup");
    let page = copied(&mut s);
    assert!(page != "line 4.18" && page != "line 2.0", "{page}");
    s.v.simulate_keystrokes("home");
    draw(&mut s.v);
    assert_eq!(copied(&mut s), "line 2.0");
    assert!(s.at("보관 범위 밖 · 앞의 출력 20줄").is_some());
    s.v.simulate_keystrokes("down down");
    s.give(station(2..=5, 20));
    assert_eq!(copied(&mut s), "line 2.2");
    s.v.simulate_keystrokes("end up");
    s.give(station(3..=6, 40));
    assert_eq!(copied(&mut s), "line 5.18");
    s.give(station(6..=8, 100));
    assert_eq!(copied(&mut s), "before", "its line left the list");
}

/// The end is followed at every Windows display scale, whatever height the tab has in device
/// pixels: scrolled to the end, the next batch's last line is whole in the tab. The slip (the
/// review's F1): the end judged by gpui's `max_offset`, which is rounded to a hundredth, so at
/// 150 % and 175 % a tab whose height is no such hundredth is never at its end.
#[gpui::test]
fn the_end_is_followed_at_every_display_scale(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station(1..=3, 0));
    let mut last = 3;
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        s.v.simulate_scale_factor_change(scale);
        for step in 0..8 {
            // One device pixel taller each time.
            let height = px((600. * scale + step as f32).round() / scale);
            s.v.simulate_resize(gpui::size(px(800.), height));
            draw(&mut s.v);
            s.scroll(4000.);
            last += 1;
            s.give(station(1..=last, 0));
            let tab = s.v.debug_bounds("run-output").unwrap();
            let end = s
                .at(&format!("line {last}.19"))
                .unwrap_or_else(|| panic!("{scale} {height:?}: the last line is not drawn"));
            assert!(
                end.bottom() <= tab.bottom(),
                "{scale} {height:?}: {end:?} {tab:?}"
            );
        }
    }
}

/// A reader's line stays where it is when a batch of 128 lines leaves above it, at UI sizes and
/// display scales where a row is drawn at another height than its size in DIP (UI 16 at 125 %: 27
/// DIP asked, 27.2 drawn). The slip (the review's F2): the list moved by the height asked for,
/// 25.6 DIP short at that size.
#[gpui::test]
fn a_reader_stays_in_place_where_rows_snap_to_device_pixels(cx: &mut TestAppContext) {
    let mut s = Shown::open(cx, station_of(1..=4, 128, 0));
    let mut first = 1;
    for (size, scale) in [(14, 1.5), (16, 1.25), (16, 1.75), (18, 1.25)] {
        s.v.simulate_scale_factor_change(scale);
        let font = hbs_ui::metrics::FontSize::new(size).unwrap();
        let look = s.look.clone();
        s.v.update(|_, cx| look.update(cx, |a, cx| a.set_fonts(font, font, cx)));
        s.v.simulate_resize(gpui::size(px(800.), px(600.)));
        draw(&mut s.v);
        s.scroll(4000.);
        s.scroll(-100.);
        let name = (0..128)
            .map(|n| format!("line {}.{n}", first + 3))
            .find(|name| s.at(name).is_some())
            .unwrap_or_else(|| panic!("{size} {scale}: no line in view"));
        let place = s.at(&name).unwrap();
        first += 1;
        s.give(station_of(first..=first + 3, 128, (first - 1) * 128));
        let now = s
            .at(&name)
            .unwrap_or_else(|| panic!("{size} {scale}: {name} left"));
        assert!(
            (now.top() - place.top()).abs() < px(0.5),
            "{size} {scale}: {place:?} {now:?}"
        );
    }
}

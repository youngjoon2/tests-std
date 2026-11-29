// TestPlatform and canvas APIs: Apache-2.0 GPUI sources listed in ../NOTICE.md.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Test assertions fail on broken contracts.
use super::*;
use crate::layout::Layout;

#[test]
fn layout_covers_sizes_fonts_and_all_open_combinations() {
    let mut cases = 0;
    for rem in [12., 16., 24.] {
        for width in [400., 640., 800., 1000., 1280.] {
            for height in [320., 600., 800.] {
                for mask in 0..32 {
                    let mut state = LayoutState::default();
                    for i in 0..5 {
                        state.regions[i].open = mask & (1 << i) != 0;
                    }
                    let l = Layout::calculate(width, height, rem, &state);
                    cases += 1;
                    if l.too_small {
                        assert!(width < 20. * rem || height < (10. + 2.15 + 1.75) * rem);
                        continue;
                    }
                    let rects: Vec<_> = l.regions.iter().flatten().copied().collect();
                    for (i, a) in rects.iter().enumerate() {
                        assert!(a.valid());
                        assert!(
                            a.x >= -0.01
                                && a.y >= l.body.y - 0.01
                                && a.x + a.width <= width + 0.01
                                && a.y + a.height <= l.status.y + 0.01
                        );
                        for b in &rects[i + 1..] {
                            assert!(!overlap(*a, *b), "{a:?} / {b:?}");
                        }
                    }
                    for (index, split) in l.splitters.iter().enumerate() {
                        if let Some(hit) = split {
                            let owner = [0, 2, 3, 4][index];
                            let panel = l.regions[owner].or(l.regions[4]).unwrap();
                            let (width, center, edge) = match index {
                                0 => (
                                    hit.width,
                                    hit.x + hit.width / 2.,
                                    panel.x + panel.width + 0.5,
                                ),
                                1 => (hit.width, hit.x + hit.width / 2., panel.x - 0.5),
                                _ => (hit.height, hit.y + hit.height / 2., panel.y - 0.5),
                            };
                            assert!((width - 0.5 * rem).abs() < 0.01);
                            assert!((center - edge).abs() < 0.01);
                        }
                    }
                    for (i, min) in [(0, 10.), (1, 20.), (2, 12.), (4, 12.)] {
                        if let Some(b) = l.regions[i] {
                            assert!(b.width + 0.01 >= min * rem);
                        }
                    }
                    if let Some(b) = l.regions[1] {
                        assert!(b.height + 0.01 >= 10. * rem);
                    }
                    for i in [3, 4] {
                        if let Some(b) = l.regions[i] {
                            assert!(b.height + 0.01 >= 7. * rem);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 1440);
}
fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.width - 0.01
        && b.x < a.x + a.width - 0.01
        && a.y < b.y + b.height - 0.01
        && b.y < a.y + a.height - 0.01
}

#[test]
fn compression_hides_right_before_left_and_preserves_preferences() {
    let state = LayoutState::default();
    let normal = Layout::calculate(1280., 800., 16., &state);
    assert!(normal.regions.iter().all(Option::is_some));
    let narrow = Layout::calculate(640., 800., 16., &state);
    assert_eq!(
        narrow.visibility,
        [
            Visibility::Open,
            Visibility::Open,
            Visibility::SpaceLimited,
            Visibility::Open,
            Visibility::SpaceLimited
        ]
    );
    let smallest = Layout::calculate(400., 320., 16., &state);
    assert_eq!(smallest.visibility[0], Visibility::SpaceLimited);
    assert_eq!(smallest.visibility[3], Visibility::SpaceLimited);
    assert!(!smallest.too_small);
    assert!(Layout::calculate(400., 320., 24., &state).too_small);
    assert_eq!(Layout::calculate(1280., 800., 16., &state), normal);
}

#[test]
fn restore_roundtrip_rejects_bad_values_and_recovers_offscreen_placement() {
    let displays = [Rect::new(0., 0., 1920., 1080.)];
    let mut state = LayoutState::default();
    state.regions[0].open = false;
    state.maximized = true;
    state.regions[1].active_panel = Some("alpha".into());
    let prepared = PreparedLayout::prepare(Some(state.clone()), &displays).unwrap();
    assert_eq!(prepared.state(), &state);
    assert!(prepared.rejected.is_none());
    assert!(matches!(
        prepared.window_options().window_bounds,
        Some(gpui::WindowBounds::Maximized(bounds)) if Rect::from(bounds) == state.normal_bounds
    ));
    assert_eq!(
        PreparedLayout::prepare(Some(prepared.state().clone()), &displays)
            .unwrap()
            .state(),
        &state
    );
    let mut bad = state.clone();
    bad.version = 99;
    let rejected = PreparedLayout::prepare(Some(bad.clone()), &displays).unwrap();
    assert_eq!(
        rejected.rejected.unwrap(),
        RejectedState {
            original: bad,
            reason: StateError::Version(99)
        }
    );
    assert_eq!(rejected.state, LayoutState::default());
    for value in [f32::NAN, -1., f32::INFINITY, 1., 65_537.] {
        let mut bad = state.clone();
        bad.regions[0].preferred = PreferredSize::WidthRem(value);
        assert_eq!(bad.validate(), Err(StateError::RegionSize(Region::Left)));
    }
    state.normal_bounds.x = 9000.;
    state.normal_bounds.y = -9000.;
    let fixed = PreparedLayout::prepare(Some(state), &displays).unwrap();
    assert!(displays[0].contains(fixed.state.normal_bounds));
    assert!(fixed.placement_adjusted.is_some());
    assert_eq!(
        PreparedLayout::prepare(None, &[]).unwrap_err(),
        NoUsableDisplay
    );
}

#[test]
fn fixed_keymap_cannot_bind_reserved_keys() {
    // A reserved key is the whole unmodified key (contract 55): `shift-f5` and `ctrl-shift-f5`
    // are keys of the map, `f5` is not.
    for (key, _) in KEYMAP {
        assert!(!RESERVED_KEYS.contains(&key), "{key}");
    }
    assert_eq!(KEYMAP.len(), 18);
}

#[test]
fn reserved_debug_keys_dispatch_only_their_declared_operations() {
    let mut fixture = include_str!("../../../fixtures/s5/ui/debug.keys").lines();
    assert_eq!(fixture.next(), Some("hbs-debug-keys 2"));
    assert!(
        fixture.eq(crate::DEBUG_COMMANDS
            .iter()
            .map(|(key, id, title)| format!("{key} {id} {}", title.korean)))
    );
}

//! The kit's toggle (package AIC-TGL, `hbs_ui.md` 「꾸러미 AIC-TGL: 토글」): its two states by
//! the knob's place and fill besides the colours, its slightly rounded track and knob (package
//! TGL-SOFT, ADR 0050; square before, package UI-CORNER, ADR 0046), focus and the keys, and the
//! inert toggle that calls nobody. A tree row that carries the same switch is
//! `../tree/switches.rs` (46.18). [`Switch`] is how these tests and `../corners`, `../tree` tell
//! a switch's quads from the others.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::Harness;
use gpui::{
    Bounds, Context, FocusHandle, Modifiers, Pixels, Quad, ScaledPixels, TestAppContext, Window,
    div, prelude::*, solid_background,
};
use hbs_ui::{Toggle, UiAppearance, UiStyle, focus_handle, theme::Token, toggle_selector};

/// The toggle's name in these tests.
const NAME: &str = "견본 토글";

/// The corner radius of a switch's track, in rem of the UI font (ADR 0050), written by hand.
const TRACK_RADIUS_REM: f32 = 0.25;
/// The corner radius of a switch's knob, in rem of the UI font (ADR 0050), written by hand.
const KNOB_RADIUS_REM: f32 = 0.125;

/// A switch as the last frame drew it: the bounds of its track and of its knob, read by their
/// selectors (`hbs_ui.md` 「꾸러미 AIC-TGL: 토글」의 「기록」, 46.18).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Switch {
    track: Bounds<Pixels>,
    knob: Bounds<Pixels>,
}

impl Switch {
    /// The switch whose track carries `track` and whose knob carries `knob` in the last frame;
    /// panics when either was not painted.
    pub(crate) fn drawn<V: 'static>(
        h: &mut Harness<V>,
        track: &'static str,
        knob: &'static str,
    ) -> Self {
        let mut part = |selector: &'static str| {
            h.bounds(selector)
                .unwrap_or_else(|| panic!("{selector} was not painted"))
        };
        Self {
            track: part(track),
            knob: part(knob),
        }
    }

    /// The two parts with the radius each is drawn with, in scaled pixels for `style`'s UI font
    /// and the window's `scale`.
    fn parts(&self, style: UiStyle, scale: f32) -> [(Bounds<Pixels>, f32); 2] {
        let rem = style.metrics.ui_font_size() * scale;
        [
            (self.track, TRACK_RADIUS_REM * rem),
            (self.knob, KNOB_RADIUS_REM * rem),
        ]
    }

    /// Whether `quad` is a part of this switch: painted over its track with every corner a
    /// quarter rem, or over its knob with every corner an eighth rem. A rounded quad anywhere
    /// else, or over a part with another radius, is not.
    pub(crate) fn has(&self, quad: &Quad, style: UiStyle, scale: f32) -> bool {
        self.parts(style, scale)
            .into_iter()
            .any(|(part, radius)| over(quad, part, scale) && radii_are(quad, radius))
    }

    /// Whether `quads` paint the track and the knob slightly rounded: at least one quad over
    /// each, and every quad over a part with that part's radius at all four corners.
    pub(crate) fn rounded(&self, quads: &[Quad], style: UiStyle, scale: f32) -> bool {
        self.parts(style, scale).into_iter().all(|(part, radius)| {
            let painted: Vec<&Quad> = quads
                .iter()
                .filter(|quad| over(quad, part, scale))
                .collect();
            !painted.is_empty() && painted.iter().all(|quad| radii_are(quad, radius))
        })
    }
}

/// Whether `quad` was painted over `part`: paint snaps a quad to device pixels, so each edge
/// may lie up to one away.
fn over(quad: &Quad, part: Bounds<Pixels>, scale: f32) -> bool {
    let near =
        |painted: ScaledPixels, wanted: Pixels| (painted.0 - f32::from(wanted) * scale).abs() <= 1.;
    near(quad.bounds.left(), part.left())
        && near(quad.bounds.right(), part.right())
        && near(quad.bounds.top(), part.top())
        && near(quad.bounds.bottom(), part.bottom())
}

/// Whether all four corners of `quad` have the radius `radius` (scaled pixels).
fn radii_are(quad: &Quad, radius: f32) -> bool {
    let radii = &quad.corner_radii;
    [
        radii.top_left,
        radii.top_right,
        radii.bottom_right,
        radii.bottom_left,
    ]
    .into_iter()
    .all(|corner| corner.0 == radius)
}

/// One toggle whose owner keeps the state and turns it over to the state a press asks for.
struct Owner {
    appearance: gpui::Entity<UiAppearance>,
    focus: FocusHandle,
    on: bool,
    disabled: bool,
    /// The states the toggle asked for, in order.
    asked: Vec<bool>,
}

impl Render for Owner {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        div().p_4().flex().child(
            Toggle::new(
                "toggle",
                NAME,
                self.on,
                &self.focus,
                self.appearance.clone(),
            )
            .disabled(self.disabled)
            .on_toggle(move |asked, _, cx| {
                let _ = owner.update(cx, |owner, cx| {
                    owner.asked.push(asked);
                    owner.on = asked;
                    cx.notify();
                });
            }),
        )
    }
}

fn open(cx: &mut TestAppContext, on: bool, disabled: bool) -> Harness<Owner> {
    Harness::new(cx, &[], move |appearance, _, cx| {
        cx.new(|cx| Owner {
            appearance,
            focus: focus_handle(1, cx),
            on,
            disabled,
            asked: Vec::new(),
        })
    })
}

fn bounds(h: &mut Harness<Owner>, selector: &'static str) -> Bounds<Pixels> {
    h.bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not painted"))
}

fn asked(h: &mut Harness<Owner>) -> Vec<bool> {
    h.read(|owner, _| owner.asked.clone())
}

/// Tab from the harness root, outside the toggle; returns whether the toggle then has focus.
fn tab_to_toggle(h: &mut Harness<Owner>) -> bool {
    let focus = h.read(|owner, _| owner.focus.clone());
    let root = h.root_focus();
    h.focus(&root);
    h.key("tab");
    h.is_focused(&focus)
}

/// What the last frame drew: the state the selector names, whether the knob stands in the
/// end half of the track, and whether a quad with the knob's bounds is filled with `fill`.
fn drawn(h: &mut Harness<Owner>, fill: Token) -> (bool, bool, bool) {
    let on = h.bounds("toggle:on:견본 토글").is_some();
    let off = h.bounds("toggle:off:견본 토글").is_some();
    assert_ne!(on, off, "the switch shows one state");
    let track = if on {
        bounds(h, "toggle:on:견본 토글")
    } else {
        bounds(h, "toggle:off:견본 토글")
    };
    let knob = bounds(h, "toggle-knob");
    assert!(track.contains(&knob.origin) && track.contains(&knob.bottom_right()));
    let at_end = knob.center().x > track.center().x;
    let color = h.style().theme.color(fill);
    let filled = h.cx.update(|window, _| {
        let scaled = knob.scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.bounds == scaled && quad.background == solid_background(color))
    });
    (on, at_end, filled)
}

/// Whether the last frame painted the switch's track and knob slightly rounded (ADR 0050): a
/// quad over each (the knob's border alone while off, its fill while on), and every quad over
/// the track with four corners of a quarter rem, over the knob of an eighth rem.
fn rounded_switch(h: &mut Harness<Owner>) -> bool {
    let track = if h.bounds("toggle:on:견본 토글").is_some() {
        "toggle:on:견본 토글"
    } else {
        "toggle:off:견본 토글"
    };
    let switch = Switch::drawn(h, track, "toggle-knob");
    let style = h.style();
    h.cx.update(|window, _| switch.rounded(&window.painted_quads(), style, window.scale_factor()))
}

/// Catches a state told by colour alone, a toggle that draws another state than its owner
/// gives, and a square knob or track: off, the knob stands at the track's start and is not
/// filled; on, it stands at the end and is filled with `text.accent`; in both the track and the
/// knob are slightly rounded; the selector names the state and the name, and the name is
/// painted as text in both states.
#[gpui::test]
fn the_state_is_the_knobs_place_and_fill_and_the_name_stays(cx: &mut TestAppContext) {
    let mut h = open(cx, false, false);
    assert_eq!(drawn(&mut h, Token::TextAccent), (false, false, false));
    assert_eq!(drawn(&mut h, Token::TextMuted), (false, false, false));
    assert!(rounded_switch(&mut h), "the switch is rounded while off");
    assert!(h.bounds("text:견본 토글").is_some());
    h.update(|owner, _, cx| {
        owner.on = true;
        cx.notify();
    });
    h.draw();
    assert_eq!(drawn(&mut h, Token::TextAccent), (true, true, true));
    assert!(rounded_switch(&mut h), "the switch is rounded while on");
    assert!(h.bounds("text:견본 토글").is_some());
    assert_eq!(toggle_selector(true, NAME), "toggle:on:견본 토글");
    assert_eq!(toggle_selector(false, NAME), "toggle:off:견본 토글");
}

/// Catches a switch left square or rounded by other radii than ADR 0050's in one of the four
/// states, radii in fixed pixels that do not follow the UI font, and a rounding that moves or
/// empties the knob: off, on, disabled off and disabled on, at UI fonts 12, 16 and 24, every
/// quad over the track has four corners of a quarter rem and every quad over the knob four of
/// an eighth rem (3 and 1.5, 4 and 2, 6 and 3 DIP), and the knob keeps its place and fill.
#[gpui::test]
fn the_switch_is_slightly_rounded_in_every_state_at_each_ui_font(cx: &mut TestAppContext) {
    let mut h = open(cx, false, false);
    for ui in [12u8, 16, 24] {
        h.fonts(i32::from(ui), 15);
        for (on, disabled) in [(false, false), (true, false), (false, true), (true, true)] {
            h.update(|owner, _, cx| {
                owner.on = on;
                owner.disabled = disabled;
                cx.notify();
            });
            h.draw();
            let case = format!("UI {ui}, on {on}, disabled {disabled}");
            assert_eq!(h.style().metrics.ui_font_size(), f32::from(ui), "{case}");
            assert!(rounded_switch(&mut h), "{case}");
            let mark = match (on, disabled) {
                (_, true) => Token::TextDisabled,
                (true, false) => Token::TextAccent,
                (false, false) => Token::TextMuted,
            };
            assert_eq!(drawn(&mut h, mark), (on, on, on), "{case}");
        }
    }
}

/// Catches a toggle that cannot be reached or turned with the keyboard, that turns on a
/// modified key, or that asks for the state it shows: `Tab` reaches it, `Space`, `Enter` and a
/// press ask for the other state each time, and Ctrl and Alt with those keys propagate without
/// asking.
#[gpui::test]
fn focus_and_the_keys_and_a_press_ask_for_the_other_state(cx: &mut TestAppContext) {
    let mut h = open(cx, false, false);
    assert!(tab_to_toggle(&mut h), "Tab reaches the toggle");
    assert!(!h.key("space"));
    assert!(!h.key("enter"));
    assert_eq!(asked(&mut h), [true, false]);
    assert!(h.key("ctrl-space"), "a modified key propagates");
    assert!(h.key("alt-enter"));
    assert_eq!(asked(&mut h), [true, false]);
    let place = bounds(&mut h, "text:견본 토글").center();
    h.click(place, Modifiers::none());
    assert_eq!(asked(&mut h), [true, false, true]);
    assert_eq!(drawn(&mut h, Token::TextAccent), (true, true, true));
}

/// Catches an inert toggle that still calls its owner, that leaves the Tab order, or that loses
/// its state's shape: a disabled toggle is reached by `Tab`, takes `Space`, `Enter` and a press
/// without asking for anything, keeps the knob at the end and filled while on, and is drawn in
/// the disabled tokens.
#[gpui::test]
fn a_disabled_toggle_keeps_its_place_and_state_and_asks_nothing(cx: &mut TestAppContext) {
    let mut h = open(cx, true, true);
    assert!(
        tab_to_toggle(&mut h),
        "a disabled toggle keeps its Tab stop"
    );
    h.key("space");
    h.key("enter");
    let place = bounds(&mut h, "text:견본 토글").center();
    h.click(place, Modifiers::none());
    assert_eq!(asked(&mut h), Vec::<bool>::new());
    assert_eq!(drawn(&mut h, Token::TextDisabled), (true, true, true));
    let track = bounds(&mut h, "toggle:on:견본 토글");
    let style = h.style();
    // gpui paints a background and a border as quads of their own.
    let (background, border) = h.cx.update(|window, _| {
        let scaled = track.scale(window.scale_factor());
        let quads = window.painted_quads();
        let at = |quad: &&gpui::Quad| quad.bounds == scaled;
        (
            quads.iter().filter(at).any(|quad| {
                quad.background == solid_background(style.theme.color(Token::ElementDisabled))
            }),
            quads
                .iter()
                .filter(at)
                .any(|quad| quad.border_color == style.theme.color(Token::BorderDisabled)),
        )
    });
    assert!(
        background && border,
        "the track is drawn in the disabled tokens"
    );
}

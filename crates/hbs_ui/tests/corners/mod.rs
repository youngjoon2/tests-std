//! Square corners (package UI-CORNER, ADR 0046, `hbs_ui.md` 「꾸러미 UI-CORNER: 각진 모서리」):
//! every box a kit part paints has square corners, in the states that paint it: a button
//! (labelled, chosen, unavailable, focused), a status label, a toggle's outer box (off, on,
//! inert, hovered, focused), a text input, a lane's bar and length chip, a tooltip, an open
//! menu and combo box, the modal box and its answers, a tab strip with a close mark under the
//! pointer, and the editor's menu with its help and its find bar's buttons. Two shapes may be
//! round, each told apart by being what it is and not by a small radius:
//!
//! - the dirty mark of a tab strip (a dot whose shape is its meaning, ADR 0046 decision 2), by
//!   its shape and colour;
//! - the track and the knob of a toggle's switch (package TGL-SOFT, ADR 0050), by lying on the
//!   bounds of a switch the frame drew (its selectors) with that part's radius
//!   (`../toggle`'s `Switch`).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::{
    editor::{Editor, lines},
    support::Harness,
    toggle::Switch,
};
use gpui::{
    Bounds, Context, Corners, Entity, FocusHandle, Focusable, Modifiers, Pixels, Point, Quad,
    ScaledPixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, solid_background,
};
use hbs_ui::{
    Button, InputTextStyle, StatusLabel, StatusTone, TextInput, Toggle, UiAppearance, UiStyle,
    combobox::ComboBox,
    editor::{EditorAction, EditorMenu, MenuItem, MenuPurpose, Selection},
    fixtures::rows::tab_items,
    focus_handle,
    icons::Icon,
    lane::{Axis, LaneStart, lane_track, length_chip},
    menu::{Menu, MenuEntry},
    modal::{Modal, ModalSpec, overlay_layer},
    tabs::TabBar,
    theme::Token,
};
use std::time::Duration;

/// Whether `quad` is the dirty mark of a tab strip: a dot one padding wide, filled with the
/// `icon` token, each corner half its side.
fn is_dirty_mark(quad: &Quad, style: UiStyle, scale: f32) -> bool {
    let side = style.metrics.padding() * scale;
    let near = |value: ScaledPixels, wanted: f32| (value.0 - wanted).abs() <= 0.5;
    let radii = &quad.corner_radii;
    near(quad.bounds.size.width, side)
        && near(quad.bounds.size.height, side)
        && quad.background == solid_background(style.theme.color(Token::Icon))
        && [
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
        ]
        .into_iter()
        .all(|radius| near(radius, side / 2.))
}

/// Checks the last frame of `cx`'s window. A quad was painted over each of `boxes` (a selector
/// and its bounds: the part's box was drawn, so the check that follows sees it), each of
/// `switches` was painted slightly rounded, and every painted quad has square corners but the
/// dirty marks of a tab strip and the parts of `switches`. Returns how many dirty marks were
/// painted.
fn square(
    cx: &mut VisualTestContext,
    style: UiStyle,
    boxes: &[(&str, Bounds<Pixels>)],
    switches: &[Switch],
) -> usize {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        // Paint snaps a quad to device pixels, so each edge may lie up to one away.
        let near = |painted: ScaledPixels, wanted: Pixels| {
            (painted.0 - f32::from(wanted) * scale).abs() <= 1.
        };
        for (selector, bounds) in boxes {
            assert!(
                quads
                    .iter()
                    .any(|quad| near(quad.bounds.left(), bounds.left())
                        && near(quad.bounds.right(), bounds.right())
                        && near(quad.bounds.top(), bounds.top())
                        && near(quad.bounds.bottom(), bounds.bottom())),
                "no quad was painted over {selector} {bounds:?}"
            );
        }
        for switch in switches {
            assert!(
                switch.rounded(&quads, style, scale),
                "the switch {switch:?} was not painted slightly rounded"
            );
        }
        let mut marks = 0;
        for quad in &quads {
            if quad.corner_radii == Corners::default()
                || switches.iter().any(|switch| switch.has(quad, style, scale))
            {
                continue;
            }
            assert!(
                is_dirty_mark(quad, style, scale),
                "a rounded quad that is neither a dirty mark nor a switch's part: {quad:?}"
            );
            marks += 1;
        }
        marks
    })
}

/// The three toggles of [`Controls`] as the last frame drew their switches.
fn control_switches(h: &mut Harness<Controls>) -> [Switch; 3] {
    [
        Switch::drawn(h, "toggle:off:꺼진 토글", "off-toggle-knob"),
        Switch::drawn(h, "toggle:on:켜진 토글", "on-toggle-knob"),
        Switch::drawn(h, "toggle:on:꺼 둔 토글", "inert-toggle-knob"),
    ]
}

/// The bounds of each selector in the last frame; a selector that was not painted fails.
fn boxes<V: 'static>(
    h: &mut Harness<V>,
    selectors: &[&'static str],
) -> Vec<(&'static str, Bounds<Pixels>)> {
    selectors
        .iter()
        .map(|&selector| {
            let bounds = h
                .bounds(selector)
                .unwrap_or_else(|| panic!("{selector} was not painted"));
            (selector, bounds)
        })
        .collect()
}

/// Moves the pointer to `position` without a press and draws.
fn hover<V: 'static>(h: &mut Harness<V>, position: Point<Pixels>) {
    h.cx.simulate_mouse_move(position, None, Modifiers::none());
    h.draw();
}

// ---- controls, labels, the input, the lane and the tooltip ----

struct Controls {
    appearance: Entity<UiAppearance>,
    focus: [FocusHandle; 6],
    input: Entity<TextInput>,
}

/// `element` in a box of its own that carries `selector`: its bounds are the element's.
fn boxed(selector: &'static str, element: impl IntoElement) -> impl IntoElement {
    div()
        .debug_selector(move || selector.into())
        .flex()
        .child(element)
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let a = || self.appearance.clone();
        let axis = Axis::new([10, 20], false);
        div()
            .p_4()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .child(boxed(
                "labelled",
                Button::new("labelled-button", "견본 단추", &self.focus[0], a()),
            ))
            .child(boxed(
                "chosen",
                Button::new("chosen-button", "고른 단추", &self.focus[1], a())
                    .icon_only(Icon::Info)
                    .selected(true),
            ))
            .child(boxed(
                "unavailable",
                Button::new("unavailable-button", "못 쓰는 단추", &self.focus[2], a())
                    .unavailable(Some("견본 이유".into())),
            ))
            .child(
                StatusLabel::new("견본 상태", Icon::Info, StatusTone::Info, a())
                    .unwrap()
                    .chip(),
            )
            .child(Toggle::new(
                "off-toggle",
                "꺼진 토글",
                false,
                &self.focus[3],
                a(),
            ))
            .child(Toggle::new(
                "on-toggle",
                "켜진 토글",
                true,
                &self.focus[4],
                a(),
            ))
            .child(
                Toggle::new("inert-toggle", "꺼 둔 토글", true, &self.focus[5], a()).disabled(true),
            )
            .child(div().w(px(240.)).child(self.input.clone()))
            .child(
                div()
                    .w(px(240.))
                    .h(px(style.metrics.row_height()))
                    .child(lane_track(
                        "견본 레인".into(),
                        axis.shape(LaneStart::At(5), 20),
                        style,
                    )),
            )
            .child(boxed("chip", length_chip("200 ms".into(), style)))
    }
}

fn controls(cx: &mut TestAppContext) -> Harness<Controls> {
    Harness::new(cx, &[], |appearance, window, cx| {
        cx.new(|cx| Controls {
            input: cx
                .new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 7, window, cx)),
            appearance,
            focus: std::array::from_fn(|index| focus_handle(index as isize + 1, cx)),
        })
    })
}

/// Catches a rounded button (labelled, chosen or unavailable), status label, lane bar or length
/// chip, a rounded focus ring (a toggle's outer box among them), and a rounded box let through
/// for being small or near a switch: each is painted, the three switches (off, on, inert) are
/// the only rounded quads, and every other quad of the frame is square, before and after `Tab`
/// takes the focus to each control in turn.
#[gpui::test]
fn the_controls_labels_input_and_lane_parts_paint_square_boxes(cx: &mut TestAppContext) {
    let mut h = controls(cx);
    let style = h.style();
    let painted = boxes(
        &mut h,
        &[
            "labelled",
            "chosen",
            "unavailable",
            "status:info.svg:견본 상태",
            "lane-bar:견본 레인",
            "chip",
        ],
    );
    let switches = control_switches(&mut h);
    assert_eq!(square(&mut h.cx, style, &painted, &switches), 0);
    let root = h.root_focus();
    h.focus(&root);
    let mut rings = 0;
    for _ in 0..6 {
        h.key("tab");
        let focused = style.theme.color(Token::BorderFocused);
        rings += h.cx.update(|window, _| {
            window
                .painted_quads()
                .iter()
                .filter(|quad| quad.border_color == focused)
                .count()
        });
        assert_eq!(square(&mut h.cx, style, &painted, &switches), 0);
    }
    assert!(rings > 0, "Tab painted no focus ring to look at");
}

struct DepthButtons {
    appearance: Entity<UiAppearance>,
    handles: [FocusHandle; 5],
}

impl Render for DepthButtons {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use hbs_ui::ButtonKind::{Icon as IconButton, Primary, Segment, Status, Text};
        let mut buttons = div().flex().flex_col().items_start().gap(px(5.));
        for (i, (id, kind)) in [
            ("text", Text),
            ("icon", IconButton),
            ("primary", Primary),
            ("segment", Segment),
            ("status", Status),
        ]
        .into_iter()
        .enumerate()
        {
            let button = Button::new(id, id, &self.handles[i], self.appearance.clone());
            let button = if kind == IconButton {
                button.icon_only(Icon::Info)
            } else {
                button.kind(kind).selected(kind == Segment)
            };
            buttons = buttons.child(boxed(id, button));
        }
        buttons
    }
}

#[gpui::test]
fn every_depth_paints_a_keyboard_focus_ring_on_each_button_kind(cx: &mut TestAppContext) {
    use hbs_ui::{ButtonDepth, theme::ThemeMode};
    let mut h = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| DepthButtons {
            appearance,
            handles: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
        })
    });
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        h.mode(mode);
        for depth in [
            ButtonDepth::Flat,
            ButtonDepth::Bevel,
            ButtonDepth::SoftShadow,
            ButtonDepth::Gradient,
        ] {
            h.update(|buttons, _, cx| {
                buttons
                    .appearance
                    .update(cx, |a, cx| a.set_depth(depth, cx))
            });
            let root = h.root_focus();
            h.focus(&root);
            let color = h.style().theme.color(Token::BorderFocused);
            for (i, id) in ["text", "icon", "primary", "segment", "status"]
                .into_iter()
                .enumerate()
            {
                h.key("tab");
                let target = h.read(|buttons, _| buttons.handles[i].clone());
                assert!(h.is_focused(&target), "{depth:?} {id}");
                let bounds = h.bounds(id).unwrap();
                let found = h.cx.update(|win, _| {
                    let offset = if depth == ButtonDepth::Flat && id == "primary" {
                        px(2.)
                    } else {
                        px(0.)
                    };
                    let bounds = bounds.dilate(offset).scale(win.scale_factor());
                    win.painted_quads().iter().any(|q| {
                        q.border_color == color
                            && q.background == solid_background(gpui::transparent_black())
                            && q.border_widths.top.0 > 0.
                            && q.border_widths.left.0 > 0.
                            && (q.bounds.left().0 - bounds.left().0).abs() <= 1.
                            && (q.bounds.right().0 - bounds.right().0).abs() <= 1.
                            && (q.bounds.top().0 - bounds.top().0).abs() <= 1.
                            && (q.bounds.bottom().0 - bounds.bottom().0).abs() <= 1.
                    })
                });
                assert!(
                    found,
                    "{mode:?} {depth:?} {id} has no painted focus outline"
                );
            }
        }
    }
}

/// Catches a rounded tooltip and a rounded hover box of a toggle: the pointer over a toggle
/// paints its hover box and, after the tooltip delay, the tooltip; both are square, and the
/// switches are the only rounded quads.
#[gpui::test]
fn a_hovered_toggle_and_its_tooltip_paint_square_boxes(cx: &mut TestAppContext) {
    let mut h = controls(cx);
    let style = h.style();
    // Read before the tooltip shows: its words carry the same text selector.
    let toggle = h.bounds("text:꺼진 토글").unwrap();
    hover(&mut h, toggle.center());
    h.cx.executor().advance_clock(Duration::from_secs(1));
    h.draw();
    let tooltip = h.bounds("tooltip").expect("the tooltip is shown");
    let painted = [("the hovered toggle", toggle), ("tooltip", tooltip)];
    let switches = control_switches(&mut h);
    assert_eq!(square(&mut h.cx, style, &painted, &switches), 0);
}

// ---- the open menu and combo box ----

struct Popups {
    combo: Entity<ComboBox>,
    menu: Entity<Menu>,
}

impl Render for Popups {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(360.))
            .child(self.combo.clone())
            .child(self.menu.clone())
    }
}

/// Catches a rounded popup of the combo box or of the menu: each is painted open and square,
/// with the menu's chosen trigger.
#[gpui::test]
fn the_open_combo_box_and_menu_paint_square_popups(cx: &mut TestAppContext) {
    let mut h = Harness::new(cx, &[], |appearance, window, cx| {
        cx.new(|cx| Popups {
            combo: cx
                .new(|cx| ComboBox::new(appearance.clone(), InputTextStyle::Ui, 1, window, cx)),
            menu: cx.new(|cx| {
                Menu::new(
                    "견본 메뉴",
                    vec![MenuEntry::new("첫 항목"), MenuEntry::new("둘째 항목")],
                    appearance,
                    2,
                    cx,
                )
            }),
        })
    });
    let style = h.style();
    let focus = h.read(|popups, cx| popups.combo.read(cx).focus_handle(cx));
    h.focus(&focus);
    h.update(|popups, _, cx| popups.combo.update(cx, |combo, cx| combo.open(cx)));
    h.draw();
    h.draw();
    let painted = boxes(&mut h, &["combo-popup"]);
    assert_eq!(square(&mut h.cx, style, &painted, &[]), 0);
    h.update(|popups, window, cx| popups.menu.update(cx, |menu, cx| menu.toggle(window, cx)));
    h.draw();
    h.draw();
    let painted = boxes(&mut h, &["menu", "menu-popup"]);
    assert_eq!(square(&mut h.cx, style, &painted, &[]), 0);
}

// ---- the modal ----

struct ModalHost {
    appearance: Entity<UiAppearance>,
    modal: Entity<Modal>,
}

impl Render for ModalHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .relative()
            .size_full()
            .child(overlay_layer(style, self.modal.clone(), |_, _, _| {}))
    }
}

/// Catches a rounded modal box and rounded answers: the box and both answers are painted, the
/// focused answer with its focus border, all square.
#[gpui::test]
fn the_modal_box_and_its_answers_are_square(cx: &mut TestAppContext) {
    let mut h = Harness::new(cx, &[], |appearance, window, cx| {
        let spec = ModalSpec::new(
            "견본 확인".into(),
            "견본 질문입니다.".into(),
            None,
            vec!["확인".into(), "취소".into()],
            0,
            1,
        )
        .unwrap();
        cx.new(|cx| ModalHost {
            modal: cx.new(|cx| Modal::new(spec, appearance.clone(), window, cx)),
            appearance,
        })
    });
    let style = h.style();
    let focus = h.read(|host, cx| host.modal.read(cx).focus_handle(cx));
    h.focus(&focus);
    let painted = boxes(&mut h, &["overlay-box", "modal-choice-0", "modal-choice-1"]);
    assert_eq!(square(&mut h.cx, style, &painted, &[]), 0);
    let focused = style.theme.color(Token::BorderFocused);
    let ring = h.cx.update(|window, _| {
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.border_color == focused)
    });
    assert!(ring, "the focused answer carries its focus border");
}

// ---- the tab strip ----

/// Catches a rounded close mark and a dirty mark that lost its round shape (or a round shape
/// that is not one): with the pointer on the close mark of the dirty tab 1, the close mark's
/// hover box is painted square, and the only round quads are the two dirty marks in view: the
/// tab's own, at the bounds its frame records, and the next-page control's (dirty tabs 6 and 11
/// lie on later pages).
#[gpui::test]
fn the_tab_strip_is_square_but_its_dirty_marks(cx: &mut TestAppContext) {
    let mut h = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| TabBar::new(Vec::new(), appearance, 1, cx))
    });
    h.update(|bar, window, cx| bar.set_items(tab_items(), window, cx))
        .unwrap();
    // The first frame measures the strip; the second pages with its width.
    h.draw();
    h.draw();
    let style = h.style();
    let tab = |h: &mut Harness<TabBar>| {
        h.read(|bar, _| bar.frame())
            .tabs
            .into_iter()
            .find(|tab| tab.index == 1)
            .unwrap()
    };
    let bounds = tab(&mut h).bounds;
    hover(&mut h, bounds.center());
    let close = tab(&mut h).close_mark.unwrap();
    hover(&mut h, close.center());
    let painted = [("the close mark of tab 1", close)];
    assert_eq!(square(&mut h.cx, style, &painted, &[]), 2);
    let mark = tab(&mut h).dirty_mark.unwrap();
    let round = h.cx.update(|window, _| {
        let scale = window.scale_factor();
        let near = |painted: ScaledPixels, wanted: Pixels| {
            (painted.0 - f32::from(wanted) * scale).abs() <= 1.
        };
        window.painted_quads().iter().any(|quad| {
            is_dirty_mark(quad, style, scale)
                && near(quad.bounds.left(), mark.left())
                && near(quad.bounds.top(), mark.top())
        })
    });
    assert!(
        round,
        "the dirty mark of tab 1 is painted round at its bounds"
    );
}

// ---- the editor's menu and find bar ----

/// Catches a rounded editor menu, help box or find-bar button: a completion menu with help
/// beside it is painted square, then the find bar with the pointer on its close button.
#[gpui::test]
fn the_editor_menu_its_help_and_the_find_bar_buttons_are_square(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["main.", "second row"]), &[]);
    editor.select(Selection::caret(5));
    let style = editor.harness.style();
    let generation = editor.harness.read(|widget, _| widget.generation());
    let menu = EditorMenu {
        purpose: MenuPurpose::Completion,
        anchor: 5,
        items: vec![MenuItem {
            label: "첫 항목".into(),
            detail: None,
            help: Some("첫 항목의 도움말".into()),
            note: None,
        }]
        .into(),
        left_out: 0,
    };
    let shown = editor
        .harness
        .update(|widget, window, cx| widget.set_menu(generation, Some(menu), window, cx));
    assert_eq!(shown, Ok(true));
    editor.settle();
    let painted = boxes(&mut editor.harness, &["editor-menu", "editor-menu-help"]);
    assert_eq!(square(&mut editor.harness.cx, style, &painted, &[]), 0);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
        .unwrap();
    editor.harness.draw();
    let close = editor.harness.bounds("editor-find-close").unwrap();
    hover(&mut editor.harness, close.center());
    let painted = boxes(&mut editor.harness, &["editor-find-close"]);
    assert_eq!(square(&mut editor.harness.cx, style, &painted, &[]), 0);
}

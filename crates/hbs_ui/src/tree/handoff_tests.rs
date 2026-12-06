use super::*;
use crate::{
    editor::{TokenKind, TokenSpan},
    label_text::take_painted_labels,
    metrics::{CODE_FONT_FAMILY, FONT_FAMILY, FontSize},
    theme::{Theme, ThemeMode},
};
use std::{cell::Cell, sync::Arc, time::Duration};

const ROWS: usize = 20_000;
const CODE: &str = "call Probe.reset";
const EVIDENCE: &str = "evidence 3.0 V";
const PLACE: &str = "line 7";
const CLOCK: &str = "00:03 · Engine clock";
const DESCRIPTION: &str = "From the Bench File";
const FULL_DESCRIPTION: &str = "Devices declared in EXAMPLE.bench.toml";

struct SampleRows {
    styles_read: Rc<Cell<usize>>,
    spans: Arc<[TokenSpan]>,
}

impl TreeSource for SampleRows {
    fn len(&self) -> usize {
        ROWS
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        let (name, detail, icon) = match index {
            0 => ("Known layer", None, Some(Icon::Info)),
            1 => ("Other layer", None, None),
            2 => (DESCRIPTION, None, Some(Icon::Info)),
            3 => ("Role mappings", None, None),
            4 => (CODE, Some(PLACE), None),
            5 => ("No measurement", None, None),
            6 => (EVIDENCE, Some(CLOCK), None),
            7..ROWS => ("Item", None, None),
            _ => return None,
        };
        Some(TreeRow {
            id: format!("item-{index}").into(),
            depth: 0,
            label: name.into(),
            detail: detail.map(Into::into),
            icon,
            expanded: None,
        })
    }
    fn position(&self, id: &str) -> Option<usize> {
        let index: usize = id.strip_prefix("item-")?.parse().ok()?;
        (index < ROWS).then_some(index)
    }
    fn parent(&self, _index: usize) -> Option<usize> {
        None
    }
    fn row_style(&self, index: usize) -> TreeRowStyle {
        TreeRowStyle {
            section: index <= 2,
            detail: match index {
                4 | 6 => TreeDetailStyle::Trailing,
                _ => TreeDetailStyle::Note,
            },
        }
    }
    fn row_label_style(&self, index: usize) -> TreeLabelStyle {
        self.styles_read.set(self.styles_read.get() + 1);
        match index {
            2 | 3 => TreeLabelStyle::Description,
            4 => TreeLabelStyle::Code(self.spans.clone()),
            5 => TreeLabelStyle::Muted,
            6 => TreeLabelStyle::MutedPrefix {
                bytes: "evidence".len(),
            },
            _ => TreeLabelStyle::Default,
        }
    }
    fn reserve_icon_space(&self, index: usize) -> bool {
        index < 2
    }
    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        (index == 2).then(|| FULL_DESCRIPTION.into())
    }
}

fn open_tree(
    cx: &mut gpui::TestAppContext,
) -> (Entity<Tree>, &mut gpui::VisualTestContext, Rc<Cell<usize>>) {
    let reads = Rc::new(Cell::new(0));
    let observed = reads.clone();
    let (tree, visual) = cx.add_window_view(move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let mut tree = Tree::new("Empty", appearance, 0, cx);
        tree.set_source(
            Rc::new(SampleRows {
                styles_read: observed,
                spans: Arc::from([
                    TokenSpan {
                        range: 0..4,
                        kind: TokenKind::Keyword,
                    },
                    TokenSpan {
                        range: 5..CODE.len(),
                        kind: TokenKind::Command,
                    },
                ]),
            }),
            cx,
        );
        window.focus(&tree.focus, cx);
        tree
    });
    visual.simulate_resize(gpui::size(px(480.), px(340.)));
    visual.run_until_parked();
    (tree, visual, reads)
}

#[gpui::test]
fn code_descriptions_evidence_and_positions_paint_their_own_type_and_colors(
    cx: &mut gpui::TestAppContext,
) {
    let (tree, visual, _) = open_tree(cx);
    let look = tree.read_with(visual, |t, _| t.appearance.clone());
    for (base, code, mode, theme) in [
        (14, 17, ThemeMode::Dark, Theme::Dark),
        (18, 15, ThemeMode::Light, Theme::Light),
        (12, 24, ThemeMode::Dark, Theme::Dark),
    ] {
        look.update(visual, |a, cx| {
            a.set_fonts(
                FontSize::new(base).unwrap(),
                FontSize::new(code).unwrap(),
                cx,
            );
            a.set_mode(mode, cx);
        });
        visual.run_until_parked();
        take_painted_labels();
        visual.update(|w, cx| w.draw(cx).clear(cx));
        let labels = take_painted_labels();
        let shown = |words: &str| {
            labels
                .iter()
                .find(|r| r.painted.as_ref() == words)
                .unwrap_or_else(|| panic!("missing painted {words}"))
        };
        let metrics = look.read_with(visual, |a, _| a.snapshot().metrics);
        let frame = tree.read_with(visual, |t, _| t.frame());
        let bounds = |index| frame.rows.iter().find(|r| r.index == index).unwrap().bounds;
        let muted = theme.color(Token::TextMuted);
        assert!(labels.iter().all(|r| r.painted != "FROM THE BENCH FILE"));
        assert!(bounds(0).size.height > bounds(2).size.height);
        assert_eq!(bounds(2).size.height, bounds(3).size.height);
        for text in [DESCRIPTION, "Role mappings", PLACE, CLOCK] {
            let r = shown(text);
            assert_eq!(
                (r.family, r.font_size, r.color),
                (FONT_FAMILY, px(metrics.secondary_size()), muted),
                "{text}"
            );
        }
        let heading = shown("KNOWN LAYER");
        assert_eq!(heading.font_size, px(metrics.secondary_size()));
        assert_eq!(heading.color, muted);
        visual.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            for (index, has_rule) in [(4, true), (5, false)] {
                assert_eq!(
                    quads.iter().any(|quad| {
                        quad.bounds == bounds(index).scale(scale)
                            && quad.border_color == theme.color(Token::BorderVariant)
                            && quad.border_widths.bottom == px(1.).scale(scale)
                            && quad.border_widths.top == px(0.).scale(scale)
                            && quad.border_widths.left == px(0.).scale(scale)
                            && quad.border_widths.right == px(0.).scale(scale)
                    }),
                    has_rule,
                    "only the code row has a full-width bottom rule"
                );
            }
        });
        let commands = shown(CODE);
        // The row and the label's line box are laid out to whole device pixels.
        let pixel = px(0.5);
        assert!(bounds(4).size.height + pixel >= commands.line_height);
        assert!(bounds(4).contains(&commands.bounds.origin));
        assert!(commands.bounds.bottom() <= bounds(4).bottom() + pixel);
        assert_eq!(
            (commands.family, commands.font_size),
            // Chrome code is body size (review L1).
            (CODE_FONT_FAMILY, px(metrics.body_size()))
        );
        assert_eq!(
            commands.runs,
            [
                (4, theme.color(Token::SyntaxKeyword)),
                (1, theme.color(Token::Text)),
                (11, theme.color(Token::SyntaxFunction))
            ]
        );
        let no_sample = shown("No measurement");
        assert_eq!(
            (no_sample.font_size, no_sample.color),
            (px(metrics.body_size()), muted)
        );
        let evidence = shown(EVIDENCE);
        assert_eq!(
            (evidence.family, evidence.font_size),
            (FONT_FAMILY, px(metrics.body_size()))
        );
        assert_eq!(evidence.runs, [(8, muted), (6, theme.color(Token::Text))]);
        for (index, detail) in [(4, PLACE), (6, CLOCK)] {
            let label = shown(detail);
            assert!(
                (bounds(index).right() - label.text_right - px(metrics.padding())).abs() <= px(1.),
                "{detail} is the trailing text"
            );
        }
        let info = visual
            .debug_bounds("tree-section-icon-2")
            .expect("description info");
        assert!(info.left() >= shown(DESCRIPTION).text_right);
        assert!(info.size.width < px(metrics.icon_size()));
    }
    let info = visual.debug_bounds("tree-section-icon-2").unwrap();
    visual.simulate_mouse_move(info.center(), None, gpui::Modifiers::none());
    visual.update(|w, cx| w.draw(cx).clear(cx));
    visual.executor().advance_clock(Duration::from_secs(1));
    crate::tooltip::take_rendered_tooltips();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        crate::tooltip::take_rendered_tooltips()
            .iter()
            .any(|t| t.as_ref() == FULL_DESCRIPTION)
    );
}

#[gpui::test]
fn reserved_icons_align_section_names_without_fabricating_an_icon_or_scanning_the_tree(
    cx: &mut gpui::TestAppContext,
) {
    let (tree, visual, reads) = open_tree(cx);
    let first = visual
        .debug_bounds("tree-label-0")
        .expect("layer with its status icon");
    let second = visual
        .debug_bounds("tree-label-1")
        .expect("layer without a status");
    let chevron = visual.debug_bounds("tree-chevron-0").unwrap();
    assert_eq!(first.left(), second.left());
    assert!(
        first.left() - chevron.right() >= px(14.),
        "space for the actual leading icon"
    );
    assert!(visual.debug_bounds("tree-section-icon-0").is_none());
    let frame = tree.read_with(visual, |t, _| t.frame());
    assert_eq!(
        frame.rows.iter().find(|r| r.index == 0).unwrap().icon,
        Some(Icon::Info)
    );
    assert_eq!(frame.rows.iter().find(|r| r.index == 1).unwrap().icon, None);
    tree.update(visual, |t, cx| t.select("item-0", cx).unwrap());
    visual.simulate_keystrokes("down");
    assert_eq!(
        tree.read_with(visual, |t, _| t.selected()).as_deref(),
        Some("item-1")
    );
    reads.set(0);
    visual.simulate_keystrokes("end");
    visual.run_until_parked();
    let frame = tree.read_with(visual, |t, _| t.frame());
    assert!(
        frame
            .rows
            .iter()
            .any(|r| r.index == ROWS - 1 && r.selected && r.fault.is_none())
    );
    assert_eq!(
        tree.read_with(visual, |t, _| t.selected()).as_deref(),
        Some("item-19999")
    );
    assert!(
        reads.get() < 250,
        "{} styled rows for one viewport",
        reads.get()
    );
}

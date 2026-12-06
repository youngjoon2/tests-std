//! Package UXR-RUN2 (`ux.md` 7, the results panel's history rows): a row whose names give
//! their room first (`TreeLabelStyle::ShrinkingNames`).
use super::*;
use hbs_ui::tree::TreeLabelStyle;
use std::sync::Arc;

/// The fixed words before the first name, the first name, the words between, the second name.
const PARTS: [&str; 4] = [
    "2026-01-01 00:00 UTC · ",
    "a-test-file-with-a-long-name.hbt",
    " · 시뮬레이션 · ",
    "a_dut_profile_with_a_long_name",
];

/// One row of [`PARTS`] whose two names shrink, its tooltip the whole row with a suffix.
struct Named;

impl TreeSource for Named {
    fn len(&self) -> usize {
        1
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        (index == 0).then(|| TreeRow {
            id: "run".into(),
            depth: 0,
            label: PARTS.concat().into(),
            detail: None,
            icon: None,
            expanded: None,
        })
    }
    fn position(&self, id: &str) -> Option<usize> {
        (id == "run").then_some(0)
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn row_label_style(&self, _: usize) -> TreeLabelStyle {
        let file = PARTS[0].len()..PARTS[0].len() + PARTS[1].len();
        let at = PARTS[0].len() + PARTS[1].len() + PARTS[2].len();
        TreeLabelStyle::ShrinkingNames(Arc::from([file, at..at + PARTS[3].len()]))
    }
    fn row_tooltip(&self, _: usize) -> Option<SharedString> {
        Some(format!("{} · whole", PARTS.concat()).into())
    }
}

/// The painted width of each piece of the row (fixed, name, fixed, name).
fn pieces(f: &mut Fixture) -> [Pixels; 4] {
    f.harness.draw();
    let mut at = |selector: &'static str| {
        f.harness
            .bounds(selector)
            .unwrap_or_else(|| panic!("no {selector}"))
            .size
            .width
    };
    [
        at("tree-label-fixed-0-0"),
        at("tree-label-name-0-0"),
        at("tree-label-fixed-0-1"),
        at("tree-label-name-0-1"),
    ]
}

/// With room the row's pieces are their words' own widths; in a narrow window the names give
/// their room (each still at least its first letter and an ellipsis) while the fixed words keep
/// theirs. Catches a name cut beside spare room (a flex basis taken for its width), fixed words
/// that shrink with the names, and a name that shrinks to nothing.
#[gpui::test]
fn a_rows_names_give_their_room_and_its_fixed_words_keep_theirs(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let given: Rc<dyn TreeSource> = Rc::new(Named);
    f.harness.update(|tree, _, cx| tree.set_source(given, cx));
    let body = f
        .harness
        .cx
        .update(|_, cx| f.harness.appearance.read(cx).snapshot().metrics.body_size());
    let natural = PARTS.map(|text| {
        f.harness.cx.update(|w, _| {
            w.text_system()
                .shape_line(
                    text.to_owned().into(),
                    px(body),
                    &[gpui::TextRun {
                        len: text.len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        })
    });
    let wide = pieces(&mut f);
    for (k, (shown, own)) in wide.iter().zip(natural).enumerate() {
        assert!(
            (*shown - own).abs() <= px(1.),
            "piece {k} is {shown:?} of {own:?} with room"
        );
    }
    f.harness.cx.simulate_resize(gpui::size(px(330.), px(228.)));
    let narrow = pieces(&mut f);
    for k in [0, 2] {
        assert!(
            (narrow[k] - natural[k]).abs() <= px(1.),
            "fixed piece {k} is {:?} of {:?}",
            narrow[k],
            natural[k]
        );
    }
    for k in [1, 3] {
        assert!(
            narrow[k] < natural[k] && narrow[k] >= px(20.),
            "name {k} is {:?} of {:?}",
            narrow[k],
            natural[k]
        );
    }
}

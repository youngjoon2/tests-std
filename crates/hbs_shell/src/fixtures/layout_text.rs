//! A hand-written layout text of version 1 and the `LayoutState` it decodes to (S2-CG plan
//! 6.4; written by S2-CGa row 2; read by the tests of `hbs_shell`, `tests/fixture/contract48.rs`
//! and `tests/surface/contract48.rs`; no test of the assembly reads it).
//!
//! Written by hand from `hbs_shell.md` 48.11: one line of JSON, the members in the order
//! `version`, `normal_bounds` (`x`, `y`, `width`, `height`), `maximized`, `regions` (`left`,
//! `center`, `right`, `bottom`, `auxiliary`, each with `open`, `preferred`, `active_panel`);
//! `preferred` is `"flexible"`, `{"width_rem":n}` or `{"height_rem":n}`; every number as the
//! shortest text of its `f32` with a fraction (`1440.0`); `active_panel` a string or `null`;
//! text other than ASCII as it is, not escaped. The state is valid (contract 4) and differs
//! from the default in every region. The panel ids are invented.
//!
//! The text is the file `layout_text_v1.json` beside this one: one line, no line break at the
//! end. It is a data file and not a string literal because its `version` member is a name of
//! `tools/policy/wire-keys.txt`, which a Rust string literal outside `hbs_wire` may not hold as a
//! JSON key; data files are not scanned (that file's header).

use crate::{LayoutState, PreferredSize, Rect, RegionState};

/// A layout text and the state it stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutText {
    pub text: &'static str,
    pub state: LayoutState,
}

pub fn layout_text_v1() -> LayoutText {
    let region = |open, preferred, active_panel: Option<&str>| RegionState {
        open,
        preferred,
        active_panel: active_panel.map(str::to_owned),
    };
    LayoutText {
        text: include_str!("layout_text_v1.json"),
        state: LayoutState {
            version: 1,
            normal_bounds: Rect::new(-8., 64., 1440., 900.),
            maximized: true,
            regions: [
                region(true, PreferredSize::WidthRem(16.5), Some("explorer")),
                region(true, PreferredSize::Flexible, Some("primary")),
                region(false, PreferredSize::WidthRem(18.), Some("개요")),
                region(true, PreferredSize::HeightRem(12.25), None),
                region(false, PreferredSize::HeightRem(7.), None),
            ],
        },
    }
}

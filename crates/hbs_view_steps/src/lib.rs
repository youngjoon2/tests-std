//! The steps view: the step cards (design 11; contract 56). The contract row S3-CGa a1 adds
//! the surface.
mod lanes;
mod move_card;
mod rows;
mod slots;
mod state;
mod view;
pub use lanes::{CardLanes, LaneDrawn, SlotLane, WindowLane};
pub use view::*;

fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    }
}

/// A text in both languages, `make` in each (review I9): the view keeps the pair and shows the
/// half of the window's language of the moment.
fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}

/// A reason of the kit's words in both languages.
fn pair(english: &str, korean: &str) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText {
        english: english.to_owned(),
        korean: korean.to_owned(),
    }
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_steps_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // a slot card's height
                "CARD_HEIGHT_REM",
                // a length chip's greatest width
                "CHIP_REM",
                // a detail value's width
                "VALUE_BASIS",
                // mark geometry of the card preview and the Timeline
                "PREVIEW_TRACK_REM",
                "WAIT_INSET_X",
                "WAIT_INSET_Y",
                "DASH",
                "DASH_PITCH",
                "TICK_START",
                "TICK_PITCH",
                "TICK_WIDTH",
                "READING_RISE",
                "READING_BAR",
                "HOLD_TICK",
                "WATCH_RISE",
                "WATCH_BAR",
                "INSIDE_BAR",
                "TICK_RISE",
                "CURSOR_BAR",
                "LIMIT_BOX",
                "END_MARK",
                "END_READ_WIDTH",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}

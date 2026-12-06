//! Fixed regions, registered content, and value-based window layout. Contract 46 adds
//! document tabs in the center strip, the unsaved-changes confirmation and the command
//! palette. Contract 48 adds the finder overlay, the window-close confirmation, a
//! registrant's question, notices, two keys and the text form of the layout state. Contract 55
//! adds the subviews of a document tab, the registrant's dialog, showing a registered panel,
//! four keys and the drawn dimensions in the frame record.
mod command;
mod dialog;
mod document_tab;
mod finder;
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod key_table;
mod keymap;
mod layout;
mod layout_text;
mod notice;
mod prompt;
mod registry;
mod shell;
mod state;
mod subview;
mod window_close;

pub use command::{
    AREA_MAXIMIZE, Availability, COMMAND_TAB_CLOSE, COMMAND_TAB_CLOSE_OTHERS, COMMAND_TAB_NEXT,
    COMMAND_TAB_PREVIOUS, COMMAND_TAB_SAVE, COMMAND_TAB_SWITCHER, COMMAND_TAB_SWITCHER_BACK,
    Command, CommandContext, EDITOR_GO_TO_LINE, OneLine, PALETTE_EMPTY, PALETTE_PLACEHOLDER,
    PANEL_MOVE_BOTTOM, PANEL_MOVE_LEFT, PANEL_MOVE_RIGHT, PROBLEMS_SHOW, RUN_RERUN, RUN_START,
    RUN_STOP, SETTINGS_OPEN, SHELL_COMMANDS, ShellError, TAB_COMMANDS, UNAVAILABLE_NO_AREA_FOCUS,
    UNAVAILABLE_NO_DOCUMENT_TAB, UNAVAILABLE_NO_OTHER_TAB, UNAVAILABLE_NO_PANEL_FOCUS,
    UNAVAILABLE_NO_TAB_TO_CLOSE, UNAVAILABLE_SAME_REGION, WORKBENCH_COMMANDS,
};
pub use dialog::DialogId;
pub use document_tab::{
    DocumentTab, TabError, TabEvent, TabId, TabInfo, UNSAVED_CONFIRM_CANCEL,
    UNSAVED_CONFIRM_CHOICES, UNSAVED_CONFIRM_DETAIL, UNSAVED_CONFIRM_TITLE,
    unsaved_confirm_message_in,
};
pub use finder::{
    FILE_FINDER, FINDER_FOREGROUND_MAX, FINDER_MORE, FINDER_RESULTS_MAX, FinderEvent, FinderId,
    FinderItem, FinderPosition, FinderQuery, FinderSpec, finder_more_reason, line_query,
    position_in, split_position,
};
pub use key_table::{KeyTable, KeyWait, gpui_sequence};
pub use keymap::{
    DEBUG_COMMANDS, DEBUG_START_OR_CONTINUE, KEYMAP, MENU_TOGGLE, MakeSafe, PALETTE_TOGGLE,
    REGION_NEXT, REGION_PREVIOUS, RESERVED_KEYS, RESET_ZOOM, ResetZoom, RunCommand,
    SHELL_ACTION_TITLES, ShellAction, TEST_FORMAT_KEY, ZOOM_IN, ZOOM_KEYS, ZOOM_OUT, ZoomIn,
    ZoomOut, action_decls, active_contexts, context_predicate, default_decls, key_binding,
};
pub use layout::{Layout, Visibility};
pub use layout_text::{LAYOUT_TEXT_EXCERPT_MAX, LayoutTextError, layout_from_text, layout_to_text};
pub use notice::ShellNotice;
pub use prompt::PromptEvent;
pub use registry::{Panel, PanelHeader, PanelMenuItem, RegistrationError, Registry, StatusItem};
pub use shell::{
    APP_NAME, BenchStatusStyle, CONTEXT_RESTORED, ContextChoice, DiagnosticCount, LayoutChanged,
    Shell, ShellFrame, ShellOverlay, WindowActivated,
};
pub use shell::{tab_availability, workbench_availability};
pub use state::{
    INITIAL_SIZE, LayoutState, NATIVE_MIN, NoUsableDisplay, PanelPlace, PlacementAdjusted,
    PreferredSize, PreparedLayout, Rect, Region, RegionState, RejectedState, STATE_VERSION,
    StateError,
};
pub use subview::{Subview, SubviewFrame, SubviewId};
pub use window_close::{
    BenchCloseRequest, CLOSE_WINDOW_CANCEL, CLOSE_WINDOW_CHOICES, CLOSE_WINDOW_NAMES_MAX,
    CLOSE_WINDOW_TITLE, CloseCancel, WindowEvent, close_window_message_in,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height the shell writes itself instead of the kit's named steps
    /// (package UXR-VIS): restore `.px(px(metrics.rem_pixels(10. / 14.)))` in the panel header
    /// and this fails. The exceptions are widths and tolerances, not spacing.
    #[test]
    fn the_shell_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // A window button's width (the mock's `.wctl span`).
                "WINDOW_BUTTON_WIDTH",
                // A rounding tolerance of the status bar's scroll, not a dimension.
                "CLIP_TOLERANCE",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}

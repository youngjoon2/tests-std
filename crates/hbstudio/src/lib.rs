//! The assembly of the first runnable app (contract 49; S2-CG plan 7.4;
//! `docs/interfaces/hbstudio.md`): construction order, registrations, the subscriptions that
//! map a model event to a shell call or a view method, and the three status items (plan G-9).
//! No rule lives here but the one plan G-9 names: the notice log of the message item.
//!
//! - `inputs`: what the executable gives the assembly.
//! - `assembly`: the assembly entity, its models, its records and its start; its parts are
//!   child modules (`assembly_*.rs`).
//! - `commands`: the palette commands, the app menu and the reasons of a command that cannot
//!   run now.
//! - `commands_part2`: the four editor commands of part 2.
//! - `status`: the three status items, their words and the lines they show.
//! - `items`: the three status items as `Render` entities.
//! - `notices`: the notice log of the message item.
//! - `notice_list`: the list of the notices the log keeps (package UXR-FLOW).
//! - `next_action`: the next action of a reason a person can fix (package UXR-FLOW).
//! - `text`: the changed-on-disk question and the words of failures.
//! - `app_window`: the one place where a window opens, which asks Windows 11 not to round its
//!   outer corners (ADR 0049).
//!
//! Package S2-CGc1 (contract row c1) wrote the surface and package S2-G7 the body of part 1
//! (`hbstudio.md` 49.17). Package S2-CGc2 (contract row c2) added the surface of part 2: the
//! pack places of the inputs, the registry supply and the analysis of the models, the four
//! editor commands (49.20 to 49.27). Package S2-G10 wrote its body: the outline panel, the
//! four commands, the analysis given to every source view and to the panel, and the product
//! pack place the executable gives (49.29).

mod app_window;
#[cfg(feature = "fixtures")]
pub use app_window::BackgroundScene;
mod assembly;
mod commands;
mod commands_part2;
mod commands_part3;
mod commands_part4;
mod inputs;
mod items;
mod next_action;
mod notice_list;
mod notices;
mod status;
mod text;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use assembly::flow::{IDLE_LIMIT_WARNING, waiting_text_in, waits_in};
pub use assembly::keys::{
    ASSEMBLY_CHORDS, COMMAND_KEY_POLICIES, KEYMAP_COMMANDS, KEYMAP_OPEN, KEYMAP_OPEN_FILE,
    KEYMAP_RELOAD, KeyCatalog, KeyListRow, KeyRegistration, KeysApplied, KeysRefused,
    apply_registration, first_keys, key_catalog, key_file_problem_in, locked_key_check,
    source_word,
};
pub use assembly::menu::{MENU, MenuSection, MenuTarget};
pub use assembly::{Assembly, AssemblyEvent, Models, StartError};
pub use commands::{
    COMMAND_CLOSE_WINDOW, COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE, COMMAND_NEW_DOCUMENT,
    COMMAND_OPEN_FOLDER, COMMAND_OPEN_SETTINGS_FILE, COMMAND_RESCAN, COMMANDS,
    UNAVAILABLE_NO_FOLDER, UNAVAILABLE_NO_SETTINGS_FILE, UNAVAILABLE_NO_SETTINGS_FOLDER,
    UNAVAILABLE_PENDING,
};
pub use commands_part2::{
    COMMAND_EDITOR_COMPLETIONS, COMMAND_EDITOR_NEXT_DIAGNOSTIC, COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC,
    COMMAND_EDITOR_QUICK_FIX, COMMANDS_PART2,
};
pub use commands_part3::{
    COMMAND_PICK_DUT, COMMAND_VIEW_DIAGRAM, COMMAND_VIEW_SOURCE, COMMAND_VIEW_STEPS,
    COMMANDS_STAGE3, PANEL_COMMAND, PANEL_PROBLEMS, SUBVIEW_DIAGRAM, SUBVIEW_SOURCE, SUBVIEW_STEPS,
};
pub use commands_part4::{
    COMMAND_BENCH_ARM, COMMAND_BENCH_CLOSE, COMMAND_BENCH_CONNECT, COMMAND_BENCH_DISCOVER,
    COMMAND_BENCH_KEEP, COMMAND_BENCH_PERMIT, COMMAND_BENCH_PREFLIGHT, COMMAND_BENCH_SAFE,
    COMMAND_BENCH_SETUP, COMMAND_CONVERSATION_ATTACH, COMMAND_CONVERSATION_CLOSE,
    COMMAND_CONVERT_LINE_AGAIN, COMMAND_FORMAT_DOCUMENT, COMMAND_OPEN_RECENT, COMMAND_PICK_BENCH,
    COMMAND_PICK_TARGET, COMMAND_SHOW_BENCH, COMMAND_SHOW_COMMAND, COMMAND_SHOW_EXPLORER,
    COMMAND_SHOW_OUTLINE, COMMAND_SHOW_RESULTS, COMMAND_SHOW_RUN, COMMANDS_STAGE4, COMMANDS_WAVE2,
    PANEL_RESULTS, PANEL_RUN, RUN_SETTINGS_DIALOG,
};
pub use hbs_station::EnginePlace;
pub use inputs::{AppInputs, ConversationPlaceError, ConversationPlaces};
pub use next_action::NextAction;
pub use notice_list::{NOTICE_LIST_DIALOG, NoticeList, NoticeListEvent, NoticeRow};
pub use notices::{NOTICES_MAX, Notice, NoticeLevel, NoticeLog};
pub use status::{
    STATUS_DOCUMENT, STATUS_ITEMS, STATUS_MESSAGE, STATUS_SAVE_FAILED, STATUS_SAVING,
    STATUS_SETTINGS, STATUS_SETTINGS_CHANGED_ON_DISK, STATUS_SETTINGS_FILE_ERROR,
    STATUS_SETTINGS_INVALID, STATUS_SETTINGS_NOT_STORED, STATUS_UNSAVED, StatusFrame, StatusKind,
    StatusLine, document_status_in, more_text_in, settings_status_in,
};
pub use text::{
    CHANGED_ON_DISK_CANCEL, CHANGED_ON_DISK_CHOICES, CHANGED_ON_DISK_DETAIL,
    CHANGED_ON_DISK_OVERWRITE, CHANGED_ON_DISK_RELOAD, CHANGED_ON_DISK_TITLE, UNKNOWN_VALUE,
    app_folders_text_in, changed_on_disk_message_in, changed_on_disk_prompt,
    closed_save_failed_text_in, create_failed_text_in, create_refused_text_in,
    folder_failed_text_in, folder_refused_text_in, layout_rejected_text_in, menu_refused_text_in,
    open_error_text_in, open_failed_text_in, reload_failed_text_in, save_cause_text_in,
    save_error_text_in, system_text_in, ui_state_fault_text_in, ui_state_load_text_in,
    ui_state_save_failed_text_in, unknown_text_in,
};

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_assembly_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}

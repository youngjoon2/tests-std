//! Fixed regions, registered content, and value-based window layout. Contract 46 adds
//! document tabs in the center strip, the unsaved-changes confirmation and the command
//! palette. Contract 48 adds the finder overlay, the window-close confirmation, a
//! registrant's question, notices, two keys and the text form of the layout state.
mod command;
mod document_tab;
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod keymap;
mod layout;
mod layout_text;
mod registry;
mod shell;
mod state;

pub use command::{
    Availability, COMMAND_TAB_CLOSE, COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS, COMMAND_TAB_SAVE,
    Command, CommandContext, OneLine, PALETTE_EMPTY, PALETTE_PLACEHOLDER, SHELL_COMMANDS,
    ShellError, UNAVAILABLE_NO_DOCUMENT_TAB, UNAVAILABLE_NO_OTHER_TAB,
};
pub use document_tab::{
    DocumentTab, TabError, TabEvent, TabId, TabInfo, UNSAVED_CONFIRM_CANCEL,
    UNSAVED_CONFIRM_CHOICES, UNSAVED_CONFIRM_DETAIL, UNSAVED_CONFIRM_TITLE,
    unsaved_confirm_message,
};
pub use keymap::{KEYMAP, RESERVED_KEYS, ShellAction, install_keymap};
pub use layout::{Layout, Visibility};
pub use registry::{Panel, RegistrationError, Registry, StatusItem};
pub use shell::{LayoutChanged, Shell, ShellFrame, ShellOverlay};
pub use state::{
    INITIAL_SIZE, LayoutState, NATIVE_MIN, NoUsableDisplay, PlacementAdjusted, PreferredSize,
    PreparedLayout, Rect, Region, RegionState, RejectedState, STATE_VERSION, StateError,
};

#[cfg(test)]
mod tests;

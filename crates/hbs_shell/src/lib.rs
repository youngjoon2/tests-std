//! Fixed regions, registered content, and value-based window layout.
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod keymap;
mod layout;
mod registry;
mod shell;
mod state;

pub use keymap::{KEYMAP, RESERVED_KEYS, ShellAction, install_keymap};
pub use layout::{Layout, Visibility};
pub use registry::{Panel, RegistrationError, Registry, StatusItem};
pub use shell::{LayoutChanged, Shell, ShellFrame};
pub use state::{
    INITIAL_SIZE, LayoutState, NATIVE_MIN, NoUsableDisplay, PlacementAdjusted, PreferredSize,
    PreparedLayout, Rect, Region, RegionState, RejectedState, STATE_VERSION, StateError,
};

#[cfg(test)]
mod tests;

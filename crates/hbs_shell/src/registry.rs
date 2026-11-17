use crate::Region;
use gpui::{AnyView, App, Entity, Render, SharedString, Window};
use std::{fmt, rc::Rc};

pub(crate) type Factory = Box<dyn FnOnce(&mut Window, &mut App) -> AnyView>;
pub(crate) type MenuCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Opaque content, placed permanently in the region specified here.
pub struct Panel {
    pub(crate) id: SharedString,
    pub(crate) title: SharedString,
    pub(crate) region: Region,
    pub(crate) factory: Factory,
}
impl Panel {
    pub fn new<V: Render + 'static>(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        region: Region,
        make: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            region,
            factory: Box::new(move |w, cx| make(w, cx).into()),
        }
    }
}
pub struct StatusItem {
    pub(crate) id: SharedString,
    pub(crate) factory: Factory,
}
impl StatusItem {
    pub fn new<V: Render + 'static>(
        id: impl Into<SharedString>,
        make: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            factory: Box::new(move |w, cx| make(w, cx).into()),
        }
    }
}
pub(crate) struct MenuItem {
    pub label: SharedString,
    pub callback: MenuCallback,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationError {
    EmptyName,
    DuplicateId(SharedString),
    StatusCapacity,
}
impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => f.write_str("registration names must not be empty"),
            Self::DuplicateId(id) => write!(f, "duplicate registration ID: {id}"),
            Self::StatusCapacity => f.write_str("status row accepts at most 16 registered items"),
        }
    }
}
impl std::error::Error for RegistrationError {}

/// Filled before creating the root. No cross-panel lookup is exposed.
#[derive(Default)]
pub struct Registry {
    pub(crate) panels: Vec<Panel>,
    pub(crate) status: Vec<StatusItem>,
    pub(crate) menu: Vec<MenuItem>,
}
impl Registry {
    pub fn add_panel(&mut self, panel: Panel) -> Result<(), RegistrationError> {
        if panel.id.trim().is_empty() || panel.title.trim().is_empty() {
            return Err(RegistrationError::EmptyName);
        }
        if self.panels.iter().any(|p| p.id == panel.id) {
            return Err(RegistrationError::DuplicateId(panel.id));
        }
        self.panels.push(panel);
        Ok(())
    }
    pub fn add_status(&mut self, item: StatusItem) -> Result<(), RegistrationError> {
        if item.id.trim().is_empty() {
            return Err(RegistrationError::EmptyName);
        }
        if self.status.iter().any(|s| s.id == item.id) {
            return Err(RegistrationError::DuplicateId(item.id));
        }
        // A chrome row is intentionally bounded; large collections belong in a
        // panel using the kit's virtual list. Reject rather than truncate.
        if self.status.len() == 16 {
            return Err(RegistrationError::StatusCapacity);
        }
        self.status.push(item);
        Ok(())
    }
    pub fn add_menu(
        &mut self,
        label: impl Into<SharedString>,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Result<(), RegistrationError> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(RegistrationError::EmptyName);
        }
        self.menu.push(MenuItem {
            label,
            callback: Rc::new(callback),
        });
        Ok(())
    }
}

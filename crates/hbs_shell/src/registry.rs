use crate::{Command, Region, SHELL_COMMANDS};
use gpui::{AnyView, App, Entity, Pixels, Render, ScrollHandle, SharedString, Window};
use hbs_ui::scrollbar::{ScrollAxis, Scrollbar};
use std::{cell::Cell, fmt, rc::Rc};

pub(crate) type Factory = Box<dyn FnOnce(&mut Window, &mut App) -> AnyView>;
pub(crate) type MenuCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type ChooseMenuItem = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row supplied by the panel each time its More menu opens. A submenu reports the
/// chosen child index to the same callback as its parent.
pub struct PanelMenuItem {
    pub(crate) entry: hbs_ui::menu::MenuEntry,
    pub(crate) choose: ChoosePanelItem,
}
impl PanelMenuItem {
    pub fn new(
        entry: hbs_ui::menu::MenuEntry,
        choose: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            entry,
            choose: Rc::new(choose),
        }
    }
}

type ChoosePanelItem = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;
type MoreItems = Box<dyn Fn(&App) -> Vec<PanelMenuItem>>;
pub(crate) struct HeaderTools {
    pub view: AnyView,
    pub scroll: ScrollHandle,
    pub bar: Scrollbar,
    pub last_overflow: Rc<Cell<Pixels>>,
}

/// The panel owns and updates the subtitle and tools. The shell lays them out and owns Close.
#[derive(Default)]
pub struct PanelHeader {
    pub(crate) subtitle: Option<AnyView>,
    pub(crate) tools: Option<HeaderTools>,
    pub(crate) more: Option<MoreItems>,
}
impl PanelHeader {
    pub fn subtitle(mut self, view: impl Into<AnyView>) -> Self {
        self.subtitle = Some(view.into());
        self
    }
    pub fn tools(mut self, view: impl Into<AnyView>) -> Self {
        let scroll = ScrollHandle::new();
        self.tools = Some(HeaderTools {
            view: view.into(),
            bar: Scrollbar::new(ScrollAxis::Horizontal, scroll.clone()),
            scroll,
            last_overflow: Default::default(),
        });
        self
    }
    pub fn more(mut self, items: impl Fn(&App) -> Vec<PanelMenuItem> + 'static) -> Self {
        self.more = Some(Box::new(items));
        self
    }
}
pub(crate) type HeaderFactory = Box<dyn FnOnce(&mut Window, &mut App) -> PanelHeader>;

/// Opaque content, placed permanently in the region specified here.
pub struct Panel {
    pub(crate) id: SharedString,
    pub(crate) title: SharedString,
    pub(crate) titles: Option<(&'static str, &'static str)>,
    pub(crate) region: Region,
    pub(crate) header: Option<HeaderFactory>,
    pub(crate) icon: hbs_ui::icons::Icon,
    pub(crate) shortcut: Option<&'static str>,
    pub(crate) menu_group: Option<(hbs_ui::UiPhrase, &'static [&'static str])>,
    /// The regions earlier builds registered the panel in, in the order given (packages FX-AI,
    /// FX-UI3): a saved layout that names the panel as the active panel of one of them opens it
    /// there.
    pub(crate) formerly: Vec<Region>,
    pub(crate) factory: Factory,
}
impl Panel {
    /// The status switch for this panel. The supplied key is a label for an existing binding.
    pub fn dock_icon(mut self, icon: hbs_ui::icons::Icon, shortcut: Option<&'static str>) -> Self {
        self.icon = icon;
        self.shortcut = shortcut;
        self
    }
    /// Creates the panel-owned header parts after the body exists. Center panels opt in
    /// to a header below the document strip. Other regions always have a header.
    pub fn header(
        mut self,
        make: impl FnOnce(&mut Window, &mut App) -> PanelHeader + 'static,
    ) -> Self {
        self.header = Some(Box::new(make));
        self
    }
    /// Reuses a title menu in this panel’s header, including its availability.
    pub fn header_menu(mut self, group: hbs_ui::UiPhrase) -> Self {
        self.menu_group = Some((group, &[]));
        self
    }
    /// Shares a title-bar menu's live commands in the panel's own order.
    pub fn header_menu_commands(
        mut self,
        group: hbs_ui::UiPhrase,
        commands: &'static [&'static str],
    ) -> Self {
        self.menu_group = Some((group, commands));
        self
    }

    /// The panel used to be registered in `region` (package FX-AI, `hbs_shell.md` "옛 자리에
    /// 등록된 패널"). When the saved layout that starts the shell names this panel as the active
    /// panel of `region`, and not of its own region, the panel is placed in `region` for that
    /// run, as the saved layout had it: no hidden move of a place the person saw. Otherwise it
    /// is in its own region. The place is chosen once, when the shell is made; there is still no
    /// API that moves a panel later. A panel that moved more than once is given each former
    /// region (package FX-UI3: the review, in the right region, then the auxiliary region, now
    /// the center); the first of them, in the order given, whose active panel the saved layout
    /// says it is, is its place.
    pub fn formerly_in(mut self, region: Region) -> Self {
        if !self.formerly.contains(&region) {
            self.formerly.push(region);
        }
        self
    }
    /// The region the panel is placed in for a shell started from `state`.
    pub(crate) fn placed(&self, state: &crate::LayoutState) -> Region {
        let names = |region: Region| {
            state.regions[region.index()].active_panel.as_deref() == Some(self.id.as_ref())
        };
        if names(self.region) {
            return self.region;
        }
        self.formerly
            .iter()
            .copied()
            .find(|old| *old != self.region && names(*old))
            .unwrap_or(self.region)
    }
    /// A product panel supplies both display titles. The registration id is stable.
    pub fn localized<V: Render + 'static>(
        id: impl Into<SharedString>,
        english: &'static str,
        korean: &'static str,
        region: Region,
        make: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Self {
        Self {
            titles: Some((english, korean)),
            ..Self::new(id, english, region, make)
        }
    }
    pub fn new<V: Render + 'static>(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        region: Region,
        make: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            titles: None,
            region,
            formerly: Vec::new(),
            icon: hbs_ui::icons::Icon::Square,
            shortcut: None,
            menu_group: None,
            header: None,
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
pub(crate) enum MenuAction {
    Run(MenuCallback),
    Group(Vec<MenuItem>),
    Choices {
        labels: Rc<dyn Fn() -> Vec<SharedString>>,
        choose: ChooseMenuItem,
    },
}
pub(crate) struct MenuItem {
    pub separator_after: bool,
    pub english: Option<SharedString>,
    pub label: SharedString,
    /// The command the entry runs, whose reason disables it while it cannot run.
    pub command: Option<SharedString>,
    pub action: MenuAction,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationError {
    EmptyName,
    DuplicateId(SharedString),
    StatusCapacity,
    /// A command title that is empty, only white space, or holds a line break (contract 46).
    InvalidTitle,
    /// The command `id` is bound to a shell key that a registered command is bound to already
    /// (`Command::bound_to`, package FU-GB): one key runs one command.
    DuplicateKey(SharedString),
}
impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => f.write_str("registration names must not be empty"),
            Self::DuplicateId(id) => write!(f, "duplicate registration ID: {id}"),
            Self::StatusCapacity => f.write_str("status row accepts at most 16 registered items"),
            Self::InvalidTitle => {
                f.write_str("command titles must be one line that is not empty or blank")
            }
            Self::DuplicateKey(id) => {
                write!(f, "shell key already bound to another command: {id}")
            }
        }
    }
}
impl std::error::Error for RegistrationError {}
impl RegistrationError {
    /// The refusal in `lang`, as the screen shows it (the `Display` text is the English one, for
    /// logs; the device of FX-UI1b lists a `Display` shown on screen).
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::EmptyName => lang
                .label(
                    "registration names must not be empty",
                    "등록 이름이 비어 있으면 안 됨",
                )
                .into(),
            Self::DuplicateId(id) => hbs_ui::ui_format!(
                lang,
                "duplicate registration ID: {id}",
                "등록 식별이 겹침: {id}"
            ),
            Self::StatusCapacity => lang
                .label(
                    "status row accepts at most 16 registered items",
                    "상태 표시줄에는 등록 항목을 16개까지 둘 수 있음",
                )
                .into(),
            Self::InvalidTitle => lang
                .label(
                    "command titles must be one line that is not empty or blank",
                    "명령 제목은 비지 않은 한 줄이어야 함",
                )
                .into(),
            Self::DuplicateKey(id) => hbs_ui::ui_format!(
                lang,
                "shell key already bound to another command: {id}",
                "셸 키가 이미 다른 명령에 묶임: {id}"
            ),
        }
    }
}

/// Filled before creating the root. No cross-panel lookup is exposed.
#[derive(Default)]
pub struct Registry {
    pub(crate) panels: Vec<Panel>,
    pub(crate) status: Vec<StatusItem>,
    pub(crate) menu: Vec<MenuItem>,
    pub(crate) menu_groups: Vec<(hbs_ui::UiPhrase, usize)>,
    pub(crate) commands: Vec<Command>,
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
    pub fn begin_menu_group(&mut self, title: hbs_ui::UiPhrase) {
        self.menu_groups.push((title, self.menu.len()));
    }
    /// Draws a section divider beneath the last item without inserting a keyboard stop.
    pub fn end_menu_section(&mut self) {
        if let Some(item) = self.menu.last_mut() {
            item.separator_after = true;
        }
    }
    /// Registers a submenu of command entries. Its choices keep their own availability.
    pub fn add_submenu(
        &mut self,
        title: hbs_ui::UiPhrase,
        populate: impl FnOnce(&mut Self) -> Result<(), RegistrationError>,
    ) -> Result<(), RegistrationError> {
        let start = self.menu.len();
        populate(self)?;
        let items = self.menu.split_off(start);
        self.menu.push(MenuItem {
            separator_after: false,
            english: Some(title.english.into()),
            label: title.korean.into(),
            command: None,
            action: MenuAction::Group(items),
        });
        Ok(())
    }
    pub fn add_choice_menu(
        &mut self,
        title: hbs_ui::UiPhrase,
        command: &'static str,
        labels: impl Fn() -> Vec<SharedString> + 'static,
        choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) {
        self.menu.push(MenuItem {
            separator_after: false,
            english: Some(title.english.into()),
            label: title.korean.into(),
            command: Some(command.into()),
            action: MenuAction::Choices {
                labels: Rc::new(labels),
                choose: Rc::new(choose),
            },
        });
    }
    pub fn add_menu(
        &mut self,
        label: impl Into<SharedString>,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Result<(), RegistrationError> {
        self.add_menu_labels(None, label.into(), None, callback)
    }
    pub fn add_translated_menu(
        &mut self,
        english: &'static str,
        korean: &'static str,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Result<(), RegistrationError> {
        self.add_menu_labels(Some(english.into()), korean.into(), None, callback)
    }
    /// A menu entry in both languages that does what the command `command` does (the
    /// callback runs it): while that command cannot run, the entry is shown disabled with
    /// its reason, as the palette shows it (`ux.md` 3, FR-UXA-18). The command is looked up
    /// when the menu's entries are made, so it may be registered after the entry.
    pub fn add_command_menu(
        &mut self,
        english: &'static str,
        korean: &'static str,
        command: &'static str,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Result<(), RegistrationError> {
        self.add_menu_labels(
            Some(english.into()),
            korean.into(),
            Some(command.into()),
            callback,
        )
    }
    fn add_menu_labels(
        &mut self,
        english: Option<SharedString>,
        label: SharedString,
        command: Option<SharedString>,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Result<(), RegistrationError> {
        if label.trim().is_empty() || english.as_ref().is_some_and(|s| s.trim().is_empty()) {
            return Err(RegistrationError::EmptyName);
        }
        self.menu.push(MenuItem {
            separator_after: false,
            english,
            label,
            command,
            action: MenuAction::Run(Rc::new(callback)),
        });
        Ok(())
    }
    /// Adds a command of the palette (contract 46). Checked in this order: an id that is
    /// empty or only white space is `EmptyName`; a title that is empty, only white space or
    /// holds a line break (CR or LF) is `InvalidTitle`; an id that is registered already or is
    /// the id of one of the four shell commands (`SHELL_COMMANDS`) is `DuplicateId`; a command
    /// bound to a shell key a registered command is bound to already (`Command::bound_to`,
    /// package FU-GB) is `DuplicateKey`. The palette lists registered commands in this order,
    /// before the shell's. Register only commands that work (`ux.md` 2.1.2).
    pub fn add_command(&mut self, command: Command) -> Result<(), RegistrationError> {
        if command.id.trim().is_empty() {
            return Err(RegistrationError::EmptyName);
        }
        if command.title.trim().is_empty() || command.title.contains(['\r', '\n']) {
            return Err(RegistrationError::InvalidTitle);
        }
        if SHELL_COMMANDS
            .iter()
            .any(|(id, _, _)| *id == command.id.as_ref())
            || self.commands.iter().any(|c| c.id == command.id)
        {
            return Err(RegistrationError::DuplicateId(command.id));
        }
        if command.bound.is_some() && self.commands.iter().any(|c| c.bound == command.bound) {
            return Err(RegistrationError::DuplicateKey(command.id));
        }
        self.commands.push(command);
        Ok(())
    }
}

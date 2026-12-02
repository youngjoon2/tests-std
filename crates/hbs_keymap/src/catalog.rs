//! The catalog: every action the app can bind, the default bindings, and the locked binding that
//! no file reaches (`hbs_keymap.md` 5, 6 and 12). The assembly builds it once at start from the
//! declarations of the crates that own the actions; a catalog that breaks a rule is a defect of
//! the code and the start fails (`hbstudio.md`, KEY-C section).

use crate::action::{ActionDecl, ActionId};
use crate::context::KeyContext;
use crate::table::Binding;

/// The keys of the locked binding (ADR 0065, J126 4): the make-safe key. No row of the key file
/// can remove it, move it, give it to another action, use it at any place of a sequence, or add
/// a second key to its action.
pub const LOCKED_KEYS: &str = "ctrl-shift-f12";

/// The action of the locked binding: the shell's make-safe action, which the app handles as one
/// app-wide action in both windows (`hbs_shell.md`, stage 4 safety control).
pub const LOCKED_ACTION: &str = "shell.safety.make_safe";

/// The contexts of the locked binding: both windows.
pub const LOCKED_CONTEXTS: [KeyContext; 2] = [KeyContext::Shell, KeyContext::Settings];

/// Where a binding of the effective table comes from (`hbs_keymap.md` 9.2). The key editor shows
/// it in its source column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BindingSource {
    /// A default binding the user layer did not remove.
    Default,
    /// A `bind` row of the key file.
    User,
    /// The locked binding.
    Locked,
    /// A default binding that no row can remove (a confirmation's Escape, J126 2).
    Fixed,
}

impl BindingSource {
    pub const ALL: [BindingSource; 4] = [
        BindingSource::Default,
        BindingSource::User,
        BindingSource::Locked,
        BindingSource::Fixed,
    ];

    /// The fixed spelling (`default`, `user`, `locked`, `fixed`).
    pub fn as_str(self) -> &'static str {
        match self {
            BindingSource::Default => "default",
            BindingSource::User => "user",
            BindingSource::Locked => "locked",
            BindingSource::Fixed => "fixed",
        }
    }

    /// The source spelled `text`. `None` for any other word.
    pub fn from_spelling(text: &str) -> Option<BindingSource> {
        BindingSource::ALL
            .into_iter()
            .find(|source| source.as_str() == text)
    }
}

/// One default binding as its owner declares it: the keys as written in the owner's table
/// (`shift-alt-a` is read to its canonical `shift-alt-a`, `Ctrl+Shift+P` is not a spelling).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultDecl {
    pub keys: String,
    pub action: ActionId,
    pub context: KeyContext,
    /// A fixed binding: shown with the source `fixed`; no `unbind` row removes it.
    pub fixed: bool,
}

/// The checked actions and default bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    actions: Vec<ActionDecl>,
    defaults: Vec<Binding>,
}

impl Catalog {
    /// Checks the declarations (`hbs_keymap.md` 5.3) and keeps them in the order given: the
    /// default bindings are registered in this order. Skeleton:
    /// `Err(CatalogError::NotInThisStage)` until package KEY-N1.
    pub fn new(
        actions: Vec<ActionDecl>,
        defaults: Vec<DefaultDecl>,
    ) -> Result<Catalog, CatalogError> {
        let _ = (actions, defaults);
        Err(CatalogError::NotInThisStage)
    }

    pub fn actions(&self) -> &[ActionDecl] {
        &self.actions
    }

    /// The default bindings, each with the source `default` or `fixed`, in the declared order.
    pub fn defaults(&self) -> &[Binding] {
        &self.defaults
    }

    /// The action with this id.
    pub fn action(&self, id: &str) -> Option<&ActionDecl> {
        self.actions.iter().find(|action| action.id.as_str() == id)
    }
}

/// Why the declarations are not a catalog (`hbs_keymap.md` 5.3). Every one is a defect of the
/// declaring code, found by its tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogError {
    /// Two actions have one id.
    DuplicateAction(ActionId),
    /// An action declares no context.
    NoContext(ActionId),
    /// An action's `shows_key_of` names no action of the catalog.
    ShowsUnknown { action: ActionId, shows: ActionId },
    /// [`LOCKED_ACTION`] is missing, or it is not declared with [`LOCKED_CONTEXTS`], the policy
    /// `NoKey` and `passes_composition`.
    LockedAction,
    /// The keys of a default binding are no key sequence.
    DefaultKeys {
        keys: String,
        error: crate::keys::KeyError,
    },
    /// A default binding names no action of the catalog.
    DefaultUnknownAction { keys: String, action: ActionId },
    /// A default binding's context is not one its action declares.
    DefaultContext {
        keys: String,
        action: ActionId,
        context: KeyContext,
    },
    /// A non-fixed default binding of an action whose policy is `NoKey`.
    DefaultForNoKey { keys: String, action: ActionId },
    /// A default binding uses [`LOCKED_KEYS`] at some place of its sequence.
    DefaultLockedKey { keys: String, action: ActionId },
    /// Two default bindings have the same keys in the same context.
    DuplicateDefault { keys: String, context: KeyContext },
    /// Skeleton: package KEY-N1 fills [`Catalog::new`] and removes this variant.
    NotInThisStage,
}

//! The catalog: every action the app can bind, the default bindings, and the locked binding that
//! no file reaches (`hbs_keymap.md` 5, 6 and 12). The assembly builds it once at start from the
//! declarations of the crates that own the actions; a catalog that breaks a rule is a defect of
//! the code and the start fails (`hbstudio.md`, KEY-C section).

use std::collections::{BTreeMap, BTreeSet};

use crate::action::{ActionDecl, ActionId, KeyPolicy};
use crate::context::KeyContext;
use crate::keys::{KeySequence, LOCKED_STROKE};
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
    /// The locked bindings, one per context of [`LOCKED_CONTEXTS`] in that order, with the id
    /// of the declared make-safe action. The effective table adds them last.
    locked: Vec<Binding>,
    /// The place of each action in `actions`, by id.
    index: BTreeMap<String, usize>,
}

impl Catalog {
    /// Checks the declarations (`hbs_keymap.md` 5.3) and keeps them in the order given: the
    /// default bindings are registered in this order.
    ///
    /// The rules are checked in the order of the table of 5.3, each over all declarations
    /// before the next: the action rules over the actions in the order given, then each
    /// default binding in the order given against the default rules in the table's order. The
    /// first broken rule is the error. A default's keys are read with
    /// [`KeySequence::parse`], so `Ctrl+Shift+P` is no spelling and `shift-ctrl-p` is the
    /// canonical `ctrl-shift-p`; two defaults are the same keys when their sequences are equal.
    pub fn new(
        actions: Vec<ActionDecl>,
        defaults: Vec<DefaultDecl>,
    ) -> Result<Catalog, CatalogError> {
        let mut index = BTreeMap::new();
        for (at, action) in actions.iter().enumerate() {
            if index.insert(action.id.as_str().to_owned(), at).is_some() {
                return Err(CatalogError::DuplicateAction(action.id.clone()));
            }
        }
        if let Some(action) = actions.iter().find(|action| action.contexts.is_empty()) {
            return Err(CatalogError::NoContext(action.id.clone()));
        }
        for action in &actions {
            for (at, context) in action.contexts.iter().enumerate() {
                if action
                    .contexts
                    .iter()
                    .take(at)
                    .any(|before| before == context)
                {
                    return Err(CatalogError::DuplicateContext {
                        action: action.id.clone(),
                        context: *context,
                    });
                }
            }
        }
        for action in &actions {
            if let Some(shows) = &action.shows_key_of
                && !index.contains_key(shows.as_str())
            {
                return Err(CatalogError::ShowsUnknown {
                    action: action.id.clone(),
                    shows: shows.clone(),
                });
            }
        }
        let Some(safe) = index
            .get(LOCKED_ACTION)
            .and_then(|&at| actions.get(at))
            .filter(|action| {
                action.contexts == LOCKED_CONTEXTS
                    && action.policy == KeyPolicy::NoKey
                    && action.passes_composition
            })
        else {
            return Err(CatalogError::LockedAction);
        };
        let locked = LOCKED_CONTEXTS
            .iter()
            .map(|&context| Binding {
                keys: KeySequence::locked(),
                action: safe.id.clone(),
                context,
                source: BindingSource::Locked,
            })
            .collect();

        let mut bindings = Vec::with_capacity(defaults.len());
        let mut seen = BTreeSet::new();
        for decl in defaults {
            let DefaultDecl {
                keys: written,
                action: id,
                context,
                fixed,
            } = decl;
            let keys = match KeySequence::parse(&written) {
                Ok(keys) => keys,
                Err(error) => {
                    return Err(CatalogError::DefaultKeys {
                        keys: written,
                        error,
                    });
                }
            };
            let Some(action) = index.get(id.as_str()).and_then(|&at| actions.get(at)) else {
                return Err(CatalogError::DefaultUnknownAction {
                    keys: written,
                    action: id,
                });
            };
            if !action.contexts.contains(&context) {
                return Err(CatalogError::DefaultContext {
                    keys: written,
                    action: id,
                    context,
                });
            }
            // A `no-key` action has no default binding but a confirmation's fixed cancel key, the
            // one keystroke `escape` (J126 1 and 2); the make-safe action not even that (J126 4).
            let cancel =
                fixed && action.id.as_str() != LOCKED_ACTION && keys.canonical() == "escape";
            if action.policy == KeyPolicy::NoKey && !cancel {
                return Err(CatalogError::DefaultForNoKey {
                    keys: written,
                    action: id,
                });
            }
            if keys.uses(&LOCKED_STROKE) {
                return Err(CatalogError::DefaultLockedKey {
                    keys: written,
                    action: id,
                });
            }
            if !seen.insert((keys.clone(), context)) {
                return Err(CatalogError::DuplicateDefault {
                    keys: written,
                    context,
                });
            }
            bindings.push(Binding {
                keys,
                action: id,
                context,
                source: if fixed {
                    BindingSource::Fixed
                } else {
                    BindingSource::Default
                },
            });
        }
        Ok(Catalog {
            actions,
            defaults: bindings,
            locked,
            index,
        })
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
        self.index.get(id).and_then(|&at| self.actions.get(at))
    }

    /// The locked bindings, [`LOCKED_KEYS`] to [`LOCKED_ACTION`] in each of [`LOCKED_CONTEXTS`].
    pub(crate) fn locked(&self) -> &[Binding] {
        &self.locked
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
    /// An action declares one context twice (KEY-N1 fix round 1, J140): a row without
    /// `context` would bind it twice there.
    DuplicateContext {
        action: ActionId,
        context: KeyContext,
    },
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
    /// A default binding of an action whose policy is `NoKey`, other than a fixed binding of the
    /// one keystroke `escape` (a confirmation's cancel, J126 1 and 2). For [`LOCKED_ACTION`]
    /// every default binding: its only key is the locked binding (J126 4).
    DefaultForNoKey { keys: String, action: ActionId },
    /// A default binding uses [`LOCKED_KEYS`] at some place of its sequence.
    DefaultLockedKey { keys: String, action: ActionId },
    /// Two default bindings have the same keys in the same context.
    DuplicateDefault { keys: String, context: KeyContext },
}

//! What the lines of a scope hold, in their order (description document, 4.13): the settings
//! a later energizing line needs (`energize-unset`), the state pairs and handles a scope takes
//! and leaves (`left-held`), and the handles a `stop` or a `start` meets (`stop-without-start`,
//! `start-duplicate`).
//!
//! The binder walks every line once, in the order a run reaches it when nothing fails (the
//! branches after a failure are not looked at): the file `setup`, then each test from the state
//! the file `setup` left (its `setup`, body and `teardown`), then the file `teardown` from that
//! same state. So a test sees what the file `setup` holds, and what a test does is no other
//! test's and not the file's.

use hbs_schema::Name;
use hbs_text::ByteRange;

use crate::node::SlotId;

/// The scope a holding belongs to: what is left held when it ends is `left-held`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    /// The file scope: its `setup` and `teardown`.
    File,
    /// One test: its `setup`, body and `teardown`.
    Test,
    /// One expansion of a group: a group must stop the handles it starts (design 6.7). The
    /// state pairs it takes are its caller's.
    Group(usize),
}

/// A state pair (`Verb::pair`) of a role that a verb other than the role's safe verb took.
#[derive(Clone, Debug)]
struct Holding {
    role: Name,
    pair: Name,
    /// The input file and the `ROLE.VERB` of the line that took it.
    file: usize,
    range: ByteRange,
    owner: Owner,
}

/// A handle a `start` named.
#[derive(Clone, Debug)]
struct Handle {
    slot: SlotId,
    held: bool,
    /// The role and the session declaration of a session's handle (contract change P3-C1):
    /// what `max_live` counts. `None` for a stream's.
    session: Option<(Name, Name)>,
    /// The input file and the handle name of the `start` line.
    file: usize,
    range: ByteRange,
    owner: Owner,
}

/// The state of the lines walked so far.
#[derive(Clone, Debug)]
pub(crate) struct LineWalk {
    holdings: Vec<Holding>,
    handles: Vec<Handle>,
    /// The roles a setting line (an action of effect `setpoint`) came before.
    set: Vec<Name>,
    /// The scope the state pairs taken now belong to.
    pub(crate) scope: Owner,
    /// The scope the handles started now belong to: the scope, or a group's expansion.
    pub(crate) starter: Owner,
}

impl LineWalk {
    pub(crate) fn new(scope: Owner) -> LineWalk {
        LineWalk {
            holdings: Vec::new(),
            handles: Vec::new(),
            set: Vec::new(),
            scope,
            starter: scope,
        }
    }

    /// The same state as the start of a scope of `scope`.
    pub(crate) fn entering(&self, scope: Owner) -> LineWalk {
        LineWalk {
            scope,
            starter: scope,
            ..self.clone()
        }
    }

    /// A setting line of `role` came.
    pub(crate) fn setting(&mut self, role: &Name) {
        if !self.set.contains(role) {
            self.set.push(role.clone());
        }
    }

    /// Whether a setting line of `role` came before.
    pub(crate) fn is_set(&self, role: &Name) -> bool {
        self.set.contains(role)
    }

    /// The line at `range` of file `file` takes the pair `pair` of `role`. A pair already held
    /// stays the holding of the line that took it first.
    pub(crate) fn take(&mut self, role: &Name, pair: &Name, file: usize, range: ByteRange) {
        let held = self
            .holdings
            .iter()
            .any(|holding| holding.role == *role && holding.pair == *pair);
        if !held {
            self.holdings.push(Holding {
                role: role.clone(),
                pair: pair.clone(),
                file,
                range,
                owner: self.scope,
            });
        }
    }

    /// The role's safe verb of the pair `pair` came: the pair is no longer held.
    pub(crate) fn release(&mut self, role: &Name, pair: &Name) {
        self.holdings
            .retain(|holding| !(holding.role == *role && holding.pair == *pair));
    }

    /// A `start` named the handle `slot` at `range` of file `file`.
    pub(crate) fn start(&mut self, slot: SlotId, file: usize, range: ByteRange) {
        self.handles.push(Handle {
            slot,
            held: true,
            session: None,
            file,
            range,
            owner: self.starter,
        });
    }

    /// A session's `start` named the handle `slot` at `range` of file `file`: a session of the
    /// declaration `session` on the role `role`.
    pub(crate) fn start_session(
        &mut self,
        slot: SlotId,
        file: usize,
        range: ByteRange,
        role: Name,
        session: Name,
    ) {
        self.handles.push(Handle {
            slot,
            held: true,
            session: Some((role, session)),
            file,
            range,
            owner: self.starter,
        });
    }

    /// How many handles of the session declaration `session` on the role `role` are held: what
    /// `session-max-live` holds against the declaration's `max_live`.
    pub(crate) fn live(&self, role: &Name, session: &Name) -> usize {
        self.handles
            .iter()
            .filter(|handle| {
                handle.held
                    && handle
                        .session
                        .as_ref()
                        .is_some_and(|(of, name)| of == role && name == session)
            })
            .count()
    }

    /// Whether the handle `slot` is held: started and not stopped.
    pub(crate) fn held(&self, slot: SlotId) -> bool {
        self.handles
            .iter()
            .any(|handle| handle.slot == slot && handle.held)
    }

    /// A `stop` of the handle `slot` came.
    pub(crate) fn stop(&mut self, slot: SlotId) {
        for handle in &mut self.handles {
            if handle.slot == slot {
                handle.held = false;
            }
        }
    }

    /// What `owner` still holds, taken out: the file and range of each line that took it, the
    /// state pairs in the order they were taken, then the handles in the order they were
    /// started.
    pub(crate) fn left(&mut self, owner: Owner) -> Vec<(usize, ByteRange)> {
        let mut left: Vec<(usize, ByteRange)> = self
            .holdings
            .iter()
            .filter(|holding| holding.owner == owner)
            .map(|holding| (holding.file, holding.range))
            .collect();
        self.holdings.retain(|holding| holding.owner != owner);
        for handle in &mut self.handles {
            if handle.owner == owner && handle.held {
                left.push((handle.file, handle.range));
                handle.held = false;
            }
        }
        left
    }
}

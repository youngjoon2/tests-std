//! One shared project selection and revision-bound external-reference lookup.
//! Document traversal runs on GPUI's background executor; only completed values
//! are published on the foreground. No window, timer, IO, or view dependency.

use crate::revision::{Freshness, RevisionStamp};
use gpui::{Context, Task};
use hbs_doc::{Document, ExternalReference, LookupError, RowId, RowLookup, SlotKey};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionTarget {
    Row(RowId),
    Slot(SlotKey),
    TestCase(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// The target has not yet been checked against this revision.
    Checking,
    Present,
    /// Retains the original target; never substitutes a nearby row or slot.
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionSnapshot {
    /// The document/editor in which this target was selected. In particular,
    /// row IDs never migrate into a new Editor after reload.
    pub origin: RevisionStamp,
    /// The revision against which presence is reported (or being checked).
    pub stamp: RevisionStamp,
    pub target: SelectionTarget,
    pub presence: Presence,
}

/// Already decoded external values, with exactly hbs_doc's lookup semantics.
/// There is no line-number convention, alias inference, or string normalization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedReference {
    pub tc: String,
    pub sequence: String,
    pub command: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationSnapshot {
    pub stamp: RevisionStamp,
    pub current_stamp: RevisionStamp,
    pub reference: OwnedReference,
    pub pending: bool,
    /// Preserves all four normal outcomes and every typed uncertainty. A result
    /// arriving after an edit stays available, but cannot change the selection.
    pub result: Option<Arc<Result<RowLookup, LookupError>>>,
}

impl NavigationSnapshot {
    pub fn freshness(&self) -> Freshness {
        self.stamp.freshness(&self.current_stamp)
    }
}

#[derive(Default)]
pub struct SelectionModel {
    selection: Option<SelectionSnapshot>,
    navigation: Option<NavigationSnapshot>,
    presence_token: Option<Arc<()>>,
    navigation_token: Option<Arc<()>>,
    navigation_may_select: bool,
    presence_task: Option<Task<()>>,
    navigation_task: Option<Task<()>>,
    #[cfg(test)]
    pub(crate) pause_presence: Option<futures::channel::oneshot::Receiver<()>>,
    #[cfg(test)]
    pub(crate) pause_navigation: Option<futures::channel::oneshot::Receiver<()>>,
}

impl SelectionModel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn selection(&self) -> Option<&SelectionSnapshot> {
        self.selection.as_ref()
    }

    /// Preserve the last checked selection and its original stamp when this source
    /// has no current CSV. Cancel pending checks/navigation, without inventing absence.
    /// Authoring consumers must inspect their snapshot's plan state before using it.
    pub fn suspend_document(
        &mut self,
        document: &crate::revision::DocumentId,
        cx: &mut Context<Self>,
    ) {
        if self
            .selection
            .as_ref()
            .is_some_and(|s| s.stamp.document_id() == document)
        {
            self.presence_token = None;
            self.presence_task = None;
        }
        if self
            .navigation
            .as_ref()
            .is_some_and(|n| n.current_stamp.document_id() == document)
        {
            self.navigation_token = None;
            self.navigation_task = None;
            self.navigation_may_select = false;
            if let Some(navigation) = &mut self.navigation {
                navigation.pending = false;
            }
        }
        cx.notify();
    }

    pub fn navigation(&self) -> Option<&NavigationSnapshot> {
        self.navigation.as_ref()
    }

    /// `stamp` and `document` must be the same published document snapshot.
    /// A newer explicit selection prevents a pending lookup from moving it.
    pub fn select(
        &mut self,
        stamp: RevisionStamp,
        document: Arc<Document>,
        target: SelectionTarget,
        cx: &mut Context<Self>,
    ) {
        self.navigation_may_select = false;
        self.selection = Some(SelectionSnapshot {
            origin: stamp.clone(),
            stamp,
            target,
            presence: Presence::Checking,
        });
        self.check_presence(document, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.navigation_may_select = false;
        self.presence_token = None;
        self.presence_task = None;
        if self.selection.take().is_some() {
            cx.notify();
        }
    }

    /// Call when a document publishes a new revision or Editor. Other documents
    /// do not disturb the shared selection. Reload cannot rebind an old row ID.
    pub fn refresh(
        &mut self,
        stamp: RevisionStamp,
        document: Arc<Document>,
        cx: &mut Context<Self>,
    ) {
        let mut navigation_changed = false;
        if let Some(navigation) = &mut self.navigation
            && navigation.current_stamp.document_id() == stamp.document_id()
            && navigation.current_stamp != stamp
        {
            navigation.current_stamp = stamp.clone();
            navigation_changed = true;
        }
        if let Some(selection) = &mut self.selection
            && selection.stamp.document_id() == stamp.document_id()
            && selection.stamp != stamp
        {
            selection.stamp = stamp;
            self.check_presence(document, cx);
        } else if navigation_changed {
            cx.notify();
        }
    }

    /// Resolves on the background executor. Only an exact row or a known slot
    /// changes selection. Ambiguity, absence, and uncertainty remain explicit.
    pub fn navigate(
        &mut self,
        stamp: RevisionStamp,
        document: Arc<Document>,
        reference: OwnedReference,
        cx: &mut Context<Self>,
    ) {
        let token = Arc::new(());
        self.navigation_token = Some(token.clone());
        self.navigation_may_select = true;
        self.navigation = Some(NavigationSnapshot {
            current_stamp: stamp.clone(),
            stamp,
            reference: reference.clone(),
            pending: true,
            result: None,
        });
        #[cfg(test)]
        let pause = self.pause_navigation.take();
        let calculation = cx.background_executor().spawn(async move {
            #[cfg(test)]
            if let Some(pause) = pause {
                let _ = pause.await;
            }
            document.lookup(ExternalReference {
                tc: &reference.tc,
                sequence: &reference.sequence,
                command: reference.command.as_deref(),
            })
        });
        self.navigation_task = Some(cx.spawn(async move |this, cx| {
            let result = calculation.await;
            // Entity destruction intentionally discards this completed value.
            let _ = this.update(cx, |this, cx| this.finish_navigation(token, result, cx));
        }));
        cx.notify();
    }

    fn finish_navigation(
        &mut self,
        token: Arc<()>,
        result: Result<RowLookup, LookupError>,
        cx: &mut Context<Self>,
    ) {
        if !self
            .navigation_token
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, &token))
        {
            return;
        }
        let Some(navigation) = &mut self.navigation else {
            return;
        };
        let target = match &result {
            Ok(RowLookup::Exact { row, .. }) => Some(SelectionTarget::Row(*row)),
            Ok(RowLookup::SlotOnly { slot, .. }) => Some(SelectionTarget::Slot(*slot)),
            Ok(RowLookup::Ambiguous { .. } | RowLookup::NotFound) | Err(_) => None,
        };
        if self.navigation_may_select
            && navigation.freshness() == Freshness::Current
            && let Some(target) = target
        {
            self.presence_token = None;
            self.presence_task = None;
            self.selection = Some(SelectionSnapshot {
                origin: navigation.stamp.clone(),
                stamp: navigation.stamp.clone(),
                target,
                presence: Presence::Present,
            });
        }
        navigation.pending = false;
        navigation.result = Some(Arc::new(result));
        cx.notify();
    }

    fn check_presence(&mut self, document: Arc<Document>, cx: &mut Context<Self>) {
        self.presence_task = None;
        let token = Arc::new(());
        self.presence_token = Some(token.clone());
        let Some(selection) = &mut self.selection else {
            return;
        };
        if let SelectionTarget::Row(row) = selection.target {
            // Document::row is indexed. A new Editor owns a distinct row-ID space.
            selection.presence = if selection.origin.editor_id() == selection.stamp.editor_id()
                && document.row(row).is_some()
            {
                Presence::Present
            } else {
                Presence::Missing
            };
        } else {
            selection.presence = Presence::Checking;
            let target = selection.target;
            #[cfg(test)]
            let pause = self.pause_presence.take();
            let calculation = cx.background_executor().spawn(async move {
                #[cfg(test)]
                if let Some(pause) = pause {
                    let _ = pause.await;
                }
                structural_presence(&document, target)
            });
            self.presence_task = Some(cx.spawn(async move |this, cx| {
                let presence = calculation.await;
                // A dropped entity needs no further presentation update.
                let _ = this.update(cx, |this, cx| {
                    if this
                        .presence_token
                        .as_ref()
                        .is_some_and(|current| Arc::ptr_eq(current, &token))
                        && let Some(selection) = &mut this.selection
                    {
                        selection.presence = presence;
                        cx.notify();
                    }
                });
            }));
        }
        cx.notify();
    }
}

/// Called only from the background executor; structural indexes are file-order
/// vectors, so looking for a TC or slot can traverse the complete document.
fn structural_presence(document: &Document, target: SelectionTarget) -> Presence {
    let present = match target {
        SelectionTarget::Row(row) => document.row(row).is_some(),
        SelectionTarget::Slot(key) => document.test_cases().iter().any(|tc| {
            tc.number == key.tc && tc.slots.iter().any(|slot| slot.sequence == key.sequence)
        }),
        SelectionTarget::TestCase(number) => {
            document.test_cases().iter().any(|tc| tc.number == number)
        }
    };
    if present {
        Presence::Present
    } else {
        Presence::Missing
    }
}

#[cfg(test)]
mod tests;

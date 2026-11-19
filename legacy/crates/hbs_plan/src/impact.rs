//! Edit-session snapshots prevent document-local RowId collisions across editors.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use hbs_catalog::Catalog;
use hbs_doc::{
    DiffApplyError, Document, DocumentDiff, Edit, EditError, EditOutcome, Editor, RowId,
};

use crate::relations::{determined, relations_for_plan};
use crate::{
    Basis, DirectWait, EventId, Fact, Issue, Outcome, Plan, PlannedRow, Reason, Relations, RowKind,
    Rule, SlotKey, TimeSource, calculate,
};

/// Owns the actual document editor, so a token cannot be attached to reparsed IDs.
/// Read-only access is intentional: replacing the Editor would break correspondence.
pub struct EditSession {
    editor: Editor,
    identity: Arc<()>,
}

impl EditSession {
    /// A clone of a live Editor's document preserves existing RowIds for a preview.
    /// Apply preview edits only to this new session, never to the live Editor's history.
    pub fn new(document: Document) -> Self {
        Self::from_editor(Editor::new(document))
    }

    pub fn from_editor(editor: Editor) -> Self {
        Self {
            editor,
            identity: Arc::new(()),
        }
    }

    pub fn editor(&self) -> &Editor {
        &self.editor
    }
    pub fn apply(&mut self, edits: &[Edit]) -> Result<EditOutcome, EditError> {
        self.editor.apply(edits)
    }
    pub fn apply_diff(
        &mut self,
        diff: &DocumentDiff,
        selected: &[usize],
    ) -> Result<EditOutcome, DiffApplyError> {
        self.editor.apply_diff(diff, selected)
    }
    pub fn undo(&mut self) -> Result<EditOutcome, EditError> {
        self.editor.undo()
    }
    pub fn redo(&mut self) -> Result<EditOutcome, EditError> {
        self.editor.redo()
    }

    pub fn snapshot(&self, catalog: Option<&Catalog>) -> EditSnapshot {
        let plan = calculate(self.editor.document(), catalog);
        let relations = relations_for_plan(self.editor.document(), catalog, &plan);
        let waits = wait_locations(&plan);
        EditSnapshot {
            identity: Arc::clone(&self.identity),
            facts: Arc::new(SnapshotFacts {
                plan,
                relations,
                waits,
            }),
        }
    }
}

#[derive(Clone)]
pub struct EditSnapshot {
    identity: Arc<()>,
    facts: Arc<SnapshotFacts>,
}

impl EditSnapshot {
    pub fn facts(&self) -> &SnapshotFacts {
        &self.facts
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitLocation {
    pub slot: SlotKey,
    /// Index among Action and Wait rows, never elapsed ms.
    pub action_index: usize,
    pub direct_wait: DirectWait,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotFacts {
    pub plan: Plan,
    pub relations: Relations,
    pub waits: Vec<Fact<WaitLocation>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactKind {
    ActionOrderOrTime,
    ExpectTime,
    ExpectPlacement,
    WaitPlacement,
    PersistentRelations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactChange {
    Changed,
    NoChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactNotice {
    /// A supplied Expect changed slots (문서 02 §1 L25), not a measured interval.
    EvidenceScopeChanges,
    /// Applies also to Expect reordering within a slot (문서 03 §4 L62).
    ObservationAndConsumptionChange,
    /// Action exists and the calculated shared window stayed equal (HC-047).
    ExpectTimeDoesNotExtendActionWindow,
}

/// Indices into the corresponding SnapshotFacts, never into a different snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactFactRef {
    Row(usize),
    Slot(usize),
    Wait(usize),
    Resource(usize),
    Context(usize),
    Event(usize),
    UnknownRole(usize),
    RelationOrderGroup(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditImpact {
    pub kind: ImpactKind,
    pub rows: Vec<RowId>,
    pub slots: Vec<SlotKey>,
    /// Shared facts are stored once; many affected rows do not duplicate a slot.
    pub before: Vec<ImpactFactRef>,
    pub after: Vec<ImpactFactRef>,
    pub change: Fact<ImpactChange>,
    pub notices: Vec<ImpactNotice>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditImpacts {
    pub source: TimeSource,
    pub before: Arc<SnapshotFacts>,
    pub after: Arc<SnapshotFacts>,
    /// Incompatible inputs yield reasons and an empty impacts list, never invented matches.
    pub correspondence: Fact<()>,
    /// Exactly the five documented cases for compatible snapshots, including NoChange.
    pub impacts: Vec<EditImpact>,
}

pub fn compare_edits(before: &EditSnapshot, after: &EditSnapshot) -> EditImpacts {
    let mut result = EditImpacts {
        source: TimeSource::StudioPlan,
        before: Arc::clone(&before.facts),
        after: Arc::clone(&after.facts),
        correspondence: determined((), Vec::new(), Basis::default()),
        impacts: Vec::new(),
    };
    let mut incompatible = Vec::new();
    if !Arc::ptr_eq(&before.identity, &after.identity) {
        incompatible.push(Issue {
            row: None,
            reason: Reason::DifferentEditSessions,
        });
    }
    if before.facts.plan.inputs.catalog != after.facts.plan.inputs.catalog {
        incompatible.push(Issue {
            row: None,
            reason: Reason::DifferentCatalogs,
        });
    }
    if !incompatible.is_empty() {
        result.correspondence.outcome = Outcome::Undetermined(incompatible);
        return result;
    }
    let left = Indexed::new(&before.facts);
    let right = Indexed::new(&after.facts);
    for kind in [
        ImpactKind::ActionOrderOrTime,
        ImpactKind::ExpectTime,
        ImpactKind::ExpectPlacement,
        ImpactKind::WaitPlacement,
    ] {
        result.impacts.push(row_impact(kind, &left, &right));
    }
    result
        .impacts
        .push(relation_impact(&before.facts, &after.facts));
    result
}

struct Indexed<'a> {
    facts: &'a SnapshotFacts,
    rows: HashMap<RowId, usize>,
    slots: HashMap<RowId, SlotKey>,
    actions: HashMap<RowId, usize>,
    expects: HashMap<RowId, usize>,
    positions: HashMap<RowId, usize>,
}

impl<'a> Indexed<'a> {
    fn new(facts: &'a SnapshotFacts) -> Self {
        let rows: HashMap<_, _> = facts
            .plan
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| (row.id, i))
            .collect();
        let mut result = Self {
            facts,
            rows,
            slots: HashMap::new(),
            actions: HashMap::new(),
            expects: HashMap::new(),
            positions: HashMap::new(),
        };
        for slot in &facts.plan.slots {
            for (file_index, row) in slot.rows.iter().enumerate() {
                result.slots.insert(*row, slot.key);
                result.positions.insert(*row, file_index);
                if result
                    .row(*row)
                    .is_some_and(|row| row.classification.value() == Some(&RowKind::Expect))
                {
                    result.expects.insert(*row, file_index);
                }
            }
            if let Some(actions) = slot.action_order.value() {
                for (index, row) in actions.iter().enumerate() {
                    result.actions.insert(*row, index);
                }
            }
        }
        result
    }

    fn row(&self, row: RowId) -> Option<&PlannedRow> {
        self.rows
            .get(&row)
            .map(|index| &self.facts.plan.rows[*index])
    }

    fn text(&self, row: RowId) -> Option<&str> {
        let span = self.row(row)?.span;
        self.facts
            .plan
            .inputs
            .document_source
            .get(span.start..span.end)
    }
}

/// The old and new membership of edited rows bounds slot-local uncertainty.
/// Known identity components exclude unrelated gaps without inventing the rest.
#[derive(Default)]
struct EditScope {
    all: bool,
    slots: BTreeSet<SlotKey>,
    test_cases: BTreeSet<u64>,
    sequences: BTreeSet<u64>,
}

impl EditScope {
    fn between(left: &Indexed<'_>, right: &Indexed<'_>) -> Self {
        let mut scope = Self::default();
        let mut changed = false;
        for index in [left, right] {
            for row in &index.facts.plan.rows {
                if left.text(row.id) != right.text(row.id)
                    || left.slots.get(&row.id) != right.slots.get(&row.id)
                    || left.positions.get(&row.id) != right.positions.get(&row.id)
                {
                    changed = true;
                    scope.include(row);
                }
            }
        }
        // Identical unresolved facts cannot prove NoChange. Equal source bytes
        // alone do not suffice: delete/insert can replace IDs with the same text.
        if !changed
            && left.facts.plan.inputs.document_source == right.facts.plan.inputs.document_source
        {
            scope.all = true;
        }
        scope
    }

    fn include(&mut self, row: &PlannedRow) {
        use hbs_doc::Input;
        match (&row.tc.input, &row.sequence.input) {
            (Input::Value(tc), Input::Value(sequence)) => {
                self.slots.insert(SlotKey {
                    tc: *tc,
                    sequence: *sequence,
                });
            }
            (Input::Value(tc), _) => {
                self.test_cases.insert(*tc);
            }
            (_, Input::Value(sequence)) => {
                self.sequences.insert(*sequence);
            }
            _ => self.all = true,
        }
    }

    fn slot(&self, slot: SlotKey) -> bool {
        self.all
            || self.slots.contains(&slot)
            || self.test_cases.contains(&slot.tc)
            || self.sequences.contains(&slot.sequence)
    }

    fn row(&self, row: &PlannedRow) -> bool {
        use hbs_doc::Input;
        if self.all {
            return true;
        }
        match (&row.tc.input, &row.sequence.input) {
            (Input::Value(tc), Input::Value(sequence)) => self.slot(SlotKey {
                tc: *tc,
                sequence: *sequence,
            }),
            (Input::Value(tc), _) => {
                self.test_cases.contains(tc)
                    || !self.sequences.is_empty()
                    || self.slots.iter().any(|slot| slot.tc == *tc)
            }
            (_, Input::Value(sequence)) => {
                self.sequences.contains(sequence)
                    || !self.test_cases.is_empty()
                    || self.slots.iter().any(|slot| slot.sequence == *sequence)
            }
            _ => {
                !self.slots.is_empty() || !self.test_cases.is_empty() || !self.sequences.is_empty()
            }
        }
    }
}

struct ImpactBuilder {
    impact: EditImpact,
    issues: Vec<Issue>,
    issue_reasons: HashMap<Option<RowId>, Vec<Reason>>,
    row_set: HashSet<RowId>,
    slots: BTreeSet<SlotKey>,
    changed: bool,
}

impl ImpactBuilder {
    fn new(kind: ImpactKind) -> Self {
        let mut basis = Basis::default();
        basis.rule(match kind {
            ImpactKind::ActionOrderOrTime => Rule::EditAction,
            ImpactKind::ExpectTime => Rule::EditExpectTime,
            ImpactKind::ExpectPlacement => Rule::EditExpectPlacement,
            ImpactKind::WaitPlacement => Rule::EditWait,
            ImpactKind::PersistentRelations => Rule::EditRelations,
        });
        Self {
            impact: EditImpact {
                kind,
                rows: Vec::new(),
                slots: Vec::new(),
                before: Vec::new(),
                after: Vec::new(),
                change: determined(ImpactChange::NoChange, Vec::new(), basis),
                notices: Vec::new(),
            },
            issues: Vec::new(),
            issue_reasons: HashMap::new(),
            row_set: HashSet::new(),
            slots: BTreeSet::new(),
            changed: false,
        }
    }

    fn row(&mut self, row: RowId) {
        if self.row_set.insert(row) {
            self.impact.rows.push(row);
        }
    }
    fn absorb<T>(&mut self, fact: &Fact<T>) {
        self.issues(fact.issues());
        self.impact.change.basis.merge(&fact.basis);
        for row in &fact.rows {
            self.row(*row);
        }
    }
    fn issues(&mut self, issues: &[Issue]) {
        for issue in issues {
            // Local impacts already retain the source gap issues and the slot's
            // action-order issues. Do not repeat those causes through indirection.
            if self.impact.kind != ImpactKind::PersistentRelations
                && matches!(issue.reason, Reason::UnplacedRows(_))
            {
                continue;
            }
            if self.impact.kind == ImpactKind::WaitPlacement
                && matches!(issue.reason, Reason::SlotActionOrderIncomplete(slot) if self.slots.contains(&slot))
            {
                continue;
            }
            let reasons = self.issue_reasons.entry(issue.row).or_default();
            if !reasons.contains(&issue.reason) {
                reasons.push(issue.reason.clone());
                self.issues.push(issue.clone());
            }
        }
    }
    fn notice(&mut self, notice: ImpactNotice) {
        if !self.impact.notices.contains(&notice) {
            self.impact.notices.push(notice);
        }
    }
    fn reference(&mut self, after: bool, reference: ImpactFactRef) {
        if after {
            self.impact.after.push(reference);
        } else {
            self.impact.before.push(reference);
        }
    }
    fn finish(mut self) -> EditImpact {
        self.impact.slots = self.slots.into_iter().collect();
        self.impact.change.rows = self.impact.rows.clone();
        self.impact.change.outcome = if self.issues.is_empty() {
            Outcome::Determined(if self.changed {
                ImpactChange::Changed
            } else {
                ImpactChange::NoChange
            })
        } else {
            Outcome::Undetermined(self.issues)
        };
        self.impact
    }
}

fn row_impact(kind: ImpactKind, left: &Indexed<'_>, right: &Indexed<'_>) -> EditImpact {
    let mut build = ImpactBuilder::new(kind);
    let scope = EditScope::between(left, right);
    let ids = left.facts.plan.rows.iter().map(|row| row.id).chain(
        right
            .facts
            .plan
            .rows
            .iter()
            .filter(|row| !left.rows.contains_key(&row.id))
            .map(|row| row.id),
    );
    for id in ids {
        let before = left.row(id);
        let after = right.row(id);
        if !before.into_iter().chain(after).any(|row| scope.row(row)) {
            continue;
        }
        let before_kind = before.and_then(|row| row.classification.value()).copied();
        let after_kind = after.and_then(|row| row.classification.value()).copied();
        let target = match kind {
            ImpactKind::ActionOrderOrTime => RowKind::Action,
            ImpactKind::ExpectTime | ImpactKind::ExpectPlacement => RowKind::Expect,
            ImpactKind::WaitPlacement => RowKind::Wait,
            ImpactKind::PersistentRelations => continue,
        };
        let classification_unknown = before.is_some_and(|row| row.classification.value().is_none())
            || after.is_some_and(|row| row.classification.value().is_none());
        let target_present = before_kind == Some(target) || after_kind == Some(target);
        if !classification_unknown && !target_present {
            continue;
        }
        let membership = left.slots.get(&id) != right.slots.get(&id);
        let window_changed =
            before.map(|row| &row.window_time.input) != after.map(|row| &row.window_time.input);
        let changed = before_kind != after_kind
            || match kind {
                ImpactKind::ActionOrderOrTime => {
                    membership || window_changed || left.actions.get(&id) != right.actions.get(&id)
                }
                ImpactKind::ExpectTime => window_changed,
                ImpactKind::ExpectPlacement => {
                    membership || left.expects.get(&id) != right.expects.get(&id)
                }
                ImpactKind::WaitPlacement => {
                    membership
                        || left.actions.get(&id) != right.actions.get(&id)
                        || before
                            .and_then(|row| row.direct_wait.as_ref())
                            .map(|fact| &fact.outcome)
                            != after
                                .and_then(|row| row.direct_wait.as_ref())
                                .map(|fact| &fact.outcome)
                }
                ImpactKind::PersistentRelations => false,
            };
        // A known unchanged row is not an edit, but unreadable relevant facts are
        // never reported as NoChange merely because two errors compare equal.
        let unknown = classification_unknown
            || before.into_iter().chain(after).any(|row| {
                row.window.value().is_none()
                    || row
                        .direct_wait
                        .as_ref()
                        .is_some_and(|fact| fact.value().is_none())
            });
        if !changed && !unknown {
            continue;
        }
        build.changed |= changed;
        build.row(id);
        for (is_after, index) in [(false, left), (true, right)] {
            if let Some(row) = index.row(id) {
                build.absorb(&row.classification);
                if matches!(kind, ImpactKind::ActionOrderOrTime | ImpactKind::ExpectTime) {
                    build.absorb(&row.window);
                }
                if let Some(slot) = index.slots.get(&id) {
                    build.slots.insert(*slot);
                }
                if let Some(row_index) = index.rows.get(&id) {
                    build.reference(is_after, ImpactFactRef::Row(*row_index));
                }
            }
        }
        if kind == ImpactKind::ExpectPlacement && changed && target_present {
            if membership {
                build.notice(ImpactNotice::EvidenceScopeChanges);
            }
            build.notice(ImpactNotice::ObservationAndConsumptionChange);
            build.impact.change.basis.rule(Rule::ExpectConsumption);
            build.impact.change.basis.assume("HC-066");
            build.impact.change.basis.assume("HC-061");
            build.issues(&[Issue {
                row: Some(id),
                reason: if membership {
                    Reason::EvidenceRangeNotModeled
                } else {
                    Reason::ChannelIdentityNotProvided
                },
            }]);
        }
    }
    // A slot is included at most once on each side, irrespective of edited rows.
    for (is_after, index) in [(false, left), (true, right)] {
        for gap in &index.facts.plan.order.gaps {
            if !index.row(gap.row).is_some_and(|row| scope.row(row)) {
                continue;
            }
            build.row(gap.row);
            build.issues(&gap.issues);
            build
                .impact
                .change
                .basis
                .merge(&index.facts.plan.order.basis);
            if let Some(row) = index.rows.get(&gap.row) {
                build.reference(is_after, ImpactFactRef::Row(*row));
            }
        }
        for (slot_index, slot) in index.facts.plan.slots.iter().enumerate() {
            let relevant_unknown = if kind == ImpactKind::WaitPlacement {
                slot.action_order.value().is_none()
            } else {
                slot.observation.value().is_none()
            };
            if build.slots.contains(&slot.key) || (scope.slot(slot.key) && relevant_unknown) {
                build.slots.insert(slot.key);
                build.reference(is_after, ImpactFactRef::Slot(slot_index));
                build.absorb(&slot.action_order);
                if kind != ImpactKind::WaitPlacement {
                    build.absorb(&slot.observation);
                }
            }
        }
        if kind == ImpactKind::WaitPlacement {
            for (wait_index, wait) in index.facts.waits.iter().enumerate() {
                if wait.rows.iter().any(|row| build.row_set.contains(row))
                    || (wait.value().is_none()
                        && wait
                            .rows
                            .iter()
                            .any(|id| index.row(*id).is_some_and(|row| scope.row(row))))
                {
                    build.reference(is_after, ImpactFactRef::Wait(wait_index));
                    build.absorb(wait);
                }
            }
        }
    }
    if kind == ImpactKind::ExpectTime && build.changed {
        let after_slots: BTreeMap<_, _> = right
            .facts
            .plan
            .slots
            .iter()
            .map(|slot| (slot.key, slot))
            .collect();
        for slot in &left.facts.plan.slots {
            if build.slots.contains(&slot.key)
                && let Some(after) = after_slots.get(&slot.key)
                && let (Some(before_window), Some(after_window)) =
                    (slot.observation.value(), after.observation.value())
                && before_window == after_window
                && slot.rows.iter().any(|id| {
                    left.row(*id)
                        .is_some_and(|row| row.classification.value() == Some(&RowKind::Action))
                })
                && after.rows.iter().any(|id| {
                    right
                        .row(*id)
                        .is_some_and(|row| row.classification.value() == Some(&RowKind::Action))
                })
            {
                build.notice(ImpactNotice::ExpectTimeDoesNotExtendActionWindow);
                build.impact.change.basis.assume("HC-047");
            }
        }
    }
    build.finish()
}

fn wait_locations(plan: &Plan) -> Vec<Fact<WaitLocation>> {
    let mut positions = HashMap::new();
    let mut slots = HashMap::new();
    for slot in &plan.slots {
        for id in &slot.rows {
            slots.insert(*id, slot);
        }
        if let Some(actions) = slot.action_order.value() {
            for (index, id) in actions.iter().enumerate() {
                positions.insert(*id, (slot.key, index));
            }
        }
    }
    plan.rows
        .iter()
        .filter_map(|row| {
            let wait = row.direct_wait.as_ref()?;
            let mut basis = wait.basis.clone();
            let mut issues = wait.issues().to_vec();
            if let Some(slot) = slots.get(&row.id) {
                basis.merge(&plan.order.basis);
                basis.assume("HC-153");
                if slot.action_order.value().is_none() {
                    issues.push(Issue {
                        row: Some(row.id),
                        reason: Reason::SlotActionOrderIncomplete(slot.key),
                    });
                }
            }
            let outcome = match (positions.get(&row.id), wait.value()) {
                (Some((slot, action_index)), Some(wait)) if issues.is_empty() => {
                    Outcome::Determined(WaitLocation {
                        slot: *slot,
                        action_index: *action_index,
                        direct_wait: wait.clone(),
                    })
                }
                _ => {
                    if issues.is_empty() {
                        issues.push(Issue {
                            row: Some(row.id),
                            reason: Reason::RelationOrderIncomplete,
                        });
                    }
                    Outcome::Undetermined(issues)
                }
            };
            Some(Fact {
                outcome,
                rows: vec![row.id],
                basis,
            })
        })
        .collect()
}

type EventIdentity = (RowId, usize);

fn event_identity(relations: &Relations, id: Option<EventId>) -> Option<EventIdentity> {
    id.and_then(|id| relations.events.get(id.0))
        .map(|event| (event.row, event.role_index))
}

fn relation_impact(before: &SnapshotFacts, after: &SnapshotFacts) -> EditImpact {
    let mut build = ImpactBuilder::new(ImpactKind::PersistentRelations);
    let a = &before.relations;
    let b = &after.relations;
    let resource_owners = |relations: &Relations| -> HashMap<EventIdentity, usize> {
        relations
            .resources
            .iter()
            .enumerate()
            .filter_map(|(i, link)| {
                event_identity(relations, link.start.or(link.stop)).map(|id| (id, i))
            })
            .collect()
    };
    let context_owners = |relations: &Relations| -> HashMap<EventIdentity, usize> {
        relations
            .contexts
            .iter()
            .enumerate()
            .filter_map(|(i, link)| {
                event_identity(relations, link.reference.or(link.definition)).map(|id| (id, i))
            })
            .collect()
    };
    let ar = resource_owners(a);
    let br = resource_owners(b);
    let ac = context_owners(a);
    let bc = context_owners(b);
    for (is_after, own, other, other_resources, other_contexts) in
        [(false, a, b, &br, &bc), (true, b, a, &ar, &ac)]
    {
        for (i, link) in own.resources.iter().enumerate() {
            let paired = event_identity(own, link.start.or(link.stop))
                .and_then(|id| other_resources.get(&id))
                .map(|index| &other.resources[*index]);
            let equal = paired.is_some_and(|pair| {
                link.key.outcome == pair.key.outcome
                    && link.state.outcome == pair.state.outcome
                    && event_identity(own, link.start) == event_identity(other, pair.start)
                    && event_identity(own, link.stop) == event_identity(other, pair.stop)
                    && event_identity(own, link.overlaps_previous)
                        == event_identity(other, pair.overlaps_previous)
                    && endpoint_slots(own, link.start, link.stop)
                        == endpoint_slots(other, pair.start, pair.stop)
            });
            if !equal || link.state.value().is_none() {
                build.changed |= !equal;
                build.reference(is_after, ImpactFactRef::Resource(i));
                build.absorb(&link.state);
                build.absorb(&link.key);
                add_endpoint_slots(&mut build, own, link.start, link.stop);
            }
        }
        for (i, link) in own.contexts.iter().enumerate() {
            let paired = event_identity(own, link.reference.or(link.definition))
                .and_then(|id| other_contexts.get(&id))
                .map(|index| &other.contexts[*index]);
            let equal = paired.is_some_and(|pair| {
                link.key.outcome == pair.key.outcome
                    && link.state.outcome == pair.state.outcome
                    && event_identity(own, link.definition)
                        == event_identity(other, pair.definition)
                    && event_identity(own, link.reference) == event_identity(other, pair.reference)
                    && endpoint_slots(own, link.definition, link.reference)
                        == endpoint_slots(other, pair.definition, pair.reference)
            });
            if !equal || link.state.value().is_none() {
                build.changed |= !equal;
                build.reference(is_after, ImpactFactRef::Context(i));
                build.absorb(&link.state);
                build.absorb(&link.key);
                add_endpoint_slots(&mut build, own, link.definition, link.reference);
            }
        }
        for (index, unknown) in own.unknown_roles.iter().enumerate() {
            build.reference(is_after, ImpactFactRef::UnknownRole(index));
            build.absorb(unknown);
        }
        for (index, group) in own.unordered_groups.iter().enumerate() {
            build.reference(is_after, ImpactFactRef::RelationOrderGroup(index));
            build.absorb(&group.order);
            build.slots.insert(group.slot);
        }
        // Reasons refer to this snapshot's compact event/gap tables, preserving
        // supplier evidence without copying all unknown rows into every edge.
        for (index, event) in own.events.iter().enumerate() {
            if event.key.value().is_none() || event.position.value().is_none() {
                build.reference(is_after, ImpactFactRef::Event(index));
                build.absorb(&event.key);
                build.absorb(&event.position);
            }
        }
    }
    for facts in [before, after] {
        for slot in &facts.plan.slots {
            if slot.rows.iter().any(|row| build.row_set.contains(row)) {
                build.slots.insert(slot.key);
            }
        }
    }
    build.finish()
}

fn endpoint_slots(
    relations: &Relations,
    first: Option<EventId>,
    second: Option<EventId>,
) -> (Option<SlotKey>, Option<SlotKey>) {
    let slot = |id: Option<EventId>| {
        id.and_then(|id| relations.events.get(id.0))
            .and_then(|event| event.position.value())
            .map(|position| position.slot)
    };
    (slot(first), slot(second))
}

fn add_endpoint_slots(
    build: &mut ImpactBuilder,
    relations: &Relations,
    first: Option<EventId>,
    second: Option<EventId>,
) {
    let (first, second) = endpoint_slots(relations, first, second);
    build.slots.extend(first.into_iter().chain(second));
}

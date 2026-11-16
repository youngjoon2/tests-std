//! Compact candidate graph over supplied roles. No executable lifecycle semantics.
use std::collections::{BTreeMap, HashMap};

use hbs_catalog::{Catalog, Command, CommandRole, Knowledge, Lookup};
use hbs_doc::{Column, Document, Input, ParamLookup, ParamValue, Row, RowId};

use crate::{
    Basis, Fact, Issue, OrderGap, Outcome, Plan, Reason, Rule, SlotKey, TimeSource, calculate,
};

/// Proposed HC rows, not registered HC IDs. Always display as 연동 미검증.
pub const CONTEXT_PARAM_KEY_ASSUMPTION: &str = "T015-A1";
pub const EXACT_RESOURCE_VALUE_ASSUMPTION: &str = "T015-A2";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionCertainty {
    /// The catalog supplies command roles, never explicit row pairs.
    Candidate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EventId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelationPosition {
    pub slot: SlotKey,
    /// File order among the known rows of this slot, not an execution timestamp.
    pub row_index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationEvent {
    pub row: RowId,
    /// Index in the supplied role list; duplicate roles remain distinguishable.
    pub role_index: usize,
    pub role: CommandRole,
    pub key: Fact<String>,
    pub position: Fact<RelationPosition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceState {
    ClosedCandidate,
    /// No supplied stop through EOF. The start slot/TC never truncates the link.
    OpenAtDocumentEnd,
    StopWithoutStart,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceConnection {
    pub certainty: ConnectionCertainty,
    pub start: Option<EventId>,
    pub stop: Option<EventId>,
    /// Adjacent active-start chain. All overlapping starts can be traversed in O(n).
    pub overlaps_previous: Option<EventId>,
    pub key: Fact<String>,
    pub state: Fact<ResourceState>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextState {
    DefinedCandidate,
    ReferenceWithoutDefinition,
    Definition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextConnection {
    pub certainty: ConnectionCertainty,
    pub definition: Option<EventId>,
    pub reference: Option<EventId>,
    pub key: Fact<String>,
    pub state: Fact<ContextState>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relations {
    pub source: TimeSource,
    /// File order, then supplier role-list order. Links reference this one table.
    pub events: Vec<RelationEvent>,
    /// Every row whose role list is missing, empty or contains an Other role.
    pub unknown_roles: Vec<Fact<()>>,
    pub gaps: Vec<OrderGap>,
    pub resources: Vec<ResourceConnection>,
    pub contexts: Vec<ContextConnection>,
}

/// Standalone calculation; uses exactly the T013 numeric slot order and its gaps.
pub fn calculate_relations(document: &Document, catalog: Option<&Catalog>) -> Relations {
    relations_for_plan(document, catalog, &calculate(document, catalog))
}

pub(crate) fn relations_for_plan(
    document: &Document,
    catalog: Option<&Catalog>,
    plan: &Plan,
) -> Relations {
    let mut positions = HashMap::new();
    for slot in &plan.slots {
        for (row_index, row) in slot.rows.iter().enumerate() {
            positions.insert(
                *row,
                RelationPosition {
                    slot: slot.key,
                    row_index,
                },
            );
        }
    }
    let mut result = Relations {
        source: TimeSource::StudioPlan,
        events: Vec::new(),
        unknown_roles: Vec::new(),
        gaps: plan.order.gaps.clone(),
        resources: Vec::new(),
        contexts: Vec::new(),
    };
    let mut ordered: BTreeMap<SlotKey, Vec<EventId>> = BTreeMap::new();
    for row in document.rows() {
        let mut basis = plan.order.basis.clone();
        basis.rule(Rule::CatalogRoles);
        basis.assume("HC-068");
        basis.assume("HC-190");
        let command = match supplied_command(row, catalog, &mut basis) {
            Ok(command) => command,
            Err(reason) => {
                result.unknown_roles.push(unknown(row.id, reason, basis));
                continue;
            }
        };
        let roles = match &command.roles {
            Knowledge::NotProvided => {
                result
                    .unknown_roles
                    .push(unknown(row.id, Reason::RolesNotProvided, basis));
                continue;
            }
            Knowledge::Provided { value, evidence } => {
                basis.evidence(evidence);
                value
            }
        };
        if roles.is_empty() {
            result
                .unknown_roles
                .push(unknown(row.id, Reason::EmptyRolesNotExhaustive, basis));
            continue;
        }
        let key = resource_key(row, command, basis.clone());
        for (role_index, role) in roles.iter().enumerate() {
            if let CommandRole::Other(raw) = role {
                result.unknown_roles.push(unknown(
                    row.id,
                    Reason::OtherRole(raw.clone()),
                    basis.clone(),
                ));
                continue;
            }
            let position = match positions.get(&row.id) {
                Some(position) => determined(*position, vec![row.id], basis.clone()),
                None => unknown(row.id, Reason::RelationOrderIncomplete, basis.clone()),
            };
            let id = EventId(result.events.len());
            if let Some(position) = position.value() {
                ordered.entry(position.slot).or_default().push(id);
            }
            result.events.push(RelationEvent {
                row: row.id,
                role_index,
                role: role.clone(),
                key: key.clone(),
                position,
            });
        }
    }
    // Missing roles/keys can hide an intervening start, stop or definition. Keep
    // candidates visible but do not assert complete pairings or absence facts.
    let participation_unknown = !result.unknown_roles.is_empty()
        || result
            .events
            .iter()
            .any(|event| event.key.value().is_none());
    let order_unknown = !result.gaps.is_empty();
    let mut same_row_roles: HashMap<RowId, (usize, usize)> = HashMap::new();
    for event in &result.events {
        let counts = same_row_roles.entry(event.row).or_default();
        match event.role {
            CommandRole::ResourceStart | CommandRole::ResourceStop => counts.0 += 1,
            CommandRole::ContextDefinition | CommandRole::ContextReference => counts.1 += 1,
            CommandRole::Other(_) => {}
        }
    }
    let mut active: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut definitions: BTreeMap<String, EventId> = BTreeMap::new();
    for id in ordered.into_values().flatten() {
        add_event(&mut result, id, &mut active, &mut definitions);
    }
    // Unplaced events and unknown keys must still have a connection result.
    for index in 0..result.events.len() {
        let event = &result.events[index];
        if event.position.value().is_none() {
            add_unresolved_event(&mut result, EventId(index));
        }
    }
    for link in &mut result.resources {
        finish_state(&mut link.state, participation_unknown, order_unknown);
        for row in link.state.rows.clone() {
            if same_row_roles.get(&row).is_some_and(|counts| counts.0 > 1) {
                add_issue(
                    &mut link.state,
                    Issue {
                        row: Some(row),
                        reason: Reason::SameRowRoleOrder,
                    },
                );
            }
        }
    }
    for link in &mut result.contexts {
        finish_state(&mut link.state, participation_unknown, order_unknown);
        for row in link.state.rows.clone() {
            if same_row_roles.get(&row).is_some_and(|counts| counts.1 > 1) {
                add_issue(
                    &mut link.state,
                    Issue {
                        row: Some(row),
                        reason: Reason::SameRowRoleOrder,
                    },
                );
            }
        }
    }
    result
}

fn supplied_command<'a>(
    row: &Row,
    catalog: Option<&'a Catalog>,
    basis: &mut Basis,
) -> Result<&'a Command, Reason> {
    let cell = row
        .cell(Column::Command)
        .ok_or(Reason::CommandCellUnavailable)?;
    for assumption in cell.assumptions() {
        basis.assume(assumption.contract_id());
    }
    let name = match cell.input() {
        Input::Value(name) => name,
        Input::Empty | Input::DashAsEmpty => return Err(Reason::CommandCellEmpty),
        Input::Unresolved(reason) => return Err(Reason::DocumentInput(reason)),
    };
    let catalog = catalog.ok_or(Reason::CatalogUnavailable)?;
    basis.evidence(&catalog.matching_evidence());
    match catalog.lookup(name) {
        Lookup::Missing => Err(Reason::CommandMissing),
        Lookup::Ambiguous(matches) => {
            for matched in &matches {
                for name in &matched.names {
                    basis.evidence(name.evidence);
                }
            }
            Err(Reason::AmbiguousCommand {
                candidates: matches.iter().map(|item| item.command_index).collect(),
            })
        }
        Lookup::Unique(matched) => {
            for name in &matched.names {
                basis.evidence(name.evidence);
            }
            Ok(matched.command)
        }
    }
}

fn resource_key(row: &Row, command: &Command, mut basis: Basis) -> Fact<String> {
    basis.assume(CONTEXT_PARAM_KEY_ASSUMPTION);
    basis.assume(EXACT_RESOURCE_VALUE_ASSUMPTION);
    for assumption in row.params.assumptions {
        basis.assume(assumption.contract_id());
    }
    let result = (|| {
        let key = match &command.lifecycle.context_param {
            Knowledge::NotProvided => return Err(Reason::ContextParamNotProvided),
            Knowledge::Provided { value, evidence } => {
                basis.evidence(evidence);
                value
            }
        };
        if key.is_empty() {
            return Err(Reason::EmptyContextParam);
        }
        match row.params.lookup(key) {
            ParamLookup::Missing => Err(Reason::MissingResourceKey(key.clone())),
            ParamLookup::Ambiguous(_) => Err(Reason::AmbiguousResourceKey(key.clone())),
            ParamLookup::Unresolved { reason, .. } => Err(Reason::DocumentInput(reason)),
            ParamLookup::Unique(pair) => match &pair.value {
                Input::Value(ParamValue::Text(value)) => Ok(value.clone()),
                Input::Value(ParamValue::ZeroLiteral) => Ok("0".into()),
                Input::Value(ParamValue::FalseLiteral) => Ok("false".into()),
                Input::Empty | Input::DashAsEmpty => Err(Reason::EmptyResourceKey),
                Input::Unresolved(reason) => Err(Reason::DocumentInput(*reason)),
            },
        }
    })();
    match result {
        Ok(value) => determined(value, vec![row.id], basis),
        Err(reason) => unknown(row.id, reason, basis),
    }
}

fn add_event(
    result: &mut Relations,
    id: EventId,
    active: &mut BTreeMap<String, Vec<usize>>,
    definitions: &mut BTreeMap<String, EventId>,
) {
    let event = &result.events[id.0];
    let Some(key) = event.key.value().cloned() else {
        add_unresolved_event(result, id);
        return;
    };
    match event.role {
        CommandRole::ResourceStart => {
            let indices = active.entry(key).or_default();
            let previous = indices
                .last()
                .and_then(|index| result.resources[*index].start);
            let mut link = resource_link(
                result,
                Some(id),
                None,
                previous,
                ResourceState::OpenAtDocumentEnd,
            );
            if let Some(previous) = previous {
                merge_event(&mut link.state, &result.events[previous.0]);
                same_row(&mut link.state, &result.events[previous.0], event);
            }
            indices.push(result.resources.len());
            result.resources.push(link);
        }
        CommandRole::ResourceStop => {
            if let Some(indices) = active.remove(&key) {
                // Every supplied start is retained, but no all-pairs cross-product.
                for index in indices {
                    let link = &mut result.resources[index];
                    link.stop = Some(id);
                    if link.state.value().is_some() {
                        link.state.outcome = Outcome::Determined(ResourceState::ClosedCandidate);
                    }
                    merge_event(&mut link.state, event);
                    if let Some(start) = link.start {
                        same_row(&mut link.state, &result.events[start.0], event);
                    }
                }
            } else {
                result.resources.push(resource_link(
                    result,
                    None,
                    Some(id),
                    None,
                    ResourceState::StopWithoutStart,
                ));
            }
        }
        CommandRole::ContextDefinition => {
            definitions.insert(key, id);
            result.contexts.push(context_link(
                result,
                Some(id),
                None,
                ContextState::Definition,
            ));
        }
        CommandRole::ContextReference => {
            let definition = definitions.get(&key).copied();
            let state = if definition.is_some() {
                ContextState::DefinedCandidate
            } else {
                ContextState::ReferenceWithoutDefinition
            };
            result
                .contexts
                .push(context_link(result, definition, Some(id), state));
        }
        CommandRole::Other(_) => {}
    }
}

fn resource_link(
    result: &Relations,
    start: Option<EventId>,
    stop: Option<EventId>,
    previous: Option<EventId>,
    value: ResourceState,
) -> ResourceConnection {
    let (key, state) = connection_facts(result, start, stop, value, Rule::ResourceCandidates);
    ResourceConnection {
        certainty: ConnectionCertainty::Candidate,
        start,
        stop,
        overlaps_previous: previous,
        key,
        state,
    }
}

fn context_link(
    result: &Relations,
    definition: Option<EventId>,
    reference: Option<EventId>,
    value: ContextState,
) -> ContextConnection {
    let (key, state) = connection_facts(
        result,
        definition,
        reference,
        value,
        Rule::ContextCandidates,
    );
    ContextConnection {
        certainty: ConnectionCertainty::Candidate,
        definition,
        reference,
        key,
        state,
    }
}

fn connection_facts<T>(
    result: &Relations,
    first: Option<EventId>,
    second: Option<EventId>,
    value: T,
    rule: Rule,
) -> (Fact<String>, Fact<T>) {
    let mut basis = Basis::default();
    basis.rule(rule);
    basis.assume("HC-069");
    basis.assume(if rule == Rule::ResourceCandidates {
        "HC-070"
    } else {
        "HC-071"
    });
    let mut state = determined(value, Vec::new(), basis);
    let mut key = Fact {
        outcome: Outcome::Undetermined(vec![Issue {
            row: None,
            reason: Reason::RelationParticipationIncomplete,
        }]),
        rows: Vec::new(),
        basis: Basis::default(),
    };
    for id in first.into_iter().chain(second) {
        let event = &result.events[id.0];
        key = event.key.clone();
        merge_event(&mut state, event);
    }
    if let (Some(first), Some(second)) = (first, second) {
        same_row(
            &mut state,
            &result.events[first.0],
            &result.events[second.0],
        );
    }
    (key, state)
}

fn add_unresolved_event(result: &mut Relations, id: EventId) {
    match result.events[id.0].role {
        CommandRole::ResourceStart => result.resources.push(resource_link(
            result,
            Some(id),
            None,
            None,
            ResourceState::OpenAtDocumentEnd,
        )),
        CommandRole::ResourceStop => result.resources.push(resource_link(
            result,
            None,
            Some(id),
            None,
            ResourceState::StopWithoutStart,
        )),
        CommandRole::ContextDefinition => result.contexts.push(context_link(
            result,
            Some(id),
            None,
            ContextState::Definition,
        )),
        CommandRole::ContextReference => result.contexts.push(context_link(
            result,
            None,
            Some(id),
            ContextState::ReferenceWithoutDefinition,
        )),
        CommandRole::Other(_) => {}
    }
}

fn merge_event<T>(state: &mut Fact<T>, event: &RelationEvent) {
    if !state.rows.contains(&event.row) {
        state.rows.push(event.row);
    }
    state.basis.merge(&event.key.basis);
    state.basis.merge(&event.position.basis);
    for issue in event.key.issues().iter().chain(event.position.issues()) {
        add_issue(state, issue.clone());
    }
}

fn same_row<T>(state: &mut Fact<T>, first: &RelationEvent, second: &RelationEvent) {
    if first.row == second.row {
        add_issue(
            state,
            Issue {
                row: Some(first.row),
                reason: Reason::SameRowRoleOrder,
            },
        );
    }
}

fn finish_state<T>(state: &mut Fact<T>, participation: bool, order: bool) {
    if participation {
        add_issue(
            state,
            Issue {
                row: None,
                reason: Reason::RelationParticipationIncomplete,
            },
        );
    }
    if order {
        add_issue(
            state,
            Issue {
                row: None,
                reason: Reason::RelationOrderIncomplete,
            },
        );
    }
}

pub(crate) fn add_issue<T>(fact: &mut Fact<T>, issue: Issue) {
    match &mut fact.outcome {
        Outcome::Determined(_) => fact.outcome = Outcome::Undetermined(vec![issue]),
        Outcome::Undetermined(issues) => {
            if !issues.contains(&issue) {
                issues.push(issue);
            }
        }
    }
}

pub(crate) fn determined<T>(value: T, rows: Vec<RowId>, basis: Basis) -> Fact<T> {
    Fact {
        outcome: Outcome::Determined(value),
        rows,
        basis,
    }
}

pub(crate) fn unknown<T>(row: RowId, reason: Reason, basis: Basis) -> Fact<T> {
    Fact {
        outcome: Outcome::Undetermined(vec![Issue {
            row: Some(row),
            reason,
        }]),
        rows: vec![row],
        basis,
    }
}

//! The aggregate primitives of a twin (`hbs_sim.md`, "P3-C1"): the bounded history of the events
//! a world produced, and what an aggregate reading says of it over a window.

use std::cmp::Ordering;
use std::collections::VecDeque;
use std::sync::Arc;

use hbs_catalog::session::TwinAggregate;
use hbs_schema::{Decimal, Name, Nanos, Quantity, Value};

use super::check::AggregateSetup;
use super::{MAX_AGGREGATE_ITEMS, TwinBasis};
use crate::error::SimError;
use crate::event::TwinEvent;
use crate::expr::mismatch;
use crate::reply::TwinValue;
use crate::run::{placed, same_key};
use crate::setup::Setup;

/// The items of one event reading of one role, oldest first, at most [`MAX_AGGREGATE_ITEMS`]. A
/// world has one for each event reading an aggregate of its twin reads, and for no other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct History {
    role: Name,
    reading: Name,
    /// The fields the aggregates read. The others are not kept.
    fields: Vec<Name>,
    /// Shared, so that a copy of a world does not copy the items.
    items: VecDeque<Arc<Item>>,
    /// The time of the latest item that was dropped. The items of that instant that are still
    /// here are not all of it.
    dropped: Option<Nanos>,
}

#[derive(Debug, PartialEq, Eq)]
struct Item {
    at: Nanos,
    values: Vec<(Name, Value)>,
}

impl Item {
    fn value(&self, field: &Name) -> Option<&Value> {
        self.values
            .iter()
            .find(|(name, _)| name == field)
            .map(|(_, value)| value)
    }
}

impl History {
    /// The histories of a world, all empty.
    pub(crate) fn all(setup: &Setup) -> Vec<History> {
        let mut all: Vec<History> = Vec::new();
        for twin in &setup.twins {
            for entry in &twin.aggregates {
                let known = all
                    .iter()
                    .position(|history| history.is_of(&twin.role, &entry.of));
                let mut history = match known {
                    Some(place) => all.remove(place),
                    None => History {
                        role: twin.role.clone(),
                        reading: entry.of.clone(),
                        fields: Vec::new(),
                        items: VecDeque::new(),
                        dropped: None,
                    },
                };
                for field in entry.reads() {
                    if !history.fields.contains(field) {
                        history.fields.push(field.clone());
                    }
                }
                all.push(history);
            }
        }
        all
    }

    pub(crate) fn is_of(&self, role: &Name, reading: &Name) -> bool {
        self.role == *role && self.reading == *reading
    }

    /// Takes an event of this reading, the latest so far. Beyond the bound the oldest goes.
    pub(crate) fn take(&mut self, event: &TwinEvent) {
        if self.items.len() >= MAX_AGGREGATE_ITEMS
            && let Some(oldest) = self.items.pop_front()
        {
            self.dropped = Some(oldest.at);
        }
        self.items.push_back(Arc::new(Item {
            at: event.at,
            values: event
                .fields
                .iter()
                .filter(|field| self.fields.contains(&field.name))
                .map(|field| (field.name.clone(), field.value.clone()))
                .collect(),
        }));
    }

    /// The answer of the aggregate `entry` at `now` over `window`, with these arguments.
    ///
    /// What it covers starts at the latest of the window's start, the world's start and the
    /// instant after the latest dropped item. When that instant would be after `now` nothing is
    /// covered: an interval of no length at `now`, and no item.
    pub(crate) fn answer(
        &self,
        entry: &AggregateSetup,
        args: &[(Name, Value)],
        window: Nanos,
        now: Nanos,
    ) -> Result<(TwinBasis, Vec<TwinValue>), SimError> {
        let opens = Nanos(now.0.saturating_sub(window.0));
        let first = self.items.partition_point(|item| {
            item.at < opens || self.dropped.is_some_and(|dropped| item.at <= dropped)
        });
        let from = match self.dropped {
            Some(dropped) => opens.max(Nanos(dropped.0.saturating_add(1))).min(now),
            None => opens,
        };
        let mut kept: Vec<&Item> = Vec::new();
        for item in self.items.range(first..) {
            if passes(item, entry, args)? {
                kept.push(item);
            }
        }
        let basis = TwinBasis {
            samples: kept.len() as u64,
            lost: 0,
            from,
            to: now,
        };
        let mut given = Vec::with_capacity(entry.fields.len());
        for (field, primitive) in &entry.fields {
            let value = match primitive {
                TwinAggregate::Count => Some(Value::Int(i128::from(basis.samples))),
                TwinAggregate::Min { field: of } => {
                    extreme(&kept, of, Ordering::Less, &self.role, field)?
                }
                TwinAggregate::Max { field: of } => {
                    extreme(&kept, of, Ordering::Greater, &self.role, field)?
                }
                TwinAggregate::MaxGap => {
                    let gap = Decimal::from_parts(i128::from(longest_gap(&kept, from, now)), 0);
                    gap.map(|value| {
                        Value::Quantity(Quantity {
                            value,
                            unit: entry.nanosecond.clone(),
                        })
                    })
                }
            };
            if let Some(value) = value {
                given.push((field, value));
            }
        }
        Ok((basis, placed(&self.role, &entry.declared, given)?))
    }
}

/// Whether an item has, in the field of every filtering parameter the call gives, that
/// argument's value. An item without the field does not.
fn passes(item: &Item, entry: &AggregateSetup, args: &[(Name, Value)]) -> Result<bool, SimError> {
    for (param, field) in &entry.filters {
        let Some((_, wanted)) = args.iter().find(|(name, _)| name == param) else {
            continue;
        };
        match item.value(field) {
            Some(value) if same_key(value, wanted)? => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// The smallest (`Less`) or largest (`Greater`) value of a field among the items that have it;
/// of equal ones the oldest. `None` when no item has it.
fn extreme(
    items: &[&Item],
    of: &Name,
    side: Ordering,
    role: &Name,
    place: &Name,
) -> Result<Option<Value>, SimError> {
    let mut found: Option<&Value> = None;
    for value in items.iter().filter_map(|item| item.value(of)) {
        let further = match found {
            None => true,
            Some(found) => ordering(value, found)?.ok_or_else(|| mismatch(role, place))? == side,
        };
        if further {
            found = Some(value);
        }
    }
    Ok(found.cloned())
}

/// The numeric order of two integers, two addresses or two quantities of one dimension, exact.
/// `None` for values that have no order.
pub(crate) fn ordering(left: &Value, right: &Value) -> Result<Option<Ordering>, SimError> {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => Ok(Some(left.cmp(right))),
        (Value::Address(left), Value::Address(right)) => Ok(Some(left.cmp(right))),
        (Value::Quantity(left), Value::Quantity(right)) => {
            left.compare(right).map(Some).map_err(SimError::Value)
        }
        _ => Ok(None),
    }
}

/// The longest time, in nanoseconds, between `from`, the items in order and `to`.
fn longest_gap(items: &[&Item], from: Nanos, to: Nanos) -> u64 {
    let mut longest = 0;
    let mut last = from;
    for at in items.iter().map(|item| item.at).chain([to]) {
        longest = longest.max(at.0.saturating_sub(last.0));
        last = at;
    }
    longest
}

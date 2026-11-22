//! Checked fault values and per-role/member invocation counts, independent of the live model.

use crate::{
    FaultAt, FaultKind, FaultPlan, SimError,
    expr::{mismatch, unknown},
    setup::{Setup, typed_text},
};
use hbs_catalog::ReadingClass;
use hbs_schema::{Name, UnitTable, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CheckedFault {
    at: FaultAt,
    pub(super) kind: FaultKind,
    pub(super) replacement: Option<(Name, Value)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Faults {
    plan: Vec<CheckedFault>,
    pub(super) counts: BTreeMap<(Name, Name), Count>,
}

/// Little-endian base-2^32 digits retain the exact count beyond the last addressable fault.
/// Equality must still distinguish two worlds after more than u32::MAX calls (28.7.8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Count(Vec<u32>);

impl Count {
    fn is_before(&self, occurrence: u32) -> bool {
        match self.0.as_slice() {
            [] => occurrence == 1,
            [count] => *count == occurrence - 1,
            _ => false,
        }
    }

    fn increment(&mut self) {
        for digit in &mut self.0 {
            let (next, carry) = digit.overflowing_add(1);
            *digit = next;
            if !carry {
                return;
            }
        }
        self.0.push(1);
    }
}

impl Faults {
    pub(super) fn new(plan: FaultPlan, setup: &Setup, units: &UnitTable) -> Result<Self, SimError> {
        let mut checked: Vec<CheckedFault> = Vec::new();
        for fault in plan.faults {
            let role = &fault.at.role;
            let member = &fault.at.member;
            let twin = setup
                .twin(role)
                .ok_or_else(|| SimError::UnknownRole(role.clone()))?;
            if twin.device_type.verb(member).is_none() && twin.device_type.reading(member).is_none()
            {
                return Err(unknown(role, member));
            }
            let replacement = if let FaultKind::OutOfLimit { field, value } = &fault.kind {
                let reading = twin
                    .device_type
                    .reading(member)
                    .filter(|reading| reading.class != ReadingClass::Event)
                    .ok_or_else(|| mismatch(role, member))?;
                let declared = reading
                    .fields
                    .iter()
                    .find(|item| item.name == *field)
                    .ok_or_else(|| unknown(role, field))?;
                let value = typed_text(value, &declared.value_type, units)
                    .ok_or_else(|| mismatch(role, field))?;
                Some((field.clone(), value))
            } else {
                None
            };
            if checked.iter().any(|entry| entry.at == fault.at) {
                return Err(SimError::DuplicateFault(fault.at));
            }
            checked.push(CheckedFault {
                at: fault.at,
                kind: fault.kind,
                replacement,
            });
        }
        Ok(Self {
            plan: checked,
            counts: BTreeMap::new(),
        })
    }

    pub(super) fn ahead(&self, role: &Name, member: &Name) -> Option<&CheckedFault> {
        let zero = Count::default();
        let count = self
            .counts
            .get(&(role.clone(), member.clone()))
            .unwrap_or(&zero);
        self.plan.iter().find(|fault| {
            fault.at.role == *role
                && fault.at.member == *member
                && count.is_before(fault.at.occurrence.get())
        })
    }

    pub(super) fn count(&mut self, role: &Name, member: &Name) -> Option<CheckedFault> {
        let fault = self.ahead(role, member).cloned();
        let count = self
            .counts
            .entry((role.clone(), member.clone()))
            .or_default();
        count.increment();
        fault
    }
}

#[cfg(test)]
mod tests {
    use super::Count;

    #[test]
    fn counts_carry_without_repeating_the_last_fault_or_losing_equality() {
        let mut count = Count(vec![u32::MAX - 1]);
        assert!(count.is_before(u32::MAX));
        count.increment();
        assert!(!count.is_before(u32::MAX));
        count.increment();
        assert_eq!(count, Count(vec![0, 1]));
        assert!(!count.is_before(1));
        let previous = count.clone();
        count.increment();
        assert_ne!(count, previous);
        assert_eq!(count, Count(vec![1, 1]));
    }
}

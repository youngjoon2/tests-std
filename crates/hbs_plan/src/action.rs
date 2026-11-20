//! Action lines: the role, the verb, the arguments bound by name, and the static check of the
//! limit-bound values against the role's limits (description document, sections 4.3 and 4.7).

use std::cmp::Ordering;

use hbs_bench::LimitLookup;
use hbs_catalog::{DeviceType, Param, Registry, Verb};
use hbs_schema::{LimitNote, Name, QuantityError, ScopeSeg, Value};
use hbs_script::{Action, Argument, Node};
use hbs_text::ByteRange;

use crate::build::{Binder, source};
use crate::kind::PlanKind;
use crate::node::{Invoke, PlanNode, PlanNodeKind, PlanValue};
use crate::value;

impl<'a> Binder<'a> {
    /// The node of an action line, when every part of it binds: a role of the file's `uses`
    /// lines that bound, a verb of its type, and every written argument a declared one with a
    /// value of its type, with no required argument missing. Nothing missing is filled in.
    ///
    /// The limit findings judge bound values and keep the node, so that a plan that does not
    /// run still shows what the line meant to do. The `within` under a line without a node is
    /// not bound.
    pub(crate) fn action(
        &mut self,
        node: &'a Node,
        action: &'a Action,
        path: &[ScopeSeg],
    ) -> Option<PlanNode> {
        let Some(slot) = self.role(&action.role.value) else {
            self.findings
                .report(PlanKind::RoleUnknown, action.role.range);
            return None;
        };
        // A role whose `uses` line did not bind: that line's finding stands for this one.
        let kind = slot.bound?;
        let Some(verb) = kind.verb(&action.verb.value) else {
            self.findings
                .report(PlanKind::Unresolved, action.verb.range);
            return None;
        };
        // `ROLE.VERB`: from the start of the role to the end of the verb.
        let head = ByteRange {
            start: action.role.range.start,
            end: action.verb.range.end,
        };
        let mut complete = true;
        // This binding binds no primary value: a verb that declares no primary parameter
        // (every verb of the stage-1 subset) makes it `primary-undeclared`, and a verb of
        // contract 24 that declares one makes it a later form of this binding.
        if let Some(primary) = &action.primary {
            let declares = verb.params.iter().any(|param| param.primary);
            let kind = if declares {
                PlanKind::NotSupportedYet
            } else {
                PlanKind::PrimaryUndeclared
            };
            self.findings.report(kind, primary.range);
            complete = false;
        }
        let (bound, arguments_complete) = self.arguments(action, verb, head);
        complete &= arguments_complete;
        let role = &action.role.value;
        let mut below_min = Vec::new();
        for (argument, param, value) in &bound {
            if let Some(limit) = &param.limit {
                complete &= self.judge(role, limit, argument, value, head, &mut below_min);
            }
        }
        complete &= self.preconditions(role, kind, verb, head);
        if !complete {
            return None;
        }
        let step = self.step(node, path)?;
        let windows = self.window_of(node, path).into_iter().collect();
        let args = bound
            .into_iter()
            .map(|(argument, _, value)| (argument.name.value.clone(), PlanValue::Literal(value)))
            .collect();
        Some(PlanNode {
            step,
            source: source(node),
            kind: PlanNodeKind::Invoke(Invoke {
                role: role.clone(),
                vendor: None,
                verb: action.verb.value.clone(),
                args,
                below_min,
                windows,
            }),
        })
    }

    /// The written arguments bound by name, in the order the line writes them, and whether
    /// all bound. A name the verb does not declare is `arg-unknown`, a declared name written
    /// again `arg-duplicate` on the later one, and a required parameter not written
    /// `arg-missing` on `ROLE.VERB`, one per parameter in declared order.
    fn arguments(
        &mut self,
        action: &'a Action,
        verb: &'a Verb,
        head: ByteRange,
    ) -> (Vec<(&'a Argument, &'a Param, Value)>, bool) {
        let registry: &'a Registry = self.input.registry;
        let units = registry.units();
        let mut complete = true;
        let mut given: Vec<&Name> = Vec::new();
        let mut bound = Vec::new();
        for argument in &action.args {
            let name = &argument.name.value;
            let Some(param) = verb.params.iter().find(|param| param.name == *name) else {
                self.findings
                    .report(PlanKind::ArgUnknown, argument.name.range);
                complete = false;
                continue;
            };
            if given.contains(&name) {
                self.findings
                    .report(PlanKind::ArgDuplicate, argument.name.range);
                complete = false;
                continue;
            }
            given.push(name);
            match value::bind(&argument.value, &param.value_type, units) {
                Ok(value) => bound.push((argument, param, value)),
                Err(missing) => {
                    self.no_value(missing);
                    complete = false;
                }
            }
        }
        for param in &verb.params {
            if param.required && !given.contains(&&param.name) {
                self.findings.report(PlanKind::ArgMissing, head);
                complete = false;
            }
        }
        (bound, complete)
    }

    /// The readings the verb reads before every call: each of their fields that is held
    /// against a limit kind needs a binding of that kind for the role (`limit-unbound` on
    /// `ROLE.VERB`). The read-back values are the guard's matter at run time, so a plan
    /// notes no value below a minimum for them. `false` when the type does not have such a
    /// reading (a decoded type always has it).
    fn preconditions(
        &mut self,
        role: &Name,
        kind: &DeviceType,
        verb: &Verb,
        head: ByteRange,
    ) -> bool {
        let mut complete = true;
        for name in &verb.requires_fresh {
            let Some(reading) = kind.reading(name) else {
                self.findings.report(PlanKind::Unresolved, head);
                complete = false;
                continue;
            };
            for field in &reading.fields {
                let Some(limit) = &field.limit else {
                    continue;
                };
                if !matches!(self.input.dut.limit(role, limit), LimitLookup::Bound(_)) {
                    self.findings.report(PlanKind::LimitUnbound, head);
                }
            }
        }
        complete
    }

    /// The value of a limit-bound argument against the role's binding of the limit kind, in
    /// the order of the guard's rules (`hbs_engine.md` 6.1): a value that cannot be held
    /// against the binding's maximum or minimum, a value below zero (`limit-negative`), a
    /// value above the maximum (`limit-exceeded` with its note), a value below the minimum
    /// (allowed, its note pushed to `below_min`). No binding of the kind is `limit-unbound` on
    /// `ROLE.VERB`.
    ///
    /// The limit findings judge a bound value: the line keeps its node. `false` only when the
    /// value cannot be held against the binding, which is a finding on the value itself
    /// (`dimension-mismatch`, or `value-type` for a value the exact comparison cannot hold):
    /// then the line has no node.
    fn judge(
        &mut self,
        role: &Name,
        limit_kind: &Name,
        argument: &Argument,
        value: &Value,
        head: ByteRange,
        below_min: &mut Vec<LimitNote>,
    ) -> bool {
        let range = argument.value.range;
        let from = format!("arg:{}", argument.name.value.as_str());
        let binding = match self.input.dut.limit(role, limit_kind) {
            LimitLookup::Bound(binding) => binding,
            LimitLookup::Unbound | LimitLookup::NoSuchRole => {
                self.findings.report(PlanKind::LimitUnbound, head);
                return true;
            }
        };
        let Value::Quantity(got) = value else {
            self.findings.report(PlanKind::ValueType, range);
            return false;
        };
        let to_max = got.compare(&binding.max);
        let to_min = binding.min.as_ref().map(|min| got.compare(min)).transpose();
        let (to_max, to_min) = match (to_max, to_min) {
            (Ok(to_max), Ok(to_min)) => (to_max, to_min),
            (Err(error), _) | (_, Err(error)) => {
                // Every error of a comparison is named (S2-C decisions 11, 14 and 15): no
                // wildcard lets an error a later widening adds fall to a kind unseen.
                let kind = match error {
                    QuantityError::DimensionMismatch { .. } => PlanKind::DimensionMismatch,
                    QuantityError::Number(_) => PlanKind::ValueType,
                    // A value and a limit in two temperature scales (`degC`, `K`).
                    QuantityError::TemperatureScales { .. } => PlanKind::TemperatureScales,
                    // Errors of `Tolerance::bounds`, which a comparison does not give.
                    QuantityError::ToleranceBelowZero => PlanKind::ToleranceBelowZero,
                    QuantityError::RatioOfTemperature => PlanKind::RatioOfTemperature,
                };
                self.findings.report(kind, range);
                return false;
            }
        };
        if got.value.mantissa() < 0 {
            self.findings.report(PlanKind::LimitNegative, range);
            return true;
        }
        if to_max == Ordering::Greater {
            self.findings.limit_exceeded(
                range,
                LimitNote {
                    limit: binding.origin,
                    limit_kind: limit_kind.clone(),
                    bound: binding.max,
                    got: got.clone(),
                    from,
                },
            );
            return true;
        }
        if let (Some(Ordering::Less), Some(bound), Some(limit)) =
            (to_min, binding.min, binding.min_origin)
        {
            below_min.push(LimitNote {
                limit,
                limit_kind: limit_kind.clone(),
                bound,
                got: got.clone(),
                from,
            });
        }
        true
    }
}

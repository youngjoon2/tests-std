//! Summarize ordered waits per role. A repeat composes its boundaries once and
//! multiplies occurrence counts, including when its body contains other repeats.
use super::{Delay, ImpactInput, ImpactSite, site, value};
use crate::{CallOrigin, PlanNode, PlanNodeKind, PlanRole};
use hbs_schema::{EffectClass, Value};
use std::collections::BTreeMap;

struct Timeline {
    // Wait before the first call, or the entire interval if there was no call.
    prefix: Option<u64>,
    called: bool,
    // The final call released this role and still awaits its next call.
    open: Option<Delay>,
    finished: Vec<Delay>,
}
impl Timeline {
    fn wait(duration: Option<u64>) -> Self {
        Self {
            prefix: duration,
            called: false,
            open: None,
            finished: vec![],
        }
    }
    fn call(at: ImpactSite, releases: bool) -> Self {
        Self {
            prefix: Some(0),
            called: true,
            open: releases.then_some(Delay {
                site: at,
                nanos: Some(0),
                count: 1,
            }),
            finished: vec![],
        }
    }
    fn append(&mut self, mut next: Self) {
        let add = |a: Option<u64>, b: Option<u64>| a.and_then(|a| b.and_then(|b| a.checked_add(b)));
        if !self.called {
            self.prefix = add(self.prefix, next.prefix);
        }
        if let Some(pending) = self.open.as_mut() {
            pending.nanos = add(pending.nanos, next.prefix);
        }
        if next.called {
            if let Some(pending) = self.open.take() {
                self.finished.push(pending);
            }
            self.called = true;
            self.open = next.open;
        }
        self.finished.append(&mut next.finished);
    }
    fn repeated(mut self, count: Option<u64>) -> Self {
        let Some(n) = count else {
            // No static bound on how long the unknown repetitions wait.
            if let Some(open) = &mut self.open {
                open.nanos = None;
            }
            self.prefix = None;
            return self;
        };
        if n == 0 {
            return Self::wait(Some(0));
        }
        if !self.called {
            self.prefix = self.prefix.and_then(|ns| ns.checked_mul(n));
        } else {
            for item in &mut self.finished {
                item.count = item.count.saturating_mul(n);
            }
            if n > 1
                && let Some(last) = self.open
            {
                self.finished.push(Delay {
                    nanos: last
                        .nanos
                        .zip(self.prefix)
                        .and_then(|(a, b)| a.checked_add(b)),
                    count: n - 1,
                    ..last
                });
            }
        }
        self
    }
}

fn sequence(input: ImpactInput<'_>, role: &PlanRole, nodes: &[PlanNode]) -> Timeline {
    let mut out = Timeline::wait(Some(0));
    for node in nodes {
        let at = site(node.source, node.step.line);
        let next = match &node.kind {
            PlanNodeKind::Wait { duration } => Timeline::wait(match value(duration) {
                Some(Value::Quantity(q)) => q.to_nanos().ok().map(|n| n.0),
                _ => None,
            }),
            PlanNodeKind::WaitUntil { .. } => Timeline::wait(None),
            PlanNodeKind::Invoke(action) if action.role == role.role => {
                let effect = action.vendor.is_none()
                    && input
                        .registry
                        .type_by_id(&role.type_id)
                        .and_then(|ty| ty.effect_of(&action.verb, role.position.as_ref()))
                        == Some(EffectClass::DeEnergize);
                Timeline::call(at, effect)
            }
            PlanNodeKind::Start(start) if start.role == role.role => Timeline::call(at, false),
            PlanNodeKind::Call(call)
                if matches!(call.origin, CallOrigin::Code { .. })
                    && call.roles.iter().any(|(_, name)| name == &role.role) =>
            {
                Timeline::call(at, false)
            }
            PlanNodeKind::Call(call) => sequence(input, role, &call.nodes),
            PlanNodeKind::Step(step) => sequence(input, role, &step.nodes),
            PlanNodeKind::Repeat { count, nodes } => {
                let count = match value(count) {
                    Some(Value::Int(i)) => u64::try_from(*i).ok(),
                    _ => None,
                };
                sequence(input, role, nodes).repeated(count)
            }
            PlanNodeKind::ForEach { values, nodes, .. } => {
                sequence(input, role, nodes).repeated(Some(values.len() as u64))
            }
            _ => continue,
        };
        out.append(next);
    }
    out
}

pub(super) fn intervals(input: ImpactInput<'_>) -> BTreeMap<String, Vec<Delay>> {
    let mut result = BTreeMap::new();
    for test in input.plan.tests() {
        let file = input
            .plan
            .scopes()
            .iter()
            .find(|f| f.file == test.source.file);
        let name = test.id.as_ref().map_or(test.title.as_str(), |n| n.as_str());
        for role in input.plan.roles() {
            let mut timeline = Timeline::wait(Some(0));
            if let Some(file) = file {
                timeline.append(sequence(input, role, &file.setup));
            }
            for nodes in [&test.setup, &test.body, &test.teardown] {
                timeline.append(sequence(input, role, nodes));
            }
            if let Some(file) = file {
                timeline.append(sequence(input, role, &file.teardown));
            }
            timeline.finished.extend(timeline.open);
            // A zero-duration release introduces no wait that another plan could shorten.
            timeline.finished.retain(|d| d.nanos != Some(0));
            if !timeline.finished.is_empty() {
                result
                    .entry(format!(
                        "{}.{name}.{}.wait-after-release",
                        test.source.file,
                        role.role.as_str()
                    ))
                    .or_insert_with(Vec::new)
                    .extend(timeline.finished);
            }
        }
    }
    result
}

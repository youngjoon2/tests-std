//! Read-only comparison of two independently bound plans (contract 25).
//! Counts use repetition multiplicities, never expanded loop allocations.
mod discharge;
use crate::{
    CallOrigin, Invoke, Observation, ObserveMode, ObservedSource, Plan, PlanNode, PlanNodeKind,
    PlanTestExpr, PlanValue, PlanWindow, SlotId, SourceMap, WindowEntry,
};
use hbs_bench::{DutProfile, LimitLookup};
use hbs_catalog::{Effects, Registry};
use hbs_schema::language::LocalizedText;
use hbs_schema::{EffectClass, Quantity, Severity, Value};
use hbs_text::ByteRange;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub struct ImpactInput<'a> {
    pub plan: &'a Plan,
    pub registry: &'a Registry,
    pub profile: Option<&'a DutProfile>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactKind {
    Energize,
    Peak,
    Observer,
    Held,
    UnguardedOrVendor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImpactSite {
    pub file: u32,
    pub range: ByteRange,
    pub line: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    pub kind: ImpactKind,
    /// What the impact is about in both languages: the key or scope as the script names it
    /// (`LocalizedText::raw`), with the product's words when it adds some (UXR-L3).
    pub subject: LocalizedText,
    pub before: Option<ImpactSite>,
    pub after: Option<ImpactSite>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanImpact {
    pub findings: Vec<Impact>,
    pub unknown_before: Vec<ImpactSite>,
    pub unknown_after: Vec<ImpactSite>,
}

type CountKey = (ImpactKind, String);
struct Occurrence {
    site: ImpactSite,
    count: u64,
}
#[derive(Clone, Copy)]
struct Delay {
    site: ImpactSite,
    nanos: Option<u64>,
    count: u64,
}
struct Peak {
    site: ImpactSite,
    value: Quantity,
}
struct Monitor<'a> {
    site: ImpactSite,
    scope: String,
    mode: ObserveMode,
    observation: &'a Observation,
    duration: Option<&'a PlanValue>,
    delay: Option<&'a PlanValue>,
    hold: Option<&'a PlanValue>,
    full: bool,
    count: u64,
}
#[derive(Default)]
struct Facts<'a> {
    held_ranges: BTreeSet<(u32, usize, usize)>,
    counts: BTreeMap<CountKey, Vec<Occurrence>>,
    peaks: BTreeMap<String, Peak>,
    observers: Vec<Monitor<'a>>,
    delays: BTreeMap<String, Vec<Delay>>,
    unknown: Vec<ImpactSite>,
}

pub fn compare_plans(before: ImpactInput<'_>, after: ImpactInput<'_>) -> PlanImpact {
    let mut old = facts(before);
    let mut new = facts(after);
    let mut findings = Vec::new();
    for ((kind, key), items) in &new.counts {
        let seen = old
            .counts
            .get(&(*kind, key.clone()))
            .map_or(&[][..], Vec::as_slice);
        let mut remaining = seen
            .iter()
            .map(|item| item.count)
            .fold(0_u64, u64::saturating_add);
        for item in items {
            if item.count > remaining {
                findings.push(Impact {
                    kind: *kind,
                    subject: LocalizedText::raw(key.clone()),
                    before: seen.last().map(|x| x.site),
                    after: Some(item.site),
                });
            }
            remaining = remaining.saturating_sub(item.count);
        }
    }
    for (key, peak) in &new.peaks {
        let prior = old.peaks.get(key);
        let increased = match prior {
            None => true,
            Some(prior) => match peak.value.compare(&prior.value) {
                Ok(order) => order == Ordering::Greater,
                Err(_) => {
                    new.unknown.push(peak.site);
                    false
                }
            },
        };
        if increased {
            findings.push(Impact {
                kind: ImpactKind::Peak,
                subject: LocalizedText::raw(key.clone()),
                before: prior.map(|p| p.site),
                after: Some(peak.site),
            });
        }
    }
    let mut comparisons_left = hbs_text::COMPARE_CELLS;
    for (key, delays) in &old.delays {
        let newer = new.delays.get(key).map_or(&[][..], Vec::as_slice);
        let mut counts: Vec<_> = newer.iter().map(|d| d.count).collect();
        'delays: for delay in delays {
            let mut remaining = delay.count;
            for (next, count) in newer.iter().zip(&mut counts) {
                if remaining == 0 {
                    break;
                }
                if comparisons_left == 0 {
                    old.unknown.push(delay.site);
                    continue 'delays;
                }
                comparisons_left -= 1;
                if let (Some(was), Some(now)) = (delay.nanos, next.nanos)
                    && now >= was
                {
                    let used = remaining.min(*count);
                    *count -= used;
                    remaining -= used;
                }
            }
            if remaining > 0 {
                findings.push(Impact {
                    kind: ImpactKind::Observer,
                    subject: LocalizedText::raw(key.clone()),
                    before: Some(delay.site),
                    after: newer.first().map(|d| d.site),
                });
            }
        }
    }
    for (key, delays) in &new.delays {
        for delay in delays.iter().filter(|d| d.nanos.is_none()) {
            findings.push(Impact {
                kind: ImpactKind::Observer,
                subject: hbs_schema::human_text!("{key} (unknown duration)", "{key}(시간 모름)"),
                before: None,
                after: Some(delay.site),
            });
        }
    }
    let mut available: Vec<_> = new.observers.iter().map(|row| row.count).collect();
    'observers: for prior in &mut old.observers {
        let mut replacement = None;
        for (next, count) in new.observers.iter().zip(&mut available) {
            if comparisons_left == 0 {
                old.unknown.push(prior.site);
                continue 'observers;
            }
            comparisons_left -= 1;
            if *count == 0
                || prior.scope != next.scope
                || prior.mode != next.mode
                || !same_read(&prior.observation.source, &next.observation.source)
            {
                continue;
            }
            replacement = Some(next.site);
            if observation_covers(prior, next) {
                let used = prior.count.min(*count);
                *count -= used;
                prior.count -= used;
                if prior.count == 0 {
                    break;
                }
            }
        }
        if prior.count != 0 {
            findings.push(Impact {
                kind: ImpactKind::Observer,
                subject: LocalizedText::raw(prior.scope.clone()),
                before: Some(prior.site),
                after: replacement,
            });
        }
    }
    PlanImpact {
        findings,
        unknown_before: old.unknown,
        unknown_after: new.unknown,
    }
}

fn value(v: &PlanValue) -> Option<&Value> {
    match v {
        PlanValue::Literal(v) | PlanValue::Default(v) | PlanValue::Dut { value: v, .. } => Some(v),
        _ => None,
    }
}
fn order(a: &PlanValue, b: &PlanValue) -> Option<Ordering> {
    match (value(a)?, value(b)?) {
        (Value::Quantity(a), Value::Quantity(b)) => a.compare(b).ok(),
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        (a, b) if a == b => Some(Ordering::Equal),
        _ => None,
    }
}
fn same_value(a: &PlanValue, b: &PlanValue) -> bool {
    a == b || order(a, b) == Some(Ordering::Equal)
}
fn same_read(a: &ObservedSource, b: &ObservedSource) -> bool {
    match (a, b) {
        (ObservedSource::Reading(a), ObservedSource::Reading(b)) => {
            a.role == b.role
                && a.reading == b.reading
                && a.field == b.field
                && a.args.len() == b.args.len()
                && a.args
                    .iter()
                    .all(|(n, v)| b.args.iter().any(|(m, w)| m == n && same_value(v, w)))
        }
        _ => a == b,
    }
}
fn no_larger(old: Option<&PlanValue>, new: Option<&PlanValue>) -> bool {
    match (old, new) {
        (None, None) => true,
        (Some(a), Some(b)) => same_value(a, b) || order(b, a) == Some(Ordering::Less),
        _ => false,
    }
}
fn observation_covers(old: &Monitor<'_>, new: &Monitor<'_>) -> bool {
    if (old.full && !new.full)
        || !no_larger(old.duration, new.duration)
        || !no_larger(new.delay, old.delay)
        || !no_larger(new.hold, old.hold)
    {
        return false;
    }
    let forbidden = old.mode == ObserveMode::Never;
    use hbs_script::CompareOp;
    let a = &old.observation.test;
    let b = &new.observation.test;
    match (a, b) {
        (
            PlanTestExpr::Near {
                op,
                center,
                tolerance,
            },
            PlanTestExpr::Near {
                op: o,
                center: c,
                tolerance: t,
            },
        ) => {
            op == o
                && same_value(center, c)
                && if forbidden == (*op == CompareOp::Eq) {
                    no_larger(Some(t), Some(tolerance))
                } else {
                    no_larger(Some(tolerance), Some(t))
                }
        }
        (PlanTestExpr::InRange { low, high }, PlanTestExpr::InRange { low: l, high: h }) => {
            if forbidden {
                no_larger(Some(low), Some(l)) && no_larger(Some(h), Some(high))
            } else {
                no_larger(Some(l), Some(low)) && no_larger(Some(high), Some(h))
            }
        }
        (PlanTestExpr::Compare { op, value }, PlanTestExpr::Compare { op: o, value: v }) => {
            op == o
                && (same_value(value, v)
                    || match op {
                        CompareOp::Gt | CompareOp::Ge => {
                            order(v, value)
                                == Some(if forbidden {
                                    Ordering::Less
                                } else {
                                    Ordering::Greater
                                })
                        }
                        CompareOp::Lt | CompareOp::Le => {
                            order(v, value)
                                == Some(if forbidden {
                                    Ordering::Greater
                                } else {
                                    Ordering::Less
                                })
                        }
                        _ => false,
                    })
        }
        _ => a == b,
    }
}

fn site(source: SourceMap, line: u32) -> ImpactSite {
    ImpactSite {
        file: source.file,
        range: source.range,
        line: Some(line),
    }
}
fn facts(input: ImpactInput<'_>) -> Facts<'_> {
    let mut f = Facts::default();
    for (file, d) in input.plan.diagnostics().iter().map(|d| (0, d)).chain(
        input
            .plan
            .foreign_diagnostics()
            .iter()
            .map(|(file, d)| (*file, d)),
    ) {
        if d.kind.0 == "left-held" {
            f.held_ranges.insert((file, d.range.start, d.range.end));
        }
        if matches!(d.severity, Severity::Error | Severity::Unresolved) {
            f.unknown.push(ImpactSite {
                file,
                range: d.range,
                line: None,
            });
        }
    }
    for scope in input.plan.scopes() {
        f.walk(
            input,
            &format!("file.{}.setup", scope.file),
            &scope.setup,
            1,
            &mut BTreeMap::new(),
        );
        f.walk(
            input,
            &format!("file.{}.teardown", scope.file),
            &scope.teardown,
            1,
            &mut BTreeMap::new(),
        );
    }
    for test in input.plan.tests() {
        let name = test.id.as_ref().map_or(test.title.as_str(), |n| n.as_str());
        let scope = format!("{}.{}", test.source.file, name);
        for watch in &test.watches {
            f.observers.push(Monitor {
                site: site(watch.source, watch.step.line),
                scope: format!("{scope}.watch"),
                mode: watch.mode,
                observation: &watch.observation,
                duration: None,
                delay: None,
                hold: watch.hold.as_ref(),
                full: false,
                count: 1,
            });
        }
        for (part, nodes) in [
            ("setup", &test.setup),
            ("body", &test.body),
            ("teardown", &test.teardown),
        ] {
            f.walk(
                input,
                &format!("{scope}.{part}"),
                nodes,
                1,
                &mut BTreeMap::new(),
            );
        }
    }
    f.delays = discharge::intervals(input);
    f
}

impl<'a> Facts<'a> {
    fn add(&mut self, kind: ImpactKind, subject: String, at: ImpactSite, count: u64) {
        self.counts
            .entry((kind, subject))
            .or_default()
            .push(Occurrence { site: at, count });
    }
    fn windows(&mut self, scope: &str, windows: &'a [PlanWindow], count: u64) {
        for window in windows {
            for entry in &window.entries {
                if let WindowEntry::Observer(watch) = entry {
                    self.observers.push(Monitor {
                        site: site(watch.source, watch.step.line),
                        scope: scope.to_owned(),
                        mode: watch.mode,
                        observation: &watch.observation,
                        duration: Some(&window.length),
                        delay: window.delay.as_ref(),
                        hold: watch.hold.as_ref(),
                        full: window.full,
                        count,
                    });
                }
            }
        }
    }
    fn walk(
        &mut self,
        input: ImpactInput<'a>,
        scope: &str,
        nodes: &'a [PlanNode],
        count: u64,
        slots: &mut BTreeMap<SlotId, &'a [PlanValue]>,
    ) {
        for node in nodes {
            let at = site(node.source, node.step.line);
            // The binder marks the stream handle or verb token inside this node.
            let left_held = self
                .held_ranges
                .range((at.file, at.range.start, 0)..=(at.file, at.range.end, usize::MAX))
                .any(|(_, _, end)| *end <= at.range.end);
            match &node.kind {
                PlanNodeKind::Invoke(action) => {
                    self.invoke(input, scope, action, at, count, slots);
                    if left_held {
                        self.add(
                            ImpactKind::Held,
                            format!("{scope}.{}.{}", action.role.as_str(), action.verb.as_str()),
                            at,
                            count,
                        );
                    }
                    self.windows(scope, &action.windows, count);
                }
                PlanNodeKind::Step(step) => self.walk(input, scope, &step.nodes, count, slots),
                PlanNodeKind::Call(call) => {
                    if let CallOrigin::Code { id } = &call.origin {
                        if let Some(command) =
                            input.registry.commands().iter().find(|cmd| &cmd.id == id)
                        {
                            match &command.effects {
                                Effects::Declared(values) | Effects::Derived(values) => {
                                    for effect in values {
                                        let kind = match effect {
                                            EffectClass::Energize => Some(ImpactKind::Energize),
                                            EffectClass::Unguarded => {
                                                Some(ImpactKind::UnguardedOrVendor)
                                            }
                                            _ => None,
                                        };
                                        if let Some(kind) = kind {
                                            self.add(
                                                kind,
                                                format!("{scope}.{}", id.as_text()),
                                                at,
                                                count,
                                            );
                                        }
                                    }
                                }
                                Effects::NotDerivable { .. } => self.unknown.push(at),
                            }
                        } else {
                            self.unknown.push(at);
                        }
                    }
                    self.walk(input, scope, &call.nodes, count, slots);
                    self.windows(scope, &call.windows, count);
                }
                PlanNodeKind::Start(start) => {
                    if left_held {
                        self.add(
                            ImpactKind::Held,
                            format!("{scope}.{}.{}", start.role.as_str(), start.stream.as_str()),
                            at,
                            count,
                        );
                    }
                    self.windows(scope, &start.windows, count);
                }
                PlanNodeKind::Repeat {
                    count: times,
                    nodes,
                } => {
                    let times = value(times).and_then(|v| {
                        if let Value::Int(k) = v {
                            u64::try_from(*k).ok()
                        } else {
                            None
                        }
                    });
                    if let Some(total) = times.and_then(|n| n.checked_mul(count)) {
                        if total != 0 {
                            self.walk(input, scope, nodes, total, slots);
                        }
                    } else {
                        self.unknown.push(at);
                    }
                }
                PlanNodeKind::ForEach {
                    slot,
                    values,
                    nodes,
                } => {
                    if let Some(total) = count.checked_mul(values.len() as u64) {
                        slots.insert(*slot, values);
                        if total != 0 {
                            self.walk(input, scope, nodes, total, slots);
                        }
                        slots.remove(slot);
                    } else {
                        self.unknown.push(at);
                    }
                }
                PlanNodeKind::Window(w) => self.windows(scope, std::slice::from_ref(w), count),
                PlanNodeKind::Check(obs) => self.observers.push(Monitor {
                    site: at,
                    scope: scope.into(),
                    mode: ObserveMode::Expect,
                    observation: obs,
                    duration: None,
                    delay: None,
                    hold: None,
                    full: false,
                    count,
                }),
                PlanNodeKind::WaitUntil {
                    observation,
                    timeout,
                } => self.observers.push(Monitor {
                    site: at,
                    scope: scope.into(),
                    mode: ObserveMode::Expect,
                    observation,
                    duration: Some(timeout),
                    delay: None,
                    hold: None,
                    full: false,
                    count,
                }),
                _ => {}
            }
        }
    }
    fn invoke(
        &mut self,
        input: ImpactInput<'_>,
        scope: &str,
        action: &Invoke,
        at: ImpactSite,
        count: u64,
        slots: &BTreeMap<SlotId, &[PlanValue]>,
    ) -> Option<EffectClass> {
        let key = format!("{scope}.{}.{}", action.role.as_str(), action.verb.as_str());
        if let Some(vendor) = &action.vendor {
            self.add(
                ImpactKind::UnguardedOrVendor,
                format!("{key}.{}", vendor.as_str()),
                at,
                count,
            );
            return None;
        }
        let resolved = input
            .plan
            .roles()
            .iter()
            .find(|r| r.role == action.role)
            .and_then(|role| {
                let ty = input.registry.type_by_id(&role.type_id)?;
                Some((role, ty, ty.verb(&action.verb)?))
            });
        let Some((role, ty, verb)) = resolved else {
            self.unknown.push(at);
            return None;
        };
        let effect = ty.effect_of(&action.verb, role.position.as_ref());
        match effect {
            Some(EffectClass::Energize) => self.add(ImpactKind::Energize, key, at, count),
            Some(EffectClass::Unguarded) => self.add(ImpactKind::UnguardedOrVendor, key, at, count),
            None => self.unknown.push(at),
            _ => {}
        }
        for (name, arg) in &action.args {
            let Some(kind) = verb
                .params
                .iter()
                .find(|p| &p.name == name)
                .and_then(|p| p.limit.as_ref())
            else {
                continue;
            };
            let key = match input.profile.map(|p| p.limit(&action.role, kind)) {
                Some(LimitLookup::Bound(binding)) => format!("{scope}.{}", binding.origin),
                _ => format!("{scope}.{}.{}", action.role.as_str(), kind.as_str()),
            };
            let candidates = match arg {
                PlanValue::Slot(slot) => slots.get(slot).copied().unwrap_or(&[]),
                _ => std::slice::from_ref(arg),
            };
            if candidates.is_empty() {
                self.unknown.push(at);
            }
            for candidate in candidates {
                if let Some(Value::Quantity(quantity)) = value(candidate) {
                    if self
                        .peaks
                        .get(&key)
                        .is_none_or(|p| quantity.compare(&p.value) == Ok(Ordering::Greater))
                    {
                        self.peaks.insert(
                            key.clone(),
                            Peak {
                                site: at,
                                value: quantity.clone(),
                            },
                        );
                    }
                } else {
                    self.unknown.push(at);
                }
            }
        }
        effect
    }
}

//! Action and `start` lines: the role, the member of its type, the arguments bound by name, the
//! declared defaults, the declared ranges, and the static check of the limit-bound values
//! against the role's limits (description document, sections 3.4, 4.3 and 4.7).

use std::cmp::Ordering;

use hbs_bench::LimitLookup;
use hbs_catalog::{Param, Verb};
use hbs_schema::{EffectClass, LimitNote, Name, Spanned, Value, ValueType};
use hbs_script::{Action, Argument, Node, NodeKind, Start, ValueExpr};
use hbs_text::ByteRange;

use crate::bind::{Binder, BoundRole, Ctx, Named, RoleRef};
use crate::kind::PlanKind;
use crate::node::{Invoke, PlanNode, PlanNodeKind, PlanStart, PlanValue, SlotKind, WindowAnchor};
use crate::roles::SafeVerb;
use crate::value::{self, Bound, Known};

/// One argument the line writes, bound to its declaration.
pub(crate) struct Given<'a> {
    pub(crate) name: Name,
    pub(crate) param: &'a Param,
    pub(crate) bound: Bound,
}

/// The arguments a line writes on itself and on its argument lines, in line order.
pub(crate) fn written_arguments<'a>(own: &'a [Argument], node: &'a Node) -> Vec<&'a Argument> {
    let mut written: Vec<&'a Argument> = own.iter().collect();
    for child in &node.children {
        if let NodeKind::ArgumentLine(more) = &child.kind {
            written.extend(more);
        }
    }
    written
}

/// The range from the start of `first` to the end of `last`: `ROLE.VERB`, `ROLE.STREAM`.
pub(crate) fn span(first: ByteRange, last: ByteRange) -> ByteRange {
    ByteRange {
        start: first.start,
        end: last.end,
    }
}

/// The declared defaults of the parameters the line does not write, in declared order, each
/// with its origin (section 3.4).
pub(crate) fn defaults(params: &[Param], given: &[Given<'_>]) -> Vec<(Name, PlanValue)> {
    params
        .iter()
        .filter(|param| !given.iter().any(|written| written.name == param.name))
        .filter_map(|param| {
            let value = param.default.clone()?;
            Some((param.name.clone(), PlanValue::Default(value)))
        })
        .collect()
}

impl<'a> Binder<'a> {
    /// The node of an action line, when every part of it binds: a role of the file's `uses`
    /// lines (or a role parameter of the group) that bound, a verb of its type that the DUT
    /// role may use, and every written argument a declared one with a value of its type, with
    /// no required argument missing. Vendor actions use the separate provider index.
    ///
    /// The limit and range findings judge bound values and keep the node, so that a plan that
    /// does not run still shows what the line meant to do.
    pub(crate) fn action(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        action: &'a Action,
    ) -> Option<PlanNode> {
        let role = self.bound_role(ctx, &action.role)?;
        if let Some(vendor) = &action.vendor {
            let found = crate::descriptor::providers(
                self.registry.vendors(),
                &role.kind.id,
                &vendor.value,
                &action.verb.value,
            );
            let Ok(providers) = found else {
                self.report(
                    ctx,
                    PlanKind::Unresolved,
                    span(vendor.range, action.verb.range),
                );
                return None;
            };
            let params = providers.first()?.params.clone();
            let head = span(action.role.range, action.verb.range);
            let written = written_arguments(&action.args, node);
            let owner = format!(
                "{}.{}.{}",
                role.kind.id.name.as_str(),
                vendor.value.as_str(),
                action.verb.value.as_str()
            );
            let (given, complete) = self.arguments(
                ctx,
                &owner,
                action.primary.as_ref(),
                &written,
                &params,
                head,
            );
            if !complete {
                return None;
            }
            let defaults = defaults(&params, &given);
            let mut args: Vec<_> = given
                .into_iter()
                .map(|given| (given.name, given.bound.value))
                .collect();
            args.extend(defaults);
            self.report(
                ctx,
                PlanKind::VendorAction,
                span(vendor.range, action.verb.range),
            );
            let windows = self.windows_under(ctx, node, WindowAnchor::Action, true, None);
            return self.node(
                ctx,
                node,
                PlanNodeKind::Invoke(Invoke {
                    role: role.name.clone(),
                    vendor: Some(vendor.value.clone()),
                    verb: action.verb.value.clone(),
                    args,
                    below_min: Vec::new(),
                    windows,
                }),
            );
        }
        let Some(verb) = role.kind.verb(&action.verb.value) else {
            self.report(ctx, PlanKind::Unresolved, action.verb.range);
            return None;
        };
        let head = span(action.role.range, action.verb.range);
        let effect = role.kind.effect_of(&verb.name, role.position);
        // A line whose verb resolved counts as a setting for `energize-unset` even when it
        // keeps no node: it meant to set, and its own finding stops the plan (4.13.7 item 2).
        if effect == Some(EffectClass::Setpoint) {
            self.seq.setting(role.name);
        }
        let mut complete = true;
        if let Some(group) = &verb.group
            && !role.offers(group)
        {
            self.report(ctx, PlanKind::GroupMissing, head);
            complete = false;
        }
        let written = written_arguments(&action.args, node);
        let owner = format!("{}.{}", role.kind.id.name.as_str(), verb.name.as_str());
        let (given, arguments_complete) = self.arguments(
            ctx,
            &owner,
            action.primary.as_ref(),
            &written,
            &verb.params,
            head,
        );
        complete &= arguments_complete;
        let mut below_min = Vec::new();
        for argument in &given {
            if let Some(limit) = &argument.param.limit {
                complete &= self.judge(ctx, role.name, limit, argument, head, &mut below_min);
            }
        }
        // FR-FNA-20 (design 7: the plan holds the same limits statically): a limit-bound
        // parameter the line does not write is sent with its declared default, so the default
        // is held against the limit as a written value is, on `ROLE.VERB`.
        if arguments_complete {
            for param in &verb.params {
                let (Some(limit), Some(default)) = (&param.limit, &param.default) else {
                    continue;
                };
                if given.iter().any(|written| written.name == param.name) {
                    continue;
                }
                let filled = Given {
                    name: param.name.clone(),
                    param,
                    bound: Bound {
                        value: PlanValue::Default(default.clone()),
                        known: Known::One(default.clone()),
                        range: head,
                    },
                };
                complete &= self.judge(ctx, role.name, limit, &filled, head, &mut below_min);
            }
        }
        complete &= self.preconditions(ctx, role, verb, head);
        if !complete {
            return None;
        }
        self.judge_effect(ctx, role, verb, effect, head);
        let unconfirmed = self.unconfirmed(role, verb);
        let windows =
            self.windows_under(ctx, node, WindowAnchor::Action, unconfirmed, verb.typical);
        let mut args: Vec<(Name, PlanValue)> = Vec::new();
        let defaults = defaults(&verb.params, &given);
        args.extend(
            given
                .into_iter()
                .map(|given| (given.name, given.bound.value)),
        );
        args.extend(defaults);
        self.node(
            ctx,
            node,
            PlanNodeKind::Invoke(Invoke {
                role: role.name.clone(),
                vendor: None,
                verb: action.verb.value.clone(),
                args,
                below_min,
                windows,
            }),
        )
    }

    /// The node of a `start ROLE.STREAM … as HANDLE` line: a stream of the role's type that
    /// the DUT role may use, its arguments, and the handle as a new slot.
    pub(crate) fn start(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        start: &'a Start,
    ) -> Option<PlanNode> {
        // A handle named as a role would make `h.state` mean two things (contract change P3-C1):
        // the line holds no handle and has no node.
        if self.is_role_name(ctx, &start.handle.value) {
            self.report(ctx, PlanKind::HandleIsRole, start.handle.range);
            return None;
        }
        let role = self.bound_role(ctx, &start.role)?;
        if let Some(session) = role.kind.session(&start.member.value) {
            return self.session_start(ctx, node, start, role, session);
        }
        let Some(stream) = role.kind.stream(&start.member.value) else {
            self.report(ctx, PlanKind::Unresolved, start.member.range);
            return None;
        };
        let head = span(start.role.range, start.member.range);
        let mut complete = true;
        if let Some(group) = &stream.group
            && !role.offers(group)
        {
            self.report(ctx, PlanKind::GroupMissing, head);
            complete = false;
        }
        let written = written_arguments(&start.args, node);
        let owner = format!("{}.{}", role.kind.id.name.as_str(), stream.name.as_str());
        let (given, arguments_complete) = self.arguments(
            ctx,
            &owner,
            start.primary.as_ref(),
            &written,
            &stream.params,
            head,
        );
        // A handle held already (started and not stopped, in line order) is not started again
        // (4.13.1): the line has no node.
        let held = match self.lookup(ctx, &start.handle.value) {
            Some(Named::Slot {
                id,
                kind: SlotKind::Handle,
                ..
            }) => self.seq.held(*id),
            _ => false,
        };
        if held {
            self.report(ctx, PlanKind::StartDuplicate, start.handle.range);
        }
        if !(complete && arguments_complete) || held {
            return None;
        }
        let slot = self.new_slot(ctx, node, &start.handle.value, SlotKind::Handle, None)?;
        self.seq.start(slot, ctx.file, start.handle.range);
        self.handles.push((slot, crate::bind::HandleOf::Stream));
        if let Some((_, rate)) = role
            .kind
            .resources
            .max_rates
            .iter()
            .find(|(name, _)| *name == stream.name)
        {
            self.captures.push(crate::plan::Capture {
                slot,
                max_rate: rate.clone(),
                file: ctx.file,
                handle: ctx.at.unwrap_or(start.handle.range),
            });
        }
        self.declare(
            &start.handle.value,
            Named::Slot {
                id: slot,
                kind: SlotKind::Handle,
                value_type: None,
                known: Known::Unknown,
            },
        );
        // A stream line is no stimulus whose confirmation a `never` could lack (section 3.6),
        // and a stream declares no typical latency.
        let windows = self.windows_under(ctx, node, WindowAnchor::Action, false, None);
        let mut args: Vec<(Name, PlanValue)> = Vec::new();
        let defaults = defaults(&stream.params, &given);
        args.extend(
            given
                .into_iter()
                .map(|given| (given.name, given.bound.value)),
        );
        args.extend(defaults);
        self.node(
            ctx,
            node,
            PlanNodeKind::Start(PlanStart {
                role: role.name.clone(),
                stream: stream.name.clone(),
                args,
                slot,
                windows,
            }),
        )
    }

    /// The role a line names, bound: a name no `uses` line (or role parameter) declares is
    /// `role-unknown` on the role token; a role whose `uses` line did not bind says nothing.
    pub(crate) fn bound_role(&mut self, ctx: &Ctx, role: &Spanned<Name>) -> Option<BoundRole<'a>> {
        match self.role_of(ctx, &role.value) {
            RoleRef::Bound(bound) => Some(bound),
            RoleRef::Unbound => None,
            RoleRef::Unknown => {
                self.report(ctx, PlanKind::RoleUnknown, role.range);
                None
            }
        }
    }

    /// The written arguments bound to the declared parameters, in the order the line writes
    /// them, and whether all bound. An unnamed value binds to the primary parameter
    /// (`primary-undeclared` where none is declared). A name not declared is `arg-unknown`, a
    /// name written again `arg-duplicate` on the later one, and a required parameter not
    /// written `arg-missing` on `head`, one per parameter in declared order. A value outside
    /// its declared range is `range-exceeded` on the value (the argument stays bound).
    ///
    /// `owner` names the member (`type.member`) for the words of a value's finding.
    pub(crate) fn arguments<'p>(
        &mut self,
        ctx: &Ctx,
        owner: &str,
        primary: Option<&'a Spanned<ValueExpr>>,
        written: &[&'a Argument],
        params: &'p [Param],
        head: ByteRange,
    ) -> (Vec<Given<'p>>, bool) {
        let mut complete = true;
        let mut given: Vec<Given<'p>> = Vec::new();
        // The parameters the line writes, bound or not: a written one is never missing.
        let mut names: Vec<&Name> = Vec::new();
        if let Some(primary) = primary {
            match params.iter().find(|param| param.primary) {
                Some(param) => {
                    names.push(&param.name);
                    self.arg_place = Some((owner.to_owned(), param.name.clone()));
                    let bound = self.value(ctx, primary, &param.value_type);
                    self.arg_place = None;
                    match bound {
                        Some(bound) => given.push(Given {
                            name: param.name.clone(),
                            param,
                            bound,
                        }),
                        None => complete = false,
                    }
                }
                None => {
                    self.report(ctx, PlanKind::PrimaryUndeclared, primary.range);
                    complete = false;
                }
            }
        }
        for argument in written {
            let name = &argument.name.value;
            let Some(param) = params.iter().find(|param| param.name == *name) else {
                self.report(ctx, PlanKind::ArgUnknown, argument.name.range);
                complete = false;
                continue;
            };
            if names.contains(&name) {
                self.report(ctx, PlanKind::ArgDuplicate, argument.name.range);
                complete = false;
                continue;
            }
            names.push(name);
            self.arg_place = Some((owner.to_owned(), name.clone()));
            let bound = self.value(ctx, &argument.value, &param.value_type);
            self.arg_place = None;
            match bound {
                Some(bound) => given.push(Given {
                    name: name.clone(),
                    param,
                    bound,
                }),
                None => complete = false,
            }
        }
        for param in params {
            if param.required && !names.contains(&&param.name) {
                self.report(ctx, PlanKind::ArgMissing, head);
                complete = false;
            }
        }
        for argument in &given {
            if let Some((low, high)) = &argument.param.range {
                let place = &argument.param.value_type;
                complete &= self.in_range(ctx, &argument.bound, place, low, high);
            }
        }
        (given, complete)
    }

    /// Whether every known value of `bound` is in the range `low ..= high`. Outside is
    /// `range-exceeded` on the value and keeps the line; a value the range cannot be compared
    /// with is the comparison's finding and does not. A `$dut` value is held against the
    /// range for every listed profile of the check too, the finding with that profile
    /// (FR-FNA-13); those findings do not take the line's node.
    pub(crate) fn in_range(
        &mut self,
        ctx: &Ctx,
        bound: &Bound,
        place: &ValueType,
        low: &Value,
        high: &Value,
    ) -> bool {
        let mut comparable = true;
        let mut check = |binder: &mut Self, file: usize, at: ByteRange, value: &Value| {
            if let Some(kind) = value::range_fault(value, low, high) {
                binder.findings.report(file, kind, at);
                if kind != PlanKind::RangeExceeded {
                    comparable = false;
                }
            }
        };
        match &bound.known {
            Known::One(value) => check(self, ctx.file, ctx.at.unwrap_or(bound.range), value),
            Known::Each(located) => {
                for at in located {
                    check(self, at.file, at.range, &at.value);
                }
            }
            Known::Unknown => {}
        }
        for (profile, value) in value::listed_values(self.listed, &ctx.check, bound, place) {
            if let Some(kind) = value::range_fault(&value, low, high) {
                let data = value::profile_data(profile, None);
                self.report_with(ctx, kind, bound.range, data);
            }
        }
        comparable
    }

    /// The readings the verb reads before every call: each of their fields that is held
    /// against a limit kind needs a binding of that kind for the role (`limit-unbound` on
    /// `head`). `false` when the type does not have such a reading (`unresolved` on `head`).
    /// Without a profile no limit is looked at.
    fn preconditions(
        &mut self,
        ctx: &Ctx,
        role: BoundRole<'a>,
        verb: &Verb,
        head: ByteRange,
    ) -> bool {
        let mut complete = true;
        for name in &verb.requires_fresh {
            let Some(reading) = role.kind.reading(name) else {
                self.report(ctx, PlanKind::Unresolved, head);
                complete = false;
                continue;
            };
            let Some(dut) = self.dut else {
                continue;
            };
            for field in &reading.fields {
                let Some(limit) = &field.limit else {
                    continue;
                };
                if !matches!(dut.limit(role.name, limit), LimitLookup::Bound(_)) {
                    self.report(ctx, PlanKind::LimitUnbound, head);
                }
            }
        }
        complete
    }

    /// The value of a limit-bound argument against the role's binding of the limit kind, for
    /// every value it can have, in the order of the guard's rules (`hbs_engine.md` 6.1): a
    /// value that cannot be held against the binding, a value below zero (`limit-negative`,
    /// unless the binding's `min` is written below zero: judgment D-25, [`takes_negative`]), a
    /// value above the maximum (`limit-exceeded` with its note), a value below the minimum
    /// (allowed, its note pushed to `below_min`). No binding of the kind is `limit-unbound` on
    /// `head`. A slot's value is the guard's matter at run time (annex A 4.8).
    ///
    /// `false` only when a value cannot be held against the binding (a finding on the value):
    /// then the line has no node. Without a profile no limit is looked at.
    pub(crate) fn judge(
        &mut self,
        ctx: &Ctx,
        role: &Name,
        limit_kind: &Name,
        argument: &Given<'_>,
        head: ByteRange,
        below_min: &mut Vec<LimitNote>,
    ) -> bool {
        let Some(dut) = self.dut else {
            return true;
        };
        let binding = match dut.limit(role, limit_kind) {
            LimitLookup::Bound(binding) => binding,
            LimitLookup::Unbound | LimitLookup::NoSuchRole => {
                self.report(ctx, PlanKind::LimitUnbound, head);
                return true;
            }
        };
        let from = format!("arg:{}", argument.name.as_str());
        let bound = &argument.bound;
        let values: Vec<(usize, ByteRange, Value)> = match &bound.known {
            Known::One(value) => vec![(ctx.file, ctx.at.unwrap_or(bound.range), value.clone())],
            Known::Each(located) => located
                .iter()
                .map(|at| (at.file, at.range, at.value.clone()))
                .collect(),
            Known::Unknown => Vec::new(),
        };
        let mut comparable = true;
        for (file, range, value) in values {
            let Value::Quantity(got) = value else {
                self.findings.report(file, PlanKind::ValueType, range);
                comparable = false;
                continue;
            };
            let to_max = got.compare(&binding.max);
            let to_min = binding.min.as_ref().map(|min| got.compare(min)).transpose();
            let (to_max, to_min) = match (to_max, to_min) {
                (Ok(to_max), Ok(to_min)) => (to_max, to_min),
                (Err(error), _) | (_, Err(error)) => {
                    let kind = value::quantity_fault(&error, PlanKind::ValueType);
                    self.findings.report(file, kind, range);
                    comparable = false;
                    continue;
                }
            };
            if got.value.mantissa() < 0 && !takes_negative(&binding) {
                self.findings.report(file, PlanKind::LimitNegative, range);
                continue;
            }
            if to_max == Ordering::Greater {
                self.findings.limit_exceeded(
                    file,
                    range,
                    LimitNote {
                        limit: binding.origin.clone(),
                        limit_kind: limit_kind.clone(),
                        bound: binding.max.clone(),
                        got: got.clone(),
                        from: from.clone(),
                    },
                );
                continue;
            }
            if let (Some(Ordering::Less), Some(bound), Some(limit)) =
                (to_min, &binding.min, &binding.min_origin)
            {
                below_min.push(LimitNote {
                    limit: limit.clone(),
                    limit_kind: limit_kind.clone(),
                    bound: bound.clone(),
                    got: got.clone(),
                    from: from.clone(),
                });
            }
        }
        self.judge_listed(ctx, role, limit_kind, argument, &from);
        comparable
    }

    /// FR-FNA-13 (design 6.7, CHK-6): a `$dut` value held against a limit is held, for each
    /// listed profile of the check, against that profile's binding of the limit kind for the
    /// role, in the order of the guard's rules: below zero is `limit-negative`, above the
    /// maximum `limit-exceeded`, each with `Profile { profile, limit }` (the note for
    /// `limit-exceeded`, section 4.12). A value that cannot be held against that binding is the
    /// comparison's finding with the profile. A profile without a binding of the kind, or
    /// without the value, says nothing here: what it lacks has its own finding or is the
    /// guard's at run time. These findings do not take the line's node: the run's profile
    /// binds it.
    fn judge_listed(
        &mut self,
        ctx: &Ctx,
        role: &Name,
        limit_kind: &Name,
        argument: &Given<'_>,
        from: &str,
    ) {
        let place = &argument.param.value_type;
        let bound = &argument.bound;
        for (profile, value) in value::listed_values(self.listed, &ctx.check, bound, place) {
            let LimitLookup::Bound(binding) = profile.limit(role, limit_kind) else {
                continue;
            };
            let Value::Quantity(got) = value else {
                continue;
            };
            match got.compare(&binding.max) {
                Err(error) => {
                    let kind = value::quantity_fault(&error, PlanKind::ValueType);
                    let data = value::profile_data(profile, None);
                    self.report_with(ctx, kind, bound.range, data);
                }
                Ok(_) if got.value.mantissa() < 0 && !takes_negative(&binding) => {
                    let data = value::profile_data(profile, None);
                    self.report_with(ctx, PlanKind::LimitNegative, bound.range, data);
                }
                Ok(Ordering::Greater) => {
                    let note = LimitNote {
                        limit: binding.origin.clone(),
                        limit_kind: limit_kind.clone(),
                        bound: binding.max.clone(),
                        got: got.clone(),
                        from: from.to_owned(),
                    };
                    let data = value::profile_data(profile, Some(note));
                    self.report_with(ctx, PlanKind::LimitExceeded, bound.range, data);
                }
                Ok(_) => {}
            }
        }
    }

    /// The checks of a bound action line by the verb's effect on the role (4.13.1), and the
    /// state pair it takes or lets go: an energizing verb that reads limit-bound values before
    /// it needs an earlier setting of the role (`energize-unset` on `head`, OD-43 (a)); an
    /// `unguarded` verb needs the profile's allowance (`unguarded-not-allowed` on `head`). A
    /// verb of a state pair (`Verb::pair`) takes it unless it is the role's safe verb, which
    /// lets it go; a role whose safe verb is not known (a plan without a profile) is not
    /// looked at (4.13, the head).
    fn judge_effect(
        &mut self,
        ctx: &Ctx,
        role: BoundRole<'a>,
        verb: &Verb,
        effect: Option<EffectClass>,
        head: ByteRange,
    ) {
        if effect == Some(EffectClass::Energize) && !self.seq.is_set(role.name) {
            let bound_fields = verb.requires_fresh.iter().any(|name| {
                role.kind
                    .reading(name)
                    .is_some_and(|reading| reading.fields.iter().any(|field| field.limit.is_some()))
            });
            if bound_fields {
                self.report(ctx, PlanKind::EnergizeUnset, head);
            }
        }
        if effect == Some(EffectClass::Unguarded)
            && let Some(dut) = self.dut
        {
            let allowed = dut.allow_unguarded.iter().any(|allowed| {
                allowed.role == *role.name && allowed.vendor.is_none() && allowed.verb == verb.name
            });
            if !allowed {
                self.report(ctx, PlanKind::UnguardedNotAllowed, head);
            }
        }
        if let Some(pair) = &verb.pair {
            match role.safe {
                SafeVerb::NotKnown => {}
                SafeVerb::Verb(safe) if *safe == verb.name => self.seq.release(role.name, pair),
                SafeVerb::Verb(_) | SafeVerb::None => {
                    self.seq.take(role.name, pair, ctx.file, head);
                }
            }
        }
    }

    /// Whether what `verb` does on `role` is not confirmed by a reading the DUT role is
    /// guaranteed (section 3.6, S2-C decisions 39 item 1): the verb declares no
    /// `confirmed_by`, or a capability group the confirming reading's origin may rest on is
    /// one the DUT role does not need. Those groups are the reading's own group, and every
    /// memberless group of the type: a memberless group (a capability mark, `relay`'s
    /// `readback`) declares no member, so the type does not say which readings it raises, and
    /// a confirmation the declarations do not guarantee is no confirmation. Without a profile
    /// no group is guaranteed.
    pub(crate) fn unconfirmed(&self, role: BoundRole<'a>, verb: &Verb) -> bool {
        let Some(confirming) = &verb.confirmed_by else {
            return true;
        };
        let Some(reading) = role.kind.reading(confirming) else {
            return true;
        };
        let kind = role.kind;
        let needed = |group: &Name| role.needs.is_some_and(|needs| needs.contains(group));
        let of = |group: &Name| {
            let named = |member: &Option<Name>| member.as_ref() == Some(group);
            kind.verbs.iter().any(|verb| named(&verb.group))
                || kind.readings.iter().any(|reading| named(&reading.group))
                || kind.streams.iter().any(|stream| named(&stream.group))
        };
        let marks = kind.groups.iter().filter(|group| !of(group));
        reading
            .group
            .iter()
            .chain(marks)
            .any(|group| !needed(group))
    }
}

/// Judgment D-25: a value below zero of a limit-bound argument is taken only when the DUT
/// limit it is held against writes a `min` below zero (a gauge pressure from -2 kPa). Every
/// other binding refuses it (`limit-negative`), as before.
fn takes_negative(binding: &hbs_bench::LimitBinding) -> bool {
    binding
        .min
        .as_ref()
        .is_some_and(|min| min.value.mantissa() < 0)
}

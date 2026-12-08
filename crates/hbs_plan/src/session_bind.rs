//! The binding of the session forms (contract change P3-C1, ADR 0061; `hbs_plan.md`, "P3-C1";
//! package P3-N1): a session's `start`, `update HANDLE ARGS`, a handle read `h.state` or
//! `h.<field>`, and an `attach` of a session. Each line that binds one carries the stage refusal
//! `not-in-this-stage` until the engine runs sessions (P3-N2).

use hbs_catalog::session::{Ends, Session, state_field};
use hbs_schema::{LimitNote, Name, Spanned};
use hbs_script::{Argument, Node, Start};
use hbs_text::ByteRange;

use crate::action::{Given, defaults, span, written_arguments};
use crate::bind::{Binder, BoundRole, Ctx, HandleOf, Named};
use crate::kind::PlanKind;
use crate::node::{
    ObservedSource, PlanNode, PlanNodeKind, PlanValue, SlotId, SlotKind, WindowAnchor,
};
use crate::observe::Source;
use crate::session::{HandleField, HandleRead, PlanSessionStart, PlanUpdate};
use crate::value::{Bound, Known};

impl<'a> Binder<'a> {
    /// `start ROLE.SESSION … as HANDLE` (`hbs_plan.md`, "P3-C1", the session's `start`): the
    /// arguments bound as an action's (type, unit, range, default, primary argument, limit), the
    /// group the role must offer, a handle not held already (`start-duplicate`), and no more held
    /// handles of the declaration on the role than its `max_live` (`session-max-live` on the
    /// handle: no node, no handle).
    pub(crate) fn session_start(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        start: &'a Start,
        role: BoundRole<'a>,
        session: &'a Session,
    ) -> Option<PlanNode> {
        let head = span(start.role.range, start.member.range);
        let mut complete = true;
        if let Some(group) = &session.group
            && !role.offers(group)
        {
            self.report(ctx, PlanKind::GroupMissing, head);
            complete = false;
        }
        let written = written_arguments(&start.args, node);
        let owner = format!("{}.{}", role.kind.id.name.as_str(), session.name.as_str());
        let (given, arguments_complete) = self.arguments(
            ctx,
            &owner,
            start.primary.as_ref(),
            &written,
            &session.params,
            head,
        );
        complete &= arguments_complete;
        let mut below_min: Vec<LimitNote> = Vec::new();
        complete &= self.limits(ctx, role, &session.params, &given, head, &mut below_min);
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
            return None;
        }
        let live = self.seq.live(role.name, &session.name);
        if u32::try_from(live).unwrap_or(u32::MAX) >= session.max_live {
            self.report(ctx, PlanKind::SessionMaxLive, start.handle.range);
            return None;
        }
        if !complete {
            return None;
        }
        let slot = self.new_slot(ctx, node, &start.handle.value, SlotKind::Handle, None)?;
        self.seq.start_session(
            slot,
            ctx.file,
            ctx.at.unwrap_or(start.handle.range),
            role.name.clone(),
            session.name.clone(),
        );
        self.declare(
            &start.handle.value,
            Named::Slot {
                id: slot,
                kind: SlotKind::Handle,
                value_type: None,
                known: Known::Unknown,
            },
        );
        self.handles.push((
            slot,
            HandleOf::Session {
                role: role.name.clone(),
                session: session.name.clone(),
            },
        ));
        let windows = self.windows_under(ctx, node, WindowAnchor::Action, false, None);
        let mut args: Vec<(Name, PlanValue)> = Vec::new();
        let filled = defaults(&session.params, &given);
        args.extend(
            given
                .into_iter()
                .map(|given| (given.name, given.bound.value)),
        );
        args.extend(filled);
        // The host does not read a table file or keep an artifact in this stage.
        if !session.tables.is_empty() || !session.artifacts.is_empty() {
            self.stage_refuse_at(ctx, node.range);
        }
        self.node(
            ctx,
            node,
            PlanNodeKind::StartSession(PlanSessionStart {
                role: role.name.clone(),
                session: session.name.clone(),
                args,
                slot,
                windows,
            }),
        )
    }

    /// The written limit-bound arguments, and the declared defaults of the limit-bound
    /// parameters the line does not write, held against the role's limits (as an action's).
    fn limits(
        &mut self,
        ctx: &Ctx,
        role: BoundRole<'a>,
        params: &'a [hbs_catalog::Param],
        given: &[Given<'a>],
        head: ByteRange,
        below_min: &mut Vec<LimitNote>,
    ) -> bool {
        let mut complete = true;
        for argument in given {
            if let Some(limit) = &argument.param.limit {
                complete &= self.judge(ctx, role.name, limit, argument, head, below_min);
            }
        }
        for param in params {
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
            complete &= self.judge(ctx, role.name, limit, &filled, head, below_min);
        }
        complete
    }

    /// `update HANDLE ARGS` (`hbs_plan.md`, "P3-C1"): the handle is one a `start` holds at this
    /// line (`stop-without-start` on the handle; the arguments are not looked at), of a session
    /// (`handle-not-session`), and the line writes one argument or more, each one the session
    /// declares in `update` (`update-not-allowed`); a name the session does not declare is
    /// `arg-unknown`. The values bind as the session's arguments, limits included.
    pub(crate) fn update(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        update: &'a hbs_script::session::Update,
    ) -> Option<PlanNode> {
        let handle = &update.handle;
        let slot = match self.lookup(ctx, &handle.value) {
            Some(Named::Slot {
                id,
                kind: SlotKind::Handle,
                ..
            }) => Some(*id),
            _ => None,
        };
        let Some(slot) = slot.filter(|slot| self.seq.held(*slot)) else {
            self.report(ctx, PlanKind::StopWithoutStart, handle.range);
            return None;
        };
        let (role_name, session_name) = match self.handle_of(slot) {
            Some(HandleOf::Session { role, session }) => (role.clone(), session.clone()),
            _ => {
                self.report(ctx, PlanKind::HandleNotSession, handle.range);
                return None;
            }
        };
        let role = self.run_role(&role_name)?;
        let session = role.kind.session(&session_name)?;
        let written = written_arguments(&update.args, node);
        if update.primary.is_none() && written.is_empty() {
            self.report(ctx, PlanKind::UpdateNotAllowed, handle.range);
            return None;
        }
        let mut complete = true;
        let mut allowed: Vec<&'a Argument> = Vec::new();
        for argument in written {
            let declared = session
                .params
                .iter()
                .any(|param| param.name == argument.name.value);
            if declared && !session.update.contains(&argument.name.value) {
                self.report(ctx, PlanKind::UpdateNotAllowed, argument.name.range);
                complete = false;
                continue;
            }
            allowed.push(argument);
        }
        // An update changes the arguments it writes: none of the others is missing.
        let params: Vec<hbs_catalog::Param> = session
            .params
            .iter()
            .filter(|param| session.update.contains(&param.name))
            .map(|param| hbs_catalog::Param {
                required: false,
                ..param.clone()
            })
            .collect();
        let head = ByteRange {
            start: node.range.start,
            end: handle.range.end,
        };
        let owner = format!("{}.{}", role.kind.id.name.as_str(), session.name.as_str());
        let (given, arguments_complete) = self.arguments(
            ctx,
            &owner,
            update.primary.as_ref(),
            &allowed,
            &params,
            head,
        );
        complete &= arguments_complete;
        let mut below_min = Vec::new();
        for argument in &given {
            if let Some(limit) = &argument.param.limit {
                complete &= self.judge(ctx, role.name, limit, argument, head, &mut below_min);
            }
        }
        if !complete {
            return None;
        }
        let windows = self.windows_under(ctx, node, WindowAnchor::Action, false, None);
        let args = given
            .into_iter()
            .map(|given| (given.name, given.bound.value))
            .collect();
        self.node(
            ctx,
            node,
            PlanNodeKind::Update(PlanUpdate {
                slot,
                args,
                windows,
            }),
        )
    }

    /// `attach-no-artifact` (a warning) on the handle of an `attach` of a session that declares
    /// no artifact. The line keeps its node.
    pub(crate) fn attach_artifacts(&mut self, ctx: &Ctx, slot: SlotId, handle: ByteRange) {
        let Some(HandleOf::Session { role, session }) = self.handle_of(slot).cloned() else {
            return;
        };
        let declared = self
            .run_role(&role)
            .and_then(|role| role.kind.session(&session))
            .is_some_and(|session| !session.artifacts.is_empty());
        if !declared {
            self.report(ctx, PlanKind::AttachNoArtifact, handle);
        }
    }

    /// The source `X.Y[.Z] ARGS` whose first name `X` is a handle in scope (`hbs_plan.md`,
    /// "P3-C1", the first name of a source): `None` when `X` is no handle, so the source is a
    /// role's reading. A stream's handle is `handle-not-session` on `X`; a handle read takes no
    /// argument (`arg-unknown`) and no third name (`field-unknown`). `h.state` is the session's
    /// state, read once a `start` made `h`; `h.<field>` a field the session declares
    /// (`field-unknown`), read while `h` is held (`stop-without-start` on `X`).
    pub(crate) fn handle_source(
        &mut self,
        ctx: &Ctx,
        first: &Spanned<Name>,
        second: &Spanned<Name>,
        third: Option<&Spanned<Name>>,
        args: &[Argument],
    ) -> Option<Option<Source>> {
        let slot = match self.lookup(ctx, &first.value) {
            Some(Named::Slot {
                id,
                kind: SlotKind::Handle,
                ..
            }) => *id,
            _ => return None,
        };
        let Some(HandleOf::Session { role, session }) = self.handle_of(slot).cloned() else {
            self.report(ctx, PlanKind::HandleNotSession, first.range);
            return Some(None);
        };
        if let Some(argument) = args.first() {
            self.report(ctx, PlanKind::ArgUnknown, argument.name.range);
            return Some(None);
        }
        if let Some(third) = third {
            self.report(ctx, PlanKind::FieldUnknown, third.range);
            return Some(None);
        }
        // A handle the binding made names a session of its role's type; were it not found, the line
        // has no source rather than a role's reading.
        let Some(declared) = self
            .run_role(&role)
            .and_then(|role| role.kind.session(&session))
        else {
            return Some(None);
        };
        let (field, value_type, poll_period) =
            if second.value.as_str() == hbs_catalog::session::STATE {
                (HandleField::State, state_field().value_type, None)
            } else {
                let Some(found) = declared
                    .fields
                    .iter()
                    .find(|field| field.field.name == second.value)
                else {
                    self.report(ctx, PlanKind::FieldUnknown, second.range);
                    return Some(None);
                };
                if !self.seq.held(slot) {
                    self.report(ctx, PlanKind::StopWithoutStart, first.range);
                    return Some(None);
                }
                (
                    HandleField::Field(found.field.name.clone()),
                    found.field.value_type.clone(),
                    declared.poll_period,
                )
            };
        let never_finishes =
            matches!(field, HandleField::State) && declared.ends == Ends::UntilStop;
        Some(Some(Source {
            source: ObservedSource::Handle(HandleRead {
                slot,
                role,
                session,
                field,
                poll_period,
            }),
            value_type: Some(value_type),
            event: false,
            range: span(first.range, second.range),
            sensitive: false,
            never_finishes,
        }))
    }
}

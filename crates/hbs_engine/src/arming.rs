//! Declared protection checks, with a bounded undo sequence after partial application.

use crate::run::{Context, unexpected};
use crate::session::{Session, reason};
use crate::{
    ArmRequest, CallReply, CallSerial, EngineError, Observed, WATCHDOG_MIN_PERIOD, WATCHDOG_PERIOD,
};
use hbs_bench::LimitLookup;
use hbs_catalog::{EffectDecl, Protects, ReadingClass};
use hbs_schema::{Decimal, Detail, Dimension, EffectClass, Name, Nanos, Quantity, Value};
use std::cmp::Ordering;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub(crate) enum Operation {
    Health(Name),
    Read {
        check: usize,
        prior: bool,
        restore: bool,
    },
    Write {
        check: usize,
        restore: bool,
    },
}

#[derive(Clone, Debug)]
pub(crate) enum Pending {
    Health {
        device: Name,
        sent: Nanos,
    },
    Call {
        serial: CallSerial,
        sent: Nanos,
        operation: Operation,
    },
}

#[derive(Clone, Debug)]
struct Bound {
    param: Name,
    field: Option<Name>,
    maximum: Quantity,
    nominal: Option<Quantity>,
    watchdog: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Check {
    pub(crate) role: Name,
    pub(crate) verb: Name,
    pub(crate) reading: Option<Name>,
    pub(crate) desired: Vec<(Name, Value)>,
    original: Option<Vec<(Name, Value)>>,
    bounds: Vec<Bound>,
    touched: bool,
    watchdog: bool,
    /// For a watchdog: the field of the readback that tells it is armed and the word that
    /// means armed, as the type declares them (`armed`, judgment D-26).
    armed: Option<(Name, Name)>,
}

#[derive(Clone, Debug)]
pub(crate) struct Arming {
    pub(crate) checks: Vec<Check>,
    pub(crate) pending: Option<Pending>,
    queue: VecDeque<Operation>,
    pub(crate) notes: Vec<String>,
    pub(crate) failure: Option<Detail>,
    pub(crate) restoration_failed: bool,
}

fn watchdog_quantity(cx: &Context) -> Result<Quantity, Detail> {
    let unit = cx
        .registry
        .units()
        .lookup("s")
        .cloned()
        .ok_or_else(|| reason("protection_unconfirmed", "duration unit s is undeclared"))?;
    let value =
        Decimal::from_parts(i128::from(WATCHDOG_PERIOD.0 / 1_000_000_000), 0).ok_or_else(|| {
            reason(
                "protection_unconfirmed",
                "watchdog duration cannot be represented",
            )
        })?;
    Ok(Quantity { value, unit })
}

impl Arming {
    pub(crate) fn new(
        cx: &Context,
        session: &Session,
        request: ArmRequest,
    ) -> Result<Self, Detail> {
        session.check_arm(cx, &request)?;
        let mut arming = Self::prepare(cx, session, Some(&request.approve_unreadable_protection))?;
        if let Some(permit) = &request.permit {
            Self::check_permit_packs(cx, session)?;
            let roles = crate::session::selected_power_roles(
                cx,
                cx.script()
                    .map_err(|e| reason("permit_plan_unfit", format!("{e:?}")))?,
            )
            .map_err(|e| reason("permit_plan_unfit", format!("{e:?}")))?;
            arming.check_unattended(cx, session, &roles, permit.without_watchdog, false)?;
        }
        arming.notes.push(format!(
            "approved_unreadable={:?}; approved_unverified={:?}; without_watchdog={}",
            request.approve_unreadable_protection,
            request.approve_unverified_safety,
            request.permit.as_ref().is_some_and(|p| p.without_watchdog)
        ));
        Ok(arming)
    }

    /// A preview returns only data and never installs an arming operation in a session.
    pub(crate) fn preview(
        cx: &Context,
        session: &Session,
    ) -> Result<Vec<crate::ProtectionPreview>, Detail> {
        Ok(Self::prepare(cx, session, None)?
            .checks
            .into_iter()
            .map(|check| crate::ProtectionPreview {
                role: check.role,
                verb: check.verb,
                requested: check.desired,
                readback: check.reading,
            })
            .collect())
    }
    fn prepare(cx: &Context, session: &Session, approved: Option<&[Name]>) -> Result<Self, Detail> {
        let mut checks = Vec::new();
        let mut queue = VecDeque::new();
        let mut notes = Vec::new();
        for device in &session.devices {
            let description = &device.description;
            let connection = session
                .description
                .connections
                .iter()
                .find(|c| c.name == description.connection)
                .ok_or_else(|| reason("safety_bound_unknown", "missing connection"))?;
            notes.push(format!("{}: request_ms={}; t1_ms={}; t2_ms={}; eof_ms={:?}; latency_ms={:?}; worst_safe_ms={:?}",
                description.name.as_str(), connection.request_deadline_ms, connection.request_deadline_ms.max(crate::T1_MS),
                connection.request_deadline_ms.max(crate::T2_MS), connection.eof_finish_ms, connection.latency_bound_ms, device.budget_ms.as_ref().ok()));
            if description.health_declared {
                queue.push_back(Operation::Health(description.name.clone()));
            } else {
                notes.push(format!("{}: health=not_checked", description.name.as_str()));
            }
            for opened in session
                .opened
                .iter()
                .filter(|r| description.roles.iter().any(|d| d.role == r.role))
            {
                let kind = cx
                    .kind(&opened.role)
                    .map_err(|e| reason("protection_unconfirmed", format!("{e:?}")))?;
                for verb in &kind.verbs {
                    let Some(group) = &verb.group else {
                        continue;
                    };
                    // What a group protects is the type's declaration, never its name
                    // (judgment D-26): a group that declares nothing is an ordinary group,
                    // which arming neither writes nor refuses.
                    let Some(protects) = kind.protects(group) else {
                        continue;
                    };
                    let watchdog = matches!(protects, Protects::Watchdog { .. });
                    if !opened.groups.contains(group)
                        || verb.effect != EffectDecl::Always(EffectClass::Setpoint)
                    {
                        continue;
                    }
                    if !cx
                        .registry
                        .pack_of_type(&kind.id)
                        .is_some_and(|pack| pack.state == hbs_catalog::PackState::Product)
                    {
                        return Err(reason(
                            "pack_not_allowed",
                            format!(
                                "{}.{}: protection or watchdog writes require a verified product type",
                                opened.role.as_str(),
                                verb.name.as_str()
                            ),
                        ));
                    }
                    // Whether a watchdog is armed is known only from what its type declares;
                    // without the declaration it is not known, and that is not taken as armed.
                    let armed = match protects {
                        Protects::Hardware => None,
                        Protects::Watchdog { armed: Some(armed) } => Some(armed),
                        Protects::Watchdog { armed: None } => {
                            return Err(reason(
                                "protection_unconfirmed",
                                format!(
                                    "{}.{}: the type {} declares no armed state of its watchdog group {}",
                                    opened.role.as_str(),
                                    verb.name.as_str(),
                                    kind.id,
                                    group.as_str()
                                ),
                            ));
                        }
                    };
                    let mut bounds = Vec::new();
                    let mut desired = Vec::new();
                    let declared = if description.protection_readback {
                        verb.confirmed_by
                            .as_ref()
                            .and_then(|name| kind.reading(name))
                            .filter(|reading| {
                                reading.class == ReadingClass::Level
                                    && reading
                                        .group
                                        .as_ref()
                                        .is_none_or(|g| opened.groups.contains(g))
                            })
                    } else {
                        None
                    };
                    for param in &verb.params {
                        let (maximum, nominal) = if watchdog {
                            if param.value_type
                                != hbs_schema::ValueType::Quantity(Dimension::Duration)
                            {
                                return Err(reason(
                                    "protection_unconfirmed",
                                    "watchdog parameter is not a declared duration",
                                ));
                            }
                            (watchdog_quantity(cx)?, None)
                        } else {
                            let limit = param.limit.as_ref().ok_or_else(|| {
                                reason(
                                    "protection_unconfirmed",
                                    "protection parameter has no limit binding",
                                )
                            })?;
                            let LimitLookup::Bound(binding) = cx.dut.limit(&opened.role, limit)
                            else {
                                return Err(reason(
                                    "protection_unconfirmed",
                                    format!("{}: unbound protection limit", opened.role.as_str()),
                                ));
                            };
                            let mut maximum = binding.max;
                            if let Some(rating) = opened.ratings.iter().find(|r| r.kind == *limit) {
                                match rating.max.compare(&maximum) {
                                    Ok(Ordering::Less) => maximum = rating.max.clone(),
                                    Ok(_) => {}
                                    Err(_) => {
                                        return Err(reason(
                                            "protection_unconfirmed",
                                            "incomparable instrument rating",
                                        ));
                                    }
                                }
                            }
                            let nominal = cx
                                .dut
                                .roles
                                .iter()
                                .find(|r| r.name == opened.role)
                                .and_then(|r| r.feeds.as_ref())
                                .and_then(|feed| cx.dut.rails.iter().find(|r| r.name == *feed))
                                .map(|rail| &rail.nominal)
                                .filter(|q| q.unit.dimension == maximum.unit.dimension)
                                .cloned();
                            (maximum, nominal)
                        };
                        let field = declared
                            .and_then(|reading| {
                                reading.fields.iter().find(|field| {
                                    if watchdog {
                                        field.name == param.name
                                            && field.value_type == param.value_type
                                    } else {
                                        field.limit == param.limit
                                            && field.value_type == param.value_type
                                    }
                                })
                            })
                            .map(|field| field.name.clone());
                        desired.push((param.name.clone(), Value::Quantity(maximum.clone())));
                        bounds.push(Bound {
                            param: param.name.clone(),
                            field,
                            maximum,
                            nominal,
                            watchdog,
                        });
                    }
                    if bounds.is_empty() {
                        return Err(reason(
                            "protection_unconfirmed",
                            "protection action has no bound parameters",
                        ));
                    }
                    let reading = declared
                        .filter(|_| bounds.iter().all(|bound| bound.field.is_some()))
                        .map(|r| r.name.clone());
                    // A readback confirms a watchdog only when it reads the declared armed
                    // state: the declared reading, with its field.
                    if let (Some(armed), Some(readback)) =
                        (armed, declared.filter(|_| reading.is_some()))
                        && (armed.reading != readback.name
                            || !readback
                                .fields
                                .iter()
                                .any(|field| field.name == armed.field))
                    {
                        return Err(reason(
                            "protection_unconfirmed",
                            format!(
                                "{}.{}: the armed state {}.{} is not read by {}, the reading that confirms it",
                                opened.role.as_str(),
                                verb.name.as_str(),
                                armed.reading.as_str(),
                                armed.field.as_str(),
                                readback.name.as_str()
                            ),
                        ));
                    }
                    if reading.is_none() {
                        if approved.is_some_and(|names| !names.contains(&description.name)) {
                            return Err(reason(
                                "device_approval_missing",
                                format!(
                                    "{}: {} has no declared usable readback",
                                    description.name.as_str(),
                                    verb.name.as_str()
                                ),
                            ));
                        }
                        notes.push(format!(
                            "{}.{}: readback=not_checked; device_approved",
                            opened.role.as_str(),
                            verb.name.as_str()
                        ));
                    }
                    for bound in &bounds {
                        if !bound.watchdog && bound.nominal.is_none() {
                            notes.push(format!(
                                "{}.{}: nominal_lower_bound=not_checked",
                                opened.role.as_str(),
                                bound.param.as_str()
                            ));
                        }
                    }
                    let index = checks.len();
                    if reading.is_some() {
                        queue.push_back(Operation::Read {
                            check: index,
                            prior: true,
                            restore: false,
                        });
                    }
                    queue.push_back(Operation::Write {
                        check: index,
                        restore: false,
                    });
                    if reading.is_some() {
                        queue.push_back(Operation::Read {
                            check: index,
                            prior: false,
                            restore: false,
                        });
                    }
                    checks.push(Check {
                        role: opened.role.clone(),
                        verb: verb.name.clone(),
                        reading,
                        desired,
                        original: None,
                        bounds,
                        touched: false,
                        watchdog,
                        armed: armed.map(|armed| (armed.field.clone(), armed.word.clone())),
                    });
                }
            }
        }
        Ok(Self {
            checks,
            pending: None,
            queue,
            notes,
            failure: None,
            restoration_failed: false,
        })
    }

    pub(crate) fn check_issuance(
        cx: &Context,
        session: &Session,
        roles: &[Name],
        without_watchdog: bool,
    ) -> Result<(), Detail> {
        Self::check_permit_packs(cx, session)?;
        Self::prepare(cx, session, Some(&[]))?.check_unattended(
            cx,
            session,
            roles,
            without_watchdog,
            true,
        )
    }

    fn check_permit_packs(cx: &Context, session: &Session) -> Result<(), Detail> {
        if cx
            .registry
            .packs()
            .iter()
            .any(|p| p.selected && p.state == hbs_catalog::PackState::Development)
            || session
                .devices
                .iter()
                .any(|d| d.description.pack_state == hbs_catalog::PackState::Development)
        {
            // Record text, like the other details of this refusal: the kind is what a screen
            // translates (FR-FNA-28).
            return Err(reason(
                "pack_not_allowed",
                "a pack in development cannot be used under an unattended permit",
            ));
        }
        Ok(())
    }

    fn check_unattended(
        &self,
        cx: &Context,
        session: &Session,
        roles: &[Name],
        without_watchdog: bool,
        already_armed: bool,
    ) -> Result<(), Detail> {
        for device in &session.devices {
            let desc = &device.description;
            if !desc.safety_verified()
                || !desc.protection_readback
                || self.checks.iter().any(|check| {
                    check.reading.is_none() && desc.roles.iter().any(|role| role.role == check.role)
                })
            {
                return Err(reason(
                    "device_approval_missing",
                    format!(
                        "{}: unattended arming cannot accept a per-device exception",
                        desc.name.as_str()
                    ),
                ));
            }
            let power = desc.roles.iter().find(|opened| {
                roles.contains(&opened.role)
                    || cx
                        .dut
                        .roles
                        .iter()
                        .any(|r| r.name == opened.role && r.feeds.is_some())
            });
            if let Some(role) = power
                && !without_watchdog
            {
                let confirmed = self.checks.iter().any(|check| {
                    check.watchdog
                        && check.reading.is_some()
                        && desc.roles.iter().any(|r| r.role == check.role)
                });
                if !confirmed || (already_armed && !device.kicks_enabled) {
                    return Err(reason(
                        "permit_watchdog_missing",
                        format!("{}: {}", role.role.as_str(), desc.name.as_str()),
                    ));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn approved_watchdogs(&self) -> impl Iterator<Item = &Name> {
        self.checks
            .iter()
            .filter(|check| check.watchdog && check.reading.is_none())
            .map(|check| &check.role)
    }

    pub(crate) fn next(&mut self) -> Option<Operation> {
        let operation = self.queue.pop_front()?;
        if let Operation::Write { check, .. } = operation {
            self.checks[check].touched = true;
        }
        Some(operation)
    }

    pub(crate) fn arguments(&self, check: usize, restore: bool) -> &[(Name, Value)] {
        let check = &self.checks[check];
        if restore {
            check.original.as_deref().unwrap_or(&check.desired)
        } else {
            &check.desired
        }
    }

    pub(crate) fn fail(&mut self, detail: Detail) {
        self.notes
            .push(format!("failure: {} {:?}", detail.kind, detail.text));
        if self.failure.is_some() {
            self.restoration_failed = true;
            self.queue.clear();
            return;
        }
        self.failure = Some(detail);
        self.queue.clear();
        for (index, check) in self
            .checks
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, c)| c.touched)
        {
            self.queue.push_back(Operation::Write {
                check: index,
                restore: true,
            });
            if check.reading.is_some() {
                self.queue.push_back(Operation::Read {
                    check: index,
                    prior: false,
                    restore: true,
                });
            }
        }
    }

    pub(crate) fn answer(
        &mut self,
        cx: &Context,
        operation: Operation,
        reply: &CallReply,
    ) -> Result<Option<Name>, EngineError> {
        let (index, prior, restore) = match operation {
            Operation::Health(_) => {
                return Err(unexpected("health cannot be answered by a device call"));
            }
            Operation::Read {
                check,
                prior,
                restore,
            } => (check, prior, restore),
            Operation::Write { check, restore } => {
                self.notes.push(format!(
                    "{}.{}{}: {reply:?}",
                    self.checks[check].role.as_str(),
                    self.checks[check].verb.as_str(),
                    if restore { " restore" } else { "" }
                ));
                if !matches!(reply, CallReply::Done { .. }) {
                    self.fail(reason(
                        "protection_unconfirmed",
                        format!("protection write: {reply:?}"),
                    ));
                }
                return Ok(None);
            }
        };
        let check = &mut self.checks[index];
        let CallReply::Done { values } = reply else {
            self.fail(reason(
                "protection_unconfirmed",
                format!("protection read: {reply:?}"),
            ));
            return Ok(None);
        };
        let kind = cx.kind(&check.role)?;
        let reading = check
            .reading
            .as_ref()
            .and_then(|name| kind.reading(name))
            .ok_or_else(|| unexpected("arming read is undeclared"))?;
        let mut original = Vec::new();
        let mut failure = None;
        for bound in &check.bounds {
            let seen = bound.field.as_ref().and_then(|name| one(values, name));
            let quantity = seen.filter(|v| v.origin == reading.origin).and_then(|v| {
                if let Value::Quantity(q) = &v.value {
                    Some(q)
                } else {
                    None
                }
            });
            let Some(quantity) = quantity else {
                failure = Some("declared field/origin unavailable".to_owned());
                break;
            };
            let comparable = quantity.compare(&bound.maximum);
            if prior {
                // Keep only a known value no looser than the requested guard-bound protection.
                // Otherwise undo tightens to the checked requested value; never invent a prior.
                if matches!(comparable, Ok(Ordering::Less | Ordering::Equal))
                    && quantity.value.mantissa() >= 0
                    && !bound.watchdog
                {
                    original.push((bound.param.clone(), Value::Quantity(quantity.clone())));
                }
            } else if restore {
                let expected = check
                    .original
                    .as_ref()
                    .unwrap_or(&check.desired)
                    .iter()
                    .find(|(p, _)| *p == bound.param)
                    .map(|(_, v)| v);
                if !matches!(expected, Some(Value::Quantity(q)) if quantity.compare(q) == Ok(Ordering::Equal))
                {
                    failure = Some("restored value was not confirmed".to_owned());
                    break;
                }
            } else if bound.watchdog {
                if !matches!(quantity.to_nanos(), Ok(n) if n >= WATCHDOG_MIN_PERIOD && n <= WATCHDOG_PERIOD)
                {
                    failure = Some(format!("accepted watchdog period {quantity:?}"));
                    break;
                }
            } else if !matches!(comparable, Ok(Ordering::Less | Ordering::Equal))
                || bound.nominal.as_ref().is_some_and(|nominal| {
                    !matches!(
                        quantity.compare(nominal),
                        Ok(Ordering::Equal | Ordering::Greater)
                    )
                })
            {
                failure = Some(format!(
                    "accepted protection {quantity:?}, maximum {:?}, nominal {:?}",
                    bound.maximum, bound.nominal
                ));
                break;
            }
        }
        if check.watchdog && !prior {
            // The field and the word are the type's declaration (`armed`, judgment D-26).
            let confirmed = check.armed.as_ref().is_some_and(|(field, armed)| {
                let state = reading
                    .fields
                    .iter()
                    .find(|f| f.name == *field)
                    .and_then(|field| one(values, &field.name));
                matches!(state, Some(Observed { value: Value::Word(word), origin, .. }) if word == armed && *origin == reading.origin)
            });
            if !confirmed {
                failure = Some("watchdog armed state was not confirmed".to_owned());
            }
        }
        if prior && original.len() == check.bounds.len() {
            check.original = Some(original);
        }
        self.notes.push(format!(
            "{}.{}{}: {values:?}",
            check.role.as_str(),
            check.verb.as_str(),
            if prior {
                " prior"
            } else if restore {
                " restored"
            } else {
                " accepted"
            }
        ));
        if let Some(failure) = failure {
            self.fail(reason("protection_unconfirmed", failure));
            return Ok(None);
        }
        Ok((check.watchdog && !prior && !restore).then(|| check.role.clone()))
    }
}

fn one<'a>(values: &'a [Observed], name: &Name) -> Option<&'a Observed> {
    let mut found = values.iter().filter(|v| v.name == *name);
    let value = found.next()?;
    if found.next().is_some() {
        None
    } else {
        Some(value)
    }
}

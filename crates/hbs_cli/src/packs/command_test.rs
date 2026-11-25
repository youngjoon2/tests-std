//! Protocol conformance for an explicitly trusted command. The host returns
//! declared, typed memory stimuli and has no device connection or address.
use super::{
    Pack, bad,
    command::{self, values},
    line, projection, trust,
};
use crate::{CliError, Install};
use hbs_bench::CommandEntry;
use hbs_catalog::{
    CommandDef, CommandKind, CommandLookup, EffectDecl, Effects, ReadingClass, ReadingField,
    Registry, TypeLookup,
};
use hbs_engine::{
    CallReply, Observed,
    command::{Invocation, Launch},
};
use hbs_link::command::{CompletionError, PackProcess, ProcessEvent};
use hbs_machine_store::read::{StoreRoot, TrustReader};
use hbs_schema::{
    ClockName, Decimal, EffectClass, Name, Nanos, Origin, Quantity, TimeInterval, Value, ValueType,
};
use hbs_wire::device::Outcome;
use std::{
    io::Write,
    time::{Duration, Instant},
};
const LIMIT: Duration = Duration::from_secs(5);
const MAX_EVENTS: usize = 1024;

pub(super) fn run(
    pack: &Pack,
    install: &Install,
    root: &StoreRoot,
    reg: &Registry,
    out: &mut dyn Write,
) -> Result<bool, CliError> {
    let (pinned, entry) = pinned_for_test(pack, install, root)?;
    let mut passed = true;
    for entry_def in &pinned.manifest.commands {
        let CommandEntry::Code(c) = entry_def else {
            continue;
        };
        let result = (|| {
            let id = hbs_schema::TypeId::parse(&c.id.value).ok_or("invalid command id")?;
            let CommandLookup::Found(def) = reg.command(&id.name) else {
                return Err("missing or ambiguous command".into());
            };
            if def.id.as_text() != c.id.value {
                return Err("command major differs".into());
            }
            let (spec, _pin) = command::launch(&pinned, Some(&entry), &c.run)
                .map_err(|why| why.text(crate::presentation::language()).to_owned())?;
            let mut peer = hbs_rpc::wait_until(&mut Box::pin(PackProcess::open(spec)), LIMIT)
                .map_err(|_| "command initialize deadline")??;
            let first = exercise(&mut peer, Invocation(1), def, reg, false)?;
            if first != 0 {
                exercise(&mut peer, Invocation(2), def, reg, true)?;
            }
            peer.finish_test(LIMIT)?;
            Ok::<_, String>(first)
        })();
        match result {
            Ok(n) => line(out, {
                let lost = if n == 0 {
                    crate::presentation::label("Not applicable", "해당 없음")
                } else {
                    crate::presentation::label("Passed", "통과")
                };
                let replies = crate::text::plural(n, "reply", "replies");
                crate::console_format!(
                    "{} {} passed · memory conformance · {n} simulated device {replies} · lost-reply vector {lost}",
                    "{} {} passed · 메모리 적합성 · 장비 호출 모의 응답 {n}건 · 응답 유실 벡터 {lost}",
                    c.id.value,
                    pack.digest.as_str()
                )
            })?,
            Err(e) => {
                passed = false;
                line(
                    out,
                    format!("{} {} failed · {e}", c.id.value, pack.digest.as_str()),
                )?;
            }
        }
    }
    Ok(passed)
}
pub(super) fn pinned_for_test(
    pack: &Pack,
    install: &Install,
    root: &StoreRoot,
) -> Result<
    (
        hbs_files::executable_pack::Files,
        hbs_machine_store::read::TrustEntry,
    ),
    CliError,
> {
    let place = trust::place(pack, install)?;
    let record = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    let entry = record
        .entries
        .into_iter()
        .filter(|t| {
            t.pack == pack.manifest.id
                && t.version == pack.manifest.version
                && t.place == place
                && match &t.development_folder {
                    Some(folder) => {
                        place == hbs_catalog::PackPlace::Project && folder == &pack.found.folder
                    }
                    None => t.digest == pack.digest,
                }
        })
        .max_by_key(|t| t.development_folder.is_some())
        .ok_or_else(|| {
            bad(
                &pack.found.folder,
                hbs_schema::human_text!(
                    "conformance of an executable driver or a code command needs the permission record of the current pack",
                    "실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함"
                ),
            )
        })?;
    let pinned = hbs_files::executable_pack::Files::read(&pack.found.folder)
        .map_err(|e| bad(&pack.found.folder, e))?;
    if pinned.digest != pack.digest {
        return Err(bad(
            &pack.found.folder,
            hbs_schema::human_text!(
                "the pack changed before conformance started",
                "적합성 시작 전 팩이 바뀜"
            ),
        ));
    }
    Ok((pinned, entry))
}
struct Vector<'a> {
    def: &'a CommandDef,
    reg: &'a Registry,
    launch: Launch,
    types: Vec<(Name, hbs_schema::TypeId)>,
    now: Nanos,
    evidence: Vec<Observed>,
    invokes: usize,
    loss: bool,
}
impl<'a> Vector<'a> {
    fn new(
        id: Invocation,
        def: &'a CommandDef,
        reg: &'a Registry,
        loss: bool,
    ) -> Result<Self, String> {
        let CommandKind::Code { roles, .. } = &def.kind else {
            return Err("command declaration is not code".into());
        };
        let mut types = Vec::new();
        for (name, declared) in roles {
            let TypeLookup::Found(kind) = reg.lookup(declared) else {
                return Err(format!("unbound conformance role {}", name.as_str()));
            };
            types.push((name.clone(), kind.id.clone()));
        }
        let regular = def
            .params
            .iter()
            .filter(|p| !matches!(p.value_type, ValueType::Role(_)))
            .cloned()
            .collect::<Vec<_>>();
        let selected = hbs_link::conformance::select_parameters(
            &projection::params(&regular, reg.units())?,
            reg.units(),
        )?;
        let hbs_catalog::CommandOrigin::Pack(pack) = &def.origin else {
            return Err("command provider is not a pack".into());
        };
        let launch = Launch {
            invocation: id,
            command: def.id.clone(),
            pack: pack.clone(),
            args: selected.into_iter().map(|v| (v.name, v.value)).collect(),
            roles: types.iter().map(|(n, _)| (n.clone(), n.clone())).collect(),
            deadline: Nanos(5_000_000_000),
        };
        Ok(Self {
            def,
            reg,
            launch,
            types,
            now: Nanos(0),
            evidence: Vec::new(),
            invokes: 0,
            loss,
        })
    }
    fn invoke(
        &mut self,
        formal: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<CallReply, String> {
        self.invokes += 1;
        let kind = self
            .types
            .iter()
            .find(|(n, _)| n == formal)
            .and_then(|(_, id)| self.reg.type_by_id(id))
            .ok_or("unknown callback role")?;
        let Effects::Declared(effects) = &self.def.effects else {
            return Err("undeclared command effects".into());
        };
        let (params, fields, origin) = match (kind.reading(member), kind.verb(member)) {
            (Some(r), None)
                if effects.contains(&EffectClass::Observe)
                    && r.class == ReadingClass::Level
                    && r.derived.is_none() =>
            {
                (&r.params, &r.fields, r.origin)
            }
            (None, Some(v)) => {
                let permitted = match v.effect {
                    EffectDecl::Always(effect) => effects.contains(&effect),
                    EffectDecl::BySafeSide {
                        toward_safe,
                        otherwise,
                    } => effects.contains(&toward_safe) && effects.contains(&otherwise),
                };
                if !permitted {
                    return Err("callback effect outside command declaration".into());
                }
                (&v.params, &v.outputs, Origin::Acknowledged)
            }
            _ => {
                return Err("callback is not a declared invocation with a permitted effect".into());
            }
        };
        hbs_engine::command::prepare(params, args).map_err(|e| format!("{e:?}"))?;
        if self.loss && self.invokes > 1 {
            return Err("another device invocation after lost reply".into());
        }
        let at = TimeInterval {
            earliest: Some(self.now),
            latest: self.now,
        };
        let mut values = Vec::new();
        for f in fields {
            values.push(Observed {
                name: f.name.clone(),
                value: stimulus(f)?,
                origin,
                t: at,
                clock: ClockName::Virtual,
            });
        }
        if !self.loss {
            if self.evidence.len().saturating_add(values.len()) > MAX_EVENTS {
                return Err("conformance observation limit".into());
            }
            self.evidence.extend(values.iter().cloned());
        }
        Ok(CallReply::Done { values })
    }
}
impl hbs_link::command::MemoryCallbacks for Vector<'_> {
    fn sample(
        &mut self,
        formal: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<Option<hbs_wire::device::Invoked>, String> {
        let reply = self.invoke(formal, member, args)?;
        if self.loss {
            Ok(None)
        } else {
            values::invoked(&reply).map(Some)
        }
    }
    fn advance(&mut self, by: Nanos) -> Result<(), String> {
        self.now = Nanos(
            self.now
                .0
                .checked_add(by.0)
                .filter(|n| *n < self.launch.deadline.0)
                .ok_or("callback wait exceeds command deadline")?,
        );
        Ok(())
    }
}
/// Values below are format stimuli used only on the memory callback connection.
fn stimulus(f: &ReadingField) -> Result<Value, String> {
    match &f.value_type {
        ValueType::Quantity(_) => Ok(Value::Quantity(Quantity {
            value: Decimal::parse("1").map_err(|e| format!("{e:?}"))?,
            unit: f.unit.clone().ok_or("quantity field lacks its unit")?,
        })),
        ValueType::Int => Ok(Value::Int(1)),
        ValueType::Bool => Ok(Value::Bool(true)),
        ValueType::Text => Ok(Value::Text("example".into())),
        ValueType::Bytes => Ok(Value::Bytes(vec![0, 255])),
        ValueType::Enum(words) => words
            .iter()
            .find(|w| !f.not_known.contains(w))
            .cloned()
            .map(Value::Word)
            .ok_or_else(|| "no known enumeration stimulus".into()),
        _ => Err(format!(
            "no declared memory stimulus for {}",
            f.name.as_str()
        )),
    }
}
fn exercise(
    peer: &mut PackProcess,
    id: Invocation,
    def: &CommandDef,
    reg: &Registry,
    loss: bool,
) -> Result<usize, String> {
    let mut v = Vector::new(id, def, reg, loss)?;
    let start = Instant::now();
    peer.start(id, &values::run(&v.launch, v.now)?)?;
    for _ in 0..MAX_EVENTS {
        let left = LIMIT
            .checked_sub(start.elapsed())
            .ok_or("command deadline")?;
        let event = hbs_rpc::wait_until(&mut futures::future::poll_fn(|cx| peer.poll(cx)), left)
            .map_err(|_| "command deadline")?;
        match event {
            ProcessEvent::Diagnostic(_) => continue,
            ProcessEvent::Closed(e) => return Err(e),
            ProcessEvent::Detail(e) => {
                return Err(format!("unexpected command protocol event: {e}"));
            }
            ProcessEvent::Callback(req) => {
                let body = values::callback(req.body, &v.launch, reg, |n| {
                    v.types.iter().find(|(role, _)| role == n).map(|(_, ty)| ty)
                })?;
                peer.answer_memory(id, req.ticket, body, &mut v)?;
            }
            ProcessEvent::Finished { invocation, result } => {
                if invocation != id {
                    return Err("wrong parent invocation".into());
                }
                match result {
                    Err(CompletionError::Remote(_, _)) if loss && v.invokes == 1 => {}
                    Ok((done, raw)) => {
                        let successful = done.outcome == hbs_wire::Known::Known(Outcome::Done);
                        if successful == loss || (loss && v.invokes != 1) {
                            return Err(format!("unexpected command result for vector: {raw}"));
                        }
                        // The vector's clock is virtual, as its stimuli's are.
                        values::finished_on(
                            &v.launch,
                            done,
                            reg,
                            &v.evidence,
                            v.now,
                            ClockName::Virtual,
                        )
                        .map_err(|e| format!("{e}: {raw}"))?;
                    }
                    Err(e) => return Err(format!("command completion: {e:?}")),
                }
                return Ok(v.invokes);
            }
        }
    }
    Err("command conformance event limit".into())
}

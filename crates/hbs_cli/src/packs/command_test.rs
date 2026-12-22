//! Protocol conformance for an explicitly trusted command. The host returns
//! declared, typed memory stimuli and has no device connection or address.
//!
//! The reason of a failed vector is in both languages (package FU3-ENG E3, UXR-W3O; the console
//! shows its own): the host's own words, a connection's fault by its words ([`Fault::words`]), the transport's, the
//! engine's and the command's own text as written, and no `Debug` form of another crate's
//! value (E4). What the run host gives its record of the same faults is the fault's detail,
//! unchanged (`command/host.rs`).
use super::{
    Pack, bad,
    command::{self, values},
    command_vectors::{self, Case, Expected},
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
use hbs_link::command::{CompletionError, Fault, PackProcess, ProcessEvent};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustReader};
use hbs_schema::{
    ClockName, Decimal, EffectClass, Name, Nanos, Origin, Quantity, TimeInterval, Value, ValueType,
    language::LocalizedText,
};
use hbs_wire::{
    control::{ConformanceDetail, ConformanceFailure, ConformanceNote},
    device::{ErrorKind, Outcome},
};
use std::{
    io::Write,
    time::{Duration, Instant},
};
const LIMIT: Duration = Duration::from_secs(5);
const MAX_EVENTS: usize = 1024;

/// The host's words of a failed vector, in both languages.
macro_rules! why {
    ($english:literal, $korean:literal $(, $arg:expr)* $(,)?) => {
        hbs_schema::human_text!($english, $korean $(, $arg)*)
    };
}

/// A connection's fault in both languages.
fn said(fault: Fault) -> LocalizedText {
    fault.words
}

/// What the test of a code command found (package UXR-W3O): the console's lines and the control
/// answer's values are made from it.
pub(super) struct CommandFound {
    pack: String,
    digest: String,
    what: What,
}
enum What {
    /// The memory conformance of `command`: how many simulated device replies it took, or why it
    /// failed.
    Memory {
        command: String,
        result: Result<usize, LocalizedText>,
    },
    /// The hand computation vectors' case `number` (from 1) of `command`.
    Case {
        command: String,
        number: usize,
        result: Result<(), LocalizedText>,
    },
    /// The program of the hand computation vectors did not end as it must.
    End { why: LocalizedText },
}
/// Where a code command's failure and note stand in the control answer: its pack, its command and
/// this word for the capability (a command has no capability of a driver), with the vector named
/// `memory` (memory conformance) or `hand_case` (a hand computation case, its step the case's
/// place from 0).
const COMMAND: &str = "command";
const MEMORY: &str = "memory";
const HAND_CASE: &str = "hand_case";

impl CommandFound {
    /// The console line.
    pub(super) fn print(&self, out: &mut dyn Write) -> Result<(), CliError> {
        let lang = crate::presentation::language();
        let digest = &self.digest;
        line(
            out,
            match &self.what {
                What::Memory {
                    command,
                    result: Ok(n),
                } => format!(
                    "{command} {digest} passed · {}",
                    memory_words(*n).text(lang)
                ),
                What::Memory {
                    command,
                    result: Err(why),
                } => format!("{command} {digest} failed · {}", why.text(lang)),
                What::Case {
                    command,
                    number,
                    result: Ok(()),
                } => {
                    crate::console_format!("{} case {} passed", "{} 사례 {} 통과", command, number)
                }
                What::Case {
                    command,
                    number,
                    result: Err(why),
                } => crate::console_format!(
                    "{} case {} failed · {}",
                    "{} 사례 {} 실패 · {}",
                    command,
                    number,
                    why.text(lang)
                ),
                What::End { why } => crate::console_format!(
                    "{} hand computation vectors failed · {}",
                    "{} 손 계산 벡터 실패 · {}",
                    self.pack,
                    why.text(lang)
                ),
            },
        )
    }
    /// The control answer's failure, or the note of the memory conformance passed. A passed hand
    /// case says nothing there: the verdict says it.
    pub(super) fn collect(
        &self,
        failures: &mut Vec<ConformanceFailure>,
        notes: &mut Vec<ConformanceNote>,
    ) {
        let (subject, vector, step, why) = match &self.what {
            What::Memory {
                command,
                result: Ok(n),
            } => {
                let words = memory_words(*n);
                notes.push(ConformanceNote {
                    driver: self.pack.clone(),
                    capability: COMMAND.into(),
                    text: LocalizedText::render(|lang| format!("{command}: {}", words.text(lang))),
                });
                return;
            }
            What::Case { result: Ok(()), .. } => return,
            What::Memory {
                command,
                result: Err(why),
            } => (command, MEMORY, 0, why),
            What::Case {
                command,
                number,
                result: Err(why),
            } => (command, HAND_CASE, number.saturating_sub(1) as u64, why),
            What::End { why } => (&self.pack, HAND_CASE, 0, why),
        };
        failures.push(ConformanceFailure {
            driver: self.pack.clone(),
            device_type: subject.clone(),
            capability: COMMAND.into(),
            vector: vector.into(),
            step,
            detail: ConformanceDetail {
                kind: "conformance_failed".into(),
                text: why.clone(),
            },
            sent: None,
            received: None,
        });
    }
}

/// What the memory conformance of a command did: the simulated device replies it took, and
/// whether the lost-reply vector applied.
fn memory_words(n: usize) -> LocalizedText {
    LocalizedText::render(|lang| {
        let lost = if n == 0 {
            lang.label("Not applicable", "해당 없음")
        } else {
            lang.label("Passed", "통과")
        };
        let replies = crate::text::plural(n, "reply", "replies");
        hbs_schema::human_format!(
            lang,
            "memory conformance · {n} simulated device {replies} · lost-reply vector {lost}",
            "메모리 적합성 · 장비 호출 모의 응답 {n}건 · 응답 유실 벡터 {lost}"
        )
    })
}

/// Where what each command test found goes.
type Sink<'a> = dyn FnMut(&CommandFound) -> Result<(), CliError> + 'a;

pub(super) fn run(
    pack: &Pack,
    install: &Install,
    root: &StoreRoot,
    reg: &Registry,
    sink: &mut Sink<'_>,
) -> Result<bool, CliError> {
    let found = |what| CommandFound {
        pack: pack.manifest.id.as_str().into(),
        digest: pack.digest.as_str().into(),
        what,
    };
    let (pinned, entry) = pinned_for_test(pack, install, root)?;
    let cases = hand_cases(pack)?;
    let mut passed = true;
    for entry_def in &pinned.manifest.commands {
        let CommandEntry::Code(c) = entry_def else {
            continue;
        };
        let result = (|| {
            let id = hbs_schema::TypeId::parse(&c.id.value)
                .ok_or_else(|| why!("invalid command id", "명령 id가 올바르지 않다"))?;
            let CommandLookup::Found(def) = reg.command(&id.name) else {
                return Err(why!(
                    "missing or ambiguous command",
                    "명령이 없거나 하나로 정해지지 않는다"
                ));
            };
            if def.id.as_text() != c.id.value {
                return Err(why!("command major differs", "명령의 주 판이 다르다"));
            }
            let (spec, _pin) = command::launch(&pinned, entry.as_ref(), &c.run)?;
            let mut peer = hbs_rpc::wait_until(&mut Box::pin(PackProcess::open(spec)), LIMIT)
                .map_err(|_| why!("command initialize deadline", "명령 초기화의 기한이 지났다"))?
                .map_err(said)?;
            // A computed command's arguments are those of its first hand case that expects a
            // value, when the pack has one: the pack's own stated conformance input.
            let stated = hbs_catalog::is_computed(def)
                .then(|| {
                    cases.iter().find(|case| {
                        case.command == c.id.value && matches!(case.expected, Expected::Outputs(_))
                    })
                })
                .flatten();
            let first = exercise(&mut peer, Invocation(1), def, reg, stated, false)?;
            if first != 0 {
                exercise(&mut peer, Invocation(2), def, reg, stated, true)?;
            }
            peer.finish_test(LIMIT).map_err(said)?;
            Ok::<_, LocalizedText>(first)
        })();
        passed &= result.is_ok();
        sink(&found(What::Memory {
            command: c.id.value.clone(),
            result,
        }))?;
    }
    if !cases.is_empty() {
        passed &= hand_vectors(pack, &pinned, entry.as_ref(), reg, &cases, &mut |what| {
            sink(&found(what))
        })?;
    }
    Ok(passed)
}

/// The cases of the pack's hand computation vectors (`command_vectors`), none when it lists no
/// file. A file not of the shape stops the test before anything starts: the pack is broken.
fn hand_cases(pack: &Pack) -> Result<Vec<Case>, CliError> {
    let Some(listed) = &pack.manifest.command_vectors else {
        return Ok(Vec::new());
    };
    let file = pack
        .files
        .iter()
        .find(|(name, _)| *name == listed.value)
        .map(|(_, file)| file)
        .ok_or_else(|| {
            bad(
                &pack.found.folder,
                hbs_schema::human_text!(
                    "{}: the hand computation vectors are not among the read files",
                    "{}: 손 계산 벡터가 읽은 파일에 없다",
                    listed.value
                ),
            )
        })?;
    command_vectors::decode(&file.bytes).map_err(|why| {
        bad(
            &pack.found.folder,
            LocalizedText::render(|lang| {
                hbs_schema::human_format!(
                    lang,
                    "{}: hand computation vectors: {}",
                    "{}: 손 계산 벡터: {}",
                    listed.value,
                    why.text(lang)
                )
            }),
        )
    })
}

/// The hand computation vectors (`conformance.md`, "손 계산 벡터"): each case, in the file's
/// order, one `command.run` on the pack's connection with the case's arguments, no roles and the
/// test's limit; its result held against the case. A line per case, `<command> case <k> passed`
/// or `... failed · <reason>` (`k` the case's number in the file, from 1). A case of a command
/// that is not a computed command of this pack fails without a call: no memory peer answers a
/// callback here. A callback of a computed command is refused as the run host refuses it
/// (`rejected`, `computed_command`) and fails its case. After the last case the connection's
/// input is closed and the program must end with 0; otherwise a line for the pack says why.
fn hand_vectors(
    pack: &Pack,
    pinned: &hbs_files::executable_pack::Files,
    entry: Option<&TrustEntry>,
    reg: &Registry,
    cases: &[Case],
    sink: &mut dyn FnMut(What) -> Result<(), CliError>,
) -> Result<bool, CliError> {
    let mut passed = true;
    // The open connection and the run declaration it was started with: one per pack, opened
    // again only for a command with another run declaration.
    let mut open: Option<(hbs_bench::RunSpec, PackProcess)> = None;
    for (index, case) in cases.iter().enumerate() {
        let number = index + 1;
        let result = hand_case(pack, pinned, entry, reg, case, number, &mut open);
        passed &= result.is_ok();
        sink(What::Case {
            command: case.command.clone(),
            number,
            result,
        })?;
    }
    if let Some((_, peer)) = open
        && let Err(fault) = peer.finish_test(LIMIT)
    {
        passed = false;
        sink(What::End { why: said(fault) })?;
    }
    Ok(passed)
}

/// One case on the open connection (opened here when there is none, or when the command has
/// another run declaration): `Ok` when its result is the case's, or why not.
fn hand_case(
    pack: &Pack,
    pinned: &hbs_files::executable_pack::Files,
    entry: Option<&TrustEntry>,
    reg: &Registry,
    case: &Case,
    number: usize,
    open: &mut Option<(hbs_bench::RunSpec, PackProcess)>,
) -> Result<(), LocalizedText> {
    let id = hbs_schema::TypeId::parse(&case.command)
        .ok_or_else(|| why!("invalid command id", "명령 id가 올바르지 않다"))?;
    let def = match reg.command(&id.name) {
        CommandLookup::Found(def)
            if def.id.as_text() == case.command
                && def.origin == hbs_catalog::CommandOrigin::Pack(pack.manifest.id.clone())
                && hbs_catalog::is_computed(def) =>
        {
            def
        }
        _ => {
            return Err(why!(
                "not a computed command of this pack",
                "이 팩의 계산 명령이 아니다"
            ));
        }
    };
    let run = pinned
        .manifest
        .commands
        .iter()
        .find_map(|entry| match entry {
            CommandEntry::Code(c) if c.id.value == case.command => Some(c.run.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            why!(
                "the pack has no run declaration of the command",
                "팩에 명령의 실행 선언이 없다"
            )
        })?;
    let args = command_vectors::typed(def, case, reg)?;
    if open.as_ref().is_none_or(|(spec, _)| *spec != run) {
        if let Some((_, old)) = open.take() {
            old.finish_test(LIMIT).map_err(|fault| fault.words)?;
        }
        let (spec, _pin) = command::launch(pinned, entry, &run)?;
        let peer = hbs_rpc::wait_until(&mut Box::pin(PackProcess::open(spec)), LIMIT)
            .map_err(|_| why!("command initialize deadline", "명령 초기화의 기한이 지났다"))?
            .map_err(|fault| fault.words)?;
        *open = Some((run, peer));
    }
    let Some((_, peer)) = open.as_mut() else {
        return Err(why!("no connection", "연결이 없다"));
    };
    let launch = Launch {
        invocation: Invocation(number as u64),
        command: def.id.clone(),
        pack: pack.manifest.id.clone(),
        args,
        roles: Vec::new(),
        deadline: Nanos(5_000_000_000),
    };
    match hand_call(peer, &launch) {
        Ok((Err(error), _)) => Err(completion_failed(&error)),
        Ok((Ok((done, raw)), called_back)) => {
            values::finished_on(
                &launch,
                done.clone(),
                reg,
                &[],
                Nanos(0),
                ClockName::Virtual,
            )
            .map_err(|fault| {
                LocalizedText::render(|lang| format!("{}: {raw}", fault.words.text(lang)))
            })?;
            if called_back {
                return Err(why!(
                    "the computed command called back (it reaches no device)",
                    "계산 명령이 콜백했다(장비에 닿지 않는다)"
                ));
            }
            command_vectors::check(&case.expected, &done)
        }
        Err(why) => {
            // A call that did not end with its result leaves the connection unusable (its
            // request may still be pending): it is dropped, and the next case opens another.
            *open = None;
            Err(why)
        }
    }
}

/// One `command.run` of a hand case on the open connection, to its end: the call's result (the
/// result and its raw line, or why there is none: an error answer, an answer not understood)
/// and whether the command called back (each callback refused as the run host refuses it).
/// `Err` when the call did not end (a deadline, the connection closed, an event out of place).
type HandCall = (
    Result<(hbs_wire::command::Finished, String), CompletionError>,
    bool,
);
fn hand_call(peer: &mut PackProcess, launch: &Launch) -> Result<HandCall, LocalizedText> {
    let request = values::run(launch, Nanos(0)).map_err(|fault| fault.words)?;
    peer.start(launch.invocation, &request)
        .map_err(|fault| fault.words)?;
    let start = Instant::now();
    let mut called_back = false;
    for _ in 0..MAX_EVENTS {
        let left = LIMIT
            .checked_sub(start.elapsed())
            .ok_or_else(|| why!("command deadline", "명령의 기한이 지났다"))?;
        let event = hbs_rpc::wait_until(&mut futures::future::poll_fn(|cx| peer.poll(cx)), left)
            .map_err(|_| why!("command deadline", "명령의 기한이 지났다"))?;
        match event {
            ProcessEvent::Diagnostic(_) => continue,
            ProcessEvent::Closed(fault) => return Err(fault.words),
            ProcessEvent::Detail(fault) => {
                return Err(LocalizedText::render(|lang| {
                    hbs_schema::human_format!(
                        lang,
                        "unexpected command protocol event: {}",
                        "예상하지 않은 명령 프로토콜의 사건: {}",
                        fault.words.text(lang)
                    )
                }));
            }
            ProcessEvent::Callback(request) => {
                // A computed command reaches no device: its callback is refused as the run host
                // refuses it, and the call goes on to its result.
                called_back = true;
                peer.answer(
                    launch.invocation,
                    request.ticket,
                    Err((
                        ErrorKind::Rejected,
                        hbs_wire::command::CALLBACK_REFUSED_COMPUTED,
                    )),
                )
                .map_err(|fault| fault.words)?;
            }
            // A command's process is asked for neither.
            ProcessEvent::Outlined { .. } | ProcessEvent::Ended { .. } => {}
            ProcessEvent::Finished { invocation, result } => {
                if invocation != launch.invocation {
                    return Err(why!("wrong parent invocation", "부모 호출이 다르다"));
                }
                return Ok((result, called_back));
            }
        }
    }
    Err(why!(
        "command conformance event limit",
        "명령 적합성의 사건 수 한도를 넘었다"
    ))
}

pub(super) fn pinned_for_test(
    pack: &Pack,
    install: &Install,
    root: &StoreRoot,
) -> Result<
    (
        hbs_files::executable_pack::Files,
        Option<hbs_machine_store::read::TrustEntry>,
    ),
    CliError,
> {
    let pinned = hbs_files::executable_pack::Files::read_paired(&pack.found.folder)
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
    // A pack of the product place runs when the check of the product packs verifies it, as the
    // run host starts it (`command::launch_trust`): no permission record stands in for that
    // check, and none is needed (package CALC-N2, `hbs_cli.md` "P2-C · 계산 코드 명령").
    if pack.found.folder == super::absolute(install.packs())?.join(pack.manifest.id.as_str()) {
        let version = pack.manifest.version;
        let listed: Vec<(String, hbs_schema::Digest)> = pinned
            .members()
            .iter()
            .map(|(path, file)| (path.clone(), file.digest.clone()))
            .collect();
        let state = hbs_files::product_state(
            &pack.manifest.id,
            &format!("{}.{}.{}", version.major, version.minor, version.patch),
            hbs_files::product_digest(&pack.manifest.id, &listed).as_ref(),
        );
        if state != hbs_catalog::PackState::Product {
            return Err(bad(
                &pack.found.folder,
                hbs_schema::human_text!(
                    "a pack of the product location runs only as the product's verified pack · {}",
                    "제품 자리의 팩은 확인된 제품 팩으로만 실행한다 · {}",
                    state.as_str()
                ),
            ));
        }
        return Ok((pinned, None));
    }
    let place = trust::place(pack, install, super::next_step::Verb::Enable)?;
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
                super::next_step::not_permitted(
                    hbs_schema::human_text!(
                        "conformance of an executable driver or a code command needs the permission record of the current pack",
                        "실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함"
                    ),
                    &super::next_step::Subject::of(&pack.found.folder, &pack.manifest),
                    place == hbs_catalog::PackPlace::Project,
                ),
            )
        })?;
    Ok((pinned, Some(entry)))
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
        stated: Option<&Case>,
        loss: bool,
    ) -> Result<Self, LocalizedText> {
        let CommandKind::Code { roles, .. } = &def.kind else {
            return Err(why!(
                "command declaration is not code",
                "명령의 선언이 코드 명령이 아니다"
            ));
        };
        let mut types = Vec::new();
        for (name, declared) in roles {
            let TypeLookup::Found(kind) = reg.lookup(declared) else {
                return Err(why!(
                    "unbound conformance role {}",
                    "적합성에 묶이지 않은 역할 {}",
                    name.as_str()
                ));
            };
            types.push((name.clone(), kind.id.clone()));
        }
        let selected = match stated {
            // The pack's stated input: the arguments of its hand case, typed as declared.
            Some(case) => command_vectors::typed(def, case, reg)?,
            None => {
                let regular = def
                    .params
                    .iter()
                    .filter(|p| !matches!(p.value_type, ValueType::Role(_)))
                    .cloned()
                    .collect::<Vec<_>>();
                hbs_link::conformance::select_parameters(
                    &projection::params(&regular, reg.units())?,
                    reg.units(),
                )?
                .into_iter()
                .map(|v| (v.name, v.value))
                .collect()
            }
        };
        let hbs_catalog::CommandOrigin::Pack(pack) = &def.origin else {
            return Err(why!(
                "command provider is not a pack",
                "명령을 주는 쪽이 팩이 아니다"
            ));
        };
        let launch = Launch {
            invocation: id,
            command: def.id.clone(),
            pack: pack.clone(),
            args: selected,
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
    ) -> Result<CallReply, LocalizedText> {
        self.invokes += 1;
        let kind = self
            .types
            .iter()
            .find(|(n, _)| n == formal)
            .and_then(|(_, id)| self.reg.type_by_id(id))
            .ok_or_else(|| why!("unknown callback role", "콜백의 역할을 모른다"))?;
        let Effects::Declared(effects) = &self.def.effects else {
            return Err(why!(
                "undeclared command effects",
                "명령의 효과가 선언되지 않았다"
            ));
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
                    return Err(why!(
                        "callback effect outside command declaration",
                        "콜백의 효과가 명령의 선언 밖이다"
                    ));
                }
                (&v.params, &v.outputs, Origin::Acknowledged)
            }
            _ => {
                return Err(why!(
                    "callback is not a declared invocation with a permitted effect",
                    "콜백이 허용한 효과로 선언한 호출이 아니다"
                ));
            }
        };
        hbs_engine::command::prepare(params, args)
            .map_err(|refused| arguments_refused(&refused))?;
        if self.loss && self.invokes > 1 {
            return Err(why!(
                "another device invocation after lost reply",
                "응답 유실 뒤에 다른 장비 호출이 왔다"
            ));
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
                return Err(why!(
                    "conformance observation limit",
                    "적합성 관찰 수의 한도를 넘었다"
                ));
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
    ) -> Result<Option<hbs_wire::device::Invoked>, LocalizedText> {
        let reply = self.invoke(formal, member, args)?;
        if self.loss {
            Ok(None)
        } else {
            values::invoked(&reply)
                .map(Some)
                .map_err(|fault| fault.words)
        }
    }
    fn advance(&mut self, by: Nanos) -> Result<(), LocalizedText> {
        self.now = Nanos(
            self.now
                .0
                .checked_add(by.0)
                .filter(|n| *n < self.launch.deadline.0)
                .ok_or_else(|| {
                    why!(
                        "callback wait exceeds command deadline",
                        "콜백의 기다림이 명령의 기한을 넘는다"
                    )
                })?,
        );
        Ok(())
    }
}
/// The engine's refusal of a callback's arguments: its kind and its text, as the engine wrote
/// them. A refusal without a text is said with its kind alone (no empty text after a colon,
/// honesty rule 6).
fn arguments_refused(refused: &hbs_schema::Detail) -> LocalizedText {
    match refused.text.as_deref() {
        Some(text) => why!(
            "callback arguments refused ({}): {}",
            "콜백 인자를 거부했다({}): {}",
            refused.kind,
            text
        ),
        None => why!(
            "callback arguments refused ({})",
            "콜백 인자를 거부했다({})",
            refused.kind
        ),
    }
}

/// The end of an invocation that gave no result, in the host's words around the connection's
/// (`CompletionError::words`), in each language.
fn completion_failed(error: &CompletionError) -> LocalizedText {
    let end = error.words();
    LocalizedText {
        english: format!("command completion: {}", end.english),
        korean: format!("명령의 끝: {}", end.korean),
    }
}

/// Values below are format stimuli used only on the memory callback connection.
fn stimulus(f: &ReadingField) -> Result<Value, LocalizedText> {
    match &f.value_type {
        ValueType::Quantity(_) => Ok(Value::Quantity(Quantity {
            value: Decimal::parse("1").map_err(|_| {
                why!(
                    "the stimulus 1 is not a decimal",
                    "자극 1이 십진수가 아니다"
                )
            })?,
            unit: f
                .unit
                .clone()
                .ok_or_else(|| why!("quantity field lacks its unit", "양의 필드에 단위가 없다"))?,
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
            .ok_or_else(|| {
                why!(
                    "no known enumeration stimulus",
                    "알려진 열거 값의 자극이 없다"
                )
            }),
        _ => Err(why!(
            "no declared memory stimulus for {}",
            "{}에 선언한 메모리 자극이 없다",
            f.name.as_str()
        )),
    }
}
fn exercise(
    peer: &mut PackProcess,
    id: Invocation,
    def: &CommandDef,
    reg: &Registry,
    stated: Option<&Case>,
    loss: bool,
) -> Result<usize, LocalizedText> {
    let mut v = Vector::new(id, def, reg, stated, loss)?;
    let start = Instant::now();
    let deadline = || why!("command deadline", "명령의 기한이 지났다");
    peer.start(id, &values::run(&v.launch, v.now).map_err(said)?)
        .map_err(said)?;
    for _ in 0..MAX_EVENTS {
        let left = LIMIT.checked_sub(start.elapsed()).ok_or_else(deadline)?;
        let event = hbs_rpc::wait_until(&mut futures::future::poll_fn(|cx| peer.poll(cx)), left)
            .map_err(|_| deadline())?;
        match event {
            ProcessEvent::Diagnostic(_) => continue,
            ProcessEvent::Closed(fault) => return Err(said(fault)),
            ProcessEvent::Detail(fault) => {
                let event = said(fault);
                return Err(hbs_schema::human_text!(
                    |lang| "unexpected command protocol event: {}",
                    "예상하지 않은 명령 프로토콜의 사건: {}",
                    event.text(lang)
                ));
            }
            ProcessEvent::Callback(req) => {
                // The refusal's spelling is the connection's (`hbs_link.md`), as written.
                let body = values::callback(req.body, &v.launch, reg, |n| {
                    v.types.iter().find(|(role, _)| role == n).map(|(_, ty)| ty)
                })
                .map_err(|refused| why!("callback refused ({})", "콜백을 거부했다({})", refused))?;
                peer.answer_memory(id, req.ticket, body, &mut v)
                    .map_err(said)?;
            }
            // A command's process is asked for neither.
            ProcessEvent::Outlined { .. } | ProcessEvent::Ended { .. } => {}
            ProcessEvent::Finished { invocation, result } => {
                if invocation != id {
                    return Err(why!("wrong parent invocation", "부모 호출이 다르다"));
                }
                match result {
                    Err(CompletionError::Remote(_, _)) if loss && v.invokes == 1 => {}
                    Ok((done, raw)) => {
                        let successful = done.outcome == hbs_wire::Known::Known(Outcome::Done);
                        if successful == loss || (loss && v.invokes != 1) {
                            return Err(why!(
                                "unexpected command result for vector: {}",
                                "이 벡터에 예상하지 않은 명령의 결과: {}",
                                raw
                            ));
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
                        .map_err(|fault| {
                            LocalizedText::render(|lang| {
                                format!("{}: {raw}", fault.words.text(lang))
                            })
                        })?;
                    }
                    Err(e) => return Err(completion_failed(&e)),
                }
                return Ok(v.invokes);
            }
        }
    }
    Err(why!(
        "command conformance event limit",
        "명령 적합성의 사건 수 한도를 넘었다"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review A-F7: the engine's refusal of a callback's arguments says its kind and its text as
    /// the engine wrote them, and a refusal without a text says its kind alone. The slips: the
    /// missing text shown as an empty one after a colon (`unwrap_or_default`, before the fix),
    /// the text or the kind left out, one language for both.
    #[test]
    fn a_refusal_of_callback_arguments_shows_its_text_only_when_it_has_one() {
        let with = hbs_schema::Detail {
            kind: "out_of_range".into(),
            text: Some("EXAMPLE engine text".into()),
        };
        assert_eq!(
            arguments_refused(&with),
            LocalizedText {
                english: "callback arguments refused (out_of_range): EXAMPLE engine text".into(),
                korean: "콜백 인자를 거부했다(out_of_range): EXAMPLE engine text".into(),
            }
        );
        let without = hbs_schema::Detail {
            kind: "rejected".into(),
            text: None,
        };
        assert_eq!(
            arguments_refused(&without),
            LocalizedText {
                english: "callback arguments refused (rejected)".into(),
                korean: "콜백 인자를 거부했다(rejected)".into(),
            }
        );
    }

    /// Package UXR-W3O: what a code command's test found stands in the control answer with its
    /// pack, its command, the vector and the reason in both languages; a hand case's step is its
    /// place from 0; what passed is no failure. Catches a command's failure left out of the
    /// answer (a failed test that says nothing), a passed one listed as failed, and the case's
    /// number one off.
    #[test]
    fn a_commands_failure_stands_in_the_control_answer() {
        let why = || why!("EXAMPLE why", "EXAMPLE 까닭");
        let (mut failures, mut notes) = (Vec::new(), Vec::new());
        for what in [
            What::Memory {
                command: "example.sum@1".into(),
                result: Ok(0),
            },
            What::Memory {
                command: "example.mean@1".into(),
                result: Err(why()),
            },
            What::Case {
                command: "example.sum@1".into(),
                number: 1,
                result: Ok(()),
            },
            What::Case {
                command: "example.sum@1".into(),
                number: 3,
                result: Err(why()),
            },
            What::End { why: why() },
        ] {
            CommandFound {
                pack: "example".into(),
                digest: "EXAMPLE".into(),
                what,
            }
            .collect(&mut failures, &mut notes);
        }
        let said = failures
            .iter()
            .map(|f| {
                assert_eq!(
                    (f.driver.as_str(), f.capability.as_str()),
                    ("example", "command")
                );
                assert_eq!(f.detail.text, why());
                (f.device_type.as_str(), f.vector.as_str(), f.step)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            said,
            [
                ("example.mean@1", "memory", 0),
                ("example.sum@1", "hand_case", 2),
                ("example", "hand_case", 0),
            ]
        );
        let [note] = notes.as_slice() else {
            panic!("{notes:?}")
        };
        assert_eq!(
            note.text.english,
            "example.sum@1: memory conformance · 0 simulated device replies · lost-reply vector Not applicable"
        );
    }

    /// FU3-ENG E3, E4: the reasons this host words itself have both languages, and the end of an
    /// invocation without a result is said by its words, the command's answer as received. The
    /// slips: an English-only reason, a reason in another reason's words, the completion's
    /// `Debug` form (`Remote(..)`, `Malformed(..)`), the host's words around the connection's
    /// in the other language. The console line of such a vector, through `hbs pack test`, is
    /// `tests/pack_commands/external.rs` (review C-F10).
    #[test]
    fn the_reasons_of_a_failed_vector_have_both_languages_and_no_debug_form() {
        let remote = CompletionError::Remote(
            hbs_wire::device::ErrorKind::Rejected,
            "EXAMPLE answer".into(),
        );
        assert_eq!(
            remote.words(),
            LocalizedText {
                english: "the command answered with the error rejected: EXAMPLE answer".into(),
                korean: "명령이 오류 rejected로 답했다: EXAMPLE answer".into(),
            }
        );
        let malformed = CompletionError::Malformed("EXAMPLE line".into());
        assert_eq!(
            malformed.words().korean,
            "알아듣지 못한 명령의 답: EXAMPLE line"
        );
        let lost = CompletionError::Lost(Fault::kept(
            "NoResponse(StdoutClosed)".into(),
            why!("EXAMPLE words", "EXAMPLE 글"),
        ));
        assert_eq!(lost.words().korean, "EXAMPLE 글");
        assert_eq!(
            completion_failed(&lost),
            LocalizedText {
                english: "command completion: EXAMPLE words".into(),
                korean: "명령의 끝: EXAMPLE 글".into(),
            }
        );
        for words in [
            remote.words(),
            malformed.words(),
            lost.words(),
            completion_failed(&remote),
            completion_failed(&malformed),
        ] {
            for text in [&words.english, &words.korean] {
                assert!(
                    !text.contains("Remote")
                        && !text.contains("Malformed")
                        && !text.contains("NoResponse"),
                    "{text}"
                );
            }
        }
    }
}

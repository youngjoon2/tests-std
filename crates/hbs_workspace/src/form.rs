//! Keyed form replies and declaration metadata (contract 27 part 4).

use std::sync::Arc;

use hbs_catalog::{Effects, Param};
use hbs_text::LineId;

use crate::AnalysisKey;
use hbs_schema::language::LocalizedText;

/// A help error from fixed words in both languages.
fn help_unavailable(english: &str, korean: &str) -> LocalizedText {
    LocalizedText {
        english: english.to_owned(),
        korean: korean.to_owned(),
    }
}

/// Readiness of a projection consumer; an unavailable result retains its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DerivedState {
    Searching,
    Current,
    Stale,
    Unavailable(Arc<str>),
}

impl DerivedState {
    pub fn label_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            DerivedState::Searching => lang.label("Searching", "찾는 중").to_owned(),
            DerivedState::Current => hbs_schema::language::StatusWord::Current
                .text(lang)
                .to_owned(),
            DerivedState::Stale => hbs_schema::language::StatusWord::Stale
                .text(lang)
                .to_owned(),
            DerivedState::Unavailable(reason) => hbs_schema::language::unavailable(lang, reason),
        }
    }

    /// Selects from the presentation palette in variant order (searching, current, stale, unavailable).
    pub fn style<T>(&self, (searching, current, stale, unavailable): (T, T, T, T)) -> T {
        match self {
            Self::Searching => searching,
            Self::Current => current,
            Self::Stale => stale,
            Self::Unavailable(_) => unavailable,
        }
    }
}

/// An analysis-service request number. No number is reused by one service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormRequest(u64);

impl FormRequest {
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// Metadata copied from the resolved declaration, never inferred from its name.
/// Streams have no declared effect classification and carry `effects: None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormHelp {
    pub title: Option<Arc<str>>,
    pub description: Option<Arc<str>>,
    pub parameters: Arc<[Param]>,
    pub effects: Option<Effects>,
    /// The declared outputs, in declared order (package CALC-G): a code command's outputs with
    /// their type (`like`, `like_unit`, a fixed unit, `int`…) and origin (`computed`), a
    /// reading's fields. Empty for a declaration without outputs (a group, a stream, a vendor
    /// action).
    pub outputs: Arc<[hbs_catalog::Output]>,
}

/// One reply. Consumers require both the outstanding request and the whole key.
/// A later selection, revision, registry, input or context generation invalidates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormAnswer {
    pub request: FormRequest,
    pub key: AnalysisKey,
    pub line: LineId,
    pub value: Result<hbs_plan::FormAnswer, hbs_plan::FormError>,
    /// The exact unit grammar of this registry generation, including pack units.
    pub units: Arc<hbs_schema::UnitTable>,
    /// `None`: no declaration metadata was supplied; not an empty description.
    pub help: Option<Arc<FormHelp>>,
    /// A resolved declaration whose metadata could not be read, in both screen languages.
    pub help_error: Option<Arc<LocalizedText>>,
}

/// Immutable inputs retained by one published analysis. No form lookup reopens files.
pub(crate) struct FormSources {
    /// The files of the input the analysis assembled (`hbs_plan::assemble`), in its order.
    files: Vec<FormFile>,
    groups: Vec<(hbs_catalog::CommandId, usize)>,
    profile: Option<(hbs_bench::DutProfile, Option<usize>)>,
    listed: Vec<FormProfile>,
    /// The farther layers' procedure files of the run's profile, as the bench layer gave them
    /// (`hbs_plan::ProcedureLayers::run`, judgment D-22).
    farther: Vec<usize>,
    registry: Arc<hbs_catalog::Registry>,
    units: Arc<hbs_schema::UnitTable>,
    /// How many of `files` are the document and the closure of its imports (they come first).
    closure: usize,
    /// What the bench layer read, when it bound (`None`: the registry layer's input, without a
    /// profile): with `closure` and `ready`, what puts the input together again around an
    /// edited document (`check_insertion`, package FX-GEN-W2).
    bench: Option<Arc<crate::derived::BenchRead>>,
    ready: crate::RegistryReady,
}

/// A profile a `duts` line names, as the bench layer gave it to the plan (judgments D-19,
/// D-21, D-22).
enum FormProfile {
    /// The profile, its nearest procedure file and its farther layers' procedure files.
    Loaded {
        profile: Box<hbs_bench::DutProfile>,
        procedures: Option<usize>,
        farther: Vec<usize>,
    },
    /// The profile could not be used: its name and why, in both languages.
    Unavailable(hbs_schema::Name, hbs_schema::language::LocalizedText),
}

struct FormFile {
    text: Arc<hbs_text::TextDocument>,
    script: Arc<hbs_script::Script>,
    digest: hbs_schema::Digest,
    imports: Vec<(LineId, hbs_plan::ImportTarget)>,
}

impl FormFile {
    /// The file as plan input.
    fn source(&self) -> hbs_plan::SourceFile<'_> {
        hbs_plan::SourceFile {
            document: &self.text,
            script: &self.script,
            digest: &self.digest,
            imports: self.imports.clone(),
        }
    }
}

impl FormSources {
    /// The sources of `assembly`, the input the analysis put together for `document` (its parse
    /// `script`) from `bench` (`None`: no profile) and `ready`.
    pub(crate) fn capture(
        assembly: &hbs_plan::Assembly<'_>,
        bench: Option<Arc<crate::derived::BenchRead>>,
        ready: &crate::RegistryReady,
        document: &Arc<hbs_text::TextDocument>,
        script: &Arc<hbs_script::Script>,
    ) -> Arc<Self> {
        let closure = assembly
            .origins()
            .iter()
            .take_while(|origin| matches!(origin, hbs_plan::FileOrigin::Closure(_)))
            .count();
        assembly.with_input(|input, layers| {
            Self::of_input(input, layers, ready, document, script, closure, bench)
        })
    }

    fn of_input(
        input: &hbs_plan::PlanInput<'_>,
        layers: hbs_plan::ProcedureLayers<'_>,
        ready: &crate::RegistryReady,
        document: &Arc<hbs_text::TextDocument>,
        script: &Arc<hbs_script::Script>,
        closure: usize,
        bench: Option<Arc<crate::derived::BenchRead>>,
    ) -> Arc<Self> {
        let by_script: std::collections::HashMap<_, _> = ready
            .offers()
            .iter()
            .map(|offer| {
                let group = &ready.pack_groups()[offer.first];
                (Arc::as_ptr(&group.script), group)
            })
            .collect();
        let files = input
            .files
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let (text, script) = if i == 0 {
                    (document.clone(), script.clone())
                } else if let Some(group) = by_script.get(&std::ptr::from_ref(file.script)) {
                    (group.document.clone(), group.script.clone())
                } else {
                    (
                        Arc::new(file.document.clone()),
                        Arc::new(file.script.clone()),
                    )
                };
                FormFile {
                    text,
                    script,
                    digest: file.digest.clone(),
                    imports: file.imports.clone(),
                }
            })
            .collect();
        let listed = input
            .listed
            .iter()
            .enumerate()
            .map(|(at, entry)| match entry {
                hbs_plan::Listed::Profile(dut) => FormProfile::Loaded {
                    profile: Box::new(dut.profile.clone()),
                    procedures: dut.procedures,
                    farther: layers
                        .listed
                        .get(at)
                        .map(|l| l.to_vec())
                        .unwrap_or_default(),
                },
                hbs_plan::Listed::NotLoaded { name, reason } => {
                    FormProfile::Unavailable(name.clone(), reason.clone())
                }
            })
            .collect();
        Arc::new(Self {
            files,
            groups: input.pack_groups.to_vec(),
            profile: input.dut.map(|dut| (dut.profile.clone(), dut.procedures)),
            listed,
            farther: layers.run.to_vec(),
            registry: ready.snapshot().registry.clone(),
            units: Arc::new(input.registry.units().clone()),
            closure,
            bench,
            ready: ready.clone(),
        })
    }

    /// The input put together again by the analysis's function (`derived::assembled`) around
    /// the document `root` (an edit of the analysed one: its imports are those the analysis
    /// read), given to `use_input`; the reach error when the registry's pack groups cannot be
    /// offered.
    pub(crate) fn with_assembled<R>(
        &self,
        root: (
            &hbs_text::TextDocument,
            &hbs_script::Script,
            &hbs_schema::Digest,
        ),
        use_input: impl FnOnce(&hbs_plan::Assembly<'_>) -> R,
    ) -> Result<R, hbs_plan::ReachError> {
        let (document, script, digest) = root;
        let mut closure: Vec<hbs_plan::SourceFile<'_>> = self
            .files
            .iter()
            .take(self.closure)
            .map(FormFile::source)
            .collect();
        if let Some(first) = closure.first_mut() {
            first.document = document;
            first.script = script;
            first.digest = digest;
        }
        let assembly = crate::derived::assembled(&closure, self.bench.as_deref(), &self.ready)?;
        Ok(use_input(&assembly))
    }

    /// The plan input the analysis bound, with its farther layers' procedure files.
    fn with_plan_input<R>(
        &self,
        f: impl FnOnce(&hbs_plan::PlanInput<'_>, hbs_plan::ProcedureLayers<'_>) -> R,
    ) -> R {
        let files = self.files.iter().map(FormFile::source).collect::<Vec<_>>();
        let listed = self
            .listed
            .iter()
            .map(|entry| match entry {
                FormProfile::Loaded {
                    profile,
                    procedures,
                    ..
                } => hbs_plan::Listed::Profile(hbs_plan::DutInput {
                    profile,
                    procedures: *procedures,
                }),
                FormProfile::Unavailable(name, reason) => hbs_plan::Listed::NotLoaded {
                    name: name.clone(),
                    reason: reason.clone(),
                },
            })
            .collect::<Vec<_>>();
        let farther = self
            .listed
            .iter()
            .map(|entry| match entry {
                FormProfile::Loaded { farther, .. } => farther.as_slice(),
                FormProfile::Unavailable(..) => &[],
            })
            .collect::<Vec<_>>();
        let layers = hbs_plan::ProcedureLayers {
            run: &self.farther,
            listed: &farther,
        };
        let input = hbs_plan::PlanInput {
            files: &files,
            pack_groups: &self.groups,
            registry: &self.registry,
            dut: self
                .profile
                .as_ref()
                .map(|(profile, procedures)| hbs_plan::DutInput {
                    profile,
                    procedures: *procedures,
                }),
            listed: &listed,
        };
        f(&input, layers)
    }
    pub(crate) fn answer(
        &self,
        request: FormRequest,
        key: AnalysisKey,
        line: LineId,
    ) -> FormAnswer {
        let value = self.with_plan_input(|input, layers| hbs_plan::form(input, layers, 0, line));
        let (help, help_error) = match &value {
            // A keyword line has no declaration to read help from (FX-AUTH, 18.3.1).
            Ok(hbs_plan::FormAnswer::Resolved(hbs_plan::Form {
                command: hbs_plan::FormCommand::Keyword { .. },
                ..
            })) => (None, None),
            Ok(hbs_plan::FormAnswer::Resolved(form)) => match self.help(&form.command) {
                Ok(help) => (Some(Arc::new(help)), None),
                Err(reason) => (None, Some(Arc::new(reason))),
            },
            _ => (None, None),
        };
        FormAnswer {
            request,
            key,
            line,
            value,
            units: self.units.clone(),
            help,
            help_error,
        }
    }

    fn help(&self, command: &hbs_plan::FormCommand) -> Result<FormHelp, LocalizedText> {
        use hbs_catalog::{CommandId, CommandKind, CommandOrigin};
        use hbs_plan::{CallOrigin, FormCommand};
        let no_declaration =
            || help_unavailable("command declaration not found", "명령 선언을 찾을 수 없음");
        match command {
            FormCommand::Action {
                type_id,
                verb,
                vendor: None,
                ..
            } => {
                let definition=self.registry.commands().iter().find(|command|{
                    matches!(&command.kind, CommandKind::Member{type_id:id,member,reading:false} if id==type_id && member==verb)
                }).ok_or_else(no_declaration)?;
                Ok(FormHelp::from_definition(definition))
            }
            FormCommand::Action {
                type_id,
                verb,
                vendor: Some(vendor),
                ..
            } => {
                let declaration = self
                    .registry
                    .vendors()
                    .actions
                    .iter()
                    .find(|item| {
                        item.device_type == *type_id
                            && item.vendor == *vendor
                            && item.action == *verb
                    })
                    .ok_or_else(no_declaration)?;
                Ok(FormHelp {
                    title: None,
                    description: None,
                    parameters: declaration.params.clone().into(),
                    effects: None,
                    outputs: Arc::from([]),
                })
            }
            FormCommand::Start {
                type_id, stream, ..
            } => {
                let stream = self
                    .registry
                    .type_by_id(type_id)
                    .and_then(|ty| ty.stream(stream))
                    .ok_or_else(|| {
                        help_unavailable(
                            "stream declaration not found",
                            "스트림 선언을 찾을 수 없음",
                        )
                    })?;
                Ok(FormHelp {
                    title: stream.title.as_deref().map(Arc::from),
                    description: stream.help.as_deref().map(Arc::from),
                    parameters: stream.params.clone().into(),
                    effects: None,
                    outputs: Arc::from([]),
                })
            }
            FormCommand::Keyword { .. } => Err(no_declaration()),
            FormCommand::Call { name, origin } => {
                let (file, group, origin) = match origin {
                    CallOrigin::Pack { id } | CallOrigin::Code { id } => {
                        let command = self
                            .registry
                            .commands()
                            .iter()
                            .find(|c| c.id == *id)
                            .ok_or_else(|| {
                                help_unavailable(
                                    "pack command declaration not found",
                                    "팩 명령 선언을 찾을 수 없음",
                                )
                            })?;
                        return Ok(FormHelp::from_definition(command));
                    }
                    CallOrigin::File { file } => (*file, name.as_str(), CommandOrigin::ProjectFile),
                    CallOrigin::Procedure { file } => (
                        *file,
                        name.as_str().strip_prefix("dut.").ok_or_else(|| {
                            help_unavailable(
                                "could not read the DUT procedure name",
                                "DUT 절차 이름을 읽지 못함",
                            )
                        })?,
                        CommandOrigin::DutProcedure,
                    ),
                };
                let file = self.files.get(file as usize).ok_or_else(|| {
                    help_unavailable(
                        "could not read the group source file",
                        "그룹 원문 파일을 읽지 못함",
                    )
                })?;
                let node=file.script.nodes.iter().find(|node|{
                    matches!(&node.kind,hbs_script::NodeKind::Group(name) if name.value.as_str()==group)
                }).ok_or_else(no_declaration)?;
                let id = CommandId {
                    name: hbs_schema::TypeName::new(group).ok_or_else(|| {
                        help_unavailable("could not read the group name", "그룹 이름을 읽지 못함")
                    })?,
                    major: None,
                };
                let definition =
                    hbs_catalog::group_command(id, node, &file.text, origin, &self.registry)
                        .map_err(|error| match error {
                            hbs_catalog::GroupCommandError::NotAGroup => {
                                help_unavailable("not a group definition", "그룹 정의가 아님")
                            }
                            hbs_catalog::GroupCommandError::NotInDocument => help_unavailable(
                                "the group definition is not in the current source",
                                "그룹 정의가 현재 원문에 없음",
                            ),
                            hbs_catalog::GroupCommandError::Param { line, diagnostic } => {
                                hbs_schema::human_text!(
                                    |lang| "group argument line {line} · {}",
                                    "그룹 인자 {line}줄 · {}",
                                    diagnostic.message_in(lang)
                                )
                            }
                        })?;
                Ok(FormHelp::from_definition(&definition))
            }
        }
    }
}

impl FormHelp {
    fn from_definition(definition: &hbs_catalog::CommandDef) -> Self {
        Self {
            title: definition.title.as_deref().map(Arc::from),
            description: definition.help.as_deref().map(Arc::from),
            parameters: definition.params.clone().into(),
            effects: Some(definition.effects.clone()),
            outputs: definition.outputs.clone().into(),
        }
    }
}

pub mod author;

//! A new project that starts in simulation, without devices (package FX-NEWPRJ, FR-GAP-3;
//! UC-7.8 flow 1 and 2, DUT-5; `hbs_workspace.md` 27.3.2).
//!
//! The steps of the wizard choose from what the registry declares ([`new_project_types`]); the
//! writer composes the files in the formats of today's contracts ([`NewProject::compose`]) and
//! checks them with the decoders that read them; [`create_new_project`] writes them into an
//! empty folder, whole or not at all. Nothing is written before a person asks for it.
//!
//! - No value is made up: a limit is what a person typed; a role without one has no limit. The
//!   simulation model has no rule, so each twin does what its type declares.
//! - The start test calls the chosen roles only, with the verbs and readings their types
//!   declare: each role is sent to the safe state its type declares and the state's condition
//!   is checked (`start_test`). That is a verdict line for each such role.
//! - No bench file is written: the bench belongs to the bench setup wizard.

mod place;
mod start_test;

pub use place::{CreatedProject, create_new_project, new_project_place};

use crate::RegistryReady;
use hbs_catalog::{PackPlace, SafeDecl};
use hbs_files::basic_string as quote;
use hbs_schema::language::{Language, LocalizedText};
use hbs_schema::{Diagnostic, Name, Severity, TypeId, TypeName};
use std::collections::BTreeSet;

/// The name of the start test file a new project gets.
pub const NEW_PROJECT_TEST_FILE: &str = "start.hbt";

/// The title of the start test. The file's bytes do not follow the screen language (ADR 0037
/// A item 5).
pub const NEW_PROJECT_TEST_TITLE: &str = "Safe state";

/// The lines of a new project's `.gitignore`: the run folder of design 7 ("when a project is
/// made, a line that keeps `.hbstudio\runs\` out of git") and the local layers of the benches
/// (ADR 0057: this PC's addresses and identities are not committed), as the example writes them.
pub const NEW_PROJECT_GITIGNORE: &str = ".hbstudio/runs/\n*.bench.local.toml\n";

/// The `.editorconfig` of a new project (design 6.10, "a new project gets an `.editorconfig`"):
/// the indentation rules of design 6.2 for test files, spaces, two of them as the tools write.
pub const NEW_PROJECT_EDITORCONFIG: &str = "[*.hbt]\nindent_style = space\nindent_size = 2\n";

/// One type a role of a new project can take, as the registry declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProjectType {
    pub id: TypeId,
    /// The type's `title`; `None` when it declares none.
    pub title: Option<String>,
    /// The limit kinds the type declares, in declared order.
    pub limit_kinds: Vec<Name>,
    /// The safe positions a role of the type names (`[safe.position.<word>]`), in file order;
    /// empty for a type with one fixed safe state or none.
    pub safe_positions: Vec<Name>,
    /// The position of a role that names none; `None` when there is no default.
    pub safe_default: Option<Name>,
    /// Why a role of a new project cannot take the type; `None` while it can.
    pub refused: Option<LocalizedText>,
}

impl NewProjectType {
    /// Whether a role of the type must name a safe position: the type has positions and no
    /// default.
    pub fn needs_safe_position(&self) -> bool {
        !self.safe_positions.is_empty() && self.safe_default.is_none()
    }
}

/// The types of the registry a new project's roles choose from, in the registry's order, each
/// with why it cannot be chosen:
///
/// - a type that declares no simulation twin (`twin = "none"`): the project starts in
///   simulation;
/// - a type of a pack that is not in the product place: the new folder has no project pack and
///   pins no user pack, so only the product packs are found there;
/// - a type whose pack the registry does not name.
pub fn new_project_types(ready: &RegistryReady) -> Vec<NewProjectType> {
    let registry = &ready.snapshot().registry;
    registry
        .types()
        .iter()
        .map(|kind| {
            let (safe_positions, safe_default) = match &kind.safe {
                SafeDecl::ByRole { positions, default } => (
                    positions.iter().map(|p| p.word.clone()).collect(),
                    default.clone(),
                ),
                SafeDecl::Fixed(_) | SafeDecl::None => (Vec::new(), None),
            };
            let refused = if kind.twin.is_none() {
                Some(LocalizedText {
                    english: "No simulation twin (the type declares twin = \"none\")".into(),
                    korean: "시뮬레이션 쌍둥이 없음(타입이 twin = \"none\"을 선언함)".into(),
                })
            } else {
                match registry.pack_of_type(&kind.id) {
                    None => Some(LocalizedText {
                        english: "The pack of the type is not known".into(),
                        korean: "타입의 팩을 알 수 없음".into(),
                    }),
                    Some(pack) if !pack.places.contains(&PackPlace::Product) => {
                        Some(hbs_schema::human_text!(
                            "Not a product pack: {} · a new project finds the product packs only",
                            "제품 팩이 아님: {} · 새 프로젝트는 제품 팩만 찾음",
                            pack.id.as_str()
                        ))
                    }
                    Some(_) => None,
                }
            };
            NewProjectType {
                id: kind.id.clone(),
                title: kind.title.clone(),
                limit_kinds: kind.limit_kinds.clone(),
                safe_positions,
                safe_default,
                refused,
            }
        })
        .collect()
}

/// One role of a new project's DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProjectRole {
    pub name: Name,
    pub kind: TypeId,
    /// The safe position the role names (`safe = "<word>"`); `None` for none.
    pub safe: Option<Name>,
}

/// One limit a person typed for a limit kind of a role's type. It is written as the profile's
/// `[limit.<role>_<kind>]`, bound by `[role.<role>.limits]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProjectLimit {
    pub role: Name,
    pub kind: Name,
    /// The minimum as typed (value and unit); `None` for none.
    pub min: Option<String>,
    /// The maximum as typed (value and unit).
    pub max: String,
}

impl NewProjectLimit {
    /// The name of the profile's limit: `<role>_<kind>`. Two names joined by `_` are a name.
    pub fn limit_name(&self) -> String {
        format!("{}_{}", self.role.as_str(), self.kind.as_str())
    }
}

/// What the steps of the wizard chose: the DUT profile's name, its roles and the limits a person
/// typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProject {
    pub dut: Name,
    pub roles: Vec<NewProjectRole>,
    pub limits: Vec<NewProjectLimit>,
}

/// The files of a new project, as [`NewProject::compose`] made them: names in the project folder
/// and texts, in the order they are written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProjectFiles {
    files: Vec<(String, String)>,
    profile: String,
}

impl NewProjectFiles {
    /// Files of a writer test, made by hand.
    #[cfg(test)]
    pub(crate) fn from_parts(files: Vec<(String, String)>, profile: String) -> Self {
        Self { files, profile }
    }
    /// `(file name, text)` in the order they are written: `hbstudio.toml`, the DUT profile, its
    /// simulation model, the start test, `.gitignore`, `.editorconfig`.
    pub fn files(&self) -> &[(String, String)] {
        &self.files
    }
    /// The DUT profile's file name.
    pub fn profile(&self) -> &str {
        &self.profile
    }
    /// The start test's file name.
    pub fn test(&self) -> &str {
        NEW_PROJECT_TEST_FILE
    }
}

impl NewProject {
    /// Composes the files of the new project, or says why not, in both screen languages. The
    /// bytes do not follow the language. Every choice is checked against the registry's
    /// declarations again (a type it declares that a new project can take, a safe position and a
    /// limit kind of that type), the DUT profile is read back with the registry's units by the
    /// decoder that reads it, and the start test must hold a verdict line. Pure: nothing is read
    /// or written.
    pub fn compose(&self, ready: &RegistryReady) -> Result<NewProjectFiles, LocalizedText> {
        let types = new_project_types(ready);
        let registry = &ready.snapshot().registry;
        if self.roles.is_empty() {
            return Err(LocalizedText {
                english: "A role is required".into(),
                korean: "역할 필요".into(),
            });
        }
        let mut names = BTreeSet::new();
        let mut pins: Vec<&TypeId> = Vec::new();
        for role in &self.roles {
            if !names.insert(&role.name) {
                return Err(hbs_schema::human_text!(
                    "Role {} twice",
                    "역할 {} 중복",
                    role.name.as_str()
                ));
            }
            let Some(kind) = types.iter().find(|t| t.id == role.kind) else {
                return Err(hbs_schema::human_text!(
                    "{} · Not a type the registry declares",
                    "{} · 레지스트리가 선언한 타입이 아님",
                    role.kind
                ));
            };
            if let Some(reason) = &kind.refused {
                return Err(LocalizedText::render(|lang| {
                    hbs_schema::human_format!(
                        lang,
                        "{} · Unavailable ({})",
                        "{} · 쓸 수 없음({})",
                        role.kind,
                        reason.text(lang)
                    )
                }));
            }
            match &role.safe {
                Some(word) if !kind.safe_positions.contains(word) => {
                    return Err(hbs_schema::human_text!(
                        "Role {} · Safe position {} is not declared by the type",
                        "역할 {} · 타입이 선언하지 않은 안전 위치 {}",
                        role.name.as_str(),
                        word.as_str()
                    ));
                }
                None if kind.needs_safe_position() => {
                    return Err(hbs_schema::human_text!(
                        "Role {} · A safe position is required: the type {} has no default",
                        "역할 {} · 안전 위치 필요: 타입 {}에 기본 위치가 없음",
                        role.name.as_str(),
                        role.kind
                    ));
                }
                _ => {}
            }
            if let Some(other) = pins
                .iter()
                .find(|id| id.name == role.kind.name && id.major != role.kind.major)
            {
                return Err(hbs_schema::human_text!(
                    "Two versions of one type name: {} and {}",
                    "같은 타입 이름의 두 판: {}, {}",
                    other,
                    role.kind
                ));
            }
            if !pins.contains(&&role.kind) {
                pins.push(&role.kind);
            }
        }
        let mut bound = BTreeSet::new();
        let mut limit_names = BTreeSet::new();
        for limit in &self.limits {
            let Some(role) = self.roles.iter().find(|r| r.name == limit.role) else {
                return Err(hbs_schema::human_text!(
                    "Limit of {} · No such role",
                    "{}의 한계 · 그런 역할이 없음",
                    limit.role.as_str()
                ));
            };
            let declared = types
                .iter()
                .find(|t| t.id == role.kind)
                .is_some_and(|t| t.limit_kinds.contains(&limit.kind));
            if !declared {
                return Err(hbs_schema::human_text!(
                    "Role {} · Limit kind {} is not declared by the type",
                    "역할 {} · 타입이 선언하지 않은 한계 종류 {}",
                    role.name.as_str(),
                    limit.kind.as_str()
                ));
            }
            if !bound.insert((&limit.role, &limit.kind)) {
                return Err(hbs_schema::human_text!(
                    "Limit {}.{} twice",
                    "한계 {}.{} 중복",
                    limit.role.as_str(),
                    limit.kind.as_str()
                ));
            }
            if limit.max.trim().is_empty() {
                return Err(hbs_schema::human_text!(
                    "Limit {}.{} · A maximum value and unit is required",
                    "한계 {}.{} · 최대값과 단위 필요",
                    limit.role.as_str(),
                    limit.kind.as_str()
                ));
            }
            if !limit_names.insert(limit.limit_name()) {
                return Err(hbs_schema::human_text!(
                    "Two limits named {}",
                    "같은 이름의 한계 둘: {}",
                    limit.limit_name()
                ));
            }
        }
        let test = start_test::compose(registry, &self.roles);
        if test.lines == 0 {
            return Err(LocalizedText {
                english: "No role has a safe state the start test can confirm".into(),
                korean: "시작 테스트가 확인할 안전 상태가 있는 역할이 없음".into(),
            });
        }
        let profile_name = format!("{}.dut.toml", self.dut.as_str());
        let model_name = format!("{}.sim.toml", self.dut.as_str());
        let project = project_text(&pins);
        let profile = self.profile_text(&model_name, &types);
        let model = "schema = 1\n".to_owned();
        self.check(registry, &project, &profile, &model, &test.text)?;
        Ok(NewProjectFiles {
            files: vec![
                (hbs_files::PROJECT_FILE.to_owned(), project),
                (profile_name.clone(), profile),
                (model_name, model),
                (NEW_PROJECT_TEST_FILE.to_owned(), test.text),
                (".gitignore".to_owned(), NEW_PROJECT_GITIGNORE.to_owned()),
                (
                    ".editorconfig".to_owned(),
                    NEW_PROJECT_EDITORCONFIG.to_owned(),
                ),
            ],
            profile: profile_name,
        })
    }

    /// The DUT profile: its name, its model, each role with its type and safe position and the
    /// limits bound to it (in the type's order of limit kinds), then the limits.
    fn profile_text(&self, model: &str, types: &[NewProjectType]) -> String {
        let mut text = format!(
            "schema = 1\nname = {}\nsim = {}\n",
            quote(self.dut.as_str()),
            quote(model)
        );
        let mut limits = Vec::new();
        for role in &self.roles {
            text.push_str(&format!(
                "\n[role.{}]\ntype = {}\n",
                role.name.as_str(),
                quote(role.kind.name.as_str())
            ));
            if let Some(word) = &role.safe {
                text.push_str(&format!("safe = {}\n", quote(word.as_str())));
            }
            let kinds = types
                .iter()
                .find(|t| t.id == role.kind)
                .map(|t| t.limit_kinds.as_slice())
                .unwrap_or_default();
            let of_role: Vec<&NewProjectLimit> = kinds
                .iter()
                .filter_map(|kind| {
                    self.limits
                        .iter()
                        .find(|l| l.role == role.name && l.kind == *kind)
                })
                .collect();
            if !of_role.is_empty() {
                text.push_str(&format!("[role.{}.limits]\n", role.name.as_str()));
            }
            for limit in of_role {
                text.push_str(&format!(
                    "{} = {}\n",
                    limit.kind.as_str(),
                    quote(&limit.limit_name())
                ));
                limits.push(limit);
            }
        }
        for limit in limits {
            text.push_str(&format!("\n[limit.{}]\n", limit.limit_name()));
            if let Some(min) = &limit.min {
                text.push_str(&format!("min = {}\n", quote(min.trim())));
            }
            text.push_str(&format!("max = {}\n", quote(limit.max.trim())));
        }
        text
    }

    /// Reads the composed files back with the decoders of their formats: the project file, the
    /// DUT profile with the registry's units and the expected name, the simulation model, and
    /// the start test's text layer. A finding with an error is the refusal, with its words.
    fn check(
        &self,
        registry: &hbs_catalog::Registry,
        project: &str,
        profile: &str,
        model: &str,
        test: &str,
    ) -> Result<(), LocalizedText> {
        let tree = |file: &str, text: &str| {
            hbs_files::parse_toml(text.as_bytes()).map_err(|failure| {
                LocalizedText::render(|lang| format!("{file} · {}", failure.message_in(lang)))
            })
        };
        let profile_file = format!("{}.dut.toml", self.dut.as_str());
        let decoded = hbs_bench::decode_project(&tree(hbs_files::PROJECT_FILE, project)?);
        refuse(hbs_files::PROJECT_FILE, &decoded.diagnostics)?;
        let decoded = hbs_bench::decode_dut_profile(
            &tree(&profile_file, profile)?,
            registry.units(),
            Some(self.dut.as_str()),
        );
        refuse(&profile_file, &decoded.diagnostics)?;
        let decoded = hbs_bench::decode_sim_model(&tree("sim", model)?, registry.units());
        refuse("sim", &decoded.diagnostics)?;
        let document = hbs_text::TextDocument::parse(test.as_bytes()).map_err(|_| {
            hbs_schema::human_text!(
                "{NEW_PROJECT_TEST_FILE} · Not UTF-8",
                "{NEW_PROJECT_TEST_FILE} · UTF-8이 아님"
            )
        })?;
        refuse(
            NEW_PROJECT_TEST_FILE,
            &hbs_script::parse(&document).diagnostics,
        )
    }
}

/// The first finding with an error or unresolved of `file`, in both languages; `Ok` when there
/// is none (a warning does not refuse).
fn refuse(file: &str, diagnostics: &[Diagnostic]) -> Result<(), LocalizedText> {
    match diagnostics
        .iter()
        .find(|d| matches!(d.severity, Severity::Error | Severity::Unresolved))
    {
        None => Ok(()),
        Some(found) => Err(LocalizedText::render(|lang: Language| {
            format!("{file} · {}", found.message_in(lang))
        })),
    }
}

/// `hbstudio.toml`: the type of each role pinned to its major, in the roles' order (design 14,
/// `hbs_bench.md` 23). A pack type's dotted name is a quoted key.
fn project_text(pins: &[&TypeId]) -> String {
    let mut text = "schema = 1\n\n[type]\n".to_owned();
    for id in pins {
        text.push_str(&format!("{} = {}\n", key(&id.name), id.major));
    }
    text
}

/// A type name as a TOML key: bare when it is one name, quoted when it holds a dot.
fn key(name: &TypeName) -> String {
    if name.as_str().contains('.') {
        quote(name.as_str())
    } else {
        name.as_str().to_owned()
    }
}

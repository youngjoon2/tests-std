//! A pack manifest (`pack.toml`): everything a pack declares, statically (design 4,
//! `hbs_bench.md` 24).

use hbs_schema::{
    Decoded, EffectClass, Name, Origin, Spanned, Tree, TreeEntry, TreeTable, TreeValue, TypeId,
    TypeName,
};
use hbs_text::ByteRange;

use crate::kind::BenchKind;
use crate::project::{Version, VersionReq};
use crate::read::{self, Findings, element_of, every, place_of};

/// The manifest itself, which `files` lists.
const MANIFEST_FILE: &str = "pack.toml";

/// The pack whose ids are bare names (OD-D-13): it is exempt from the id rule.
const STD_PACK: &str = "std";

/// The one word of a code command's `sim`.
const HOST_ONLY: &str = "host_only";

/// The keys of the two forms of `[[command]]`, beside `id`.
const GROUP_KEYS: [&str; 1] = ["file"];
const CODE_KEYS: [&str; 6] = ["run", "params", "outputs", "roles", "effects", "sim"];

/// One pack manifest. Every path is as written, relative to the pack folder with `/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackManifest {
    pub id: TypeName,
    pub version: Version,
    /// The range of host interface versions the pack works with.
    pub host_api: VersionReq,
    /// The SPDX expression as written.
    pub license: String,
    /// `files`: the files the trust hash covers, in file order. The host reads no other file
    /// of the pack.
    pub files: Vec<Spanned<String>>,
    /// `[[driver]]`, in file order.
    pub drivers: Vec<DriverDecl>,
    /// The `file` of each `[[type]]`, in file order.
    pub types: Vec<Spanned<String>>,
    /// `[[command]]`, in file order.
    pub commands: Vec<CommandEntry>,
    /// `command_vectors` (ADR 0059, `hbs_bench.md` 35): the file of hand computation vectors
    /// `hbs pack test` runs against the pack's code commands, as written. `None` when not
    /// declared.
    pub command_vectors: Option<Spanned<String>>,
    /// `[command_set]` (ADR 0076): the pack is a command set, whose id is the pack's and whose
    /// major is the version's. `None` when not declared.
    pub command_set: Option<CommandSetDecl>,
}

impl PackManifest {
    /// Every declaration of the pack that starts a process: the drivers', the code commands',
    /// the command set's, in this order.
    pub fn runs(&self) -> impl Iterator<Item = &RunSpec> {
        self.drivers
            .iter()
            .filter_map(|driver| match &driver.body {
                DriverBody::Run(run) => Some(run),
                DriverBody::Descriptor(_) => None,
            })
            .chain(self.commands.iter().filter_map(|command| match command {
                CommandEntry::Code(code) => Some(&code.run),
                CommandEntry::Group { .. } => None,
            }))
            .chain(self.command_set.iter().map(|set| &set.run))
    }
}

/// `[command_set]` (ADR 0076): the Python file whose public functions are the commands of a
/// test. The names, parameters and help of the commands stand in that file only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSetDecl {
    /// `file`: a listed `.py` file.
    pub file: Spanned<String>,
    /// `interpreter` with the file: what a person permitting the pack reads.
    pub run: RunSpec,
}

/// One `[[driver]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverDecl {
    pub id: TypeName,
    /// The type ids it implements, with their majors.
    pub implements: Vec<TypeId>,
    pub groups: Vec<Name>,
    pub transports: Vec<Name>,
    /// The schema of an instance's `settings`.
    pub settings: Vec<ParamSchema>,
    /// The schema of a role's `target`.
    pub target: Vec<ParamSchema>,
    /// What opening the port can do (control lines change, bytes sent, a device reset).
    pub open_effects: Vec<Name>,
    /// The identity query as written, or the word that says there is none.
    pub identify: Option<String>,
    /// Independent byte-peer description for conformance of an executable driver.
    pub test_peer: Option<hbs_schema::Tree>,
    pub body: DriverBody,
}

/// What runs a driver: exactly one of a descriptor file and a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriverBody {
    /// `descriptor = "<file>"`: a file the product's descriptor driver runs. Its content is
    /// contract 35.
    Descriptor(Spanned<String>),
    Run(RunSpec),
}

/// `run = { program = "..." }` or `run = { interpreter = "...", args = [..] }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunSpec {
    Program {
        program: String,
    },
    Interpreter {
        interpreter: Name,
        args: Vec<String>,
    },
}

/// One `[[command]]`: a group of a command file, or a code command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandEntry {
    /// `id = "<pack>.<group>@<major>"`, `file = "<command file>"`.
    Group {
        id: Spanned<String>,
        file: Spanned<String>,
    },
    Code(CodeCommandDecl),
}

/// A code command as declared. Nothing runs it before contract 39.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeCommandDecl {
    pub id: Spanned<String>,
    pub run: RunSpec,
    pub params: Vec<ParamSchema>,
    pub outputs: Vec<OutputSchema>,
    /// `roles`: role names with the type each must have, in file order.
    pub roles: Vec<(Name, TypeName)>,
    pub effects: Vec<EffectClass>,
    /// `sim = "host_only"`: the command reaches a device only through host callbacks. `false`
    /// when not declared.
    pub sim_host_only: bool,
}

/// A parameter of a schema: its type word, range and default as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSchema {
    pub name: Name,
    pub type_word: Spanned<String>,
    pub range: Option<Spanned<String>>,
    pub default: Option<Spanned<String>>,
}

/// An output of a code command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputSchema {
    pub name: Name,
    /// What the output's value is: the one of `unit`, `type`, `like` and `like_unit` written
    /// (`hbs_bench.md` 35). `None` when none is written; the registry says `unit-missing`.
    pub kind: Option<OutputKind>,
    pub origin: Origin,
    /// The reading class word as written (`level`, `event`).
    pub class: Spanned<String>,
}

/// The key that says what an output of a code command is (ADR 0059, `hbs_bench.md` 35). The
/// words and names are as written; the registry holds them against the command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputKind {
    /// `unit = "<symbol>"`: a quantity in that unit.
    Unit(String),
    /// `type = "<word>"`: `int`, `bool`, `text` or an enumeration `(<word>|…)`.
    Type(Spanned<String>),
    /// `like = "<parameter>"`: a quantity of the dimension that parameter gets in the call.
    Like(Spanned<Name>),
    /// `like_unit = "<parameter>"`: a quantity in the unit that `unit` parameter gets.
    LikeUnit(Spanned<Name>),
}

/// Decodes the tree of a `pack.toml`. `expected_id` is the name of the pack folder, or
/// `None` when the caller does not check the folder rule.
///
/// Every path is relative to the pack folder with `/` and listed in `files`, which lists
/// `pack.toml` too; every id the pack declares starts with the first segment of the pack id
/// (the pack `std` is exempt). The value is `None` when any diagnostic is an error. Nothing
/// here reads a file the manifest names, or says that the pack is enabled.
pub fn decode_manifest(tree: &Tree, expected_id: Option<&str>) -> Decoded<PackManifest> {
    let mut found = Findings::new();
    let mut declared = Declared::default();
    let root = &tree.root;
    let mut id = None;
    let mut version = None;
    let mut host_api = None;
    let mut license = None;
    let mut files = None;
    let mut listed = None;
    let mut drivers = Some(Vec::new());
    let mut types = Some(Vec::new());
    let mut commands = Some(Vec::new());
    let mut command_vectors = Some(None);
    let mut set = Some(None);
    let mut vectors_key = None;
    for entry in &root.entries {
        let key = entry.key.as_str();
        let value = &entry.value;
        let found = &mut found;
        let declared = &mut declared;
        match key {
            "id" => id = pack_id(found, entry, expected_id),
            "version" => version = pack_version(found, value, key),
            "host_api" => host_api = host_range(found, value, key),
            "license" => license = read::text(found, value, key).map(str::to_owned),
            "files" => (files, listed) = file_list(found, value, key),
            "driver" => drivers = tables(found, declared, value, key, driver),
            "type" => types = tables(found, declared, value, key, type_file),
            "command" => commands = tables(found, declared, value, key, command),
            "command_vectors" => {
                vectors_key = Some(entry.key_range);
                command_vectors = declared_path(found, declared, value, key).map(Some);
            }
            "command_set" => set = command_set(found, declared, value, key).map(Some),
            "unit" => found.add(BenchKind::UnitInManifest, entry.key_range, key),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    read::require(
        &mut found,
        root,
        "",
        &["id", "version", "host_api", "license", "files"],
    );
    declared.check(&mut found, id.as_ref(), listed.as_ref());
    // `command_vectors` belongs to code commands: a manifest that declares none does not take
    // the key (`hbs_bench.md` 35). Not said when `[[command]]` has its own finding.
    if let (Some(range), Some(commands)) = (vectors_key, &commands)
        && !commands
            .iter()
            .any(|command| matches!(command, CommandEntry::Code(_)))
    {
        found.add(BenchKind::KeyUnknown, range, "command_vectors");
        command_vectors = None;
    }
    let manifest = match (id, version, host_api, license, files) {
        (Some(id), Some(version), Some(host_api), Some(license), Some(files)) => {
            match (drivers, types, commands, command_vectors, set) {
                (
                    Some(drivers),
                    Some(types),
                    Some(commands),
                    Some(command_vectors),
                    Some(command_set),
                ) => Some(PackManifest {
                    id,
                    version,
                    host_api,
                    license,
                    files,
                    drivers,
                    types,
                    commands,
                    command_vectors,
                    command_set,
                }),
                _ => None,
            }
        }
        _ => None,
    };
    found.finish(manifest)
}

/// The paths and ids the manifest declares outside `files`, held against `files` and the pack
/// id once every key is read.
#[derive(Default)]
struct Declared {
    /// Paths of a good form, with the range of each value.
    paths: Vec<Spanned<String>>,
    /// Ids with the range of each value: driver ids, and the type names of command ids.
    ids: Vec<Spanned<TypeName>>,
}

impl Declared {
    /// `file-not-listed` for each path `files` does not list and for `files` without
    /// `pack.toml`; `id-namespace` for each id outside the pack's namespace. A check is not
    /// made when `files` or the pack id has its own finding.
    fn check(
        &self,
        found: &mut Findings,
        pack: Option<&TypeName>,
        listed: Option<&(ByteRange, Vec<String>)>,
    ) {
        if let Some((range, listed)) = listed {
            if !listed.iter().any(|path| path == MANIFEST_FILE) {
                found.add(BenchKind::FileNotListed, *range, "files");
            }
            for path in &self.paths {
                if !listed.contains(&path.value) {
                    found.add(BenchKind::FileNotListed, path.range, &path.value);
                }
            }
        }
        let Some(pack) = pack else {
            return;
        };
        // GEN-R-15: the one exception is the pack whose id is exactly `std`; `std.extra` is
        // of the name space `std` like any other pack of it.
        if pack.as_str() == STD_PACK {
            return;
        }
        let namespace = first_segment(pack.as_str());
        for id in &self.ids {
            let text = id.value.as_str();
            let inside = text.contains('.') && first_segment(text) == namespace;
            if !inside {
                found.add(BenchKind::IdNamespace, id.range, text);
            }
        }
    }
}

/// The text before the first dot.
fn first_segment(text: &str) -> &str {
    text.split('.').next().unwrap_or(text)
}

/// `id`: a type name form, and the folder's name when the caller gives one.
fn pack_id(found: &mut Findings, entry: &TreeEntry, expected_id: Option<&str>) -> Option<TypeName> {
    let id = read::type_name(found, &entry.value, "id")?;
    match expected_id {
        Some(expected) if id.as_str() != expected => {
            found.add(BenchKind::NameMismatch, entry.value.range, "id");
            None
        }
        _ => Some(id),
    }
}

/// `version`: `x.y.z`.
fn pack_version(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Version> {
    let text = read::text(found, value, place)?;
    let version = Version::parse(text);
    if version.is_none() {
        found.add(BenchKind::VersionInvalid, value.range, place);
    }
    version
}

/// `host_api`: a version requirement.
fn host_range(found: &mut Findings, value: &TreeValue, place: &str) -> Option<VersionReq> {
    let text = read::text(found, value, place)?;
    let requirement = VersionReq::parse(text);
    if requirement.is_none() {
        found.add(BenchKind::VersionInvalid, value.range, place);
    }
    requirement
}

/// `files`: paths of a good form, in file order; and, when `files` is an array, its range
/// and every string it holds, which is what it lists.
type FileList = (
    Option<Vec<Spanned<String>>>,
    Option<(ByteRange, Vec<String>)>,
);

fn file_list(found: &mut Findings, value: &TreeValue, place: &str) -> FileList {
    let Some(items) = read::array(found, value, place) else {
        return (None, None);
    };
    let mut listed = Vec::new();
    let paths = every(items.iter().enumerate().map(|(index, item)| {
        let path = path(found, item, &element_of(place, index))?;
        listed.push(path.value.clone());
        Some(path)
    }));
    (paths, Some((value.range, listed)))
}

/// A path of the manifest: relative to the pack folder, `/` between segments, and no `..`
/// segment, drive, `:`, leading `/`, `\` or empty segment.
fn path(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Spanned<String>> {
    let text = read::text(found, value, place)?;
    let formed = !text.contains(['\\', ':'])
        && text
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "..");
    if !formed {
        found.add(BenchKind::PathForm, value.range, place);
        return None;
    }
    Some(Spanned {
        value: text.to_owned(),
        range: value.range,
    })
}

/// A path declared outside `files`: of a good form, and listed in `files` (checked once
/// `files` is read).
fn declared_path(
    found: &mut Findings,
    declared: &mut Declared,
    value: &TreeValue,
    place: &str,
) -> Option<Spanned<String>> {
    let path = path(found, value, place)?;
    declared.paths.push(path.clone());
    Some(path)
}

/// An array of tables (`[[driver]]`, `[[type]]`, `[[command]]`), one value per table, in
/// order.
fn tables<T>(
    found: &mut Findings,
    declared: &mut Declared,
    value: &TreeValue,
    place: &str,
    item: fn(&mut Findings, &mut Declared, &TreeTable, &str) -> Option<T>,
) -> Option<Vec<T>> {
    let items = read::array(found, value, place)?;
    every(items.iter().enumerate().map(|(index, element)| {
        let at = element_of(place, index);
        let table = read::table(found, element, &at)?;
        item(found, declared, table, &at)
    }))
}

/// `[[driver]]`.
fn driver(
    found: &mut Findings,
    declared: &mut Declared,
    table: &TreeTable,
    place: &str,
) -> Option<DriverDecl> {
    let mut id = None;
    let mut implements = Some(Vec::new());
    let mut groups = Some(Vec::new());
    let mut transports = Some(Vec::new());
    let mut settings = Some(Vec::new());
    let mut target = Some(Vec::new());
    let mut open_effects = Some(Vec::new());
    let mut identify = Some(None);
    let mut body: Option<Option<DriverBody>> = None;
    let mut test_peer = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value = &entry.value;
        match entry.key.as_str() {
            "id" => {
                id = read::dotted_name(found, value, &at).inspect(|id| {
                    declared.ids.push(Spanned {
                        value: id.clone(),
                        range: value.range,
                    });
                });
            }
            "implements" => implements = type_ids(found, value, &at),
            "groups" => groups = read::names(found, value, &at),
            "transports" => transports = read::names(found, value, &at),
            "open_effects" => open_effects = read::names(found, value, &at),
            "identify" => {
                identify = read::text(found, value, &at).map(|text| Some(text.to_owned()))
            }
            "settings" => settings = params(found, value, &at),
            "target" => target = params(found, value, &at),
            "test_peer" => {
                test_peer =
                    read::table(found, value, &at).map(|t| hbs_schema::Tree { root: t.clone() })
            }
            "descriptor" | "run" if body.is_some() => {
                found.add(BenchKind::KeyConflict, entry.key_range, &at);
            }
            "descriptor" => {
                body = Some(declared_path(found, declared, value, &at).map(DriverBody::Descriptor));
            }
            "run" => body = Some(run_spec(found, declared, value, &at).map(DriverBody::Run)),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["id"]);
    if body.is_none() {
        found.add(
            BenchKind::KeyMissing,
            table.range,
            &place_of(place, "descriptor"),
        );
    }
    if test_peer.is_some() && matches!(&body, Some(Some(DriverBody::Descriptor(_)))) {
        found.add(
            BenchKind::KeyConflict,
            table.range,
            &place_of(place, "test_peer"),
        );
    }
    Some(DriverDecl {
        test_peer,
        id: id?,
        implements: implements?,
        groups: groups?,
        transports: transports?,
        settings: settings?,
        target: target?,
        open_effects: open_effects?,
        identify: identify?,
        body: body??,
    })
}

/// `implements`: type ids with their majors (`relay@1`).
fn type_ids(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<TypeId>> {
    let items = read::array(found, value, place)?;
    every(items.iter().enumerate().map(|(index, item)| {
        let at = element_of(place, index);
        let text = read::text(found, item, &at)?;
        let id = TypeId::parse(text);
        if id.is_none() {
            found.add(BenchKind::NameInvalid, item.range, &at);
        }
        id
    }))
}

/// A schema of parameters: `<name> = { type = "<type word>", range = "..", default = ".." }`
/// per entry, in key order. `type` is required; the texts are kept as written.
fn params(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<ParamSchema>> {
    let table = read::table(found, value, place)?;
    every(table.entries.iter().map(|entry| {
        let at = place_of(place, &entry.key);
        let name = read::key_name(found, entry, &at);
        let schema = read::table(found, &entry.value, &at)?;
        let mut type_word = None;
        let mut range = Some(None);
        let mut default = Some(None);
        for key in &schema.entries {
            let inner = place_of(&at, &key.key);
            match key.key.as_str() {
                "type" => type_word = read::spanned_text(found, &key.value, &inner),
                "range" => range = read::spanned_text(found, &key.value, &inner).map(Some),
                "default" => default = read::spanned_text(found, &key.value, &inner).map(Some),
                _ => found.add(BenchKind::KeyUnknown, key.key_range, &inner),
            }
        }
        read::require(found, schema, &at, &["type"]);
        Some(ParamSchema {
            name: name?,
            type_word: type_word?,
            range: range?,
            default: default?,
        })
    }))
}

/// `run`: `{ program = "<path>" }` or `{ interpreter = "<name>", args = [..] }`. A key of
/// neither form is `key-unknown`; a table with no key of either is `value-type`.
fn run_spec(
    found: &mut Findings,
    declared: &mut Declared,
    value: &TreeValue,
    place: &str,
) -> Option<RunSpec> {
    let table = read::table(found, value, place)?;
    let form: &[&str] = if table.get("program").is_some() {
        &["program"]
    } else if table.get("interpreter").is_some() {
        &["interpreter", "args"]
    } else {
        &[]
    };
    if form.is_empty() && table.entries.is_empty() {
        found.add(BenchKind::ValueType, value.range, place);
        return None;
    }
    let mut program = None;
    let mut interpreter = None;
    let mut args = Some(Vec::new());
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value = &entry.value;
        match entry.key.as_str() {
            key if !form.contains(&key) => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
            "program" => program = declared_path(found, declared, value, &at),
            "interpreter" => interpreter = read::name(found, value, &at),
            _ => args = read::texts(found, value, &at),
        }
    }
    match form {
        ["program"] => Some(RunSpec::Program {
            program: program?.value,
        }),
        [_, _] => Some(RunSpec::Interpreter {
            interpreter: interpreter?,
            args: args?,
        }),
        _ => None,
    }
}

/// `[command_set]`: `interpreter` (the word `python`) and `file` (a listed `.py` file).
fn command_set(
    found: &mut Findings,
    declared: &mut Declared,
    value: &TreeValue,
    place: &str,
) -> Option<CommandSetDecl> {
    let table = read::table(found, value, place)?;
    let mut interpreter = None;
    let mut file = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        match entry.key.as_str() {
            "interpreter" => interpreter = read::name(found, &entry.value, &at),
            "file" => {
                file = declared_path(found, declared, &entry.value, &at).filter(|path| {
                    let python = path.value.ends_with(".py");
                    if !python {
                        found.add(BenchKind::PathForm, path.range, &at);
                    }
                    python
                });
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["interpreter", "file"]);
    let file = file?;
    Some(CommandSetDecl {
        run: RunSpec::Interpreter {
            interpreter: interpreter?,
            args: vec![file.value.clone()],
        },
        file,
    })
}

/// `[[type]]`: the type file.
fn type_file(
    found: &mut Findings,
    declared: &mut Declared,
    table: &TreeTable,
    place: &str,
) -> Option<Spanned<String>> {
    let mut file = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        match entry.key.as_str() {
            "file" => file = declared_path(found, declared, &entry.value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["file"]);
    file
}

/// `[[command]]`: a group of a command file (`id`, `file`) or a code command (`id`, `run`,
/// `params`, `outputs`, `roles`, `effects`, `sim`). The first of `file` and `run` decides the
/// form; the other one is `key-conflict`, and a key of the other form is `key-unknown`.
fn command(
    found: &mut Findings,
    declared: &mut Declared,
    table: &TreeTable,
    place: &str,
) -> Option<CommandEntry> {
    let first = table
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .find(|key| GROUP_KEYS.contains(key) || *key == CODE_KEYS[0]);
    let group = first.map(|key| GROUP_KEYS.contains(&key));
    let mut id = None;
    let mut file = None;
    let mut code = CodeParts::new();
    for entry in &table.entries {
        let key = entry.key.as_str();
        let at = place_of(place, key);
        let value = &entry.value;
        match key {
            "id" => id = command_id(found, declared, value, &at),
            "file" | "run" if Some(key) != first => {
                found.add(BenchKind::KeyConflict, entry.key_range, &at);
            }
            "file" => file = declared_path(found, declared, value, &at),
            _ if CODE_KEYS.contains(&key) && group != Some(true) => {
                code.read(found, declared, entry, &at);
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["id"]);
    match group {
        Some(true) => Some(CommandEntry::Group {
            id: id?,
            file: file?,
        }),
        Some(false) => code.finish(id?).map(CommandEntry::Code),
        None => {
            found.add(BenchKind::KeyMissing, table.range, &place_of(place, "file"));
            None
        }
    }
}

/// A command id `<pack>.<name>@<major>` as written; its type name is held against the pack's
/// namespace.
fn command_id(
    found: &mut Findings,
    declared: &mut Declared,
    value: &TreeValue,
    place: &str,
) -> Option<Spanned<String>> {
    let text = read::text(found, value, place)?;
    let Some(id) = TypeId::parse(text) else {
        found.add(BenchKind::NameInvalid, value.range, place);
        return None;
    };
    declared.ids.push(Spanned {
        value: id.name,
        range: value.range,
    });
    Some(Spanned {
        value: text.to_owned(),
        range: value.range,
    })
}

/// The keys of a code command as read. A key not written has its "nothing declared" value.
struct CodeParts {
    run: Option<RunSpec>,
    params: Option<Vec<ParamSchema>>,
    outputs: Option<Vec<OutputSchema>>,
    roles: Option<Vec<(Name, TypeName)>>,
    effects: Option<Vec<EffectClass>>,
    sim_host_only: Option<bool>,
}

impl CodeParts {
    fn new() -> CodeParts {
        CodeParts {
            run: None,
            params: Some(Vec::new()),
            outputs: Some(Vec::new()),
            roles: Some(Vec::new()),
            effects: Some(Vec::new()),
            sim_host_only: Some(false),
        }
    }

    fn read(&mut self, found: &mut Findings, declared: &mut Declared, entry: &TreeEntry, at: &str) {
        let value = &entry.value;
        match entry.key.as_str() {
            "run" => self.run = run_spec(found, declared, value, at),
            "params" => self.params = params(found, value, at),
            "outputs" => self.outputs = outputs(found, value, at),
            "roles" => self.roles = command_roles(found, value, at),
            "effects" => self.effects = effects(found, value, at),
            _ => self.sim_host_only = host_only(found, value, at),
        }
    }

    fn finish(self, id: Spanned<String>) -> Option<CodeCommandDecl> {
        Some(CodeCommandDecl {
            id,
            run: self.run?,
            params: self.params?,
            outputs: self.outputs?,
            roles: self.roles?,
            effects: self.effects?,
            sim_host_only: self.sim_host_only?,
        })
    }
}

/// The keys of an output that say what its value is; one of them at most (`hbs_bench.md` 35).
const OUTPUT_KINDS: [&str; 4] = ["unit", "type", "like", "like_unit"];

/// `outputs`: `<name> = { <kind> = "..", origin = "..", class = ".." }` per entry, in key
/// order, where `<kind>` is one of `unit`, `type`, `like` and `like_unit` (`hbs_bench.md` 35):
/// a second one is `key-conflict` on its key, a `like` or `like_unit` that is no name
/// `name-invalid`. None of them is no finding here (the registry's `unit-missing`). `origin`
/// and `class` are required; `origin` is a word of [`Origin`].
fn outputs(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<OutputSchema>> {
    let table = read::table(found, value, place)?;
    every(table.entries.iter().map(|entry| {
        let at = place_of(place, &entry.key);
        let name = read::key_name(found, entry, &at);
        let output = read::table(found, &entry.value, &at)?;
        // `None` while no kind key is read; `Some(None)` once one is read with a finding.
        let mut kind: Option<Option<OutputKind>> = None;
        let mut origin = None;
        let mut class = None;
        for key in &output.entries {
            let inner = place_of(&at, &key.key);
            let value = &key.value;
            match key.key.as_str() {
                word if OUTPUT_KINDS.contains(&word) && kind.is_some() => {
                    found.add(BenchKind::KeyConflict, key.key_range, &inner);
                }
                "unit" => {
                    kind = Some(
                        read::text(found, value, &inner)
                            .map(|text| OutputKind::Unit(text.to_owned())),
                    );
                }
                "type" => {
                    kind = Some(read::spanned_text(found, value, &inner).map(OutputKind::Type));
                }
                "like" => {
                    kind = Some(read::spanned_name(found, value, &inner).map(OutputKind::Like));
                }
                "like_unit" => {
                    kind = Some(read::spanned_name(found, value, &inner).map(OutputKind::LikeUnit));
                }
                "origin" => origin = read::word(found, value, &inner, Origin::parse),
                "class" => class = read::spanned_text(found, value, &inner),
                _ => found.add(BenchKind::KeyUnknown, key.key_range, &inner),
            }
        }
        read::require(found, output, &at, &["origin", "class"]);
        let kind = match kind {
            None => None,
            Some(read) => Some(read?),
        };
        Some(OutputSchema {
            name: name?,
            kind,
            origin: origin?,
            class: class?,
        })
    }))
}

/// `roles`: `<role> = "<type name>"` per entry, in key order.
fn command_roles(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<(Name, TypeName)>> {
    let table = read::table(found, value, place)?;
    every(table.entries.iter().map(|entry| {
        let at = place_of(place, &entry.key);
        let role = read::key_name(found, entry, &at);
        let type_name = read::type_name(found, &entry.value, &at);
        role.zip(type_name)
    }))
}

/// `effects`: words of [`EffectClass`].
fn effects(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<EffectClass>> {
    let items = read::array(found, value, place)?;
    every(items.iter().enumerate().map(|(index, item)| {
        read::word(found, item, &element_of(place, index), EffectClass::parse)
    }))
}

/// `sim`: the one word `host_only`.
fn host_only(found: &mut Findings, value: &TreeValue, place: &str) -> Option<bool> {
    read::word(found, value, place, |text| {
        (text == HOST_ONLY).then_some(true)
    })
}

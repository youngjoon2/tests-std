//! The start of a session (`hbs_sim.md` sections 19 and 19.1): read every input as exact bytes
//! against its digest, build the unit table from the units input, decode with the same crates
//! as `hbs.exe`, resolve the DUT profile chain, build the registry and the world, and compute
//! the registry digest. The first failure stops the start; no session is built from part of
//! the inputs.

use hbs_bench::{DutLayer, SimModel, decode_dut_layer, decode_sim_model, resolve_profile};
use hbs_catalog::{DeviceType, Registry, RegistryError, TypeLookup, decode_type};
use hbs_files::{InputError, InputFile, TomlError, parse_toml, read_input, registry_digest};
use hbs_schema::language::{LocalizedText, RawSource};
use hbs_schema::{Decoded, Diagnostic, Name, Tree, TypeId, TypeName, UnitTable, human_text};
use hbs_sim::{SimError, SimRole, World};
use hbs_wire::WireError;
use hbs_wire::record::{decode_units, pack_unit_table};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::args::{self, Input, Kind, Place, UsageError};
use crate::session::{Session, SessionRole};
use crate::text;

/// Why the host did not start serving. Each variant names the argument place or the file.
#[derive(Debug)]
pub enum StartError {
    Usage(UsageError),
    /// An input could not be read, or its bytes have another digest than the argument gives.
    Read(InputError),
    /// The units input is not the text `encode_units` writes: not UTF-8, or not that JSON
    /// array and one line ending (`hbs_wire.md` 19.2).
    Units {
        path: PathBuf,
        detail: LocalizedText,
    },
    /// An input is not a TOML document.
    Toml {
        path: PathBuf,
        error: TomlError,
    },
    /// An input is TOML but not a file of its kind: the decoder gave no value. For a file of
    /// the DUT profile chain, the layer of that file has no value.
    Decode {
        path: PathBuf,
        kind: Kind,
        diagnostics: Vec<Diagnostic>,
    },
    /// The layers of the DUT profile chain do not resolve into one profile: their links do not
    /// hold, or the profile they make is not whole. The findings have ranges in the leaf's
    /// file (`hbs_bench.md` 17), and `path` is that file.
    Chain {
        path: PathBuf,
        diagnostics: Vec<Diagnostic>,
    },
    /// Two type files have one id.
    Registry(RegistryError),
    /// The DUT profile names a simulation model and no `--input sim` is given, or the other
    /// way round.
    ModelPresence {
        profile_names_one: bool,
    },
    /// The type of a role is not exactly one type of the registry.
    RoleType {
        role: Name,
        type_name: TypeName,
        found: Vec<TypeId>,
    },
    /// The world refuses the roles and the model.
    World(SimError),
    /// The served connection could not be set up.
    Serve(hbs_rpc::Error),
}

/// Starts a session from the argument vector (`hbs_sim.md` sections 19 and 19.1, steps 1 to 9).
pub fn session(args: &[OsString]) -> Result<Session, StartError> {
    let inputs = args::parse(args).map_err(StartError::Usage)?;
    // Step 2: every input, in the order of the argument vector, before anything is decoded.
    let type_files = read_all(&inputs.types)?;
    let units_file = inputs.units.as_ref().map(read).transpose()?;
    let leaf_file = read(&inputs.leaf)?;
    let extended_files = read_all(&inputs.extended)?;
    let sim_file = inputs.sim.as_ref().map(read).transpose()?;
    // Step 3: the unit table of the run's pack unit declarations (19.1), the product table
    // without them. The problems `with_units` gives do not stop the start (H38): the registry
    // has shown them already, and a declaration it leaves out is missing from both tables.
    let units = match &units_file {
        Some(file) => unit_table(file)?,
        None => UnitTable::product(),
    };
    let mut types = Vec::with_capacity(type_files.len());
    let mut digests = Vec::with_capacity(type_files.len());
    for file in &type_files {
        let tree = tree(file)?;
        let device_type: DeviceType = value(file, Kind::Type, decode_type(&tree, &units))?;
        digests.push((device_type.id.clone(), file.digest.clone()));
        types.push(device_type);
    }
    // Step 4: the types in argument order.
    let registry = Registry::new(types, units).map_err(StartError::Registry)?;
    // Step 5: each file of the chain as a layer, in argument order (the leaf first), then the
    // layers resolved into one profile. No name rule: a stored copy is named by its digest.
    let mut layers: Vec<DutLayer> = Vec::with_capacity(1 + extended_files.len());
    for file in std::iter::once(&leaf_file).chain(&extended_files) {
        let decoded = decode_dut_layer(&tree(file)?, registry.units(), None);
        layers.push(value(file, Kind::Dut, decoded)?);
    }
    let resolved = resolve_profile(&layers);
    let Some(profile) = resolved.value else {
        return Err(StartError::Chain {
            path: leaf_file.path.clone(),
            diagnostics: resolved.diagnostics,
        });
    };
    // Step 6: the model is the file the argument vector gives, held against the resolved
    // profile's `sim` (that of the nearest layer that writes one); its text is not resolved.
    let model: Option<SimModel> = match (&profile.sim, &sim_file) {
        (Some(_), Some(file)) => Some(value(
            file,
            Kind::Sim,
            decode_sim_model(&tree(file)?, registry.units()),
        )?),
        (None, None) => None,
        (named, _) => {
            return Err(StartError::ModelPresence {
                profile_names_one: named.is_some(),
            });
        }
    };
    // Step 7: in profile order, only a type found exactly once.
    let mut roles = Vec::with_capacity(profile.roles.len());
    for role in &profile.roles {
        match registry.lookup(&role.type_name) {
            TypeLookup::Found(device_type) => roles.push(SessionRole {
                name: role.name.clone(),
                device_type: device_type.clone(),
            }),
            TypeLookup::Missing => return Err(role_type(role, Vec::new())),
            TypeLookup::Ambiguous(found) => return Err(role_type(role, found)),
        }
    }
    // Step 8.
    let sim_roles: Vec<SimRole<'_>> = roles
        .iter()
        .map(|role| SimRole {
            role: &role.name,
            device_type: &role.device_type,
        })
        .collect();
    let world =
        World::new(&sim_roles, model.as_ref(), registry.units()).map_err(StartError::World)?;
    // Step 9: (type id, digest of its file) for every type. The units input is not in it: it
    // is bound by its own digest (18.1).
    let manifest = registry_digest(&digests).hex().to_owned();
    Ok(Session::new(
        world,
        roles,
        registry.units().clone(),
        manifest,
    ))
}

fn read(input: &Input) -> Result<InputFile, StartError> {
    read_input(&input.path, Some(&input.digest)).map_err(StartError::Read)
}

fn read_all(inputs: &[Input]) -> Result<Vec<InputFile>, StartError> {
    inputs.iter().map(read).collect()
}

/// The unit table of the units input (19.1, step 3): its bytes as UTF-8, read by
/// `hbs_wire::record::decode_units`, and the table `pack_unit_table` builds of that list, the
/// function the registry's and the record's tables come from. Its problems are left out (H38).
fn unit_table(file: &InputFile) -> Result<UnitTable, StartError> {
    let not_units = |detail: LocalizedText| StartError::Units {
        path: file.path.clone(),
        detail,
    };
    let text = std::str::from_utf8(&file.bytes).map_err(|error| {
        let valid_up_to = error.valid_up_to();
        not_units(human_text!(
            "not UTF-8 after byte {valid_up_to}",
            "{valid_up_to}바이트 뒤부터 UTF-8이 아님"
        ))
    })?;
    let declared =
        decode_units(text).map_err(|error: WireError| not_units(text::wire_error(&error)))?;
    let (table, _problems) = pack_unit_table(&declared);
    Ok(table)
}

fn tree(file: &InputFile) -> Result<Tree, StartError> {
    parse_toml(&file.bytes).map_err(|error| StartError::Toml {
        path: file.path.clone(),
        error,
    })
}

/// The decoded value, or the findings of the file that has none.
fn value<T>(file: &InputFile, kind: Kind, decoded: Decoded<T>) -> Result<T, StartError> {
    decoded.value.ok_or_else(|| StartError::Decode {
        path: file.path.clone(),
        kind,
        diagnostics: decoded.diagnostics,
    })
}

fn role_type(role: &hbs_bench::Role, found: Vec<TypeId>) -> StartError {
    StartError::RoleType {
        role: role.name.clone(),
        type_name: role.type_name.clone(),
        found,
    }
}

/// The stderr text of a start failure: the argument place or the file, and what is wrong
/// there (ER-2), in both languages ([`text::on_console`] writes the English). The system's
/// message of a read and the TOML parser's message are outside text: the Korean marks them
/// (`운영체제 원문`, `해석기 원문`); the English keeps the bytes it had.
pub fn describe(error: &StartError) -> LocalizedText {
    match error {
        StartError::Usage(usage) => describe_usage(usage),
        StartError::Read(InputError::Read { path, detail }) => {
            let path = shown(path);
            crate::text::raw_after(
                format!("{path}: the file cannot be read: {detail}"),
                &format!("{path}: 파일을 읽을 수 없음"),
                RawSource::Os,
                &detail,
            )
        }
        // `read_input` sets no limit; the arm says a limit's words should a limited read give
        // one (package FU-LIM: `InputError::Limit`).
        StartError::Read(InputError::Limit { path, exceeded }) => human_text!(
            |lang| "{}: the file cannot be read: {}",
            "{}: 파일을 읽을 수 없음: {}",
            shown(path),
            exceeded.message_in(lang)
        ),
        StartError::Read(InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => {
            let (path, actual, expected) = (shown(path), actual.as_str(), expected.as_str());
            human_text!(
                "{path}: the bytes have digest {actual}, the argument gives {expected}",
                "{path}: 바이트의 다이제스트 {actual}, 인자가 준 다이제스트 {expected}"
            )
        }
        StartError::Read(InputError::PathForm { text }) => human_text!(
            "{text}: not a path this host reads",
            "{text}: 이 호스트가 읽는 경로가 아님"
        ),
        StartError::Units { path, detail } => human_text!(
            |lang| "{}: not a units input: {}",
            "{}: 단위 입력이 아님: {}",
            shown(path),
            detail.text(lang)
        ),
        StartError::Toml { path, error } => {
            let path = shown(path);
            match error {
                TomlError::InvalidUtf8 { valid_up_to } => human_text!(
                    "{path}: not UTF-8 after byte {valid_up_to}",
                    "{path}: {valid_up_to}바이트 뒤부터 UTF-8이 아님"
                ),
                TomlError::Syntax { range, detail, .. } => match range {
                    Some(range) => {
                        let (start, end) = (range.start, range.end);
                        crate::text::raw_after(
                            format!("{path}: not TOML at bytes {start}..{end}: {detail}"),
                            &format!("{path}: 바이트 {start}..{end}에서 TOML이 아님"),
                            RawSource::Parser,
                            &detail,
                        )
                    }
                    None => crate::text::raw_after(
                        format!("{path}: not TOML: {detail}"),
                        &format!("{path}: TOML이 아님"),
                        RawSource::Parser,
                        &detail,
                    ),
                },
            }
        }
        StartError::Decode {
            path,
            kind,
            diagnostics,
        } => human_text!(
            |lang| "{}: not a {} file: {}",
            "{}: `{}` 파일이 아님: {}",
            shown(path),
            kind.as_str(),
            text::findings(diagnostics).text(lang)
        ),
        StartError::Chain { path, diagnostics } => human_text!(
            |lang| "{}: the DUT profile chain the argument vector gives does not resolve: {}",
            "{}: 인자 벡터가 준 DUT 프로필 사슬이 풀리지 않음: {}",
            shown(path),
            text::findings(diagnostics).text(lang)
        ),
        StartError::Registry(RegistryError::DuplicateType(id)) => human_text!(
            "two type files have the id {id}",
            "id가 같은 타입 파일 둘: {id}"
        ),
        StartError::ModelPresence {
            profile_names_one: true,
        } => human_text!(
            "the DUT profile names a simulation model and no --input sim is given",
            "DUT 프로필이 시뮬레이션 모델을 적었으나 없는 인자: `--input sim`"
        ),
        StartError::ModelPresence {
            profile_names_one: false,
        } => human_text!(
            "an --input sim is given and the DUT profile names no simulation model",
            "DUT 프로필이 시뮬레이션 모델을 적지 않았으나 준 인자: `--input sim`"
        ),
        StartError::RoleType {
            role,
            type_name,
            found,
        } => {
            let (role, type_name) = (role.as_str(), type_name.as_str());
            if found.is_empty() {
                human_text!(
                    "role {role}: no type file has the type {type_name}",
                    "역할 {role}: 타입 {type_name}의 타입 파일 없음"
                )
            } else {
                let ids: Vec<String> = found.iter().map(TypeId::to_string).collect();
                let ids = ids.join(", ");
                human_text!(
                    "role {role}: the type {type_name} has more than one major: {ids}",
                    "역할 {role}: 주 버전이 여럿인 타입 {type_name}: {ids}"
                )
            }
        }
        StartError::World(error) => human_text!(
            |lang| "the world cannot be built: {}",
            "세계를 지을 수 없음: {}",
            text::sim_error(error).text(lang)
        ),
        StartError::Serve(error) => crate::text::raw_after(
            format!("stdin and stdout cannot be served: {error}"),
            "표준 입출력을 서빙할 수 없음",
            RawSource::Engine,
            &error,
        ),
    }
}

fn describe_usage(usage: &UsageError) -> LocalizedText {
    let usage_line = human_text!(
        "usage: --input type <digest> <path> (one or more), [--input units <digest> <path>], --input dut <digest> <path> (one per file of the profile chain, the leaf first), [--input sim <digest> <path>]",
        "사용법: `--input type <digest> <path>`(하나 이상), `[--input units <digest> <path>]`, `--input dut <digest> <path>`(프로필 사슬의 파일마다 하나, 잎 먼저), `[--input sim <digest> <path>]`"
    );
    let problem = match usage {
        UsageError::Empty => human_text!("no argument is given", "인자 없음"),
        UsageError::NotUnicode { position } => human_text!(
            "argument {position} is not Unicode",
            "{position}번째 인자: 유니코드가 아님"
        ),
        UsageError::NotInputWord { position } => human_text!(
            "argument {position} is not --input",
            "{position}번째 인자: `--input` 아님"
        ),
        UsageError::Missing { position, place } => {
            let (place, place_korean) = match place {
                Place::Kind => ("kind", "종류"),
                Place::Digest => ("digest", "다이제스트"),
                Place::Path => ("path", "경로"),
            };
            human_text!(
                "argument {position} is missing: the {place} of the input",
                "{position}번째 인자 없음: 입력의 {place_korean}"
            )
        }
        UsageError::KindUnknown { position } => human_text!(
            "argument {position} is not type, units, dut or sim",
            "{position}번째 인자: `type`, `units`, `dut`, `sim` 가운데 어느 것도 아님"
        ),
        UsageError::DigestForm { position } => human_text!(
            "argument {position} is not sha256: and 64 lowercase hex digits",
            "{position}번째 인자: `sha256:` 뒤에 소문자 16진 숫자 64개가 오는 꼴이 아님"
        ),
        UsageError::OutOfOrder { position, kind } => {
            let kind = kind.as_str();
            human_text!(
                "argument {position}: an input of kind {kind} is not allowed here",
                "{position}번째 인자: 여기에 올 수 없는 입력 종류 {kind}"
            )
        }
        UsageError::ChainTooLong { position } => {
            let most = hbs_files::PROFILE_CHAIN_MAX;
            human_text!(
                "argument {position}: a DUT profile chain holds at most {most} files",
                "{position}번째 인자: DUT 프로필 사슬에는 파일이 {most}개까지만 있음"
            )
        }
        UsageError::NoDut => human_text!("no --input dut is given", "없는 인자: `--input dut`"),
    };
    LocalizedText {
        english: format!("{}; {}", problem.english, usage_line.english),
        korean: format!("{}; {}", problem.korean, usage_line.korean),
    }
}

/// A path as the operating system gave it, for a message.
fn shown(path: &Path) -> std::path::Display<'_> {
    path.display()
}

#[cfg(test)]
mod tests {
    //! The start failures in both languages (UXR-L1): each from its real path where one runs
    //! without a file (the argument vector, a read of a file that is not there, the TOML parser,
    //! the units input), the rest as the start makes them.

    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use hbs_catalog::RegistryError;
    use hbs_files::{InputFile, parse_toml};
    use hbs_schema::language::LocalizedText;
    use hbs_schema::{
        Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, TypeId, TypeName,
    };
    use hbs_sim::SimError;
    use hbs_text::ByteRange;

    use super::{StartError, describe, session, unit_table};
    use crate::args::{Kind, UsageError};
    use crate::text::check::no_english_prose;

    const DIGEST: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

    const USAGE: &str = "usage: --input type <digest> <path> (one or more), [--input units <digest> <path>], --input dut <digest> <path> (one per file of the profile chain, the leaf first), [--input sim <digest> <path>]";

    fn refused(words: &[&str]) -> StartError {
        let args: Vec<OsString> = words.iter().map(OsString::from).collect();
        let Err(error) = session(&args) else {
            panic!("started: {words:?}");
        };
        error
    }

    /// A file that is not there: nothing creates it, the start only tries to read it.
    fn missing() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("EXAMPLE-not-there.type.toml")
    }

    /// The usage errors of the argument vector, the read of a file that is not there, a document
    /// that is not TOML and a units input that is not UTF-8: each says what is wrong in both
    /// languages, the Korean with no English prose outside its spellings and the outside text
    /// after its raw marker, and the English is the text the stderr line carried before. The
    /// slips: a Korean template left as the English sentence, the system's or the parser's
    /// message in the Korean without its raw marker, an English text changed on its way to the
    /// pair.
    #[test]
    fn each_start_failure_says_what_is_wrong_in_both_languages() {
        let path = missing();
        let missing = path.to_str().unwrap();
        let usage = [
            (refused(&[]), "no argument is given"),
            (refused(&["--x"]), "argument 1 is not --input"),
            (
                refused(&["--input"]),
                "argument 2 is missing: the kind of the input",
            ),
            (
                refused(&["--input", "blob", DIGEST, "p"]),
                "argument 2 is not type, units, dut or sim",
            ),
            (
                refused(&["--input", "type", "sha256:x", "p"]),
                "argument 3 is not sha256: and 64 lowercase hex digits",
            ),
            (
                refused(&["--input", "dut", DIGEST, "p"]),
                "argument 2: an input of kind dut is not allowed here",
            ),
            (
                refused(&["--input", "type", DIGEST, "p"]),
                "no --input dut is given",
            ),
            (
                StartError::Usage(UsageError::NotUnicode { position: 4 }),
                "argument 4 is not Unicode",
            ),
            (
                StartError::Usage(UsageError::ChainTooLong { position: 6 }),
                "argument 6: a DUT profile chain holds at most",
            ),
        ];
        for (error, problem) in usage {
            assert!(matches!(error, StartError::Usage(_)), "{error:?}");
            let text = describe(&error);
            assert!(
                text.english.starts_with(problem) && text.english.ends_with(USAGE),
                "{text:?}"
            );
            no_english_prose(&text.korean);
        }
        let read = refused(&[
            "--input", "type", DIGEST, missing, "--input", "dut", DIGEST, missing,
        ]);
        let text = describe(&read);
        assert!(
            text.english
                .starts_with(&format!("{missing}: the file cannot be read: ")),
            "{text:?}"
        );
        assert!(text.korean.contains(" · 운영체제 원문: "), "{text:?}");
        no_english_prose(&text.korean);
        let Err(syntax) = parse_toml(b"x = \n") else {
            panic!("not TOML is read");
        };
        let Err(not_utf8) = parse_toml(b"\xff") else {
            panic!("not UTF-8 is read");
        };
        for error in [syntax, not_utf8] {
            let text = describe(&StartError::Toml {
                path: PathBuf::from("EXAMPLE.type.toml"),
                error,
            });
            assert!(
                text.english.starts_with("EXAMPLE.type.toml: not "),
                "{text:?}"
            );
            no_english_prose(&text.korean);
        }
        let units = InputFile {
            path: PathBuf::from("EXAMPLE.units"),
            bytes: vec![b'[', 0xff],
            digest: hbs_files::digest(&[b'[', 0xff]),
        };
        let Err(error) = unit_table(&units) else {
            panic!("a units input that is not UTF-8 is read");
        };
        let text = describe(&error);
        assert_eq!(
            text.english,
            "EXAMPLE.units: not a units input: not UTF-8 after byte 1"
        );
        no_english_prose(&text.korean);
    }

    /// The failures after the reads, as the start makes them: the findings of a file, the
    /// chain, two type files of one id, the model's presence, a role's type, the world. The
    /// findings go in each language with their own words. The slips: a Korean template left as
    /// the English sentence, the English findings in the Korean text, an English text changed
    /// on its way to the pair.
    #[test]
    fn each_failure_after_the_reads_says_what_is_wrong_in_both_languages() {
        let finding = Diagnostic::paired(
            Severity::Error,
            Layer::Structure,
            DiagnosticKind("key-missing"),
            ByteRange { start: 0, end: 4 },
            LocalizedText {
                english: "Expected key".to_owned(),
                korean: "키 없음".to_owned(),
            },
            DiagnosticData::None,
        );
        let id = TypeId::parse("supply@1").unwrap();
        let cases = [
            (
                StartError::Decode {
                    path: PathBuf::from("EXAMPLE.type.toml"),
                    kind: Kind::Type,
                    diagnostics: vec![finding.clone()],
                },
                "EXAMPLE.type.toml: not a type file: key-missing at bytes 0..4: Expected key",
            ),
            (
                StartError::Chain {
                    path: PathBuf::from("EXAMPLE.dut.toml"),
                    diagnostics: vec![finding],
                },
                "EXAMPLE.dut.toml: the DUT profile chain the argument vector gives does not \
                 resolve: key-missing at bytes 0..4: Expected key",
            ),
            (
                StartError::Registry(RegistryError::DuplicateType(id.clone())),
                "two type files have the id supply@1",
            ),
            (
                StartError::ModelPresence {
                    profile_names_one: true,
                },
                "the DUT profile names a simulation model and no --input sim is given",
            ),
            (
                StartError::ModelPresence {
                    profile_names_one: false,
                },
                "an --input sim is given and the DUT profile names no simulation model",
            ),
            (
                StartError::RoleType {
                    role: Name::new("psu").unwrap(),
                    type_name: TypeName::new("supply").unwrap(),
                    found: Vec::new(),
                },
                "role psu: no type file has the type supply",
            ),
            (
                StartError::RoleType {
                    role: Name::new("psu").unwrap(),
                    type_name: TypeName::new("supply").unwrap(),
                    found: vec![id.clone(), TypeId::parse("supply@2").unwrap()],
                },
                "role psu: the type supply has more than one major: supply@1, supply@2",
            ),
            (
                StartError::World(SimError::NoTwin(Name::new("psu").unwrap())),
                "the world cannot be built: the type of role psu declares no twin and cannot be \
                 simulated",
            ),
        ];
        for (error, english) in cases {
            let text = describe(&error);
            assert_eq!(text.english, english);
            no_english_prose(&text.korean);
        }
        let decode = describe(&StartError::Decode {
            path: PathBuf::from("EXAMPLE.type.toml"),
            kind: Kind::Type,
            diagnostics: Vec::new(),
        });
        assert!(decode.korean.contains("`type` 파일이 아님"), "{decode:?}");
        let listed = describe(&StartError::Chain {
            path: PathBuf::from("EXAMPLE.dut.toml"),
            diagnostics: vec![Diagnostic::paired(
                Severity::Error,
                Layer::Binding,
                DiagnosticKind("role-missing"),
                ByteRange { start: 1, end: 2 },
                LocalizedText {
                    english: "No role".to_owned(),
                    korean: "역할 없음".to_owned(),
                },
                DiagnosticData::None,
            )],
        });
        assert!(
            listed
                .korean
                .ends_with("role-missing, 바이트 1..2: 역할 없음"),
            "{listed:?}"
        );
    }
}

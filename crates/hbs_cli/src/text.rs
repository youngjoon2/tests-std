//! The messages `hbs run` writes to its error stream: the tables of `hbs_cli.md` 8.2 to 8.5;
//! and those of `hbs fmt` (19.8). The words of the loader of contract 50 (20.9) are the module
//! `load_text`.
//!
//! The text of every function here is a byte contract; the tests below hold one case of each
//! row. Nothing in the crates below prints an error value to a user (none has `Display`): the
//! host maps their values to these texts. The texts that come from a system, a parser or
//! `hbs_rpc` (`detail`, the text of an error) are put in as they are; they are not contract.

use std::io::Write;
use std::path::Path;
use std::time::Duration;

use hbs_engine::{EngineError, UnsupportedCause};
use hbs_files::{InputError, TomlError};
use hbs_record::{FoldError, MAX_SCOPE_DEPTH};
use hbs_run_store::StoreError;
use hbs_text::{Position, TextDocument};
use hbs_wire::WireError;

use crate::diagnostic::utf8_place;
use hbs_files::SaveStep;

/// The file name of the record in a run folder (`hbs_run_store.md` 3): `<기록>` of 8.3 and 8.4.
pub(crate) const RECORD_FILE: &str = "run.jsonl";

/// The file of the attachment of the capture `handle` in the run folder `folder`
/// (`hbs_run_store.md` 2: `attachments\<handle>.jsonl`): `<기록>` of a store error of that
/// attachment.
pub(crate) fn attachment_file(folder: &Path, handle: &str) -> std::path::PathBuf {
    folder.join("attachments").join(format!("{handle}.jsonl"))
}

/// How many bytes from the first byte that is not UTF-8 the messages of 8.2 show.
const BYTES_SHOWN: usize = 4;

/// How many Unicode scalar values of a line the excerpt of a TOML syntax error shows; a longer
/// line is cut there and ends with `…`.
const EXCERPT_SCALARS: usize = 160;

/// Writes `text` and a line feed to `err`.
///
/// A failure to write is not reported: the error stream is the only place these messages can
/// go. What the run did is in its record and in the exit code, neither of which depends on the
/// error stream.
pub(crate) fn say(err: &mut dyn Write, text: &str) {
    let _unreported = err
        .write_all(text.as_bytes())
        .and_then(|()| err.write_all(b"\n"));
}

/// A real-time limit as the messages show it: whole milliseconds and ` ms`.
pub(crate) fn millis(limit: Duration) -> String {
    format!("{} ms", limit.as_millis())
}

// 8.2: load errors. A request without a test file has the words of 20.9
// (`load_text::no_test_files`).

pub(crate) fn not_unicode(path: &Path) -> String {
    not_unicode_in(crate::presentation::language(), path)
}
pub(crate) fn not_unicode_in(lang: hbs_schema::language::Language, path: &Path) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}: path is not Unicode",
        "hbs: {}: 경로가 유니코드가 아니다",
        path.display()
    )
}

pub(crate) fn out_path_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    detail: &str,
) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: --out {}: could not form an absolute path: {}",
        "hbs: --out {}: 절대 경로로 만들지 못했다: {}",
        path.display(),
        crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
    )
}

/// An input that could not be read, a digest that differs, or the file name of a DUT profile
/// (`profile_name_of`). A model path the profile names has its own message with the place of
/// the path in the profile ([`model_path`]).
pub(crate) fn input(error: &InputError) -> String {
    input_in(crate::presentation::language(), error)
}
pub(crate) fn input_in(lang: hbs_schema::language::Language, error: &InputError) -> String {
    match error {
        InputError::Read { path, detail } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: could not read file: {}",
                "hbs: {}: 파일을 읽지 못했다: {}",
                path.display(),
                crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
            )
        }
        // The row of `Read` with the limit's words in `lang` in the place of the system's
        // (`hbs_files.md` 35; package FU-LIM: the read gives the limit as a value).
        InputError::Limit { path, exceeded } => hbs_schema::human_format!(
            lang,
            "hbs: {}: could not read file: {}",
            "hbs: {}: 파일을 읽지 못했다: {}",
            path.display(),
            exceeded.message_in(lang)
        ),
        InputError::DigestMismatch {
            path,
            expected,
            actual,
        } => hbs_schema::human_format!(
            lang,
            "hbs: {}: digest mismatch: expected {}, read {}",
            "hbs: {}: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            path.display(),
            expected.as_str(),
            actual.as_str()
        ),
        InputError::PathForm { text } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {text}: DUT profile file name must be <name>.dut.toml",
                "hbs: {text}: DUT 프로필의 파일 이름은 <이름>.dut.toml이어야 한다"
            )
        }
    }
}

/// The model path `text` of a DUT profile is not a relative path the rule takes; `at` is the
/// place of the value of `sim` in the profile.
pub(crate) fn model_path_in(
    lang: hbs_schema::language::Language,
    profile: &Path,
    at: &Position,
    text: &str,
) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}:{}:{}: invalid model path {text}: expected a path relative to this file with / separators",
        "hbs: {}:{}:{}: 쓸 수 없는 모델 경로 {text}: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
        profile.display(),
        at.line,
        at.column
    )
}

/// The bytes of a file are not UTF-8 from the place `at` on; `shown` are those bytes
/// ([`bytes_shown`]).
pub(crate) fn not_utf8(path: &Path, at: &Position, shown: &str) -> String {
    not_utf8_in(crate::presentation::language(), path, at, shown)
}

/// [`not_utf8`] in `lang` (FX-GEN2: the reason of a listed profile in both languages).
pub(crate) fn not_utf8_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    at: &Position,
    shown: &str,
) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}:{}:{}: invalid UTF-8: {shown}",
        "hbs: {}:{}:{}: UTF-8이 아니다: {shown}",
        path.display(),
        at.line,
        at.column
    )
}

/// The bytes of `bytes` from `start`, `length` of them or else to the end, at most
/// [`BYTES_SHOWN`], each as `\xNN` with upper-case hex digits.
pub(crate) fn bytes_shown(bytes: &[u8], start: usize, length: Option<usize>) -> String {
    let rest = bytes.get(start..).unwrap_or_default();
    let count = length.unwrap_or(rest.len()).min(BYTES_SHOWN);
    rest.iter()
        .take(count)
        .map(|byte| format!("\\x{byte:02X}"))
        .collect()
}

/// A file is not TOML. With the place of the fault, the message is two lines: the message and
/// the excerpt of that line (`line` is its content without its line end).
pub(crate) fn toml_syntax_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    at: Option<(&Position, &str)>,
    detail: &str,
) -> String {
    // The parser's message after its marker (`ux.md` 13.1); the excerpt is the file's line.
    let detail = crate::presentation::raw_in(lang, crate::presentation::Raw::Parser, detail);
    match at {
        Some((position, line)) => hbs_schema::human_format!(
            lang,
            "hbs: {}:{}:{}: invalid TOML: {detail}\n  {} | {}",
            "hbs: {}:{}:{}: TOML이 아니다: {detail}\n  {} | {}",
            path.display(),
            position.line,
            position.column,
            position.line,
            excerpt(line)
        ),
        None => hbs_schema::human_format!(
            lang,
            "hbs: {}: invalid TOML: {detail}",
            "hbs: {}: TOML이 아니다: {detail}",
            path.display()
        ),
    }
}

/// A line of a file as the excerpt shows it: at most [`EXCERPT_SCALARS`] scalar values, and
/// `…` when it was cut.
fn excerpt(line: &str) -> String {
    match line.char_indices().nth(EXCERPT_SCALARS) {
        Some((cut, _)) => format!("{}…", line.get(..cut).unwrap_or(line)),
        None => line.to_owned(),
    }
}

/// The message of a TOML file that is not TOML (`hbs_cli.md` 8.2): the file at `path` whose
/// bytes are `bytes`. Also the words of a pack file that is not TOML or not UTF-8 (20.9).
pub(crate) fn toml_message_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    bytes: &[u8],
    error: &TomlError,
) -> String {
    match error {
        TomlError::InvalidUtf8 { valid_up_to } => not_utf8_in(
            lang,
            path,
            &utf8_place(bytes, *valid_up_to),
            &bytes_shown(bytes, *valid_up_to, None),
        ),
        TomlError::Syntax { range, detail, .. } => {
            // The range is the parser's: when it is no place in the text (none given, or not on
            // a character boundary), the message is the one without a place.
            let document = TextDocument::parse(bytes).ok();
            let at = range.zip(document.as_ref()).and_then(|(range, document)| {
                let position = document.position(range.start)?;
                let line = document
                    .lines()
                    .get(position.line.checked_sub(1)?)
                    .and_then(|line| document.text(line.content))
                    // The place is past the last line end: the line it starts is empty.
                    .unwrap_or_default();
                Some((position, line))
            });
            toml_syntax_in(
                lang,
                path,
                at.as_ref().map(|(position, line)| (position, *line)),
                detail,
            )
        }
    }
}

/// A DUT profile, a model or a type file has error diagnostics (`errors` of them); they were
/// written above the message. In `lang` (FX-GEN2: the reason of a listed profile in both
/// languages).
pub(crate) fn decode_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    errors: usize,
) -> String {
    let noun = plural(errors, "error", "errors");
    hbs_schema::human_format!(
        lang,
        "hbs: {}: cannot use contents ({errors} {noun} listed above)",
        "hbs: {}: 내용을 쓸 수 없다(문제 진단 {errors}개, 위에 적었다)",
        path.display()
    )
}

pub(crate) fn machine_error(error: &hbs_machine_store::read::StoreError) -> String {
    machine_error_in(crate::presentation::language(), error)
}
pub(crate) fn machine_error_in(
    lang: hbs_schema::language::Language,
    error: &hbs_machine_store::read::StoreError,
) -> String {
    use hbs_machine_store::read::StoreError as E;
    match error {
        E::RootNotAbsolute { path } => hbs_schema::human_format!(
            lang,
            "{}: path is not absolute",
            "{}: 절대 경로가 아님",
            path.display()
        ),
        E::Io {
            file,
            operation,
            detail,
            ..
        } => format!(
            "{}: {operation}: {}",
            file.display(),
            crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
        ),
        // The store's own words in `lang` (`StoreDetail`).
        E::Malformed { file, detail, .. }
        | E::WriteBusy { file, detail }
        | E::Conflict { file, detail } => format!("{}: {}", file.display(), detail.text_in(lang)),
        // Values as a file or a pack wrote them: shown as written.
        E::Format { file, detail, .. } => format!("{}: {detail}", file.display()),
        E::VersionUnknown { file, found, .. } => {
            hbs_schema::human_format!(
                lang,
                "{}: Value unknown to this version {found}",
                "{}: 이 버전이 모르는 값 {found}",
                file.display()
            )
        }
        E::Save { file, failure } => match failure.as_ref() {
            hbs_files::SaveFailure::ChangedOnDisk { .. } => changed_on_disk_in(lang, file),
            hbs_files::SaveFailure::Step {
                step,
                failure,
                leftover: rest,
            } => {
                let mut message = save_failed_in(lang, file, *step, &failure.detail);
                if let Some(rest) = rest {
                    message.push('\n');
                    message.push_str(&leftover_in(lang, &rest.path, &rest.failure.detail));
                }
                message
            }
        },
        E::AppFolders(hbs_files::AppFolderError::Call { detail, code, .. }) => {
            hbs_schema::human_format!(
                lang,
                "Could not read save folder ({code}): {}",
                "저장 폴더를 읽지 못함 ({code}): {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
            )
        }
        E::AppFolders(hbs_files::AppFolderError::NoCall { .. }) => lang
            .label(
                "No system call for the save folder",
                "저장 폴더를 읽는 시스템 호출이 없음",
            )
            .into(),
    }
}

pub(crate) fn bench_error(error: &crate::CliError) -> String {
    bench_error_in(crate::presentation::language(), error)
}
pub(crate) fn bench_error_in(
    lang: hbs_schema::language::Language,
    error: &crate::CliError,
) -> String {
    use crate::CliError as E;
    match error {
        E::BenchRequest(kind, detail) => match detail {
            Some(raw) => format!("{} · {raw}", kind.as_str()),
            None => kind.as_str().into(),
        },
        E::MachineHost { detail, .. } => detail.text(lang).to_owned(),
        E::Control { words } => words.text(lang).to_owned(),
        E::GroupReach { detail } | E::LiveTest { detail } => detail.text(lang).to_owned(),
        E::Output { detail, .. } => hbs_schema::human_format!(
            lang,
            "hbs: Output: Unavailable ({})",
            "hbs: 출력: 쓸 수 없음({})",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
        ),
        E::ExpectedChain { detail } => detail.text(lang).to_owned(),
        E::Suite { words, .. } => words.text(lang).to_owned(),
        E::Link(e) => e.detail.clone(),
        E::Machine(e) => machine_error_in(lang, e),
        E::Input(e) => input_in(lang, e),
        E::Engine(e) => engine_in(lang, e),
        E::Store(e) => store_in(lang, e, Path::new(RECORD_FILE)),
        E::IncompleteBench(cause) => bench_error_in(lang, cause),
        E::Fold(e) => fold_in(lang, e, Path::new(RECORD_FILE)),
        E::OutPath { path, detail } => out_path_in(lang, path, detail),
        E::AbsolutePath { path, detail } => crate::load_text::absolute_path_in(lang, path, detail),
        E::RunOption { option, detail } => format!("{option}: {}", detail.text(lang)),
        E::RealTime { detail } => detail.text(lang).to_owned(),
        E::Pack { path, detail } => format!("{}: {}", path.display(), detail.text(lang)),
        E::InputDigest { expected, actual } => hbs_schema::human_format!(
            lang,
            "Run input digest mismatch: expected {}, actual {}",
            "실행 입력 다이제스트가 다르다: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        ),
        E::TestCount { .. } => crate::load_text::no_test_files_in(lang).into(),
        E::NotUnicode { path } => not_unicode_in(lang, path),
        E::Text {
            path,
            error: hbs_text::TextError::InvalidUtf8 { valid_up_to, .. },
        } => hbs_schema::human_format!(
            lang,
            "{}: invalid UTF-8 (from byte {valid_up_to})",
            "{}: UTF-8이 아니다(바이트 {valid_up_to}부터)",
            path.display()
        ),
        E::Toml {
            path,
            error: TomlError::InvalidUtf8 { valid_up_to },
        } => hbs_schema::human_format!(
            lang,
            "{}: invalid UTF-8 (from byte {valid_up_to})",
            "{}: UTF-8이 아니다(바이트 {valid_up_to}부터)",
            path.display()
        ),
        E::Toml {
            path,
            error: TomlError::Syntax { detail, .. },
        } => toml_syntax_in(lang, path, None, detail),
        E::Decode { path } => hbs_schema::human_format!(
            lang,
            "{}: could not read contents",
            "{}: 내용을 읽지 못함",
            path.display()
        ),
        E::Project { path, error } => crate::load_text::project_in(lang, path, error),
        E::ProjectsDiffer { first, other } => {
            crate::load_text::projects_differ_in(lang, first, other)
        }
        E::Chain(hbs_files::ChainError::LengthMismatch { expected, read }) => {
            let digests = plural(*expected, "digest", "digests");
            let files = plural(*read, "file", "files");
            hbs_schema::human_format!(
                lang,
                "Received {expected} {digests} for {read} {files} in the chain",
                "다이제스트 {expected}개를 받았는데 사슬의 파일은 {read}개다"
            )
        }
        E::Chain(error) => crate::load_text::chain_in(lang, error, Path::new("")),
        E::TooManyTypes { count } => crate::load_text::too_many_types_in(lang, *count),
        E::RoleTypeMissing { role, type_name } => {
            crate::load_text::role_type_missing_in(lang, role, type_name)
        }
        E::RoleTypeAmbiguous { role, type_name } => {
            crate::load_text::role_type_ambiguous_in(lang, role, type_name)
        }
        E::Units(e) => crate::load_text::units_in(lang, e),
        E::BenchLayer(fault) => bench_layer_in(lang, fault),
        E::SuiteDeclaresDuts { path } => suite_declares_duts_in(lang, path),
        E::SuiteProfiles { path, count } => suite_profiles_in(lang, path, *count),
    }
}

/// The line of a run suite that declares its DUT profiles when `--dut` is given too (ADR 0058,
/// `hbs_cli.md` 「실행 묶음」의 `SuiteDeclaresDuts`; the bytes are the contract).
pub(crate) fn suite_declares_duts_in(lang: hbs_schema::language::Language, path: &Path) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: suite {} declares its DUT profiles; do not also give --dut",
        "hbs: 묶음 {}: DUT 프로필을 선언했다. --dut를 함께 쓰지 않는다",
        path.display()
    )
}

/// The line of a run suite that declares `count` DUT profiles for a command that takes one
/// (`hbs plan --suite`, a bench run; package SUITE-N2, `hbs_cli.md` 「실행 묶음」의
/// `SuiteProfiles`).
pub(crate) fn suite_profiles_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    count: usize,
) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: suite {} declares {count} DUT profiles; this command takes one profile",
        "hbs: 묶음 {}: DUT 프로필 {count}개를 선언했다. 이 명령은 프로필 하나를 받는다",
        path.display()
    )
}

/// The line of a bench whose layers could not be used (`hbs_cli.md` "P2-C · 로컬 벤치 층", the
/// error table; the bytes are the contract). The reason of an unreadable local layer is the
/// text of its read error after the path the line already names (8.2).
pub(crate) fn bench_layer_in(
    lang: hbs_schema::language::Language,
    fault: &crate::BenchLayerFault,
) -> String {
    use crate::BenchLayerFault as F;
    match fault {
        F::NotBenchName { path } => hbs_schema::human_format!(
            lang,
            "hbs: {}: not a bench file name (<name>.bench.toml)",
            "hbs: {}: 벤치 파일의 이름이 아니다(<이름>.bench.toml)",
            path.display()
        ),
        F::Unreadable { path, error } => {
            let reason = match error {
                InputError::Read { detail, .. } => hbs_schema::human_format!(
                    lang,
                    "could not read file: {}",
                    "파일을 읽지 못했다: {}",
                    crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
                ),
                InputError::Limit { exceeded, .. } => hbs_schema::human_format!(
                    lang,
                    "could not read file: {}",
                    "파일을 읽지 못했다: {}",
                    exceeded.message_in(lang)
                ),
                InputError::DigestMismatch {
                    expected, actual, ..
                } => hbs_schema::human_format!(
                    lang,
                    "digest mismatch: expected {}, read {}",
                    "다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
                    expected.as_str(),
                    actual.as_str()
                ),
                InputError::PathForm { text } => {
                    hbs_schema::human_format!(lang, "invalid path {text}", "잘못된 경로 {text}")
                }
            };
            hbs_schema::human_format!(
                lang,
                "hbs: bench local layer {}: unavailable ({reason})",
                "hbs: 벤치 로컬 층 {}: 쓸 수 없음({reason})",
                path.display()
            )
        }
        F::Problems { path, count, .. } => {
            let noun = plural(*count, "problem", "problems");
            hbs_schema::human_format!(
                lang,
                "hbs: bench local layer {}: unavailable ({count} {noun})",
                "hbs: 벤치 로컬 층 {}: 쓸 수 없음(문제 {count}개)",
                path.display()
            )
        }
    }
}

/// A detail of the engine side: its kind's spelling, then its text, which the engine, the link
/// or an adapter wrote in one language, after the engine's raw marker (`ux.md` 13.1, the named
/// limit).
pub(crate) fn detail_text_in(
    lang: hbs_schema::language::Language,
    detail: &hbs_schema::Detail,
) -> String {
    match &detail.text {
        Some(text) => format!(
            "{} · {}",
            detail.kind,
            crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, text)
        ),
        None => detail.kind.clone(),
    }
}
pub(crate) fn wiring_error_in(
    lang: hbs_schema::language::Language,
    problem: &hbs_bench::WiringProblem,
) -> String {
    use hbs_bench::WiringProblem as W;
    let (role, target, reason) = match problem {
        W::Unwired { role } => {
            return hbs_schema::human_format!(
                lang,
                "{}: no wiring",
                "{}: 배선 없음",
                role.as_str()
            );
        }
        W::Duplicate { role, targets } => {
            return hbs_schema::human_format!(
                lang,
                "{}: duplicate wiring {}",
                "{}: 중복 배선 {}",
                role.as_str(),
                targets.join(", ")
            );
        }
        W::DeviceUnknown { role, target } => (
            role,
            target,
            lang.label("No declared devices", "선언한 장비 없음"),
        ),
        W::NotOpened { role, target } => (
            role,
            target,
            lang.label("No open devices", "열린 장비 없음"),
        ),
        W::TypeNotOffered { role, target } => (
            role,
            target,
            lang.label("No endpoint of the role type", "역할 타입의 끝점 없음"),
        ),
        W::Ambiguous { role, target } => (
            role,
            target,
            lang.label(
                "Wiring does not identify a unique endpoint",
                "배선의 끝점을 하나로 정할 수 없음",
            ),
        ),
        W::ChannelMissing { role, target } => (
            role,
            target,
            lang.label("Channel unspecified", "채널을 지정하지 않음"),
        ),
        W::EndpointUnknown { role, target } => (
            role,
            target,
            lang.label("No declared endpoints", "선언한 끝점 없음"),
        ),
        W::ChannelUnknown { role, target } => (
            role,
            target,
            lang.label("No reported channels", "보고된 채널 없음"),
        ),
        W::TypeMismatch {
            role,
            target,
            wanted,
            offered,
        } => {
            return hbs_schema::human_format!(
                lang,
                "{} · {target}: expected type {wanted}, reported type {offered}",
                "{} · {target}: 기대 타입 {wanted}, 보고 타입 {offered}",
                role.as_str()
            );
        }
        W::GroupMissing {
            role,
            target,
            group,
        } => {
            return hbs_schema::human_format!(
                lang,
                "{} · {target}: required group {} missing",
                "{} · {target}: 필요한 그룹 {} 없음",
                role.as_str(),
                group.as_str()
            );
        }
        W::ChannelShared { role, target, with } => {
            return hbs_schema::human_format!(
                lang,
                "{} · {target}: same channel as {}",
                "{} · {target}: {} 역할과 같은 채널",
                role.as_str(),
                with.as_str()
            );
        }
        _ => {
            return lang
                .label(
                    "Value unknown to this version (wiring diagnostic)",
                    "이 버전이 모르는 값(배선 진단)",
                )
                .into();
        }
    };
    format!("{} · {target}: {reason}", role.as_str())
}

/// Why an address cannot be a device key, in both languages (`AddressProblem::description_in`).
pub(crate) fn address_error(
    problem: hbs_bench::AddressProblem,
) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|lang| problem.description_in(lang).to_owned())
}

/// A value this version does not know, with its spelling as received (ux 3: `Value unknown to
/// this version {value}` / `이 버전이 모르는 값 {값}`).
pub(crate) fn value_unknown(raw: &str) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|lang| {
        format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.text(lang)
        )
    })
}

/// Why a value of the control channel does not fit its declared type, in `lang`. What was
/// received (the JSON text, the unit symbol) is shown as given.
pub(crate) fn value_fault_in(
    lang: hbs_schema::language::Language,
    fault: &hbs_wire::device::ValueFault,
) -> String {
    use hbs_wire::device::ValueFault as F;
    match fault {
        F::NotOfType { raw } => hbs_schema::human_format!(
            lang,
            "not a value of the declared type: {raw}",
            "선언한 타입의 값이 아님: {raw}"
        ),
        F::UnitUnknown { symbol } => hbs_schema::human_format!(
            lang,
            "unit {symbol} is not registered or not of the declared dimension",
            "등록되지 않았거나 선언한 차원이 아닌 단위: {symbol}"
        ),
        F::UnitMissing => lang
            .label("a quantity without a unit", "단위 없는 수량")
            .to_owned(),
    }
}
pub(crate) fn exchange_error_in(
    lang: hbs_schema::language::Language,
    outcome: &hbs_engine::ExchangeOutcome,
) -> String {
    use hbs_engine::ExchangeOutcome::*;
    match outcome {
        Done => lang.label("Complete", "완료").into(),
        AdapterRejected { detail } => hbs_schema::human_format!(
            lang,
            "Refused · {}",
            "거부 · {}",
            detail_text_in(lang, detail)
        ),
        NotSent { detail } => hbs_schema::human_format!(
            lang,
            "Not sent · {}",
            "보내지 않음 · {}",
            detail_text_in(lang, detail)
        ),
        Unknown { cause, detail } => hbs_schema::human_format!(
            lang,
            "Unknown · {} · {}",
            "알 수 없음 · {} · {}",
            cause.as_str(),
            detail_text_in(lang, detail)
        ),
    }
}
/// [`exchange_error_in`] in both languages.
pub(crate) fn exchange_error_text(
    outcome: &hbs_engine::ExchangeOutcome,
) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|lang| exchange_error_in(lang, outcome))
}

pub(crate) fn identity_gaps(gaps: &[hbs_bench::IdentityGap]) -> String {
    use hbs_bench::IdentityGap as Gap;
    gaps.iter()
        .map(|gap| match gap {
            Gap::Missing { key, expected } => {
                crate::console_format!(
                    "{}: expected {expected}, no report",
                    "{}: 기대 {expected}, 보고 없음",
                    key.as_str()
                )
            }
            Gap::Repeated {
                key,
                expected,
                reported,
            } => crate::console_format!(
                "{}: expected {expected}, duplicate reports {}",
                "{}: 기대 {expected}, 중복 보고 {}",
                key.as_str(),
                reported.join(", ")
            ),
            Gap::Differs {
                key,
                expected,
                reported,
            } => crate::console_format!(
                "{}: expected {expected}, reported {reported}",
                "{}: 기대 {expected}, 보고 {reported}",
                key.as_str()
            ),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

// 8.3: store errors.

/// A store error. `record` is the record file of the run folder the error is about (`<기록>`).
pub(crate) fn store(error: &StoreError, record: &Path) -> String {
    store_in(crate::presentation::language(), error, record)
}
pub(crate) fn store_in(
    lang: hbs_schema::language::Language,
    error: &StoreError,
    record: &Path,
) -> String {
    match error {
        StoreError::Fold { error } => fold_in(lang, error, record),
        StoreError::LineTooLong { number, limit } => hbs_schema::human_format!(
            lang,
            "hbs: {}:{number}: Unavailable (record line exceeds {limit} bytes)",
            "hbs: {}:{number}: 쓸 수 없음(기록 줄 {limit}바이트 초과)",
            record.display()
        ),
        StoreError::MissingLf { number, .. } => {
            hbs_schema::human_format!(
                lang,
                "{} (line {})",
                "{} ({}행)",
                torn_in(lang, record),
                number
            )
        }
        StoreError::TooManyLines { path, limit } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: Unavailable (record exceeds {limit} lines)",
                "hbs: {}: 쓸 수 없음(기록 줄 상한 {limit} 초과)",
                path.display()
            )
        }
        StoreError::Create { path, detail } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: could not create: {}",
                "hbs: {}: 만들지 못했다: {}",
                path.display(),
                crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, detail)
            )
        }
        StoreError::Exists { path } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: already exists. Overwrite refused",
                "hbs: {}: 이미 있다. 덮지 않는다",
                path.display()
            )
        }
        StoreError::Write { path, detail } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: could not write: {}",
                "hbs: {}: 쓰지 못했다: {}",
                path.display(),
                crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, detail)
            )
        }
        StoreError::Read { path, detail } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {}: could not read: {}",
                "hbs: {}: 읽지 못했다: {}",
                path.display(),
                crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, detail)
            )
        }
        StoreError::Line { number, error } => hbs_schema::human_format!(
            lang,
            "hbs: {}:{number}: invalid record line: {}",
            "hbs: {}:{number}: 기록 줄이 아니다: {}",
            record.display(),
            line_fault_in(lang, error)
        ),
        StoreError::UnknownFields { number, fields } => hbs_schema::human_format!(
            lang,
            "hbs: {}:{number}: member unknown to this version: {}",
            "hbs: {}:{number}: 이 버전이 모르는 멤버: {}",
            record.display(),
            fields.join(", ")
        ),
        StoreError::SourceMismatch => lang
            .label(
                "hbs: internal error: record header target differs from store source",
                "hbs: 내부 결함: 기록 머리의 대상이 저장소의 원천과 다르다",
            )
            .to_owned(),
        StoreError::InvalidName { name } => {
            hbs_schema::human_format!(
                lang,
                "hbs: internal error: invalid run folder name: {name}",
                "hbs: 내부 결함: 실행 폴더 이름을 쓸 수 없다: {name}"
            )
        }
        StoreError::DigestMismatch { expected, actual } => hbs_schema::human_format!(
            lang,
            "hbs: internal error: input digest mismatch: expected {}, actual {}",
            "hbs: 내부 결함: 저장할 입력의 다이제스트가 다르다: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        ),
    }
}

/// `<까닭>` of a record line that is not one, or that cannot be written (also the cause of a
/// units input that cannot be written, 20.9 `Units`): the codec's own words of its fault in the
/// console's language (`WireError::message_in`, package FU-LANG; before, this crate worded each
/// variant itself, in the same words).
pub(crate) fn line_fault(error: &WireError) -> String {
    line_fault_in(crate::presentation::language(), error)
}
pub(crate) fn line_fault_in(lang: hbs_schema::language::Language, error: &WireError) -> String {
    error.message_in(lang)
}

/// The record read back ends with bytes after its last line end.
pub(crate) fn torn_in(lang: hbs_schema::language::Language, record: &Path) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}: truncated final line. Incomplete record",
        "hbs: {}: 마지막 줄이 찢겼다. 기록이 미완이다",
        record.display()
    )
}

/// The line after a store error or an engine error once the run folder exists.
pub(crate) fn incomplete(folder: &Path) -> String {
    crate::console_format!(
        "hbs: Incomplete record: {}",
        "hbs: 기록이 미완이다: {}",
        folder.display()
    )
}

// 8.4: the engine and the fold.

pub(crate) fn engine(error: &EngineError) -> String {
    engine_in(crate::presentation::language(), error)
}
pub(crate) fn engine_in(lang: hbs_schema::language::Language, error: &EngineError) -> String {
    match error {
        EngineError::ContextMismatch { role } => hbs_schema::human_format!(
            lang,
            "hbs: internal error: planned role {} does not match the declaration",
            "hbs: 내부 결함: 계획의 {} 역할이 선언과 맞지 않는다",
            role.as_str()
        ),
        EngineError::Unsupported {
            role,
            member,
            cause,
        } => {
            let why = match cause {
                // Since FX-ENG3 the engine reads derived readings by their pattern; this cause
                // stands only for a declaration the extractor does not read (FX-ENG3 request 2).
                UnsupportedCause::DerivedReading => lang.label(
                    "the extractor of this version does not read this derived reading's declaration",
                    "이 판의 추출기는 이 파생 읽기의 선언을 읽지 못한다",
                ),
                UnsupportedCause::SafeVerbRule => lang.label(
                    "A safe action must de_energize toward safety and take no parameters",
                    "안전 동작은 안전 쪽으로 de_energize이고 매개변수가 없어야 한다",
                ),
                UnsupportedCause::StartArguments => lang.label(
                    "This engine version cannot send start arguments",
                    "이 판의 엔진은 start의 인자를 보내지 않는다",
                ),
            };
            hbs_schema::human_format!(
                lang,
                "hbs: Unavailable ({}.{}: {why})",
                "hbs: 쓸 수 없음({}.{}: {why})",
                role.as_str(),
                member.as_str()
            )
        }
        EngineError::SafeOrderRefused(refusal) => {
            crate::load_text::refusal_spelling_in(lang, &refusal.kind, &refusal.subject, None)
        }
        // The engine's words after their marker (`ux.md` 13.1, the named limit).
        EngineError::DebugRejected { detail } => hbs_schema::human_format!(
            lang,
            "hbs: Debug · Unavailable ({})",
            "hbs: 디버그 · 쓸 수 없음({})",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, detail)
        ),
        EngineError::UnexpectedInput { detail } => {
            hbs_schema::human_format!(
                lang,
                "hbs: internal error: engine refused host input: {}",
                "hbs: 내부 결함: 엔진이 호스트의 입력을 받지 않았다: {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, detail)
            )
        }
        EngineError::AlreadyFinished => lang
            .label(
                "hbs: internal error: input after engine finished",
                "hbs: 내부 결함: 끝난 엔진에 입력을 넣었다",
            )
            .to_owned(),
    }
}

pub(crate) fn fold(error: &FoldError, record: &Path) -> String {
    fold_in(crate::presentation::language(), error, record)
}
pub(crate) fn fold_in(
    lang: hbs_schema::language::Language,
    error: &FoldError,
    record: &Path,
) -> String {
    let record = record.display();
    match error {
        FoldError::TooManyLines { n, limit } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: Unavailable (record exceeds {limit} lines, n {n})",
                "hbs: {record}: 쓸 수 없음(기록 줄 상한 {limit} 초과, n {n})"
            )
        }
        FoldError::NoHeader => hbs_schema::human_format!(
            lang,
            "hbs: {record}: invalid record: header missing",
            "hbs: {record}: 기록이 아니다: 머리가 없다"
        ),
        FoldError::UnknownRecordVersion { record: version } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: unsupported record version {version}",
                "hbs: {record}: 기록이 아니다: 모르는 기록 판 {version}"
            )
        }
        FoldError::OutOfOrder { n } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: invalid record: line number out of sequence (n {n})",
                "hbs: {record}: 기록이 아니다: 줄 번호가 어긋난다(n {n})"
            )
        }
        FoldError::AfterTail { n } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: invalid record: line after trailer (n {n})",
                "hbs: {record}: 기록이 아니다: 꼬리 뒤에 줄이 있다(n {n})"
            )
        }
        FoldError::MixedSource { n } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: invalid record: line source differs from header (n {n})",
                "hbs: {record}: 기록이 아니다: 원천이 머리와 다른 줄(n {n})"
            )
        }
        FoldError::Misplaced { n } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: invalid record: line has no position (n {n})",
                "hbs: {record}: 기록이 아니다: 자리가 없는 줄(n {n})"
            )
        }
        // The error of contract 29c (`hbs_record.md` 6.1), the row of `hbs_cli.md` 8.4.
        FoldError::TooDeep { n } => {
            hbs_schema::human_format!(
                lang,
                "hbs: {record}: invalid record: scope exceeds {MAX_SCOPE_DEPTH} levels (n {n})",
                "hbs: {record}: 기록이 아니다: 범위가 {MAX_SCOPE_DEPTH}겹보다 깊은 줄(n {n})"
            )
        }
    }
}

// 8.5: faults and the other messages of the host. `reason` is `<까닭>` (`Why::reason`).

pub(crate) fn launch_failed(sim_host: &Path, reason: &str) -> String {
    crate::console_format!(
        "hbs: could not start simulator: {}: {reason}",
        "hbs: 시뮬레이터를 띄우지 못했다: {}: {reason}",
        sim_host.display()
    )
}

pub(crate) fn handshake_failed(reason: &str) -> String {
    crate::console_format!(
        "hbs: simulator handshake failed: {reason}",
        "hbs: 시뮬레이터와 첫 요청이 맞지 않았다: {reason}"
    )
}

pub(crate) fn open_failed(role: &str, reason: &str) -> String {
    crate::console_format!(
        "hbs: could not open device for role {role}: {reason}",
        "hbs: 역할 {role}의 장비를 열지 못했다: {reason}"
    )
}

pub(crate) fn port_lost(reason: &str) -> String {
    crate::console_format!(
        "hbs: simulator connection lost: {reason}",
        "hbs: 시뮬레이터와의 연결을 잃었다: {reason}"
    )
}

pub(crate) fn sim_not_exited(reap: Duration) -> String {
    crate::console_format!(
        "hbs: simulator did not exit within {}. Termination withheld",
        "hbs: 시뮬레이터가 {} 안에 끝나지 않았다. 끝내지 않는다",
        millis(reap)
    )
}

/// A simulator that exited while what is left of its job and its output was not seen to end
/// within `reap`, or the wait for it failed with `error` (SIM-REAP).
pub(crate) fn sim_unsettled(reap: Duration, error: Option<&str>) -> String {
    match error {
        None => crate::console_format!(
            "hbs: simulator exited. End of its remaining processes and output unconfirmed within {}",
            "hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 {} 안에 확인하지 못했다",
            millis(reap)
        ),
        Some(error) => crate::console_format!(
            "hbs: simulator exited. End of its remaining processes and output unconfirmed: {error}",
            "hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 확인하지 못했다: {error}"
        ),
    }
}

pub(crate) fn sim_reap_failed(text: &str) -> String {
    crate::console_format!(
        "hbs: simulator exit status unknown: {text}",
        "hbs: 시뮬레이터가 끝났는지 알 수 없다: {text}"
    )
}

/// The line of a run whose plan the static check refused (the record's refusal stage
/// `static_check`, FR-VER-2): the stage word of ux 3 and the count of its diagnostics.
pub(crate) fn refused(diagnostics: usize) -> String {
    let noun = plural(diagnostics, "diagnostic", "diagnostics");
    crate::console_format!(
        "hbs: static check refused the plan ({diagnostics} {noun}). Tests did not run",
        "hbs: 정적 검사가 계획을 거부했다(진단 {diagnostics}개). 테스트를 돌리지 않았다"
    )
}

/// The English noun for `count` things: `one` for exactly one, else `many` (FR-VER-9).
pub(crate) fn plural(count: usize, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}

/// Why `--require verified` refuses every run (FR-GAP-6, FR-FNB-24): the fact, not a stage of
/// development. The record keeps the subject `--require verified` only.
pub(crate) fn verification_unavailable() -> &'static str {
    crate::presentation::label(
        "no driver of this run is verified on real equipment: this version records only the levels Declared and Matches own simulation",
        "이 실행의 드라이버 가운데 실장비에서 검증된 것이 없다. 이 판이 기록하는 수준은 선언됨과 자기 시뮬레이션과 일치뿐이다",
    )
}

pub(crate) fn no_tests() -> &'static str {
    crate::presentation::label(
        "hbs: no tests. Simulator was not started",
        "hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다",
    )
}

/// The line of a run whose selection (`--test`, `--tag`) chose no test of a plan that has tests
/// (`hbs_cli.md` 8.5, the stage-wide review's contract problem 4). Not a refusal: the run goes on
/// and runs nothing (exit code 3), and this line says why.
pub(crate) fn nothing_selected() -> &'static str {
    crate::presentation::label(
        "hbs: no tests matched the selection (--test, --tag)",
        "hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다",
    )
}

/// An error reply to `device.close` or `shutdown`: the spelling of its kind and its `detail`.
pub(crate) fn closing_error(kind: &str, detail: Option<&str>) -> String {
    closing_error_in(crate::presentation::language(), kind, detail)
}
pub(crate) fn closing_error_in(
    lang: hbs_schema::language::Language,
    kind: &str,
    detail: Option<&str>,
) -> String {
    match detail {
        Some(detail) => hbs_schema::human_format!(
            lang,
            "hbs: shutdown error: {kind} {detail}",
            "hbs: 끝내는 요청에 오류 답: {kind} {detail}"
        ),
        None => hbs_schema::human_format!(
            lang,
            "hbs: shutdown error: {kind}",
            "hbs: 끝내는 요청에 오류 답: {kind}"
        ),
    }
}

/// A reply to `device.close` or `shutdown` that is not understood: the received text.
pub(crate) fn closing_not_understood(raw: &str) -> String {
    closing_not_understood_in(crate::presentation::language(), raw)
}
pub(crate) fn closing_not_understood_in(lang: hbs_schema::language::Language, raw: &str) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: unrecognized shutdown response: {raw}",
        "hbs: 끝내는 요청에 알아듣지 못한 답: {raw}"
    )
}

pub(crate) fn closing_no_answer(sim_reply: Duration) -> String {
    crate::console_format!(
        "hbs: no shutdown response within {}",
        "hbs: 끝내는 요청에 {} 안에 답이 없다",
        millis(sim_reply)
    )
}

/// A request that ends the session refused before it was written, or the connection ended
/// before its reply: `<까닭>` of the end reason. The record already holds the end of the run,
/// so this is no fault line (the lead's decision on F4 of the review of S1-15; the row is for
/// the table of 8.5).
pub(crate) fn closing_lost(reason: &str) -> String {
    crate::console_format!(
        "hbs: connection lost during simulator shutdown: {reason}",
        "hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: {reason}"
    )
}

// The `device.safe` that a run sends for an opened role after it failed while the simulator
// ran (`hbs_cli.md` 6.1): how it went is said, not recorded. The rows are for the table of 8.5.

/// An error reply to the `device.safe` of `role`: the spelling of its kind and its `detail`.
pub(crate) fn safe_error(role: &str, kind: &str, detail: Option<&str>) -> String {
    match detail {
        Some(detail) => crate::console_format!(
            "hbs: safety request error for role {role}: {kind} {detail}",
            "hbs: 역할 {role}의 안전화 요청에 오류 답: {kind} {detail}"
        ),
        None => crate::console_format!(
            "hbs: safety request error for role {role}: {kind}",
            "hbs: 역할 {role}의 안전화 요청에 오류 답: {kind}"
        ),
    }
}

/// A reply to the `device.safe` of `role` that is not understood: the received text.
pub(crate) fn safe_not_understood(role: &str, raw: &str) -> String {
    crate::console_format!(
        "hbs: unrecognized safety response for role {role}: {raw}",
        "hbs: 역할 {role}의 안전화 요청에 알아듣지 못한 답: {raw}"
    )
}

/// A done reply to the `device.safe` of `role` that does not say the role's channel was
/// commanded (`commanded` false, or no entry for it): the received text.
pub(crate) fn safe_not_commanded(role: &str, raw: &str) -> String {
    crate::console_format!(
        "hbs: safety response for role {role} did not confirm a command: {raw}",
        "hbs: 역할 {role}의 안전화 요청에 지령했다고 하지 않은 답: {raw}"
    )
}

/// A channel of `role` that the safing did not command, or whose command is not known: its end
/// state is unknown (ux.md 3, the end state of a channel; HB-17).
pub(crate) fn safe_unconfirmed(role: &str, channel: &str) -> String {
    crate::console_format!(
        "hbs: end state of {role} channel {channel}: Unknown",
        "hbs: 끝 상태 {role} 채널 {channel}: 알 수 없음"
    )
}

/// The messages of the simulator received past `LOG_LINES_MAX` lines of the run and not
/// written (`hbs_cli.md` 21.5).
pub(crate) fn unsaid(count: u64) -> String {
    crate::console_format!(
        "hbs: received {count} additional simulator messages. They were not used",
        "hbs: 시뮬레이터의 메시지 {count}개를 더 받았다. 쓰지 않았다"
    )
}

/// The `device.event` messages that came while the engine did not run (before it started, and
/// while the session ended after it completed) and did not pass the checks 1 to 3 of
/// `hbs_cli.md` 21.3: how many failed each check, in the order of the checks, a check that none
/// failed left out; `None` when none failed (21.9 item 5; S2-C decisions 51, C7).
pub(crate) fn unserved(unread: u64, unknown: u64, uncredited: u64) -> Option<String> {
    let counted: Vec<String> = [
        (
            crate::presentation::label("Unreadable message", "읽히지 않는 메시지"),
            unread,
        ),
        (
            crate::presentation::label("Message for unknown subscription", "모르는 구독의 메시지"),
            unknown,
        ),
        (
            crate::presentation::label("Message sent without credit", "credit 없이 보낸 메시지"),
            uncredited,
        ),
    ]
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .map(|(what, count)| crate::console_format!("{what}: {count}", "{what} {count}개"))
    .collect();
    (!counted.is_empty()).then(|| {
        crate::console_format!(
            "hbs: discarded device.event received while the engine was idle: {}",
            "hbs: 엔진이 돌지 않는 동안 받은 device.event를 버렸다: {}",
            counted.join(", ")
        )
    })
}

/// The answers `unsupported` to the adapter's requests that were refused before they were
/// written while the connection was alive (21.9 item 6; S2-C decisions 51, C12).
pub(crate) fn unanswered(count: u64) -> String {
    // One in the singular (`ux.md` 13.3, package UXR-FIN2).
    let noun = if count == 1 { "request" } else { "requests" };
    crate::console_format!(
        "hbs: could not send unsupported responses to {count} adapter {noun}: refused before write",
        "hbs: 어댑터의 요청 {count}개에 unsupported 답을 보내지 못했다: 쓰기 전에 거절되었다"
    )
}

/// The exchange outstanding when the run stopped got no answer within `sim_reply`; no safing
/// request was sent (`hbs_cli.md` 21.3, the abort path item 4).
pub(crate) fn abort_unanswered(sim_reply: Duration) -> String {
    crate::console_format!(
        "hbs: pending request timed out after {} during stop. No safety request was sent",
        "hbs: 실행을 멈추는 중에 걸린 요청에 {} 안에 답이 없다. 안전화 요청을 보내지 않았다",
        millis(sim_reply)
    )
}

/// A store error of the attachment of the capture `handle` (`hbs_cli.md` 8.3, 21.2 `Capture`):
/// the text of 8.3 with the attachment file `attachment` as `<기록>` (a line of the attachment
/// the codec refused is a line of that file, `hbs_run_store.md` 13 item 17), and the text of a
/// handle named like a Windows device.
pub(crate) fn attachment_store(error: &StoreError, attachment: &Path, handle: &str) -> String {
    match error {
        StoreError::InvalidName { .. } => attachment_name(handle),
        other => store(other, attachment),
    }
}

/// The capture `handle` is named like a Windows device: its attachment file cannot be made
/// (`hbs_cli.md` 8.3, S2-C decisions 46 item 2). Not an internal fault: the name comes from the
/// test file.
pub(crate) fn attachment_name(handle: &str) -> String {
    crate::console_format!(
        "hbs: invalid attachment name for capture {handle}: reserved Windows device name",
        "hbs: 잡기 {handle}의 첨부 파일 이름을 쓸 수 없다: Windows가 장치에 쓰는 이름이다"
    )
}

pub(crate) fn output(detail: &str) -> String {
    crate::console_format!(
        "hbs: could not write results: {}",
        "hbs: 결과를 쓰지 못했다: {}",
        crate::presentation::raw_in(
            crate::presentation::language(),
            crate::presentation::Raw::Os,
            detail
        )
    )
}

// 19.8: `hbs fmt`. A file it cannot read or that is not UTF-8 has the words of 8.2 ([`input`],
// [`not_utf8`]); an output it cannot write has those of 8.5 ([`output`]).

/// A file `format` refused (`HasErrors`); its `errors` error diagnostics were written above.
pub(crate) fn fmt_refused(path: &Path, errors: usize) -> String {
    let noun = plural(errors, "error", "errors");
    crate::console_format!(
        "hbs: {}: formatting refused ({errors} {noun} listed above)",
        "hbs: {}: 정리하지 않았다(문제 진단 {errors}개, 위에 적었다)",
        path.display()
    )
}

/// The file on disk is no longer the bytes it was read with, or is gone; it was not written.
pub(crate) fn changed_on_disk(path: &Path) -> String {
    changed_on_disk_in(crate::presentation::language(), path)
}
pub(crate) fn changed_on_disk_in(lang: hbs_schema::language::Language, path: &Path) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}: changed on disk after reading. Write refused",
        "hbs: {}: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다",
        path.display()
    )
}

/// The save of a file failed at `step`; the file holds the bytes it held before.
pub(crate) fn save_failed(path: &Path, step: SaveStep, detail: &str) -> String {
    save_failed_in(crate::presentation::language(), path, step, detail)
}
pub(crate) fn save_failed_in(
    lang: hbs_schema::language::Language,
    path: &Path,
    step: SaveStep,
    detail: &str,
) -> String {
    let step = match step {
        SaveStep::Compare => lang.label("Compare", "비교"),
        SaveStep::WriteTemporary => lang.label("Write temporary file", "임시 파일 쓰기"),
        SaveStep::Replace => lang.label("Replace", "바꾸기"),
    };
    hbs_schema::human_format!(
        lang,
        "hbs: {}: could not save ({step}): {}",
        "hbs: {}: 저장하지 못했다({step}): {}",
        path.display(),
        crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
    )
}

/// The temporary file of a failed save could not be removed and stays.
pub(crate) fn leftover(temporary: &Path, detail: &str) -> String {
    leftover_in(crate::presentation::language(), temporary, detail)
}
pub(crate) fn leftover_in(
    lang: hbs_schema::language::Language,
    temporary: &Path,
    detail: &str,
) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: {}: temporary file remains: {}",
        "hbs: {}: 임시 파일을 지우지 못해 남았다: {}",
        temporary.display(),
        crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
    )
}

#[cfg(test)]
mod tests {
    //! One case of every row of `hbs_cli.md` 8.2 to 8.5, against the text of the table
    //! written again by hand. The slip each catches: a word, a space, a separator or the order
    //! of the parts of that row.

    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use hbs_engine::EngineError;
    use hbs_files::InputError;
    use hbs_record::FoldError;
    use hbs_run_store::StoreError;
    use hbs_schema::{Digest, Name};
    use hbs_text::Position;
    use hbs_wire::WireError;

    use super::*;
    use hbs_link::text::{dropped, line_unread, log, message_received, stderr_dropped};

    fn digest(digit: char) -> Digest {
        Digest::new(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap()
    }

    fn at(line: usize, column: usize) -> Position {
        Position { line, column }
    }

    const RECORD: &str = r"C:\기록 폴더\20261120T010203Z-00000001\run.jsonl";

    // The request without a test file (`TestCount`) has the words of 20.9 from S2-N16b on
    // (`hbs_cli.md` 20.3, 20.14: `run` takes several test files, so `TestCount` is only the
    // count 0); `load_text`'s tests hold them.
    #[test]
    fn the_load_errors_have_the_words_of_8_2() {
        crate::presentation::korean_transcript();
        let path = Path::new(r"C:\프로젝트 폴더\tests\pass.hbt");
        assert_eq!(
            not_unicode(path),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: 경로가 유니코드가 아니다"
        );
        assert_eq!(
            out_path_in(
                hbs_schema::language::Language::Korean,
                Path::new(""),
                "cannot make an empty path absolute"
            ),
            "hbs: --out : 절대 경로로 만들지 못했다: 운영체제 원문: cannot make an empty path absolute"
        );
        assert_eq!(
            input(&InputError::Read {
                path: path.to_path_buf(),
                detail: "not found".to_owned()
            }),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: 파일을 읽지 못했다: 운영체제 원문: not found"
        );
        // Package FU-LIM: the limit is a value said in the language asked for, the console's
        // or the other one; no system's words. Slips: the limit in one language whatever was
        // asked (its `Display`), the path left out, the two limits' words swapped.
        let limit = |exceeded| InputError::Limit {
            path: path.to_path_buf(),
            exceeded,
        };
        let bytes = limit(hbs_files::InputLimitExceeded::Bytes {
            size: 2_097_153,
            limit: 2_097_152,
        });
        let line = limit(hbs_files::InputLimitExceeded::Line {
            line: 2,
            size: 65_537,
            limit: 65_536,
        });
        assert_eq!(
            input(&bytes),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트"
        );
        assert_eq!(
            input_in(hbs_schema::language::Language::English, &bytes),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes"
        );
        assert_eq!(
            input(&line),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트"
        );
        assert_eq!(
            input_in(hbs_schema::language::Language::English, &line),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt: could not read file: Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes"
        );
        assert_eq!(
            input(&InputError::PathForm {
                text: r"duts\board.toml".to_owned()
            }),
            r"hbs: duts\board.toml: DUT 프로필의 파일 이름은 <이름>.dut.toml이어야 한다"
        );
        assert_eq!(
            model_path_in(
                hbs_schema::language::Language::Korean,
                Path::new(r"duts\board_a.dut.toml"),
                &at(3, 7),
                r"sub\a.sim.toml"
            ),
            r"hbs: duts\board_a.dut.toml:3:7: 쓸 수 없는 모델 경로 sub\a.sim.toml: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다"
        );
        assert_eq!(
            input(&InputError::DigestMismatch {
                path: path.to_path_buf(),
                expected: digest('a'),
                actual: digest('b'),
            }),
            format!(
                r"hbs: C:\프로젝트 폴더\tests\pass.hbt: 다이제스트가 다르다: 기대 sha256:{}, 읽은 바이트 sha256:{}",
                "a".repeat(64),
                "b".repeat(64)
            )
        );
        assert_eq!(
            not_utf8(path, &at(2, 1), r"\xC3"),
            r"hbs: C:\프로젝트 폴더\tests\pass.hbt:2:1: UTF-8이 아니다: \xC3"
        );
        assert_eq!(
            toml_syntax_in(
                hbs_schema::language::Language::Korean,
                Path::new("a.dut.toml"),
                Some((&at(3, 1), "a = 3")),
                "duplicate key"
            ),
            "hbs: a.dut.toml:3:1: TOML이 아니다: 해석기 원문: duplicate key\n  3 | a = 3"
        );
        assert_eq!(
            toml_syntax_in(
                hbs_schema::language::Language::Korean,
                Path::new("a.dut.toml"),
                None,
                "unexpected end"
            ),
            "hbs: a.dut.toml: TOML이 아니다: 해석기 원문: unexpected end"
        );
        assert_eq!(
            decode_in(
                hbs_schema::language::Language::Korean,
                Path::new(r"duts\board_a.dut.toml"),
                2
            ),
            r"hbs: duts\board_a.dut.toml: 내용을 쓸 수 없다(문제 진단 2개, 위에 적었다)"
        );
    }

    #[test]
    fn the_bytes_that_are_not_utf8_are_shown_from_the_first_at_most_four() {
        crate::presentation::korean_transcript();
        let bytes = b"ab\xC3\x28cdef";
        // The length the decoder gave.
        assert_eq!(bytes_shown(bytes, 2, Some(1)), r"\xC3");
        // No length (the bytes end inside a sequence, or TOML's error): to the end, at most 4.
        assert_eq!(bytes_shown(bytes, 2, None), r"\xC3\x28\x63\x64");
        assert_eq!(bytes_shown(b"ab\xE2\x82", 2, None), r"\xE2\x82");
        // Upper-case hex digits.
        assert_eq!(bytes_shown(b"\xfe", 0, Some(1)), r"\xFE");
    }

    #[test]
    fn a_long_line_of_a_toml_excerpt_is_cut_after_160_scalars() {
        crate::presentation::korean_transcript();
        let long = "가".repeat(161);
        let shown = toml_syntax_in(
            hbs_schema::language::Language::Korean,
            Path::new("a.toml"),
            Some((&at(1, 1), &long)),
            "x",
        );
        let excerpt = shown.lines().nth(1).unwrap();
        assert_eq!(excerpt, format!("  1 | {}…", "가".repeat(160)));
        let exact = "가".repeat(160);
        let shown = toml_syntax_in(
            hbs_schema::language::Language::Korean,
            Path::new("a.toml"),
            Some((&at(1, 1), &exact)),
            "x",
        );
        assert_eq!(shown.lines().nth(1).unwrap(), format!("  1 | {exact}"));
    }

    #[test]
    fn the_store_errors_have_the_words_of_8_3() {
        crate::presentation::korean_transcript();
        let record = Path::new(RECORD);
        let folder = PathBuf::from(r"C:\기록 폴더\20261120T010203Z-00000001");
        let cases = [
            (
                StoreError::Fold {
                    error: FoldError::NoHeader,
                },
                format!("hbs: {RECORD}: 기록이 아니다: 머리가 없다"),
            ),
            (
                StoreError::TooManyLines {
                    path: record.to_path_buf(),
                    limit: 10,
                },
                format!("hbs: {RECORD}: 쓸 수 없음(기록 줄 상한 10 초과)"),
            ),
            (
                StoreError::Create {
                    path: folder.clone(),
                    detail: "access denied".to_owned(),
                },
                r"hbs: C:\기록 폴더\20261120T010203Z-00000001: 만들지 못했다: 엔진 원문: access denied"
                    .to_owned(),
            ),
            (
                StoreError::Exists {
                    path: folder.clone(),
                },
                r"hbs: C:\기록 폴더\20261120T010203Z-00000001: 이미 있다. 덮지 않는다".to_owned(),
            ),
            (
                StoreError::Write {
                    path: record.to_path_buf(),
                    detail: "disk full".to_owned(),
                },
                format!("hbs: {RECORD}: 쓰지 못했다: 엔진 원문: disk full"),
            ),
            (
                StoreError::Read {
                    path: record.to_path_buf(),
                    detail: "denied".to_owned(),
                },
                format!("hbs: {RECORD}: 읽지 못했다: 엔진 원문: denied"),
            ),
            (
                StoreError::SourceMismatch,
                "hbs: 내부 결함: 기록 머리의 대상이 저장소의 원천과 다르다".to_owned(),
            ),
            (
                StoreError::InvalidName {
                    name: "x-y".to_owned(),
                },
                "hbs: 내부 결함: 실행 폴더 이름을 쓸 수 없다: x-y".to_owned(),
            ),
            (
                StoreError::DigestMismatch {
                    expected: digest('a'),
                    actual: digest('b'),
                },
                format!(
                    "hbs: 내부 결함: 저장할 입력의 다이제스트가 다르다: 기대 sha256:{}, 실제 sha256:{}",
                    "a".repeat(64),
                    "b".repeat(64)
                ),
            ),
            (
                StoreError::UnknownFields {
                    number: 3,
                    fields: vec!["extra".to_owned(), "values.x.y".to_owned()],
                },
                format!("hbs: {RECORD}:3: 이 버전이 모르는 멤버: extra, values.x.y"),
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(store(&error, record), expected, "{error:?}");
        }
        assert_eq!(
            torn_in(hbs_schema::language::Language::Korean, record),
            format!("hbs: {RECORD}: 마지막 줄이 찢겼다. 기록이 미완이다")
        );
        assert_eq!(
            incomplete(&folder),
            r"hbs: 기록이 미완이다: C:\기록 폴더\20261120T010203Z-00000001"
        );
    }

    #[test]
    fn a_line_that_is_no_record_line_names_its_cause() {
        crate::presentation::korean_transcript();
        let record = Path::new(RECORD);
        let cases = [
            (WireError::NotObject, "JSON 객체가 아니다"),
            (
                WireError::DuplicateKey {
                    key: "n".to_owned(),
                },
                "같은 키가 둘이다: n",
            ),
            (WireError::Missing { field: "clock" }, "멤버가 없다: clock"),
            (
                WireError::WrongType { field: "unit" },
                "멤버의 꼴이 다르다: unit",
            ),
            (
                WireError::Unencodable {
                    detail: "an Int value".to_owned(),
                },
                "쓸 수 없는 값: an Int value",
            ),
        ];
        for (error, cause) in cases {
            assert_eq!(
                store(&StoreError::Line { number: 7, error }, record),
                format!("hbs: {RECORD}:7: 기록 줄이 아니다: {cause}")
            );
        }
    }

    #[test]
    fn the_engine_and_fold_errors_have_the_words_of_8_4() {
        crate::presentation::korean_transcript();
        let record = Path::new(RECORD);
        assert_eq!(
            engine(&EngineError::ContextMismatch {
                role: Name::new("main").unwrap()
            }),
            "hbs: 내부 결함: 계획의 main 역할이 선언과 맞지 않는다"
        );
        assert_eq!(
            engine(&EngineError::Unsupported {
                role: Name::new("main").unwrap(),
                member: Name::new("off").unwrap(),
                cause: UnsupportedCause::SafeVerbRule,
            }),
            "hbs: 쓸 수 없음(main.off: 안전 동작은 안전 쪽으로 de_energize이고 매개변수가 없어야 한다)"
        );
        assert_eq!(
            engine(&EngineError::Unsupported {
                role: Name::new("uart").unwrap(),
                member: Name::new("capture").unwrap(),
                cause: UnsupportedCause::StartArguments,
            }),
            "hbs: 쓸 수 없음(uart.capture: 이 판의 엔진은 start의 인자를 보내지 않는다)"
        );
        assert_eq!(
            engine(&EngineError::Unsupported {
                role: Name::new("uart").unwrap(),
                member: Name::new("number").unwrap(),
                cause: UnsupportedCause::DerivedReading,
            }),
            "hbs: 쓸 수 없음(uart.number: 이 판의 추출기는 이 파생 읽기의 선언을 읽지 못한다)"
        );
        assert_eq!(
            engine(&EngineError::UnexpectedInput {
                detail: "a reply to c3".to_owned()
            }),
            "hbs: 내부 결함: 엔진이 호스트의 입력을 받지 않았다: 엔진 원문: a reply to c3"
        );
        assert_eq!(
            engine(&EngineError::AlreadyFinished),
            "hbs: 내부 결함: 끝난 엔진에 입력을 넣었다"
        );
        let cases = [
            (FoldError::NoHeader, "기록이 아니다: 머리가 없다"),
            (
                FoldError::UnknownRecordVersion { record: 9 },
                "기록이 아니다: 모르는 기록 판 9",
            ),
            (
                FoldError::OutOfOrder { n: 4 },
                "기록이 아니다: 줄 번호가 어긋난다(n 4)",
            ),
            (
                FoldError::AfterTail { n: 5 },
                "기록이 아니다: 꼬리 뒤에 줄이 있다(n 5)",
            ),
            (
                FoldError::MixedSource { n: 6 },
                "기록이 아니다: 원천이 머리와 다른 줄(n 6)",
            ),
            (
                FoldError::Misplaced { n: 7 },
                "기록이 아니다: 자리가 없는 줄(n 7)",
            ),
        ];
        for (error, words) in cases {
            assert_eq!(fold(&error, record), format!("hbs: {RECORD}: {words}"));
        }
    }

    #[test]
    fn the_fold_errors_of_contract_29c_name_their_line() {
        crate::presentation::korean_transcript();
        let record = Path::new(RECORD);
        assert_eq!(
            fold(&FoldError::TooManyLines { n: 10, limit: 10 }, record),
            format!("hbs: {RECORD}: 쓸 수 없음(기록 줄 상한 10 초과, n 10)")
        );
        assert_eq!(
            fold(&FoldError::TooDeep { n: 8 }, record),
            format!("hbs: {RECORD}: 기록이 아니다: 범위가 64겹보다 깊은 줄(n 8)")
        );
    }

    #[test]
    fn the_lines_of_the_host_that_takes_streams_have_their_words() {
        crate::presentation::korean_transcript();
        // 21.5: a `log`, its CR and LF as their pictures; the count of the lines not written.
        assert_eq!(
            log("warn", "u1: 1 message dropped"),
            "hbs: 시뮬레이터 log warn: u1: 1 message dropped"
        );
        assert_eq!(
            log("trace", "a\r\nb\rc\nd"),
            "hbs: 시뮬레이터 log trace: a\u{240D}\u{240A}b\u{240D}c\u{240A}d"
        );
        assert_eq!(
            unsaid(3),
            "hbs: 시뮬레이터의 메시지 3개를 더 받았다. 쓰지 않았다"
        );
        // 21.9 item 5: the messages no engine took that failed a check, by the check in its
        // order, a check none failed left out, and no line when none failed (the slips: a count
        // under another check, a zero said, a line of nothing).
        assert_eq!(
            unserved(1, 2, 3).as_deref(),
            Some(
                "hbs: 엔진이 돌지 않는 동안 받은 device.event를 버렸다: 읽히지 않는 메시지 1개, 모르는 구독의 메시지 2개, credit 없이 보낸 메시지 3개"
            )
        );
        assert_eq!(
            unserved(0, 4, 0).as_deref(),
            Some("hbs: 엔진이 돌지 않는 동안 받은 device.event를 버렸다: 모르는 구독의 메시지 4개")
        );
        assert_eq!(unserved(0, 0, 0), None);
        // 21.9 item 6: the answers refused while the connection was alive.
        assert_eq!(
            unanswered(2),
            "hbs: 어댑터의 요청 2개에 unsupported 답을 보내지 못했다: 쓰기 전에 거절되었다"
        );
        // 8.5: the abort path's outstanding request.
        assert_eq!(
            abort_unanswered(Duration::from_millis(1500)),
            "hbs: 실행을 멈추는 중에 걸린 요청에 1500 ms 안에 답이 없다. 안전화 요청을 보내지 않았다"
        );
        // 8.3: the store errors of an attachment.
        let folder = Path::new(r"C:\기록 폴더\20261120T010203Z-00000001");
        let file = attachment_file(folder, "trace");
        assert_eq!(file, folder.join("attachments").join("trace.jsonl"));
        assert_eq!(
            attachment_store(
                &StoreError::InvalidName {
                    name: "con".to_owned()
                },
                &file,
                "con"
            ),
            "hbs: 잡기 con의 첨부 파일 이름을 쓸 수 없다: Windows가 장치에 쓰는 이름이다"
        );
        assert_eq!(
            attachment_store(
                &StoreError::Line {
                    number: 3,
                    error: WireError::NotObject
                },
                &file,
                "trace"
            ),
            format!(
                "hbs: {}:3: 기록 줄이 아니다: JSON 객체가 아니다",
                file.display()
            )
        );
        let write = StoreError::Write {
            path: file.clone(),
            detail: "locked".to_owned(),
        };
        assert_eq!(
            attachment_store(&write, &file, "trace"),
            format!("hbs: {}: 쓰지 못했다: 엔진 원문: locked", file.display())
        );
    }

    #[test]
    fn the_host_messages_have_the_words_of_8_5() {
        crate::presentation::korean_transcript();
        let reply = Duration::from_millis(10_000);
        assert_eq!(
            launch_failed(
                Path::new(r"C:\설치 폴더\hbs-sim.exe"),
                "10000 ms 안에 답이 없다"
            ),
            r"hbs: 시뮬레이터를 띄우지 못했다: C:\설치 폴더\hbs-sim.exe: 10000 ms 안에 답이 없다"
        );
        assert_eq!(
            handshake_failed("다른 프로토콜 2"),
            "hbs: 시뮬레이터와 첫 요청이 맞지 않았다: 다른 프로토콜 2"
        );
        assert_eq!(
            open_failed("main", "오류 답 rejected"),
            "hbs: 역할 main의 장비를 열지 못했다: 오류 답 rejected"
        );
        assert_eq!(
            port_lost("출력이 닫혔다"),
            "hbs: 시뮬레이터와의 연결을 잃었다: 출력이 닫혔다"
        );
        assert_eq!(
            sim_not_exited(Duration::from_secs(5)),
            "hbs: 시뮬레이터가 5000 ms 안에 끝나지 않았다. 끝내지 않는다"
        );
        assert_eq!(
            sim_unsettled(Duration::from_secs(5), None),
            "hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 5000 ms 안에 확인하지 못했다"
        );
        assert_eq!(
            sim_unsettled(Duration::from_secs(5), Some("join IO: Worker: gone")),
            "hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 확인하지 못했다: join IO: Worker: gone"
        );
        assert_eq!(
            sim_reap_failed("wait: Worker: gone"),
            "hbs: 시뮬레이터가 끝났는지 알 수 없다: wait: Worker: gone"
        );
        assert_eq!(
            refused(1),
            "hbs: 정적 검사가 계획을 거부했다(진단 1개). 테스트를 돌리지 않았다"
        );
        assert_eq!(no_tests(), "hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다");
        assert_eq!(
            nothing_selected(),
            "hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다"
        );
        assert_eq!(
            closing_error("rejected", Some("no such device")),
            "hbs: 끝내는 요청에 오류 답: rejected no such device"
        );
        assert_eq!(
            closing_error("unsupported", None),
            "hbs: 끝내는 요청에 오류 답: unsupported"
        );
        assert_eq!(
            closing_not_understood("{\"x\":1}"),
            "hbs: 끝내는 요청에 알아듣지 못한 답: {\"x\":1}"
        );
        assert_eq!(
            closing_no_answer(reply),
            "hbs: 끝내는 요청에 10000 ms 안에 답이 없다"
        );
        assert_eq!(
            closing_lost("출력이 닫혔다"),
            "hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: 출력이 닫혔다"
        );
        assert_eq!(
            line_unread("decode JSON-RPC: InvalidJson: expected value"),
            "hbs: 시뮬레이터의 줄을 읽지 못했다: decode JSON-RPC: InvalidJson: expected value"
        );
        assert_eq!(
            dropped(3, 4),
            "hbs: 시뮬레이터의 메시지 3개와 형식 위반 4개를 버렸다"
        );
        assert_eq!(
            stderr_dropped(4096),
            "hbs: 시뮬레이터의 stderr 4096바이트를 버렸다"
        );
        assert_eq!(
            output("The pipe is being closed. (os error 232)"),
            "hbs: 결과를 쓰지 못했다: 운영체제 원문: The pipe is being closed. (os error 232)"
        );
    }

    #[test]
    fn the_safing_of_a_failed_run_has_its_words() {
        crate::presentation::korean_transcript();
        assert_eq!(
            safe_error(
                "main",
                "rejected",
                Some("device d1 has no stored safe plan")
            ),
            "hbs: 역할 main의 안전화 요청에 오류 답: rejected device d1 has no stored safe plan"
        );
        assert_eq!(
            safe_error("aux", "io", None),
            "hbs: 역할 aux의 안전화 요청에 오류 답: io"
        );
        assert_eq!(
            safe_not_understood("main", "{}"),
            "hbs: 역할 main의 안전화 요청에 알아듣지 못한 답: {}"
        );
        assert_eq!(
            safe_not_commanded("main", "{\"x\":[]}"),
            "hbs: 역할 main의 안전화 요청에 지령했다고 하지 않은 답: {\"x\":[]}"
        );
        assert_eq!(
            safe_unconfirmed("main", "1"),
            "hbs: 끝 상태 main 채널 1: 알 수 없음"
        );
    }

    #[test]
    fn a_received_message_is_shown_by_its_first_512_bytes() {
        crate::presentation::korean_transcript();
        let short = "{\"a\":1}";
        assert_eq!(
            message_received(short),
            "hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {\"a\":1}"
        );
        // 511 ASCII bytes and a three-byte scalar: the cut at 512 falls inside it, and the part
        // that is read as UTF-8 shows the replacement character.
        let long = format!("{}가나", "x".repeat(511));
        assert_eq!(
            message_received(&long),
            format!(
                "hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {}\u{FFFD}",
                "x".repeat(511)
            )
        );
    }

    #[test]
    fn the_messages_of_fmt_have_the_words_of_19_8() {
        crate::presentation::korean_transcript();
        let path = Path::new(r"C:\프로젝트 폴더\tests\a b.hbt");
        assert_eq!(
            fmt_refused(path, 2),
            r"hbs: C:\프로젝트 폴더\tests\a b.hbt: 정리하지 않았다(문제 진단 2개, 위에 적었다)"
        );
        assert_eq!(
            changed_on_disk(path),
            r"hbs: C:\프로젝트 폴더\tests\a b.hbt: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다"
        );
        assert_eq!(
            save_failed(path, SaveStep::Compare, "in use"),
            r"hbs: C:\프로젝트 폴더\tests\a b.hbt: 저장하지 못했다(비교): 운영체제 원문: in use"
        );
        assert_eq!(
            save_failed(path, SaveStep::WriteTemporary, "access denied"),
            r"hbs: C:\프로젝트 폴더\tests\a b.hbt: 저장하지 못했다(임시 파일 쓰기): 운영체제 원문: access denied"
        );
        assert_eq!(
            save_failed(path, SaveStep::Replace, "in use"),
            r"hbs: C:\프로젝트 폴더\tests\a b.hbt: 저장하지 못했다(바꾸기): 운영체제 원문: in use"
        );
        assert_eq!(
            leftover(
                Path::new(r"C:\프로젝트 폴더\tests\.hbs-save-7-2.tmp"),
                "in use"
            ),
            r"hbs: C:\프로젝트 폴더\tests\.hbs-save-7-2.tmp: 임시 파일을 지우지 못해 남았다: 운영체제 원문: in use"
        );
    }

    #[test]
    fn bench_diagnostics_show_declared_and_reported_identity_values_and_the_actual_reason() {
        crate::presentation::korean_transcript();
        use hbs_bench::IdentityGap;
        let key = Name::new("model").unwrap();
        let gaps = [
            IdentityGap::Missing {
                key: key.clone(),
                expected: "example".into(),
            },
            IdentityGap::Repeated {
                key: key.clone(),
                expected: "example".into(),
                reported: vec!["first".into(), "second".into()],
            },
            IdentityGap::Differs {
                key,
                expected: "example".into(),
                reported: "EXAMPLE".into(),
            },
        ];
        assert_eq!(
            identity_gaps(&gaps),
            "model: 기대 example, 보고 없음 · model: 기대 example, 중복 보고 first, second · model: 기대 example, 보고 EXAMPLE"
        );
        let refusal = hbs_engine::ExchangeOutcome::NotSent {
            detail: hbs_schema::Detail {
                kind: "example".into(),
                text: Some("missing target".into()),
            },
        };
        assert_eq!(
            exchange_error_in(hbs_schema::language::Language::Korean, &refusal),
            "보내지 않음 · example · 엔진 원문: missing target"
        );
    }
}

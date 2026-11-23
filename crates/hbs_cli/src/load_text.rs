//! The words of the loader of contract 50 (`hbs_cli.md` 20.9): the load errors it adds to
//! those of 8.2 (with those of `hbs run`'s steps A11 and A12), the line of an excerpt that an
//! error of `hbs_files` carries, the facts of an image, the line of each registry problem, and
//! the line of each refusal of preflight (S2-C decisions 40 item 3).
//!
//! The text of every function here is a byte contract; the tests below hold one case of each
//! row, against the table written again by hand. The texts that come from a system or a parser
//! (`detail`) are put in as they are. A row that shares its words with a row of 8.2 calls the
//! function of `text` for it.

use std::path::{Path, PathBuf};

use hbs_catalog::{PackPlace, PartProblem, PlaceProblem, RegistryProblem, ReleaseCause};
use hbs_files::{ChainError, Excerpt, FindProjectError, ImageError, ImageFormat, TomlError};
use hbs_plan::PreflightKind;
use hbs_schema::{Diagnostic, Name, TypeName, UnitProblem};
use hbs_text::Position;
use hbs_wire::WireError;

use crate::limits::TYPE_INPUTS_MAX;
use crate::text;

// 20.9: load errors.

/// The request holds no test file (`TestCount { count: 0 }`, A0). A request of the command line
/// always holds one (`parse_args` says `Missing` first).
pub(crate) fn no_test_files() -> &'static str {
    "hbs: 테스트 파일이 없다"
}

/// The roles of the run's profile use `count` types, more than the simulator is given
/// (`TooManyTypes`, A11).
pub(crate) fn too_many_types(count: usize) -> String {
    format!(
        "hbs: 프로필의 역할이 쓰는 타입이 {count}개다. 시뮬레이터에 주는 것은 {TYPE_INPUTS_MAX}개까지다"
    )
}

/// A role of the run's profile whose type no usable pack gives (`RoleTypeMissing`, A11): no
/// `uses` line names it, and the simulator, which takes the type of every role of the profile,
/// is not launched (S2-C decisions 51 C3).
pub(crate) fn role_type_missing(role: &Name, type_name: &TypeName) -> String {
    format!(
        "hbs: 프로필의 역할 {}의 타입 {}: 쓸 수 있는 팩 가운데 주는 것이 없다. 시뮬레이터를 띄우지 않았다",
        role.as_str(),
        type_name.as_str()
    )
}

/// The same for a type name two or more majors of the registry have (`RoleTypeAmbiguous`).
pub(crate) fn role_type_ambiguous(role: &Name, type_name: &TypeName) -> String {
    format!(
        "hbs: 프로필의 역할 {}의 타입 {}: major가 레지스트리에 둘 이상이다. 시뮬레이터를 띄우지 않았다",
        role.as_str(),
        type_name.as_str()
    )
}

/// The simulator's units input could not be written (`Units`, A11): the cause has the words
/// the `Store(Line)` row of 8.3 gives each `WireError`.
pub(crate) fn units(error: &WireError) -> String {
    format!(
        "hbs: 시뮬레이터의 단위 입력을 짓지 못했다: {}",
        text::line_fault(error)
    )
}

/// A test file's path cannot be made absolute for the project search (`AbsolutePath`).
pub(crate) fn absolute_path(path: &Path, detail: &str) -> String {
    format!(
        "hbs: {}: 절대 경로로 만들지 못했다: {detail}",
        path.display()
    )
}

/// `find_project` refused the absolute path of the test file at `path`, or could not look
/// (`Project`). The path of `Read` is the one `find_project` looked at.
pub(crate) fn project(path: &Path, error: &FindProjectError) -> String {
    match error {
        FindProjectError::NotAbsolute => format!(
            "hbs: {}: 프로젝트를 찾지 않았다: 절대 경로가 아님",
            path.display()
        ),
        FindProjectError::ParentSegment => format!(
            "hbs: {}: 프로젝트를 찾지 않았다: ..가 든 경로",
            path.display()
        ),
        FindProjectError::Read { path, detail } => format!(
            "hbs: {}: 프로젝트 파일인지 보지 못했다: {detail}",
            path.display()
        ),
    }
}

/// The test file at `other` is in another project than the first test file `first`, or one of
/// the two is in none (`ProjectsDiffer`).
pub(crate) fn projects_differ(first: &Path, other: &Path) -> String {
    format!(
        "hbs: {}: 테스트 파일의 프로젝트가 첫 테스트 파일 {}의 것과 다르다",
        other.display(),
        first.display()
    )
}

/// The profile chain of `dut` could not be read (`Chain`). An error about the content of a file
/// of the chain names that file (an ancestor, maybe) and is shown with the excerpt it carries:
/// the caller does not hold the bytes of the ancestors (`hbs_files.md` 16.1).
pub(crate) fn chain(error: &ChainError, dut: &Path) -> String {
    match error {
        ChainError::Input(error) => text::input(error),
        ChainError::Toml {
            path,
            error: TomlError::Syntax {
                detail, excerpt, ..
            },
        } => placed(
            path,
            excerpt.as_deref(),
            &format!("TOML이 아니다: {detail}"),
        ),
        // `read_profile_chain` gives a file that is not UTF-8 as `NotText`, so the error of
        // `Toml` is always `Syntax` (`hbs_files.md` 17). Were it not, these are the words of a
        // file that is not UTF-8 without an excerpt.
        ChainError::Toml {
            path,
            error: TomlError::InvalidUtf8 { valid_up_to },
        }
        | ChainError::NotText {
            path,
            valid_up_to,
            excerpt: None,
        } => format!(
            "hbs: {}: UTF-8이 아니다(바이트 {valid_up_to}부터)",
            path.display()
        ),
        ChainError::NotText {
            path,
            excerpt: Some(excerpt),
            ..
        } => placed(path, Some(excerpt), "UTF-8이 아니다"),
        ChainError::Cycle {
            names,
            path,
            excerpt,
            ..
        } => placed(
            path,
            excerpt.as_deref(),
            &format!("프로필 사슬이 돈다: {}", names.join(" → ")),
        ),
        ChainError::TooDeep {
            limit,
            path,
            excerpt,
            ..
        } => placed(
            path,
            excerpt.as_deref(),
            &format!("프로필 사슬이 파일 {limit}개보다 길다"),
        ),
        ChainError::ExtendsForm { path, excerpt, .. } => placed(
            path,
            excerpt.as_deref(),
            "extends의 값이 프로필 이름이 아니다",
        ),
        ChainError::LengthMismatch { expected, read } => format!(
            "hbs: {}: 다이제스트 {expected}개를 받았는데 사슬의 파일은 {read}개다",
            dut.display()
        ),
    }
}

/// The procedure file path `text` of the profile layer at `layer` is not a relative path the
/// rule takes; `at` is the place of the value of `procedures` in that file.
pub(crate) fn procedure_path(layer: &Path, at: &Position, text: &str) -> String {
    format!(
        "hbs: {}:{}:{}: 절차 파일 경로 {text}를 쓸 수 없다: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
        layer.display(),
        at.line,
        at.column
    )
}

/// `hbs: <path>:<줄>:<칸>: <words>` and the excerpt line when there is an excerpt, else
/// `hbs: <path>: <words>` (20.9: the row without its place).
fn placed(path: &Path, excerpt: Option<&Excerpt>, words: &str) -> String {
    match excerpt {
        Some(excerpt) => format!(
            "hbs: {}:{}:{}: {words}\n{}",
            path.display(),
            excerpt.line,
            excerpt.column,
            excerpt_line(excerpt)
        ),
        None => format!("hbs: {}: {words}", path.display()),
    }
}

/// The excerpt line `  <줄> | <글>` (the form of the TOML excerpt of 8.2): the text of the
/// excerpt, with `…` where it was cut at the head or at the tail.
pub(crate) fn excerpt_line(excerpt: &Excerpt) -> String {
    let head = if excerpt.cut_head { "…" } else { "" };
    let tail = if excerpt.cut_tail { "…" } else { "" };
    format!("  {} | {head}{}{tail}", excerpt.line, excerpt.text)
}

// 20.9: the facts of an image (`ImageState::Unreadable`'s `detail`). Not the words of a
// message: preflight puts them in the subject of its refusal (`hbs_plan.md` 6.2).

/// The image could not be read for another reason than not being there.
pub(crate) fn image_unread(detail: &str) -> String {
    format!("읽지 못했다: {detail}")
}

/// The image path `text` of the profile is not a relative path the rule takes.
pub(crate) fn image_path(text: &str) -> String {
    format!("경로 {text}를 쓸 수 없다")
}

/// `image_segments` refused the bytes of the image.
pub(crate) fn image(error: &ImageError) -> String {
    match error {
        ImageError::Empty => "빈 파일".to_owned(),
        ImageError::Malformed {
            format, at, detail, ..
        } => {
            let format = format_word(*format);
            format!("{format} 형식이 아니다(바이트 {at}): {detail}")
        }
        ImageError::BaseMissing => "이진 파일에 base가 없다".to_owned(),
        ImageError::TooLarge { limit } => format!("{limit}바이트보다 크다"),
        ImageError::FormatUnknown => {
            "형식을 알 수 없다: ELF도 Intel HEX도 아니고 프로필이 이진을 선언하지 않았다".to_owned()
        }
        ImageError::FormatMismatch { declared, found } => {
            let found = match found {
                Some(found) => format_word(*found),
                None => "ELF도 Intel HEX도 아님",
            };
            format!(
                "선언한 형식과 내용이 다르다(선언: {}, 내용: {found})",
                format_word(*declared)
            )
        }
    }
}

/// The word of an image format in the image's facts.
fn format_word(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Elf => "ELF",
        ImageFormat::IntelHex => "Intel HEX",
        ImageFormat::Binary => "이진",
    }
}

// 20.9: the refusals of preflight (`hbs run`, 20.7 step 8; S2-C decisions 40 item 3 as
// decisions 51 C5 fixed it).

/// The stage label of a refusal's line (`spec/ux.md` 3): preflight is its own stage, after the
/// static checks whose lines carry a severity.
const PREFLIGHT: &str = "사전 점검";

/// One refusal of preflight as one line of the error stream: the rule of 8 (`hbs: ` first), the
/// stage label in brackets as one token, then the kind's spelling (`PreflightKind::as_str`; a
/// kind a later contract adds keeps its spelling) and the subject, `hbs: [사전 점검] <종류의
/// 철자>: <subject>`. The severity slot of a diagnostic line (7.3) is not used. `detail` is what
/// the fact of an unreadable image of the profile says (`ImageState::Unreadable`), at the end in
/// one bracket; the caller gives it only to a refusal `image-unreadable` of that image.
pub(crate) fn refusal(kind: PreflightKind, subject: &str, detail: Option<&str>) -> String {
    refusal_spelling(kind.as_str(), subject, detail)
}

pub(crate) fn refusal_spelling(spelling: &str, subject: &str, detail: Option<&str>) -> String {
    let mut line = format!("hbs: [{PREFLIGHT}] {spelling}: {subject}");
    if let Some(detail) = detail {
        line.push_str(&format!(" ({detail})"));
    }
    line
}

// 20.9: the registry problems. They do not stop a load and are no diagnostics of the checked
// files: `hbs check` does not count them.

/// What one registry problem shows: a line, or the diagnostics of one pack file, each a line
/// of 7.3 at the file's path (the positions counted in `text`, the bytes of that file the
/// problem carries).
pub(crate) enum ProblemLines<'a> {
    Line(String),
    Diagnostics {
        path: PathBuf,
        text: &'a str,
        diagnostics: &'a [Diagnostic],
    },
}

/// The lines of `problem`. `folder_of` gives the path of a pack folder: the place's folder and
/// the folder's name (`<팩 폴더 경로>`).
pub(crate) fn registry_problem<'a>(
    problem: &'a RegistryProblem,
    folder_of: &dyn Fn(PackPlace, &str) -> PathBuf,
) -> ProblemLines<'a> {
    let line = match problem {
        RegistryProblem::Vendor(error) => format!("hbs: 벤더 선언 색인: 쓸 수 없음({error:?})"),
        // A library caller that gives no user place (`Install::beside`); `hbs.exe` always gives
        // it or stops (`hbs_cli.md` 8.5). Contract change S3-CS: stage 2's reason "이 단계에서"
        // is no longer true.
        RegistryProblem::PlaceNotRead { place } => {
            format!("hbs: 팩 자리 {}: 쓸 수 없음(읽지 않음)", place.as_str())
        }
        RegistryProblem::Place(problem) => place_problem(problem),
        RegistryProblem::Pack {
            place,
            folder,
            problem,
        } => return pack_problem(&folder_of(*place, folder), problem),
        RegistryProblem::PackHasCode { id, place } => format!(
            "hbs: 팩 {}({}): 코드를 선언한 팩이다. 이 단계에는 쓰지 않는다",
            id.as_str(),
            place.as_str()
        ),
        RegistryProblem::PackConflict { id, places } => {
            let places: Vec<&str> = places.iter().map(PackPlace::as_str).collect();
            format!(
                "hbs: 팩 {}: 자리 {}의 바이트가 같지 않다. 어느 쪽도 쓰지 않는다",
                id.as_str(),
                places.join(", ")
            )
        }
        RegistryProblem::PackPinUnsatisfied { id, wanted } => {
            format!("hbs: 팩 {}: 고정 {wanted}에 맞는 팩이 없다", id.as_str())
        }
        RegistryProblem::PackPinAmbiguous { id, versions } => format!(
            "hbs: 팩 {}: 고정에 맞는 사용자 자리의 판이 둘 이상이다({}). 어느 쪽도 쓰지 않는다",
            id.as_str(),
            versions.join(", ")
        ),
        RegistryProblem::TypePinUnsatisfied { name, major } => format!(
            "hbs: 타입 {}: 고정한 major {major}를 낸 팩이 없다",
            name.as_str()
        ),
        RegistryProblem::Unit(problem) => unit_problem(problem),
        RegistryProblem::TwinNoneOutsideProduct { id, pack, file } => format!(
            "hbs: 팩 {}: {file}: 타입 {id}에 쌍둥이가 없다. 그것은 제품 팩만 할 수 있다",
            pack.as_str()
        ),
        RegistryProblem::ReleaseUnfit {
            id,
            pack,
            file,
            fault,
        } => {
            let verb = fault.verb.as_str();
            let why = match &fault.cause {
                ReleaseCause::Undeclared => format!(
                    "동작 {verb}는 상태 쌍에 들지 않는 energize 동작인데 놓는 동작(released_by)을 선언하지 않았다"
                ),
                ReleaseCause::NotTaken { release } => format!(
                    "동작 {verb}는 상태 쌍에 들지 않는 energize 동작이 아니어서 놓는 동작 {}를 선언하지 않는다",
                    release.as_str()
                ),
                ReleaseCause::Unfit { release } => format!(
                    "동작 {verb}의 놓는 동작 {}는 같은 그룹의 매개변수 없는 de_energize 동작이 아니다",
                    release.as_str()
                ),
            };
            format!("hbs: 팩 {}: {file}: 타입 {id}: {why}", pack.as_str())
        }
        RegistryProblem::DuplicateType { id, packs } => format!(
            "hbs: 타입 {id}: 팩 {}가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            names(packs)
        ),
        RegistryProblem::GroupNotDefinedOnce {
            id,
            pack,
            file,
            lines,
        } => {
            let lines = if lines.is_empty() {
                "(없음)".to_owned()
            } else {
                let lines: Vec<String> = lines.iter().map(u32::to_string).collect();
                format!("({}행)", lines.join(", "))
            };
            format!(
                "hbs: 팩 {}: {file}: 그룹 {}의 group 줄이 하나가 아니다{lines}",
                pack.as_str(),
                id.as_text()
            )
        }
        RegistryProblem::DuplicateCommand { id, packs } => format!(
            "hbs: 명령 {}: 팩 {}가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            id.as_text(),
            names(packs)
        ),
        RegistryProblem::GroupRecursion { ids } => {
            let ids: Vec<String> = ids.iter().map(|id| id.as_text()).collect();
            format!("hbs: 그룹이 서로를 부른다: {}", ids.join(" → "))
        }
        RegistryProblem::CallTooDeep { id, limit } => {
            format!("hbs: 그룹 {}: 호출이 {limit}겹보다 깊다", id.as_text())
        }
        // `RegistryProblem` is `#[non_exhaustive]`: a problem a later contract adds is shown
        // as there, not dropped.
        _ => unknown_problem(problem),
    };
    ProblemLines::Line(line)
}

fn place_problem(problem: &PlaceProblem) -> String {
    match problem {
        PlaceProblem::Unreadable {
            place,
            path,
            detail,
        } => format!(
            "hbs: 팩 자리 {}: {path}: 읽지 못했다: {detail}",
            place.as_str()
        ),
        PlaceProblem::ManifestMissing { place, folder } => {
            format!(
                "hbs: 팩 자리 {}: {folder}: pack.toml이 없다",
                place.as_str()
            )
        }
        PlaceProblem::TooMany { place, limit } => format!(
            "hbs: 팩 자리 {}: 팩 폴더가 {limit}개보다 많다. 어느 것도 읽지 않았다",
            place.as_str()
        ),
        PlaceProblem::TooLarge {
            place,
            folder,
            limit,
        } => format!(
            "hbs: 팩 자리 {}: {folder}: pack.toml이 {limit}바이트보다 크다",
            place.as_str()
        ),
        // The words name no kind of link (it is not followed, so what it names is not read):
        // a link to a file is no folder (review F7). The place's own folder has no name in it.
        PlaceProblem::Linked { place, folder } if folder.is_empty() => format!(
            "hbs: 팩 자리 {}: 쓸 수 없음(링크는 따라가지 않음)",
            place.as_str()
        ),
        PlaceProblem::Linked { place, folder } => format!(
            "hbs: 팩 자리 {}: {folder}: 쓸 수 없음(링크는 따라가지 않음)",
            place.as_str()
        ),
        PlaceProblem::NotPinned { place, folder } => format!(
            "hbs: 팩 자리 {}: {folder}: 쓸 수 없음(프로젝트가 고정하지 않은 팩)",
            place.as_str()
        ),
        PlaceProblem::NotPinnedTooMany { place, limit } => format!(
            "hbs: 팩 자리 {}: 프로젝트가 고정하지 않은 항목이 {limit}개보다 많다. 하나씩 적지 않았다",
            place.as_str()
        ),
        PlaceProblem::PinFitUnknown { place, id, folders } => format!(
            "hbs: 팩 자리 {}: {}: 판을 읽지 못해 고정 {}에 맞는지 모른다. 어느 판도 쓰지 않는다",
            place.as_str(),
            folders.join(", "),
            id.as_str()
        ),
    }
}

/// A problem of the files of the pack in `folder`: the path of a file is the folder's and the
/// file's as the manifest lists it, its `/` as `\`.
fn pack_problem<'a>(folder: &Path, problem: &'a PartProblem) -> ProblemLines<'a> {
    let line = match problem {
        PartProblem::Manifest { diagnostics, text } => {
            return ProblemLines::Diagnostics {
                path: pack_file(folder, MANIFEST),
                text,
                diagnostics,
            };
        }
        PartProblem::Findings {
            file,
            diagnostics,
            text,
        } => {
            return ProblemLines::Diagnostics {
                path: pack_file(folder, file),
                text,
                diagnostics,
            };
        }
        PartProblem::NotToml {
            file,
            range,
            detail,
            text,
        } => text::toml_message(
            &pack_file(folder, file),
            text.as_bytes(),
            &TomlError::Syntax {
                range: *range,
                detail: detail.clone(),
                excerpt: None,
            },
        ),
        PartProblem::NotText {
            file,
            valid_up_to,
            bytes,
        } => text::toml_message(
            &pack_file(folder, file),
            bytes,
            &TomlError::InvalidUtf8 {
                valid_up_to: *valid_up_to,
            },
        ),
        PartProblem::Missing { file } => format!(
            "hbs: {}: 팩이 나열한 파일이 없다",
            pack_file(folder, file).display()
        ),
        PartProblem::Unreadable { file, detail } => format!(
            "hbs: {}: 파일을 읽지 못했다: {detail}",
            pack_file(folder, file).display()
        ),
        PartProblem::Linked { file } => format!(
            "hbs: {}: 쓸 수 없음(링크는 따라가지 않음)",
            pack_file(folder, file).display()
        ),
    };
    ProblemLines::Line(line)
}

/// The file name of a pack's manifest (`Manifest` names no file: it is the manifest's).
const MANIFEST: &str = "pack.toml";

/// The path of the pack file `file` (as the manifest lists it, `/` between segments) in the
/// pack folder `folder`.
pub(crate) fn pack_file(folder: &Path, file: &str) -> PathBuf {
    file.split('/')
        .fold(folder.to_path_buf(), |path, segment| path.join(segment))
}

fn unit_problem(problem: &UnitProblem) -> String {
    match problem {
        UnitProblem::SymbolInvalid { pack, symbol } => format!(
            "hbs: 팩 {}: 단위 {symbol}: 기호가 이름이 아니다",
            pack.as_str()
        ),
        UnitProblem::FactorNotPositive { pack, symbol } => format!(
            "hbs: 팩 {}: 단위 {symbol}: 배율이 0보다 크지 않다",
            pack.as_str()
        ),
        UnitProblem::DimensionUnknown {
            pack,
            symbol,
            dimension,
        } => format!(
            "hbs: 팩 {}: 단위 {symbol}: 모르는 차원 {dimension}",
            pack.as_str()
        ),
        UnitProblem::SymbolTaken { symbol, packs } => format!(
            "hbs: 단위 {symbol}: 이미 있거나 팩 {}가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            names(packs)
        ),
        UnitProblem::DimensionTaken { dimension, packs } => format!(
            "hbs: 차원 {}: 이미 있거나 팩 {}가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            dimension.as_str(),
            names(packs)
        ),
        UnitProblem::BaseMissing { pack, dimension } => format!(
            "hbs: 팩 {}: 차원 {}에 배율이 1인 단위가 없다",
            pack.as_str(),
            dimension.as_str()
        ),
        // `UnitProblem` is `#[non_exhaustive]`: shown as a problem this build does not know.
        _ => unknown_problem(problem),
    }
}

/// A registry problem of a variant this build does not know (`RegistryProblem` and
/// `UnitProblem` are `#[non_exhaustive]`), in the one form of `ux.md` 3: the words `이 버전이
/// 모르는 값`, a space and the value's `Debug` text (FB-2: the value is shown with it, not
/// dropped; S2-CG decisions 13).
fn unknown_problem(problem: &dyn std::fmt::Debug) -> String {
    format!("hbs: 레지스트리 문제: 이 버전이 모르는 값 {problem:?}")
}

/// Names joined with `, `.
fn names(packs: &[TypeName]) -> String {
    let names: Vec<&str> = packs.iter().map(TypeName::as_str).collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    //! One case of every row of `hbs_cli.md` 20.9 (load errors, the facts of an image, the
    //! registry problems), against the text of the table written again by hand. The slip each
    //! catches: a word, a space, a separator, the order of the parts of that row, the place or
    //! the excerpt line of a row with an excerpt, and the row without its place.

    use std::path::{Path, PathBuf};

    use hbs_catalog::{
        CommandId, PackPlace, PartProblem, PlaceProblem, RegistryProblem, ReleaseCause,
        ReleaseFault,
    };
    use hbs_files::{
        ChainError, Excerpt, FindProjectError, ImageError, ImageFormat, InputError, TomlError,
    };
    use hbs_schema::{
        Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, TypeId, TypeName,
        UnitProblem,
    };
    use hbs_text::{ByteRange, Position};

    use hbs_plan::PreflightKind;
    use hbs_wire::WireError;

    use super::{
        ProblemLines, absolute_path, chain, excerpt_line, image, image_path, image_unread,
        no_test_files, pack_file, procedure_path, project, projects_differ, refusal,
        refusal_spelling, registry_problem, role_type_ambiguous, role_type_missing, too_many_types,
        units, unknown_problem,
    };

    const TEST: &str = r"C:\프로젝트 폴더\tests\boot test.hbt";
    const DUT: &str = r"C:\프로젝트 폴더\duts\ecu_b.dut.toml";
    const ANCESTOR: &str = r"C:\프로젝트 폴더\duts\ecu_a.dut.toml";
    const PACK: &str = r"C:\프로젝트 폴더\.hbstudio\packs\acme.x";

    fn excerpt(text: &str, cut_head: bool, cut_tail: bool) -> Option<Box<Excerpt>> {
        Some(Box::new(Excerpt {
            line: 3,
            column: 11,
            text: text.to_owned(),
            cut_head,
            cut_tail,
        }))
    }

    fn range() -> ByteRange {
        ByteRange { start: 30, end: 37 }
    }

    fn type_name(text: &str) -> TypeName {
        TypeName::new(text).unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    fn command(text: &str) -> CommandId {
        CommandId {
            name: type_name(text),
            major: Some(1),
        }
    }

    #[test]
    fn the_load_errors_have_the_words_of_20_9() {
        let test = Path::new(TEST);
        assert_eq!(no_test_files(), "hbs: 테스트 파일이 없다");
        assert_eq!(
            too_many_types(33),
            "hbs: 프로필의 역할이 쓰는 타입이 33개다. 시뮬레이터에 주는 것은 32개까지다"
        );
        assert_eq!(
            units(&WireError::Unencodable {
                detail: "a symbol twice".to_owned()
            }),
            "hbs: 시뮬레이터의 단위 입력을 짓지 못했다: 쓸 수 없는 값: a symbol twice"
        );
        let spare = hbs_schema::Name::new("spare").unwrap();
        assert_eq!(
            role_type_missing(&spare, &type_name("acme.y")),
            "hbs: 프로필의 역할 spare의 타입 acme.y: 쓸 수 있는 팩 가운데 주는 것이 없다. 시뮬레이터를 띄우지 않았다"
        );
        assert_eq!(
            role_type_ambiguous(&spare, &type_name("beta.y")),
            "hbs: 프로필의 역할 spare의 타입 beta.y: major가 레지스트리에 둘 이상이다. 시뮬레이터를 띄우지 않았다"
        );
        assert_eq!(
            absolute_path(Path::new(""), "cannot make an empty path absolute"),
            "hbs: : 절대 경로로 만들지 못했다: cannot make an empty path absolute"
        );
        assert_eq!(
            project(test, &FindProjectError::NotAbsolute),
            format!("hbs: {TEST}: 프로젝트를 찾지 않았다: 절대 경로가 아님")
        );
        assert_eq!(
            project(test, &FindProjectError::ParentSegment),
            format!("hbs: {TEST}: 프로젝트를 찾지 않았다: ..가 든 경로")
        );
        // The path of `Read` is the one `find_project` looked at, not the test file's.
        assert_eq!(
            project(
                test,
                &FindProjectError::Read {
                    path: PathBuf::from(r"C:\프로젝트 폴더\hbstudio.toml"),
                    detail: "access denied".to_owned(),
                }
            ),
            r"hbs: C:\프로젝트 폴더\hbstudio.toml: 프로젝트 파일인지 보지 못했다: access denied"
        );
        assert_eq!(
            projects_differ(test, Path::new(r"C:\다른 곳\b.hbt")),
            format!(
                r"hbs: C:\다른 곳\b.hbt: 테스트 파일의 프로젝트가 첫 테스트 파일 {TEST}의 것과 다르다"
            )
        );
        assert_eq!(
            procedure_path(
                Path::new(ANCESTOR),
                &Position {
                    line: 4,
                    column: 14
                },
                r"a\b.hbt"
            ),
            format!(
                r"hbs: {ANCESTOR}:4:14: 절차 파일 경로 a\b.hbt를 쓸 수 없다: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다"
            )
        );
    }

    // One case of every kind of refusal (S2-C decisions 40 item 3 as 51 C5 fixed it), against
    // the line written again by hand: `hbs: `, the stage label in brackets, the kind's spelling,
    // the subject, and the fact's detail in brackets when one is given. Slips: another label or
    // none, the label in the severity slot of 7.3 (`사전 점검[<종류>]`), the line without
    // `hbs: `, the kind's spelling left out or another kind's, the subject left out, the detail
    // dropped or written without its brackets.
    #[test]
    fn the_refusals_of_preflight_have_the_words_of_20_9() {
        for (kind, spelling, subject) in [
            (
                PreflightKind::CannotSimulate,
                "cannot-simulate",
                "main.flash",
            ),
            (PreflightKind::DutModelMissing, "dut-model-missing", "ecu_b"),
            (PreflightKind::ImageMissing, "image-missing", "app"),
            (
                PreflightKind::ImageUnreadable,
                "image-unreadable",
                "build/a b.elf",
            ),
            (
                PreflightKind::ImageDigestMismatch,
                "image-digest-mismatch",
                "app",
            ),
            (
                PreflightKind::ImageOutsideRegions,
                "image-outside-regions",
                "app",
            ),
            (PreflightKind::ImageNoSegments, "image-no-segments", "app"),
            (
                PreflightKind::IdentifyUnbound,
                "identify-unbound",
                "identify.check[1]",
            ),
            (PreflightKind::RoleNotWired, "role-not-wired", "main"),
            (
                PreflightKind::DriverTypeMismatch,
                "driver-type-mismatch",
                "main",
            ),
            (
                PreflightKind::GroupNotOffered,
                "group-not-offered",
                "main.protection",
            ),
            (
                PreflightKind::DriverNotEnabled,
                "driver-not-enabled",
                "acme.psu",
            ),
        ] {
            assert_eq!(
                refusal(kind, subject, None),
                format!("hbs: [사전 점검] {spelling}: {subject}")
            );
        }
        assert_eq!(
            refusal_spelling("not-supported-yet", "main.x", None),
            "hbs: [사전 점검] not-supported-yet: main.x"
        );
        assert_eq!(
            refusal(
                PreflightKind::ImageUnreadable,
                "app",
                Some("이진 파일에 base가 없다")
            ),
            "hbs: [사전 점검] image-unreadable: app (이진 파일에 base가 없다)"
        );
    }

    #[test]
    fn a_chain_error_names_its_file_and_shows_its_excerpt() {
        let dut = Path::new(DUT);
        let ancestor = PathBuf::from(ANCESTOR);
        // The place is the excerpt's line and column, in the file the error names: an ancestor.
        assert_eq!(
            chain(
                &ChainError::Toml {
                    path: ancestor.clone(),
                    error: TomlError::Syntax {
                        range: Some(range()),
                        detail: "expected `=`".to_owned(),
                        excerpt: excerpt("name \"ecu_a\"", false, false),
                    },
                },
                dut
            ),
            format!("hbs: {ANCESTOR}:3:11: TOML이 아니다: expected `=`\n  3 | name \"ecu_a\"")
        );
        assert_eq!(
            chain(
                &ChainError::Toml {
                    path: ancestor.clone(),
                    error: TomlError::Syntax {
                        range: None,
                        detail: "unexpected end".to_owned(),
                        excerpt: None,
                    },
                },
                dut
            ),
            format!("hbs: {ANCESTOR}: TOML이 아니다: unexpected end")
        );
        assert_eq!(
            chain(
                &ChainError::NotText {
                    path: ancestor.clone(),
                    valid_up_to: 12,
                    excerpt: excerpt(r"name = \xFF", false, false),
                },
                dut
            ),
            format!("hbs: {ANCESTOR}:3:11: UTF-8이 아니다\n  3 | name = \\xFF")
        );
        assert_eq!(
            chain(
                &ChainError::NotText {
                    path: ancestor.clone(),
                    valid_up_to: 12,
                    excerpt: None,
                },
                dut
            ),
            format!("hbs: {ANCESTOR}: UTF-8이 아니다(바이트 12부터)")
        );
        assert_eq!(
            chain(
                &ChainError::Toml {
                    path: ancestor.clone(),
                    error: TomlError::InvalidUtf8 { valid_up_to: 7 },
                },
                dut
            ),
            format!("hbs: {ANCESTOR}: UTF-8이 아니다(바이트 7부터)")
        );
        assert_eq!(
            chain(
                &ChainError::Cycle {
                    names: vec!["ecu_b".to_owned(), "ecu_a".to_owned(), "ecu_b".to_owned()],
                    path: ancestor.clone(),
                    range: range(),
                    excerpt: excerpt("extends = \"ecu_b\"", false, false),
                },
                dut
            ),
            format!(
                "hbs: {ANCESTOR}:3:11: 프로필 사슬이 돈다: ecu_b → ecu_a → ecu_b\n  3 | extends = \"ecu_b\""
            )
        );
        assert_eq!(
            chain(
                &ChainError::Cycle {
                    names: vec!["ecu_a".to_owned(), "ecu_a".to_owned()],
                    path: ancestor.clone(),
                    range: range(),
                    excerpt: None,
                },
                dut
            ),
            format!("hbs: {ANCESTOR}: 프로필 사슬이 돈다: ecu_a → ecu_a")
        );
        assert_eq!(
            chain(
                &ChainError::TooDeep {
                    limit: 8,
                    path: ancestor.clone(),
                    range: range(),
                    excerpt: excerpt("extends = \"p9\"", false, false),
                },
                dut
            ),
            format!(
                "hbs: {ANCESTOR}:3:11: 프로필 사슬이 파일 8개보다 길다\n  3 | extends = \"p9\""
            )
        );
        // An excerpt cut at both ends.
        assert_eq!(
            chain(
                &ChainError::ExtendsForm {
                    path: ancestor,
                    range: range(),
                    excerpt: excerpt("extends = 3", true, true),
                },
                dut
            ),
            format!(
                "hbs: {ANCESTOR}:3:11: extends의 값이 프로필 이름이 아니다\n  3 | …extends = 3…"
            )
        );
        // The digests of the request against the files of the chain: the request's path.
        assert_eq!(
            chain(
                &ChainError::LengthMismatch {
                    expected: 1,
                    read: 2
                },
                dut
            ),
            format!("hbs: {DUT}: 다이제스트 1개를 받았는데 사슬의 파일은 2개다")
        );
        // `Input` is the row of 8.2.
        assert_eq!(
            chain(
                &ChainError::Input(InputError::Read {
                    path: PathBuf::from(ANCESTOR),
                    detail: "not found".to_owned(),
                }),
                dut
            ),
            format!("hbs: {ANCESTOR}: 파일을 읽지 못했다: not found")
        );
    }

    #[test]
    fn an_excerpt_line_marks_where_it_was_cut() {
        let line = |cut_head, cut_tail| {
            let Some(excerpt) = excerpt("가 b", cut_head, cut_tail) else {
                panic!("no excerpt");
            };
            excerpt_line(&excerpt)
        };
        assert_eq!(line(false, false), "  3 | 가 b");
        assert_eq!(line(true, false), "  3 | …가 b");
        assert_eq!(line(false, true), "  3 | 가 b…");
    }

    #[test]
    fn the_facts_of_an_image_have_the_words_of_20_9() {
        assert_eq!(image_unread("access denied"), "읽지 못했다: access denied");
        assert_eq!(image_path(r"..\a.elf"), r"경로 ..\a.elf를 쓸 수 없다");
        assert_eq!(image(&ImageError::Empty), "빈 파일");
        for (format, words) in [
            (ImageFormat::Elf, "ELF"),
            (ImageFormat::IntelHex, "Intel HEX"),
            (ImageFormat::Binary, "이진"),
        ] {
            assert_eq!(
                image(&ImageError::Malformed {
                    format,
                    at: 52,
                    detail: "short header".to_owned(),
                    excerpt: None,
                }),
                format!("{words} 형식이 아니다(바이트 52): short header")
            );
        }
        assert_eq!(image(&ImageError::BaseMissing), "이진 파일에 base가 없다");
        assert_eq!(
            image(&ImageError::TooLarge { limit: 67_108_864 }),
            "67108864바이트보다 크다"
        );
        assert_eq!(
            image(&ImageError::FormatUnknown),
            "형식을 알 수 없다: ELF도 Intel HEX도 아니고 프로필이 이진을 선언하지 않았다"
        );
        assert_eq!(
            image(&ImageError::FormatMismatch {
                declared: ImageFormat::Binary,
                found: Some(ImageFormat::Elf),
            }),
            "선언한 형식과 내용이 다르다(선언: 이진, 내용: ELF)"
        );
        assert_eq!(
            image(&ImageError::FormatMismatch {
                declared: ImageFormat::Elf,
                found: Some(ImageFormat::IntelHex),
            }),
            "선언한 형식과 내용이 다르다(선언: ELF, 내용: Intel HEX)"
        );
        assert_eq!(
            image(&ImageError::FormatMismatch {
                declared: ImageFormat::IntelHex,
                found: None,
            }),
            "선언한 형식과 내용이 다르다(선언: Intel HEX, 내용: ELF도 Intel HEX도 아님)"
        );
    }

    fn folder_of(place: PackPlace, folder: &str) -> PathBuf {
        let place = match place {
            PackPlace::Product => r"C:\설치 폴더\packs",
            PackPlace::Project => r"C:\프로젝트 폴더\.hbstudio\packs",
            PackPlace::User => panic!("the user place is not read"),
        };
        Path::new(place).join(folder)
    }

    fn line_of(problem: RegistryProblem) -> String {
        match registry_problem(&problem, &folder_of) {
            ProblemLines::Line(line) => line,
            ProblemLines::Diagnostics { path, .. } => {
                panic!("diagnostics of {}", path.display())
            }
        }
    }

    fn pack(problem: PartProblem) -> RegistryProblem {
        RegistryProblem::Pack {
            place: PackPlace::Project,
            folder: "acme.x".to_owned(),
            problem,
        }
    }

    #[test]
    fn the_place_problems_have_the_words_of_20_9() {
        assert_eq!(
            line_of(RegistryProblem::PlaceNotRead {
                place: PackPlace::User
            }),
            "hbs: 팩 자리 user: 쓸 수 없음(읽지 않음)"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::Unreadable {
                place: PackPlace::Product,
                path: r"C:\설치 폴더\packs".to_owned(),
                detail: "not found".to_owned(),
            })),
            r"hbs: 팩 자리 product: C:\설치 폴더\packs: 읽지 못했다: not found"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::ManifestMissing {
                place: PackPlace::Product,
                folder: "std".to_owned(),
            })),
            "hbs: 팩 자리 product: std: pack.toml이 없다"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::TooMany {
                place: PackPlace::Project,
                limit: 256,
            })),
            "hbs: 팩 자리 project: 팩 폴더가 256개보다 많다. 어느 것도 읽지 않았다"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::TooLarge {
                place: PackPlace::Project,
                folder: "acme.x".to_owned(),
                limit: 1_048_576,
            })),
            "hbs: 팩 자리 project: acme.x: pack.toml이 1048576바이트보다 크다"
        );
        // Contract change S3-CS: a link in a place (an entry, a file in a pack folder, the
        // place's own folder: the words name no kind of link, review F7), a user pack the
        // project does not pin (its folder `<id>\<version>` with the backslash, review F5), more
        // of them than the bound, a pin two user versions fit, a pin whose fit is not known.
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::Linked {
                place: PackPlace::User,
                folder: "demo".to_owned(),
            })),
            "hbs: 팩 자리 user: demo: 쓸 수 없음(링크는 따라가지 않음)"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::Linked {
                place: PackPlace::Project,
                folder: r"acme\pack.toml".to_owned(),
            })),
            r"hbs: 팩 자리 project: acme\pack.toml: 쓸 수 없음(링크는 따라가지 않음)"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::Linked {
                place: PackPlace::User,
                folder: String::new(),
            })),
            "hbs: 팩 자리 user: 쓸 수 없음(링크는 따라가지 않음)"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::NotPinned {
                place: PackPlace::User,
                folder: r"demo\0.2.0".to_owned(),
            })),
            r"hbs: 팩 자리 user: demo\0.2.0: 쓸 수 없음(프로젝트가 고정하지 않은 팩)"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::NotPinnedTooMany {
                place: PackPlace::User,
                limit: 256,
            })),
            "hbs: 팩 자리 user: 프로젝트가 고정하지 않은 항목이 256개보다 많다. 하나씩 적지 않았다"
        );
        assert_eq!(
            line_of(RegistryProblem::PackPinAmbiguous {
                id: type_name("demo"),
                versions: vec!["0.1.0".to_owned(), "0.2.0".to_owned()],
            }),
            "hbs: 팩 demo: 고정에 맞는 사용자 자리의 판이 둘 이상이다(0.1.0, 0.2.0). 어느 쪽도 쓰지 않는다"
        );
        assert_eq!(
            line_of(RegistryProblem::Place(PlaceProblem::PinFitUnknown {
                place: PackPlace::User,
                id: type_name("demo"),
                folders: vec![r"demo\0.2.0".to_owned(), r"demo\0.3.0".to_owned()],
            })),
            r"hbs: 팩 자리 user: demo\0.2.0, demo\0.3.0: 판을 읽지 못해 고정 demo에 맞는지 모른다. 어느 판도 쓰지 않는다"
        );
    }

    #[test]
    fn the_problems_of_a_pack_s_files_name_the_file_in_its_folder() {
        let finding = Diagnostic {
            severity: Severity::Error,
            layer: Layer::Structure,
            kind: DiagnosticKind("key-unknown"),
            range: ByteRange { start: 0, end: 2 },
            message: "the message".to_owned(),
            data: DiagnosticData::None,
        };
        let manifest = pack(PartProblem::Manifest {
            diagnostics: vec![finding.clone()],
            text: "id = 3\n".to_owned(),
        });
        match registry_problem(&manifest, &folder_of) {
            ProblemLines::Diagnostics {
                path,
                text,
                diagnostics,
            } => {
                assert_eq!(path.as_os_str(), format!(r"{PACK}\pack.toml").as_str());
                assert_eq!(text, "id = 3\n");
                assert_eq!(diagnostics, std::slice::from_ref(&finding));
            }
            ProblemLines::Line(line) => panic!("a line: {line}"),
        }
        let findings = pack(PartProblem::Findings {
            file: "types/x 타입.type.toml".to_owned(),
            diagnostics: vec![finding],
            text: "x".to_owned(),
        });
        match registry_problem(&findings, &folder_of) {
            ProblemLines::Diagnostics { path, .. } => assert_eq!(
                path.as_os_str(),
                format!(r"{PACK}\types\x 타입.type.toml").as_str()
            ),
            ProblemLines::Line(line) => panic!("a line: {line}"),
        }
        assert_eq!(
            line_of(pack(PartProblem::NotToml {
                file: "types/x.type.toml".to_owned(),
                range: Some(ByteRange { start: 6, end: 7 }),
                detail: "invalid key".to_owned(),
                text: "a = 1\n가 = \n".to_owned(),
            })),
            format!("hbs: {PACK}\\types\\x.type.toml:2:1: TOML이 아니다: invalid key\n  2 | 가 = ")
        );
        assert_eq!(
            line_of(pack(PartProblem::NotToml {
                file: "types/x.type.toml".to_owned(),
                range: None,
                detail: "invalid key".to_owned(),
                text: "a\n".to_owned(),
            })),
            format!("hbs: {PACK}\\types\\x.type.toml: TOML이 아니다: invalid key")
        );
        assert_eq!(
            line_of(pack(PartProblem::NotText {
                file: "commands/go.hbt".to_owned(),
                valid_up_to: 6,
                bytes: b"group\n\xC3\x28x".to_vec(),
            })),
            format!(r"hbs: {PACK}\commands\go.hbt:2:1: UTF-8이 아니다: \xC3\x28\x78")
        );
        assert_eq!(
            line_of(pack(PartProblem::Missing {
                file: "types/x.type.toml".to_owned()
            })),
            format!(r"hbs: {PACK}\types\x.type.toml: 팩이 나열한 파일이 없다")
        );
        assert_eq!(
            line_of(pack(PartProblem::Unreadable {
                file: "types/x.type.toml".to_owned(),
                detail: "access denied".to_owned(),
            })),
            format!(r"hbs: {PACK}\types\x.type.toml: 파일을 읽지 못했다: access denied")
        );
        assert_eq!(
            line_of(pack(PartProblem::Linked {
                file: "types/x.type.toml".to_owned(),
            })),
            format!(r"hbs: {PACK}\types\x.type.toml: 쓸 수 없음(링크는 따라가지 않음)")
        );
        assert_eq!(
            pack_file(Path::new(PACK), "a/b c/d.hbt").as_os_str(),
            format!(r"{PACK}\a\b c\d.hbt").as_str()
        );
    }

    #[test]
    fn the_problems_of_packs_types_and_commands_have_the_words_of_20_9() {
        let acme = type_name("acme");
        let other = type_name("acme2");
        let fan = TypeId {
            name: type_name("acme.fan"),
            major: 1,
        };
        let cases = [
            (
                RegistryProblem::PackHasCode {
                    id: acme.clone(),
                    place: PackPlace::Project,
                },
                "hbs: 팩 acme(project): 코드를 선언한 팩이다. 이 단계에는 쓰지 않는다",
            ),
            (
                RegistryProblem::PackConflict {
                    id: acme.clone(),
                    places: vec![PackPlace::Product, PackPlace::Project],
                },
                "hbs: 팩 acme: 자리 product, project의 바이트가 같지 않다. 어느 쪽도 쓰지 않는다",
            ),
            (
                RegistryProblem::PackPinUnsatisfied {
                    id: acme.clone(),
                    wanted: "=0.2.0".to_owned(),
                },
                "hbs: 팩 acme: 고정 =0.2.0에 맞는 팩이 없다",
            ),
            (
                RegistryProblem::TypePinUnsatisfied {
                    name: type_name("supply"),
                    major: 2,
                },
                "hbs: 타입 supply: 고정한 major 2를 낸 팩이 없다",
            ),
            (
                RegistryProblem::TwinNoneOutsideProduct {
                    id: fan.clone(),
                    pack: acme.clone(),
                    file: "types/fan.type.toml".to_owned(),
                },
                "hbs: 팩 acme: types/fan.type.toml: 타입 acme.fan@1에 쌍둥이가 없다. 그것은 제품 팩만 할 수 있다",
            ),
            (
                RegistryProblem::DuplicateType {
                    id: fan,
                    packs: vec![acme.clone(), other.clone()],
                },
                "hbs: 타입 acme.fan@1: 팩 acme, acme2가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            ),
            (
                RegistryProblem::GroupNotDefinedOnce {
                    id: command("acme.twice"),
                    pack: acme.clone(),
                    file: "commands/main.hbt".to_owned(),
                    lines: vec![21, 22],
                },
                "hbs: 팩 acme: commands/main.hbt: 그룹 acme.twice@1의 group 줄이 하나가 아니다(21, 22행)",
            ),
            (
                RegistryProblem::GroupNotDefinedOnce {
                    id: command("acme.absent"),
                    pack: acme.clone(),
                    file: "commands/main.hbt".to_owned(),
                    lines: Vec::new(),
                },
                "hbs: 팩 acme: commands/main.hbt: 그룹 acme.absent@1의 group 줄이 하나가 아니다(없음)",
            ),
            (
                RegistryProblem::DuplicateCommand {
                    id: command("acme.warned"),
                    packs: vec![acme.clone(), other],
                },
                "hbs: 명령 acme.warned@1: 팩 acme, acme2가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            ),
            (
                RegistryProblem::GroupRecursion {
                    ids: vec![
                        command("acme.loop_a"),
                        command("acme.loop_b"),
                        command("acme.loop_a"),
                    ],
                },
                "hbs: 그룹이 서로를 부른다: acme.loop_a@1 → acme.loop_b@1 → acme.loop_a@1",
            ),
            (
                RegistryProblem::CallTooDeep {
                    id: command("acme.g0"),
                    limit: 8,
                },
                "hbs: 그룹 acme.g0@1: 호출이 8겹보다 깊다",
            ),
        ];
        for (problem, words) in cases {
            assert_eq!(line_of(problem), words);
        }
        let release = |cause: ReleaseCause| RegistryProblem::ReleaseUnfit {
            id: TypeId {
                name: type_name("acme.fan"),
                major: 1,
            },
            pack: acme.clone(),
            file: "types/fan.type.toml".to_owned(),
            fault: ReleaseFault {
                verb: name("spin"),
                cause,
            },
        };
        for (cause, words) in [
            (
                ReleaseCause::Undeclared,
                "hbs: 팩 acme: types/fan.type.toml: 타입 acme.fan@1: 동작 spin는 상태 쌍에 들지 않는 energize 동작인데 놓는 동작(released_by)을 선언하지 않았다",
            ),
            (
                ReleaseCause::NotTaken {
                    release: name("stop"),
                },
                "hbs: 팩 acme: types/fan.type.toml: 타입 acme.fan@1: 동작 spin는 상태 쌍에 들지 않는 energize 동작이 아니어서 놓는 동작 stop를 선언하지 않는다",
            ),
            (
                ReleaseCause::Unfit {
                    release: name("stop"),
                },
                "hbs: 팩 acme: types/fan.type.toml: 타입 acme.fan@1: 동작 spin의 놓는 동작 stop는 같은 그룹의 매개변수 없는 de_energize 동작이 아니다",
            ),
        ] {
            assert_eq!(line_of(release(cause)), words);
        }
    }

    #[test]
    fn the_unit_problems_have_the_words_of_20_9() {
        let acme = type_name("acme");
        let cases = [
            (
                UnitProblem::SymbolInvalid {
                    pack: acme.clone(),
                    symbol: "1x".to_owned(),
                },
                "hbs: 팩 acme: 단위 1x: 기호가 이름이 아니다",
            ),
            (
                UnitProblem::FactorNotPositive {
                    pack: acme.clone(),
                    symbol: "krpm".to_owned(),
                },
                "hbs: 팩 acme: 단위 krpm: 배율이 0보다 크지 않다",
            ),
            (
                UnitProblem::DimensionUnknown {
                    pack: acme.clone(),
                    symbol: "krpm".to_owned(),
                    dimension: "other.speed".to_owned(),
                },
                "hbs: 팩 acme: 단위 krpm: 모르는 차원 other.speed",
            ),
            (
                UnitProblem::SymbolTaken {
                    symbol: "rpm".to_owned(),
                    packs: vec![acme.clone(), type_name("beta")],
                },
                "hbs: 단위 rpm: 이미 있거나 팩 acme, beta가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            ),
            (
                UnitProblem::DimensionTaken {
                    dimension: type_name("acme.speed"),
                    packs: vec![acme.clone()],
                },
                "hbs: 차원 acme.speed: 이미 있거나 팩 acme가 함께 선언했다. 어느 쪽도 쓰지 않는다",
            ),
            (
                UnitProblem::BaseMissing {
                    pack: acme,
                    dimension: type_name("acme.speed"),
                },
                "hbs: 팩 acme: 차원 acme.speed에 배율이 1인 단위가 없다",
            ),
        ];
        for (problem, words) in cases {
            assert_eq!(line_of(RegistryProblem::Unit(problem)), words);
        }
    }

    /// A problem of a variant this build does not know (`RegistryProblem`, `UnitProblem` are
    /// `#[non_exhaustive]`) is written in the one form of `ux.md` 3, with the value's `Debug`
    /// text; a known value stands in for it, since no unknown variant can be made here (the
    /// stage-wide review's contract problem 2). Slips: the old words without the value (`이 판이
    /// 모르는 레지스트리 문제가 있다`), a colon between the words and the value, another text
    /// than `Debug`.
    #[test]
    fn a_problem_this_build_does_not_know_is_shown_with_its_debug_text() {
        assert_eq!(
            unknown_problem(&RegistryProblem::PlaceNotRead {
                place: PackPlace::User
            }),
            "hbs: 레지스트리 문제: 이 버전이 모르는 값 PlaceNotRead { place: User }"
        );
    }
}

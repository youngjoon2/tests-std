//! Problems keep their declared place, member and diagnostic text in the pack list.
use super::place_name;
use hbs_catalog::{PartProblem, PlaceProblem, RegistryProblem as P, VendorError};
fn part(problem: &PartProblem) -> String {
    match problem {
        PartProblem::Manifest { diagnostics, .. } => diagnostics
            .iter()
            .map(|d| d.message.as_str())
            .collect::<Vec<_>>()
            .join(" · "),
        PartProblem::Findings {
            file, diagnostics, ..
        } => format!(
            "{file} · {}",
            diagnostics
                .iter()
                .map(|d| d.message.as_str())
                .collect::<Vec<_>>()
                .join(" · ")
        ),
        PartProblem::Missing { file } => format!("파일 없음 · {file}"),
        PartProblem::Linked { file } => format!("연결된 경로 · {file}"),
        PartProblem::Unreadable { file, detail } | PartProblem::NotToml { file, detail, .. } => {
            format!("{file} · {detail}")
        }
        PartProblem::NotText {
            file, valid_up_to, ..
        } => format!("{file} · UTF-8 오류 · {valid_up_to}바이트째"),
    }
}
fn place(p: &PlaceProblem) -> String {
    use PlaceProblem::*;
    match p {
        Unreadable { path, detail, .. } => format!("{path} · {detail}"),
        ManifestMissing { folder, .. } => format!("{folder} · pack.toml 없음"),
        TooMany { place, limit } | NotPinnedTooMany { place, limit } => {
            format!("{} · 팩 목록 한도 {limit} 초과", place_name(*place))
        }
        TooLarge { folder, limit, .. } => format!("{folder} · 팩 기술 파일 {limit}바이트 초과"),
        Linked { folder, .. } => format!("연결된 경로 · {folder}"),
        NotPinned { folder, .. } => format!("프로젝트에서 고정하지 않은 팩 · {folder}"),
        PinFitUnknown { id, folders, .. } => format!(
            "{} · 고정 판을 확인할 수 없음 · {}",
            id.as_str(),
            folders.join(", ")
        ),
    }
}
pub(super) fn label(p: &P) -> String {
    match p {
        P::PlaceNotRead { place } => format!("{} 자리 읽지 않음", place_name(*place)),
        P::Place(v) => place(v),
        P::Pack {
            place,
            folder,
            problem,
        } => format!("{} · {folder} · {}", place_name(*place), part(problem)),
        P::PackConflict { id, places } => format!(
            "{} · 내용 충돌 · {}",
            id.as_str(),
            places
                .iter()
                .map(|p| place_name(*p))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::PackPinUnsatisfied { id, wanted } => {
            format!("{} · 고정한 판 {wanted} 없음", id.as_str())
        }
        P::PackPinAmbiguous { id, versions } => format!(
            "{} · 고정한 판이 여럿 · {}",
            id.as_str(),
            versions.join(", ")
        ),
        P::TypePinUnsatisfied { name, major } => {
            format!("{} · 고정한 타입 판 {major} 없음", name.as_str())
        }
        P::Vendor(v) => match v {
            VendorError::UndeclaredPack(n) => {
                format!("벤더 색인에 선언되지 않은 팩 · {}", n.as_str())
            }
            VendorError::Namespace { pack, vendor } => format!(
                "벤더 이름 공간 불일치 · {} · {}",
                pack.as_str(),
                vendor.as_str()
            ),
            VendorError::UndeclaredDriver { pack, driver } => format!(
                "{} · 선언되지 않은 드라이버 {}",
                pack.as_str(),
                driver.as_str()
            ),
            VendorError::UndeclaredType(id) => format!("벤더 색인에 선언되지 않은 타입 · {id}"),
        },
        P::Unit(p) => {
            use hbs_schema::UnitProblem::*;
            match p {
                SymbolInvalid { pack, symbol } => {
                    format!("{} · 단위 기호 오류 · {symbol}", pack.as_str())
                }
                FactorNotPositive { pack, symbol } => {
                    format!("{} · {symbol} · 양의 변환 계수 필요", pack.as_str())
                }
                DimensionUnknown {
                    dimension, symbol, ..
                } => format!("{symbol} · 알 수 없는 차원 {dimension}"),
                SymbolTaken { symbol, .. } => format!("단위 기호 중복 · {symbol}"),
                DimensionTaken { dimension, .. } => format!("차원 중복 · {}", dimension.as_str()),
                BaseMissing { pack, dimension } => format!(
                    "{} · {} · 기준 단위 없음",
                    pack.as_str(),
                    dimension.as_str()
                ),
                _ => "이 버전이 모르는 단위 문제".into(),
            }
        }
        P::TwinNoneOutsideProduct { id, file, .. } => format!("{file} · {id} · 쌍둥이 없음"),
        P::ReleaseUnfit {
            id, file, fault, ..
        } => format!(
            "{file} · {id} · {}의 해제 동작 선언 오류",
            fault.verb.as_str()
        ),
        P::DuplicateType { id, packs } => format!(
            "타입 중복 · {id} · {}",
            packs
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::GroupNotDefinedOnce {
            id, file, lines, ..
        } => format!("{file} · 그룹 {} · 정의 {}개", id.as_text(), lines.len()),
        P::DuplicateCommand { id, packs } => format!(
            "명령 중복 · {} · {}",
            id.as_text(),
            packs
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::GroupRecursion { ids } => format!(
            "그룹 순환 · {}",
            ids.iter()
                .map(|id| id.as_text())
                .collect::<Vec<_>>()
                .join(" → ")
        ),
        P::CallTooDeep { id, limit } => format!("{} · 호출 깊이 한도 {limit} 초과", id.as_text()),
        _ => "이 버전이 모르는 레지스트리 문제".into(),
    }
}

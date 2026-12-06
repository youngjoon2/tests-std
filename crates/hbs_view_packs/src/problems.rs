//! Problems keep their declared place, member and diagnostic text in the pack list.
use super::place_name;
use hbs_catalog::{PartProblem, PlaceProblem, RegistryProblem as P, VendorError};
fn part(lang: hbs_ui::UiLanguage, problem: &PartProblem) -> String {
    match problem {
        PartProblem::Manifest { diagnostics, .. } => diagnostics
            .iter()
            .map(|d| {
                d.message_in(lang.select(
                    hbs_schema::language::Language::English,
                    hbs_schema::language::Language::Korean,
                ))
            })
            .collect::<Vec<_>>()
            .join(" · "),
        PartProblem::Findings {
            file, diagnostics, ..
        } => format!(
            "{file} · {}",
            diagnostics
                .iter()
                .map(|d| d.message_in(lang.select(
                    hbs_schema::language::Language::English,
                    hbs_schema::language::Language::Korean
                )))
                .collect::<Vec<_>>()
                .join(" · ")
        ),
        PartProblem::Missing { file } => {
            hbs_ui::ui_format!(lang, "File missing · {file}", "파일 없음 · {file}")
        }
        PartProblem::Linked { file } => {
            hbs_ui::ui_format!(lang, "Linked path · {file}", "연결된 경로 · {file}")
        }
        // The system's words, or `hbs_files`' words of the input limit in one language: which
        // one, the problem does not say (as `hbs` says it), so the detail stands unmarked.
        PartProblem::Unreadable { file, detail } => format!("{file} · {detail}"),
        // The TOML parser's message, after the parser's raw marker (`ux.md` 13.1; review I10).
        PartProblem::NotToml { file, detail, .. } => format!(
            "{file} · {}",
            hbs_schema::language::RawSource::Parser.marked_in(super::model_language(lang), detail)
        ),
        PartProblem::NotText {
            file, valid_up_to, ..
        } => hbs_ui::ui_format!(
            lang,
            "{file} · Invalid UTF-8 at byte {valid_up_to}",
            "{file} · UTF-8 오류 · {valid_up_to}바이트째"
        ),
    }
}
fn place(lang: hbs_ui::UiLanguage, p: &PlaceProblem) -> String {
    use PlaceProblem::*;
    match p {
        // The system's words of the failed listing or read, after the OS raw marker.
        Unreadable { path, detail, .. } => format!(
            "{path} · {}",
            hbs_schema::language::RawSource::Os.marked_in(super::model_language(lang), detail)
        ),
        ManifestMissing { folder, .. } => {
            hbs_ui::ui_format!(lang, "{folder} · No pack.toml", "{folder} · pack.toml 없음")
        }
        TooMany { place, limit } | NotPinnedTooMany { place, limit } => {
            hbs_ui::ui_format!(
                lang,
                "{} · Pack list exceeds {limit}",
                "{} · 팩 목록 한도 {limit} 초과",
                place_name(lang, *place)
            )
        }
        TooLarge { folder, limit, .. } => hbs_ui::ui_format!(
            lang,
            "{folder} · Pack manifest exceeds {limit} bytes",
            "{folder} · 팩 기술 파일 {limit}바이트 초과"
        ),
        Linked { folder, .. } => {
            hbs_ui::ui_format!(lang, "Linked path · {folder}", "연결된 경로 · {folder}")
        }
        NotPinned { folder, .. } => hbs_ui::ui_format!(
            lang,
            "Pack not pinned by project · {folder}",
            "프로젝트에서 고정하지 않은 팩 · {folder}"
        ),
        PinFitUnknown { id, folders, .. } => hbs_ui::ui_format!(
            lang,
            "{} · Cannot verify the pinned version · {}",
            "{} · 고정 판을 확인할 수 없음 · {}",
            id.as_str(),
            folders.join(", ")
        ),
    }
}
/// The AI's pack issue names a pack location by role. The local manager keeps its path.
pub fn fact_label(lang: hbs_ui::UiLanguage, p: &P) -> String {
    if let P::Place(PlaceProblem::Unreadable { place, detail, .. }) = p {
        return hbs_ui::ui_format!(
            lang,
            "{} pack location · {detail}",
            "{} 팩 자리 · {detail}",
            place_name(lang, *place)
        );
    }
    label(lang, p)
}

/// The words the pack manager shows of a registry problem, after `레지스트리 · ` (package AIC-F
/// fix round 2, H2: the words of `list_packs`' `problems`).
pub fn label(lang: hbs_ui::UiLanguage, p: &P) -> String {
    match p {
        P::PlaceNotRead { place } => hbs_ui::ui_format!(
            lang,
            "{} location was not read",
            "{} 자리 읽지 않음",
            place_name(lang, *place)
        ),
        P::Place(v) => place(lang, v),
        P::Pack {
            place,
            folder,
            problem,
        } => format!(
            "{} · {folder} · {}",
            place_name(lang, *place),
            part(lang, problem)
        ),
        P::PackConflict { id, places } => hbs_ui::ui_format!(
            lang,
            "{} · Content conflict · {}",
            "{} · 내용 충돌 · {}",
            id.as_str(),
            places
                .iter()
                .map(|p| place_name(lang, *p))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::PackPinUnsatisfied { id, wanted } => {
            hbs_ui::ui_format!(
                lang,
                "{} · Pinned version {wanted} is missing",
                "{} · 고정한 판 {wanted} 없음",
                id.as_str()
            )
        }
        P::PackPinAmbiguous { id, versions } => hbs_ui::ui_format!(
            lang,
            "{} · Multiple pinned versions · {}",
            "{} · 고정한 판이 여럿 · {}",
            id.as_str(),
            versions.join(", ")
        ),
        P::TypePinUnsatisfied { name, major } => {
            hbs_ui::ui_format!(
                lang,
                "{} · Pinned type version {major} is missing",
                "{} · 고정한 타입 판 {major} 없음",
                name.as_str()
            )
        }
        P::Vendor(v) => match v {
            VendorError::UndeclaredPack(n) => {
                hbs_ui::ui_format!(
                    lang,
                    "Pack missing from vendor index · {}",
                    "벤더 색인에 선언되지 않은 팩 · {}",
                    n.as_str()
                )
            }
            VendorError::Namespace { pack, vendor } => hbs_ui::ui_format!(
                lang,
                "Vendor namespace mismatch · {} · {}",
                "벤더 이름 공간 불일치 · {} · {}",
                pack.as_str(),
                vendor.as_str()
            ),
            VendorError::UndeclaredDriver { pack, driver } => hbs_ui::ui_format!(
                lang,
                "{} · Undeclared driver {}",
                "{} · 선언되지 않은 드라이버 {}",
                pack.as_str(),
                driver.as_str()
            ),
            VendorError::UndeclaredType(id) => hbs_ui::ui_format!(
                lang,
                "Type missing from vendor index · {id}",
                "벤더 색인에 선언되지 않은 타입 · {id}"
            ),
        },
        P::Unit(p) => {
            use hbs_schema::UnitProblem::*;
            match p {
                SymbolInvalid { pack, symbol } => {
                    hbs_ui::ui_format!(
                        lang,
                        "{} · Invalid unit symbol · {symbol}",
                        "{} · 단위 기호 오류 · {symbol}",
                        pack.as_str()
                    )
                }
                FactorNotPositive { pack, symbol } => {
                    hbs_ui::ui_format!(
                        lang,
                        "{} · {symbol} · Positive conversion factor required",
                        "{} · {symbol} · 양의 변환 계수 필요",
                        pack.as_str()
                    )
                }
                DimensionUnknown {
                    dimension, symbol, ..
                } => hbs_ui::ui_format!(
                    lang,
                    "{symbol} · Unknown dimension {dimension}",
                    "{symbol} · 알 수 없는 차원 {dimension}"
                ),
                SymbolTaken { symbol, .. } => hbs_ui::ui_format!(
                    lang,
                    "Duplicate unit symbol · {symbol}",
                    "단위 기호 중복 · {symbol}"
                ),
                DimensionTaken { dimension, .. } => hbs_ui::ui_format!(
                    lang,
                    "Duplicate dimension · {}",
                    "차원 중복 · {}",
                    dimension.as_str()
                ),
                BaseMissing { pack, dimension } => hbs_ui::ui_format!(
                    lang,
                    "{} · {} · No base unit",
                    "{} · {} · 기준 단위 없음",
                    pack.as_str(),
                    dimension.as_str()
                ),
                _ => lang
                    .label(
                        "Unit issue unknown to this version",
                        "이 버전이 모르는 단위 문제",
                    )
                    .into(),
            }
        }
        P::TwinNoneOutsideProduct { id, file, .. } => hbs_ui::ui_format!(
            lang,
            "{file} · {id} · Twin missing",
            "{file} · {id} · 쌍둥이 없음"
        ),
        P::ReleaseUnfit {
            id, file, fault, ..
        } => hbs_ui::ui_format!(
            lang,
            "{file} · {id} · Invalid release action for {}",
            "{file} · {id} · {}의 해제 동작 선언 오류",
            fault.verb.as_str()
        ),
        P::DuplicateType { id, packs } => hbs_ui::ui_format!(
            lang,
            "Duplicate type · {id} · {}",
            "타입 중복 · {id} · {}",
            packs
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::GroupNotDefinedOnce {
            id, file, lines, ..
        } => {
            let (group, count) = (id.as_text(), lines.len());
            let noun = hbs_ui::english_noun(count, "definition", "definitions");
            hbs_ui::ui_format!(
                lang,
                "{file} · Group {group} · {count} {noun}",
                "{file} · 그룹 {group} · 정의 {count}개"
            )
        }
        P::DuplicateCommand { id, packs } => hbs_ui::ui_format!(
            lang,
            "Duplicate command · {} · {}",
            "명령 중복 · {} · {}",
            id.as_text(),
            packs
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        P::GroupRecursion { ids } => hbs_ui::ui_format!(
            lang,
            "Group cycle · {}",
            "그룹 순환 · {}",
            ids.iter()
                .map(|id| id.as_text())
                .collect::<Vec<_>>()
                .join(" → ")
        ),
        P::CallTooDeep { id, limit } => hbs_ui::ui_format!(
            lang,
            "{} · Call depth exceeds {limit}",
            "{} · 호출 깊이 한도 {limit} 초과",
            id.as_text()
        ),
        _ => lang
            .label(
                "Registry issue unknown to this version",
                "이 버전이 모르는 레지스트리 문제",
            )
            .into(),
    }
}

#[cfg(test)]
mod fact_tests {
    use super::*;

    /// The AI's fact names an unreadable pack place by its role and keeps the system's cause;
    /// the manager's own words keep the path. In both languages (BB3-UI F12: before, English
    /// only). Catches a fact that carries the host path, a role name missing in one language,
    /// and a Korean fact in the English words.
    #[test]
    fn unreadable_pack_facts_name_the_role_and_keep_the_system_cause() {
        use hbs_ui::UiLanguage::{English, Korean};
        for (place, english, korean) in [
            (hbs_catalog::PackPlace::Product, "Product", "제품"),
            (hbs_catalog::PackPlace::User, "User", "사용자"),
            (hbs_catalog::PackPlace::Project, "Project", "프로젝트"),
        ] {
            let path = r"C:\EXAMPLE\private";
            let issue = P::Place(PlaceProblem::Unreadable {
                place,
                path: path.into(),
                detail: "EXAMPLE system error (5)".into(),
            });
            assert_eq!(
                fact_label(English, &issue),
                format!("{english} pack location · EXAMPLE system error (5)")
            );
            assert_eq!(
                fact_label(Korean, &issue),
                format!("{korean} 팩 자리 · EXAMPLE system error (5)")
            );
            for lang in [English, Korean] {
                assert!(!fact_label(lang, &issue).contains(path), "{lang:?}");
                assert!(label(lang, &issue).contains(path), "{lang:?}");
            }
        }
    }

    /// Review I10 (package UXR-L2, `ux.md` 13.1): the pack manager shows the TOML parser's
    /// message after the parser's raw marker, and the system's words of a place it could not
    /// read after the OS raw marker, in each language; the texts themselves are as given.
    /// Catches the parser's English bare after the file name (`{file} · {detail}`, before
    /// UXR-L2), a marker in one language only, and the OS marker on the parser's text.
    #[test]
    fn the_parser_message_and_the_system_words_carry_their_raw_markers() {
        use hbs_ui::UiLanguage::{English, Korean};
        let not_toml = P::Pack {
            place: hbs_catalog::PackPlace::Project,
            folder: "example_pack".into(),
            problem: PartProblem::NotToml {
                file: "pack.toml".into(),
                range: None,
                detail: "expected `=`, found newline".into(),
                text: "name\n".into(),
            },
        };
        assert_eq!(
            label(English, &not_toml),
            "Project · example_pack · pack.toml · Parser raw text: expected `=`, found newline"
        );
        assert_eq!(
            label(Korean, &not_toml),
            "프로젝트 · example_pack · pack.toml · 해석기 원문: expected `=`, found newline"
        );
        let unreadable = P::Place(PlaceProblem::Unreadable {
            place: hbs_catalog::PackPlace::User,
            path: r"C:\EXAMPLE\packs".into(),
            detail: "EXAMPLE access is denied. (os error 5)".into(),
        });
        assert_eq!(
            label(English, &unreadable),
            r"C:\EXAMPLE\packs · OS raw text: EXAMPLE access is denied. (os error 5)"
        );
        assert_eq!(
            label(Korean, &unreadable),
            r"C:\EXAMPLE\packs · 운영체제 원문: EXAMPLE access is denied. (os error 5)"
        );
    }
}

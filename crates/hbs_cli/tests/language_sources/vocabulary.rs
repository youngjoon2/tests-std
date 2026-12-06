//! ACC-7.26 over the product code of every crate (package UXR-L2): the fixed vocabulary is read
//! from its declaration, and the banned variants of the glossary are not written.
//!
//! - **Fixed words.** `ux.md` 3 「선언에서 읽는다」: a status word is read from
//!   `hbs_schema::language::StatusWord`, so no pair of product code outside `hbs_schema` has one
//!   half equal to a declared half and the other half different from that word's other half
//!   (`Product place (verified)` beside `제품 자리(확인됨)`). The declaration is read by calling
//!   `StatusWord::ALL`, not from a copy.
//! - **Banned variants.** Glossary 7.2 (Korean) and 7.3 (English): no product literal holds a
//!   form a row bans. The hand list below has one entry per row of the two tables, and a test
//!   holds it against the tables of `docs/spec/glossary.md`, so a new row needs its entry here.
//!   The old raw markers (7.3's row of the raw marker) are the parent module's `OLD_MARKERS`.
//!
//! A pair is how product code writes one text in both languages: two string literals with only
//! a comma between them, the first without Hangul and the second with Hangul
//! (`lang.label("Saved", "저장됨")`, `UiPhrase::new(…)`, `human_text!(…)`,
//! `ui_format!(lang, "…", "…", …)`, `Phrase::new(…)`).

use super::{Piece, crates_folder, every_crate, hangul, pieces, sources};
use hbs_schema::language::StatusWord;

/// One pair of a source: its line and its two literals as written.
struct Pair {
    line: usize,
    english: String,
    korean: String,
}

/// The pairs of `source`, outside comments.
fn pairs(source: &str) -> Vec<Pair> {
    let found = pieces(source);
    let mut out = Vec::new();
    for window in found.windows(2) {
        let [
            (first_whole, Piece::Literal { text: first }),
            (second_whole, Piece::Literal { text: second }),
        ] = window
        else {
            continue;
        };
        if source[first_whole.end..second_whole.start].trim() != "," {
            continue;
        }
        let (english, korean) = (&source[first.clone()], &source[second.clone()]);
        if hangul(english) || !hangul(korean) {
            continue;
        }
        out.push(Pair {
            line: source[..first_whole.start].matches('\n').count() + 1,
            english: english.to_owned(),
            korean: korean.to_owned(),
        });
    }
    out
}

/// `written` is the declared English, or the declared English with its first letter lowered as
/// a fixed word stands inside a sentence or a reason (`… while running`, `(document closed)`).
fn same_english(written: &str, declared: &str) -> bool {
    let mut chars = declared.chars();
    let lowered: String = chars
        .next()
        .map(|first| first.to_lowercase().chain(chars).collect())
        .unwrap_or_default();
    written == declared || written == lowered
}

/// Pairs that hold a declared half beside another half on purpose, each with why: the same
/// Korean or English names another thing than the status word.
const OTHER_THINGS: &[(&str, &str, &str)] = &[
    (
        "Source text",
        "원문",
        "glossary 7.1 and 7.3: 원문 of a document (the view and its text) is `Source text`; \
         `Raw text` is the marker of a text from outside the product",
    ),
    (
        "Pause",
        "일시 정지",
        "the command that pauses a run (menu and debug controls); the state it leads to is \
         `Paused` / `일시 정지`, and Korean names the act and the state alike",
    ),
    (
        "Default",
        "기본값",
        "the default value of a settings schema field; the key editor's origin `Default` / \
         `기본` is another thing",
    ),
    (
        "Base",
        "기본",
        "the `base` capability of a bench probe (`hbs probe`); the key editor's origin \
         `Default` / `기본` is another thing",
    ),
];

/// The fault of one pair against the declaration, if any.
fn retyped(pair: &Pair) -> Option<String> {
    let declared = |word: &StatusWord| word.phrase();
    if StatusWord::ALL.iter().any(|word| {
        same_english(&pair.english, declared(word).english) && pair.korean == declared(word).korean
    }) {
        return None;
    }
    if OTHER_THINGS
        .iter()
        .any(|(english, korean, _)| pair.english == *english && pair.korean == *korean)
    {
        return None;
    }
    StatusWord::ALL.iter().find_map(|word| {
        let p = declared(word);
        // A word whose Korean is written in Latin letters (`Step Over`) makes no pair here.
        let english_half = same_english(&pair.english, p.english) && hangul(p.korean);
        // The plural of the declared English heads a list of what the word names (`DUT
        // profiles` / `DUT 프로필`): Korean has no plural.
        let korean_half = pair.korean == p.korean && pair.english != format!("{}s", p.english);
        (english_half || korean_half).then(|| {
            format!(
                "`{}` / `{}` beside the declared {word:?} `{}` / `{}`",
                pair.english, pair.korean, p.english, p.korean
            )
        })
    })
}

/// ACC-7.26, the first sentence: no pair of product code outside the declaration re-types a
/// status word with one half different from the declaration.
/// Catches: `lang.label("Not enabled", "허용 안 됨")` written again for `Not permitted`,
/// `Starting session` beside `세션 시작 중`, `No selection` beside a request sentence.
#[test]
fn no_pair_retypes_a_fixed_word_with_another_half() {
    let mut faults = Vec::new();
    for name in every_crate() {
        if name == "hbs_schema" {
            continue;
        }
        for (file, source) in sources(&name) {
            for pair in pairs(&source) {
                if let Some(fault) = retyped(&pair) {
                    faults.push(format!("{name}/src/{file}:{}: {fault}", pair.line));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// How a banned form is found in a literal.
enum Ban {
    /// The form in any literal.
    Anywhere(&'static str),
    /// The English form in the first literal of a pair whose second literal holds the Korean
    /// word: the English is banned only for that word. `kept` is taken out of the English
    /// first (`Source text` is the kept form that holds `Source`), and a Korean that also holds
    /// `beside` may hold the English for that word (`원천` is `Source`: `Source unknown · Origin
    /// unknown` / `원천 알 수 없음 · 출처 알 수 없음`). Empty is none.
    InPair {
        english: &'static str,
        korean: &'static str,
        kept: &'static str,
        beside: &'static str,
    },
}

/// One row of glossary 7.2 or 7.3: the table, the cell of the kept form as the table writes it
/// (7.2's first cell, 7.3's second), and the forms it bans.
struct Row {
    table: &'static str,
    kept: &'static str,
    bans: &'static [Ban],
}

const ROWS: &[Row] = &[
    Row {
        table: "7.2",
        kept: "다이제스트",
        bans: &[Ban::Anywhere("해시")],
    },
    Row {
        table: "7.2",
        kept: "되돌리기, 다시 하기",
        // `다시 실행` stays for running again (`벤치에서 다시 실행`); only the edit's redo bans it.
        bans: &[
            Ban::Anywhere("실행 취소"),
            Ban::InPair {
                english: "Redo",
                korean: "다시 실행",
                kept: "",
                beside: "",
            },
        ],
    },
    Row {
        table: "7.2",
        kept: "아니요",
        bans: &[Ban::Anywhere("아니오")],
    },
    Row {
        table: "7.2",
        kept: "왼쪽, 가운데, 오른쪽, 아래(화면의 영역과 자리)",
        // `중앙` names other things too (zip's `중앙 디렉터리`); the region is the one with the
        // English `Center`.
        bans: &[
            Ban::Anywhere("좌측"),
            Ban::Anywhere("우측"),
            Ban::Anywhere("하단"),
            Ban::InPair {
                english: "Center",
                korean: "중앙",
                kept: "",
                beside: "",
            },
            Ban::InPair {
                english: "center",
                korean: "중앙",
                kept: "",
                beside: "",
            },
        ],
    },
    Row {
        table: "7.2",
        kept: "무인 실행 허가",
        bans: &[Ban::Anywhere("무인 허가")],
    },
    Row {
        table: "7.2",
        kept: "PC 저장소, PC 저장소 폴더",
        bans: &[Ban::Anywhere("장비 저장 폴더")],
    },
    Row {
        table: "7.2",
        kept: "해석기",
        bans: &[Ban::Anywhere("파서")],
    },
    Row {
        table: "7.2",
        kept: "자리표시",
        bans: &[Ban::Anywhere("자리표시자")],
    },
    Row {
        table: "7.3",
        kept: "`Connection point`",
        // `endpoint` stays for 끝점.
        bans: &[
            Ban::InPair {
                english: "Endpoint",
                korean: "접속점",
                kept: "",
                beside: "",
            },
            Ban::InPair {
                english: "endpoint",
                korean: "접속점",
                kept: "",
                beside: "",
            },
        ],
    },
    Row {
        table: "7.3",
        kept: "`Source`",
        bans: &[],
    },
    Row {
        table: "7.3",
        kept: "`Origin`",
        bans: &[Ban::InPair {
            english: "Source",
            korean: "출처",
            kept: "",
            beside: "원천",
        }],
    },
    Row {
        table: "7.3",
        kept: "`Source text`",
        bans: &[
            Ban::InPair {
                english: "Source",
                korean: "원문",
                kept: "Source text",
                beside: "원천",
            },
            Ban::InPair {
                english: "Original",
                korean: "원문",
                kept: "",
                beside: "",
            },
        ],
    },
    Row {
        table: "7.3",
        kept: "`Raw text`, `{낸 쪽} raw text`",
        // The old marker spellings (`OS message`, `Engine detail`, …) are the parent module's
        // `OLD_MARKERS`, held against every crate there.
        bans: &[Ban::InPair {
            english: "Original",
            korean: "원문",
            kept: "",
            beside: "",
        }],
    },
    Row {
        table: "7.3",
        kept: "`Find file`",
        bans: &[Ban::Anywhere("File finder")],
    },
    Row {
        table: "7.3",
        kept: "`location`",
        // `place` stays where it is no pack's or product's location (`decimal places`, `in
        // place`, `{place}` arguments).
        bans: &[
            Ban::Anywhere("Product place"),
            Ban::Anywhere("product place"),
            Ban::Anywhere("Pack place"),
            Ban::Anywhere("pack place"),
        ],
    },
    Row {
        table: "7.3",
        kept: "`Safety plan`",
        bans: &[Ban::Anywhere("Safe plan")],
    },
    Row {
        table: "7.3",
        kept: "`PC store`",
        bans: &[
            Ban::Anywhere("machine store"),
            Ban::Anywhere("Machine store"),
        ],
    },
];

/// Banned forms that stay in crates outside package UXR-L2, by crate and form, each with why.
/// A later package that changes the crate takes its line away.
const ELSEWHERE: &[(&str, &str, &str)] = &[(
    "hbs_link",
    "해시",
    "named limit (judgment UXR-C1 1): the conformance preparation's Korean, changed with the \
         language package after the stage-3 engine package",
)];

/// The forms of `row` that the pair or literal holds.
fn banned_in(row: &Row, english: Option<&str>, text: &str) -> Vec<&'static str> {
    row.bans
        .iter()
        .filter_map(|ban| match ban {
            Ban::Anywhere(form) => text.contains(form).then_some(*form),
            Ban::InPair {
                english: form,
                korean,
                kept,
                beside,
            } => english
                .filter(|english| {
                    let english = if kept.is_empty() {
                        (*english).to_owned()
                    } else {
                        english.replace(kept, "")
                    };
                    english.contains(form)
                        && text.contains(korean)
                        && (beside.is_empty() || !text.contains(beside))
                })
                .map(|_| *form),
        })
        .collect()
}

/// The banned forms in one source, with their lines: every literal for the forms banned
/// anywhere, and every pair (its Korean literal) for the forms banned in a pair.
fn banned_forms(source: &str) -> Vec<(usize, &'static str, String)> {
    let mut found = Vec::new();
    let found_pieces = pieces(source);
    for (index, (whole, piece)) in found_pieces.iter().enumerate() {
        let Piece::Literal { text } = piece else {
            continue;
        };
        let text = &source[text.clone()];
        let line = source[..whole.start].matches('\n').count() + 1;
        // The English of the pair whose Korean this literal is.
        let english = index
            .checked_sub(1)
            .and_then(|before| match &found_pieces[before] {
                (before_whole, Piece::Literal { text: english })
                    if source[before_whole.end..whole.start].trim() == ","
                        && !hangul(&source[english.clone()])
                        && hangul(text) =>
                {
                    Some(&source[english.clone()])
                }
                _ => None,
            });
        for row in ROWS {
            for form in banned_in(row, english, text) {
                found.push((line, form, text.to_owned()));
            }
        }
    }
    found
}

/// ACC-7.26, the second sentence: no product literal of any crate holds a banned variant of
/// glossary 7.2 or 7.3, but the listed ones of crates outside this package.
/// Catches: `해시` written again in a screen string, the menu's `실행 취소`, `Endpoint` beside
/// `접속점`, the view `Source` beside `원문`, `Product place`.
#[test]
fn no_banned_variant_stands_in_any_crate() {
    let mut faults = Vec::new();
    let mut used = Vec::new();
    for name in every_crate() {
        for (file, source) in sources(&name) {
            for (line, form, text) in banned_forms(&source) {
                if let Some(elsewhere) = ELSEWHERE
                    .iter()
                    .find(|(crate_name, banned, _)| *crate_name == name && *banned == form)
                {
                    used.push(elsewhere.0.to_owned() + " " + elsewhere.1);
                    continue;
                }
                faults.push(format!("{name}/src/{file}:{line}: `{form}` in {text}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    for (crate_name, form, _) in ELSEWHERE {
        assert!(
            used.contains(&format!("{crate_name} {form}")),
            "{crate_name} no longer writes `{form}`: take its line out of ELSEWHERE"
        );
    }
}

/// Words that have one form on the screen without a row of `ux.md` 3's fixed vocabulary (package
/// UXR-L3, judgment UXR-W on UXR-L2's requests 3 and 5): the English, its one Korean, and the
/// Korean forms it does not take. The glossary's row for them is the documents' (UXR-L3's report).
const ONE_FORM: &[(&str, &str, &[&str])] = &[
    // A row or a radio item that is the one chosen: the run settings' and the explorer's.
    ("Selected", "선택됨", &["고름"]),
    // The welcome's guide after an example opened.
    ("Next steps", "다음 단계", &["다음 걸음"]),
];

/// The fault of one pair against `ONE_FORM`, if any: a Korean form the word does not take. (An
/// English word of the list may name another thing beside other Korean, as `hbs_view_diagram`'s
/// `Selected` / `선택한 줄` names the selected line.)
fn off_form(pair: &Pair) -> Option<String> {
    ONE_FORM.iter().find_map(|(english, korean, other)| {
        other.contains(&pair.korean.as_str()).then(|| {
            format!(
                "`{}` / `{}` beside the one form `{english}` / `{korean}`",
                pair.english, pair.korean
            )
        })
    })
}

/// UXR-L3: a word of `ONE_FORM` has its one form in every crate's product code, in both
/// languages, and its other Korean forms are not written beside any English.
/// Catches: the explorer's `Selected` / `고름` beside the run settings' `Selected` / `선택됨`,
/// the welcome's `NEXT STEPS` / `다음 걸음` back.
#[test]
fn each_word_of_one_form_has_it_in_every_crate() {
    let mut faults = Vec::new();
    for name in every_crate() {
        for (file, source) in sources(&name) {
            for pair in pairs(&source) {
                if let Some(fault) = off_form(&pair) {
                    faults.push(format!("{name}/src/{file}:{}: {fault}", pair.line));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    let hand = "fn f() {\n    a(\"Selected\", \"고름\");\n    b(\"NEXT STEPS\", \"다음 걸음\");\n    c(\"Selected\", \"선택됨\");\n    d(\"Chosen\", \"고름\");\n}\n";
    let found: Vec<usize> = pairs(hand)
        .iter()
        .filter(|pair| off_form(pair).is_some())
        .map(|pair| pair.line)
        .collect();
    assert_eq!(found, [2, 3, 5]);
}

/// The kept-form cells of the rows of one table of glossary chapter 7 (`### 7.2`, `### 7.3`):
/// the first cell of 7.2, the second of 7.3.
fn glossary_rows(glossary: &str, table: &str) -> Vec<String> {
    let start = glossary
        .find(&format!("### {table} "))
        .unwrap_or_else(|| panic!("glossary has no table {table}"));
    let rest = &glossary[start..];
    let end = rest[4..].find("\n#").map_or(rest.len(), |end| end + 4);
    let column = if table == "7.2" { 1 } else { 2 };
    rest[..end]
        .lines()
        .filter(|line| line.starts_with("| "))
        .skip(1)
        .map(|line| {
            line.split(" | ")
                .nth(column - 1)
                .unwrap()
                .trim_start_matches("| ")
                .to_owned()
        })
        .collect()
}

/// The hand list is the glossary's tables: one entry per row of 7.2 and 7.3, in their order.
/// Catches: a row added to or changed in the glossary without its entry here, and an entry
/// whose row went away.
#[test]
fn the_banned_list_has_one_entry_per_glossary_row() {
    let glossary =
        std::fs::read_to_string(crates_folder().join("..").join("docs/spec/glossary.md")).unwrap();
    for table in ["7.2", "7.3"] {
        let listed: Vec<&str> = ROWS
            .iter()
            .filter(|row| row.table == table)
            .map(|row| row.kept)
            .collect();
        assert_eq!(glossary_rows(&glossary, table), listed, "glossary {table}");
    }
}

/// Glossary 7.4 (contract tidy UXR-C3, package UXR-FIN2): `ONE_FORM` is the table 「한 꼴인
/// 낱말」 row by row, in its order: the Korean word, its English (without the code marks), the
/// Korean forms it does not take. Catches a row added to or changed in the glossary without
/// `ONE_FORM`, and an entry of `ONE_FORM` whose row went away.
#[test]
fn the_one_form_list_is_the_glossarys_table() {
    let glossary =
        std::fs::read_to_string(crates_folder().join("..").join("docs/spec/glossary.md")).unwrap();
    let start = glossary
        .find("### 7.4 ")
        .unwrap_or_else(|| panic!("glossary has no table 7.4"));
    let rest = &glossary[start..];
    let end = rest[4..]
        .find(
            "
#",
        )
        .map_or(rest.len(), |end| end + 4);
    let rows: Vec<(String, String, Vec<String>)> = rest[..end]
        .lines()
        .filter(|line| line.starts_with("| "))
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line
                .trim_start_matches("| ")
                .split(" | ")
                .map(str::trim)
                .collect();
            (
                cells[1].trim_matches('`').to_owned(),
                cells[0].to_owned(),
                cells[2].split(", ").map(str::to_owned).collect(),
            )
        })
        .collect();
    let listed: Vec<(String, String, Vec<String>)> = ONE_FORM
        .iter()
        .map(|(english, korean, other)| {
            (
                (*english).to_owned(),
                (*korean).to_owned(),
                other.iter().map(|form| (*form).to_owned()).collect(),
            )
        })
        .collect();
    assert!(!rows.is_empty(), "the table has rows");
    assert_eq!(rows, listed);
}

/// The checks above see what they claim to see: each finds its fault in a hand-made source.
/// Catches: a check that passes because it reads no pair, or that bans a kept form.
#[test]
fn each_vocabulary_check_finds_its_fault_in_a_hand_made_line() {
    let source = "fn f() {\n    a(lang.label(\"Not enabled\", \"허용 안 됨\"));\n    b(\"Saved\", \"저장됨\");\n    c(\"running\", \"실행 중\");\n    d(\"DUT profiles\", \"DUT 프로필\");\n    // e(\"Starting session\", \"세션 시작 중\");\n    f(\"Starting session\", \"세션 시작 중\");\n    g(\"No selection\", \"작성할 선언을 고르세요\");\n}\n";
    let faults: Vec<usize> = pairs(source)
        .iter()
        .filter(|pair| retyped(pair).is_some())
        .map(|pair| pair.line)
        .collect();
    assert_eq!(faults, [2, 7, 8]);
    let source = "fn f() {\n    a(\"Edit: Redo\", \"편집: 다시 실행\");\n    b(\"Run again on the bench\", \"벤치에서 다시 실행\");\n    c(\"Source\", \"원문\");\n    d(\"Source text\", \"원문\");\n    e(\"Source\", \"원천\");\n    f(\"Endpoint\", \"접속점\");\n    g(\"Endpoint\", \"끝점\");\n    h(\"입력 해시 불일치\");\n    i(\"Center\", \"중앙\");\n    j(\"zip\", \"중앙 디렉터리\");\n    k(\"Source unknown · Origin unknown\", \"원천 알 수 없음 · 출처 알 수 없음\");\n    l(\"Source\", \"출처\");\n}\n";
    let found: Vec<(usize, &str)> = banned_forms(source)
        .into_iter()
        .map(|(line, form, _)| (line, form))
        .collect();
    assert_eq!(
        found,
        [
            (2, "Redo"),
            (4, "Source"),
            (7, "Endpoint"),
            (9, "해시"),
            (10, "Center"),
            (13, "Source")
        ]
    );
}

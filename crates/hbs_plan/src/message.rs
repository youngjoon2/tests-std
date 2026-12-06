//! The sentences a person reads for the findings whose words come from the line (description
//! document, 4.13.3). Design 6.9's lines are the norm, as `fixtures/s2/errors/boot.messages`
//! carries them (S2-C decisions 31 item 3): each kind here has one sentence form, and the names
//! and values of the line go into it. Nothing depends on the text (section 4.9) but the ten
//! lines of the corpus.
//!
//! The words are the design's: the dimension words of design 6.3's unit table, the product
//! unit names of the SI, the escapes of design 6.3. A particle after a written ASCII token is
//! the one the design's line writes; after Korean words it follows the word's last syllable.

use std::cmp::Ordering;

use hbs_schema::{Decimal, Dimension, Nanos, UnitTable};

use crate::render::nanos_text;

pub(crate) use hbs_schema::language::LocalizedText as Wording;

/// The words of design 6.3's unit table for the product dimensions. Another dimension (a
/// pack's, or one a later version adds) is named as the unit table names it.
fn dimension_word(dimension: &Dimension, units: &UnitTable) -> String {
    let word = match dimension {
        Dimension::Voltage => "전압",
        Dimension::Current => "전류",
        Dimension::Power => "전력",
        Dimension::Resistance => "저항",
        Dimension::Frequency => "주파수",
        Dimension::Duration => "시간",
        Dimension::Ratio => "비율",
        Dimension::Temperature => "온도",
        Dimension::Data => "자료",
        Dimension::DataRate => "속도",
        Dimension::Pressure => "압력",
        Dimension::Force => "힘",
        Dimension::Length => "길이",
        Dimension::Mass => "질량",
        Dimension::Energy => "에너지",
        Dimension::Capacitance => "정전용량",
        Dimension::Inductance => "인덕턴스",
        other => {
            let named = match other {
                Dimension::Pack(name) => Some(name.as_str()),
                _ => units.dimension_name(other),
            };
            return named.map_or_else(
                || format!("이 버전이 모르는 값 {other:?}"),
                |name| format!("`{name}`"),
            );
        }
    };
    word.to_owned()
}

/// The names of the product units (design 6.3's table, in its order), for the suggestion of a
/// unit word written in another letter case.
const UNIT_NAMES: [(&str, &str); 42] = [
    ("uV", "마이크로볼트"),
    ("mV", "밀리볼트"),
    ("V", "볼트"),
    ("kV", "킬로볼트"),
    ("uA", "마이크로암페어"),
    ("mA", "밀리암페어"),
    ("A", "암페어"),
    ("mW", "밀리와트"),
    ("W", "와트"),
    ("kW", "킬로와트"),
    ("mohm", "밀리옴"),
    ("ohm", "옴"),
    ("kohm", "킬로옴"),
    ("Mohm", "메가옴"),
    ("Hz", "헤르츠"),
    ("kHz", "킬로헤르츠"),
    ("MHz", "메가헤르츠"),
    ("GHz", "기가헤르츠"),
    ("ns", "나노초"),
    ("us", "마이크로초"),
    ("ms", "밀리초"),
    ("s", "초"),
    ("min", "분"),
    ("h", "시간"),
    ("%", "퍼센트"),
    ("ppm", "백만분율"),
    ("degC", "섭씨온도"),
    ("K", "켈빈"),
    ("bit", "비트"),
    ("byte", "바이트"),
    ("kB", "킬로바이트"),
    ("MB", "메가바이트"),
    ("bps", "초당 비트"),
    ("kbps", "초당 킬로비트"),
    ("Mbps", "초당 메가비트"),
    ("Pa", "파스칼"),
    ("N", "뉴턴"),
    ("m", "미터"),
    ("g", "그램"),
    ("J", "줄"),
    ("F", "패럿"),
    ("H", "헨리"),
];

/// `은` after a word whose last syllable ends in a consonant, `는` after any other.
fn topic(word: &str) -> &'static str {
    let closed = word.chars().last().is_some_and(|last| {
        let code = u32::from(last);
        (0xAC00..=0xD7A3).contains(&code) && (code - 0xAC00) % 28 != 0
    });
    if closed { "은" } else { "는" }
}

/// The sentence ending every finding the binding stops a line for without assuming anything.
const NOTHING_ASSUMED: &str = "아무것도 가정하지 않았다.";

/// `unresolved` on the type of a `uses` line (design 6.9): no usable pack gives it.
pub(crate) fn unresolved_type(name: &str) -> Wording {
    Wording {
        english: format!("No available pack provides {name}. Execution is unavailable."),
        korean: format!(
            "쓸 수 있는 팩 가운데 `{name}`를 주는 것이 없다. 줄은 그대로 두고 실행은 거부한다."
        ),
    }
}

/// `unit-missing` (design 6.9): the place (`type.verb` and the argument, when the value is an
/// argument), its dimension, the number as written, and the number with the dimension's base
/// unit when the table has one.
pub(crate) fn unit_missing(
    place: Option<(&str, &str)>,
    dimension: &Dimension,
    written: &str,
    units: &UnitTable,
) -> Wording {
    let word = dimension_word(dimension, units);
    let location = place
        .map(|(owner, param)| format!("{owner}.{param}"))
        .unwrap_or_else(|| "This value".into());
    let dimension_name = units.dimension_name(dimension).map_or_else(
        || match dimension {
            // The two product dimensions without a word in the table (`UnitTable::
            // dimension_name`): their English words, not their code names.
            Dimension::Data => "data".to_owned(),
            Dimension::DataRate => "data rate".to_owned(),
            other => format!(
                "{} {other:?}",
                hbs_schema::language::StatusWord::ValueUnknownToThisVersion
                    .text(hbs_schema::language::Language::English)
            ),
        },
        str::to_owned,
    );
    let mut english =
        format!("{location} requires a {dimension_name} quantity. {written} has no unit.");
    let mut text = match place {
        Some((owner, param)) => {
            format!("{owner}의 `{param}`은 {word}인데 `{written}`에 단위가 없다.")
        }
        None => format!("이 자리는 {word}인데 `{written}`에 단위가 없다."),
    };
    let one = Decimal::from_parts(1, 0);
    let base = units.units().iter().find(|unit| {
        unit.dimension == *dimension
            && one.is_some_and(|one| unit.factor.cmp_value(&one) == Ordering::Equal)
    });
    if let Some(base) = base {
        english.push_str(&format!(" Write {written}{}.", base.symbol));
        text.push_str(&format!(" `{written}{}`라고 써라.", base.symbol));
    }
    text.push(' ');
    text.push_str(NOTHING_ASSUMED);
    Wording {
        english,
        korean: text,
    }
}

/// `unit-unknown` (design 6.9): the word as written, and the one product unit it spells in
/// another letter case, with its name.
/// With the packs that declare `word` more than once, so that the table took none of the
/// declarations (judgment D-24, `Registry::ambiguous_unit`: two meanings, the same meaning
/// twice, or twice in one pack), the word is ambiguous here, not missing, and the packs are
/// named.
pub(crate) fn unit_unknown_of(
    word: &str,
    units: &UnitTable,
    ambiguous: Option<&[hbs_schema::TypeName]>,
) -> Wording {
    if let Some(packs) = ambiguous {
        let packs: Vec<&str> = packs.iter().map(|pack| pack.as_str()).collect();
        let packs = packs.join(", ");
        return Wording {
            english: format!(
                "Unit {word} is ambiguous: it is declared more than once (packs {packs}), so no declaration of it was taken."
            ),
            korean: format!(
                "`{word}` 단위는 모호하다: 팩 {packs}에서 두 번 이상 선언되어 어느 선언도 받지 않았다. {NOTHING_ASSUMED}"
            ),
        };
    }
    let mut text = format!("`{word}`라는 단위는 없다.");
    let mut english = format!("Unknown unit: {word}.");
    let lower = word.to_ascii_lowercase();
    let mut same: Vec<&str> = units
        .units()
        .iter()
        .map(|unit| unit.symbol.as_str())
        .filter(|symbol| symbol.to_ascii_lowercase() == lower)
        .collect();
    same.dedup();
    if let [symbol] = same.as_slice()
        && let Some((_, name)) = UNIT_NAMES.iter().find(|(known, _)| known == symbol)
    {
        english.push_str(&format!(" Did you mean {symbol}?"));
        text.push_str(&format!(" {name}{} `{symbol}`다.", topic(name)));
    }
    Wording {
        english,
        korean: text,
    }
}

/// `unconverted-line` (ADR 0056): the reason of the line in the words of `ux.md` 3.
pub(crate) fn unconverted(reason: hbs_script::UnconvertedReason) -> Wording {
    use hbs_schema::language::Language;
    use hbs_schema::language::StatusWord;
    let words = |language| {
        (
            StatusWord::UnconvertedLine.text(language),
            crate::scenario_csv::unconverted_label(reason, language),
        )
    };
    let (line, english) = words(Language::English);
    let (korean_line, korean) = words(Language::Korean);
    Wording {
        english: format!(
            "Unresolved. {line} ({english}): a CSV row of the draft did not convert. Convert it again or write it in .hbt. Execution is unavailable."
        ),
        korean: format!(
            "풀리지 않음: {korean_line}({korean}). CSV 초안의 바뀌지 않은 행이다. 다시 변환하거나 .hbt로 고쳐 쓴다. 줄은 그대로 두고 실행은 거부한다."
        ),
    }
}

/// `needs-window` (design 6.9): the source as written.
pub(crate) fn needs_window(source: &str) -> Wording {
    Wording {
        english: format!("{source} is an event. Use within under the action that caused it."),
        korean: format!("`{source}`은 사건이다. 원인이 된 명령 아래의 `within`에 써라."),
    }
}

/// `always-on-event` (package S2-N9c): the source as written, in the form of `needs-window`.
/// The words are design 6.5's ("`wait until C timeout D`는 레벨 조건에만 쓴다") and 6.6's
/// (`always C`: "구간 내내 참이다"), and the reason S2-C decisions 49 item 1 gives (an event is
/// an instant).
pub(crate) fn always_on_event(source: &str) -> Wording {
    Wording {
        english: format!(
            "{source} is an event. Only levels can be observed continuously with always."
        ),
        korean: format!(
            "`{source}`은 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다."
        ),
    }
}

/// `needs-hold` (design 6.9): the source as written and a hold of two of its effective sampling
/// periods, the shortest `for` in which the level is seen more than once.
pub(crate) fn needs_hold(source: &str, period: Nanos) -> Wording {
    let hold = Nanos(period.0.saturating_mul(2));
    Wording {
        english: format!(
            "{source} is a level. A single sample in range is sufficient. Use expect with for {} or use always.",
            nanos_text(hold)
        ),
        korean: format!(
            "`{source}`는 레벨이다. 범위를 한 번 스치기만 해도 통과한다. `expect … for {}`나 `always`를 써라.",
            nanos_text(hold)
        ),
    }
}

/// `path-needs-raw` (design 6.9): the string as written and what its first escape that reads
/// as another character is read as (design 6.3: `\r`, `\t` in a Windows path).
pub(crate) fn path_needs_raw(written: &str) -> Wording {
    let mut text = String::from("경로는 작은따옴표로 쓴다.");
    let mut english = String::from("Use single quotes for a path.");
    let mut chars = written.chars();
    let mut found = None;
    while let Some(c) = chars.next() {
        if c != '\\' {
            continue;
        }
        match chars.next() {
            Some('r') => found = Some(("\\r", "은", "줄바꿈으로")),
            Some('n') => found = Some(("\\n", "은", "줄바꿈으로")),
            Some('t') => found = Some(("\\t", "는", "탭으로")),
            _ => continue,
        }
        break;
    }
    if let Some((escape, particle, meaning)) = found {
        let value = if escape == "\\t" {
            "a tab"
        } else {
            "a line break"
        };
        english.push_str(&format!(" {escape} in {written} represents {value}."));
        text.push_str(&format!(
            " {written}의 `{escape}`{particle} {meaning} 읽힌다."
        ));
    }
    Wording {
        english,
        korean: text,
    }
}

/// The Korean count word before a noun.
fn count_word(count: usize) -> String {
    const WORDS: [&str; 10] = [
        "한", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉", "열",
    ];
    match count.checked_sub(1).and_then(|index| WORDS.get(index)) {
        Some(word) => (*word).to_owned(),
        None => format!("{count}개"),
    }
}

/// `unresolved` on `dut.<name>` that a profile's procedure files do not define (judgment
/// D-19, GEN-V-07): the profile and the group, and whether the profile names a procedure file
/// at all.
pub(crate) fn procedure_missing(profile: &str, group: &str, has_file: bool) -> Wording {
    if has_file {
        Wording {
            english: format!("DUT profile {profile}: its procedure file has no group {group}."),
            korean: format!("DUT 프로필 `{profile}`의 절차 파일에 없는 그룹: `{group}`."),
        }
    } else {
        Wording {
            english: format!(
                "DUT profile {profile} names no procedure file, so it has no group {group}."
            ),
            korean: format!("DUT 프로필 `{profile}`에 절차 파일이 없어 그룹 `{group}`도 없다."),
        }
    }
}

/// `dut-value-missing` (design 6.9): the profile without the value, the path, the profiles of
/// the same check that hold it, and the profiles the test's `duts` line names with its line.
pub(crate) fn dut_value_missing(
    profile: &str,
    path: &str,
    holders: &[&str],
    duts: Option<(usize, u32)>,
) -> Wording {
    let mut english = format!("DUT profile {profile} has no {path}.");
    let mut text = format!("DUT 프로필 `{profile}`에 없는 항목: `{path}`");
    if !holders.is_empty() {
        english.push_str(&format!(" Present in {}.", holders.join(", ")));
        let named: Vec<String> = holders.iter().map(|holder| format!("`{holder}`")).collect();
        text.push_str(&format!("({}에는 있다)", named.join(", ")));
    }
    text.push('.');
    if let Some((count, line)) = duts {
        english.push_str(&format!(
            " This test lists {count} profiles on line {line}."
        ));
        text.push_str(&format!(
            " 이 테스트는 {} 프로필에 해당한다고 적혀 있다({line}행).",
            count_word(count)
        ));
    }
    Wording {
        english,
        korean: text,
    }
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Dimension, UnitTable};

    use super::{count_word, topic, unit_missing, unit_unknown_of};

    #[test]
    fn the_particle_follows_the_last_syllable() {
        assert_eq!(topic("밀리초"), "는");
        assert_eq!(topic("옴"), "은");
        assert_eq!(topic("켈빈"), "은");
    }

    #[test]
    fn a_unit_word_of_another_case_is_suggested_only_when_one_unit_spells_it() {
        let units = UnitTable::product();
        assert_eq!(
            unit_unknown_of("Ms", &units, None).korean,
            "`Ms`라는 단위는 없다. 밀리초는 `ms`다."
        );
        assert_eq!(
            unit_unknown_of("OHM", &units, None).korean,
            "`OHM`라는 단위는 없다. 옴은 `ohm`다."
        );
        assert_eq!(
            unit_unknown_of("Ms", &units, None).english,
            "Unknown unit: Ms. Did you mean ms?"
        );
        assert_eq!(
            unit_unknown_of("MOHM", &units, None).english,
            "Unknown unit: MOHM."
        );
        assert_eq!(
            unit_unknown_of("Volt", &units, None).english,
            "Unknown unit: Volt."
        );
        // `mohm` and `Mohm` both spell `MOHM`: no guess.
        assert_eq!(
            unit_unknown_of("MOHM", &units, None).korean,
            "`MOHM`라는 단위는 없다."
        );
        assert_eq!(
            unit_unknown_of("Volt", &units, None).korean,
            "`Volt`라는 단위는 없다."
        );
    }

    #[test]
    fn a_number_without_a_unit_is_shown_with_the_base_unit_of_its_dimension() {
        let units = UnitTable::product();
        assert_eq!(
            unit_missing(None, &Dimension::Ratio, "5", &units).korean,
            "이 자리는 비율인데 `5`에 단위가 없다. 아무것도 가정하지 않았다."
        );
        assert_eq!(
            unit_missing(None, &Dimension::Duration, "5", &units).korean,
            "이 자리는 시간인데 `5`에 단위가 없다. `5s`라고 써라. 아무것도 가정하지 않았다."
        );
    }

    #[test]
    fn counts_are_words_up_to_ten() {
        assert_eq!(count_word(2), "두");
        assert_eq!(count_word(10), "열");
        assert_eq!(count_word(11), "11개");
    }
}

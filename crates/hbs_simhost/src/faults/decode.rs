//! The closed, versioned fault-file grammar of `hbs_sim.md` 28.6.
//!
//! Each reason a plan is not taken is a pair of texts (`ux.md` 13.1). The keys and the kind
//! words are the file's spellings and stay as written in both languages.

use hbs_files::TomlError;
use hbs_schema::language::{Language, LocalizedText, RawSource};
use hbs_schema::{Name, TreeKind, TreeTable, human_text};
use hbs_sim::{Fault, FaultAt, FaultKind, FaultPlan};
use std::num::NonZeroU32;

pub(super) fn plan(bytes: &[u8]) -> Result<FaultPlan, LocalizedText> {
    let tree = hbs_files::parse_toml(bytes).map_err(|error| not_toml(&error))?;
    keys(&tree.root, &["schema", "fault"])?;
    if integer(&tree.root, "schema")? != 1 {
        return Err(human_text!(
            "the fault plan schema is not 1",
            "결함 계획의 `schema` 값이 1이 아님"
        ));
    }
    let Some(entry) = tree.root.get("fault") else {
        return Ok(FaultPlan { faults: Vec::new() });
    };
    let TreeKind::Array(entries) = &entry.value.kind else {
        return Err(human_text!(
            "fault must be an array of tables",
            "`fault` 값은 표의 배열이어야 한다"
        ));
    };
    let mut faults = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let place = index + 1;
        let TreeKind::Table(table) = &entry.kind else {
            return Err(human_text!(
                "fault {place} must be a table",
                "{place}번째 `fault` 값은 표여야 한다"
            ));
        };
        faults.push(fault(table).map_err(|detail| {
            human_text!(
                |lang| "fault {}: {}",
                "{}번째 `fault`: {}",
                place,
                detail.text(lang)
            )
        })?);
    }
    Ok(FaultPlan { faults })
}

/// Why the plan's bytes are not TOML. The English is the `Debug` text of the error it had
/// before the texts were paired; the Korean says it in words, the parser's own message after
/// its raw marker.
fn not_toml(error: &TomlError) -> LocalizedText {
    let korean = match error {
        TomlError::InvalidUtf8 { valid_up_to } => {
            format!("{valid_up_to}바이트 뒤부터 UTF-8이 아님")
        }
        TomlError::Syntax {
            range: Some(range),
            detail,
            ..
        } => format!(
            "바이트 {}..{} · {}",
            range.start,
            range.end,
            RawSource::Parser.marked_in(Language::Korean, detail)
        ),
        TomlError::Syntax {
            range: None,
            detail,
            ..
        } => RawSource::Parser.marked_in(Language::Korean, detail),
    };
    LocalizedText {
        english: format!("the fault plan is not TOML: {error:?}"),
        korean: format!("결함 계획이 TOML이 아님: {korean}"),
    }
}

fn fault(table: &TreeTable) -> Result<Fault, LocalizedText> {
    let kind = text(table, "kind")?;
    let extra: &[&str] = match kind {
        "reject" => &["detail"],
        "out_of_limit" => &["field", "value"],
        "no_reply" | "late_reply" => &[],
        "exit" => &["code"],
        _ => return Err(unknown_kind(kind)),
    };
    let mut allowed = vec!["role", "member", "occurrence", "kind"];
    allowed.extend_from_slice(extra);
    keys(table, &allowed)?;
    let role = name(table, "role")?;
    let member = name(table, "member")?;
    let occurrence = u32::try_from(integer(table, "occurrence")?)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| {
            human_text!(
                "occurrence must be an integer in 1..=4294967295",
                "`occurrence` 값은 1..=4294967295 범위의 정수여야 한다"
            )
        })?;
    let kind = match kind {
        "reject" => FaultKind::Reject {
            detail: text(table, "detail")?.to_owned(),
        },
        "out_of_limit" => FaultKind::OutOfLimit {
            field: name(table, "field")?,
            value: text(table, "value")?.to_owned(),
        },
        "no_reply" => FaultKind::NoReply,
        "late_reply" => FaultKind::LateReply,
        "exit" => FaultKind::Exit {
            code: u8::try_from(integer(table, "code")?).map_err(|_| {
                human_text!(
                    "code must be an integer in 0..=255",
                    "`code` 값은 0..=255 범위의 정수여야 한다"
                )
            })?,
        },
        _ => return Err(unknown_kind(kind)),
    };
    Ok(Fault {
        at: FaultAt {
            role,
            member,
            occurrence,
        },
        kind,
    })
}

fn unknown_kind(kind: &str) -> LocalizedText {
    human_text!("unknown fault kind {kind}", "모르는 결함 종류: {kind}")
}

fn keys(table: &TreeTable, allowed: &[&str]) -> Result<(), LocalizedText> {
    for entry in &table.entries {
        if !allowed.contains(&entry.key.as_str()) {
            let key = &entry.key;
            return Err(human_text!(
                "key {key} is not allowed here",
                "여기에 올 수 없는 키: {key}"
            ));
        }
    }
    Ok(())
}

fn value<'a>(table: &'a TreeTable, key: &str) -> Result<&'a TreeKind, LocalizedText> {
    table
        .get(key)
        .map(|entry| &entry.value.kind)
        .ok_or_else(|| human_text!("missing key {key}", "없는 키: {key}"))
}

fn integer(table: &TreeTable, key: &str) -> Result<i128, LocalizedText> {
    match value(table, key)? {
        TreeKind::Integer(value) => Ok(*value),
        _ => Err(human_text!(
            "{key} must be an integer",
            "`{key}` 값은 정수여야 한다"
        )),
    }
}

fn text<'a>(table: &'a TreeTable, key: &str) -> Result<&'a str, LocalizedText> {
    match value(table, key)? {
        TreeKind::Text(value) => Ok(value),
        _ => Err(human_text!(
            "{key} must be text",
            "`{key}` 값은 글이어야 한다"
        )),
    }
}

fn name(table: &TreeTable, key: &str) -> Result<Name, LocalizedText> {
    Name::new(text(table, key)?)
        .ok_or_else(|| human_text!("{key} must be a name", "`{key}` 값은 이름이어야 한다"))
}

#[cfg(test)]
mod tests {
    use super::plan;
    use crate::text::check::no_english_prose;

    /// Every reason a fault plan is not taken, from its bytes: each has Korean words with no
    /// English prose outside its spellings and the parser's raw text, and the English is the
    /// text it was. The slips: a Korean template left as the English sentence, the parser's
    /// message without its raw marker, an English text changed on the way to its pair.
    #[test]
    fn each_refused_fault_plan_says_why_in_both_languages() {
        let cases: [(&[u8], &str); 12] = [
            (b"schema = 2\n", "the fault plan schema is not 1"),
            (b"schema = 1\nother = 1\n", "key other is not allowed here"),
            (b"fault = []\n", "missing key schema"),
            (b"schema = \"1\"\n", "schema must be an integer"),
            (b"schema = 1\nfault = 1\n", "fault must be an array of tables"),
            (b"schema = 1\nfault = [1]\n", "fault 1 must be a table"),
            (
                b"schema = 1\n[[fault]]\nkind = \"melt\"\n",
                "fault 1: unknown fault kind melt",
            ),
            (
                b"schema = 1\n[[fault]]\nkind = 1\n",
                "fault 1: kind must be text",
            ),
            (
                b"schema = 1\n[[fault]]\nkind = \"no_reply\"\nrole = \"a b\"\n",
                "fault 1: role must be a name",
            ),
            (
                b"schema = 1\n[[fault]]\nkind = \"no_reply\"\nrole = \"a\"\nmember = \"m\"\noccurrence = 0\n",
                "fault 1: occurrence must be an integer in 1..=4294967295",
            ),
            (
                b"schema = 1\n[[fault]]\nkind = \"exit\"\nrole = \"a\"\nmember = \"m\"\noccurrence = 1\ncode = 256\n",
                "fault 1: code must be an integer in 0..=255",
            ),
            (b"\xff", "the fault plan is not TOML: InvalidUtf8 { valid_up_to: 0 }"),
        ];
        for (bytes, english) in cases {
            let Err(text) = plan(bytes) else {
                panic!("taken: {english}");
            };
            assert_eq!(text.english, english);
            no_english_prose(&text.korean);
        }
        let Err(syntax) = plan(b"schema = \n") else {
            panic!("a document that is not TOML is taken");
        };
        assert!(
            syntax
                .english
                .starts_with("the fault plan is not TOML: Syntax {"),
            "{syntax:?}"
        );
        assert!(syntax.korean.contains("해석기 원문: "), "{syntax:?}");
        no_english_prose(&syntax.korean);
    }
}

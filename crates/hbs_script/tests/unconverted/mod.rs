//! ADR 0056 (`hbs_script.md` 31): the `unconverted REASON 'ROW'` line of a CSV draft import.
//! Its form, the places that take it, its tokens, its standard form, and the property that the
//! raw text gives back every CSV row byte for byte.

use hbs_script::{
    Keyword, NodeKind, Script, TokenClass, UNCONVERTED, UnconvertedReason, format, parse, tokens,
};
use proptest::prelude::*;

use crate::support::{document_of, patched};

/// The kinds of every node of `script`, outer before inner and in line order.
fn kinds_of(script: &Script) -> Vec<&NodeKind> {
    let mut all = Vec::new();
    let mut stack: Vec<&hbs_script::Node> = script.nodes.iter().rev().collect();
    while let Some(node) = stack.pop() {
        all.push(&node.kind);
        stack.extend(node.children.iter().rev());
    }
    all
}

/// The kinds of the findings of `text`.
fn findings(text: &str) -> Vec<&'static str> {
    parse(&document_of(text))
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect()
}

/// The `unconverted` line of `text`: its reason and its original, when one is typed.
fn unconverted(text: &str) -> Vec<(UnconvertedReason, String)> {
    let script = parse(&document_of(text));
    kinds_of(&script)
        .into_iter()
        .filter_map(|kind| match kind {
            NodeKind::Unconverted(line) => {
                Some((line.reason.value, line.original.value.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The words of the reasons, each once, in their order, and none of them a keyword. The head is
/// no keyword either: the 31 keywords a person writes stay 31. The slips these catch: a reason
/// spelled twice or not read back, and `unconverted` added to the authoring keywords.
#[test]
fn the_reasons_are_closed_words_and_the_head_is_no_keyword() {
    let words: Vec<&str> = UnconvertedReason::ALL.iter().map(|r| r.as_str()).collect();
    assert_eq!(
        words,
        [
            "unresolved",
            "param",
            "conflict",
            "structure",
            "timing",
            "declaration",
            "slot",
            "hold"
        ]
    );
    for reason in UnconvertedReason::ALL {
        assert_eq!(UnconvertedReason::parse(reason.as_str()), Some(reason));
    }
    assert_eq!(UnconvertedReason::parse("Timing"), None);
    assert_eq!(UNCONVERTED, "unconverted");
    let keywords = [
        Keyword::Hbt,
        Keyword::Uses,
        Keyword::Test,
        Keyword::Step,
        Keyword::Ask,
        Keyword::Operator,
    ];
    assert!(keywords.iter().all(|keyword| keyword.as_str() != UNCONVERTED));
}

/// The places (section 19.1 and 31): a test body, a step, the sections of a test and of the
/// file, and the bodies of loops take the line; a window, a group at any depth, the file and a
/// command line do not. The slips these catch: a window or a group that takes it, a step or a
/// teardown that refuses it.
#[test]
fn the_line_stands_where_an_item_stands_outside_windows_and_groups() {
    let row = "'1,1,PowerCycle,count=3,0,'";
    let taken = [
        format!("test t\n  unconverted unresolved {row}\n"),
        format!("test t\n  step s\n    unconverted slot {row}\n"),
        format!("test t\n  setup\n    unconverted param {row}\n"),
        format!("test t\n  teardown\n    unconverted timing {row}\n"),
        format!("setup\n  unconverted conflict {row}\n"),
        format!("teardown\n  unconverted structure {row}\n"),
        format!("test t\n  repeat 2\n    unconverted declaration {row}\n"),
        format!("test t\n  for each v in 1, 2\n    unconverted unresolved {row}\n"),
        "test t\n  unconverted hold 'main.off'\n".to_owned(),
    ];
    for text in &taken {
        assert!(findings(text).is_empty(), "{text}: {:?}", findings(text));
        assert_eq!(unconverted(text).len(), 1, "{text}");
    }
    let refused = [
        format!("unconverted unresolved {row}\n"),
        format!("test t\n  main.on\n    within 1 s\n      unconverted unresolved {row}\n"),
        format!("test t\n  within 1 s\n    unconverted unresolved {row}\n"),
        format!("group g\n  unconverted unresolved {row}\n"),
        format!("group g\n  step s\n    unconverted unresolved {row}\n"),
        format!("group g\n  repeat 2\n    unconverted unresolved {row}\n"),
        format!("test t\n  main.on\n    unconverted unresolved {row}\n"),
    ];
    for text in &refused {
        assert!(
            findings(text).contains(&"child-not-allowed"),
            "{text}: {:?}",
            findings(text)
        );
        assert!(unconverted(text).is_empty(), "{text}");
    }
}

/// The form (section 31): a closed reason word and one raw text, nothing else. The slips these
/// catch: an unknown or differently cased word taken, a `"..."` text read as the row, a missing
/// or a second value taken, an unclosed quote taken.
#[test]
fn the_form_is_a_closed_word_and_one_raw_text() {
    for line in [
        "unconverted",
        "unconverted unresolved",
        "unconverted Unresolved '1,1,A,,0,'",
        "unconverted missing '1,1,A,,0,'",
        "unconverted unresolved \"1,1,A,,0,\"",
        "unconverted unresolved '1,1,A,,0,' extra",
        "unconverted unresolved '1,1,A,,0,",
        "unconverted unresolved 12",
        "unconverted 'unresolved' '1,1,A,,0,'",
    ] {
        let text = format!("test t\n  {line}\n");
        assert_eq!(findings(&text), ["line-invalid"], "{line}");
    }
    // The row keeps its quotes, commas, `#`, `=` and spaces: the line holds no comment.
    let text = "test t\n  unconverted param '12,3,Cmd,\"a=1;b=x y\",0,설명 # 끝 ''인용'''\n";
    assert_eq!(
        unconverted(text),
        [(
            UnconvertedReason::Param,
            "12,3,Cmd,\"a=1;b=x y\",0,설명 # 끝 '인용'".to_owned()
        )]
    );
    // A line comment after the raw text is a comment.
    let commented = "test t\n  unconverted timing '1,1,A,,0,' # note\n";
    assert_eq!(
        unconverted(commented),
        [(UnconvertedReason::Timing, "1,1,A,,0,".to_owned())]
    );
}

/// Section 26.1: `unconverted` and the reason are keywords, the row is a text, and together
/// with the comment they cover the code. The slip this catches: the row given another class or
/// the reason left without a token.
#[test]
fn the_tokens_are_two_keywords_and_a_text() {
    let text = "test t\n  unconverted slot '1,1,A,,0,' # c\n";
    let document = document_of(text);
    let script = parse(&document);
    let found: Vec<(&str, TokenClass)> = tokens(&document, &script)
        .into_iter()
        .map(|token| {
            (
                &text[token.range.start..token.range.end],
                token.class,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("test", TokenClass::Keyword),
            ("t", TokenClass::Title),
            ("unconverted", TokenClass::Keyword),
            ("slot", TokenClass::Keyword),
            ("'1,1,A,,0,'", TokenClass::Text),
            ("# c", TokenClass::Comment),
        ]
    );
}

/// Section 25: the standard form puts one space between the three tokens and keeps the row's
/// bytes. The slip this catches: a format that rewrites the quoted row or refuses the line.
#[test]
fn the_standard_form_keeps_the_row() {
    let text = "test t\n   unconverted   timing    '1,1,A,\"x  y\",0,  '\n";
    let document = document_of(text);
    let script = parse(&document);
    let patches = format(&document, &script).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        patched(&document, &patches).as_str(),
        "test t\n  unconverted timing '1,1,A,\"x  y\",0,  '\n"
    );
}

/// The quoting of a CSV row as the raw text of the line: `'` doubled.
fn quoted(row: &str) -> String {
    format!("'{}'", row.replace('\'', "''"))
}

proptest! {
    /// ADR 0056, CSVD-N acceptance 2: the raw text of the line gives back the row byte for
    /// byte, whatever letters a one-line CSV row holds (quotes of both kinds, commas, `#`, `=`,
    /// spaces at both ends, tabs, letters outside ASCII). The slips this catches: a `''` not
    /// read as one quote, a `#` read as a comment, a space trimmed, a tab refused.
    #[test]
    fn the_raw_text_gives_back_every_one_line_row(
        letters in proptest::collection::vec(
            proptest::sample::select(vec!['a', '1', ',', '"', '\'', '#', '=', ';', ' ', '\t', '가', '-', '.']),
            0..48,
        ),
        reason in proptest::sample::select(UnconvertedReason::ALL.to_vec()),
    ) {
        let row: String = letters.into_iter().collect();
        let text = format!("test t\n  step 1\n    unconverted {} {}\n", reason.as_str(), quoted(&row));
        prop_assert_eq!(findings(&text), Vec::<&str>::new());
        prop_assert_eq!(unconverted(&text), vec![(reason, row)]);
    }
}

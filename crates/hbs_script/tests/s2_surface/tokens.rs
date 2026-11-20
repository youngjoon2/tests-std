//! `tokens` (section 26.1): the class of every token of a document written here by hand, and
//! on every file of both corpora that every byte of a typed line's code that is not a space
//! is covered once, that the tokens are in document order without overlap, that a line that
//! is not typed has `Broken` tokens only, and that comments are `Comment` tokens.

use hbs_script::fixtures::{
    S2_DIAG_CASES, TEXT_ERRORS_BOOT, TEXT_ERRORS_CYCLE, document_boot, document_pass,
    document_peer_faults, document_power, document_s1_boot, document_s2_flash, document_s3_cycle,
};
use hbs_script::{NodeKind, Script, Token, TokenClass, parse, tokens};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::support::{line_of, nodes, written};

/// Every class of section 26.1 on one line or another.
const EVERY_CLASS: &str = "\
hbt 1
import 'lib.hbt'
uses supply main needs protection
uses acme.chamber box
# a comment line
group soak
  about Holds the soak
  param level voltage in 1 V .. 15 V = 12 V
  param mode (fast|slow)
  step
    wait $level
test Every class
  id first
  tags smoke
  duts ecu_a
  needs sleep
  on fail stop
  watch never main.output == tripped
  main.set voltage=12V limit=2 A # set
    within 0 s .. 1 s full
      expect main.voltage == 12 V +- 100 mV
      let v = call acme.adc ch=1
  main.acme.ramp 0x10
  start uart.capture as log
  for each level in 9 V, 12 V
    main.set voltage=$level
  uart.send data=hex\"0D0A\" text=\"a b\"
  wait until probe.var name='s' == on timeout 5 s
  tset broken line
    under it
";

/// Line, text and class of every token, in document order.
fn rows(document: &TextDocument, found: &[Token]) -> Vec<(usize, String, TokenClass)> {
    found
        .iter()
        .map(|token| {
            let line = document
                .position(token.range.start)
                .unwrap_or_else(|| panic!("{token:?} starts outside the document"))
                .line;
            (line, written(document, token.range).to_owned(), token.class)
        })
        .collect()
}

#[test]
fn every_token_of_a_document_written_by_hand_has_the_class_of_its_form() {
    use TokenClass::{
        Argument, Broken, Comment, Keyword, Member, Name, Number, Operator, Reference, Role, Text,
        Title, Type, Unit, Word,
    };
    let document = document_lf(EVERY_CLASS);
    let script = parse(&document);
    let typed_lines = nodes(&script)
        .into_iter()
        .filter(|node| !matches!(node.kind, NodeKind::Broken | NodeKind::Uninterpreted))
        .count();
    assert_eq!(typed_lines, 27);
    let expected: Vec<(usize, &str, TokenClass)> = vec![
        (1, "hbt", Keyword),
        (1, "1", Number),
        (2, "import", Keyword),
        (2, "'lib.hbt'", Text),
        (3, "uses", Keyword),
        (3, "supply", Type),
        (3, "main", Role),
        (3, "needs", Keyword),
        (3, "protection", Name),
        (4, "uses", Keyword),
        (4, "acme.chamber", Type),
        (4, "box", Role),
        (5, "# a comment line", Comment),
        (6, "group", Keyword),
        (6, "soak", Member),
        (7, "about", Keyword),
        (7, "Holds the soak", Title),
        (8, "param", Keyword),
        (8, "level", Name),
        (8, "voltage", Type),
        (8, "in", Keyword),
        (8, "1", Number),
        (8, "V", Unit),
        (8, "..", Operator),
        (8, "15", Number),
        (8, "V", Unit),
        (8, "=", Operator),
        (8, "12", Number),
        (8, "V", Unit),
        (9, "param", Keyword),
        (9, "mode", Name),
        (9, "(fast|slow)", Type),
        (10, "step", Keyword),
        (11, "wait", Keyword),
        (11, "$level", Reference),
        (12, "test", Keyword),
        (12, "Every class", Title),
        (13, "id", Keyword),
        (13, "first", Name),
        (14, "tags", Keyword),
        (14, "smoke", Name),
        (15, "duts", Keyword),
        (15, "ecu_a", Name),
        (16, "needs", Keyword),
        (16, "sleep", Name),
        (17, "on", Keyword),
        (17, "fail", Keyword),
        (17, "stop", Keyword),
        (18, "watch", Keyword),
        (18, "never", Keyword),
        (18, "main", Role),
        (18, ".", Operator),
        (18, "output", Member),
        (18, "==", Operator),
        (18, "tripped", Word),
        (19, "main", Role),
        (19, ".", Operator),
        (19, "set", Member),
        (19, "voltage", Argument),
        (19, "=", Operator),
        (19, "12", Number),
        (19, "V", Unit),
        (19, "limit", Argument),
        (19, "=", Operator),
        (19, "2", Number),
        (19, "A", Unit),
        (19, "# set", Comment),
        (20, "within", Keyword),
        (20, "0", Number),
        (20, "s", Unit),
        (20, "..", Operator),
        (20, "1", Number),
        (20, "s", Unit),
        (20, "full", Keyword),
        (21, "expect", Keyword),
        (21, "main", Role),
        (21, ".", Operator),
        (21, "voltage", Member),
        (21, "==", Operator),
        (21, "12", Number),
        (21, "V", Unit),
        (21, "+-", Operator),
        (21, "100", Number),
        (21, "mV", Unit),
        (22, "let", Keyword),
        (22, "v", Name),
        (22, "=", Operator),
        (22, "call", Keyword),
        (22, "acme.adc", Member),
        (22, "ch", Argument),
        (22, "=", Operator),
        (22, "1", Number),
        (23, "main", Role),
        (23, ".", Operator),
        (23, "acme", Member),
        (23, ".", Operator),
        (23, "ramp", Member),
        (23, "0x10", Number),
        (24, "start", Keyword),
        (24, "uart", Role),
        (24, ".", Operator),
        (24, "capture", Member),
        (24, "as", Keyword),
        (24, "log", Name),
        (25, "for", Keyword),
        (25, "each", Keyword),
        (25, "level", Name),
        (25, "in", Keyword),
        (25, "9", Number),
        (25, "V", Unit),
        (25, ",", Operator),
        (25, "12", Number),
        (25, "V", Unit),
        (26, "main", Role),
        (26, ".", Operator),
        (26, "set", Member),
        (26, "voltage", Argument),
        (26, "=", Operator),
        (26, "$level", Reference),
        (27, "uart", Role),
        (27, ".", Operator),
        (27, "send", Member),
        (27, "data", Argument),
        (27, "=", Operator),
        (27, "hex\"0D0A\"", Text),
        (27, "text", Argument),
        (27, "=", Operator),
        (27, "\"a b\"", Text),
        (28, "wait", Keyword),
        (28, "until", Keyword),
        (28, "probe", Role),
        (28, ".", Operator),
        (28, "var", Member),
        (28, "name", Argument),
        (28, "=", Operator),
        (28, "'s'", Text),
        (28, "==", Operator),
        (28, "on", Word),
        (28, "timeout", Keyword),
        (28, "5", Number),
        (28, "s", Unit),
        (29, "tset", Broken),
        (29, "broken", Broken),
        (29, "line", Broken),
        (30, "under", Broken),
        (30, "it", Broken),
    ];
    let expected: Vec<(usize, String, TokenClass)> = expected
        .into_iter()
        .map(|(line, text, class)| (line, text.to_owned(), class))
        .collect();
    assert_eq!(rows(&document, &tokens(&document, &script)), expected);
}

/// The checks of section 26.1 on one document and its script.
pub fn check_tokens(name: &str, document: &TextDocument, script: &Script) {
    let found = tokens(document, script);
    for pair in found.windows(2) {
        assert!(
            pair[0].range.end <= pair[1].range.start,
            "{name}: {pair:?} out of order or overlapping"
        );
    }
    for token in &found {
        assert!(token.range.start < token.range.end, "{name}: {token:?}");
        assert!(
            document.text(token.range).is_some(),
            "{name}: {token:?} is not a range of the document"
        );
    }
    // Every line: the tokens that start on it.
    let on_line = |number: usize| -> Vec<&Token> {
        found
            .iter()
            .filter(|token| {
                document
                    .position(token.range.start)
                    .is_some_and(|position| position.line == number)
            })
            .collect()
    };
    let node_lines: Vec<usize> = nodes(script)
        .into_iter()
        .map(|node| line_of(document, node).number)
        .collect();
    for node in nodes(script) {
        let line = line_of(document, node);
        let here = on_line(line.number);
        let (code, comment): (Vec<&Token>, Vec<&Token>) = here
            .into_iter()
            .partition(|token| token.range.end <= node.range.end);
        // After the code: at most the trailing comment, from its `#` to the end of the line.
        let after = written(
            document,
            hbs_text::ByteRange {
                start: node.range.end,
                end: line.content.end,
            },
        );
        let trailing = after.trim_start_matches(' ');
        match comment.as_slice() {
            [] => assert!(trailing.is_empty(), "{name}: line {}", line.number),
            [only] => {
                assert_eq!(
                    only.class,
                    TokenClass::Comment,
                    "{name}: line {}",
                    line.number
                );
                assert_eq!(written(document, only.range), trailing, "{name}");
            }
            more => panic!("{name}: line {}: {more:?} after the code", line.number),
        }
        for token in &code {
            assert!(node.range.start <= token.range.start, "{name}: {token:?}");
            assert!(token.class != TokenClass::Comment, "{name}: {token:?}");
        }
        let typed = !matches!(node.kind, NodeKind::Broken | NodeKind::Uninterpreted);
        if typed {
            // Every byte of the code that is not a space is in exactly one token.
            let text = written(document, node.range);
            for (offset, letter) in text.char_indices() {
                let at = node.range.start + offset;
                let holding = code
                    .iter()
                    .filter(|token| token.range.start <= at && at < token.range.end)
                    .count();
                let once = if letter == ' ' {
                    holding <= 1
                } else {
                    holding == 1
                };
                assert!(
                    once,
                    "{name}: line {}: byte {at} ({letter:?}) is in {holding} tokens",
                    line.number
                );
            }
            for token in &code {
                assert!(token.class != TokenClass::Broken, "{name}: {token:?}");
            }
        } else {
            // One `Broken` token per token of the code, cut at the spaces outside quotes.
            for token in &code {
                assert_eq!(token.class, TokenClass::Broken, "{name}: {token:?}");
            }
        }
    }
    // A comment line is one `Comment` token from its `#`; a blank line has none.
    for line in document.lines() {
        if node_lines.contains(&line.number) {
            continue;
        }
        let content = written(document, line.content);
        let rest = content.trim_start_matches([' ', '\t']);
        let here = on_line(line.number);
        if rest.is_empty() {
            assert!(here.is_empty(), "{name}: blank line {}", line.number);
        } else {
            assert_eq!(here.len(), 1, "{name}: comment line {}", line.number);
            assert_eq!(here[0].class, TokenClass::Comment, "{name}");
            assert_eq!(written(document, here[0].range), rest, "{name}");
        }
    }
}

#[test]
fn every_file_of_both_corpora_has_its_code_covered_once_by_its_tokens() {
    let mut cases: Vec<(String, TextDocument)> = vec![
        ("s1_boot".to_owned(), document_s1_boot()),
        ("s2_flash".to_owned(), document_s2_flash()),
        ("s3_cycle".to_owned(), document_s3_cycle()),
        ("boot".to_owned(), document_boot()),
        ("power".to_owned(), document_power()),
        ("pass".to_owned(), document_pass()),
        ("peer_faults".to_owned(), document_peer_faults()),
        ("errors/boot".to_owned(), document_lf(TEXT_ERRORS_BOOT)),
        ("errors/cycle".to_owned(), document_lf(TEXT_ERRORS_CYCLE)),
        ("every_class".to_owned(), document_lf(EVERY_CLASS)),
    ];
    for case in S2_DIAG_CASES {
        cases.push((case.name.to_owned(), document_lf(case.text)));
    }
    for (name, document) in cases {
        check_tokens(&name, &document, &parse(&document));
    }
}

/// A line that is not typed has one `Broken` token per token of its code, quotes held
/// together, and its trailing comment is a `Comment`.
#[test]
fn a_line_that_is_not_typed_has_broken_tokens_and_its_comment() {
    let document = document_lf("tset \"a b\" c # note\n  held line\n");
    let script = parse(&document);
    let found: Vec<(String, TokenClass)> = tokens(&document, &script)
        .iter()
        .map(|token| (written(&document, token.range).to_owned(), token.class))
        .collect();
    let expected = [
        ("tset", TokenClass::Broken),
        ("\"a b\"", TokenClass::Broken),
        ("c", TokenClass::Broken),
        ("# note", TokenClass::Comment),
        ("held", TokenClass::Broken),
        ("line", TokenClass::Broken),
    ];
    let expected: Vec<(String, TokenClass)> = expected
        .into_iter()
        .map(|(text, class)| (text.to_owned(), class))
        .collect();
    assert_eq!(found, expected);
}

/// A title keeps the `#`, the spaces and the letters after its keyword: a title line has no
/// comment.
#[test]
fn a_title_is_one_token_to_the_end_of_its_line() {
    let document = document_lf("test Boot # not a comment  \n  step\n    main.on\n");
    let script = parse(&document);
    let found: Vec<(String, TokenClass)> = tokens(&document, &script)
        .iter()
        .map(|token| (written(&document, token.range).to_owned(), token.class))
        .collect();
    let expected = [
        ("test", TokenClass::Keyword),
        ("Boot # not a comment  ", TokenClass::Title),
        ("step", TokenClass::Keyword),
        ("main", TokenClass::Role),
        (".", TokenClass::Operator),
        ("on", TokenClass::Member),
    ];
    let expected: Vec<(String, TokenClass)> = expected
        .into_iter()
        .map(|(text, class)| (text.to_owned(), class))
        .collect();
    assert_eq!(found, expected);
}

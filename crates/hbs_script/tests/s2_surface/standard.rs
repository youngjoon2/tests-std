//! Section 25 (plan annex A 3.7 item 5): the standard form. Every pair of the corpus
//! (`FMT_CASES`) is the bytes `format` gives, the result gives no patch again and reads as the
//! same script, and the rules of the section are held one by one on small documents. The
//! property over generated trees printed with random spacing is in `properties::trees`.

use hbs_script::fixtures::{
    FMT_CASES, TEXT_ARGS_AND_IN_LINES, TEXT_BOOT, TEXT_FULL_BOM_CRLF, TEXT_POWER, TEXT_S1_BOOT,
    TEXT_S2_FLASH, TEXT_S3_CYCLE,
};
use hbs_script::{FormatRefusal, format, parse};
use hbs_text::Patch;

use crate::support::{document_of, patched, without_places};

/// The text `format` gives for `text`, after checking what the section promises of it: no
/// patch on the result, the same script, no new finding.
fn formatted(text: &str) -> String {
    let document = document_of(text);
    let script = parse(&document);
    let patches = format(&document, &script)
        .unwrap_or_else(|refusal| panic!("{refusal:?}: {:?}", script.diagnostics));
    let after = patched(&document, &patches);
    let again = parse(&after);
    assert_eq!(format(&after, &again), Ok(Vec::new()), "{}", after.as_str());
    assert_eq!(without_places(&again), without_places(&script));
    let kinds = |diagnostics: &[hbs_schema::Diagnostic]| -> Vec<&str> {
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.kind.0)
            .collect()
    };
    assert_eq!(kinds(&again.diagnostics), kinds(&script.diagnostics));
    after.as_str().to_owned()
}

/// Every pair of `FMT_CASES`: `format` gives the second file, `standard` gives no patch, and
/// `refused` is refused whole.
#[test]
fn every_format_case_gives_its_formatted_file() {
    for case in FMT_CASES {
        let document = document_of(case.text);
        let script = parse(&document);
        match case.formatted {
            Some(expected) => {
                assert_eq!(formatted(case.text), expected, "{}", case.name);
            }
            None => {
                assert_eq!(
                    format(&document, &script),
                    Err(FormatRefusal::HasErrors),
                    "{}",
                    case.name
                );
            }
        }
    }
    let standard = FMT_CASES
        .iter()
        .find(|case| case.name == "standard")
        .unwrap();
    let document = document_of(standard.text);
    assert_eq!(format(&document, &parse(&document)), Ok(Vec::new()));
}

/// `comments`: the space run before a trailing comment stays; the patch rewrites the code only.
#[test]
fn a_trailing_comment_keeps_its_space_run() {
    let case = FMT_CASES
        .iter()
        .find(|case| case.name == "comments")
        .unwrap();
    let document = document_of(case.text);
    let patches = format(&document, &parse(&document)).unwrap();
    assert_eq!(patches.len(), 1);
    assert_eq!(
        document.text(patches[0].range),
        Some("main.set voltage = 12V")
    );
    assert_eq!(patches[0].text, "main.set voltage=12V");
}

/// The scenarios and the example of contract 22 are written in the standard form.
#[test]
fn the_corpus_files_are_in_the_standard_form() {
    for text in [
        TEXT_S1_BOOT,
        TEXT_S2_FLASH,
        TEXT_S3_CYCLE,
        TEXT_BOOT,
        TEXT_POWER,
        TEXT_FULL_BOM_CRLF,
        TEXT_ARGS_AND_IN_LINES,
    ] {
        let document = document_of(text);
        assert_eq!(
            format(&document, &parse(&document)),
            Ok(Vec::new()),
            "{text}"
        );
    }
}

/// A document with a byte order mark and CRLF endings keeps both: the S3 byte case, indented by
/// four and spaced out, comes back as it was.
#[test]
fn the_mark_and_the_crlf_endings_stay() {
    let spaced: String = TEXT_FULL_BOM_CRLF
        .split_inclusive('\n')
        .map(|line| {
            let body = line.trim_start_matches([' ', '\u{feff}']);
            let mark = if line.starts_with('\u{feff}') {
                "\u{feff}"
            } else {
                ""
            };
            let width = line.len() - mark.len() - body.len();
            let body = body
                .replacen("voltage=", "voltage = ", 1)
                .replacen("10 ms ..", "10ms  ..", 1)
                .replacen("psu=main", "psu =main", 1);
            format!("{mark}{}{body}", " ".repeat(width * 2))
        })
        .collect();
    assert_ne!(spaced, TEXT_FULL_BOM_CRLF);
    assert_eq!(formatted(&spaced), TEXT_FULL_BOM_CRLF);
}

/// Quantities: joined in argument values (the leading value too), spaced everywhere else.
#[test]
fn argument_values_are_joined_and_other_quantities_spaced() {
    assert_eq!(
        formatted(
            "\
group g
  param limit current in 0.1A .. 3A = 2A
  main.set 12 V  voltage = 12 V  limit =2 A
  call power_up 1 V psu = main
  start bus.log rate = 1 kHz  as  trace
  wait   100ms
  repeat  3
    main.on
  for each v in 9V,12 V ,  16V
    in 1V,2V
    main.set voltage=$v
      within 0ms .. 3s   full
        expect probe.read32 addr = 0x4 mask=0xF0 == 0x30
        expect main.current in 0.1A .. 0.5A for 200ms
  let x = main.voltage  rate = 1 kHz
  wait until main.voltage >= 11.5V timeout 5s
  expect call acme.adc ch = 1 V in 1V .. 2V
  main.set voltage=12V +- 1 V
"
        ),
        "\
group g
  param limit current in 0.1 A .. 3 A = 2 A
  main.set 12V voltage=12V limit=2A
  call power_up 1V psu=main
  start bus.log rate=1kHz as trace
  wait 100 ms
  repeat 3
    main.on
  for each v in 9 V, 12 V, 16 V
    in 1 V, 2 V
    main.set voltage=$v
      within 0 ms .. 3 s full
        expect probe.read32 addr=0x4 mask=0xF0 == 0x30
        expect main.current in 0.1 A .. 0.5 A for 200 ms
  let x = main.voltage rate=1kHz
  wait until main.voltage >= 11.5 V timeout 5 s
  expect call acme.adc ch=1V in 1 V .. 2 V
  main.set voltage=12V +- 1V
"
    );
}

/// The spelling of numbers, quoted text, references and bytes stays; the heads of other lines
/// get one space between their words.
#[test]
fn spellings_stay_and_words_get_one_space() {
    assert_eq!(
        formatted(
            "\
hbt  1
uses   acme.chamber  box   needs a  b
import  'it''s.hbt'
test t
  tags  a   b
  on  fail   continue
  watch  never  uart.line   contains  \"PANIC  now\"
  main.set   x=+12.50V  y=0b1_0  z=hex\"DE AD\"  w=$dut.var.x
  main.on
    a=  1
  stop   trace
"
        ),
        "\
hbt 1
uses acme.chamber box needs a b
import 'it''s.hbt'
test t
  tags a b
  on fail continue
  watch never uart.line contains \"PANIC  now\"
  main.set x=+12.50V y=0b1_0 z=hex\"DE AD\" w=$dut.var.x
  main.on
    a=1
  stop trace
"
    );
}

/// Not touched: titles and the spaces after their keyword, blank lines that hold spaces,
/// trailing spaces after the code, a comment line whose indentation is not a multiple of the
/// unit, the final line without an ending.
#[test]
fn titles_blank_lines_trailing_spaces_and_the_open_end_stay() {
    let text = "test   Two  spaces  \n    about   x\n    \n   # three\n    main.on   \n    step\n        main.off";
    assert_eq!(
        formatted(text),
        "test   Two  spaces  \n  about   x\n    \n   # three\n  main.on   \n  step\n    main.off"
    );
}

/// A comment line at a multiple of the unit goes to its level; one with a tab stays.
#[test]
fn comment_lines_at_a_multiple_of_the_unit_are_reindented() {
    assert_eq!(
        formatted("test t\n   main.on\n      # six\n         # nine\n\t# tab\n   main.off\n"),
        "test t\n  main.on\n    # six\n      # nine\n\t# tab\n  main.off\n"
    );
}

/// A quantity keeps its spacing where the standard spelling reads as another value: a joined
/// `0 x1` would be a hex number and `3 full` keeps `full` as the word of the line.
#[test]
fn a_quantity_keeps_its_spacing_where_the_standard_one_reads_otherwise() {
    assert_eq!(
        formatted("test t\n  main.set limit=0 x1  rate=1 _5\n  within 3full\n    expect main.on\n"),
        "test t\n  main.set limit=0 x1 rate=1 _5\n  within 3full\n    expect main.on\n"
    );
}

/// A warning does not refuse; an error of the syntax or the structure layer does, whole.
#[test]
fn only_errors_refuse() {
    let warned = "test t\n  ign.close\n  within  3 s\n    expect main.on\n";
    assert_eq!(
        formatted(warned),
        "test t\n  ign.close\n  within 3 s\n    expect main.on\n"
    );
    for text in [
        "test t\n  main.on\n  main.set =\n",
        "test t\n  always main.on\n",
        "test t\n\tmain.on\n",
        "test t\n  ign.close\n    within 1 s\n",
    ] {
        let document = document_of(text);
        let script = parse(&document);
        assert_eq!(
            format(&document, &script),
            Err(FormatRefusal::HasErrors),
            "{text}"
        );
    }
}

/// One patch per changed part, in document order, none on a line already in the standard form.
#[test]
fn the_patches_are_the_changed_parts_in_order() {
    let text = "test t\n    main.on\n  \n    main.set   x=1\n";
    let document = document_of(text);
    let patches = format(&document, &parse(&document)).unwrap();
    let parts: Vec<(&str, &str)> = patches
        .iter()
        .map(|patch: &Patch| {
            (
                document.text(patch.range).unwrap_or_default(),
                patch.text.as_str(),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            ("    ", "  "),
            ("    ", "  "),
            ("main.set   x=1", "main.set x=1")
        ]
    );
    let starts: Vec<usize> = patches.iter().map(|patch| patch.range.start).collect();
    let mut sorted = starts.clone();
    sorted.sort_unstable();
    assert_eq!(starts, sorted);
}

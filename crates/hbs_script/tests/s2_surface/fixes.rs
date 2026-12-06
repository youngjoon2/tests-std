//! Section 24 (plan annex A 3.7 item 5): the quick fixes. Every pair of the corpus
//! (`FIX_CASES`) is the bytes the fix of its one finding gives, and the rules of the table are
//! held one by one on small documents: which bytes change, which stay, and when there is no
//! fix.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_script::fixtures::FIX_CASES;
use hbs_script::{FixRefusal, Script, parse, quick_fix};
use hbs_text::fixtures::document_lf;
use hbs_text::{Patch, TextDocument};

use crate::support::{document_of, patched, range};

/// The one finding of a kind in a script.
fn the_finding<'s>(script: &'s Script, kind: &str) -> &'s Diagnostic {
    let found: Vec<&Diagnostic> = script
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 == kind)
        .collect();
    assert_eq!(found.len(), 1, "{kind}: {:?}", script.diagnostics);
    found[0]
}

/// The text the fix of the one finding of `kind` gives.
fn fixed(text: &str, kind: &str) -> String {
    let document = document_of(text);
    let script = parse(&document);
    let patches = quick_fix(&document, &script, the_finding(&script, kind))
        .unwrap_or_else(|refusal| panic!("{kind}: {refusal:?}"));
    patched(&document, &patches).as_str().to_owned()
}

/// Every pair of `FIX_CASES`: the first file has one finding of its kind; the patches of its
/// fix give the second file byte for byte, and that file has no finding of the kind.
#[test]
fn every_fix_case_gives_its_fixed_file() {
    for case in FIX_CASES {
        let kind = case.name.replace('_', "-");
        let document = document_lf(case.text);
        let script = parse(&document);
        let finding = the_finding(&script, &kind);
        let patches = quick_fix(&document, &script, finding)
            .unwrap_or_else(|refusal| panic!("{}: {refusal:?}", case.name));
        let after = patched(&document, &patches);
        assert_eq!(after.as_str(), case.fixed, "{}", case.name);
        let again = parse(&after);
        assert!(
            again.diagnostics.iter().all(|found| found.kind.0 != kind),
            "{}: {:?}",
            case.name,
            again.diagnostics
        );
    }
}

/// The patches change only the letters the table names: each tab of a line head, each letter
/// outside quotes, the unit, the head of each line of the window.
#[test]
fn the_patches_of_the_corpus_cases_cover_only_the_letters_they_change() {
    let patches = |name: &str| -> (TextDocument, Vec<Patch>) {
        let case = FIX_CASES
            .iter()
            .find(|case| case.name == name)
            .unwrap_or_else(|| panic!("{name}"));
        let document = document_lf(case.text);
        let script = parse(&document);
        let finding = the_finding(&script, &name.replace('_', "-")).clone();
        let patches = quick_fix(&document, &script, &finding).unwrap();
        (document, patches)
    };
    let (document, tabs) = patches("tab_in_indent");
    // One tab on lines 4 and 5, two on line 6, three on line 7.
    assert_eq!(tabs.len(), 7);
    for patch in &tabs {
        assert_eq!(document.text(patch.range), Some("\t"));
        assert_eq!(patch.text, "  ");
    }
    let (document, window) = patches("window_not_attached");
    let heads: Vec<usize> = window
        .iter()
        .map(|patch| {
            assert_eq!(patch.range.start, patch.range.end);
            assert_eq!(patch.text, "  ");
            document
                .lines()
                .iter()
                .find(|line| line.content.start == patch.range.start)
                .map(|line| line.number)
                .unwrap()
        })
        .collect();
    assert_eq!(heads, [6, 7]);
    let (document, unit) = patches("unit_not_ascii");
    assert_eq!(unit.len(), 1);
    assert_eq!(document.text(unit[0].range), Some("\u{b5}A"));
    assert_eq!(unit[0].text, "uA");
}

/// `tab-in-indent`: a tab is one unit of the file, two spaces when the file has none; every
/// line head of the file is fixed, comment lines too.
#[test]
fn a_tab_at_a_line_head_becomes_one_unit_of_the_file() {
    assert_eq!(
        fixed("test t\n\tmain.on\n\t# note\n", "tab-in-indent"),
        "test t\n  main.on\n  # note\n"
    );
    assert_eq!(
        fixed(
            "test t\n    main.off\n\tmain.on\n\t\t# deeper\n",
            "tab-in-indent"
        ),
        "test t\n    main.off\n    main.on\n        # deeper\n"
    );
}

/// `tab-in-line`, `space-not-ascii` and `quote-not-ascii` change the letters of the line
/// outside quoted stretches, outside its title and outside its comment.
#[test]
fn letters_inside_quotes_and_comments_stay() {
    assert_eq!(
        fixed("test t\n  uart.send\ttext=\"a\tb\" # c\td\n", "tab-in-line"),
        "test t\n  uart.send text=\"a\tb\" # c\td\n"
    );
    assert_eq!(
        fixed(
            "test t\n  uart.send\u{a0}text='a\u{3000}b'\u{3000}x=1 # \u{a0}\n",
            "space-not-ascii"
        ),
        "test t\n  uart.send text='a\u{3000}b' x=1 # \u{a0}\n"
    );
    assert_eq!(
        fixed(
            "test t\n  uart.send text=\u{201c}BOOT\u{201d} raw=\u{2018}x\u{2019} y=\"\u{201c}q\u{201d}\"\n",
            "quote-not-ascii"
        ),
        "test t\n  uart.send text=\"BOOT\" raw='x' y=\"\u{201c}q\u{201d}\"\n"
    );
}

/// FR-FNA-30 (a): a pair of curly quotes changes together even when a `#` stands between
/// them: the line is read as if the curly quotes were ASCII ones, so the `#` is a letter of
/// the quoted stretch. Before, the `#` started a comment on the line as it was, and only the
/// opening quote changed (`text="BOOT # OK”`, broken again).
#[test]
fn a_pair_of_curly_quotes_around_a_mark_changes_together() {
    let text = "test t\n  uart.send_line text=\u{201c}BOOT # OK\u{201d}\n";
    let after = fixed(text, "quote-not-ascii");
    assert_eq!(after, "test t\n  uart.send_line text=\"BOOT # OK\"\n");
    assert!(parse(&document_of(&after)).diagnostics.is_empty());
    // Single curly quotes, an escaped quote inside a stretch a curly quote opened, and a
    // comment after the pair.
    assert_eq!(
        fixed(
            "test t\n  uart.send text=\u{2018}a # b\u{2019} x=\u{201c}c\\\"d\u{201d} # \u{201c}e\n",
            "quote-not-ascii"
        ),
        "test t\n  uart.send text='a # b' x=\"c\\\"d\" # \u{201c}e\n"
    );
}

/// FR-FNA-30 (b): the unit letters the input methods give, the squared units (`㎃`, `㎷`,
/// `㎳`, `㎑`), `°C`, the Kelvin sign and the full-width letters, are spelled in ASCII.
/// Before, only five letters had a fix and these were `NoFix`.
#[test]
fn the_unit_letters_of_the_input_methods_are_spelled_in_ascii() {
    for (written, ascii) in [
        ("5\u{3383}", "5mA"),
        ("5\u{3382}", "5uA"),
        ("12\u{33b7}", "12mV"),
        ("12\u{33b6}", "12uV"),
        ("12\u{33b8}", "12kV"),
        ("3\u{33b3}", "3ms"),
        ("3\u{33b2}", "3us"),
        ("3\u{33b1}", "3ns"),
        ("8\u{3390}", "8Hz"),
        ("8\u{3391}", "8kHz"),
        ("8\u{3392}", "8MHz"),
        ("8\u{3393}", "8GHz"),
        ("2\u{33bd}", "2mW"),
        ("2\u{33be}", "2kW"),
        ("10\u{33c0}", "10kohm"),
        ("10\u{33c1}", "10Mohm"),
        ("4\u{3386}", "4MB"),
        ("25\u{b0}C", "25degC"),
        ("300\u{212a}", "300K"),
        ("12\u{ff4d}\u{ff36}", "12mV"),
        ("5\u{ff05}", "5%"),
    ] {
        let text = format!("test t\n  main.set x={written}\n");
        assert_eq!(
            fixed(&text, "unit-not-ascii"),
            format!("test t\n  main.set x={ascii}\n"),
            "{written}"
        );
    }
    // `°` alone or before another letter, and a squared unit the product table does not
    // spell (`㎹`, MV), have no fix.
    for written in ["25\u{b0}F", "25\u{b0}", "1\u{33b9}"] {
        let document = document_lf(&format!("test t\n  main.set x={written}\n"));
        let script = parse(&document);
        let finding = the_finding(&script, "unit-not-ascii");
        assert_eq!(
            quick_fix(&document, &script, finding),
            Err(FixRefusal::NoFix),
            "{written}"
        );
    }
}

/// `unit-not-ascii`: the five letters of the table, and no fix for any other.
#[test]
fn a_unit_is_spelled_in_ascii_or_has_no_fix() {
    for (written, ascii) in [
        ("500\u{b5}A", "500uA"),
        ("2\u{3bc}s", "2us"),
        ("10k\u{2126}", "10kohm"),
        ("10k\u{3a9}", "10kohm"),
        ("20\u{2103}", "20degC"),
    ] {
        let text = format!("test t\n  main.set x={written}\n");
        assert_eq!(
            fixed(&text, "unit-not-ascii"),
            format!("test t\n  main.set x={ascii}\n"),
            "{written}"
        );
    }
    let document = document_lf("test t\n  main.set x=5k\u{20ac}\n");
    let script = parse(&document);
    let finding = the_finding(&script, "unit-not-ascii");
    assert_eq!(
        quick_fix(&document, &script, finding),
        Err(FixRefusal::NoFix)
    );
}

/// `window-not-attached`: the window and every line of its subtree that is not blank move one
/// unit deeper, comment lines in it too.
#[test]
fn a_window_moves_one_level_deeper_with_its_lines() {
    assert_eq!(
        fixed(
            "test t\n  ign.close\n  within 3 s\n    # banner\n\n    expect uart.line contains \"OK\"\n  main.off\n",
            "window-not-attached"
        ),
        "test t\n  ign.close\n    within 3 s\n      # banner\n\n      expect uart.line contains \"OK\"\n  main.off\n"
    );
}

/// A kind without a fix is `NoFix`; a diagnostic that is not one of the script is
/// `NotOfThisDocument`, also when its kind has a fix.
#[test]
fn a_finding_without_a_fix_and_a_finding_of_another_script_are_refused() {
    let document = document_lf("test t\n  main.on\n  nonsense\n");
    let script = parse(&document);
    let finding = the_finding(&script, "unknown-keyword");
    assert_eq!(
        quick_fix(&document, &script, finding),
        Err(FixRefusal::NoFix)
    );
    let mut elsewhere = finding.clone();
    elsewhere.range = range(finding.range.start + 1, finding.range.end);
    assert_eq!(
        quick_fix(&document, &script, &elsewhere),
        Err(FixRefusal::NotOfThisDocument)
    );
    let tab = Diagnostic::paired(
        Severity::Error,
        Layer::Syntax,
        DiagnosticKind("tab-in-line"),
        range(9, 10),
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::None,
    );
    assert_eq!(
        quick_fix(&document, &script, &tab),
        Err(FixRefusal::NotOfThisDocument)
    );
}

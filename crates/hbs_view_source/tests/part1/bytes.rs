//! The byte cases of the case list (`hbs_view_source.md` 8, "바이트"; S2-CG plan 1.2 wave 1,
//! ACC-2.10). Each case writes its bytes at the harness's path (a Hangul folder, a file name
//! with a space), opens them through the real `Documents`, sends its keys, saves, reads the
//! file back and compares it with bytes written by hand. Every text is indented by two spaces,
//! the width the view gives the widget in part 1 (3.1 item 3). A line move is asserted by its
//! bytes only (plan G-16).
//!
//! Each key script runs over six texts: LF, CRLF, mixed endings, a byte order mark, no final
//! line break, Hangul. Then a few scripts run over the documents of `hbs_workspace`: a byte
//! order mark with CRLF, mixed endings without a final line break, and the oddities of TS-3 (a
//! tab at a line head, a full-width space and curly quotes, merge-conflict marks, a broken
//! line, comment lines).

use std::path::Path;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, FILE_NAMES,
};

use super::{held_by_service, keys, open_focused, shown};

/// One case: the bytes written, the clipboard text before the keys, the keys, the bytes saved
/// and the clipboard text after them (`None`: not looked at).
struct Case {
    name: &'static str,
    initial: &'static [u8],
    clipboard: Option<&'static str>,
    script: &'static str,
    saved: &'static [u8],
    copied: Option<&'static str>,
}

/// LF only and a final line break.
const LF: &str = "test t\n  a.on\n  b.off\n";
/// CRLF only.
const CRLF: &str = "test t\r\n  a.on\r\n  b.off\r\n";
/// CRLF, LF, CRLF.
const MIXED: &str = "test t\r\n  a.on\n  b.off\r\n";
/// A byte order mark, then LF.
const BOM: &str = "\u{feff}test t\n  a.on\n  b.off\n";
/// LF, and no line break after the last line.
const NO_FINAL: &str = "test t\n  a.on\n  b.off";
/// Hangul on every line, LF.
const HANGUL: &str = "test 전원\n  가.켜기\n  나.끄기\n";

/// Lines 1 and 2 selected (a selection over two lines), then `tab`: both indented.
const INDENT: &str = "down shift-down shift-end tab";
/// `tab` with no selection at the end of line 2: spaces up to the next multiple of two scalars.
const TAB: &str = "down down end tab";
/// Lines 1 and 2 selected, then `shift-tab`: both outdented.
const OUTDENT: &str = "down shift-down shift-end shift-tab";
/// Line 1 with its line break cut.
const CUT: &str = "down shift-down ctrl-x";
/// Lines 1 and 2 copied and pasted at the end of the text.
const COPY: &str = "down shift-down shift-down ctrl-c ctrl-end ctrl-v";
/// A clipboard text with CRLF and a lone CR, pasted at the start of line 1.
const PASTE_CRLF: &str = "down ctrl-v";
const CRLF_CLIPBOARD: &str = "x\r.on\r\ny.off\r\n";
/// A clipboard text with LF, pasted at the start of the text.
const PASTE_LF: &str = "ctrl-v";
const LF_CLIPBOARD: &str = "x.on\ny.off\n";
/// Lines 1 and 2 selected and commented.
const COMMENT: &str = "down shift-down shift-end ctrl-/";
/// Lines 1 and 2 commented and uncommented.
const COMMENT_TWICE: &str = "down shift-down shift-end ctrl-/ ctrl-/";
/// Line 1 moved down.
const MOVE_DOWN: &str = "down alt-down";
/// Lines 1 and 2 selected and moved up.
const MOVE_UP: &str = "down shift-down shift-end alt-up";
/// Line 2 duplicated below.
const DUPLICATE: &str = "down down shift-alt-down";
/// Line 1 indented by `tab`, line 2 commented, the comment undone.
const UNDO: &str = "down tab down ctrl-/ ctrl-z";
/// The same, both steps undone and both redone (`ctrl-y`, `ctrl-shift-z`).
const REDO: &str = "down tab down ctrl-/ ctrl-z ctrl-z ctrl-y ctrl-shift-z";

const fn case(
    name: &'static str,
    initial: &'static str,
    script: &'static str,
    saved: &'static str,
) -> Case {
    Case {
        name,
        initial: initial.as_bytes(),
        clipboard: None,
        script,
        saved: saved.as_bytes(),
        copied: None,
    }
}

const fn with_clipboard(
    name: &'static str,
    initial: &'static str,
    clipboard: &'static str,
    script: &'static str,
    saved: &'static str,
) -> Case {
    Case {
        clipboard: Some(clipboard),
        ..case(name, initial, script, saved)
    }
}

const fn copying(
    name: &'static str,
    initial: &'static str,
    script: &'static str,
    saved: &'static str,
    copied: &'static str,
) -> Case {
    Case {
        copied: Some(copied),
        ..case(name, initial, script, saved)
    }
}

const fn fixture(
    name: &'static str,
    initial: &'static [u8],
    script: &'static str,
    saved: &'static str,
) -> Case {
    Case {
        name,
        initial,
        clipboard: None,
        script,
        saved: saved.as_bytes(),
        copied: None,
    }
}

/// The key scripts over the six texts.
const SCRIPTS: &[Case] = &[
    case("indent lf", LF, INDENT, "test t\n    a.on\n    b.off\n"),
    case(
        "indent crlf",
        CRLF,
        INDENT,
        "test t\r\n    a.on\r\n    b.off\r\n",
    ),
    case(
        "indent mixed",
        MIXED,
        INDENT,
        "test t\r\n    a.on\n    b.off\r\n",
    ),
    case(
        "indent bom",
        BOM,
        INDENT,
        "\u{feff}test t\n    a.on\n    b.off\n",
    ),
    case(
        "indent no final",
        NO_FINAL,
        INDENT,
        "test t\n    a.on\n    b.off",
    ),
    case(
        "indent hangul",
        HANGUL,
        INDENT,
        "test 전원\n    가.켜기\n    나.끄기\n",
    ),
    case("tab lf", LF, TAB, "test t\n  a.on\n  b.off \n"),
    case("tab crlf", CRLF, TAB, "test t\r\n  a.on\r\n  b.off \r\n"),
    case("tab mixed", MIXED, TAB, "test t\r\n  a.on\n  b.off \r\n"),
    case("tab bom", BOM, TAB, "\u{feff}test t\n  a.on\n  b.off \n"),
    case("tab no final", NO_FINAL, TAB, "test t\n  a.on\n  b.off "),
    case(
        "tab hangul",
        HANGUL,
        TAB,
        "test 전원\n  가.켜기\n  나.끄기  \n",
    ),
    case("outdent lf", LF, OUTDENT, "test t\na.on\nb.off\n"),
    case("outdent crlf", CRLF, OUTDENT, "test t\r\na.on\r\nb.off\r\n"),
    case("outdent mixed", MIXED, OUTDENT, "test t\r\na.on\nb.off\r\n"),
    case("outdent bom", BOM, OUTDENT, "\u{feff}test t\na.on\nb.off\n"),
    case("outdent no final", NO_FINAL, OUTDENT, "test t\na.on\nb.off"),
    case(
        "outdent hangul",
        HANGUL,
        OUTDENT,
        "test 전원\n가.켜기\n나.끄기\n",
    ),
    copying("cut lf", LF, CUT, "test t\n  b.off\n", "  a.on\n"),
    copying("cut crlf", CRLF, CUT, "test t\r\n  b.off\r\n", "  a.on\r\n"),
    copying("cut mixed", MIXED, CUT, "test t\r\n  b.off\r\n", "  a.on\n"),
    copying("cut bom", BOM, CUT, "\u{feff}test t\n  b.off\n", "  a.on\n"),
    copying("cut no final", NO_FINAL, CUT, "test t\n  b.off", "  a.on\n"),
    copying(
        "cut hangul",
        HANGUL,
        CUT,
        "test 전원\n  나.끄기\n",
        "  가.켜기\n",
    ),
    copying(
        "copy lf",
        LF,
        COPY,
        "test t\n  a.on\n  b.off\n  a.on\n  b.off\n",
        "  a.on\n  b.off\n",
    ),
    copying(
        "copy crlf",
        CRLF,
        COPY,
        "test t\r\n  a.on\r\n  b.off\r\n  a.on\r\n  b.off\r\n",
        "  a.on\r\n  b.off\r\n",
    ),
    copying(
        "copy mixed",
        MIXED,
        COPY,
        "test t\r\n  a.on\n  b.off\r\n  a.on\r\n  b.off\r\n",
        "  a.on\n  b.off\r\n",
    ),
    copying(
        "copy bom",
        BOM,
        COPY,
        "\u{feff}test t\n  a.on\n  b.off\n  a.on\n  b.off\n",
        "  a.on\n  b.off\n",
    ),
    copying(
        "copy no final",
        NO_FINAL,
        COPY,
        "test t\n  a.on\n  b.off  a.on\n  b.off",
        "  a.on\n  b.off",
    ),
    copying(
        "copy hangul",
        HANGUL,
        COPY,
        "test 전원\n  가.켜기\n  나.끄기\n  가.켜기\n  나.끄기\n",
        "  가.켜기\n  나.끄기\n",
    ),
    with_clipboard(
        "paste crlf into lf",
        LF,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "test t\nx\r.on\ny.off\n  a.on\n  b.off\n",
    ),
    with_clipboard(
        "paste crlf into crlf",
        CRLF,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "test t\r\nx\r.on\r\ny.off\r\n  a.on\r\n  b.off\r\n",
    ),
    with_clipboard(
        "paste crlf into mixed",
        MIXED,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "test t\r\nx\r.on\ny.off\n  a.on\n  b.off\r\n",
    ),
    with_clipboard(
        "paste crlf into bom",
        BOM,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "\u{feff}test t\nx\r.on\ny.off\n  a.on\n  b.off\n",
    ),
    with_clipboard(
        "paste crlf into no final",
        NO_FINAL,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "test t\nx\r.on\ny.off\n  a.on\n  b.off",
    ),
    with_clipboard(
        "paste crlf into hangul",
        HANGUL,
        CRLF_CLIPBOARD,
        PASTE_CRLF,
        "test 전원\nx\r.on\ny.off\n  가.켜기\n  나.끄기\n",
    ),
    with_clipboard(
        "paste lf into lf",
        LF,
        LF_CLIPBOARD,
        PASTE_LF,
        "x.on\ny.off\ntest t\n  a.on\n  b.off\n",
    ),
    with_clipboard(
        "paste lf into crlf",
        CRLF,
        LF_CLIPBOARD,
        PASTE_LF,
        "x.on\r\ny.off\r\ntest t\r\n  a.on\r\n  b.off\r\n",
    ),
    with_clipboard(
        "paste lf into mixed",
        MIXED,
        LF_CLIPBOARD,
        PASTE_LF,
        "x.on\r\ny.off\r\ntest t\r\n  a.on\n  b.off\r\n",
    ),
    with_clipboard(
        "paste lf into bom",
        BOM,
        LF_CLIPBOARD,
        PASTE_LF,
        "\u{feff}x.on\ny.off\ntest t\n  a.on\n  b.off\n",
    ),
    with_clipboard(
        "paste lf into no final",
        NO_FINAL,
        LF_CLIPBOARD,
        PASTE_LF,
        "x.on\ny.off\ntest t\n  a.on\n  b.off",
    ),
    with_clipboard(
        "paste lf into hangul",
        HANGUL,
        LF_CLIPBOARD,
        PASTE_LF,
        "x.on\ny.off\ntest 전원\n  가.켜기\n  나.끄기\n",
    ),
    case("comment lf", LF, COMMENT, "test t\n  # a.on\n  # b.off\n"),
    case(
        "comment crlf",
        CRLF,
        COMMENT,
        "test t\r\n  # a.on\r\n  # b.off\r\n",
    ),
    case(
        "comment mixed",
        MIXED,
        COMMENT,
        "test t\r\n  # a.on\n  # b.off\r\n",
    ),
    case(
        "comment bom",
        BOM,
        COMMENT,
        "\u{feff}test t\n  # a.on\n  # b.off\n",
    ),
    case(
        "comment no final",
        NO_FINAL,
        COMMENT,
        "test t\n  # a.on\n  # b.off",
    ),
    case(
        "comment hangul",
        HANGUL,
        COMMENT,
        "test 전원\n  # 가.켜기\n  # 나.끄기\n",
    ),
    case(
        "comment twice lf",
        LF,
        COMMENT_TWICE,
        "test t\n  a.on\n  b.off\n",
    ),
    case(
        "comment twice crlf",
        CRLF,
        COMMENT_TWICE,
        "test t\r\n  a.on\r\n  b.off\r\n",
    ),
    case(
        "comment twice mixed",
        MIXED,
        COMMENT_TWICE,
        "test t\r\n  a.on\n  b.off\r\n",
    ),
    case(
        "comment twice bom",
        BOM,
        COMMENT_TWICE,
        "\u{feff}test t\n  a.on\n  b.off\n",
    ),
    case(
        "comment twice no final",
        NO_FINAL,
        COMMENT_TWICE,
        "test t\n  a.on\n  b.off",
    ),
    case(
        "comment twice hangul",
        HANGUL,
        COMMENT_TWICE,
        "test 전원\n  가.켜기\n  나.끄기\n",
    ),
    case("move down lf", LF, MOVE_DOWN, "test t\n  b.off\n  a.on\n"),
    case(
        "move down crlf",
        CRLF,
        MOVE_DOWN,
        "test t\r\n  b.off\r\n  a.on\r\n",
    ),
    case(
        "move down mixed",
        MIXED,
        MOVE_DOWN,
        "test t\r\n  b.off\n  a.on\r\n",
    ),
    case(
        "move down bom",
        BOM,
        MOVE_DOWN,
        "\u{feff}test t\n  b.off\n  a.on\n",
    ),
    case(
        "move down no final",
        NO_FINAL,
        MOVE_DOWN,
        "test t\n  b.off\n  a.on",
    ),
    case(
        "move down hangul",
        HANGUL,
        MOVE_DOWN,
        "test 전원\n  나.끄기\n  가.켜기\n",
    ),
    case("move up lf", LF, MOVE_UP, "  a.on\n  b.off\ntest t\n"),
    case(
        "move up crlf",
        CRLF,
        MOVE_UP,
        "  a.on\r\n  b.off\r\ntest t\r\n",
    ),
    case(
        "move up mixed",
        MIXED,
        MOVE_UP,
        "  a.on\r\n  b.off\ntest t\r\n",
    ),
    case(
        "move up bom",
        BOM,
        MOVE_UP,
        "\u{feff}  a.on\n  b.off\ntest t\n",
    ),
    case(
        "move up no final",
        NO_FINAL,
        MOVE_UP,
        "  a.on\n  b.off\ntest t",
    ),
    case(
        "move up hangul",
        HANGUL,
        MOVE_UP,
        "  가.켜기\n  나.끄기\ntest 전원\n",
    ),
    case(
        "duplicate lf",
        LF,
        DUPLICATE,
        "test t\n  a.on\n  b.off\n  b.off\n",
    ),
    case(
        "duplicate crlf",
        CRLF,
        DUPLICATE,
        "test t\r\n  a.on\r\n  b.off\r\n  b.off\r\n",
    ),
    case(
        "duplicate mixed",
        MIXED,
        DUPLICATE,
        "test t\r\n  a.on\n  b.off\r\n  b.off\r\n",
    ),
    case(
        "duplicate bom",
        BOM,
        DUPLICATE,
        "\u{feff}test t\n  a.on\n  b.off\n  b.off\n",
    ),
    case(
        "duplicate no final",
        NO_FINAL,
        DUPLICATE,
        "test t\n  a.on\n  b.off\n  b.off",
    ),
    case(
        "duplicate hangul",
        HANGUL,
        DUPLICATE,
        "test 전원\n  가.켜기\n  나.끄기\n  나.끄기\n",
    ),
    case("undo lf", LF, UNDO, "test t\n    a.on\n  b.off\n"),
    case("undo crlf", CRLF, UNDO, "test t\r\n    a.on\r\n  b.off\r\n"),
    case("undo mixed", MIXED, UNDO, "test t\r\n    a.on\n  b.off\r\n"),
    case("undo bom", BOM, UNDO, "\u{feff}test t\n    a.on\n  b.off\n"),
    case("undo no final", NO_FINAL, UNDO, "test t\n    a.on\n  b.off"),
    case(
        "undo hangul",
        HANGUL,
        UNDO,
        "test 전원\n    가.켜기\n  나.끄기\n",
    ),
    case("redo lf", LF, REDO, "test t\n    a.on\n  # b.off\n"),
    case(
        "redo crlf",
        CRLF,
        REDO,
        "test t\r\n    a.on\r\n  # b.off\r\n",
    ),
    case(
        "redo mixed",
        MIXED,
        REDO,
        "test t\r\n    a.on\n  # b.off\r\n",
    ),
    case(
        "redo bom",
        BOM,
        REDO,
        "\u{feff}test t\n    a.on\n  # b.off\n",
    ),
    case(
        "redo no final",
        NO_FINAL,
        REDO,
        "test t\n    a.on\n  # b.off",
    ),
    case(
        "redo hangul",
        HANGUL,
        REDO,
        "test 전원\n    가.켜기\n  # 나.끄기\n",
    ),
];

/// Scripts over the documents of `hbs_workspace`.
const DOCUMENTS: &[Case] = &[
    fixture(
        "comment all, byte order mark and crlf",
        DOC_CRLF_BOM,
        "ctrl-a ctrl-/",
        "\u{feff}# uses relay ign\r\n\r\n# test 점화 릴레이\r\n#   ign.close\r\n#   ign.open\r\n",
    ),
    fixture(
        "uncomment the last line, mixed endings, no final line break",
        DOC_MIXED_NO_FINAL_NEWLINE,
        "ctrl-end ctrl-/",
        concat!(
            "uses console uart\r\n",
            "\n",
            "test 부팅 배너\n",
            "  expect uart.line contains BOOT\r\n",
            "  끝 줄바꿈 없음",
        ),
    ),
    fixture(
        "outdent all, lf",
        DOC_LF,
        "ctrl-a shift-tab",
        concat!(
            "uses supply main\n",
            "\n",
            "test 전원 켜기\n",
            "main.set voltage=5V limit=1A\n",
            "main.on\n",
            "expect main.voltage in 4.9V .. 5.1V\n",
        ),
    ),
    fixture(
        "indent all, oddities",
        DOC_ODDITIES,
        "ctrl-a tab",
        concat!(
            "  # 한글 제목: 전원 시험의 이상한 줄\n",
            "  uses supply main\n",
            "\n",
            "  test 이상한 줄\n",
            "  \tmain.set voltage=5V limit=1A\n",
            "    about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            "  <<<<<<< 내 쪽\n",
            "    main.on\n",
            "  =======\n",
            "    main.on  # 남의 쪽\n",
            "  >>>>>>> 남의 쪽\n",
            "    expect main.voltage in 4.9V .. \"5.1V\n",
        ),
    ),
    fixture(
        "outdent the line with a tab at its head",
        DOC_ODDITIES,
        "down down down down shift-tab",
        concat!(
            "# 한글 제목: 전원 시험의 이상한 줄\n",
            "uses supply main\n",
            "\n",
            "test 이상한 줄\n",
            "main.set voltage=5V limit=1A\n",
            "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            "<<<<<<< 내 쪽\n",
            "  main.on\n",
            "=======\n",
            "  main.on  # 남의 쪽\n",
            ">>>>>>> 남의 쪽\n",
            "  expect main.voltage in 4.9V .. \"5.1V\n",
        ),
    ),
    fixture(
        "uncomment the comment line with a Hangul title",
        DOC_ODDITIES,
        "ctrl-/",
        concat!(
            "한글 제목: 전원 시험의 이상한 줄\n",
            "uses supply main\n",
            "\n",
            "test 이상한 줄\n",
            "\tmain.set voltage=5V limit=1A\n",
            "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            "<<<<<<< 내 쪽\n",
            "  main.on\n",
            "=======\n",
            "  main.on  # 남의 쪽\n",
            ">>>>>>> 남의 쪽\n",
            "  expect main.voltage in 4.9V .. \"5.1V\n",
        ),
    ),
    fixture(
        "move a merge-conflict mark up",
        DOC_ODDITIES,
        "down down down down down down down down alt-up",
        concat!(
            "# 한글 제목: 전원 시험의 이상한 줄\n",
            "uses supply main\n",
            "\n",
            "test 이상한 줄\n",
            "\tmain.set voltage=5V limit=1A\n",
            "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            "<<<<<<< 내 쪽\n",
            "=======\n",
            "  main.on\n",
            "  main.on  # 남의 쪽\n",
            ">>>>>>> 남의 쪽\n",
            "  expect main.voltage in 4.9V .. \"5.1V\n",
        ),
    ),
    fixture(
        "duplicate the broken line",
        DOC_ODDITIES,
        "ctrl-end up shift-alt-down",
        concat!(
            "# 한글 제목: 전원 시험의 이상한 줄\n",
            "uses supply main\n",
            "\n",
            "test 이상한 줄\n",
            "\tmain.set voltage=5V limit=1A\n",
            "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            "<<<<<<< 내 쪽\n",
            "  main.on\n",
            "=======\n",
            "  main.on  # 남의 쪽\n",
            ">>>>>>> 남의 쪽\n",
            "  expect main.voltage in 4.9V .. \"5.1V\n",
            "  expect main.voltage in 4.9V .. \"5.1V\n",
        ),
    ),
    Case {
        copied: Some(
            "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
        ),
        ..fixture(
            "copy the line with a full-width space and curly quotes to the end",
            DOC_ODDITIES,
            "down down down down down shift-down ctrl-c ctrl-end ctrl-v",
            concat!(
                "# 한글 제목: 전원 시험의 이상한 줄\n",
                "uses supply main\n",
                "\n",
                "test 이상한 줄\n",
                "\tmain.set voltage=5V limit=1A\n",
                "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
                "<<<<<<< 내 쪽\n",
                "  main.on\n",
                "=======\n",
                "  main.on  # 남의 쪽\n",
                ">>>>>>> 남의 쪽\n",
                "  expect main.voltage in 4.9V .. \"5.1V\n",
                "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
            ),
        )
    },
];

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Runs one case in an application of its own; `Err` says what differs.
fn replay(case: &Case) -> Result<(), String> {
    let mut app = TestAppContext::single();
    let mut harness = open_focused(&mut app, "vs-part1-bytes", case.initial);
    if !harness
        .path
        .ends_with(Path::new(FILE_NAMES[0]).join(FILE_NAMES[1]))
    {
        return Err(format!("{}: the file is not at FILE_NAMES", case.name));
    }
    if let Some(text) = case.clipboard {
        harness.ui.set_clipboard(text);
    }
    keys(&mut harness, case.script);
    // The widget shows the text the service holds.
    let service = held_by_service(&mut harness);
    if shown(&mut harness).as_deref() != Some(service.as_slice()) {
        return Err(format!(
            "{}: the view shows {:?}, the service holds {:?}",
            case.name,
            shown(&mut harness).map(|bytes| lossy(&bytes)),
            lossy(&service)
        ));
    }
    let saved = harness.save();
    if saved != case.saved {
        return Err(format!(
            "{}: saved {:?}, expected {:?}",
            case.name,
            lossy(&saved),
            lossy(case.saved)
        ));
    }
    if let Some(copied) = case.copied {
        let clipboard = harness.ui.clipboard();
        if clipboard.as_deref() != Some(copied) {
            return Err(format!(
                "{}: the clipboard holds {clipboard:?}, expected {copied:?}",
                case.name
            ));
        }
    }
    harness.finish();
    Ok(())
}

fn replay_all(cases: &[Case]) {
    let failures: Vec<String> = cases.iter().filter_map(|case| replay(case).err()).collect();
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn each_key_script_saves_the_hand_written_bytes_over_each_kind_of_text() {
    replay_all(SCRIPTS);
}

#[test]
fn the_key_scripts_keep_the_odd_bytes_of_the_workspace_documents() {
    replay_all(DOCUMENTS);
}

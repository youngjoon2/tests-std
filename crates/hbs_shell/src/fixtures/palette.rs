//! The palette cases: what the list holds for a query, in order, with the reason of each
//! disabled item (S1-CG plan 3.6, `ux.md` 2.1.2).
//!
//! Written by hand from the rules of the palette: with an empty query the registered
//! commands in registration order, then the four shell commands; with a query only the
//! contiguous matches, or ordered-character matches if there is no contiguous title.
//! Both groups retain the order of the empty query. Save
//! and close are unavailable while no document tab is active; next and previous while the
//! strip has fewer than two entries. A registered command with a description shows it in its
//! row; the shell's four have none. Byte offsets are counted by hand: a Hangul syllable is
//! three bytes, ASCII one.
//!
//! The command titles, descriptions and ids are invented.

/// One palette case. A test registers `center_panels` center panels and then the
/// `registered` commands in order (each with a check that answers `Available`, or
/// `Unavailable(reason)` for the ones in `unavailable`, and with the description of
/// `described` where it names the command), builds the shell, opens `document_tabs`
/// document tabs (the last one opened is active), opens the palette and types `query`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteCase {
    pub name: &'static str,
    /// `(id, title)` of each registered command, in registration order.
    pub registered: Vec<(&'static str, &'static str)>,
    /// `(id, reason)` of each registered command whose check answers `Unavailable(reason)`.
    pub unavailable: Vec<(&'static str, &'static str)>,
    /// `(id, description)` of each registered command built with a description. Its palette
    /// row shows that description; every other row shows none.
    pub described: Vec<(&'static str, &'static str)>,
    /// Center panels registered before the commands; they come first in the strip.
    pub center_panels: usize,
    /// Document tabs opened after the shell is built.
    pub document_tabs: usize,
    pub query: &'static str,
    /// The list for `query` in order: the command id and, for a disabled item, its reason
    /// (shown as `쓸 수 없음(reason)`).
    pub expected: Vec<(&'static str, Option<&'static str>)>,
}

const RELOAD: (&str, &str) = ("doc.reload", "문서: 다시 읽기");
const ZOOM_IN: (&str, &str) = ("view.zoom_in", "보기: 글꼴 키우기");
const SAVE_COPY: (&str, &str) = ("doc.save_copy", "문서: 사본 저장");
const TAB_LIST: (&str, &str) = ("view.tab_list", "탭 목록 보기");
const TOML: (&str, &str) = ("doc.as_toml", "문서: TOML로 보기");
const HISTORY: (&str, &str) = ("doc.history", "기록: 보관함 열기");
const TOML_SAVE: (&str, &str) = ("doc.save_toml", "문서: TOML 저장");
const ARCHIVE_SAVE: (&str, &str) = ("record.save", "보관함 기록: 저장");

const SAVE: &str = "shell.tab.save";
const CLOSE: &str = "shell.tab.close";
const NEXT: &str = "shell.tab.next";
const PREVIOUS: &str = "shell.tab.previous";
const NO_DOCUMENT: Option<&str> = Some("열린 문서 탭 없음");
const NO_OTHER: Option<&str> = Some("옮겨 갈 탭 없음");

pub fn palette_cases() -> Vec<PaletteCase> {
    vec![
        PaletteCase {
            name: "empty query without a document tab: registered first, shell commands disabled",
            registered: vec![RELOAD, ZOOM_IN, SAVE_COPY],
            unavailable: vec![],
            described: vec![],
            center_panels: 1,
            document_tabs: 0,
            query: "",
            expected: vec![
                (RELOAD.0, None),
                (ZOOM_IN.0, None),
                (SAVE_COPY.0, None),
                (SAVE, NO_DOCUMENT),
                (CLOSE, NO_DOCUMENT),
                (NEXT, NO_OTHER),
                (PREVIOUS, NO_OTHER),
            ],
        },
        PaletteCase {
            name: "empty query with an active document tab beside a panel: all available",
            registered: vec![RELOAD, ZOOM_IN, SAVE_COPY],
            unavailable: vec![],
            described: vec![
                (RELOAD.0, "디스크의 내용으로 다시 읽습니다"),
                (SAVE_COPY.0, "다른 파일로 사본을 씁니다"),
            ],
            center_panels: 1,
            document_tabs: 1,
            query: "",
            expected: vec![
                (RELOAD.0, None),
                (ZOOM_IN.0, None),
                (SAVE_COPY.0, None),
                (SAVE, None),
                (CLOSE, None),
                (NEXT, None),
                (PREVIOUS, None),
            ],
        },
        PaletteCase {
            name: "empty query with an empty strip and an unavailable registered command",
            registered: vec![RELOAD, SAVE_COPY],
            unavailable: vec![(SAVE_COPY.0, "사본을 둘 폴더 없음")],
            described: vec![],
            center_panels: 0,
            document_tabs: 0,
            query: "",
            expected: vec![
                (RELOAD.0, None),
                (SAVE_COPY.0, Some("사본을 둘 폴더 없음")),
                (SAVE, NO_DOCUMENT),
                (CLOSE, NO_DOCUMENT),
                (NEXT, NO_OTHER),
                (PREVIOUS, NO_OTHER),
            ],
        },
        // "탭: 저장": 탭 0..3, ':' 3, ' ' 4, 저장 5..11, a word start at byte 5.
        // "문서: 사본 저장": 문서 0..6, ':' 6, ' ' 7, 사본 8..14, ' ' 14, 저장 15..21, a word
        // start at byte 15. The other titles have neither 저 nor 장.
        PaletteCase {
            name: "word starts retain registration order",
            registered: vec![RELOAD, ZOOM_IN, SAVE_COPY],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 1,
            query: "저장",
            expected: vec![(SAVE_COPY.0, None), (SAVE, None)],
        },
        // These word starts have different byte and scalar offsets.
        PaletteCase {
            name: "Latin and Hangul matches retain registration order",
            registered: vec![TOML_SAVE, ARCHIVE_SAVE],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 1,
            query: "저장",
            expected: vec![(TOML_SAVE.0, None), (ARCHIVE_SAVE.0, None), (SAVE, None)],
        },
        // A registered title precedes built-in actions even when its title is longer.
        PaletteCase {
            name: "prefixes retain registration order",
            registered: vec![RELOAD, TAB_LIST],
            unavailable: vec![],
            described: vec![],
            center_panels: 2,
            document_tabs: 0,
            query: "탭",
            expected: vec![
                (TAB_LIST.0, None),
                (SAVE, NO_DOCUMENT),
                (CLOSE, NO_DOCUMENT),
                (NEXT, None),
                (PREVIOUS, None),
            ],
        },
        // No 기 follows a space or ':', so every match is a substring at its first 기:
        // "보기: 글꼴 키우기" at byte 3, "탭: 닫기" at 8, "탭 목록 보기" at 14,
        // "문서: 다시 읽기" at 18.
        PaletteCase {
            name: "substrings retain registration order",
            registered: vec![RELOAD, ZOOM_IN, TAB_LIST],
            unavailable: vec![],
            described: vec![],
            center_panels: 1,
            document_tabs: 1,
            query: "기",
            expected: vec![
                (RELOAD.0, None),
                (ZOOM_IN.0, None),
                (TAB_LIST.0, None),
                (CLOSE, None),
            ],
        },
        // "보기: 글꼴 키우기" starts with 보기 (prefix). "탭 목록 보기": 보기 after a space at
        // byte 11 (word start). "문서: TOML로 보기": 문서 0..6, ':' 6, ' ' 7, TOML 8..12,
        // 로 12..15, ' ' 15, 보기 16..22 (word start at 16). "기록: 보관함 열기": no 보기 in a
        // row; 보 at byte 8 and the last 기 at 21 (scattered). The scattered entry is omitted when contiguous titles match.
        PaletteCase {
            name: "contiguous matches exclude scattered alternatives",
            registered: vec![HISTORY, TOML, TAB_LIST, ZOOM_IN],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 0,
            query: "보기",
            expected: vec![(TOML.0, None), (TAB_LIST.0, None), (ZOOM_IN.0, None)],
        },
        PaletteCase {
            name: "only scattered matches exist",
            registered: vec![HISTORY, TOML, TAB_LIST, ZOOM_IN],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 0,
            query: "보열",
            expected: vec![(HISTORY.0, None)],
        },
        // "문서: TOML로 보기": TOML after a space at byte 8; letter case is ignored.
        PaletteCase {
            name: "letter case is ignored",
            registered: vec![RELOAD, TOML],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 0,
            query: "toml",
            expected: vec![(TOML.0, None)],
        },
        // "탭 목록 보기" starts with "탭 목"; no other title has 탭, a space and 목 in order.
        PaletteCase {
            name: "a query with a space",
            registered: vec![TAB_LIST, RELOAD],
            unavailable: vec![],
            described: vec![],
            center_panels: 0,
            document_tabs: 0,
            query: "탭 목",
            expected: vec![(TAB_LIST.0, None)],
        },
        PaletteCase {
            name: "no command matches",
            registered: vec![RELOAD],
            unavailable: vec![],
            described: vec![],
            center_panels: 1,
            document_tabs: 1,
            query: "xyz",
            expected: vec![],
        },
    ]
}

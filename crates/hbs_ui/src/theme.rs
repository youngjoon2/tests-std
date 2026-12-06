// One values only: docs/spec/ux.md section 9 (a copy of docs/spec/zed-reference.md 2.2),
// sourced from https://github.com/zed-industries/zed at
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, assets/themes/one/one.json: the UI tokens and,
// since package S2-CGa2, six `syntax` colours.
// MIT: Copyright (c) 2014 GitHub Inc. Full notice: assets/LICENSE-ONE-MIT.
// The T009 experiment (task/T009-shell-theme-spike, e4b07fa) established the
// two-theme approach. This complete typed table is newly authored for T054.

use gpui::{Hsla, WindowAppearance, rgba};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    #[default]
    Dark,
}

impl ThemeMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

// Each provided token requires both values. Matching the enum is exhaustive;
// there is no key lookup, omitted entry, or substitute color path.
macro_rules! tokens {
    ($($variant:ident, $name:literal, $dark:literal, $light:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Token { $($variant,)* }

        impl Token {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)* }
            }

            fn rgba(self, theme: Theme) -> u32 {
                match (self, theme) {
                    $((Self::$variant, Theme::Dark) => $dark,
                      (Self::$variant, Theme::Light) => $light,)*
                }
            }
        }
    };
}

tokens! {
    Background, "background", 0x3b414dff, 0xdcdcddff;
    SurfaceBackground, "surface.background", 0x2f343eff, 0xebebecff;
    ElevatedSurfaceBackground, "elevated_surface.background", 0x2f343eff, 0xebebecff;
    PanelBackground, "panel.background", 0x2f343eff, 0xebebecff;
    TitleBarBackground, "title_bar.background", 0x3b414dff, 0xdcdcddff;
    TitleBarInactiveBackground, "title_bar.inactive_background", 0x2e343eff, 0xebebecff;
    StatusBarBackground, "status_bar.background", 0x3b414dff, 0xdcdcddff;
    ToolbarBackground, "toolbar.background", 0x282c33ff, 0xfafafaff;
    TabBarBackground, "tab_bar.background", 0x2f343eff, 0xebebecff;
    TabInactiveBackground, "tab.inactive_background", 0x2f343eff, 0xebebecff;
    TabActiveBackground, "tab.active_background", 0x282c33ff, 0xfafafaff;
    EditorBackground, "editor.background", 0x282c33ff, 0xfafafaff;
    EditorForeground, "editor.foreground", 0xacb2beff, 0x242529ff;
    EditorGutterBackground, "editor.gutter.background", 0x282c33ff, 0xfafafaff;
    EditorSubheaderBackground, "editor.subheader.background", 0x2f343eff, 0xebebecff;
    EditorActiveLineBackground, "editor.active_line.background", 0x2f343ebf, 0xebebecbf;
    EditorHighlightedLineBackground, "editor.highlighted_line.background", 0x2f343eff, 0xebebecff;
    EditorLineNumber, "editor.line_number", 0x4e5a5fff, 0xb4b4bbff;
    EditorActiveLineNumber, "editor.active_line_number", 0xd0d4daff, 0x44454bff;
    EditorHoverLineNumber, "editor.hover_line_number", 0xacb0b4ff, 0x61616bff;
    // Not in the One theme: the values of `border.variant` and `border` (`ux.md` 9
    // 「들여쓰기 안내선의 토큰」, contract change UXR-C2; package UXR-NAV).
    EditorIndentGuide, "editor.indent_guide", 0x363c46ff, 0xdfdfe0ff;
    EditorIndentGuideActive, "editor.indent_guide_active", 0x464b57ff, 0xc9c9caff;
    ElementBackground, "element.background", 0x2e343eff, 0xebebecff;
    ElementHover, "element.hover", 0x363c46ff, 0xdfdfe0ff;
    ElementActive, "element.active", 0x454a56ff, 0xcacacaff;
    ElementSelected, "element.selected", 0x454a56ff, 0xcacacaff;
    ElementDisabled, "element.disabled", 0x2e343eff, 0xebebecff;
    GhostBackground, "ghost_element.background", 0x00000000, 0x00000000;
    GhostHover, "ghost_element.hover", 0x363c46ff, 0xdfdfe0ff;
    GhostActive, "ghost_element.active", 0x454a56ff, 0xcacacaff;
    GhostSelected, "ghost_element.selected", 0x454a56ff, 0xcacacaff;
    GhostDisabled, "ghost_element.disabled", 0x2e343eff, 0xebebecff;
    DropTargetBackground, "drop_target.background", 0x83899480, 0x7e808780;
    Border, "border", 0x464b57ff, 0xc9c9caff;
    BorderVariant, "border.variant", 0x363c46ff, 0xdfdfe0ff;
    BorderFocused, "border.focused", 0x47679eff, 0x7d82e8ff;
    BorderSelected, "border.selected", 0x293b5bff, 0xcbcdf6ff;
    BorderTransparent, "border.transparent", 0x00000000, 0x00000000;
    BorderDisabled, "border.disabled", 0x414754ff, 0xd3d3d4ff;
    Text, "text", 0xdce0e5ff, 0x242529ff;
    TextMuted, "text.muted", 0xa9afbcff, 0x58585aff;
    TextPlaceholder, "text.placeholder", 0x878a98ff, 0x7e8086ff;
    TextDisabled, "text.disabled", 0x878a98ff, 0x7e8086ff;
    TextAccent, "text.accent", 0x74ade8ff, 0x5c78e2ff;
    Icon, "icon", 0xdce0e5ff, 0x242529ff;
    IconMuted, "icon.muted", 0xa9afbcff, 0x58585aff;
    IconDisabled, "icon.disabled", 0x878a98ff, 0x7e8086ff;
    IconPlaceholder, "icon.placeholder", 0xa9afbcff, 0x58585aff;
    IconAccent, "icon.accent", 0x74ade8ff, 0x5c78e2ff;
    LinkTextHover, "link_text.hover", 0x74ade8ff, 0x5c78e2ff;
    ScrollbarThumbBackground, "scrollbar.thumb.background", 0xc8ccd44c, 0x383a414c;
    ScrollbarThumbHoverBackground, "scrollbar.thumb.hover_background", 0x363c46ff, 0xdfdfe0ff;
    ScrollbarThumbBorder, "scrollbar.thumb.border", 0x363c46ff, 0xdfdfe0ff;
    ScrollbarTrackBackground, "scrollbar.track.background", 0x00000000, 0x00000000;
    ScrollbarTrackBorder, "scrollbar.track.border", 0x2e333cff, 0xeeeeeeff;
    SearchMatchBackground, "search.match_background", 0x74ade866, 0x5c79e266;
    SearchActiveMatchBackground, "search.active_match_background", 0xe8af7466, 0xd0a92366;
    Error, "error", 0xd07277ff, 0xd36151ff;
    ErrorBackground, "error.background", 0xd072771a, 0xfbdfd9ff;
    ErrorBorder, "error.border", 0x4c2b2cff, 0xf6c6bdff;
    Warning, "warning", 0xdec184ff, 0xa48819ff;
    WarningBackground, "warning.background", 0xdec1841a, 0xfaf2e6ff;
    WarningBorder, "warning.border", 0x5d4c2fff, 0xf4e7d1ff;
    Success, "success", 0xa1c181ff, 0x669f59ff;
    SuccessBackground, "success.background", 0xa1c1811a, 0xdfeadbff;
    SuccessBorder, "success.border", 0x38482fff, 0xc8dcc1ff;
    Info, "info", 0x74ade8ff, 0x5c78e2ff;
    InfoBackground, "info.background", 0x74ade81a, 0xe2e2faff;
    InfoBorder, "info.border", 0x293b5bff, 0xcbcdf6ff;
    Hint, "hint", 0x788ca6ff, 0x7274a7ff;
    HintBackground, "hint.background", 0x5a6f891a, 0xe2e2faff;
    HintBorder, "hint.border", 0x293b5bff, 0xcbcdf6ff;
    Predictive, "predictive", 0x5a6a87ff, 0x9b9ec6ff;
    PredictiveBackground, "predictive.background", 0x5a6a871a, 0xdfeadbff;
    PredictiveBorder, "predictive.border", 0x38482fff, 0xc8dcc1ff;
    Unreachable, "unreachable", 0xa9afbcff, 0x58585aff;
    UnreachableBackground, "unreachable.background", 0x8389941a, 0xdcdcddff;
    UnreachableBorder, "unreachable.border", 0x464b57ff, 0xc9c9caff;
    Conflict, "conflict", 0xdec184ff, 0xa48819ff;
    ConflictBackground, "conflict.background", 0xdec1841a, 0xfaf2e6ff;
    ConflictBorder, "conflict.border", 0x5d4c2fff, 0xf4e7d1ff;
    Created, "created", 0xa1c181ff, 0x669f59ff;
    CreatedBackground, "created.background", 0xa1c1811a, 0xdfeadbff;
    CreatedBorder, "created.border", 0x38482fff, 0xc8dcc1ff;
    Modified, "modified", 0xdec184ff, 0xa48819ff;
    ModifiedBackground, "modified.background", 0xdec1841a, 0xfaf2e6ff;
    ModifiedBorder, "modified.border", 0x5d4c2fff, 0xf4e7d1ff;
    Deleted, "deleted", 0xd07277ff, 0xd36151ff;
    DeletedBackground, "deleted.background", 0xd072771a, 0xfbdfd9ff;
    DeletedBorder, "deleted.border", 0x4c2b2cff, 0xf6c6bdff;
    Renamed, "renamed", 0x74ade8ff, 0x5c78e2ff;
    RenamedBackground, "renamed.background", 0x74ade81a, 0xe2e2faff;
    RenamedBorder, "renamed.border", 0x293b5bff, 0xcbcdf6ff;
    Hidden, "hidden", 0x878a98ff, 0x7e8086ff;
    HiddenBackground, "hidden.background", 0x696b771a, 0xdcdcddff;
    HiddenBorder, "hidden.border", 0x414754ff, 0xd3d3d4ff;
    Ignored, "ignored", 0x878a98ff, 0x7e8086ff;
    IgnoredBackground, "ignored.background", 0x696b771a, 0xdcdcddff;
    IgnoredBorder, "ignored.border", 0x464b57ff, 0xc9c9caff;
    VersionControlAdded, "version_control.added", 0x27a657ff, 0x27a657ff;
    VersionControlModified, "version_control.modified", 0xd3b020ff, 0xd3b020ff;
    VersionControlDeleted, "version_control.deleted", 0xe06c76ff, 0xe06c76ff;
    VersionControlWordAdded, "version_control.word_added", 0x2ea04859, 0x2ea04859;
    VersionControlWordDeleted, "version_control.word_deleted", 0x78081bcc, 0xf85149cc;
    PlayerCursor, "players[0].cursor", 0x74ade8ff, 0x5c78e2ff;
    PlayerBackground, "players[0].background", 0x74ade8ff, 0x5c78e2ff;
    PlayerSelection, "players[0].selection", 0x74ade83d, 0x5c78e23d;
    // The six syntax colours of the document editor (ux.md 9, "구문 색"): the `color` of
    // `syntax.<key>` (contract 28, kit share; package S2-CGa2).
    SyntaxKeyword, "syntax.keyword", 0xb477cfff, 0xa449abff;
    SyntaxVariable, "syntax.variable", 0xacb2beff, 0x242529ff;
    SyntaxFunction, "syntax.function", 0x73ade9ff, 0x5b79e3ff;
    SyntaxNumber, "syntax.number", 0xbf956aff, 0xad6e25ff;
    SyntaxString, "syntax.string", 0xa1c181ff, 0x649f57ff;
    SyntaxComment, "syntax.comment", 0x5d636fff, 0xa2a3a7ff;
}

/// Tokens whose source table contains null or no value in at least one theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionalToken {
    PanelFocusedBorder,
    PaneFocusedBorder,
    VersionControlConflictOurs,
    VersionControlConflictTheirs,
    EditorIndentGuide,
    EditorIndentGuideActive,
    PaneGroupBorder,
    DebuggerAccent,
    EditorDebuggerActiveLineBackground,
}

pub(crate) struct ControlColors {
    pub face: Hsla,
    pub hover: Hsla,
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub on_primary: Hsla,
    pub shade: Hsla,
    pub shadow: Hsla,
    pub light: Hsla,
    pub highlight: Hsla,
    pub gradient: Hsla,
    pub float_far: Hsla,
    pub float_near: Hsla,
}

impl Theme {
    /// The studio selection band shared by trees, lists and tables (ADR 0054).
    pub fn selected_row_color(self) -> Hsla {
        rgba(match self {
            Self::Dark => 0x2c3a52ff,
            Self::Light => 0xdfe3faff,
        })
        .into()
    }
    pub(crate) fn control_colors(self) -> ControlColors {
        let pair = |dark, light| Hsla::from(rgba(if self == Theme::Dark { dark } else { light }));
        ControlColors {
            face: pair(0x2e343eff, 0xf6f6f7ff),
            hover: pair(0x363c46ff, 0xffffffff),
            primary: pair(0x3f5f94ff, 0x5c78e2ff),
            primary_hover: pair(0x4a6ca5ff, 0x6b86eaff),
            on_primary: pair(0xf2f5faff, 0xffffffff),
            shade: pair(0x000000ff, 0x14161eff),
            shadow: pair(0x00000052, 0x14161e24),
            light: pair(0xffffff1a, 0xfffffff2),
            highlight: pair(0xffffff0f, 0xffffffd9),
            gradient: pair(0xffffff0b, 0xffffffb3),
            float_far: pair(0x00000080, 0x14161e2e),
            float_near: pair(0x00000059, 0x14161e1a),
        }
    }
    pub fn resolve(mode: ThemeMode, appearance: WindowAppearance) -> Self {
        match mode {
            ThemeMode::Light => Self::Light,
            ThemeMode::Dark => Self::Dark,
            ThemeMode::System => match appearance {
                WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            },
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "One Light",
            Self::Dark => "One Dark",
        }
    }

    pub fn color(self, token: Token) -> Hsla {
        rgba(token.rgba(self)).into()
    }

    pub fn optional_color(self, token: OptionalToken) -> Option<Hsla> {
        match (self, token) {
            (Self::Dark, OptionalToken::VersionControlConflictOurs) => {
                Some(rgba(0xa1c1811a).into())
            }
            (Self::Dark, OptionalToken::VersionControlConflictTheirs) => {
                Some(rgba(0x74ade81a).into())
            }
            (
                _,
                OptionalToken::PanelFocusedBorder
                | OptionalToken::PaneFocusedBorder
                | OptionalToken::EditorIndentGuide
                | OptionalToken::EditorIndentGuideActive
                | OptionalToken::PaneGroupBorder
                | OptionalToken::DebuggerAccent
                | OptionalToken::EditorDebuggerActiveLineBackground,
            )
            | (
                Self::Light,
                OptionalToken::VersionControlConflictOurs
                | OptionalToken::VersionControlConflictTheirs,
            ) => None,
        }
    }
}

#[cfg(test)]
// Independent specification parsing and comparisons are test assertions.
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    #[test]
    fn selection_uses_the_mock_color_for_each_theme() {
        assert_eq!(
            Theme::Dark.selected_row_color(),
            Hsla::from(rgba(0x2c3a52ff))
        );
        assert_eq!(
            Theme::Light.selected_row_color(),
            Hsla::from(rgba(0xdfe3faff))
        );
    }

    use super::*;
    use std::collections::BTreeMap;

    /// The token value table of `ux.md` 9.
    fn ux_table() -> &'static str {
        include_str!("../../../docs/spec/ux.md")
            .split("**One Dark / One Light 토큰 값**")
            .nth(1)
            .unwrap()
            .split("**토큰 대응**")
            .next()
            .unwrap()
    }

    /// The token value table of the reference, 2.2, which the `ux.md` table copies.
    fn reference_table() -> &'static str {
        include_str!("../../../docs/spec/zed-reference.md")
            .split("### 2.2 UI 토큰 값")
            .nth(1)
            .unwrap()
            .split("### 2.3")
            .next()
            .unwrap()
    }

    fn expected_from_spec() -> BTreeMap<String, [u32; 2]> {
        decode(ux_table())
    }

    // Decode one of the specification's independent tables, not the implementation.
    // Expanded names below describe only the table's abbreviated headings.
    fn decode(table: &str) -> BTreeMap<String, [u32; 2]> {
        let mut result = BTreeMap::new();
        for row in table.lines().filter(|line| line.starts_with("| ")) {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            let heading = cells[1];
            let names: Vec<String> = match heading {
                "토큰"
                | "panel.focused_border, pane.focused_border"
                | "version_control.conflict_marker.ours / theirs"
                | "editor.indent_guide(_active), pane_group.border, debugger.accent, editor.debugger_active_line.background"
                | "pane_group.border, debugger.accent, editor.debugger_active_line.background" => {
                    continue;
                }
                "players[0] cursor / background / selection" => {
                    ["cursor", "background", "selection"]
                        .map(|s| format!("players[0].{s}"))
                        .to_vec()
                }
                "error (값 / .background / .border)"
                | "warning"
                | "success"
                | "info"
                | "hint"
                | "predictive"
                | "unreachable"
                | "conflict"
                | "created"
                | "modified"
                | "deleted"
                | "renamed"
                | "hidden"
                | "ignored" => {
                    let base = heading.split(' ').next().unwrap();
                    vec![
                        base.into(),
                        format!("{base}.background"),
                        format!("{base}.border"),
                    ]
                }
                _ => {
                    let parts: Vec<_> = heading.split(" / ").collect();
                    let first = parts[0];
                    let parent = first.rsplit_once('.').map(|pair| pair.0);
                    parts
                        .iter()
                        .enumerate()
                        .map(|(i, part)| {
                            if i == 0 {
                                (*part).to_owned()
                            } else if part.starts_with('.') {
                                format!("{}{part}", parent.unwrap_or(first))
                            } else {
                                format!("{}.{part}", parent.unwrap())
                            }
                        })
                        .collect()
                }
            };
            let parse = |cell: &str| -> Vec<u32> {
                cell.split('#')
                    .skip(1)
                    .map(|after| {
                        let hex: String =
                            after.chars().take_while(char::is_ascii_hexdigit).collect();
                        let value = u32::from_str_radix(&hex, 16).unwrap();
                        if hex.len() == 6 {
                            (value << 8) | 255
                        } else {
                            assert_eq!(hex.len(), 8);
                            value
                        }
                    })
                    .collect()
            };
            let dark = parse(cells[2]);
            let light = if cells[3].starts_with("같음") {
                dark.clone()
            } else {
                parse(cells[3])
            };
            assert_eq!(names.len(), dark.len(), "{heading}");
            assert_eq!(names.len(), light.len(), "{heading}");
            for ((name, dark), light) in names.into_iter().zip(dark).zip(light) {
                assert!(result.insert(name, [dark, light]).is_none());
            }
        }
        result
    }

    #[test]
    fn every_color_matches_the_independent_ux_table_in_both_themes() {
        let mut expected = expected_from_spec();
        assert_eq!(expected.len(), Token::ALL.len());
        for &token in Token::ALL {
            let [dark, light] = expected
                .remove(token.name())
                .unwrap_or_else(|| panic!("{}", token.name()));
            assert_eq!(
                Theme::Dark.color(token),
                Hsla::from(rgba(dark)),
                "{} dark",
                token.name()
            );
            assert_eq!(
                Theme::Light.color(token),
                Hsla::from(rgba(light)),
                "{} light",
                token.name()
            );
        }
        assert!(expected.is_empty());
    }

    /// The tokens the One theme has no value for, whose values `ux.md` 9 chose from other
    /// tokens of the same theme (package UXR-NAV: the indent guides, `border.variant` and
    /// `border`).
    const NOT_IN_ONE: [Token; 2] = [Token::EditorIndentGuide, Token::EditorIndentGuideActive];

    // The reference's table is the source the `ux.md` table copies: every colour equals it
    // too, the six syntax colours included, but the two the One theme does not have, which the
    // reference does not list.
    #[test]
    fn every_color_matches_the_reference_table_too_and_it_holds_the_six_syntax_colors() {
        let mut expected = decode(reference_table());
        assert_eq!(expected.len() + NOT_IN_ONE.len(), Token::ALL.len());
        assert_eq!(
            [
                Theme::Dark.color(NOT_IN_ONE[0]),
                Theme::Dark.color(NOT_IN_ONE[1])
            ],
            [
                Theme::Dark.color(Token::BorderVariant),
                Theme::Dark.color(Token::Border)
            ]
        );
        assert_eq!(
            [
                Theme::Light.color(NOT_IN_ONE[0]),
                Theme::Light.color(NOT_IN_ONE[1])
            ],
            [
                Theme::Light.color(Token::BorderVariant),
                Theme::Light.color(Token::Border)
            ]
        );
        for &token in Token::ALL {
            if NOT_IN_ONE.contains(&token) {
                assert!(!expected.contains_key(token.name()), "{}", token.name());
                continue;
            }
            let [dark, light] = expected
                .remove(token.name())
                .unwrap_or_else(|| panic!("{}", token.name()));
            assert_eq!(
                Theme::Dark.color(token),
                Hsla::from(rgba(dark)),
                "{}",
                token.name()
            );
            assert_eq!(
                Theme::Light.color(token),
                Hsla::from(rgba(light)),
                "{}",
                token.name()
            );
        }
        assert!(expected.is_empty());
        let syntax: Vec<&str> = Token::ALL
            .iter()
            .map(|token| token.name())
            .filter(|name| name.starts_with("syntax."))
            .collect();
        assert_eq!(
            syntax,
            [
                "syntax.keyword",
                "syntax.variable",
                "syntax.function",
                "syntax.number",
                "syntax.string",
                "syntax.comment"
            ]
        );
    }

    #[test]
    fn missing_values_remain_absent_and_dark_only_values_stay_dark_only() {
        for theme in [Theme::Dark, Theme::Light] {
            for token in [
                OptionalToken::PanelFocusedBorder,
                OptionalToken::PaneFocusedBorder,
                OptionalToken::EditorIndentGuide,
                OptionalToken::EditorIndentGuideActive,
                OptionalToken::PaneGroupBorder,
                OptionalToken::DebuggerAccent,
                OptionalToken::EditorDebuggerActiveLineBackground,
            ] {
                assert_eq!(theme.optional_color(token), None);
            }
        }
        for (token, expected) in [
            (OptionalToken::VersionControlConflictOurs, 0xa1c1811a),
            (OptionalToken::VersionControlConflictTheirs, 0x74ade81a),
        ] {
            assert_eq!(
                Theme::Dark.optional_color(token),
                Some(Hsla::from(rgba(expected)))
            );
            assert_eq!(Theme::Light.optional_color(token), None);
        }
    }

    #[test]
    fn explicit_modes_ignore_os_and_system_tracks_all_appearances() {
        for (appearance, expected) in [
            (WindowAppearance::Light, Theme::Light),
            (WindowAppearance::VibrantLight, Theme::Light),
            (WindowAppearance::Dark, Theme::Dark),
            (WindowAppearance::VibrantDark, Theme::Dark),
        ] {
            assert_eq!(Theme::resolve(ThemeMode::System, appearance), expected);
            assert_eq!(Theme::resolve(ThemeMode::Light, appearance), Theme::Light);
            assert_eq!(Theme::resolve(ThemeMode::Dark, appearance), Theme::Dark);
        }
        assert_eq!(ThemeMode::default(), ThemeMode::Dark);
    }
}

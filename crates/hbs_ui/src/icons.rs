// SVG data API wrapper adapted from our T009 spike, task/T009-shell-theme-spike,
// e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8, spikes/shell/src/icons.rs.
// API reference: https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/elements/svg.rs
// (Apache-2.0). No upstream Rust implementation was copied.
// Embedded SVG bytes: lucide-icons/lucide 0.577.0, ISC + Feather MIT.
// Full notices: ../NOTICE.md and ../assets/lucide/LICENSE.

use crate::metrics::UiMetrics;
use crate::theme::{Theme, Token};
use gpui::{Styled, Svg, px, svg};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Menu,
    Minus,
    Square,
    Close,
    Left,
    Right,
    Bottom,
    Error,
    Warning,
    Success,
    Info,
    Prev,
    Next,
    Folder,
    FolderOpen,
    File,
    Search,
    Refresh,
    Link,
    Down,
    Outline,
    Bench,
    Command,
    Run,
    Results,
    Monitor,
    Conversation,
    Test,
    Group,
    Device,
    Role,
    Shield,
    UpArrow,
    DownArrow,
    Pause,
    StepBack,
    StepForward,
    GoToStart,
    GoToEnd,
    StepOver,
    Add,
    Checked,
    Rerun,
    Pack,
    More,
    Unresolved,
    StepInto,
    StepOut,
}

/// Diagnostic count appearance shared by the editor, status bar, and Problems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    Error,
    Warning,
    Unresolved,
    Hint,
}

impl DiagnosticKind {
    pub const ALL: [Self; 4] = [Self::Error, Self::Warning, Self::Unresolved, Self::Hint];

    pub const fn shows_zero(self) -> bool {
        matches!(self, Self::Error | Self::Warning)
    }

    pub const fn icon(self) -> Icon {
        match self {
            Self::Error => Icon::Error,
            Self::Warning => Icon::Warning,
            Self::Unresolved => Icon::Unresolved,
            Self::Hint => Icon::Info,
        }
    }

    pub const fn color(self) -> Token {
        match self {
            Self::Error | Self::Unresolved => Token::Error,
            Self::Warning => Token::Warning,
            Self::Hint => Token::Hint,
        }
    }
}

impl Icon {
    pub const ALL: [Self; 48] = [
        Self::Menu,
        Self::Minus,
        Self::Square,
        Self::Close,
        Self::Left,
        Self::Right,
        Self::Bottom,
        Self::Error,
        Self::Warning,
        Self::Success,
        Self::Info,
        Self::Prev,
        Self::Next,
        Self::Folder,
        Self::FolderOpen,
        Self::File,
        Self::Search,
        Self::Refresh,
        Self::Link,
        Self::Down,
        Self::Outline,
        Self::Bench,
        Self::Command,
        Self::Run,
        Self::Results,
        Self::Monitor,
        Self::Conversation,
        Self::Test,
        Self::Group,
        Self::Device,
        Self::Role,
        Self::Shield,
        Self::UpArrow,
        Self::DownArrow,
        Self::Pause,
        Self::StepBack,
        Self::StepForward,
        Self::GoToStart,
        Self::GoToEnd,
        Self::StepOver,
        Self::Add,
        Self::Checked,
        Self::Rerun,
        Self::Pack,
        Self::More,
        Self::Unresolved,
        Self::StepInto,
        Self::StepOut,
    ];

    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Menu => "menu.svg",
            Self::Minus => "minus.svg",
            Self::Square => "square.svg",
            Self::Close => "x.svg",
            Self::Left => "panel-left.svg",
            Self::Right => "panel-right.svg",
            Self::Bottom => "panel-bottom.svg",
            Self::Error => "circle-x.svg",
            Self::Warning => "triangle-alert.svg",
            Self::Success => "circle-check.svg",
            Self::Info => "info.svg",
            Self::Prev => "chevron-left.svg",
            Self::Next => "chevron-right.svg",
            Self::Folder => "folder.svg",
            Self::FolderOpen => "folder-open.svg",
            Self::File => "file.svg",
            Self::Search => "search.svg",
            Self::Refresh => "refresh-cw.svg",
            Self::Link => "link.svg",
            Self::Down => "chevron-down.svg",
            Self::Outline => "list.svg",
            Self::Bench => "monitor.svg",
            Self::Command => "terminal.svg",
            Self::Run => "play.svg",
            Self::Results => "clipboard-check.svg",
            Self::Monitor => "activity.svg",
            Self::Conversation => "message-square.svg",
            Self::Test => "flask-conical.svg",
            Self::Group => "group.svg",
            Self::Device => "cpu.svg",
            Self::Role => "plug.svg",
            Self::Shield => "shield.svg",
            Self::UpArrow => "arrow-up.svg",
            Self::DownArrow => "arrow-down.svg",
            Self::Pause => "pause.svg",
            Self::StepBack => "step-back.svg",
            Self::StepForward => "step-forward.svg",
            Self::GoToStart => "skip-back.svg",
            Self::GoToEnd => "skip-forward.svg",
            Self::StepOver => "redo-2.svg",
            Self::Add => "plus.svg",
            Self::Checked => "square-check.svg",
            Self::Rerun => "rotate-ccw.svg",
            Self::Pack => "package.svg",
            Self::Unresolved => "circle-question-mark.svg",
            Self::StepInto => "arrow-down-to-line.svg",
            Self::StepOut => "arrow-up-from-line.svg",
            Self::More => "ellipsis.svg",
        }
    }

    pub const fn bytes(self) -> &'static [u8] {
        match self {
            Self::Menu => include_bytes!("../assets/lucide/menu.svg"),
            Self::Minus => include_bytes!("../assets/lucide/minus.svg"),
            Self::Square => include_bytes!("../assets/lucide/square.svg"),
            Self::Close => include_bytes!("../assets/lucide/x.svg"),
            Self::Left => include_bytes!("../assets/lucide/panel-left.svg"),
            Self::Right => include_bytes!("../assets/lucide/panel-right.svg"),
            Self::Bottom => include_bytes!("../assets/lucide/panel-bottom.svg"),
            Self::Error => include_bytes!("../assets/lucide/circle-x.svg"),
            Self::Warning => include_bytes!("../assets/lucide/triangle-alert.svg"),
            Self::Success => include_bytes!("../assets/lucide/circle-check.svg"),
            Self::Info => include_bytes!("../assets/lucide/info.svg"),
            Self::Prev => include_bytes!("../assets/lucide/chevron-left.svg"),
            Self::Next => include_bytes!("../assets/lucide/chevron-right.svg"),
            Self::Folder => include_bytes!("../assets/lucide/folder.svg"),
            Self::FolderOpen => include_bytes!("../assets/lucide/folder-open.svg"),
            Self::File => include_bytes!("../assets/lucide/file.svg"),
            Self::Search => include_bytes!("../assets/lucide/search.svg"),
            Self::Refresh => include_bytes!("../assets/lucide/refresh-cw.svg"),
            Self::Link => include_bytes!("../assets/lucide/link.svg"),
            Self::Down => include_bytes!("../assets/lucide/chevron-down.svg"),
            Self::Outline => include_bytes!("../assets/lucide/list.svg"),
            Self::Bench => include_bytes!("../assets/lucide/monitor.svg"),
            Self::Command => include_bytes!("../assets/lucide/terminal.svg"),
            Self::Run => include_bytes!("../assets/lucide/play.svg"),
            Self::Results => include_bytes!("../assets/lucide/clipboard-check.svg"),
            Self::Monitor => include_bytes!("../assets/lucide/activity.svg"),
            Self::Conversation => include_bytes!("../assets/lucide/message-square.svg"),
            Self::Test => include_bytes!("../assets/lucide/flask-conical.svg"),
            Self::Group => include_bytes!("../assets/lucide/group.svg"),
            Self::Device => include_bytes!("../assets/lucide/cpu.svg"),
            Self::Role => include_bytes!("../assets/lucide/plug.svg"),
            Self::Shield => include_bytes!("../assets/lucide/shield.svg"),
            Self::UpArrow => include_bytes!("../assets/lucide/arrow-up.svg"),
            Self::DownArrow => include_bytes!("../assets/lucide/arrow-down.svg"),
            Self::Pause => include_bytes!("../assets/lucide/pause.svg"),
            Self::StepBack => include_bytes!("../assets/lucide/step-back.svg"),
            Self::StepForward => include_bytes!("../assets/lucide/step-forward.svg"),
            Self::GoToStart => include_bytes!("../assets/lucide/skip-back.svg"),
            Self::GoToEnd => include_bytes!("../assets/lucide/skip-forward.svg"),
            Self::StepOver => include_bytes!("../assets/lucide/redo-2.svg"),
            Self::Add => include_bytes!("../assets/lucide/plus.svg"),
            Self::Checked => include_bytes!("../assets/lucide/square-check.svg"),
            Self::Rerun => include_bytes!("../assets/lucide/rotate-ccw.svg"),
            Self::Pack => include_bytes!("../assets/lucide/package.svg"),
            Self::Unresolved => include_bytes!("../assets/lucide/circle-question-mark.svg"),
            Self::StepInto => include_bytes!("../assets/lucide/arrow-down-to-line.svg"),
            Self::StepOut => include_bytes!("../assets/lucide/arrow-up-from-line.svg"),
            Self::More => include_bytes!("../assets/lucide/ellipsis.svg"),
        }
    }

    /// A glyph beside body or secondary words (a status item, a diagnostic count, a tree row):
    /// the small icon step ([`crate::metrics::IconSize::Small`]).
    pub fn draw_status(self, theme: Theme, token: Token, metrics: UiMetrics) -> Svg {
        self.draw(theme, token, metrics)
            .size(px(metrics.row_icon_size()))
    }

    /// Color is selected by semantic token, size by validated UI metrics.
    pub fn draw(self, theme: Theme, token: Token, metrics: UiMetrics) -> Svg {
        svg()
            .data(self.bytes())
            .text_color(theme.color(token))
            .size(px(metrics.icon_size()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_indicators_use_four_distinct_icons_and_only_keep_zero_errors_and_warnings() {
        let kinds = DiagnosticKind::ALL;
        assert_eq!(
            kinds.map(DiagnosticKind::shows_zero),
            [true, true, false, false]
        );
        let names = kinds.map(|kind| kind.icon().file_name());
        for (i, name) in names.iter().enumerate() {
            assert!(!names[..i].contains(name));
        }
    }

    // Fixed FNV-1a byte fingerprints of the independently audited upstream
    // release. SHA-256 reference hashes and source URLs are in NOTICE.md.
    // Decimal constants keep byte checks distinct from color literal searches.
    #[test]
    fn all_lucide_bytes_match_the_pinned_upstream_release() {
        let expected = [
            (Icon::Menu, 279, 14237872031883748952_u64),
            (Icon::Minus, 232, 3181638923303299816),
            (Icon::Square, 261, 7780131056077713363),
            (Icon::Close, 260, 7871630523853437371),
            (Icon::Left, 284, 4889003372498836324),
            (Icon::Right, 285, 9033270270074880197),
            (Icon::Bottom, 285, 9632987867619831373),
            (Icon::Error, 293, 5840514949722426121),
            (Icon::Warning, 345, 10470595835298308824),
            (Icon::Success, 273, 16314094037994519442),
            (Icon::Info, 294, 3237313235683934726),
            (Icon::Prev, 238, 11736623158361375497),
            (Icon::Next, 237, 14076937793529305852),
            (Icon::Folder, 342, 15376567016671589867),
            (Icon::FolderOpen, 401, 281864614651198316),
            (Icon::File, 373, 10688330105198510855),
            (Icon::Search, 275, 12639145495968026060),
            (Icon::Refresh, 392, 2981207847092864130),
            (Icon::Link, 359, 1720368786764028846),
            (Icon::Down, 236, 4165691770096967947),
            (Icon::Outline, 353, 5856680091032156459),
            (Icon::Bench, 346, 16126179611538040405),
            (Icon::Command, 261, 16005387692805968525),
            (Icon::Run, 306, 17018754814822697509),
            (Icon::Results, 383, 10534567794211219500),
            (Icon::Monitor, 346, 12571551931569983582),
            (Icon::Conversation, 339, 11103853249935583864),
            (Icon::Test, 383, 6996883872492253013),
            (Icon::Group, 474, 3618253918520183711),
            (Icon::Device, 590, 1376411626535003388),
            (Icon::Role, 363, 5946020119786210925),
            (Icon::Shield, 386, 15643792162836298166),
            (Icon::UpArrow, 261, 10402301471791376492),
            (Icon::DownArrow, 262, 2261719776131271968),
            (Icon::Pause, 313, 5596830618665429359),
            (Icon::StepBack, 336, 6325579236469818524),
            (Icon::StepForward, 333, 6906635581965520797),
            (Icon::GoToStart, 335, 14029046537770482169),
            (Icon::GoToEnd, 333, 15742229794005766472),
            (Icon::StepOver, 308, 8669001350794354774),
            (Icon::Add, 256, 281834768035971035),
            (Icon::Checked, 290, 15440941702224303150),
            (Icon::Rerun, 297, 7783432665466076376),
            (Icon::Pack, 446, 2610211113281972879),
            (Icon::More, 312, 6204029344839129540),
            (Icon::Unresolved, 322, 9189000719556849752),
            (Icon::StepInto, 285, 2896966001135610146),
            (Icon::StepOut, 285, 17544565428350820482),
        ];
        assert_eq!(expected.map(|(icon, _, _)| icon), Icon::ALL);
        for (icon, size, fingerprint) in expected {
            let bytes = icon.bytes();
            assert_eq!(bytes.len(), size, "{} length", icon.file_name());
            let actual = bytes.iter().fold(14695981039346656037_u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(1099511628211)
            });
            assert_eq!(actual, fingerprint, "{} bytes", icon.file_name());
        }
    }
}

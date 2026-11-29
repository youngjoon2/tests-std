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
    More,
}

impl Icon {
    pub const ALL: [Self; 28] = [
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
        Self::More,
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
            Self::Error => "circle-alert.svg",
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
            Self::Outline => "list-tree.svg",
            Self::Bench => "circuit-board.svg",
            Self::Command => "terminal.svg",
            Self::Run => "play.svg",
            Self::Results => "list-checks.svg",
            Self::Monitor => "activity.svg",
            Self::Conversation => "message-square.svg",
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
            Self::Error => include_bytes!("../assets/lucide/circle-alert.svg"),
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
            Self::Outline => include_bytes!("../assets/lucide/list-tree.svg"),
            Self::Bench => include_bytes!("../assets/lucide/circuit-board.svg"),
            Self::Command => include_bytes!("../assets/lucide/terminal.svg"),
            Self::Run => include_bytes!("../assets/lucide/play.svg"),
            Self::Results => include_bytes!("../assets/lucide/list-checks.svg"),
            Self::Monitor => include_bytes!("../assets/lucide/activity.svg"),
            Self::Conversation => include_bytes!("../assets/lucide/message-square.svg"),
            Self::More => include_bytes!("../assets/lucide/ellipsis.svg"),
        }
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
            (Icon::Error, 332, 4148349938001925859),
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
            (Icon::Outline, 355, 7734960549228133724),
            (Icon::Bench, 408, 8254801228068730083),
            (Icon::Command, 261, 16005387692805968525),
            (Icon::Run, 306, 17018754814822697509),
            (Icon::Results, 336, 6298193775176657070),
            (Icon::Monitor, 346, 12571551931569983582),
            (Icon::Conversation, 339, 11103853249935583864),
            (Icon::More, 312, 6204029344839129540),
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

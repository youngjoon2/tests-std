//! The fixed strings and bounds of contract 48 other than the window-close confirmation,
//! written by hand (S2-CGa row 2; S2-CG plan 6.2, `ux.md` 2.1.2 "파일 찾기", 7.1, 11).

/// The command ids, the finder's last-row label and the finder's bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract48Strings {
    /// The registrant's command that `ctrl-p` runs, and the id of the file finder.
    pub file_finder: &'static str,
    /// The registrant's command that `ctrl-,` runs (`설정: 설정 열기`).
    pub settings_open: &'static str,
    /// The label of a last row of a finder that cannot be chosen and says that rows are left
    /// out, `[English, Korean]`.
    pub finder_more: [&'static str; 2],
    /// `(more, [English, Korean])`: the reason of that row when `more` matches are left out.
    pub finder_more_reasons: Vec<(usize, [&'static str; 2])>,
    /// The rows a finder's picker gets for one query.
    pub finder_results_max: usize,
    /// The most items filtered and ranked in the query handler.
    pub finder_foreground_max: usize,
    /// The most scalars of the excerpt of a layout text that does not decode.
    pub layout_text_excerpt_max: usize,
}

pub fn expected_contract48_strings() -> Contract48Strings {
    Contract48Strings {
        file_finder: "shell.finder.file",
        settings_open: "shell.settings.open",
        finder_more: ["More", "더 있음"],
        finder_more_reasons: vec![(1, ["1 more", "외 1개"]), (52, ["52 more", "외 52개"])],
        finder_results_max: 200,
        finder_foreground_max: 2_000,
        layout_text_excerpt_max: 32,
    }
}

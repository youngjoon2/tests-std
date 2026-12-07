//! The next action of a reason a person can fix (package UXR-FLOW, review P2 and U3): one step
//! from the place that shows `쓸 수 없음(이유)` (a notice, a panel's reason line) to the place
//! where the person fixes it. An action opens a window, a setting or a file; it never picks a
//! value, allows, arms or answers for the person (PRD-6, ADR 0045: even a single DUT profile is
//! not picked).

use std::path::Path;
use std::sync::Arc;

use hbs_workspace::SettingKey;

/// What the next action of a reason opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextAction {
    /// The DUT profile finder, the status bar's DUT button's: the person picks one.
    PickDutProfile,
    /// The bench file finder, the status bar's bench button's (package UXR-T2): the person picks
    /// one.
    PickBenchFile,
    /// The target's choice, the status bar's target button's (package UXR-RUN, `ux.md` 7
    /// 「직행 시작」): the person picks one.
    PickTarget,
    /// The settings window at one item: its category, its name in the search field.
    Setting(SettingKey),
    /// The tab of a file, opened when it is not open.
    OpenFile(Arc<Path>),
    /// The bench panel, where the person keeps the arming (no key: ADR 0065).
    ShowBenchPanel,
}

impl NextAction {
    /// The words of the action's button, in `lang`.
    pub fn label_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            NextAction::PickDutProfile => lang
                .label("Choose DUT profile…", "DUT 프로필 고르기…")
                .to_owned(),
            NextAction::PickBenchFile => lang
                .label("Choose bench file…", "벤치 파일 고르기…")
                .to_owned(),
            NextAction::PickTarget => lang.label("Choose target…", "대상 고르기…").to_owned(),
            NextAction::Setting(key) => {
                let name = hbs_view_settings::settings_item(*key).label_in(lang);
                hbs_ui::ui_format!(lang, "Open setting · {name}", "설정 열기 · {name}")
            }
            NextAction::OpenFile(path) => {
                let name = file_name(path);
                hbs_ui::ui_format!(lang, "Open {name}", "{name} 열기")
            }
            NextAction::ShowBenchPanel => lang
                .label("Go to bench panel", "벤치 패널로 가기")
                .to_owned(),
        }
    }
}

/// The file name of `path`, or the whole path when it has none.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

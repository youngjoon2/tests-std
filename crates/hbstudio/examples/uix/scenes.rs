use super::Result;
use gpui::{AnyWindowHandle, App, Entity, Window};
use hbs_shell::{Shell, ShellOverlay};
use hbstudio::Assembly;
use std::path::Path;

pub(super) const RESULTS_FOLDER: &str = "20260101T000000Z-00000001";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Welcome,
    Menu,
    ViewMenu,
    Project,
    Folders,
    Outline,
    Problems,
    Author,
    CsvTable,
    CsvRefused,
    DutForm,
    Steps,
    Diagram,
    RunSettings,
    Debug,
    Results,
    /// The open record walk of the rails record with its line in the source (package UXR-W3K,
    /// ACC-7.51: the owner sees the source follow and the mark).
    ResultsWalk,
    Bench,
    Wizard,
    Monitor,
    /// The monitor's header menu, open (J96 10: its captures count and are in the gallery).
    MonitorMenu,
    Conversation,
    Review,
    Packs,
    Settings,
    Palette,
}
impl Scene {
    pub const ALL: [Self; 26] = [
        Self::Welcome,
        Self::Menu,
        Self::ViewMenu,
        Self::Project,
        Self::Folders,
        Self::Outline,
        Self::Problems,
        Self::Author,
        Self::CsvTable,
        Self::CsvRefused,
        Self::DutForm,
        Self::Steps,
        Self::Diagram,
        Self::RunSettings,
        Self::Debug,
        Self::Results,
        Self::ResultsWalk,
        Self::Bench,
        Self::Wizard,
        Self::Monitor,
        Self::MonitorMenu,
        Self::Conversation,
        Self::Review,
        Self::Packs,
        Self::Settings,
        Self::Palette,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Welcome => "uc01-welcome",
            Self::Menu => "uc02-menu",
            Self::ViewMenu => "uc02-menu-view",
            Self::Project => "uc03-project",
            Self::Folders => "uc03-folders",
            Self::Outline => "uc03-outline",
            Self::Problems => "uc04-problems",
            Self::Author => "uc04-source",
            Self::CsvTable => "uc04-csv-table",
            Self::CsvRefused => "uc04-csv-refused",
            Self::DutForm => "uc09-dut-form",
            Self::Steps => "uc05-steps",
            Self::Diagram => "uc05-diagram",
            Self::RunSettings => "uc06-run-settings",
            Self::Debug => "uc07-debug",
            Self::Results => "uc08-results",
            Self::ResultsWalk => "uc08-results-walk",
            Self::Bench => "uc09-bench",
            Self::Wizard => "uc09-setup",
            Self::Monitor => "uc10-monitor",
            Self::MonitorMenu => "uc10-monitor-menu",
            Self::Conversation => "uc11-conversation",
            Self::Review => "uc11-review",
            Self::Packs => "uc12-packs",
            Self::Settings => "uc13-settings",
            Self::Palette => "uc14-palette",
        }
    }
    pub fn parse(name: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|scene| scene.name() == name)
            .ok_or_else(|| format!("Unknown scene: {name}"))
    }

    /// Zoom variants available in one theme (either language) of the capture matrix. Every zoomed
    /// scene has its +4 in both languages and both themes (package FU3-UI); the -2 of the
    /// source and bench scenes is One Dark in both languages.
    pub fn zooms(self, theme: &str) -> &'static [i32] {
        match (self, theme) {
            (Self::Author | Self::Bench, "dark") => &[0, 4, -2],
            (
                Self::Author
                | Self::Bench
                | Self::Menu
                | Self::Problems
                | Self::CsvTable
                | Self::CsvRefused
                | Self::Steps
                | Self::Diagram
                | Self::RunSettings
                | Self::Debug
                | Self::Results
                | Self::Monitor
                | Self::MonitorMenu
                | Self::Conversation
                | Self::Review
                | Self::Packs
                | Self::Settings
                | Self::Palette,
                _,
            ) => &[0, 4],
            _ => &[0],
        }
    }

    pub fn capture_name(self, language: &str, theme: &str, zoom: i32) -> String {
        let base = format!("{}-{language}-{theme}", self.name());
        if zoom == 0 {
            base
        } else {
            format!("{base}-zoom{zoom:+}")
        }
    }

    pub fn show(
        self,
        app: &Entity<Assembly>,
        shell: &Entity<Shell>,
        project: &Path,
        w: &mut Window,
        cx: &mut App,
    ) -> Result<()> {
        let panel = |id, w: &mut Window, cx: &mut App| {
            shell
                .update(cx, |s, cx| s.activate_panel(id, false, w, cx))
                .map_err(|e| format!("Panel {id}: {e:?}"))
        };
        let command = |id, w: &mut Window, cx: &mut App| {
            shell
                .update(cx, |s, cx| s.run_command(id, w, cx))
                .map_err(|e| format!("Command {id}: {e:?}"))
        };
        let source_text = match self {
            Self::Outline | Self::Project | Self::CsvRefused => {
                Some("test Boot banner and current")
            }
            Self::CsvTable => Some("test 1"),
            Self::Author => Some("uart.line"),
            Self::Menu
            | Self::ViewMenu
            | Self::Folders
            | Self::Bench
            | Self::Conversation
            | Self::Review => Some("expect uart.line"),
            _ => None,
        };
        if let Some(needle) = source_text {
            let a = app.read(cx);
            let tab = shell.read(cx).active_tab().ok_or("Missing document tab")?;
            let source = a.source_view(&tab).ok_or("Missing source view")?;
            let doc = a
                .models()
                .documents()
                .read(cx)
                .snapshot(source.read(cx).document())
                .ok_or("Missing boot document")?;
            let at = doc
                .text
                .as_str()
                .find(needle)
                .ok_or_else(|| format!("No source line for {needle}"))?;
            let end = if self == Self::Author {
                at + needle.len()
            } else {
                at
            };
            let target = hbs_workspace::NavTarget::Range {
                range: hbs_text::ByteRange { start: at, end },
                revision: Some(doc.revision),
            };
            source
                .update(cx, |v, cx| v.reveal(&target, w, cx))
                .map_err(|e| format!("Reveal {needle}: {e:?}"))?;
        }
        match self {
            Self::Welcome => Ok(()),
            Self::Menu | Self::ViewMenu => {
                let menu = shell.read(cx).menu();
                let group = if self == Self::ViewMenu {
                    "View"
                } else {
                    "File"
                };
                let index = menu
                    .read(cx)
                    .groups()
                    .iter()
                    .position(|(title, _)| title.english == group)
                    .ok_or_else(|| format!("Missing {group} menu group"))?;
                menu.update(cx, |m, cx| m.select_group(index, w, cx));
                Ok(())
            }
            Self::Project | Self::Folders => panel("hbstudio.panel.explorer", w, cx),
            Self::Problems => panel(hbstudio::PANEL_PROBLEMS, w, cx),
            Self::Outline => panel("hbstudio.panel.outline", w, cx),
            Self::Author => panel(hbstudio::PANEL_COMMAND, w, cx),
            Self::CsvTable | Self::CsvRefused | Self::DutForm => {
                let id = self.document_subview().ok_or("Missing scene subview")?;
                let id = hbs_shell::SubviewId::new(id).ok_or("Empty scene subview")?;
                let tab = shell.read(cx).active_tab().ok_or("Missing document")?;
                shell
                    .update(cx, |shell, cx| shell.set_subview(&tab, &id, w, cx))
                    .map_err(|e| format!("Selecting scene subview: {e:?}"))
            }
            Self::Steps => command(hbstudio::COMMAND_VIEW_STEPS, w, cx),
            Self::Diagram => command(hbstudio::COMMAND_VIEW_DIAGRAM, w, cx),
            Self::RunSettings => command(hbs_shell::RUN_START, w, cx),
            Self::Debug | Self::Monitor | Self::MonitorMenu => panel(
                if self == Self::Debug {
                    hbstudio::PANEL_RUN
                } else {
                    "hbstudio.panel.monitor"
                },
                w,
                cx,
            ),
            Self::Results | Self::ResultsWalk => panel(hbstudio::PANEL_RESULTS, w, cx),
            Self::Bench => panel("hbstudio.panel.bench", w, cx),
            Self::Wizard => command(hbstudio::COMMAND_BENCH_SETUP, w, cx),
            Self::Conversation | Self::Review => {
                super::simulation::conversation(app, project, cx)?;
                if self == Self::Review {
                    panel("hbstudio.panel.review", w, cx)?;
                }
                panel("hbstudio.panel.conversation", w, cx)
            }
            Self::Packs => command("hbstudio.panel.packs", w, cx),
            Self::Settings => command(hbs_shell::SETTINGS_OPEN, w, cx),
            Self::Palette => {
                shell
                    .update(cx, |s, cx| s.toggle_palette(w, cx))
                    .map_err(|e| format!("Opening palette: {e:?}"))?;
                let picker = shell.read(cx).palette().ok_or("Missing palette")?;
                let lang = app
                    .read(cx)
                    .models()
                    .settings()
                    .read(cx)
                    .snapshot()
                    .language();
                picker
                    .read(cx)
                    .input()
                    .update(cx, |i, cx| i.set_value(lang.label("Run", "실행"), w, cx))
                    .map_err(|e| format!("Palette search: {e:?}"))
            }
        }
    }

    fn document_subview(self) -> Option<&'static str> {
        match self {
            Self::CsvTable | Self::CsvRefused => Some("hbstudio.view.test-format"),
            Self::DutForm => Some("hbstudio.view.form"),
            _ => None,
        }
    }

    pub fn ready(self, app: &Assembly, cx: &App) -> Option<AnyWindowHandle> {
        if self == Self::Settings {
            return app.settings_window();
        }
        let shell = app.shell()?;
        let shell = shell.read(cx);
        let panel = |id: &str| {
            shell
                .state()
                .regions
                .iter()
                .any(|r| r.open && r.active_panel.as_deref() == Some(id))
        };
        let subview = |id: &str| {
            shell
                .active_tab()
                .and_then(|tab| shell.subview(&tab))
                .is_some_and(|s| s.as_str() == id)
        };
        let ready = match self {
            Self::Welcome => app.welcome_view().is_some(),
            Self::Menu | Self::ViewMenu => {
                let menu = shell.menu().read(cx);
                menu.is_open() && menu.built_item_count() > 0
            }
            Self::Project => {
                panel("hbstudio.panel.explorer")
                    && app
                        .explorer()?
                        .read(cx)
                        .frame(cx)
                        .tree?
                        .rows
                        .iter()
                        .any(|row| {
                            row.selected && row.label.as_deref() == Some("Boot banner and current")
                        })
            }
            Self::Folders => {
                let explorer = app.explorer()?.read(cx).frame(cx);
                panel("hbstudio.panel.explorer")
                    && explorer.rows.iter().any(|row| {
                        matches!(
                            row.kind,
                            hbs_view_explorer::ExplorerRowKind::Folder { expanded: true }
                        ) && row.label.as_ref() == "tests"
                    })
                    && explorer
                        .rows
                        .iter()
                        .any(|row| row.label.as_ref() == "Boot banner and current")
            }
            Self::Outline => {
                let outline = app.outline()?.read(cx).frame(cx);
                panel("hbstudio.panel.outline")
                    && outline.state == hbs_view_source::OutlineState::Rows
                    && !outline.stale
                    && outline.rows.get(outline.caret_row?)?.label.as_ref()
                        == "Boot banner and current"
            }
            Self::Author => {
                let source = app.source_view(&shell.active_tab()?)?.read(cx).frame(cx);
                let selection = source.text()?.as_str().get(source.selection().range());
                selection == Some("uart.line")
                    && subview(hbstudio::SUBVIEW_SOURCE)
                    && panel(hbstudio::PANEL_COMMAND)
                    && panel(hbstudio::PANEL_RUN)
            }
            Self::Problems => {
                let issues = app.problems_view()?.read(cx).frame(cx);
                panel(hbstudio::PANEL_PROBLEMS)
                    && issues.files?.iter().any(|file| {
                        file.path.ends_with("tests/diagnostic.hbt")
                            && file
                                .rows
                                .iter()
                                .any(|row| row.kind.as_ref() == "unresolved" && row.line == 5)
                    })
            }
            Self::CsvTable | Self::CsvRefused => {
                let tab = shell.active_tab()?;
                let view = shell
                    .subview_body_for_test(&tab)?
                    .downcast::<hbs_view_source::TestFormatView>()
                    .ok()?;
                let (table, cells) = view.read(cx).csv_frame(cx)?;
                let columns = if self == Self::CsvTable { 8 } else { 4 };
                subview(self.document_subview()?)
                    && table.columns.len() == columns
                    && table.selected == Some(0)
                    && !cells.is_empty()
            }
            Self::DutForm => subview(self.document_subview()?),
            Self::Steps => subview(hbstudio::SUBVIEW_STEPS),
            Self::Diagram => subview(hbstudio::SUBVIEW_DIAGRAM),
            Self::RunSettings => app.run_settings()?.read(cx).frame().files.is_some(),
            Self::Debug => {
                panel(hbstudio::PANEL_RUN) && app.run_panel()?.read(cx).frame().debug.is_some()
            }
            Self::Results => {
                let results = app.results_view()?;
                let results = results.read(cx);
                let frame = results.frame();
                let hbs_runs::HistoryState::Ready(entries) = frame.history? else {
                    return None;
                };
                let [entry, _, _] = entries.as_ref() else {
                    return None;
                };
                let header = entry.header.as_ref()?;
                let shown = frame.shown?;
                let lang = app.models().settings().read(cx).snapshot().language();
                let chips = [
                    ("00:00 UTC", "board_a", lang.label("1 failed", "실패 1")),
                    ("17:31 UTC", "rig_a", lang.label("2 passed", "통과 2")),
                    ("16:05 UTC", "board_a", lang.label("Stopped", "정지 완료")),
                ];
                panel(hbstudio::PANEL_RESULTS)
                    && matches!(
                        entry.state,
                        hbs_runs::EntryState::Recorded { complete: true, .. }
                    )
                    && entry.folder == shown.folder
                    && entry.started_utc.as_deref() == Some(header.started_utc.as_str())
                    && format!("{}-{}", header.started_utc, header.run) == RESULTS_FOLDER
                    && frame.history_rows.len() == chips.len()
                    && frame.history_rows.iter().zip(chips).enumerate().all(
                        |(i, (row, (utc, dut, chip)))| {
                            let source = lang.label("Simulation", "시뮬레이션");
                            let expected = format!("{utc} · {source} · {dut}");
                            row.selected == (i == 0)
                                && row.label.as_deref() == Some(expected.as_str())
                                && row.detail.as_deref() == Some(chip)
                                && entries[i].header.as_ref().is_some_and(|header| {
                                    results.history_tooltip(i).is_some_and(|tip| {
                                        tip.contains(header.started_utc.as_str())
                                    })
                                })
                        },
                    )
                    && results
                        .history_tooltip(0)
                        .is_some_and(|raw| raw.contains(header.started_utc.as_str()))
                    && frame.visible_rows.iter().any(|row| {
                        row.label
                            .as_ref()
                            .is_some_and(|text| text.contains("Rail and measurements"))
                    })
                    && shown.rows.iter().any(|row| {
                        row.verdict == hbs_schema::Verdict::Fail
                            && row.title.as_ref() == "expect main.current in 1 A .. 2 A"
                            && !row.evidence.is_empty()
                    })
            }
            Self::ResultsWalk => {
                // The walk stands at a line of `tests/rails.hbt` the source shows with the mark
                // and `기록 · {n}줄`, the tab active (package UXR-W3K).
                let results = app.results_view()?;
                let frame = results.read(cx).frame();
                let tab = app.shell()?.read(cx).active_tab()?;
                let (line, words) = app.source_view(&tab)?.read(cx).plan_position();
                let record = app.models().settings().read(cx).snapshot().language();
                let record = record.label("Record · ", "기록 · ");
                (panel(hbstudio::PANEL_RESULTS)
                    && frame.walking
                    && line.is_some()
                    && words.is_some_and(|w| w.starts_with(record)))
                .then_some(())?;
                true
            }
            Self::Bench => {
                panel("hbstudio.panel.bench")
                    && app
                        .models()
                        .context()
                        .read(cx)
                        .snapshot()
                        .bench
                        .as_ref()?
                        .ends_with("benches/desk3.bench.toml")
            }
            Self::Wizard => {
                matches!(shell.overlay(), Some(ShellOverlay::Dialog { id }) if id.as_str() == "hbstudio.setup")
            }
            Self::Monitor | Self::MonitorMenu => {
                let rows = app.monitor_panel()?.read(cx).rows();
                let has_band = |name: &str| {
                    rows.iter().any(|row| {
                        row.cells
                            .as_ref()
                            .is_some_and(|cells| cells[0].as_ref() == name)
                            && row.strip.as_ref().is_some_and(|series| {
                                use hbs_ui::debug_display::StripSample::Level;
                                matches!(series.samples(), [Level(_), Level(_), Level(_)])
                            })
                    })
                };
                panel("hbstudio.panel.monitor")
                    && has_band("main.current.value")
                    && has_band("main.voltage.value")
            }
            Self::Conversation => {
                panel("hbstudio.panel.conversation")
                    && subview(hbstudio::SUBVIEW_SOURCE)
                    && !app
                        .models()
                        .assist()
                        .read(cx)
                        .conversation()
                        .permissions
                        .is_empty()
            }
            Self::Review => {
                panel("hbstudio.panel.conversation")
                    && panel("hbstudio.panel.review")
                    && app.review_panel()?.read(cx).row_changes(0, cx).is_some()
            }
            Self::Packs => panel("hbstudio.panel.packs"),
            Self::Settings => unreachable!(),
            Self::Palette => shell.palette().is_some(),
        };
        ready.then(|| app.main_window()).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::Scene;
    use std::collections::BTreeSet;

    #[test]
    fn capture_matrix_has_104_default_and_76_zoomed_files() {
        let mut defaults = BTreeSet::new();
        let mut zoomed = BTreeSet::new();
        for scene in Scene::ALL {
            for language in ["en", "ko"] {
                for theme in ["dark", "light"] {
                    let zooms = scene.zooms(theme);
                    assert!(zooms.contains(&0), "{} {language} {theme}", scene.name());
                    for &zoom in zooms {
                        let files = if zoom == 0 {
                            &mut defaults
                        } else {
                            &mut zoomed
                        };
                        assert!(files.insert(scene.capture_name(language, theme, zoom)));
                    }
                }
            }
        }
        // 26 scenes by default and 18 scenes at +4 in two languages and two themes, and the
        // source and bench scenes at -2 in two languages of One Dark. The monitor's open header
        // menu is a scene of its own (J96 10): before, its captures were written beside the
        // matrix and left out of its count and the gallery. The record walk's scene (package
        // UXR-W3K) has no zoom of its own.
        assert_eq!((defaults.len(), zoomed.len()), (104, 18 * 4 + 2 * 2));
        assert!(defaults.is_disjoint(&zoomed));
        for file in [
            "uc04-csv-refused-en-dark-zoom+4",
            "uc11-review-en-dark-zoom+4",
            "uc04-problems-en-dark-zoom+4",
            "uc07-debug-ko-dark-zoom+4",
            "uc07-debug-en-light-zoom+4",
            "uc07-debug-ko-light-zoom+4",
            "uc04-source-ko-light-zoom+4",
            "uc09-bench-en-light-zoom+4",
            "uc10-monitor-menu-ko-light-zoom+4",
        ] {
            assert!(zoomed.contains(file), "{file}");
        }
        for file in ["uc04-source-en-light-zoom-2", "uc01-welcome-en-dark-zoom+4"] {
            assert!(!zoomed.contains(file), "{file}");
        }
    }
}

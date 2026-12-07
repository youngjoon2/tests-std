//! The fixed registrations of the assembly, made in `Assembly::start` and held until the main
//! window (`hbstudio.md` 49.3 item 1, 49.11, 49.21, 49.22): the panel `탐색` on the left and,
//! when the models hold the analysis, the panel `개요` after it, the command panel and the problems panel; the three status items in the
//! order of `STATUS_ITEMS`; the commands of `COMMANDS`, then those of parts 2 and 3; the
//! entries of `MENU`.
//!
//! The factories run inside `Shell::new`, in the main window's builder, while the assembly may
//! be updating: they never touch the assembly. They take the window's appearance from
//! [`WindowParts`] and leave the views they made there; the assembly takes them out when the
//! window has opened.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, WeakEntity, Window,
};
use hbs_shell::{
    Availability, Command, CommandContext, FILE_FINDER, FinderId, OneLine, Panel, Region,
    RegistrationError, Registry, StatusItem, UNAVAILABLE_NO_DOCUMENT_TAB,
};
use hbs_ui::UiAppearance;
use hbs_ui::editor::{ClipboardRefusal, EditorAction};
use hbs_ui::icons::Icon;
use hbs_ui::metrics::FontSize;
use hbs_ui::theme::ThemeMode;
use hbs_view_explorer::{
    EXPLORER_TRUNCATED, EXPLORER_UNREADABLE, ExplorerServices, ExplorerView, create_explorer,
};
use hbs_view_source::{OUTLINE_TITLE, OutlineView, SourceServices, SourceView};
use hbs_workspace::{
    ProjectState, SettingKey, SettingState, SettingValue, SettingsFile, SettingsSnapshot,
    ThemeModeSetting,
};

use super::tabs::TabViews;
use super::{Assembly, Models};
use crate::commands::{
    COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE, COMMAND_OPEN_SETTINGS_FILE, COMMAND_RESCAN,
    UNAVAILABLE_NO_FOLDER, UNAVAILABLE_NO_SETTINGS_FILE, UNAVAILABLE_NO_SETTINGS_FOLDER,
    UNAVAILABLE_PENDING,
};
use crate::commands_part2::{
    COMMAND_EDITOR_COMPLETIONS, COMMAND_EDITOR_NEXT_DIAGNOSTIC, COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC,
    COMMAND_EDITOR_QUICK_FIX,
};
use crate::items::{Item, StatusItemView};
use crate::status::STATUS_ITEMS;

#[path = "assembly_headers.rs"]
mod headers;

/// The id of the panel `탐색` (49.3 item 1). The shell keeps it in the layout state as the
/// left region's active panel; it is not a word anyone reads [출발점].
pub(super) const EXPLORER_PANEL: &str = "hbstudio.panel.explorer";

/// The id of the panel `개요` (49.22 item 1), in the form of [`EXPLORER_PANEL`]; not a word
/// anyone reads [출발점].
pub(super) const OUTLINE_PANEL: &str = "hbstudio.panel.outline";

/// The placeholder of the file finder's query field [출발점]: the second half of the command
/// title `파일: 파일 찾기` (`File: Find file`), as the settings window's search field says
/// `설정 찾기`.
pub(super) const FINDER_PLACEHOLDER: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Find file", "파일 찾기");
/// The line of a file finder whose query matches no file [출발점], in the form of the palette's
/// `일치하는 명령 없음` and the settings window's `일치하는 설정 없음`.
pub(super) const FINDER_EMPTY: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("No matching files", "일치하는 파일 없음");

/// The theme mode and the two font sizes a window is drawn with (49.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) mode: ThemeMode,
    pub(super) depth: hbs_ui::ButtonDepth,
    pub(super) language: hbs_ui::UiLanguage,
    pub(super) ui: FontSize,
    pub(super) content: FontSize,
}

impl Look {
    /// The look the settings give: a value that is `Unset`, `Unknown` or `Invalid` is drawn
    /// with the default of `quality-rules.md` 2 (49.9). The workspace's font range and
    /// defaults are the kit's (`surface/facts.rs`), so a size it gives is a kit size.
    pub(super) fn of(snapshot: &SettingsSnapshot) -> Look {
        let size = |key: SettingKey, default: FontSize| match snapshot.values.get(key.index()) {
            Some(SettingState::Set(SettingValue::Px(px))) => i32::try_from(*px)
                .ok()
                .and_then(|px| FontSize::new(px).ok())
                .unwrap_or(default),
            _ => default,
        };
        Look {
            language: match snapshot.language() {
                hbs_workspace::Language::English => hbs_ui::UiLanguage::English,
                hbs_workspace::Language::Korean => hbs_ui::UiLanguage::Korean,
            },
            depth: match snapshot.button_depth() {
                hbs_workspace::ButtonDepthSetting::Flat => hbs_ui::ButtonDepth::Flat,
                hbs_workspace::ButtonDepthSetting::Bevel => hbs_ui::ButtonDepth::Bevel,
                hbs_workspace::ButtonDepthSetting::SoftShadow => hbs_ui::ButtonDepth::SoftShadow,
                hbs_workspace::ButtonDepthSetting::Gradient => hbs_ui::ButtonDepth::Gradient,
            },
            mode: match snapshot.theme_mode() {
                ThemeModeSetting::System => ThemeMode::System,
                ThemeModeSetting::Light => ThemeMode::Light,
                ThemeModeSetting::Dark => ThemeMode::Dark,
            },
            ui: size(SettingKey::UiFontSize, FontSize::UI_DEFAULT),
            content: size(SettingKey::ContentFontSize, FontSize::CONTENT_DEFAULT),
        }
    }
}

/// What the factories of the main window share with the assembly.
pub(super) struct WindowParts {
    pub(super) conversation: RefCell<Option<Entity<hbs_view_conversation::ConversationPanel>>>,
    pub(super) review: RefCell<Option<Entity<hbs_view_review::ReviewPanel>>>,
    pub(super) monitor: RefCell<Option<Entity<hbs_view_monitor::MonitorPanel>>>,
    pub(super) packs: RefCell<Option<Entity<hbs_view_packs::PacksPanel>>>,

    pub(super) bench: RefCell<Option<Entity<hbs_view_bench::BenchPanel>>>,
    pub(super) welcome: RefCell<Option<Entity<hbs_view_welcome::WelcomeView>>>,
    pub(super) run: RefCell<Option<Entity<hbs_view_run::RunPanel>>>,
    pub(super) results: RefCell<Option<Entity<hbs_view_results::ResultsView>>>,
    /// The look the main window opens with.
    look: Cell<Look>,
    /// The main window's appearance: made by the first that asks for it in the builder.
    appearance: RefCell<Option<Entity<UiAppearance>>>,
    pub(super) explorer: RefCell<Option<Entity<ExplorerView>>>,
    /// The outline panel's view; made only when the panel is registered (49.22).
    pub(super) outline: RefCell<Option<Entity<OutlineView>>>,
    pub(super) command: RefCell<Option<Entity<hbs_view_command::CommandView>>>,
    pub(super) problems: RefCell<Option<Entity<hbs_view_problems::ProblemsView>>>,
    /// The 「찾기」 panel's view (package UXR-NAV); made only when the panel is registered.
    pub(super) search: RefCell<Option<Entity<hbs_view_explorer::SearchView>>>,
    /// How many places the location history holds back and forward (package UXR-NAV): what
    /// the availability of `보기: 뒤로` and `보기: 앞으로` reads.
    pub(super) history_back: Cell<usize>,
    /// How many closed tabs `탭: 닫은 탭 다시 열기` may open (package UXR-WORK).
    pub(super) closed_tabs: Cell<usize>,
    pub(super) history_forward: Cell<usize>,
    /// Live document editors and their optional named subviews, used by command availability.
    pub(super) documents: RefCell<HashMap<hbs_shell::TabId, DocumentViews>>,
    pub(super) items: RefCell<Vec<(Item, Entity<StatusItemView>)>>,
    /// How many recent folders the assembly holds, for `프로젝트: 최근 폴더 열기`'s check.
    pub(super) recent: Cell<usize>,
    pub(super) recent_paths: RefCell<Vec<gpui::SharedString>>,
}

pub(super) struct DocumentViews {
    pub(super) source: Entity<SourceView>,
    pub(super) kind: Option<TabViews>,
}

impl WindowParts {
    pub(super) fn tab_kind(&self, tab: &hbs_shell::TabId) -> Option<TabViews> {
        self.documents.borrow().get(tab)?.kind
    }

    pub(super) fn new(look: Look) -> WindowParts {
        WindowParts {
            look: Cell::new(look),
            conversation: Default::default(),
            review: Default::default(),
            monitor: RefCell::default(),
            packs: RefCell::default(),
            bench: RefCell::default(),
            welcome: RefCell::default(),
            run: RefCell::default(),
            results: RefCell::default(),
            appearance: RefCell::new(None),
            explorer: RefCell::new(None),
            outline: RefCell::new(None),
            command: RefCell::default(),
            problems: RefCell::default(),
            search: RefCell::default(),
            history_back: Cell::new(0),
            closed_tabs: Cell::new(0),
            history_forward: Cell::new(0),
            documents: RefCell::default(),
            items: RefCell::new(Vec::new()),
            recent: Cell::new(0),
            recent_paths: RefCell::default(),
        }
    }

    /// Makes the look the main window opens with `look`.
    pub(super) fn set_look(&self, look: Look) {
        self.look.set(look);
    }

    /// The look the main window opens with.
    pub(super) fn look(&self) -> Look {
        self.look.get()
    }

    /// The main window's appearance, once the builder made it.
    pub(super) fn made_appearance(&self) -> Option<Entity<UiAppearance>> {
        self.appearance.borrow().clone()
    }

    /// The main window's appearance. The main window's builder asks first, so it makes it in
    /// that window with the look held; the factories that run in `Shell::new` get the same.
    pub(super) fn appearance(&self, window: &mut Window, cx: &mut App) -> Entity<UiAppearance> {
        if let Some(appearance) = self.appearance.borrow().as_ref() {
            return appearance.clone();
        }
        let look = self.look.get();
        let appearance = cx.new(|cx| {
            let mut appearance = UiAppearance::new(look.mode, look.ui, look.content, window, cx);
            appearance.set_language(look.language, cx);
            appearance.set_depth(look.depth, cx);
            appearance
        });
        *self.appearance.borrow_mut() = Some(appearance.clone());
        appearance
    }
}

/// The one-line texts the shell takes as checked values (`OneLine`, `FinderId`), checked once
/// at the start. A constant the shell would refuse is a registration refusal (49.3 item 1:
/// this crate's defect, which the start tests catch).
pub(super) struct Fixed {
    pub(super) author_dialog: hbs_shell::DialogId,
    pub(super) run_dialog: hbs_shell::DialogId,
    no_engine: OneLine,
    no_selection: OneLine,
    no_clipboard_text: OneLine,
    running: OneLine,
    pub(super) no_folder: OneLine,
    pub(super) unreadable: OneLine,
    pub(super) no_settings_folder: OneLine,
    pub(super) no_settings_file: OneLine,
    pub(super) pending: OneLine,
    pub(super) no_document_tab: OneLine,
    pub(super) no_packs: OneLine,
    pub(super) no_subviews: OneLine,
    pub(super) no_such_view: OneLine,
    pub(super) format_id: hbs_shell::SubviewId,
    pub(super) csv_label: OneLine,
    pub(super) hbt_label: OneLine,
    pub(super) view_ids: [hbs_shell::SubviewId; 3],
    pub(super) view_labels: [OneLine; 3],
    pub(super) dut_finder: FinderId,
    pub(super) dut_placeholder: OneLine,
    pub(super) bench_finder: FinderId,
    pub(super) bench_placeholder: OneLine,
    pub(super) form_id: hbs_shell::SubviewId,
    pub(super) form_label: OneLine,
    pub(super) finder: FinderId,
    pub(super) finder_placeholder: OneLine,
    pub(super) finder_empty: OneLine,
    pub(super) truncated: OneLine,
    /// The finder over the recent folders (FR-UXA-36, FR-GAP-16).
    pub(super) recent_finder: FinderId,
    pub(super) recent_placeholder: OneLine,
    pub(super) recent_empty: OneLine,
    pub(super) no_recent: OneLine,
    pub(super) no_session: OneLine,
    pub(super) closing_session: OneLine,
}

impl Fixed {
    pub(super) fn new() -> Result<Fixed, RegistrationError> {
        let bilingual = |en, ko| OneLine::bilingual(en, ko).ok_or(RegistrationError::InvalidTitle);
        let phrase = |words: hbs_ui::UiPhrase| bilingual(words.english, words.korean);
        let line = |text: &'static str| OneLine::new(text).ok_or(RegistrationError::InvalidTitle);
        let view_id = |text: &'static str| {
            hbs_shell::SubviewId::new(text).ok_or(RegistrationError::EmptyName)
        };
        Ok(Fixed {
            author_dialog: hbs_shell::DialogId::new(super::author::COMMAND)
                .ok_or(RegistrationError::EmptyName)?,
            run_dialog: hbs_shell::DialogId::new(crate::RUN_SETTINGS_DIALOG)
                .ok_or(RegistrationError::EmptyName)?,
            no_engine: bilingual("engine location unknown", "엔진 자리를 모름")?,
            running: bilingual("running", "실행 중")?,
            no_selection: phrase(ClipboardRefusal::NoSelection.phrase())?,
            no_clipboard_text: phrase(ClipboardRefusal::NoText.phrase())?,
            no_folder: bilingual("no open folder", UNAVAILABLE_NO_FOLDER)?,
            unreadable: bilingual("cannot read folder", EXPLORER_UNREADABLE)?,
            no_settings_folder: bilingual(
                "settings folder unknown",
                UNAVAILABLE_NO_SETTINGS_FOLDER,
            )?,
            no_settings_file: bilingual("no settings file", UNAVAILABLE_NO_SETTINGS_FILE)?,
            pending: bilingual("searching", UNAVAILABLE_PENDING)?,
            no_document_tab: bilingual("no open document tab", UNAVAILABLE_NO_DOCUMENT_TAB)?,
            no_packs: bilingual("pack location not provided", "팩 자리를 받지 않음")?,
            no_subviews: bilingual("no subviews for this tab", "탭에 하위 보기가 없음")?,
            no_such_view: bilingual("no such view for this tab", "이 탭에 해당 보기가 없음")?,
            format_id: view_id("hbstudio.view.test-format")?,
            csv_label: line("CSV")?,
            hbt_label: line(".hbt")?,
            view_ids: [
                view_id(crate::SUBVIEW_SOURCE)?,
                view_id(crate::SUBVIEW_STEPS)?,
                view_id(crate::SUBVIEW_DIAGRAM)?,
            ],
            view_labels: [
                bilingual("Source text", "원문")?,
                bilingual("Steps", "단계")?,
                bilingual("Diagram", "다이어그램")?,
            ],
            dut_finder: FinderId::new(crate::COMMAND_PICK_DUT)
                .ok_or(RegistrationError::EmptyName)?,
            bench_finder: FinderId::new("hbstudio.pick-bench")
                .ok_or(RegistrationError::EmptyName)?,
            bench_placeholder: bilingual("Choose bench file", "벤치 파일 고르기")?,
            form_id: view_id("hbstudio.view.form")?,
            form_label: bilingual("Settings fields", "설정 항목")?,
            dut_placeholder: bilingual("Choose DUT profile", "DUT 프로필 고르기")?,
            finder: FinderId::new(FILE_FINDER).ok_or(RegistrationError::EmptyName)?,
            finder_placeholder: phrase(FINDER_PLACEHOLDER)?,
            finder_empty: phrase(FINDER_EMPTY)?,
            truncated: bilingual("Too many entries; only some are shown", EXPLORER_TRUNCATED)?,
            recent_finder: FinderId::new(crate::COMMAND_OPEN_RECENT)
                .ok_or(RegistrationError::EmptyName)?,
            recent_placeholder: bilingual("Choose a recent folder", "최근 폴더 고르기")?,
            recent_empty: bilingual("No matching folders", "일치하는 폴더 없음")?,
            no_recent: bilingual("no recent folder", "최근 폴더 없음")?,
            no_session: bilingual("no open agent session", "열린 에이전트 세션 없음")?,
            closing_session: bilingual("closing agent session", "에이전트 세션 닫는 중")?,
        })
    }
}

/// The registrations (49.3 item 1, 49.11, 49.21, 49.22). `services` are the source services
/// of the run, the ones every source view gets (49.23 item 1); the outline panel gets them too.
pub(super) const INTERACTION_COMMANDS: [(&str, &str, &str); 6] = [
    (
        super::assist::CONVERSATION,
        "Conversation: Open",
        "대화: 열기",
    ),
    (
        super::assist::REVIEW,
        "Review: Open changes",
        "검토: 변경 열기",
    ),
    (
        super::author::COMMAND,
        "Scenario: Edit structure",
        "시나리오: 구조 편집",
    ),
    (
        super::test_file::SWITCH,
        "Switch test format",
        "테스트 형식 전환",
    ),
    (
        super::test_file::IMPORT,
        "Import test file",
        "테스트 파일 가져오기",
    ),
    (
        super::test_file::EXPORT,
        "Export test file",
        "테스트 파일 내보내기",
    ),
];
/// A short piece of live header text, kept with the model that supplies it.
pub(super) struct HeaderLabel {
    value: Option<SharedString>,
    appearance: Entity<UiAppearance>,
}
impl HeaderLabel {
    fn following<T: 'static>(
        source: &Entity<T>,
        appearance: Entity<UiAppearance>,
        value: impl Fn(&T, &App) -> Option<SharedString> + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let initial = value(source.read(cx), cx);
            cx.observe(source, move |label: &mut Self, source, cx| {
                let next = value(source.read(cx), cx);
                if label.value != next {
                    label.value = next;
                    cx.notify();
                }
            })
            .detach();
            Self {
                value: initial,
                appearance,
            }
        })
    }

    pub(super) fn observing<T: gpui::EventEmitter<E> + 'static, E: 'static>(
        model: Entity<T>,
        appearance: Entity<UiAppearance>,
        value: impl Fn(&T) -> Option<SharedString> + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let initial = value(model.read(cx));
            cx.subscribe(&model, move |label: &mut Self, model, _: &E, cx| {
                let next = value(model.read(cx));
                if label.value != next {
                    label.value = next;
                    cx.notify();
                }
            })
            .detach();
            Self {
                value: initial,
                appearance,
            }
        })
    }
}
impl Render for HeaderLabel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui::prelude::*;
        gpui::div()
            .flex()
            .min_w_0()
            .when_some(self.value.clone(), |row, label| {
                let shown = label.clone();
                row.debug_selector(move || format!("studio-header-label-{shown}"))
                    .child(hbs_ui::TruncatedLabel::new(
                        "header-label",
                        label,
                        self.appearance.clone(),
                    ))
            })
    }
}

fn panel_tools<T: 'static>(
    panel: &RefCell<Option<Entity<T>>>,
    tools: impl FnOnce(&mut T, &mut Context<T>) -> gpui::AnyView,
    cx: &mut App,
) -> hbs_shell::PanelHeader {
    let header = hbs_shell::PanelHeader::default();
    match panel.borrow().as_ref() {
        Some(view) => header.tools(view.update(cx, tools)),
        None => header,
    }
}

pub(super) fn registry(
    models: &Models,
    services: &SourceServices,
    parts: &Rc<WindowParts>,
    fixed: &Rc<Fixed>,
    assembly: WeakEntity<Assembly>,
) -> Result<Registry, RegistrationError> {
    let mut registry = Registry::default();
    let welcome_parts = Rc::clone(parts);
    registry.add_panel(Panel::localized(
        "hbstudio.panel.welcome",
        "Welcome",
        "환영",
        Region::Center,
        move |w, cx| {
            let look = welcome_parts.appearance(w, cx);
            let view = cx.new(|cx| hbs_view_welcome::WelcomeView::new(look, 0, cx));
            *welcome_parts.welcome.borrow_mut() = Some(view.clone());
            view
        },
    ))?;
    let explorer_services = ExplorerServices {
        project: models.project.clone(),
        navigator: models.navigator.clone(),
    };
    let explorer_parts = Rc::clone(parts);
    let project = models.project.clone();
    let project_header = Rc::clone(parts);
    let explorer_context = models.context().clone();
    let explorer_documents = models.documents.clone();
    let explorer_analysis = models.analysis().cloned();
    registry.add_panel(
        Panel::localized(
            EXPLORER_PANEL,
            "Project",
            "프로젝트",
            Region::Left,
            move |window, cx| {
                let appearance = explorer_parts.appearance(window, cx);
                let view = create_explorer(explorer_services, appearance, 0, window, cx);
                // The rows' actions (package UXR-TEST, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」);
                // their judgment is a value the assembly gives (`give_row_judgments`).
                view.update(cx, |view, cx| {
                    view.bind_context(&explorer_context, cx);
                    if let Some(analysis) = explorer_analysis {
                        view.bind_documents(explorer_documents, analysis, cx);
                    }
                    view.enable_row_actions(cx);
                });
                *explorer_parts.explorer.borrow_mut() = Some(view.clone());
                view
            },
        )
        .dock_icon(Icon::Folder, None)
        .header(move |w, cx| {
            let header = panel_tools(&project_header.explorer, ExplorerView::header_tools, cx);
            header.subtitle(HeaderLabel::observing::<_, hbs_workspace::ProjectEvent>(
                project,
                project_header.appearance(w, cx),
                |project| super::folder_root(&project.state()).map(|path| super::name_of(path)),
                cx,
            ))
        }),
    )?;
    // The outline follows the analysis; without it there is no panel (49.20 item 3, 49.22).
    if models.analysis().is_some() {
        let outline_parts = Rc::clone(parts);
        let outline_services = services.clone();
        let outline_header = parts.clone();
        let documents = models.documents.clone();
        registry.add_panel(
            Panel::localized(
                OUTLINE_PANEL,
                "Outline",
                OUTLINE_TITLE,
                Region::Left,
                move |window, cx| {
                    let appearance = outline_parts.appearance(window, cx);
                    let view =
                        cx.new(|cx| OutlineView::new(outline_services, appearance, 0, window, cx));
                    *outline_parts.outline.borrow_mut() = Some(view.clone());
                    view
                },
            )
            .dock_icon(Icon::Outline, None)
            .header(move |window, cx| {
                let mut header = hbs_shell::PanelHeader::default();
                if let Some(view) = outline_header.outline.borrow().as_ref() {
                    let appearance = outline_header.appearance(window, cx);
                    header = header.subtitle(HeaderLabel::following(
                        view,
                        appearance,
                        move |v, cx| {
                            let snapshot = documents.read(cx).snapshot(v.document()?)?;
                            Some(super::name_of(&snapshot.path))
                        },
                        cx,
                    ));
                }
                header
            }),
        )?;
    }
    if let Some(analysis) = models.analysis() {
        let command_header = parts.clone();
        let command_services = hbs_view_command::CommandServices::new(
            models.documents.clone(),
            models.navigator.clone(),
            analysis.clone(),
        );
        let panel = Rc::clone(parts);
        registry.add_panel(
            Panel::localized(
                crate::PANEL_COMMAND,
                "Command",
                "명령",
                Region::Right,
                move |window, cx| {
                    let view = hbs_view_command::create_command(
                        command_services,
                        panel.appearance(window, cx),
                        0,
                        window,
                        cx,
                    );
                    *panel.command.borrow_mut() = Some(view.clone());
                    view
                },
            )
            .dock_icon(Icon::Command, None)
            .header(move |window, cx| {
                let mut header = hbs_shell::PanelHeader::default();
                if let Some(view) = command_header.command.borrow().as_ref() {
                    let appearance = command_header.appearance(window, cx);
                    header = header.subtitle(HeaderLabel::following(
                        view,
                        appearance,
                        |v, _| v.header_subtitle(),
                        cx,
                    ));
                }
                header
            }),
        )?;
        let problems_header = parts.clone();
        let problem_services = hbs_view_problems::ProblemsServices::new(
            models.documents.clone(),
            models.navigator.clone(),
            analysis.clone(),
        );
        let panel = Rc::clone(parts);
        registry.add_panel(
            Panel::localized(
                crate::PANEL_PROBLEMS,
                "Problems",
                "문제",
                Region::Bottom,
                move |window, cx| {
                    let view = hbs_view_problems::create_problems(
                        problem_services,
                        panel.appearance(window, cx),
                        0,
                        window,
                        cx,
                    );
                    *panel.problems.borrow_mut() = Some(view.clone());
                    view
                },
            )
            .dock_icon(Icon::Warning, Some(hbs_shell::PROBLEMS_SHOW))
            .header(move |_, cx| {
                panel_tools(
                    &problems_header.problems,
                    hbs_view_problems::ProblemsView::header_tools,
                    cx,
                )
            }),
        )?;
        // The 「찾기」 panel (package UXR-NAV, `ux.md` 1, 4.9): in the bottom region, shown by
        // `찾기: 찾기 보기` and its icon in the status bar.
        let search_analysis = analysis.clone();
        let panel = Rc::clone(parts);
        registry.add_panel(
            Panel::localized(
                super::nav::PANEL_SEARCH,
                "Search",
                "찾기",
                Region::Bottom,
                move |window, cx| {
                    let search = search_analysis.read(cx).project_search();
                    let view = super::nav::create_search_view(
                        search,
                        panel.appearance(window, cx),
                        window,
                        cx,
                    );
                    *panel.search.borrow_mut() = Some(view.clone());
                    view
                },
            )
            .dock_icon(Icon::Search, Some(super::nav::SHOW_SEARCH)),
        )?;
    }
    let parts_bench = Rc::clone(parts);
    let bench_header = parts.clone();
    let bench_context = models.context().clone();
    let bench_documents = models.documents.clone();
    let station = models.station.clone();
    let machine_root = models.machine_root.clone();
    registry.add_panel(
        Panel::localized(
            "hbstudio.panel.bench",
            "Bench",
            "벤치",
            Region::Left,
            move |w, cx| {
                let look = parts_bench.appearance(w, cx);
                let view = cx
                    .new(|cx| hbs_view_bench::BenchPanel::new(station, machine_root, look, 0, cx));
                view.update(cx, |panel, cx| {
                    panel.bind_context(&bench_context, &bench_documents, cx)
                });
                *parts_bench.bench.borrow_mut() = Some(view.clone());
                view
            },
        )
        .header(move |w, cx| {
            let mut header = hbs_shell::PanelHeader::default();
            if let Some(view) = bench_header.bench.borrow().as_ref() {
                let look = bench_header.appearance(w, cx);
                header = header.subtitle(HeaderLabel::following(
                    view,
                    look,
                    |v, _| v.header_subtitle(),
                    cx,
                ));
            }
            header
        })
        .dock_icon(Icon::Bench, None)
        .header_menu_commands(
            hbs_ui::UiPhrase::new("Bench", "벤치"),
            &[
                crate::COMMAND_BENCH_SETUP,
                super::w3h::ADD_DEVICE,
                crate::COMMAND_PICK_BENCH,
                super::menu::BENCH_PAGE,
                crate::COMMAND_BENCH_PREFLIGHT,
                crate::COMMAND_BENCH_CLOSE,
                crate::COMMAND_BENCH_KEEP,
                crate::COMMAND_BENCH_PERMIT,
                super::w3i::PERMITS,
                super::menu::LEDGER_READ,
            ],
        ),
    )?;
    // Command and conversation share the right dock. Preserve either former region
    // when restoring the review, and the former auxiliary conversation placement.
    let panel = parts.clone();
    let assist = models.assist.clone();
    let chat_header = parts.clone();
    registry.add_panel(
        Panel::localized(
            super::assist::CONVERSATION,
            "Conversation",
            "대화",
            Region::Right,
            move |w, cx| {
                let style = panel.appearance(w, cx);
                let view = cx
                    .new(|cx| hbs_view_conversation::ConversationPanel::new(assist, style, w, cx));
                *panel.conversation.borrow_mut() = Some(view.clone());
                view
            },
        )
        .header(move |_, cx| headers::conversation(&chat_header, cx))
        .dock_icon(Icon::Conversation, None)
        .formerly_in(Region::Auxiliary),
    )?;
    let panel = parts.clone();
    let assist = models.assist.clone();
    registry.add_panel(
        Panel::localized(
            super::assist::REVIEW,
            "Review",
            "검토",
            Region::Center,
            move |w, cx| {
                let style = panel.appearance(w, cx);
                let view = cx.new(|cx| hbs_view_review::ReviewPanel::new(assist, style, cx));
                *panel.review.borrow_mut() = Some(view.clone());
                view
            },
        )
        .formerly_in(Region::Right)
        .formerly_in(Region::Auxiliary),
    )?;
    let results_header = parts.clone();
    let results_host = assembly.clone();
    let results_services = hbs_view_results::ResultsServices::new(
        models.runs.clone(),
        models.documents.clone(),
        models.navigator.clone(),
    );
    let panel = Rc::clone(parts);
    if let Some(analysis) = models.analysis() {
        let run_header = parts.clone();
        let services = hbs_view_run::RunServices::new(
            models.station.clone(),
            models.runs.clone(),
            models.documents.clone(),
            analysis.clone(),
            models.navigator.clone(),
            models.context.clone(),
            models.project.clone(),
        );
        let panel = Rc::clone(parts);
        registry.add_panel(
            Panel::localized(
                crate::PANEL_RUN,
                "Run and debug",
                "실행·디버그",
                Region::Bottom,
                move |window, cx| {
                    let view = hbs_view_run::create_run_panel(
                        services,
                        panel.appearance(window, cx),
                        0,
                        window,
                        cx,
                    );
                    *panel.run.borrow_mut() = Some(view.clone());
                    view
                },
            )
            .header(move |_, cx| headers::run(&run_header, cx))
            // The Debug menu's live commands in the More menu: the header's debug buttons
            // are there when a narrow header hides them (review L11).
            .header_menu(hbs_ui::UiPhrase::new("Debug", "디버그"))
            .dock_icon(Icon::Run, None),
        )?;
    }
    registry.add_panel(
        Panel::localized(
            crate::PANEL_RESULTS,
            "Results",
            "결과",
            Region::Bottom,
            move |window, cx| {
                let view = hbs_view_results::create_results(
                    results_services,
                    panel.appearance(window, cx),
                    0,
                    window,
                    cx,
                );
                *panel.results.borrow_mut() = Some(view.clone());
                view
            },
        )
        .header(move |_, cx| headers::results(&results_header, results_host, cx))
        .dock_icon(Icon::Results, None),
    )?;
    if let Some(registries) = models.registries().cloned() {
        let station = models.station.clone();
        // The place an off button's next step names for an install (package PKG-HINT-G).
        let user_packs = models.user_packs().cloned();
        let panel = parts.clone();
        registry.add_panel(Panel::localized(
            super::stage5::PACKS,
            "Pack manager",
            "팩 관리자",
            Region::Center,
            move |w, cx| {
                let look = panel.appearance(w, cx);
                let view = cx.new(|cx| {
                    let mut p = hbs_view_packs::PacksPanel::new(look, 0, cx);
                    p.bind(station, registries, w, cx);
                    p.set_user_pack_place(user_packs, cx);
                    p
                });
                *panel.packs.borrow_mut() = Some(view.clone());
                view
            },
        ))?;
    }
    let station = models.station.clone();
    let monitor_header = parts.clone();
    let panel = parts.clone();
    registry.add_panel(
        Panel::localized(
            super::stage5::MONITOR,
            "Monitor",
            "모니터",
            Region::Bottom,
            move |w, cx| {
                let look = panel.appearance(w, cx);
                let view = cx.new(|cx| {
                    let mut p = hbs_view_monitor::MonitorPanel::new(look, 0, cx);
                    p.bind(station, w, cx);
                    p
                });
                *panel.monitor.borrow_mut() = Some(view.clone());
                view
            },
        )
        .header(move |_, cx| headers::monitor(&monitor_header, cx))
        .dock_icon(Icon::Monitor, None),
    )?;
    let signals = [(Item::Signals, crate::status::STATUS_SIGNALS)];
    for (item, id) in Item::ALL.into_iter().zip(STATUS_ITEMS).chain(signals) {
        let parts = Rc::clone(parts);
        registry.add_status(StatusItem::new(id, move |window, cx| {
            let appearance = parts.appearance(window, cx);
            let view = cx.new(|cx| StatusItemView::new(item, appearance, cx));
            parts.items.borrow_mut().push((item, view.clone()));
            view
        }))?;
    }
    for (id, title) in super::commands::command_titles() {
        let run_assembly = assembly.clone();
        let check_parts = Rc::clone(parts);
        let check_models = models.clone();
        let check_fixed = Rc::clone(fixed);
        let (english, korean) = (title.english, title.korean);
        let command = Command::new(id, korean, move |context, window, cx| {
            // `Err` only when the assembly is gone: the app is ending.
            let _ = run_assembly.update(cx, |assembly, cx| {
                assembly.run_command_id(id, context, window, cx)
            });
        })
        .titles(Some((english, korean)))
        .available_when(move |context, cx| {
            availability(id, context, &check_models, &check_fixed, &check_parts, cx)
        });
        // Its keys are the registered key table's (contract change KEY-C): the palette row
        // shows the key that runs it, or the key of the action it borrows (FR-UXA-27).
        registry.add_command(command)?;
    }
    // F5's action (contract change UXR-C2, `hbs_keymap.md` 12.1): `디버그: 계속` while there is
    // something to walk, else `디버그: 디버그 시작`, each the command's own way.
    let route_models = models.clone();
    let route_parts = Rc::clone(parts);
    registry.add_key_route(hbs_shell::DEBUG_START_OR_CONTINUE, move |context, cx| {
        super::stage5::start_or_continue(context, &route_models, &route_parts, cx)
    })?;
    super::menu::register(&mut registry, &assembly, parts)?;
    Ok(registry)
}

/// Whether a command of `COMMANDS_WAVE2` can run now, and why not; `None` for another id.
fn wave2_availability(
    id: &str,
    tab_kind: Option<TabViews>,
    models: &Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    let reason = |phrase: hbs_ui::UiPhrase| {
        Availability::Unavailable(
            OneLine::bilingual(phrase.english, phrase.korean)
                .unwrap_or_else(|| fixed.pending.clone()),
        )
    };
    let answer = match id {
        crate::COMMAND_OPEN_RECENT => {
            if parts.recent.get() == 0 {
                Availability::Unavailable(fixed.no_recent.clone())
            } else {
                Availability::Available
            }
        }
        crate::COMMAND_SHOW_EXPLORER | crate::COMMAND_SHOW_BENCH | crate::COMMAND_SHOW_RESULTS => {
            Availability::Available
        }
        // These panels follow the analysis; without it they are not registered (49.22).
        crate::COMMAND_SHOW_OUTLINE | crate::COMMAND_SHOW_COMMAND | crate::COMMAND_SHOW_RUN => {
            if models.analysis().is_some() {
                Availability::Available
            } else {
                Availability::Unavailable(fixed.no_packs.clone())
            }
        }
        crate::COMMAND_PICK_BENCH => match super::selection::choice_reason(models, cx) {
            Some(phrase) => reason(phrase),
            None => folder_availability(models, fixed, cx),
        },
        crate::COMMAND_PICK_TARGET => match super::selection::choice_reason(models, cx) {
            Some(phrase) => reason(phrase),
            None => Availability::Available,
        },
        crate::COMMAND_FORMAT_DOCUMENT | crate::COMMAND_CONVERT_LINE_AGAIN => match tab_kind {
            Some(TabViews::Script) => Availability::Available,
            Some(_) => Availability::Unavailable(fixed.no_such_view.clone()),
            None => Availability::Unavailable(fixed.no_document_tab.clone()),
        },
        crate::COMMAND_CONVERSATION_ATTACH => match models.assist.read(cx).conversation().phase {
            hbs_assist::Phase::Ready(_) | hbs_assist::Phase::Prompt(_) => Availability::Available,
            _ => Availability::Unavailable(fixed.no_session.clone()),
        },
        crate::COMMAND_CONVERSATION_CLOSE => match models.assist.read(cx).conversation().phase {
            hbs_assist::Phase::Closed | hbs_assist::Phase::Unavailable(_) => {
                Availability::Unavailable(fixed.no_session.clone())
            }
            hbs_assist::Phase::Closing => Availability::Unavailable(fixed.closing_session.clone()),
            _ => Availability::Available,
        },
        _ => {
            // The results panel's buttons: the reason the panel's off button gives (FR-GAP-17).
            if let Some(action) = super::commands::results_action_of(id) {
                let view = parts.results.borrow().clone();
                let why = match view {
                    Some(view) => view.read(cx).action_reason(action),
                    None => Some(hbs_ui::UiPhrase::new(
                        "no record selected",
                        "고른 기록 없음",
                    )),
                };
                return Some(why.map_or(Availability::Available, reason));
            }
            let action = super::commands::bench_action_of(id)?;
            let bench = &models.station.read(cx).snapshot().bench;
            // The reason the panel's off button and the bench page's give for the same state:
            // one function (FX-WIZ2, FR-GAP-17). That of `안전 상태로` is the station's one
            // judgment, made at run time (FX-SAFE3); a palette row is one line.
            match action.unavailable(bench) {
                Some(why) => Availability::Unavailable(
                    OneLine::bilingual_shared(
                        crate::status::one_line(&why.english).into(),
                        crate::status::one_line(&why.korean).into(),
                    )
                    .unwrap_or_else(|| fixed.pending.clone()),
                ),
                None => Availability::Available,
            }
        }
    };
    Some(answer)
}

/// Whether a command of the breakpoint list (FX-BRK) or the project check (FX-PRJ) can run now,
/// and why not; `None` for another id (FX-UI3; FR judgment 96 on the FX-GEN-W2 request 1 and the
/// FX-PRJ request 1, `ux.md` 2.1.2: a command that cannot run is listed off with its reason, not
/// run to say so). The reasons are the ones the list's buttons and the problems panel's line
/// give (`BreakpointList::reason`, `ProjectCheck::refusal`).
fn list_availability(
    id: &str,
    models: &Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    use super::commands::brk;
    use super::commands::prj::COMMAND_PROBLEMS_CHECK_PROJECT;
    use hbs_workspace::ProjectCheckRefusal as R;
    let phrase = |words: hbs_ui::UiPhrase| {
        Availability::Unavailable(
            OneLine::bilingual(words.english, words.korean)
                .unwrap_or_else(|| fixed.pending.clone()),
        )
    };
    if id == COMMAND_PROBLEMS_CHECK_PROJECT {
        // The problems panel and its check follow the analysis; without it there is none.
        let Some(analysis) = models.analysis() else {
            return Some(Availability::Unavailable(fixed.no_packs.clone()));
        };
        let check = analysis.read(cx).project_check();
        let refusal = check.read(cx).refusal(cx);
        return Some(match refusal {
            None => Availability::Available,
            Some(R::NoFolder) => phrase(hbs_view_problems::PROJECT_NO_FOLDER),
            Some(R::Scanning) => phrase(hbs_view_problems::PROJECT_SCANNING),
            // The reason holds the system's text: in the window's language, on one line.
            Some(refusal) => {
                let words =
                    hbs_view_problems::project_refusal_reason_in(parts.look().language, &refusal);
                Availability::Unavailable(
                    OneLine::new(crate::status::one_line(&words))
                        .unwrap_or_else(|| fixed.unreadable.clone()),
                )
            }
        });
    }
    if !brk::COMMANDS_BRK.iter().any(|(command, _)| *command == id) {
        return None;
    }
    // The list is the run panel's, which follows the analysis (49.22).
    let Some(panel) = parts.run.borrow().clone() else {
        return Some(Availability::Unavailable(fixed.no_packs.clone()));
    };
    let Some(action) = brk::action_of(id) else {
        // `중단점: 목록 보기` brings the panel forward: it can while there is one.
        return Some(Availability::Available);
    };
    let list = panel.read(cx).breakpoints();
    let reason = list.read(cx).reason(action, cx);
    Some(reason.map_or(Availability::Available, phrase))
}

/// Whether `프로젝트: 새 프로젝트` can run now (FX-NEWPRJ): not while a bench is connected or a
/// run has not ended, with the reason the welcome page's button is drawn off with
/// (`Assembly::welcome_busy`'s state, `ux.md` 2.1.2): a project made is opened in place of the
/// open folder.
fn new_project_availability(models: &Models, fixed: &Fixed, cx: &App) -> Availability {
    let connected = models
        .station
        .read(cx)
        .snapshot()
        .bench
        .connection
        .is_some();
    let running = models
        .runs
        .read(cx)
        .snapshot()
        .current
        .as_ref()
        .is_some_and(|run| run.phase != hbs_runs::Phase::Ended);
    if connected || running {
        Availability::Unavailable(
            OneLine::bilingual(
                "bench connected or run in progress",
                "벤치 연결 또는 실행 중",
            )
            .unwrap_or_else(|| fixed.pending.clone()),
        )
    } else {
        Availability::Available
    }
}

/// Whether a command over the open folder's scan can run now (`프로젝트: 파일 찾기`,
/// `작업공간: DUT 프로필 고르기`), and why not: one judgment for those commands and the AI
/// operations that read the project's files (contract 59, 3.1; `plan.md` 「가용성 판단의 자리」).
pub(super) fn folder_availability(models: &Models, fixed: &Fixed, cx: &App) -> Availability {
    match &*models.project.read(cx).state() {
        ProjectState::NoFolder => Availability::Unavailable(fixed.no_folder.clone()),
        // The root could not be listed: there is no list to find in (the explorer shows
        // the same reason with the system's text).
        ProjectState::Failed { .. } => Availability::Unavailable(fixed.unreadable.clone()),
        ProjectState::Scanning { .. } | ProjectState::Ready(_) => Availability::Available,
    }
}

/// Whether the command `id` can run now, and why not (49.11, `ux.md` 2.1.2). The check runs in
/// the shell's update: it reads the models and the installed subview kinds, without borrowing the shell or assembly.
pub(super) fn availability(
    id: &str,
    context: &CommandContext,
    models: &Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Availability {
    if let Some(answer) = super::keys::availability(id, models, fixed, cx) {
        return answer;
    }
    if let Some(answer) = super::work::availability(id, context) {
        return answer;
    }
    if let Some(answer) = super::work::own_availability(id, context, parts.closed_tabs.get(), fixed)
    {
        return answer;
    }
    let tab_kind = context
        .active_tab
        .as_ref()
        .and_then(|tab| parts.tab_kind(tab));
    if matches!(
        id,
        super::test_file::SHOW_CSV | super::test_file::SWITCH | super::test_file::EXPORT
    ) {
        // Without a document tab the reason is its neighbours' (`보기: 원문`, `단계`,
        // `다이어그램`): `열린 문서 탭 없음` (BB3-UI F7).
        return match tab_kind {
            Some(TabViews::Script | TabViews::Csv) => Availability::Available,
            _ if context.active_tab.is_none() => {
                Availability::Unavailable(fixed.no_document_tab.clone())
            }
            _ => Availability::Unavailable(fixed.no_such_view.clone()),
        };
    }
    if let Some(change) = super::menu::zoom_change(id) {
        return match models.settings.read(cx).zoom_available(change) {
            Ok(()) => Availability::Available,
            Err(error) => {
                let reason = super::menu::zoom_reason(&error);
                Availability::Unavailable(
                    OneLine::bilingual(reason.english, reason.korean)
                        .unwrap_or_else(|| fixed.pending.clone()),
                )
            }
        };
    }
    if id == super::menu::BENCH_PAGE && models.context.read(cx).snapshot().bench.is_none() {
        return Availability::Unavailable(
            OneLine::bilingual("no bench file chosen", "고른 벤치 파일 없음")
                .unwrap_or_else(|| fixed.pending.clone()),
        );
    }
    if id == super::menu::LEDGER_READ {
        return if matches!(models.machine_root, Some(Ok(_))) {
            Availability::Available
        } else {
            Availability::Unavailable(
                OneLine::bilingual(
                    "no usable PC store folder",
                    "사용 가능한 PC 저장소 폴더가 없음",
                )
                .unwrap_or_else(|| fixed.pending.clone()),
            )
        };
    }
    if matches!(id, super::menu::SIM | super::menu::BENCH) {
        let connected = models
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        if (id == super::menu::BENCH) != connected {
            let [en, ko] = if connected {
                [
                    "close bench connection before simulation",
                    "시뮬레이션 전에 벤치 연결을 닫아야 함",
                ]
            } else {
                ["no connected bench", "연결된 벤치 없음"]
            };
            return Availability::Unavailable(
                OneLine::bilingual(en, ko).unwrap_or_else(|| fixed.pending.clone()),
            );
        }
        return availability(hbs_shell::RUN_START, context, models, fixed, parts, cx);
    }
    let readonly = context.active_subview.as_ref() == Some(&fixed.format_id)
        || tab_kind == Some(TabViews::Csv);
    // `보기: 원문` is the way back from a read-only view (FR-UXA-17).
    if readonly
        && id != crate::COMMAND_VIEW_SOURCE
        && (id == super::author::COMMAND
            || id.starts_with("hbstudio.editor.")
            || id == crate::COMMAND_VIEW_STEPS
            || id == crate::COMMAND_VIEW_DIAGRAM)
    {
        return Availability::Unavailable(fixed.no_such_view.clone());
    }
    if id == super::author::COMMAND {
        return match tab_kind {
            Some(TabViews::Script) if models.analysis().is_some() => Availability::Available,
            Some(_) => Availability::Unavailable(fixed.no_such_view.clone()),
            None => Availability::Unavailable(fixed.no_document_tab.clone()),
        };
    }
    if matches!(id, super::assist::CONVERSATION | super::assist::REVIEW) {
        return Availability::Available;
    }
    if id == super::commands::newprj::COMMAND_NEW_PROJECT {
        return new_project_availability(models, fixed, cx);
    }
    if let Some(available) = list_availability(id, models, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::rerun_failed::availability(id, models, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::walk::availability(id, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::w3n::availability(id, models, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::w3h::availability(id, models, fixed, cx) {
        return available;
    }
    if let Some(available) = super::w3i::availability(id) {
        return available;
    }
    if let Some(available) = super::w3o::availability(id, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::nav::availability(id, context, models, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::direct::availability(id, context, models, fixed, parts, cx) {
        return available;
    }
    if let Some(available) = super::stage5::availability(id, context, models, parts, fixed, cx) {
        return available;
    }
    if let Some(available) = wave2_availability(id, tab_kind, models, fixed, parts, cx) {
        return available;
    }
    if crate::COMMANDS_STAGE4
        .iter()
        .any(|(command, _)| *command == id)
    {
        // `Shift+F5` with no run in progress closes the open record walk (contract change
        // UXR-C4, `ux.md` 7.2): it reads the record only, so it needs no engine.
        if id == hbs_shell::RUN_STOP && super::stage5::closes_walk(models, parts, cx) {
            return Availability::Available;
        }
        let st = models.station.read(cx).snapshot();
        if !models.station.read(cx).can_attempt_launch()
            && let Err(reason) = &st.engine
        {
            let words = crate::status::one_line(
                &hbs_station::StationError::Unavailable(reason.clone())
                    .reason_in(crate::text::model_language(parts.look().language)),
            );
            return Availability::Unavailable(
                OneLine::new(words).unwrap_or_else(|| fixed.no_engine.clone()),
            );
        }
        let Some(panel) = parts.run.borrow().clone() else {
            return Availability::Unavailable(fixed.no_packs.clone());
        };
        let frame = panel.read(cx).frame();
        let action = match id {
            hbs_shell::RUN_START => frame.start,
            hbs_shell::RUN_STOP => frame.stop,
            _ => frame.rerun,
        };
        return match action {
            Some(hbs_view_run::ActionState::Enabled) => Availability::Available,
            Some(hbs_view_run::ActionState::Unavailable(reason)) => Availability::Unavailable(
                OneLine::new(crate::status::one_line(&reason))
                    .unwrap_or_else(|| fixed.pending.clone()),
            ),
            None => Availability::Unavailable(fixed.pending.clone()),
        };
    }
    if crate::COMMANDS_STAGE3
        .iter()
        .any(|(command, _)| *command == id)
        && models.analysis().is_none()
    {
        return Availability::Unavailable(fixed.no_packs.clone());
    }
    match id {
        crate::COMMAND_VIEW_SOURCE | crate::COMMAND_VIEW_STEPS | crate::COMMAND_VIEW_DIAGRAM => {
            if context.active_tab.is_none() {
                return Availability::Unavailable(fixed.no_document_tab.clone());
            }
            match tab_kind {
                Some(TabViews::Script) => Availability::Available,
                // `보기: 원문` (the menu's `원문`, J102) picks the tab's own source: the `.hbt`
                // text of a test tab, and a TOML tab's text, the way back from its form
                // (FR-UXA-17).
                Some(TabViews::Toml) if id == crate::COMMAND_VIEW_SOURCE => Availability::Available,
                // A `.csv` tab's text is no source of that name: the command is off there and
                // the CSV text of a `.csv` tab is `보기: CSV` (J96 8).
                Some(TabViews::Toml | TabViews::Csv) => {
                    Availability::Unavailable(fixed.no_such_view.clone())
                }
                None => Availability::Unavailable(fixed.no_subviews.clone()),
            }
        }
        COMMAND_RESCAN => match &*models.project.read(cx).state() {
            ProjectState::NoFolder => Availability::Unavailable(fixed.no_folder.clone()),
            _ => Availability::Available,
        },
        crate::COMMAND_PICK_DUT
            if models
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != hbs_runs::Phase::Ended) =>
        {
            Availability::Unavailable(fixed.running.clone())
        }
        FILE_FINDER | crate::COMMAND_PICK_DUT => folder_availability(models, fixed, cx),
        COMMAND_OPEN_SETTINGS_FILE => match &models.settings.read(cx).snapshot().file {
            SettingsFile::NoFolder(_) => {
                Availability::Unavailable(fixed.no_settings_folder.clone())
            }
            SettingsFile::NotRead => Availability::Unavailable(fixed.pending.clone()),
            SettingsFile::Missing => Availability::Unavailable(fixed.no_settings_file.clone()),
            SettingsFile::Read
            | SettingsFile::Broken(_)
            | SettingsFile::Unreadable(_)
            | SettingsFile::TooLarge { .. } => Availability::Available,
        },
        super::menu::CUT | super::menu::COPY | super::menu::PASTE => {
            let documents = parts.documents.borrow();
            let Some(document) = context
                .active_tab
                .as_ref()
                .and_then(|tab| documents.get(tab))
            else {
                return Availability::Unavailable(fixed.no_document_tab.clone());
            };
            let action = match id {
                super::menu::CUT => EditorAction::Cut,
                super::menu::COPY => EditorAction::Copy,
                _ => EditorAction::Paste,
            };
            match document.source.read(cx).clipboard_unavailable(action, cx) {
                None => Availability::Available,
                Some(ClipboardRefusal::NoSelection) => {
                    Availability::Unavailable(fixed.no_selection.clone())
                }
                Some(ClipboardRefusal::NoText) => {
                    Availability::Unavailable(fixed.no_clipboard_text.clone())
                }
            }
        }
        super::menu::UNDO
        | super::menu::REDO
        | COMMAND_EDITOR_FIND
        | COMMAND_EDITOR_REPLACE
        | COMMAND_EDITOR_COMPLETIONS
        | COMMAND_EDITOR_QUICK_FIX
        | COMMAND_EDITOR_NEXT_DIAGNOSTIC
        | COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC => match context.active_tab {
            Some(_) => Availability::Available,
            None => Availability::Unavailable(fixed.no_document_tab.clone()),
        },
        // The manual of the app folder (package UXR-FLOW): off with its reason without one.
        super::menu::MANUAL => match models.manual {
            Ok(_) => Availability::Available,
            Err(absent) => {
                match OneLine::bilingual(absent.phrase().english, absent.phrase().korean) {
                    Some(reason) => Availability::Unavailable(reason),
                    None => Availability::Unavailable(fixed.no_engine.clone()),
                }
            }
        },
        // `SETTINGS_OPEN`, `COMMAND_OPEN_FOLDER`, `COMMAND_NEW_DOCUMENT`, `COMMAND_CLOSE_WINDOW`:
        // always (49.11, 49.19 reading 4).
        _ => Availability::Available,
    }
}

#[cfg(test)]
mod interaction_contract {
    use super::INTERACTION_COMMANDS;
    #[test]
    fn editor_and_panel_command_ids_and_both_titles_match_the_hand_rows() {
        let source = include_str!("../../../fixtures/s6/author/interaction.tsv");
        let mut values = source.lines();
        assert_eq!(values.next(), Some("version\t1"));
        let cells = values
            .map(|row| row.split_once('\t').unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            cells.iter().map(|cell| cell.0).collect::<Vec<_>>(),
            ["command", "english", "korean"]
        );
        assert_eq!(
            INTERACTION_COMMANDS[2],
            (cells[0].1, cells[1].1, cells[2].1)
        );
        let mut rows = include_str!("../../../fixtures/s6/scenario/commands.tsv")
            .lines()
            .skip(1);
        for ((id, en, ko), expected) in INTERACTION_COMMANDS[..2]
            .iter()
            .zip(["대화: 열기", "검토: 변경 열기"])
        {
            assert_eq!(rows.next().unwrap().split_once('\t'), Some((*id, *en)));
            assert_eq!(*ko, expected);
        }
        assert!(rows.next().is_none());
    }
}

#[cfg(test)]
mod fixed_words {
    //! The fixed words the assembly gives the shell, in both languages (S7-LANG2, ACC-7.5).
    //! Written by hand. The finder's cut list needs a scan of more than 50 000 entries, which
    //! no windowless test of the assembly makes: its words are checked here, and the shell's
    //! tests draw a cut list's reason.
    use super::Fixed;
    use hbs_ui::UiLanguage::{English, Korean};

    /// Catches a fixed line of the finder, a picker or a subview button that has no English,
    /// or whose English or Korean changed.
    #[test]
    fn the_finder_and_subview_words_are_in_both_languages() {
        let fixed = Fixed::new().unwrap();
        let cases = [
            (&fixed.finder_placeholder, "Find file", "파일 찾기"),
            (
                &fixed.finder_empty,
                "No matching files",
                "일치하는 파일 없음",
            ),
            (
                &fixed.truncated,
                "Too many entries; only some are shown",
                "항목이 너무 많아 일부만 보임",
            ),
            (
                &fixed.dut_placeholder,
                "Choose DUT profile",
                "DUT 프로필 고르기",
            ),
            (
                &fixed.bench_placeholder,
                "Choose bench file",
                "벤치 파일 고르기",
            ),
            (&fixed.form_label, "Settings fields", "설정 항목"),
            (&fixed.view_labels[0], "Source text", "원문"),
            (&fixed.view_labels[1], "Steps", "단계"),
            (&fixed.view_labels[2], "Diagram", "다이어그램"),
        ];
        for (line, english, korean) in cases {
            assert_eq!(line.text_in(English), english);
            assert_eq!(line.text_in(Korean), korean);
        }
    }
}

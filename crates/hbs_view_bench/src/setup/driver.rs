//! The driver step's guidance (`ux.md` 2.3 「드라이버 걸음이 빌 때」, ADR 0072 decision 1): when
//! no driver of a selected pack implements the chosen type, the reason, the app folder's
//! templates whose manifest declares a driver of the type, each with [Place in project] or the
//! state of the pack already in the project and [Allow…], and the next steps. When a driver of
//! the type is declared by a pack this PC does not allow, its row and [Allow…]. Made from the
//! declarations only, when the step's offers are made; never in render.
use super::LocalizedText;
use gpui::{Context, FocusHandle, SharedString};
use hbs_catalog::{PackPlace, PackState, Registry};
use hbs_schema::TypeId;
use hbs_ui::UiLanguage;
use hbs_workspace::{Registries, RegistryReady, TemplateShelf};
use std::{collections::HashMap, path::Path, sync::Arc};

/// A template request the wizard asked for: waiting for the engine, or its answer (the placed
/// pack's state word, or why nothing was placed).
#[derive(Clone, Debug)]
pub(super) enum Placing {
    Waiting,
    Answered(Result<LocalizedText, LocalizedText>),
}

/// What a row's button does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RowAction {
    /// [Place in project]: the template folder.
    Place(Arc<Path>),
    /// [Allow…]: the pack folder.
    Allow(Arc<Path>),
    /// `팩 관리자에서 팩 설치`: no template declares the type.
    Install,
    None,
}

pub(super) struct Row {
    pub label: SharedString,
    /// What the row says of itself, in English and Korean.
    pub detail: [SharedString; 2],
    pub action: RowAction,
    /// Why the button is off, in English and Korean.
    pub off: Option<[SharedString; 2]>,
    pub focus: FocusHandle,
}
impl Row {
    pub fn button_label(&self, lang: UiLanguage) -> Option<&'static str> {
        match self.action {
            RowAction::Place(_) => Some(lang.label("Place in project", "프로젝트에 두기")),
            RowAction::Allow(_) => Some(lang.label("Allow…", "허용…")),
            RowAction::Install => Some(lang.label(
                "Install a pack in the pack manager",
                "팩 관리자에서 팩 설치",
            )),
            RowAction::None => None,
        }
    }
    fn kind(&self) -> Option<&'static str> {
        match self.action {
            RowAction::Place(_) => Some("place"),
            RowAction::Allow(_) => Some("allow"),
            RowAction::Install => Some("install"),
            RowAction::None => None,
        }
    }
}
/// A row before its focus handle is given.
struct Made {
    label: SharedString,
    detail: [SharedString; 2],
    action: RowAction,
    off: Option<[SharedString; 2]>,
}

#[derive(Default)]
pub(super) struct DriverGuide {
    /// `드라이버 · 쓸 수 없음(이 타입을 구현하는 드라이버 없음)` when no driver implements the type.
    pub reason: Option<[SharedString; 2]>,
    pub rows: Vec<Row>,
    /// What the list says besides its rows, and the next steps.
    pub notes: Vec<[SharedString; 2]>,
    made: Vec<Made>,
    /// The focus handles of the rows, kept across rebuilds so a focused button stays focused.
    handles: Vec<FocusHandle>,
}
impl DriverGuide {
    pub fn is_empty(&self) -> bool {
        self.reason.is_none() && self.rows.is_empty() && self.notes.is_empty()
    }
    /// Gives the rows their focus handles: those of `old`, then new ones.
    pub fn focus<T>(&mut self, old: &mut DriverGuide, cx: &mut Context<T>) {
        self.handles = std::mem::take(&mut old.handles);
        while self.handles.len() < self.made.len() {
            let tab = 80 + self.handles.len() as isize;
            self.handles.push(hbs_ui::focus_handle(tab, cx));
        }
        self.rows = std::mem::take(&mut self.made)
            .into_iter()
            .zip(self.handles.iter())
            .map(|(m, focus)| Row {
                label: m.label,
                detail: m.detail,
                action: m.action,
                off: m.off,
                focus: focus.clone(),
            })
            .collect();
    }
    pub fn rows_in(&self, lang: UiLanguage) -> Vec<(String, String, Option<&'static str>)> {
        self.rows
            .iter()
            .map(|r| {
                (
                    r.label.to_string(),
                    lang.select(&r.detail[0], &r.detail[1]).to_string(),
                    r.kind(),
                )
            })
            .collect()
    }
    pub fn lines_in(&self, lang: UiLanguage) -> Vec<String> {
        self.reason
            .iter()
            .chain(self.notes.iter())
            .map(|t| lang.select(&t[0], &t[1]).to_string())
            .collect()
    }
}

/// Whether a driver of a selected pack implements `kind`: a descriptor driver or an executable
/// one, allowed on this PC or not.
pub(super) fn implemented(registry: &Registry, kind: &TypeId) -> bool {
    registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .flat_map(|pack| &pack.drivers)
        .any(|driver| driver.implements.contains(kind))
}
/// The reason of the driver step of a type no driver implements.
pub(super) fn no_driver(lang: UiLanguage) -> &'static str {
    lang.label(
        "no driver implements this type",
        "이 타입을 구현하는 드라이버 없음",
    )
}
fn pair(english: impl Into<SharedString>, korean: impl Into<SharedString>) -> [SharedString; 2] {
    [english.into(), korean.into()]
}
/// The words `make` gives in each window language, English first.
fn both(make: impl Fn(UiLanguage) -> String) -> [SharedString; 2] {
    let text = crate::editor::said(make);
    [text.english.into(), text.korean.into()]
}
fn state(state: PackState) -> [SharedString; 2] {
    both(|lang| hbs_workspace::pack_state_text(state, crate::model_language(lang)).to_owned())
}
/// Whether a pack in this state waits for a person's allow (the pack manager's [Allow]).
fn allowable(state: PackState) -> bool {
    matches!(state, PackState::NotEnabled | PackState::Changed)
}

pub(super) struct Inputs<'a> {
    pub kind: &'a TypeId,
    pub ready: &'a RegistryReady,
    pub registries: &'a Registries,
    pub shelf: Option<&'a Result<Arc<TemplateShelf>, LocalizedText>>,
    pub placing: &'a HashMap<Arc<Path>, Placing>,
    /// Why nothing can be placed in a project: no folder, or no project file.
    pub no_project: Option<[&'static str; 2]>,
}

/// The folder an [Allow…] opens for `pack`: its place in the project, else in the user place.
fn allow_folder(registries: &Registries, pack: &hbs_catalog::PackEntry) -> Option<Arc<Path>> {
    [PackPlace::Project, PackPlace::User]
        .into_iter()
        .find_map(|place| registries.pack_folder(pack, place))
        .map(Arc::from)
}
/// The [Allow…] of `pack`, or why the folder to allow is not known.
fn allow_row(label: SharedString, registries: &Registries, pack: &hbs_catalog::PackEntry) -> Made {
    let folder = allow_folder(registries, pack);
    Made {
        label,
        detail: state(pack.state),
        off: folder
            .is_none()
            .then(|| pair("the pack folder is not known", "팩 폴더를 알 수 없음")),
        action: folder.map_or(RowAction::None, RowAction::Allow),
    }
}

pub(super) fn guide(inputs: Inputs<'_>) -> DriverGuide {
    let registry = &inputs.ready.snapshot().registry;
    let mut guide = DriverGuide::default();
    if implemented(registry, inputs.kind) {
        // Drivers of the type declared by a pack this PC does not allow: each with [Allow…]
        // (the driver list shows them off with the pack's state).
        for pack in registry
            .packs()
            .iter()
            .filter(|p| p.selected && allowable(p.state))
        {
            for driver in pack
                .drivers
                .iter()
                .filter(|d| d.implements.contains(inputs.kind))
            {
                let label = format!("{} · {}", pack.id.as_str(), driver.id.as_str()).into();
                guide.made.push(allow_row(label, inputs.registries, pack));
            }
        }
        return guide;
    }
    guide.reason = Some(both(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Driver · Unavailable ({})",
            "드라이버 · 쓸 수 없음({})",
            no_driver(lang)
        )
    }));
    let no_project = inputs.no_project.map(|[en, ko]| pair(en, ko));
    // One template request at a time: while one waits, no other row asks (the pack manager
    // takes one pack request at a time).
    let waiting = inputs
        .placing
        .values()
        .any(|p| matches!(p, Placing::Waiting))
        .then(|| pair("waiting for response", "응답 대기 중"));
    let place_off = waiting.or_else(|| no_project.clone());
    match inputs.shelf {
        None => guide.notes.push(match inputs.registries.templates_place() {
            Some(_) => pair("Reading the shipped templates", "실린 템플릿을 읽는 중"),
            None => pair(
                "Shipped templates · Unavailable (no template place)",
                "실린 템플릿 · 쓸 수 없음(템플릿 자리 없음)",
            ),
        }),
        Some(Err(why)) => guide.notes.push(both(|lang| {
            hbs_ui::ui_format!(
                lang,
                "Shipped templates · Unavailable ({})",
                "실린 템플릿 · 쓸 수 없음({})",
                why.text(crate::model_language(lang))
            )
        })),
        Some(Ok(shelf)) => {
            for (template, driver) in shelf.of_type(inputs.kind) {
                let transports = driver
                    .transports
                    .iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let label: SharedString = format!(
                    "{} · {} · {transports}",
                    template.pack.as_str(),
                    driver.id.as_str()
                )
                .into();
                // A pack of that id the registry holds: its state word, and [Allow…] while
                // it waits for one. No button places a template over it.
                if let Some(pack) = registry.packs().iter().find(|p| p.id == template.pack) {
                    guide.made.push(if allowable(pack.state) {
                        allow_row(label, inputs.registries, pack)
                    } else {
                        Made {
                            label,
                            detail: state(pack.state),
                            action: RowAction::None,
                            off: None,
                        }
                    });
                    continue;
                }
                let place = RowAction::Place(template.folder.clone());
                guide.made.push(match inputs.placing.get(&template.folder) {
                    Some(Placing::Waiting) => Made {
                        label,
                        detail: pair("Waiting for response", "응답 대기 중"),
                        action: place,
                        off: Some(pair("waiting for response", "응답 대기 중")),
                    },
                    Some(Placing::Answered(Ok(word))) => Made {
                        label,
                        detail: pair(word.english.clone(), word.korean.clone()),
                        action: RowAction::None,
                        off: None,
                    },
                    Some(Placing::Answered(Err(why))) => Made {
                        label,
                        detail: both(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Pack operation failed · {}",
                                "팩 작업 실패 · {}",
                                why.text(crate::model_language(lang))
                            )
                        }),
                        action: place,
                        off: place_off.clone(),
                    },
                    None => Made {
                        label,
                        detail: pair("Shipped template", "실린 템플릿"),
                        action: place,
                        off: place_off.clone(),
                    },
                });
            }
            if guide.made.is_empty() {
                guide.notes.push(pair(
                    "No shipped template for this type",
                    "이 타입의 실린 템플릿 없음",
                ));
                guide.made.push(Made {
                    label: SharedString::default(),
                    detail: pair("", ""),
                    action: RowAction::Install,
                    off: None,
                });
            }
            for (folder, why) in &shelf.unreadable {
                guide.notes.push(both(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Shipped template not read · {} · {}",
                        "읽지 못한 실린 템플릿 · {} · {}",
                        folder.display(),
                        why.text(crate::model_language(lang))
                    )
                }));
            }
        }
    }
    guide.notes.push(pair(
        "1 Place in the project · 2 Allow · 3 Choose the driver",
        "1 프로젝트에 두기 · 2 허용 · 3 드라이버 고르기",
    ));
    guide
}

//! Package UXR-W3I (contract change UXR-C4, ADR 0072 decision 1, `ux.md` 2.3 「무인 실행 허가의
//! 목록」): this PC's unattended permits as the engine last read them, on the shell's dialog
//! layer, each with the person's [Revoke].
//!
//! - The rows are the station's listing (`BenchSnapshot::pc_permits`) worded in the words of
//!   `hbs permit list` (`hbs_cli.md` FX-CLI2): the dialog reads no store and keeps no list of its
//!   own. The header says when the engine read them; [Refresh] asks again. Nothing reads by
//!   itself.
//! - [Revoke] asks the assembly to confirm ([`PermitListEvent::Revoke`]); it sends nothing. The
//!   row stays until the engine's answer replaces the list, and says `요청됨 · 엔진 응답 대기`
//!   while it waits. There is no key and no command for it.
use crate::approval::utc_text;
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_schema::language::{LocalizedText, StatusWord};
use hbs_station::{
    ClientError, DeviceIdentity, Known, ListedPermit, PERMIT_UNKNOWN, PcPermits, PermitFailure,
    PermitListing, PermitRequest, Station, StationEvent,
};
use hbs_ui::{Button, UiAppearance, UiLanguage, list::VirtualList};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// What the dialog asks of its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermitListEvent {
    /// [Refresh]: list again.
    Refresh,
    /// A row's [Revoke]: confirm, then revoke `id`. `line` is the row's line in both languages
    /// for the confirmation.
    Revoke { id: Arc<str>, line: LocalizedText },
    /// [Close] or Escape.
    Close,
}

/// Where the read a person asked for last stands while it is not with the engine (package
/// UXR-T2): the dialog says it, so that a read that could not be asked for shows why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PermitRead {
    /// None was asked for, or it went to the engine: the station says the rest.
    #[default]
    Asked,
    /// It waits for the engine session to open.
    OpeningSession,
    /// It could not be asked for: the reason, without `쓸 수 없음`.
    Unavailable(LocalizedText),
}

/// The list's height in rem: a dialog's list height, not a spacing step.
const PERMIT_LIST_HEIGHT_REM: f32 = 16.;
/// The dialog's width at the default UI size: a dialog width, not a spacing step.
const PERMIT_DIALOG_WIDTH: f32 = 720.;

/// One row as drawn: its words and whether its [Revoke] can be pressed (and why not).
struct Row {
    id: Arc<str>,
    line: LocalizedText,
    shown: SharedString,
    reason: Option<SharedString>,
    focus: FocusHandle,
}

/// The words of a permit in `lang`, those of a line of `hbs permit list`: `<id> · 만료 <UTC> ·
/// <만료 여부> · 벤치 <이름> · DUT 프로필 <이름> · 장비 <장비>(<신원>), … · <테스트 묶음>`, and the
/// watchdog exception when the permit has it. An expiry state the engine did not give is
/// `알 수 없음`.
pub fn permit_line_in(lang: UiLanguage, permit: &ListedPermit) -> String {
    let model = crate::model_language(lang);
    let state = match permit.expired {
        Some(true) => lang.label("Expiry time passed", "만료 시각 지남"),
        Some(false) => lang.label("Before expiry time", "만료 시각 전"),
        None => StatusWord::Unknown.text(model),
    };
    let devices = if permit.devices.is_empty() {
        lang.label("No devices", "장비 없음").to_owned()
    } else {
        let each: Vec<String> = permit
            .devices
            .iter()
            .map(|d| {
                let word = match &d.identity {
                    Known::Known(DeviceIdentity::Matched) => StatusWord::Match.text(model).into(),
                    Known::Known(DeviceIdentity::Undeclared) => {
                        StatusWord::NoDeclaration.text(model).into()
                    }
                    Known::Known(DeviceIdentity::Unverifiable) => {
                        StatusWord::CannotVerify.text(model).into()
                    }
                    Known::Known(DeviceIdentity::Mismatched) => {
                        StatusWord::Mismatch.text(model).into()
                    }
                    Known::Unrecognized(raw) => format!(
                        "{} {raw}",
                        StatusWord::ValueUnknownToThisVersion.text(model)
                    ),
                };
                let device = &d.device;
                hbs_ui::ui_format!(lang, "{device} ({word})", "{device}({word})")
            })
            .collect();
        let list = each.join(", ");
        hbs_ui::ui_format!(lang, "Devices {list}", "장비 {list}")
    };
    let bundle = match &permit.test_bundle {
        Some(digest) => hbs_ui::ui_format!(lang, "Test bundle {digest}", "테스트 묶음 {digest}"),
        None => lang.label("No test bundle", "테스트 묶음 없음").to_owned(),
    };
    let expiry = utc_text(permit.expires_utc);
    let mut line = hbs_ui::ui_format!(
        lang,
        "{} · Expires {expiry} · {state} · Bench {} · DUT profile {} · {devices} · {bundle}",
        "{} · 만료 {expiry} · {state} · 벤치 {} · DUT 프로필 {} · {devices} · {bundle}",
        permit.permit,
        permit.bench,
        permit.profile
    );
    if permit.without_watchdog {
        line.push_str(lang.label(
            " · Unattended operation without a watchdog allowed",
            " · 워치독 없는 무인 실행 허용",
        ));
    }
    line
}

/// `요청됨 · 엔진 응답 대기` (the fixed words of a bench request, `ux.md` 3).
fn awaiting_in(lang: UiLanguage) -> String {
    let model = crate::model_language(lang);
    format!(
        "{} · {}",
        StatusWord::Requested.text(model),
        StatusWord::AwaitingEngineResponse.text(model)
    )
}

/// The header in `lang`: the count and when the engine read them, or that a read waits, or that
/// none came yet; and that the read waits for the engine session to open.
pub fn permit_header_in(lang: UiLanguage, permits: &PcPermits, read: &PermitRead) -> String {
    let opening = StatusWord::OpeningSession.text(crate::model_language(lang));
    let opening = (*read == PermitRead::OpeningSession).then_some(opening);
    let title = lang.label("Unattended permits on this PC", "이 PC의 무인 실행 허가");
    let Some(listing) = &permits.listing else {
        return match permits.pending {
            Some(PermitRequest::List) => format!("{title} · {}", awaiting_in(lang)),
            _ => format!(
                "{title} · {}",
                opening.unwrap_or(StatusWord::Unknown.text(crate::model_language(lang)))
            ),
        };
    };
    let n = listing.permits.len();
    let read = match listing.listed_utc {
        Some(seconds) => {
            let at = utc_text(seconds);
            hbs_ui::ui_format!(lang, "read at {at}", "{at}에 읽음")
        }
        None => lang.label("Unknown time", "시각 알 수 없음").to_owned(),
    };
    let mut header = hbs_ui::ui_format!(lang, "{title} · {n} · {read}", "{title} · {n}개 · {read}");
    if permits.pending == Some(PermitRequest::List) {
        header.push_str(" · ");
        header.push_str(&awaiting_in(lang));
    } else if let Some(opening) = opening {
        header.push_str(" · ");
        header.push_str(opening);
    }
    header
}

/// The words of a request that did not come to an answer, in `lang`: a store the engine could
/// not read or write is `쓸 수 없음(PC 저장소: <이유>)`; an id it does not hold, a refusal, a lost
/// answer are the client's words of it (code, kind, the engine's words and reason). A revoke's
/// failure names its id.
pub fn permit_failure_in(lang: UiLanguage, failure: &PermitFailure) -> String {
    let model = crate::model_language(lang);
    let store = match &failure.error {
        ClientError::Remote(reply)
            if reply.data.detail.as_deref() != Some(PERMIT_UNKNOWN)
                && reply.data.detail.as_deref() != Some("bench_request_refused") =>
        {
            reply
                .data
                .reason
                .as_deref()
                .map(|reason| lang.select(&reason.english, &reason.korean).clone())
        }
        _ => None,
    };
    let words = match store {
        Some(reason) => hbs_schema::language::unavailable(
            model,
            &hbs_ui::ui_format!(lang, "PC store: {reason}", "PC 저장소: {reason}"),
        ),
        None => failure.error.detail_in(model),
    };
    match &failure.request {
        PermitRequest::List => words,
        PermitRequest::Revoke(id) => {
            hbs_ui::ui_format!(lang, "{id} · Revoke · {words}", "{id} · 거두기 · {words}")
        }
    }
}

/// The dialog of this PC's unattended permits.
pub struct PermitListDialog {
    station: Entity<Station>,
    /// The read asked for last, while it is not with the engine.
    read: PermitRead,
    /// The listing shown last: a later one is a read that came, and `read` is over.
    listing: Option<Arc<PermitListing>>,
    look: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Vec<Row>>>,
    header: SharedString,
    empty: bool,
    failure: Option<SharedString>,
    /// Why the read asked for last could not be asked for.
    unread: Option<SharedString>,
    /// Why [Refresh] cannot be pressed now.
    refresh_reason: Option<SharedString>,
    refresh_focus: FocusHandle,
    close_focus: FocusHandle,
    _station: gpui::Subscription,
}
impl EventEmitter<PermitListEvent> for PermitListDialog {}
impl Focusable for PermitListDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.refresh_focus.clone()
    }
}

impl PermitListDialog {
    pub fn new(
        station: Entity<Station>,
        look: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let rows: Rc<RefCell<Vec<Row>>> = Rc::default();
        let drawn = rows.clone();
        let weak = cx.weak_entity();
        let row_look = look.clone();
        let lang = look.read(cx).snapshot().language;
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                lang.label(
                    "No unattended permits on this PC",
                    "이 PC에 무인 실행 허가 없음",
                ),
                look.clone(),
                2,
                move |index, style, _, _| {
                    let rows = drawn.borrow();
                    let Some(row) = rows.get(index) else {
                        return div().into_any_element();
                    };
                    let view = weak.clone();
                    let id = row.id.clone();
                    let line = row.line.clone();
                    let pressable = row.reason.is_none();
                    div()
                        .flex()
                        .items_center()
                        .gap(gpui::px(style.metrics.space()))
                        .px(gpui::px(style.metrics.padding()))
                        .size_full()
                        .min_w_0()
                        .child(div().flex_1().min_w_0().child(hbs_ui::TruncatedLabel::new(
                            SharedString::from(format!("permit-row-{index}")),
                            row.shown.clone(),
                            row_look.clone(),
                        )))
                        .child(
                            Button::new(
                                SharedString::from(format!("permit-revoke-{index}")),
                                style.language.label("Revoke", "거두기"),
                                &row.focus,
                                row_look.clone(),
                            )
                            .disabled(!pressable)
                            .unavailable(row.reason.clone())
                            .on_activate(move |_, cx| {
                                if pressable {
                                    let _ = view.update(cx, |_, cx| {
                                        cx.emit(PermitListEvent::Revoke {
                                            id: id.clone(),
                                            line: line.clone(),
                                        })
                                    });
                                }
                            }),
                        )
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let subscription = cx.subscribe(&station, |dialog, _, event: &StationEvent, cx| {
            if let StationEvent::Changed(snapshot) = event {
                dialog.refresh(&snapshot.bench.pc_permits, cx);
            }
        });
        let mut last = lang;
        let model = station.clone();
        cx.observe(&look, move |dialog, look, cx| {
            let next = look.read(cx).snapshot().language;
            if next != last {
                last = next;
                let permits = model.read(cx).snapshot().bench.pc_permits.clone();
                dialog.refresh(&permits, cx);
            }
        })
        .detach();
        let permits = station.read(cx).snapshot().bench.pc_permits.clone();
        let mut dialog = Self {
            station,
            read: PermitRead::default(),
            listing: permits.listing.clone(),
            look,
            list,
            rows,
            header: SharedString::default(),
            empty: true,
            failure: None,
            unread: None,
            refresh_reason: None,
            refresh_focus: hbs_ui::focus_handle(1, cx),
            close_focus: hbs_ui::focus_handle(3, cx),
            _station: subscription,
        };
        dialog.refresh(&permits, cx);
        dialog
    }

    /// Where the read asked for last stands while it is not with the engine (the owner of the
    /// engine session says it). It is over once a later listing comes.
    pub fn set_read(&mut self, read: PermitRead, cx: &mut Context<Self>) {
        if self.read != read {
            self.read = read;
            let permits = self.station.read(cx).snapshot().bench.pc_permits.clone();
            self.refresh(&permits, cx);
        }
    }

    /// The rows, the header and the failure of `permits` in the window's language: worded here,
    /// outside paint.
    fn refresh(&mut self, permits: &PcPermits, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let same = match (&self.listing, &permits.listing) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (old, new) => old.is_none() && new.is_none(),
        };
        if !same {
            self.listing = permits.listing.clone();
            self.read = PermitRead::Asked;
        }
        self.header = permit_header_in(lang, permits, &self.read).into();
        self.unread = match &self.read {
            PermitRead::Unavailable(why) => {
                let model = crate::model_language(lang);
                Some(hbs_schema::language::unavailable(model, why.text(model)).into())
            }
            PermitRead::Asked | PermitRead::OpeningSession => None,
        };
        self.failure = permits
            .failure
            .as_deref()
            .map(|failure| permit_failure_in(lang, failure).into());
        let waiting: Option<SharedString> = permits.pending.as_ref().map(|_| {
            hbs_ui::ui_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                lang.label("awaiting engine response", "엔진 응답 대기")
            )
            .into()
        });
        self.refresh_reason = waiting.clone();
        let listed: &[ListedPermit] = permits
            .listing
            .as_ref()
            .map_or(&[], |listing| &listing.permits);
        let mut rows = self.rows.borrow_mut();
        let focus: Vec<FocusHandle> = rows.drain(..).map(|row| row.focus).collect();
        let mut handles = focus.into_iter();
        for permit in listed {
            let id: Arc<str> = Arc::from(permit.permit.as_str());
            let [english, korean] =
                [UiLanguage::English, UiLanguage::Korean].map(|lang| permit_line_in(lang, permit));
            let line = LocalizedText { english, korean };
            let mut shown = lang.select(&line.english, &line.korean).clone();
            if permits.pending == Some(PermitRequest::Revoke(id.clone())) {
                shown.push_str(" · ");
                shown.push_str(&awaiting_in(lang));
            }
            rows.push(Row {
                id,
                line,
                shown: shown.into(),
                reason: waiting.clone(),
                focus: handles
                    .next()
                    .unwrap_or_else(|| hbs_ui::focus_handle(2, cx)),
            });
        }
        let count = rows.len();
        drop(rows);
        self.empty = permits.listing.is_some() && count == 0;
        self.list.update(cx, |list, cx| {
            list.set_empty_label(
                if permits.listing.is_some() {
                    lang.label(
                        "No unattended permits on this PC",
                        "이 PC에 무인 실행 허가 없음",
                    )
                } else {
                    ""
                },
                cx,
            );
            list.set_count(count, cx);
        });
        cx.notify();
    }

    /// The header line as drawn.
    pub fn header(&self) -> &str {
        &self.header
    }
    /// Each row's line as drawn, in the list's order.
    pub fn row_lines(&self) -> Vec<String> {
        self.rows
            .borrow()
            .iter()
            .map(|r| r.shown.to_string())
            .collect()
    }
    /// Whether the engine's read has no permit (`이 PC에 무인 실행 허가 없음`).
    pub fn says_none(&self) -> bool {
        self.empty
    }
    /// The failure line as drawn.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    /// The line of a read that could not be asked for, as drawn.
    pub fn unread(&self) -> Option<&str> {
        self.unread.as_deref()
    }
    /// Why the row's [Revoke] cannot be pressed now; `None` when it can.
    pub fn revoke_reason(&self, index: usize) -> Option<String> {
        self.rows
            .borrow()
            .get(index)
            .and_then(|r| r.reason.as_ref().map(|r| r.to_string()))
    }
    /// The press of row `index`'s [Revoke], as a pointer gives it: the confirmation is asked
    /// for; nothing is sent.
    pub fn press_revoke(&mut self, index: usize, cx: &mut Context<Self>) {
        let rows = self.rows.borrow();
        let Some(row) = rows.get(index).filter(|r| r.reason.is_none()) else {
            return;
        };
        let event = PermitListEvent::Revoke {
            id: row.id.clone(),
            line: row.line.clone(),
        };
        drop(rows);
        cx.emit(event);
    }
    /// The press of [Refresh].
    pub fn press_refresh(&mut self, cx: &mut Context<Self>) {
        if self.refresh_reason.is_none() {
            cx.emit(PermitListEvent::Refresh);
        }
    }
}

impl Render for PermitListDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let gap = gpui::px(style.metrics.padding());
        let this = cx.weak_entity();
        let refresh = Button::new(
            "permit-refresh",
            lang.label("Refresh", "새로 고침"),
            &self.refresh_focus,
            self.look.clone(),
        )
        .disabled(self.refresh_reason.is_some())
        .unavailable(self.refresh_reason.clone())
        .on_activate(move |_, cx| {
            let _ = this.update(cx, |d, cx| d.press_refresh(cx));
        });
        let this = cx.weak_entity();
        let close = Button::new(
            "permit-close",
            lang.label("Close", "닫기"),
            &self.close_focus,
            self.look.clone(),
        )
        .on_activate(move |_, cx| {
            let _ = this.update(cx, |_, cx| cx.emit(PermitListEvent::Close));
        });
        let body = div()
            .id("permit-list")
            .debug_selector(|| "permit-list".into())
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape"
                    && event.keystroke.modifiers == gpui::Modifiers::default()
                {
                    cx.emit(PermitListEvent::Close);
                    cx.stop_propagation();
                }
            }))
            .w(style
                .metrics
                .scaled_px(PERMIT_DIALOG_WIDTH)
                .min(window.viewport_size().width * 0.85))
            .flex()
            .flex_col()
            .gap(gap)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(gap)
                    .min_w_0()
                    .child(div().flex_1().min_w_0().child(hbs_ui::TruncatedLabel::new(
                        "permit-header",
                        self.header.clone(),
                        self.look.clone(),
                    )))
                    .child(refresh),
            )
            .child(
                div()
                    .h(gpui::px(style.metrics.rem_pixels(PERMIT_LIST_HEIGHT_REM)))
                    .min_w_0()
                    .child(self.list.clone()),
            )
            .children(
                [self.unread.clone(), self.failure.clone()]
                    .into_iter()
                    .flatten()
                    .filter_map(|line| {
                        crate::state_label(
                            line,
                            (hbs_ui::icons::Icon::Error, hbs_ui::StatusTone::Error),
                            &self.look,
                        )
                    }),
            );
        let view = cx.weak_entity();
        hbs_ui::modal::DialogFrame::new(
            style,
            lang.label("Unattended permits", "무인 실행 허가 목록"),
            body,
            move |_, cx| {
                let _ = view.update(cx, |_, cx| cx.emit(PermitListEvent::Close));
            },
        )
        .right(close)
    }
}

#[cfg(test)]
#[cfg(feature = "fixtures")]
#[path = "../tests/permits/mod.rs"]
mod tests;

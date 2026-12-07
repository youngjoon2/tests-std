use super::*;
use crate::conformance;
use gpui::{AnyElement, EventEmitter};
use hbs_schema::language::Language;
use hbs_schema::next_step::{self, Pack, Verb};
use hbs_station::{SessionState, StationEvent};
pub(super) struct Controls {
    pub(super) folder: Entity<TextInput>,
    pub(super) interpreter: Entity<TextInput>,
    pub(super) id: Entity<TextInput>,
    /// The digest the person states (ADR 0060): of a folder, optional; of a zip, required.
    pub(super) expected: Entity<TextInput>,
    focus: [FocusHandle; 6],
    /// [Inspect folder] at the head of the chosen pack's details, before the id field.
    pub(super) inspect_chosen: FocusHandle,
    /// [Browse…] for the folder, [Browse zip…] and [Browse…] for the interpreter: each in the
    /// tab order right after its field (a tab index tie goes by paint order).
    browse: [FocusHandle; 3],
    more: Entity<hbs_ui::menu::Menu>,
    region: hbs_ui::FocusRegion,
    _subscriptions: Vec<Subscription>,
}
/// What a [Browse…] button chooses in the system path window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Browse {
    Folder,
    Archive,
    Interpreter,
}
impl Controls {
    pub fn new(
        look: &Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<PacksPanel>,
    ) -> Self {
        let mut input =
            |i| cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, tab + i, w, cx));
        let folder = input(0);
        let interpreter = input(1);
        let id = input(2);
        // The id field is not in the install dialog, the digest field is: they share an index.
        let expected = input(2);
        let mut subs = Vec::new();
        for edit in [&folder, &interpreter, &expected] {
            subs.push(cx.subscribe_in(edit, w, |p, _, e: &TextInputEvent, w, cx| {
                if matches!(e, TextInputEvent::Changed(_)) {
                    p.after_reload = None;
                    p.invalidate(cx);
                    if let Some(c) = &p.controls
                        && !c.id.read(cx).value().is_empty()
                        && let Err(e) = c.id.update(cx, |f, cx| f.set_value("", w, cx))
                    {
                        p.message = Some(said(|lang| e.message_in(lang)));
                        cx.notify();
                    }
                }
            }));
        }
        subs.push(cx.subscribe(&id, |p, _, e: &TextInputEvent, cx| {
            if matches!(e, TextInputEvent::Changed(_)) {
                p.confirmation = None;
                p.refresh_buttons(cx);
                cx.notify()
            }
        }));
        use hbs_ui::menu::{Menu, MenuEntry, MenuSelected};
        let more = cx.new(|cx| {
            Menu::new(
                "더 보기",
                [
                    ("Mark as in development", "개발 중으로 지정"),
                    ("Conformance test", "적합성 시험"),
                    ("Refresh", "새로 고침"),
                ]
                .into_iter()
                .map(|(en, ko)| MenuEntry::new(ko).with_english(Some(en.into())))
                .collect(),
                look.clone(),
                tab + 10,
                cx,
            )
            .with_english("More")
            .with_trigger_icon(hbs_ui::icons::Icon::More)
        });
        subs.push(cx.subscribe(
            &more,
            |panel, _, event: &MenuSelected, cx| match event.index {
                0 => panel.request(Op::Develop, cx),
                1 => panel.request(Op::Test, cx),
                2 => {
                    if let Some(reg) = &panel.registries {
                        reg.update(cx, |r, cx| r.reload(cx));
                    }
                }
                _ => {}
            },
        ));
        Self {
            more,
            region: hbs_ui::FocusRegion::new(tab, cx),
            folder,
            interpreter,
            id,
            expected,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab + 3 + i as isize, cx)),
            inspect_chosen: hbs_ui::focus_handle(tab + 2, cx),
            browse: [0, 0, 1].map(|i| hbs_ui::focus_handle(tab + i, cx)),
            _subscriptions: subs,
        }
    }
}
use hbs_station::{
    DigestExclusion, DigestMatch, DigestSubject, PackConflict, ReportPlace, ReportState,
    VerificationLevel,
};
use hbs_ui::icons::Icon;

fn word<T>(
    lang: hbs_ui::UiLanguage,
    value: &Known<T>,
    label: impl FnOnce(&T) -> &'static str,
) -> String {
    match value {
        Known::Known(v) => label(v).into(),
        Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    }
}
/// The state word of a report in `lang` (package UXR-W3H: the wizard's template row).
pub(super) fn reported_state_in(lang: hbs_ui::UiLanguage, value: &Known<ReportState>) -> String {
    reported_state(lang, value)
}
fn reported_state(lang: hbs_ui::UiLanguage, value: &Known<ReportState>) -> String {
    word(lang, value, |s| match s {
        ReportState::Product => state(lang, PackState::Product),
        ReportState::ProductUnverified => state(lang, PackState::ProductUnverified),
        ReportState::Enabled => state(lang, PackState::Enabled),
        ReportState::NotEnabled => state(lang, PackState::NotEnabled),
        ReportState::Development => state(lang, PackState::Development),
        ReportState::Changed => state(lang, PackState::Changed),
        ReportState::Unavailable => lang.label("cannot read pack files", "팩 파일을 읽을 수 없음"),
    })
}
fn conflict(lang: hbs_ui::UiLanguage, value: &Known<PackConflict>) -> String {
    word(lang, value, |v| match v {
        PackConflict::Conflict => lang.label("pack content conflict", "팩 내용 충돌"),
        PackConflict::AmbiguousPin => {
            lang.label("ambiguous pack pin", "고정한 팩을 하나로 정할 수 없음")
        }
    })
}
/// What a matched digest means and does not (`ux.md` 3): the line under it wherever it is shown.
pub(super) fn digest_meaning(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label(
        "The bytes received are the bytes of this value. It does not say who made them. It is not a signature.",
        "받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.",
    )
}
/// `다이제스트 일치 · <what was hashed> · <digest>`.
fn digest_match_line(lang: hbs_ui::UiLanguage, m: &DigestMatch) -> String {
    let subject = word(lang, &m.subject, |s| match s {
        DigestSubject::Pack => lang.label("Pack digest", "팩 다이제스트"),
        DigestSubject::Archive => lang.label("Archive SHA-256", "아카이브 SHA-256"),
    });
    format!(
        "{} · {subject} · {}",
        hbs_schema::language::StatusWord::DigestMatches.label_with(lang.labels()),
        m.digest
    )
}
/// Why a stated digest is not taken as it is typed, or `None`: empty is no digest; anything else
/// is the one text form `sha256:` and 64 lowercase hexadecimal digits.
fn stated_digest(lang: hbs_ui::UiLanguage, text: &str) -> Result<Option<String>, String> {
    if text.is_empty() {
        return Ok(None);
    }
    hbs_schema::Digest::new(text)
        .map(|d| Some(d.as_str().to_owned()))
        .ok_or_else(|| {
            lang.label(
                "expected digest is not sha256: and 64 lowercase hexadecimal digits",
                "기대 다이제스트가 sha256:와 소문자 16진 64자리가 아님",
            )
            .into()
        })
}
/// A path the engine reads as an archive: a `.zip` name (the engine also checks that it is no
/// folder; the panel does no file system work while it answers a keystroke).
pub(super) fn zip_path(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}
/// The pack an off button's next step names (package PKG-HINT-G): the folder the request
/// carries, the reported id and, as the engine read them, the interpreters it declares. The
/// engine inspects only a pack whose interpreter is the one a declaration may name
/// (`hbs_schema::next_step::INTERPRETER`), so a report that needs an interpreter declares that
/// one. `None` without an inspection: what the pack declares is then not known, and the reason
/// stands alone.
fn hint_pack(r: &PackReport, folder: &str) -> Option<Pack> {
    let inspection = r.inspection.as_ref()?;
    Some(Pack {
        folder: folder.to_owned(),
        id: r.pin.id.clone(),
        interpreters: if inspection.needs_interpreter {
            vec![next_step::INTERPRETER.to_owned()]
        } else {
            Vec::new()
        },
    })
}
/// The icon of a reported pack state: permitted is information, every other is a warning.
fn reported_icon(value: &Known<ReportState>) -> Icon {
    match value {
        Known::Known(ReportState::Product | ReportState::Enabled) => Icon::Info,
        _ => Icon::Warning,
    }
}
/// Where the lines of an inspected folder stand in the detail list: its group headings, the
/// heading with the conformance test's button and the line with [Allow again…].
#[derive(Default)]
struct Layout {
    headings: Vec<usize>,
    test: Option<usize>,
    allow_again: Option<usize>,
}
/// The lines of an inspected folder, each with the icon of a state it says (FR-UXB-10): the
/// pack state, a conflict, `코드 없음`, the verification levels, what the digest leaves out
/// and `샌드박스 없음`.
fn report_rows(
    lang: hbs_ui::UiLanguage,
    r: &PackReport,
    mut layout: Option<&mut Layout>,
) -> Vec<(String, Option<Icon>)> {
    let mut lines = vec![
        (
            format!("{} {} · {}", r.pin.id, r.pin.version, r.pin.digest),
            None,
        ),
        (r.folder.clone(), None),
        (
            reported_state(lang, &r.state),
            Some(reported_icon(&r.state)),
        ),
    ];
    if let Some(l) = layout.as_deref_mut() {
        l.headings.push(0);
        lines.insert(0, (lang.label("Pack", "팩").into(), None));
        // What changed since it was allowed, right under the state (package UXR-W3O), and the
        // rest of the pack's lines in a group of their own after it.
        let changed = conformance::changed_rows(lang, r);
        if !changed.is_empty() {
            l.headings.push(lines.len());
            lines.extend(changed);
            l.allow_again = Some(lines.len() - 1);
            l.headings.push(lines.len());
            lines.push((lang.label("Contents", "내용").into(), None));
        }
    }
    // The stated digest the engine found equal (ADR 0060), and what that does not mean.
    if let Some(m) = &r.digest_match {
        lines.push((digest_match_line(lang, m), Some(Icon::Info)));
        lines.push((digest_meaning(lang).into(), None));
    }
    if let Some(g) = &r.grant {
        lines.push((
            format!(
                "{} · {}",
                if g.development {
                    lang.label("Allow development in this folder", "이 폴더의 개발 중 허용")
                } else {
                    lang.label("Permitted content", "허용한 내용")
                },
                g.pin.digest
            ),
            None,
        ));
        if let Some(p) = &g.interpreter {
            lines.push((
                hbs_ui::ui_format!(
                    lang,
                    "Granted interpreter · {p}",
                    "허용 기록의 인터프리터 · {p}"
                ),
                None,
            ));
        }
    }
    if let Some(reason) = &r.conflict {
        lines.push((conflict(lang, reason), Some(Icon::Warning)));
    }
    let Some(d) = &r.inspection else {
        return lines;
    };
    lines.push((
        hbs_ui::ui_format!(lang, "License · {}", "라이선스 · {}", d.license),
        None,
    ));
    if d.commands.is_empty() {
        lines.push((
            hbs_schema::language::StatusWord::NoCode
                .label_with(lang.labels())
                .into(),
            Some(Icon::Info),
        ));
    }
    for cmd in &d.commands {
        lines.push((
            cmd.program.as_ref().map_or_else(
                || {
                    lang.label(
                        "Executable · Interpreter required",
                        "실행 파일 · 인터프리터 지정 필요",
                    )
                    .into()
                },
                |p| hbs_ui::ui_format!(lang, "Executable · {p}", "실행 파일 · {p}"),
            ),
            None,
        ));
        lines.extend(cmd.args.iter().enumerate().map(|(i, arg)| {
            (
                hbs_ui::ui_format!(lang, "Argument {} · {arg}", "인자 {} · {arg}", i + 1),
                None,
            )
        }));
    }
    if let Some(l) = layout.as_deref_mut() {
        let tested = conformance::result_rows(lang, r);
        if !tested.is_empty() {
            l.headings.push(lines.len());
            lines.extend(tested);
        }
        l.headings.push(lines.len());
        l.test = Some(lines.len());
        lines.push((lang.label("Drivers", "드라이버").into(), None));
    }
    lines.extend(d.transports.iter().map(|t| {
        (
            hbs_ui::ui_format!(
                lang,
                "Transport · {} · {}",
                "통신 수단 · {} · {}",
                t.driver,
                t.transport
            ),
            None,
        )
    }));
    for v in &d.verification {
        lines.push((
            format!(
                "{}.{} · {}",
                v.driver,
                v.capability,
                word(lang, &v.level, |l| match l {
                    VerificationLevel::Declared =>
                        hbs_schema::language::StatusWord::Declared.label_with(lang.labels()),
                    VerificationLevel::SelfSimulation =>
                        hbs_schema::language::StatusWord::MatchesOwnSimulation
                            .label_with(lang.labels()),
                })
            ),
            Some(Icon::Info),
        ));
        // The conformance test's notes of that capability (package UXR-W3O).
        if layout.is_some() {
            lines.extend(conformance::note_rows(lang, r, v));
        }
    }
    if let Some(l) = layout {
        l.headings.push(lines.len());
        lines.push((lang.label("Files", "파일").into(), None));
    }
    lines.extend(d.files.iter().map(|f| {
        (
            hbs_ui::ui_format!(
                lang,
                "Included in digest · {} · {}",
                "다이제스트 범위 · {} · {}",
                f.path,
                f.digest
            ),
            None,
        )
    }));
    lines.extend(d.digest_exclusions.iter().map(|x| {
        (
            hbs_ui::ui_format!(
                lang,
                "Excluded from digest · {}",
                "다이제스트 범위 밖 · {}",
                word(lang, x, |v| match v {
                    DigestExclusion::ExternalCode => lang.label("External code", "외부 코드"),
                    DigestExclusion::SitePackages => "Python site-packages",
                    DigestExclusion::Interpreter => lang.label("Interpreter", "인터프리터"),
                    DigestExclusion::VendorDll => lang.label("Vendor DLL", "벤더 DLL"),
                    DigestExclusion::Equipment => lang.label("Physical device", "실제 장비"),
                })
            ),
            Some(Icon::Warning),
        )
    }));
    if !d.sandbox {
        lines.push((
            hbs_schema::language::StatusWord::NoSandbox
                .label_with(lang.labels())
                .into(),
            Some(Icon::Warning),
        ));
    }
    lines
}

/// How many files of the digest the confirmation lists one by one; the rest are counted.
pub const CONFIRM_FILES_MAX: usize = 8;
/// How many lines the confirmation's text has at most; the rest are counted.
pub const CONFIRM_LINES_MAX: usize = 32;
/// The id field's flex basis and least width in the permit row at the default UI size: field
/// widths, not spacing steps.
const ID_FIELD_BASIS: f32 = 100.;
const ID_FIELD_MIN_WIDTH: f32 = 86.;

#[cfg(test)]
fn report_lines(lang: hbs_ui::UiLanguage, r: &PackReport) -> Vec<String> {
    report_rows(lang, r, None)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}
/// The confirmation's text (FR-UXB-23): what the person approves first and always (the pack and
/// its state, `샌드박스 없음`, the run lines and interpreter, the transports, the license, what
/// the digest leaves out), then the files of the digest, at most [`CONFIRM_FILES_MAX`] of them
/// and at most [`CONFIRM_LINES_MAX`] lines in all. A line left out is counted and is in the
/// manager's detail list, so the dialog's buttons stay in reach of a pack of many files.
fn confirmation_text(
    lang: hbs_ui::UiLanguage,
    r: &PackReport,
    interpreter: Option<&str>,
) -> String {
    let mut first = Vec::new();
    let mut files = Vec::new();
    for (line, _) in report_rows(lang, r, None) {
        if line.starts_with(lang.label("Included in digest · ", "다이제스트 범위 · ")) {
            files.push(line);
        } else {
            first.push(line);
        }
    }
    if let Some(sandbox) = first
        .iter()
        .position(|l| l == hbs_schema::language::StatusWord::NoSandbox.label_with(lang.labels()))
    {
        // `샌드박스 없음` right under the pack's state, where it cannot be scrolled out.
        let line = first.remove(sandbox);
        first.insert(3.min(first.len()), line);
    }
    // How many files changed since it was allowed, before the lines of what is approved now
    // (package UXR-W3O); that it is not known is said too.
    if let Some(line) = conformance::changed_count(lang, r) {
        first.insert(4.min(first.len()), line);
    }
    if let Some(path) = interpreter {
        first.push(hbs_ui::ui_format!(
            lang,
            "Interpreter · {path}",
            "인터프리터 · {path}"
        ));
    }
    let listed = files.len().min(CONFIRM_FILES_MAX);
    let more_files = files.len() - listed;
    first.extend(files.into_iter().take(listed));
    if more_files > 0 {
        let noun = hbs_ui::english_noun(more_files, "file", "files");
        first.push(hbs_ui::ui_format!(
            lang,
            "Included in digest · {more_files} more {noun} (in the detail list)",
            "다이제스트 범위 · 외 {more_files}개 파일(상세 목록에 있음)"
        ));
    }
    if first.len() > CONFIRM_LINES_MAX {
        let more = first.len() - (CONFIRM_LINES_MAX - 1);
        first.truncate(CONFIRM_LINES_MAX - 1);
        let noun = hbs_ui::english_noun(more, "line", "lines");
        first.push(hbs_ui::ui_format!(
            lang,
            "{more} more {noun} (in the detail list)",
            "외 {more}줄(상세 목록에 있음)"
        ));
    }
    first.join("\n")
}
/// The operations of the panel's buttons, in the order of their reasons.
pub(super) const OPERATIONS: [Op; 6] = [
    Op::Inspect,
    Op::Install,
    Op::Enable,
    Op::Disable,
    Op::Develop,
    Op::Test,
];
/// What an operation is asked of: the folder typed in the install dialog, or what the details
/// are about (the pack chosen in the list, or else the folder the dialog inspected).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    Typed,
    Detail,
}
fn operations(lang: hbs_ui::UiLanguage) -> [(Op, &'static str, &'static str); 6] {
    [
        (
            Op::Inspect,
            "pack-inspect",
            lang.label("Inspect folder", "폴더 검사"),
        ),
        (
            Op::Install,
            "pack-install",
            lang.label("Install this version", "이 판 설치"),
        ),
        (Op::Enable, "pack-enable", lang.label("Allow", "허용")),
        (
            Op::Disable,
            "pack-disable",
            lang.label("Revoke permission", "허용 해제"),
        ),
        (
            Op::Develop,
            "pack-develop",
            lang.label("Mark as in development", "개발 중으로 지정"),
        ),
        (
            Op::Test,
            "pack-test",
            lang.label("Conformance test", "적합성 시험"),
        ),
    ]
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackConfirmation {
    serial: u64,
    revision: u64,
    action: PackAction,
    /// The title in English and in Korean: the prompt follows a language change while open.
    pub title: [SharedString; 2],
    /// The details in English and in Korean.
    pub text: [SharedString; 2],
}
impl PackConfirmation {
    pub fn id(&self) -> SharedString {
        format!("hbstudio.pack.{}", self.serial).into()
    }
    /// The title in `lang`.
    pub fn title_in(&self, lang: hbs_ui::UiLanguage) -> &SharedString {
        lang.select(&self.title[0], &self.title[1])
    }
    /// The details in `lang`.
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> &SharedString {
        lang.select(&self.text[0], &self.text[1])
    }
}
impl EventEmitter<PackConfirmation> for PacksPanel {}
impl PacksPanel {
    pub(super) fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.revision = self.revision.wrapping_add(1);
        self.pending_read = None;
        self.confirmation = None;
        self.report = None;
        self.detail.borrow_mut().clone_from(&Arc::from([]));
        self.details.update(cx, |l, cx| l.set_count(0, cx));
        self.flow = None;
        // A conformance test that runs goes on whatever is chosen now, and is still said.
        self.message = self.testing.clone();
        self.refresh_buttons(cx);
        cx.notify();
    }
    /// Each operation's button and, when it is off, its own reason (FR-UXB-23, FR-ALL-21):
    /// before, one line said only the reason of [Inspect folder] or [Allow].
    pub(super) fn refresh_buttons(&mut self, cx: &App) {
        let lang = self.look.read(cx).snapshot().language;
        let actions = operations(lang).map(|(op, _, _)| self.action(op, lang, cx).err());
        self.disabled = actions.each_ref().map(Option::is_some);
        self.reasons = actions.map(|e| {
            e.map(|r| hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})").into())
        });
        self.row_reasons.borrow_mut().clone_from(&self.reasons);
        self.header_reason = self
            .inspect_chosen_action(lang, cx)
            .err()
            .map(|r| hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})").into());
    }
    /// The folder an install of the reported version makes in the user pack place,
    /// `<user pack place>\<id>\<version>`, the one the engine's next step names; `None` when the
    /// assembly gave no user pack place.
    fn user_folder(&self, r: &PackReport) -> Option<String> {
        self.user_packs.as_ref().map(|user| {
            user.join(&r.pin.id)
                .join(&r.pin.version)
                .display()
                .to_string()
        })
    }
    /// The reported pack's folder in the pack place of the project the requests carry
    /// (`<project>\.hbstudio\packs\<id>`), or the place's form when they carry none: the project
    /// the engine's next step names for the same request.
    fn project_folder(&self, r: &PackReport) -> next_step::Project {
        match self.project.as_deref().filter(|p| p.to_str().is_some()) {
            Some(project) => next_step::Project::Folder(
                next_step::PROJECT_PACKS
                    .iter()
                    .fold(project.to_path_buf(), |place, segment| place.join(segment))
                    .join(&r.pin.id)
                    .display()
                    .to_string(),
            ),
            None => next_step::Project::Unknown,
        }
    }
    /// The action of `op`, or why it cannot be asked, in `lang`: of the folder typed in the
    /// install dialog for its own two buttons, of the pack the details are about for every other
    /// ([`Self::action_of`]).
    pub(super) fn action(
        &self,
        op: Op,
        lang: hbs_ui::UiLanguage,
        cx: &App,
    ) -> Result<PackAction, String> {
        let subject = match op {
            Op::Inspect | Op::Install => Subject::Typed,
            _ => Subject::Detail,
        };
        self.action_of(subject, op, lang, cx)
    }
    /// The action of `op` on `subject` from the fields and the last report, or why it cannot be
    /// asked, in `lang`. An allow, a marking as in development and a conformance test of the
    /// chosen pack without an inspection of its folder are that inspection: it comes first
    /// (`ux.md` 2.4). A typed folder is inspected only by the dialog's own button.
    pub(super) fn action_of(
        &self,
        subject: Subject,
        op: Op,
        lang: hbs_ui::UiLanguage,
        cx: &App,
    ) -> Result<PackAction, String> {
        // The wizard's template request that waits for the session is a request in flight too.
        if self.busy || self.pending_template.is_some() {
            return Err(lang
                .label("waiting for request response", "요청 응답 대기 중")
                .into());
        }
        let c = self
            .controls
            .as_ref()
            .ok_or(lang.label("pack manager needs initialization", "팩 관리자 초기화 필요"))?;
        let chosen = self
            .chosen
            .as_deref()
            .filter(|_| subject == Subject::Detail);
        let path = chosen.unwrap_or_else(|| c.folder.read(cx).value());
        if !Path::new(path).is_absolute() {
            return Err(lang
                .label(
                    "absolute pack folder path required",
                    "팩 폴더의 절대 경로 필요",
                )
                .into());
        }
        let interp = c.interpreter.read(cx).value();
        let id = c.id.read(cx).value();
        // A stated digest belongs to the input it was typed for, not to the chosen pack.
        let expected_digest = match chosen {
            Some(_) => None,
            None => stated_digest(lang, c.expected.read(cx).value())?,
        };
        // A zip installs only with the SHA-256 the person states (ADR 0060).
        if zip_path(path) && expected_digest.is_none() && matches!(op, Op::Inspect | Op::Install) {
            return Err(lang
                .label("no expected digest", "기대 다이제스트 없음")
                .into());
        }
        let mut a = PackAction {
            operation: Known::Known(op),
            folder: path.into(),
            project: self
                .project
                .as_deref()
                .and_then(Path::to_str)
                .map(str::to_owned),
            interpreter: (!interp.is_empty()).then(|| interp.to_owned()),
            expected: None,
            confirmation: None,
            revoke: None,
            expected_digest,
        };
        if op == Op::Test && self.run_active {
            return Err(lang
                .label("another run is in progress", "다른 실행이 진행 중임")
                .into());
        }
        if op != Op::Inspect {
            let r = match self.report.as_ref().filter(|r| r.folder == path) {
                Some(r) => r,
                None if chosen.is_some() && matches!(op, Op::Enable | Op::Develop | Op::Test) => {
                    return self.action_of(Subject::Detail, Op::Inspect, lang, cx);
                }
                None => {
                    return Err(lang
                        .label(
                            "inspect the selected folder first",
                            "선택한 폴더의 검사 결과 필요",
                        )
                        .into());
                }
            };
            if matches!(op, Op::Enable | Op::Develop)
                && let Some(reason) = &r.conflict
            {
                return Err(conflict(lang, reason));
            }
            let language = lang.select(Language::English, Language::Korean);
            let pack = hint_pack(r, path);
            if matches!(op, Op::Enable | Op::Disable | Op::Develop)
                && !matches!(
                    r.place,
                    Known::Known(ReportPlace::User | ReportPlace::Project)
                )
            {
                let reason = hbs_schema::human_text!(
                    "user or project pack location required",
                    "사용자 또는 프로젝트 팩 자리 필요"
                );
                // A folder in no place can be installed or copied and then permitted, the next
                // step the engine names for the same refusal. A product pack needs no
                // permission, a disable has nothing to revoke there, and an archive is
                // installed before it is permitted (the engine refuses it with no next step).
                let verb = match op {
                    Op::Enable => Some(Verb::Enable),
                    Op::Develop => Some(Verb::Develop),
                    _ => None,
                };
                let text = match (verb, &pack) {
                    (Some(verb), Some(pack))
                        if r.place == Known::Known(ReportPlace::Input) && !zip_path(path) =>
                    {
                        let user = self.user_folder(r);
                        next_step::outside_places(
                            reason,
                            pack,
                            user.as_deref(),
                            &self.project_folder(r),
                            verb,
                        )
                    }
                    _ => reason,
                };
                return Err(text.text(language).into());
            }
            if op == Op::Install && r.place == Known::Known(ReportPlace::User) {
                return Err(lang
                    .label(
                        "user pack version already installed",
                        "이미 설치된 사용자 팩 판",
                    )
                    .into());
            }
            if op == Op::Develop && r.place != Known::Known(ReportPlace::Project) {
                let reason = hbs_schema::human_text!(
                    "only packs in the current project can be marked as in development",
                    "현재 프로젝트의 팩만 개발 중으로 지정할 수 있음"
                );
                let text = match &pack {
                    Some(pack) => {
                        next_step::development_needs_project(reason, pack, &self.project_folder(r))
                    }
                    None => reason,
                };
                return Err(text.text(language).into());
            }
            if op == Op::Disable {
                a.revoke = Some(r.grant.clone().ok_or(lang.label(
                    "no grant for the selected folder",
                    "선택한 폴더의 허용 기록 없음",
                ))?);
            }
            if op != Op::Disable && r.inspection.is_none() {
                return Err(lang
                    .label("Cannot read pack files", "팩 파일을 읽을 수 없음")
                    .into());
            }
            if op == Op::Test {
                self.testable(r, pack.as_ref(), &a, lang, cx)?;
            }
            if matches!(op, Op::Enable | Op::Develop) {
                if id != r.pin.id {
                    let reason = hbs_schema::human_text!(
                        "enter the displayed pack ID",
                        "표시한 팩 id 입력 필요"
                    );
                    return Err(next_step::confirmation(reason, &r.pin.id)
                        .text(language)
                        .into());
                }
                if r.inspection.as_ref().is_some_and(|i| i.needs_interpreter)
                    != a.interpreter.is_some()
                {
                    let reason = hbs_schema::human_text!(
                        "explicit path must match the declared interpreter",
                        "인터프리터 선언과 명시한 경로가 일치해야 함"
                    );
                    let verb = if op == Op::Develop {
                        Verb::Develop
                    } else {
                        Verb::Enable
                    };
                    let text = match &pack {
                        Some(pack) => next_step::interpreter(reason, pack, verb),
                        None => reason,
                    };
                    return Err(text.text(language).into());
                }
                a.confirmation = Some(id.into());
            }
            a.expected = Some(r.pin.clone());
        }
        Ok(a)
    }
    pub fn answer_prompt(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        let Some(c) = self.confirmation.clone().filter(|c| c.id().as_ref() == id) else {
            return false;
        };
        self.resolve_confirmation(&c, choice == 1, cx);
        true
    }
    pub fn resolve_confirmation(
        &mut self,
        c: &PackConfirmation,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        if self.confirmation.as_ref() != Some(c) {
            return;
        }
        self.confirmation = None;
        if approve
            && self.revision == c.revision
            && let Known::Known(op) = c.action.operation
            && self
                .action(op, self.look.read(cx).snapshot().language, cx)
                .ok()
                .as_ref()
                == Some(&c.action)
        {
            self.dispatch(c.action.clone(), cx);
        }
        cx.notify();
    }
    pub(super) fn request(&mut self, op: Op, cx: &mut Context<Self>) {
        self.request_by(op, |p, lang, cx| p.action(op, lang, cx), cx);
    }
    /// Asks `op` as `make` makes its action.
    pub(super) fn request_by(
        &mut self,
        op: Op,
        make: impl Fn(&Self, hbs_ui::UiLanguage, &App) -> Result<PackAction, String>,
        cx: &mut Context<Self>,
    ) {
        // The refusal in both languages (review I9): the same fields and report give it in each.
        let both = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];
        let action = match both.map(|lang| make(self, lang, cx)) {
            [Ok(a), _] | [_, Ok(a)] => a,
            [Err(english), Err(korean)] => {
                self.message = Some(LocalizedText { english, korean });
                cx.notify();
                return;
            }
        };
        if action.operation == Known::Known(Op::Inspect) {
            // The operation asked goes on from the inspection's answer (`PacksPanel::go_on`).
            self.flow = (op != Op::Inspect).then_some(op);
            self.dispatch(action, cx);
            return;
        }
        // A conformance test allows nothing and changes no pack: it asks no confirmation.
        if op == Op::Test {
            self.dispatch(action, cx);
            return;
        }
        let [Some(english), Some(korean)] = both.map(|lang| {
            operations(lang)
                .into_iter()
                .find(|(candidate, _, _)| *candidate == op)
                .map(|(_, _, title)| SharedString::new_static(title))
        }) else {
            return;
        };
        let title = [english, korean];
        let Some(report) = &self.report else {
            return;
        };
        let details = both.map(|lang| {
            SharedString::from(confirmation_text(
                lang,
                report,
                action.interpreter.as_deref(),
            ))
        });
        let Some(next) = self.next_prompt.checked_add(1) else {
            self.message = Some(said(|lang| {
                lang.label(
                    "Pack confirmation IDs exhausted",
                    "팩 확인 번호를 모두 사용함",
                )
                .into()
            }));
            cx.notify();
            return;
        };
        self.next_prompt = next;
        let prompt = PackConfirmation {
            serial: self.next_prompt,
            revision: self.revision,
            title,
            text: details,
            action,
        };
        self.confirmation = Some(prompt.clone());
        cx.emit(prompt);
    }
    pub(super) fn station_event(&mut self, e: &StationEvent, cx: &mut Context<Self>) {
        match e {
            StationEvent::SessionReady { .. } => {
                if let Some((stamp, a)) = self.pending_read.take()
                    && stamp == self.revision
                {
                    self.dispatch(a, cx);
                }
                // The wizard's template request that waited for the session (package UXR-W3H).
                if let Some((folder, action)) = self.pending_template.take() {
                    self.send_template(folder, action, cx);
                }
            }
            StationEvent::Changed(s)
                if matches!(
                    s.session,
                    SessionState::Ending | SessionState::Ended(_) | SessionState::ControlEnded(_)
                ) =>
            {
                self.invalidate(cx);
                self.message = Some(said(|lang| {
                    lang.label(
                        "No engine connection to handle this pack request",
                        "팩 요청을 처리할 엔진 연결 없음",
                    )
                    .into()
                }));
                // A template request that waited for the session gets the same answer.
                if let Some((folder, _)) = self.pending_template.take() {
                    cx.emit(crate::TemplateAnswer {
                        folder,
                        answer: Err(said(|lang| {
                            lang.label(
                                "No engine connection to handle this pack request",
                                "팩 요청을 처리할 엔진 연결 없음",
                            )
                            .into()
                        })),
                    });
                }
                cx.notify();
            }
            _ => {}
        }
    }
    fn dispatch(&mut self, a: PackAction, cx: &mut Context<Self>) {
        // The details turn to the inspected folder: the pack chosen in the list is not it.
        if a.operation == Known::Known(Op::Inspect)
            && self
                .chosen
                .as_deref()
                .is_some_and(|chosen| Path::new(chosen) != Path::new(&a.folder))
        {
            self.chosen = None;
            self.list.update(cx, |list, cx| list.clear_selection(cx));
        }
        let Some(s) = self.station.clone() else {
            return;
        };
        let Some((generation, control)) = s.read(cx).ready_control() else {
            if a.operation == Known::Known(Op::Inspect)
                && matches!(
                    s.read(cx).snapshot().session,
                    SessionState::Idle | SessionState::Starting | SessionState::Ended(_)
                )
            {
                self.pending_read = Some((self.revision, a));
                self.message = Some(said(|lang| {
                    hbs_schema::language::StatusWord::OpeningSession
                        .label_with(lang.labels())
                        .into()
                }));
                if s.read(cx).snapshot().session != SessionState::Starting
                    && let Err(e) = s.update(cx, |s, cx| s.start_session(cx))
                {
                    self.pending_read = None;
                    self.flow = None;
                    self.message = Some(said(|lang| e.message_in(model_language(lang))));
                }
            } else {
                self.message = Some(said(|lang| {
                    lang.label(
                        "Unavailable (no engine session connection)",
                        "쓸 수 없음(엔진 세션 연결 없음)",
                    )
                    .into()
                }));
            }
            cx.notify();
            return;
        };
        if a.operation == Known::Known(Op::Inspect) {
            let flow = self.flow.take();
            self.invalidate(cx);
            self.flow = flow;
        }
        self.busy = true;
        self.refresh_buttons(cx);
        let revision = self.revision;
        let test = (a.operation == Known::Known(Op::Test)).then(|| a.expected.clone());
        self.testing = test.as_ref().map(|pin| conformance::running(pin.as_ref()));
        self.message = Some(self.testing.clone().unwrap_or_else(|| {
            said(|lang| lang.label("Waiting for response", "응답 대기 중").into())
        }));
        cx.notify();
        let reply = control.borrow().manage_pack(&a);
        let changed = a.operation != Known::Known(Op::Inspect) && test.is_none();
        cx.spawn(async move |panel, cx| {
            let result = reply.await;
            let _ = panel.update(cx, |v, cx| {
                v.busy = false;
                v.testing = None;
                v.refresh_buttons(cx);
                let current = revision == v.revision
                    && v.station
                        .as_ref()
                        .is_some_and(|s| s.read(cx).snapshot().generation == generation);
                // A conformance test's end is said whatever is chosen now; its result is shown
                // while its pack is.
                if let Some(pin) = test {
                    v.message = Some(conformance::ended(pin.as_ref(), &result));
                    if current && let Ok(r) = result {
                        v.show_report(r, cx);
                    }
                    cx.notify();
                    return;
                }
                if let Ok(r) = &result
                    && changed
                {
                    if current {
                        v.after_reload = Some((v.project.clone(), r.folder.clone()));
                    }
                    if let Some(reg) = &v.registries {
                        reg.update(cx, |r, cx| r.reload(cx));
                    }
                    v.message = Some(said(|lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Pack state · {} {} · {}",
                            "팩 상태 · {} {} · {}",
                            r.pin.id,
                            r.pin.version,
                            reported_state(lang, &r.state)
                        )
                    }));
                }
                if current {
                    match result {
                        Err(e) => {
                            v.invalidate(cx);
                            v.message = Some(said(|lang| {
                                hbs_ui::ui_format!(
                                    lang,
                                    "Pack operation failed · {}",
                                    "팩 작업 실패 · {}",
                                    e.detail_in(model_language(lang))
                                )
                            }));
                        }
                        Ok(r) => {
                            if !changed {
                                v.message = None;
                            }
                            v.show_report(r, cx);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn show_report(&mut self, r: PackReport, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let report = Arc::new(r);
        self.report = Some(report.clone());
        self.refresh_buttons(cx);
        self.allow_inspected(cx);
        self.go_on(cx);
        let data = report.clone();
        let work = cx.background_spawn(async move {
            let mut layout = Layout::default();
            report_rows(lang, &data, Some(&mut layout))
                .into_iter()
                .enumerate()
                .map(|(i, (text, icon))| DetailLine {
                    field: None,
                    text: text.into(),
                    icon,
                    heading: layout.headings.contains(&i),
                    button: if layout.test == Some(i) {
                        Some(RowButton::Test)
                    } else if layout.allow_again == Some(i) {
                        Some(RowButton::AllowAgain)
                    } else {
                        None
                    },
                })
                .collect::<Arc<[_]>>()
        });
        cx.spawn(async move |v, cx| {
            let lines = work.await;
            let _ = v.update(cx, |v, cx| {
                if v.report.as_ref().is_some_and(|r| Arc::ptr_eq(r, &report)) {
                    let n = lines.len();
                    *v.detail.borrow_mut() = lines;
                    v.details.update(cx, |l, cx| l.set_count(n, cx));
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub fn open_install(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(c) = &self.controls {
            self.install_open = true;
            c.folder.focus_handle(cx).focus(window, cx);
            cx.notify();
        }
    }
    fn close_install(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.install_open = false;
        // What was typed there cleared the chosen pack's detail: it is shown again.
        let row = self
            .list
            .read(cx)
            .selected()
            .and_then(|i| self.rows.borrow().get(i)?.pack);
        if self.chosen.is_some()
            && let Some((index, place)) = row
        {
            self.show_entry(self.registry.clone(), index, place, cx);
        }
        if let Some(c) = &self.controls {
            c.focus[5].focus(window, cx);
        }
        cx.notify();
    }
    pub(super) fn controls_view(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.controls.as_ref()?;
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let view = cx.weak_entity();
        // The mock's toolbar (`padding: 0 8px 0 12px`): the plain title 12 DIP in, the
        // button 8 DIP from the end (package FU3-UI, owner check 3).
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pl(style.metrics.start_line())
                .pr(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                .child(hbs_ui::painted_text(lang.label("Packs", "팩")))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(
                            Button::new(
                                "pack-folder-dialog",
                                lang.label("Install pack…", "팩 설치…"),
                                &c.focus[5],
                                self.look.clone(),
                            )
                            .on_activate(move |window, cx| {
                                let _ = view.update(cx, |panel, cx| panel.open_install(window, cx));
                            }),
                        )
                        .child(c.more.clone()),
                )
                .into_any_element(),
        )
    }

    fn op_control(&self, i: usize, c: &Controls, cx: &Context<Self>) -> AnyElement {
        let style = self.look.read(cx).snapshot();
        let (op, key, title) = operations(style.language)[i];
        let view = cx.weak_entity();
        let button = Button::new(key, title, &c.focus[i], self.look.clone())
            .disabled_reason(self.reasons[i].clone())
            .disabled(self.disabled[i])
            .on_activate(move |_, cx| {
                let _ = view.update(cx, |p, cx| p.request(op, cx));
            });
        if i >= 2 {
            return button.into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(button)
            .children(
                self.reasons[i]
                    .as_ref()
                    .filter(|_| self.disabled[i])
                    .map(|r| {
                        div()
                            .text_size(gpui::px(style.metrics.secondary_size()))
                            .child(r.clone())
                    }),
            )
            .into_any_element()
    }
    pub(super) fn permissions(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.controls.as_ref()?;
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let key = lang.label("Pack ID to permit", "허용할 팩 id");
        Some(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .px(style.metrics.start_line())
                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                        .flex_wrap()
                        .child(hbs_ui::painted_text(key))
                        .child(
                            div()
                                .flex_grow(1.)
                                .flex_basis(style.metrics.scaled_px(ID_FIELD_BASIS))
                                .min_w(style.metrics.scaled_px(ID_FIELD_MIN_WIDTH))
                                .child(c.id.clone()),
                        )
                        .child(self.op_control(2, c, cx))
                        .child(self.op_control(3, c, cx)),
                )
                .children(
                    (2..4)
                        .filter_map(|i| {
                            self.reasons[i].as_ref().filter(|reason| {
                                self.disabled[i]
                                    && (i == 2 || self.reasons[i - 1].as_ref() != Some(*reason))
                            })
                        })
                        .enumerate()
                        .map(|(n, r)| {
                            div()
                                .debug_selector(move || format!("pack-permission-reason-{n}"))
                                .text_size(gpui::px(style.metrics.secondary_size()))
                                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                                .child(hbs_ui::painted_text(r.clone()))
                        }),
                )
                .into_any_element(),
        )
    }
    /// [Browse…]: the system path window the folder opening uses (`prompt_for_paths`), a folder
    /// for the pack, a file for a zip or the interpreter. The choice goes into its field as if
    /// typed; a closed window changes nothing.
    pub(super) fn browse(&mut self, what: Browse, window: &mut Window, cx: &mut Context<Self>) {
        let choice = if what == Browse::Folder {
            hbs_ui::path_window::PathChoice::Folder
        } else {
            hbs_ui::path_window::PathChoice::File
        };
        let lang = self.look.read(cx).snapshot().language;
        let answer = cx.prompt_for_paths(hbs_ui::path_window::open_one(lang, choice));
        cx.spawn_in(window, async move |panel, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next().map(Ok),
                Ok(Ok(None)) => None,
                Ok(Err(error)) => Some(Err(error.to_string())),
                Err(canceled) => Some(Err(canceled.to_string())),
            };
            // `Err` only when the panel is gone: nothing is left to fill.
            let _ = panel.update_in(cx, |p, w, cx| p.chosen(what, chosen, w, cx));
        })
        .detach();
    }
    fn chosen(
        &mut self,
        what: Browse,
        chosen: Option<Result<PathBuf, String>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(c) = &self.controls else {
            return;
        };
        let path = match chosen {
            None => return,
            Some(Err(error)) => {
                self.message = Some(said(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "System path dialog · {error}",
                        "시스템 경로 창 · {error}"
                    )
                }));
                cx.notify();
                return;
            }
            Some(Ok(path)) => path,
        };
        let Some(text) = path.to_str() else {
            self.message = Some(said(|lang| {
                lang.label("UTF-8 path required", "UTF-8 경로 필요").into()
            }));
            cx.notify();
            return;
        };
        if what == Browse::Archive && !zip_path(text) {
            self.message = Some(said(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Not a .zip file · {text}",
                    ".zip 파일이 아님 · {text}"
                )
            }));
            cx.notify();
            return;
        }
        let field = match what {
            Browse::Folder | Browse::Archive => c.folder.clone(),
            Browse::Interpreter => c.interpreter.clone(),
        };
        if let Err(e) = field.update(cx, |f, cx| f.set_value(text, w, cx)) {
            self.message = Some(said(|lang| e.message_in(lang)));
        }
        cx.notify();
    }
    /// A field and its [Browse…] buttons on one line.
    fn browsed(
        &self,
        field: &Entity<TextInput>,
        buttons: &[(Browse, usize, &'static str, &'static str)],
        c: &Controls,
        cx: &Context<Self>,
    ) -> AnyElement {
        let style = self.look.read(cx).snapshot();
        let view = cx.weak_entity();
        div()
            .flex()
            .items_center()
            .min_w_0()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .child(div().flex_1().min_w_0().child(field.clone()))
            .children(buttons.iter().map(|(what, i, key, title)| {
                let (what, view) = (*what, view.clone());
                Button::new(*key, *title, &c.browse[*i], self.look.clone())
                    .on_activate(move |window, cx| {
                        let _ = view.update(cx, |p, cx| p.browse(what, window, cx));
                    })
                    .into_any_element()
            }))
            .into_any_element()
    }
    pub(super) fn install_dialog(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.controls.as_ref().filter(|_| self.install_open)?;
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let body = div()
            .flex()
            .flex_col()
            .gap(gpui::px(style.metrics.padding()))
            .child(style.section_row(
                lang.label(
                    "Absolute path of a pack folder or zip",
                    "팩 폴더 또는 zip의 절대 경로",
                ),
                self.browsed(
                    &c.folder,
                    &[
                        (
                            Browse::Folder,
                            0,
                            "pack-browse-folder",
                            lang.label("Browse…", "찾아보기…"),
                        ),
                        (
                            Browse::Archive,
                            1,
                            "pack-browse-zip",
                            lang.label("Browse zip…", "zip 찾아보기…"),
                        ),
                    ],
                    c,
                    cx,
                ),
            ))
            .child(style.section_row(
                lang.label("Absolute interpreter path", "인터프리터 절대 경로"),
                self.browsed(
                    &c.interpreter,
                    &[(
                        Browse::Interpreter,
                        2,
                        "pack-browse-interpreter",
                        lang.label("Browse…", "찾아보기…"),
                    )],
                    c,
                    cx,
                ),
            ))
            .child(style.section_row(
                lang.label(
                    "Expected digest (a zip needs it)",
                    "기대 다이제스트(zip은 필수)",
                ),
                c.expected.clone(),
            ))
            .child(
                div()
                    .debug_selector(|| "pack-digest-note".into())
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(lang.label(
                        "The sender gives it with hbs pack digest. A match means the bytes are the bytes of that value; it is not a signature",
                        "보내는 쪽이 hbs pack digest로 준다. 일치는 바이트가 그 값의 바이트라는 뜻이고 서명이 아니다",
                    ))),
            )
            .children(
                self.message_in(lang)
                    .map(|text| hbs_ui::painted_text(SharedString::from(text.to_owned()))),
            )
            .when(self.report.is_some(), |d| {
                d.child(
                    div()
                        .h(gpui::px(style.metrics.row_height() * 5.))
                        .child(self.details.clone()),
                )
            });
        let view = cx.weak_entity();
        let dialog = hbs_ui::modal::DialogFrame::new(
            style,
            lang.label("Install pack…", "팩 설치…"),
            body,
            move |window, cx| {
                let _ = view.update(cx, |p, cx| p.close_install(window, cx));
            },
        )
        .right(self.op_control(0, c, cx))
        .right(self.op_control(1, c, cx));
        Some(
            c.region
                .element("pack-install-form", style, dialog)
                .w_full()
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests;

/// The items of a pack row's context menu after its operations of the detail column (package
/// UXR-TEST, `ux.md` 2.1.3 [출발점]): [허용], [허용 해제], then the More menu's three (the
/// conformance test is package UXR-W3O's).
const ROW_MENU_OPS: [usize; 4] = [2, 3, 4, 5];

impl PacksPanel {
    /// The labels of the selected pack row's context menu in the window's language, with the
    /// reason of each item that is off: the detail's [허용] and [허용 해제], the More menu's
    /// `개발 중으로 지정` and `적합성 시험` (their buttons' reasons) and `새로 고침`.
    pub fn row_menu_labels(&self, cx: &App) -> Vec<(SharedString, Option<SharedString>)> {
        let lang = self.look.read(cx).snapshot().language;
        let ops = operations(lang);
        let mut labels: Vec<(SharedString, Option<SharedString>)> = ROW_MENU_OPS
            .iter()
            .map(|&i| {
                let reason = self.disabled[i].then(|| self.reasons[i].clone()).flatten();
                (SharedString::from(ops[i].2), reason)
            })
            .collect();
        labels.push((lang.label("Refresh", "새로 고침").into(), None));
        labels
    }

    pub(super) fn row_menu(&self, cx: &App) -> Vec<hbs_ui::menu::MenuEntry> {
        self.row_menu_labels(cx)
            .into_iter()
            .map(|(label, off)| {
                let entry = hbs_ui::menu::MenuEntry::new(label);
                match off {
                    Some(reason) => entry.clone().disabled(reason).unwrap_or(entry),
                    None => entry,
                }
            })
            .collect()
    }

    /// The item `entry` of a pack row's menu: what its button does, through the same request
    /// and confirmation; an item that is off does nothing.
    pub fn row_menu_chosen(&mut self, entry: usize, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        match ROW_MENU_OPS.get(entry) {
            Some(&i) => {
                if !self.disabled[i] {
                    let op = operations(lang)[i].0;
                    self.request(op, cx);
                }
            }
            None if entry == ROW_MENU_OPS.len() => {
                if let Some(reg) = &self.registries {
                    reg.update(cx, |r, cx| r.reload(cx));
                }
            }
            None => {}
        }
    }
}

//! The AI operation cards of the conversation (contract 59, `hbs_view_conversation.md`
//! 「AI 조작 카드」): the lines of a card, the words of its state and approval (`ux.md` 3, the
//! "AI 조작" and "AI 조작 승인" axes) with their icons, and the lines under the panel's head (the
//! channel, setting 11, the operations allowed in the conversation). Everything here is built
//! from the model's snapshot when it changes, never while drawing.

use gpui::SharedString;
use hbs_assist::operate::{
    Approval, CardState, ChannelState, Grade, OPERATIONS, OperateSnapshot, Operation,
    OperationCard, Outcome, Refusal, SettingInput, Words,
};
use hbs_assist::{Caption, StatusWord};
use hbs_assist::{ClosedCard, ClosedCardState};
use hbs_ui::{UiLanguage, icons::Icon};

fn word(language: UiLanguage, word: StatusWord) -> &'static str {
    let phrase = word.phrase();
    language.label(phrase.english, phrase.korean)
}

/// `word` with `reason` in place of its `(이유)` / `(reason)`, as `쓸 수 없음(이유)` takes its
/// reason (`hbs_schema::language::unavailable`).
fn with_reason(language: UiLanguage, word: StatusWord, reason: &str) -> String {
    let pattern = self::word(language, word);
    let head = pattern.split_once('(').map_or(pattern, |(head, _)| head);
    format!("{head}({reason})")
}

fn words_in(language: UiLanguage, words: &Words) -> &str {
    match language {
        UiLanguage::English => &words.en,
        UiLanguage::Korean => &words.ko,
    }
}

/// The word of a card's state (`hbs_assist.md` 「상태의 낱말」) and the reason it carries: one
/// word of the "AI 조작" axis per state, the availability axis's `쓸 수 없음(이유)` for an
/// operation that could not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CardWord<'a> {
    Checking,
    AwaitingApproval,
    Performing,
    AwaitingArming,
    AwaitingBenchRun,
    AwaitingPreRun,
    AwaitingWizard,
    Performed,
    CouldNotPerform(&'a Words),
    Unavailable(&'a Words),
    Refused(Refusal),
    Withdrawn,
}

/// The word of `state` and the approval the card carries in it (`Approval::None` where the
/// state has none: checking, waiting for approval, unavailable, refused, withdrawn).
pub(crate) fn card_word(state: &CardState) -> (CardWord<'_>, Approval) {
    match state {
        CardState::Checking => (CardWord::Checking, Approval::None),
        CardState::AwaitingApproval => (CardWord::AwaitingApproval, Approval::None),
        CardState::Performing(approval) => (CardWord::Performing, *approval),
        CardState::AwaitingArming(approval) => (CardWord::AwaitingArming, *approval),
        CardState::AwaitingBenchRun(approval) => (CardWord::AwaitingBenchRun, *approval),
        CardState::AwaitingPreRun(approval) => (CardWord::AwaitingPreRun, *approval),
        CardState::AwaitingWizard(approval) => (CardWord::AwaitingWizard, *approval),
        CardState::Ended(outcome) => match outcome.as_ref() {
            Outcome::Performed { approval, .. } => (CardWord::Performed, *approval),
            Outcome::CouldNotPerform {
                approval, reason, ..
            } => (CardWord::CouldNotPerform(reason), *approval),
            Outcome::Unavailable { reason, .. } => (CardWord::Unavailable(reason), Approval::None),
            Outcome::Refused { by, .. } => (CardWord::Refused(*by), Approval::None),
            Outcome::Withdrawn { .. } => (CardWord::Withdrawn, Approval::None),
        },
    }
}

/// The reason of `거부됨(이유)` (`ux.md` 3, the "AI 조작" axis).
fn refusal_text(language: UiLanguage, by: Refusal) -> &'static str {
    match by {
        Refusal::Person => language.label("Person", "사람"),
        Refusal::TurnCancelled => language.label("Turn cancelled", "턴 취소"),
        Refusal::NoTurn => language.label("No turn in progress", "진행 중인 턴 없음"),
        Refusal::Busy => language.label(
            "An earlier operation has not ended",
            "앞 조작이 끝나지 않음",
        ),
        Refusal::ConversationClosed => language.label("Conversation closed", "대화 닫힘"),
    }
}

/// The word of the "AI 조작 승인" axis, none for an operation that asks for no approval.
fn approval_word(approval: Approval) -> Option<StatusWord> {
    match approval {
        Approval::None => None,
        Approval::Asked => Some(StatusWord::Allowed),
        Approval::KindAllowed => Some(StatusWord::AlwaysAllowedInThisConversation),
        Approval::WithoutApproval => Some(StatusWord::ProceededWithoutApproval),
    }
}

/// A card's state line: `<state>` and, for an approval, ` · <approval>` (`수행 중 · 허용됨`).
pub(crate) fn state_text(language: UiLanguage, state: CardWord<'_>, approval: Approval) -> String {
    let state = match state {
        CardWord::Checking => word(language, StatusWord::CheckingAvailability).to_owned(),
        CardWord::AwaitingApproval => word(language, StatusWord::AwaitingApproval).to_owned(),
        CardWord::Performing => word(language, StatusWord::Performing).to_owned(),
        CardWord::AwaitingArming => {
            word(language, StatusWord::AwaitingArmingConfirmation).to_owned()
        }
        CardWord::AwaitingBenchRun => {
            word(language, StatusWord::AwaitingBenchRunConfirmation).to_owned()
        }
        CardWord::AwaitingPreRun => {
            word(language, StatusWord::AwaitingPreRunConfirmation).to_owned()
        }
        CardWord::AwaitingWizard => word(language, StatusWord::AwaitingTheWizard).to_owned(),
        CardWord::Performed => word(language, StatusWord::Performed).to_owned(),
        CardWord::CouldNotPerform(reason) => with_reason(
            language,
            StatusWord::CouldNotPerform,
            words_in(language, reason),
        ),
        CardWord::Unavailable(reason) => with_reason(
            language,
            StatusWord::Unavailable,
            words_in(language, reason),
        ),
        CardWord::Refused(by) => {
            with_reason(language, StatusWord::Refused, refusal_text(language, by))
        }
        CardWord::Withdrawn => word(language, StatusWord::Withdrawn).to_owned(),
    };
    match approval_word(approval) {
        Some(approval) => format!("{state} · {}", word(language, approval)),
        None => state,
    }
}

/// The icon of a card's state line (`ux.md` 3 「라벨의 아이콘」, the conversation panel's
/// operation cards): what is going on `Refresh`, what waits for the person or did not happen
/// `Warning`, what ended as asked or by a refusal `Info`; a card that proceeded without approval
/// is `Warning` whatever its state.
pub(crate) fn state_icon(state: CardWord<'_>, approval: Approval) -> Icon {
    if approval == Approval::WithoutApproval {
        return Icon::Warning;
    }
    match state {
        CardWord::Checking | CardWord::Performing => Icon::Refresh,
        CardWord::AwaitingApproval
        | CardWord::AwaitingArming
        | CardWord::AwaitingBenchRun
        | CardWord::AwaitingPreRun
        | CardWord::AwaitingWizard
        | CardWord::CouldNotPerform(_)
        | CardWord::Unavailable(_) => Icon::Warning,
        CardWord::Performed | CardWord::Refused(_) | CardWord::Withdrawn => Icon::Info,
    }
}

/// The titles of the operations in both languages (`hbs_assist.md` 「카드의 글」), in the order
/// of the operation table (`OPERATIONS`): one title for each row.
const TITLES: [Caption; OPERATIONS.len()] = [
    Caption::new("Look at the state", "상태 보기"),
    Caption::new("List tests", "테스트 목록"),
    Caption::new("Look at diagnostics", "진단 보기"),
    Caption::new("Look at the plan", "계획 보기"),
    Caption::new("Look at the run", "실행 보기"),
    Caption::new("List run records", "실행 기록 목록"),
    Caption::new("Look at a run record", "실행 기록 보기"),
    Caption::new("List packs", "팩 목록"),
    Caption::new("List DUT profiles", "DUT 프로필 목록"),
    Caption::new("List bench files", "벤치 파일 목록"),
    Caption::new("Project: Open folder", "프로젝트: 폴더 열기"),
    Caption::new("Project: New project", "프로젝트: 새 프로젝트"),
    Caption::new(
        "Open the example on the simulation bench",
        "시뮬레이션 벤치에서 예제 열기",
    ),
    Caption::new("File: Open file", "파일: 파일 열기"),
    Caption::new("File: New test", "파일: 새 테스트"),
    Caption::new("Tab: Save", "탭: 저장"),
    Caption::new("Import test file", "테스트 파일 가져오기"),
    Caption::new("Export test file", "테스트 파일 내보내기"),
    Caption::new("Results: Export record", "결과: 기록 내보내기"),
    Caption::new("Settings: Set", "설정: 바꾸기"),
    Caption::new(
        "Workspace: Choose DUT profile",
        "작업공간: DUT 프로필 고르기",
    ),
    Caption::new("Workspace: Choose bench file", "작업공간: 벤치 파일 고르기"),
    Caption::new("Workspace: Choose target", "작업공간: 대상 고르기"),
    Caption::new("Run: Start simulation run", "실행: 시뮬레이션 실행 시작"),
    Caption::new("Debug: Continue or step", "디버그: 계속 또는 step"),
    Caption::new("Debug: Breakpoint", "디버그: 중단점"),
    Caption::new("Debug: Plan replay", "디버그: 계획 재생"),
    Caption::new("Bench: Discover", "벤치: 탐색"),
    Caption::new("Bench: Connect", "벤치: 연결"),
    Caption::new("Bench: Run preflight", "벤치: 사전 점검 시작"),
    Caption::new("Run: Start bench run", "실행: 벤치 실행 시작"),
    Caption::new("Bench: Close connection", "벤치: 연결 닫기"),
    Caption::new("Run: Stop", "실행: 정지"),
    Caption::new("Debug: Pause", "디버그: 일시 정지"),
    Caption::new("Bench: Make safe", "벤치: 안전 상태로"),
];

/// The title of the operation named `name` in the operation table; `None` for a name the table
/// does not hold.
pub(crate) fn title_named(name: &str) -> Option<Caption> {
    OPERATIONS
        .iter()
        .zip(TITLES)
        .find(|(spec, _)| spec.name == name)
        .map(|(_, title)| title)
}

/// The title of the operation named `name` in `language`; a name the table does not hold is
/// shown as it is.
fn title_text(language: UiLanguage, name: &'static str) -> &'static str {
    title_named(name).map_or(name, |title| language.label(title.english, title.korean))
}

/// The words of an operation's grade on its card (`hbs_view_conversation.md`).
fn grade_text(language: UiLanguage, grade: Grade) -> &'static str {
    match grade {
        Grade::Look => language.label("Look", "조회"),
        Grade::Change => language.label("Change", "바꿈"),
        Grade::Run => language.label("Run", "실행"),
        Grade::Bench => language.label("Bench", "벤치"),
        Grade::SafeSide => language.label("Safe side", "안전 쪽"),
    }
}

/// The arguments of an operation as its card names them (`hbs_assist.md` 「카드의 글」): the
/// table's name of each argument the operation holds, in the table's order, and its value as
/// given. An optional argument the agent left out is not there; a flag is `true` or `false`.
/// A value of a closed set (`format`, `key`, `target`, `action`) is the table's spelling of it;
/// a setting's `value` is the text or the integer given.
fn arguments(operation: &Operation) -> Vec<(&'static str, String)> {
    let mut named = Vec::new();
    let mut put = |name: &'static str, value: Option<String>| {
        if let Some(value) = value {
            named.push((name, value));
        }
    };
    match operation {
        Operation::GetState
        | Operation::GetRun
        | Operation::ListPacks
        | Operation::ListProfiles
        | Operation::ListBenches
        | Operation::BenchConnect
        | Operation::BenchPreflight
        | Operation::BenchClose
        | Operation::StopRun
        | Operation::PauseRun
        | Operation::MakeSafe => {}
        Operation::ListTests { file } | Operation::GetDiagnostics { file } => {
            put("file", file.clone())
        }
        Operation::GetPlan { file, profile } | Operation::ReplayPlan { file, profile } => {
            put("file", Some(file.clone()));
            put("profile", profile.clone());
        }
        Operation::ListRecords { offset } => put("offset", offset.map(|o| o.to_string())),
        Operation::GetRecord { id, offset } => {
            put("id", Some(id.clone()));
            put("offset", offset.map(|o| o.to_string()));
        }
        Operation::OpenFolder { path }
        | Operation::OpenDocument { path }
        | Operation::NewTest { path }
        | Operation::SaveDocument { path } => put("path", Some(path.clone())),
        Operation::NewProject {
            folder,
            project,
            profile,
        } => {
            put("folder", Some(folder.clone()));
            put("project", Some(project.clone()));
            put("profile", Some(profile.clone()));
        }
        Operation::OpenExample { folder } => put("folder", Some(folder.clone())),
        Operation::ImportTest { source, target } | Operation::ExportTest { source, target } => {
            put("source", Some(source.clone()));
            put("target", Some(target.clone()));
        }
        Operation::ExportRecord { id, format, path } => {
            put("id", Some(id.clone()));
            put("format", Some(format.as_str().to_owned()));
            put("path", Some(path.clone()));
        }
        Operation::SetSetting { key, value } => {
            put("key", Some(key.as_str().to_owned()));
            put(
                "value",
                Some(match value {
                    SettingInput::Text(text) => text.clone(),
                    SettingInput::Integer(number) => number.to_string(),
                }),
            );
        }
        Operation::ChooseDut { profile } => put("profile", Some(profile.clone())),
        Operation::ChooseBench { bench } => put("bench", Some(bench.clone())),
        Operation::ChooseTarget { target } => put("target", Some(target.as_str().to_owned())),
        Operation::StartSimulation(start) => {
            put("file", Some(start.file.clone()));
            put("test", start.test.clone());
            put("tag", start.tag.clone());
            put("profile", start.profile.clone());
            put("debug", Some(start.debug.to_string()));
        }
        Operation::DebugControl { action } => put("action", Some(action.as_str().to_owned())),
        Operation::SetBreakpoint { file, line, on } => {
            put("file", Some(file.clone()));
            put("line", Some(line.to_string()));
            put("on", Some(on.to_string()));
        }
        Operation::BenchDiscover { driver, transport } => {
            put("driver", Some(driver.clone()));
            put("transport", Some(transport.clone()));
        }
        Operation::StartBenchRun(start) => {
            put("file", Some(start.file.clone()));
            put("test", start.test.clone());
            put("tag", start.tag.clone());
            put("debug", Some(start.debug.to_string()));
        }
    }
    named
}

/// The line of an operation's arguments: `<name> <value>` joined with ` · `
/// (`file welcome.hbt · test Power on`); none for an operation without arguments.
pub(crate) fn arguments_line(operation: &Operation) -> Option<String> {
    let named = arguments(operation);
    (!named.is_empty()).then(|| {
        named
            .iter()
            .map(|(name, value)| format!("{name} {value}"))
            .collect::<Vec<_>>()
            .join(" · ")
    })
}

/// The lines of a card, each with the icon it is drawn with: its head
/// (`조작 <번호> · <제목>`), its grade, its arguments when it has some, and its state with the
/// state's icon (an ended card's state is its outcome: `수행하지 못함(이유) · 허용됨`).
pub(crate) fn card_lines(
    language: UiLanguage,
    card: &OperationCard,
) -> Vec<(String, Option<Icon>)> {
    let (state, approval) = card_word(&card.state);
    lines_of(
        language,
        card.number,
        &card.operation,
        (state, approval),
        card.unavailable_clause.as_ref(),
    )
}

/// The lines of a card of a closed conversation (ADR 0072): the lines its card drew, from what
/// the closed copy keeps (a performed card keeps its approval, not its facts).
pub(crate) fn closed_card_lines(
    language: UiLanguage,
    card: &ClosedCard,
) -> Vec<(String, Option<Icon>)> {
    let word = match &card.state {
        ClosedCardState::Performed(approval) => (CardWord::Performed, *approval),
        ClosedCardState::Other(state) => card_word(state),
    };
    lines_of(
        language,
        card.number,
        &card.operation,
        word,
        card.unavailable_clause.as_ref(),
    )
}

/// The lines of the card `number` of `operation` in the state `word`.
fn lines_of(
    language: UiLanguage,
    number: u64,
    operation: &Operation,
    (state, approval): (CardWord<'_>, Approval),
    clause: Option<&Words>,
) -> Vec<(String, Option<Icon>)> {
    let mut lines = vec![
        (
            hbs_ui::ui_format!(
                language,
                "Operation {} · {}",
                "조작 {} · {}",
                number,
                title_text(language, operation.name())
            ),
            None,
        ),
        (
            hbs_ui::ui_format!(
                language,
                "Grade · {}",
                "등급 · {}",
                grade_text(language, operation.grade())
            ),
            None,
        ),
    ];
    if let Some(arguments) = arguments_line(operation) {
        lines.push((arguments, None));
    }
    let state = match (state, clause) {
        (CardWord::Unavailable(_), Some(clause)) => CardWord::Unavailable(clause),
        _ => state,
    };
    lines.push((
        state_text(language, state, approval),
        Some(state_icon(state, approval)),
    ));
    lines
}

/// The line above the first card when the card bound dropped cards, as the history says of the
/// rows it dropped.
pub(crate) fn dropped_text(language: UiLanguage, dropped: u64) -> String {
    hbs_ui::ui_format!(
        language,
        "Omitted operation cards · {}",
        "생략된 조작 카드 · {}",
        dropped
    )
}

/// One line under the panel's head: its words, its icon, and the operation its [거두기] takes
/// off the conversation's allowed list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeadLine {
    pub text: SharedString,
    pub icon: Icon,
    pub revoke: Option<&'static str>,
    /// The line has [설정 열기]: the line of setting 11 (package UXR-FLOW).
    pub opens_setting: bool,
}

/// The lines under the panel's head (`ux.md` 8.1, 3): the channel when it cannot be used
/// (`Warning`), setting 11 while it is on (`Warning`), and each operation allowed in the
/// conversation in the order the person allowed it (`Info`, with [거두기]), titled from the
/// operation table by its name, whether or not a card of it is still in the snapshot.
pub(crate) fn head_lines(language: UiLanguage, snapshot: &OperateSnapshot) -> Vec<HeadLine> {
    let mut lines = Vec::new();
    let channel = match &snapshot.channel {
        ChannelState::Unavailable(message) => Some(
            message
                .text(match language {
                    UiLanguage::English => hbs_assist::Language::English,
                    UiLanguage::Korean => hbs_assist::Language::Korean,
                })
                .to_owned(),
        ),
        // The model's words of the end (package UXR-FIN2): a failed pipe's system text after the
        // operating system's raw marker, as every channel error says it.
        ChannelState::Ended(end) => Some(hbs_assist::operate::channel_end_in(
            match language {
                UiLanguage::English => hbs_assist::Language::English,
                UiLanguage::Korean => hbs_assist::Language::Korean,
            },
            end,
        )),
        ChannelState::NotOpened | ChannelState::AwaitingServer | ChannelState::Open { .. } => None,
    };
    if let Some(reason) = channel {
        lines.push(HeadLine {
            text: with_reason(language, StatusWord::AiOperationsUnavailable, &reason).into(),
            icon: Icon::Warning,
            revoke: None,
            opens_setting: false,
        });
    }
    if snapshot.without_approval {
        lines.push(HeadLine {
            text: word(language, StatusWord::AiOperationsProceedingWithoutApproval).into(),
            icon: Icon::Warning,
            revoke: None,
            opens_setting: true,
        });
    }
    for name in snapshot.allowed.iter() {
        lines.push(HeadLine {
            text: format!(
                "{} · {}",
                word(language, StatusWord::AiOperationsAlwaysAllowed),
                title_text(language, name)
            )
            .into(),
            icon: Icon::Info,
            revoke: Some(name),
            opens_setting: false,
        });
    }
    lines
}

#[cfg(test)]
mod tests;

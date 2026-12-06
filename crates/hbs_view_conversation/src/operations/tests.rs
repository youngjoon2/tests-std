//! Package AIC-V: the AI operation cards of the conversation panel against the hand references
//! `fixtures/s10/control/*.operate` and the words of `ux.md` 3, from snapshots built by hand
//! (`OperateSnapshot`'s five public fields).

use super::*;
use crate::tests::{
    clipboard, drawn, history_row, key, observe, painted, ready_panel, status_selector,
};
use crate::{ConversationAction, ConversationPanel, HistoryLine};
use gpui::{Entity, VisualTestContext};
use hbs_assist::operate::{
    BenchStart, CardAnswer, ChannelEnd, DebugAction, LookSetting, RecordFormat, RunTargetChoice,
    SimulationStart,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

const ASKED: Approval = Approval::Asked;
const KIND: Approval = Approval::KindAllowed;
const WITHOUT: Approval = Approval::WithoutApproval;
const NONE: Approval = Approval::None;

/// A state a card line of the hand references says, as a test builds it.
#[derive(Clone, Copy, Debug)]
enum At {
    Checking,
    Waiting,
    Doing(Approval),
    Arming(Approval),
    BenchRun(Approval),
    PreRun(Approval),
    Wizard(Approval),
    /// `수행함`. `Outcome::Performed` carries its facts as `hbs_wire::RawJson`, a type this crate
    /// cannot name or make (its layer does not reach `hbs_wire`), so this one word is built
    /// from its card word, not from a card state.
    Done(Approval),
    /// `수행하지 못함(이유)`: the approval, the reason in English and in Korean.
    CouldNot(Approval, &'static str, &'static str),
    /// `쓸 수 없음(이유)`: the reason in English and in Korean.
    Unavailable(&'static str, &'static str),
    Refused(Refusal),
    Withdrawn,
}

fn words(en: &str, ko: &str) -> Words {
    Words {
        en: en.into(),
        ko: ko.into(),
    }
}

impl At {
    /// The card state of card `card` that says this; every state but `Done`.
    fn state(self, card: u64) -> CardState {
        let ended = |outcome| CardState::Ended(Arc::new(outcome));
        match self {
            At::Checking => CardState::Checking,
            At::Waiting => CardState::AwaitingApproval,
            At::Doing(approval) => CardState::Performing(approval),
            At::Arming(approval) => CardState::AwaitingArming(approval),
            At::BenchRun(approval) => CardState::AwaitingBenchRun(approval),
            At::PreRun(approval) => CardState::AwaitingPreRun(approval),
            At::Wizard(approval) => CardState::AwaitingWizard(approval),
            At::Done(_) => panic!("a performed card cannot be built in this crate"),
            At::CouldNot(approval, en, ko) => ended(Outcome::CouldNotPerform {
                card,
                approval,
                reason: words(en, ko),
            }),
            At::Unavailable(en, ko) => ended(Outcome::Unavailable {
                card,
                reason: words(en, ko),
            }),
            At::Refused(by) => ended(Outcome::Refused { card, by }),
            At::Withdrawn => ended(Outcome::Withdrawn { card }),
        }
    }
}

/// The state line the panel draws for `at` on card `card`, through the card's state wherever
/// a state can be built.
fn said(at: At, card: u64, language: UiLanguage) -> String {
    if let At::Done(approval) = at {
        return state_text(language, CardWord::Performed, approval);
    }
    let state = at.state(card);
    let (word, approval) = card_word(&state);
    state_text(language, word, approval)
}

fn icon_of(at: At, card: u64) -> Icon {
    if let At::Done(approval) = at {
        return state_icon(CardWord::Performed, approval);
    }
    let state = at.state(card);
    let (word, approval) = card_word(&state);
    state_icon(word, approval)
}

/// One hand reference: its name, its text, and the states its card lines say in their order.
type Reference = (&'static str, &'static str, &'static [(u64, At)]);

/// Every hand reference, with the states its card lines say in their order (written by hand
/// from each file's `! card` lines and the `p<` answers that give the reasons).
const REFERENCES: &[Reference] = &[
    (
        "allowed-simulation",
        include_str!("../../../../fixtures/s10/control/allowed-simulation.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Doing(ASKED)),
            (1, At::Done(ASKED)),
        ],
    ),
    (
        "bench-armed",
        include_str!("../../../../fixtures/s10/control/bench-armed.operate"),
        &[
            (1, At::Checking),
            (1, At::Doing(WITHOUT)),
            (1, At::BenchRun(WITHOUT)),
            (1, At::Doing(WITHOUT)),
            (1, At::Done(WITHOUT)),
            (2, At::Checking),
            (2, At::Doing(WITHOUT)),
            (2, At::BenchRun(WITHOUT)),
            (
                2,
                At::CouldNot(
                    WITHOUT,
                    "Bench run confirmation cancelled",
                    "벤치 실행 확인 취소",
                ),
            ),
        ],
    ),
    (
        "bench-arming",
        include_str!("../../../../fixtures/s10/control/bench-arming.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Doing(ASKED)),
            (1, At::Arming(ASKED)),
            (1, At::CouldNot(ASKED, "Arming cancelled", "무장 확인 취소")),
            (2, At::Checking),
            (2, At::Waiting),
            (2, At::Doing(ASKED)),
            (2, At::Arming(ASKED)),
            (2, At::Doing(ASKED)),
            (2, At::Done(ASKED)),
        ],
    ),
    (
        "busy",
        include_str!("../../../../fixtures/s10/control/busy.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (2, At::Refused(Refusal::Busy)),
            (1, At::Refused(Refusal::Person)),
        ],
    ),
    (
        "channel-closed",
        include_str!("../../../../fixtures/s10/control/channel-closed.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Refused(Refusal::ConversationClosed)),
        ],
    ),
    (
        "hello-required",
        include_str!("../../../../fixtures/s10/control/hello-required.operate"),
        &[],
    ),
    (
        "import-proposal",
        include_str!("../../../../fixtures/s10/control/import-proposal.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Doing(ASKED)),
            (1, At::Done(ASKED)),
            (2, At::Checking),
            (
                2,
                At::Unavailable(
                    "No such file in the project tests/old.hbt",
                    "프로젝트에 없는 파일 tests/old.hbt",
                ),
            ),
        ],
    ),
    (
        "kind-allowed",
        include_str!("../../../../fixtures/s10/control/kind-allowed.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Doing(KIND)),
            (1, At::Done(KIND)),
            (2, At::Checking),
            (2, At::Doing(KIND)),
            (2, At::Done(KIND)),
            (3, At::Checking),
            (3, At::Waiting),
            (3, At::Refused(Refusal::Person)),
        ],
    ),
    (
        "look",
        include_str!("../../../../fixtures/s10/control/look.operate"),
        &[(1, At::Checking), (1, At::Doing(NONE)), (1, At::Done(NONE))],
    ),
    (
        "new-project",
        include_str!("../../../../fixtures/s10/control/new-project.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Doing(ASKED)),
            (1, At::Wizard(ASKED)),
            (1, At::CouldNot(ASKED, "Wizard closed", "마법사를 닫음")),
            (2, At::Checking),
            (2, At::Waiting),
            (2, At::Doing(ASKED)),
            (2, At::Wizard(ASKED)),
            (2, At::Done(ASKED)),
        ],
    ),
    (
        "protocol-unsupported",
        include_str!("../../../../fixtures/s10/control/protocol-unsupported.operate"),
        &[],
    ),
    (
        "refused",
        include_str!("../../../../fixtures/s10/control/refused.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Refused(Refusal::Person)),
        ],
    ),
    (
        "ticket-refused",
        include_str!("../../../../fixtures/s10/control/ticket-refused.operate"),
        &[],
    ),
    (
        "ticket-unavailable",
        include_str!("../../../../fixtures/s10/control/ticket-unavailable.operate"),
        &[],
    ),
    (
        "turn-cancel",
        include_str!("../../../../fixtures/s10/control/turn-cancel.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Refused(Refusal::TurnCancelled)),
            (2, At::Refused(Refusal::TurnCancelled)),
            (3, At::Refused(Refusal::NoTurn)),
        ],
    ),
    (
        "unavailable",
        include_str!("../../../../fixtures/s10/control/unavailable.operate"),
        &[
            (1, At::Checking),
            (
                1,
                At::Unavailable("another run is in progress", "다른 실행이 진행 중임"),
            ),
            (2, At::Checking),
            (
                2,
                At::Unavailable(
                    r"Path inside a conversation folder C:\EXAMPLE\conversations\session-1-1\edits\new.csv",
                    r"대화 폴더 안의 경로 C:\EXAMPLE\conversations\session-1-1\edits\new.csv",
                ),
            ),
            (3, At::Checking),
            (
                3,
                At::Unavailable(
                    r"Not a recent folder C:\EXAMPLE\elsewhere",
                    r"최근 폴더가 아님 C:\EXAMPLE\elsewhere",
                ),
            ),
        ],
    ),
    (
        "withdrawn",
        include_str!("../../../../fixtures/s10/control/withdrawn.operate"),
        &[
            (1, At::Checking),
            (1, At::Waiting),
            (1, At::Withdrawn),
            (2, At::Checking),
            (2, At::Waiting),
            (2, At::Doing(ASKED)),
            (2, At::Done(ASKED)),
        ],
    ),
    (
        "without-approval",
        include_str!("../../../../fixtures/s10/control/without-approval.operate"),
        &[
            (1, At::Checking),
            (1, At::Doing(WITHOUT)),
            (1, At::Done(WITHOUT)),
            (2, At::Checking),
            (2, At::Doing(NONE)),
            (2, At::Done(NONE)),
        ],
    ),
];

/// The `! card <n> <words>` lines of a hand reference, in their order.
fn card_lines_of(text: &str) -> Vec<(u64, String)> {
    text.lines()
        .filter_map(|line| line.strip_prefix("! card "))
        .map(|rest| {
            let (card, words) = rest
                .split_once(' ')
                .unwrap_or_else(|| panic!("a card line without words: {rest}"));
            let card = card
                .parse()
                .unwrap_or_else(|_| panic!("a card line without a number: {rest}"));
            (card, words.to_owned())
        })
        .collect()
}

/// Acceptance 1 (the words): every `! card` line of the hand references, all eighteen files, is
/// the state line the panel draws for that state in Korean: the state, its reason (the five
/// refusals, the reasons of `수행하지 못함` and `쓸 수 없음`) and ` · <approval>` where the
/// state carries one. Catches a state drawn with the word of another state, an approval left off
/// a performing card or put on an unavailable one, and a refusal drawn with another reason.
#[test]
fn every_card_line_of_the_references_is_the_state_line_the_panel_draws() {
    let mut lines = 0;
    for (name, text, states) in REFERENCES {
        let expected: Vec<(u64, String)> = states
            .iter()
            .map(|(card, at)| (*card, said(*at, *card, UiLanguage::Korean)))
            .collect();
        assert_eq!(card_lines_of(text), expected, "{name}");
        lines += expected.len();
    }
    assert_eq!(
        REFERENCES.len(),
        18,
        "the hand references of fixtures/s10/control"
    );
    assert_eq!(lines, 87, "the card lines of the hand references");
}

/// Acceptance 1 (both languages and the icons): each state's line in English is the English of
/// the same `ux.md` 3 words, and its icon is that of `ux.md` 3 「라벨의 아이콘」 (the conversation
/// panel's operation cards): `Refresh` while checking or performing, `Warning` while waiting
/// for the person and for what did not happen, `Info` for performed, refused and withdrawn,
/// and `Warning` for any card that proceeded without approval. Catches a word in one language
/// only, `Refused (사람)` with a Korean reason in English, and a performed card drawn with the
/// icon of a warning.
#[test]
fn each_state_line_has_both_languages_and_its_icon() {
    let cases: [(At, &str, &str, Icon); 20] = [
        (
            At::Checking,
            "Checking availability",
            "가용성 확인 중",
            Icon::Refresh,
        ),
        (
            At::Waiting,
            "Awaiting approval",
            "허용 기다림",
            Icon::Warning,
        ),
        (At::Doing(NONE), "Performing", "수행 중", Icon::Refresh),
        (
            At::Doing(ASKED),
            "Performing · Allowed",
            "수행 중 · 허용됨",
            Icon::Refresh,
        ),
        (
            At::Doing(WITHOUT),
            "Performing · Proceeded without approval",
            "수행 중 · 승인 없이 진행",
            Icon::Warning,
        ),
        (
            At::Arming(ASKED),
            "Awaiting arming confirmation · Allowed",
            "무장 확인 기다림 · 허용됨",
            Icon::Warning,
        ),
        (
            At::BenchRun(WITHOUT),
            "Awaiting bench run confirmation · Proceeded without approval",
            "벤치 실행 확인 기다림 · 승인 없이 진행",
            Icon::Warning,
        ),
        (
            At::PreRun(KIND),
            "Awaiting pre-run confirmation · Always allowed (this conversation)",
            "실행 전 확인 기다림 · 늘 허용(이 대화)",
            Icon::Warning,
        ),
        (
            At::Wizard(ASKED),
            "Awaiting the wizard · Allowed",
            "마법사 기다림 · 허용됨",
            Icon::Warning,
        ),
        (At::Done(NONE), "Performed", "수행함", Icon::Info),
        (
            At::Done(KIND),
            "Performed · Always allowed (this conversation)",
            "수행함 · 늘 허용(이 대화)",
            Icon::Info,
        ),
        (
            At::Done(WITHOUT),
            "Performed · Proceeded without approval",
            "수행함 · 승인 없이 진행",
            Icon::Warning,
        ),
        (
            At::CouldNot(ASKED, "Pre-run confirmation cancelled", "실행 전 확인 취소"),
            "Could not perform (Pre-run confirmation cancelled) · Allowed",
            "수행하지 못함(실행 전 확인 취소) · 허용됨",
            Icon::Warning,
        ),
        (
            At::Unavailable("another run is in progress", "다른 실행이 진행 중임"),
            "Unavailable (another run is in progress)",
            "쓸 수 없음(다른 실행이 진행 중임)",
            Icon::Warning,
        ),
        (
            At::Refused(Refusal::Person),
            "Refused (Person)",
            "거부됨(사람)",
            Icon::Info,
        ),
        (
            At::Refused(Refusal::TurnCancelled),
            "Refused (Turn cancelled)",
            "거부됨(턴 취소)",
            Icon::Info,
        ),
        (
            At::Refused(Refusal::NoTurn),
            "Refused (No turn in progress)",
            "거부됨(진행 중인 턴 없음)",
            Icon::Info,
        ),
        (
            At::Refused(Refusal::Busy),
            "Refused (An earlier operation has not ended)",
            "거부됨(앞 조작이 끝나지 않음)",
            Icon::Info,
        ),
        (
            At::Refused(Refusal::ConversationClosed),
            "Refused (Conversation closed)",
            "거부됨(대화 닫힘)",
            Icon::Info,
        ),
        (At::Withdrawn, "Withdrawn", "철회됨", Icon::Info),
    ];
    for (at, english, korean, icon) in cases {
        assert_eq!(said(at, 1, UiLanguage::English), english, "{at:?}");
        assert_eq!(said(at, 1, UiLanguage::Korean), korean, "{at:?}");
        assert_eq!(icon_of(at, 1), icon, "{at:?}");
    }
}

fn card(number: u64, operation: Operation, state: CardState) -> OperationCard {
    OperationCard {
        number,
        turn: 1,
        operation: Arc::new(operation),
        state,
        unavailable_clause: None,
    }
}

#[test]
fn the_card_uses_the_screen_clause_and_retains_the_protocol_reply() {
    let start = Operation::StartSimulation(SimulationStart {
        file: "welcome.hbt".into(),
        test: None,
        tag: None,
        profile: None,
        debug: false,
    });
    let mut completed = card(
        9,
        start,
        At::Unavailable("Another run is in progress", "다른 실행이 진행 중임").state(9),
    );
    completed.unavailable_clause =
        Some(words("another run is in progress", "다른 실행이 진행 중임"));
    let lines = card_lines(UiLanguage::English, &completed);
    assert!(lines.iter().any(
        |(line, icon)| line == "Unavailable (another run is in progress)"
            && *icon == Some(Icon::Warning)
    ));
    let CardState::Ended(outcome) = &completed.state else {
        panic!("ended card")
    };
    assert!(
        matches!(outcome.as_ref(), Outcome::Unavailable {reason,..} if reason.en == "Another run is in progress")
    );
}

fn snapshot(cards: Vec<OperationCard>) -> OperateSnapshot {
    OperateSnapshot {
        channel: ChannelState::Open {
            server_version: "0.0.0".into(),
        },
        cards: cards.into(),
        dropped: 0,
        without_approval: false,
        allowed: Arc::from([]),
    }
}

fn save(path: &str) -> Operation {
    Operation::SaveDocument { path: path.into() }
}

/// Shows `operate` in the panel as the model's snapshot would be shown, and draws.
fn show(
    cx: &mut VisualTestContext,
    panel: &Entity<ConversationPanel>,
    operate: OperateSnapshot,
) -> Arc<OperateSnapshot> {
    let operate = Arc::new(operate);
    let shown = operate.clone();
    cx.update(|window, cx| panel.update(cx, |panel, cx| panel.show_operations(shown, window, cx)));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    operate
}

fn set_language(
    cx: &mut VisualTestContext,
    panel: &Entity<ConversationPanel>,
    language: UiLanguage,
) {
    cx.update(|window, cx| {
        let appearance = panel.read(cx).appearance.clone();
        appearance.update(cx, |a, cx| a.set_language(language, cx));
        window.refresh();
    });
    cx.run_until_parked();
}

fn status_drawn(cx: &mut VisualTestContext, icon: Icon, words: &str) -> bool {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.debug_bounds(status_selector(icon, words)).is_some()
}

/// The actions the panel emits from now on.
fn actions(
    cx: &mut VisualTestContext,
    panel: &Entity<ConversationPanel>,
) -> Rc<RefCell<Vec<ConversationAction>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let out = seen.clone();
    cx.update(|_, cx| {
        panel.update(cx, |_, cx| {
            cx.subscribe(panel, move |_, _, event: &ConversationAction, _| {
                out.borrow_mut().push(event.clone())
            })
            .detach()
        })
    });
    seen
}

/// The answers among `actions`, as (card, answer).
fn answers(actions: &RefCell<Vec<ConversationAction>>) -> Vec<(u64, CardAnswer)> {
    actions
        .borrow()
        .iter()
        .filter_map(|action| match action {
            ConversationAction::AnswerOperation(card, answer) => Some((*card, *answer)),
            _ => None,
        })
        .collect()
}

/// Acceptance 1 (the frame): a card is drawn in the history with its head
/// (`조작 <번호> · <제목>`), its grade, its arguments and its state line with the state's icon,
/// in both languages, for each state a card can be built in. Catches a card that is not drawn,
/// a state line drawn without its icon or with another one, and a card left in the window's
/// former language.
#[test]
fn a_card_is_drawn_with_its_head_grade_arguments_and_state_icon() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let cases: [(Operation, At, [&str; 3], [&str; 3]); 6] = [
        (
            save("welcome.hbt"),
            At::Waiting,
            ["조작 3 · 탭: 저장", "등급 · 바꿈", "path welcome.hbt"],
            [
                "Operation 3 · Tab: Save",
                "Grade · Change",
                "path welcome.hbt",
            ],
        ),
        (
            Operation::BenchConnect,
            At::Arming(ASKED),
            ["조작 3 · 벤치: 연결", "등급 · 벤치", ""],
            ["Operation 3 · Bench: Connect", "Grade · Bench", ""],
        ),
        (
            Operation::GetState,
            At::Doing(NONE),
            ["조작 3 · 상태 보기", "등급 · 조회", ""],
            ["Operation 3 · Look at the state", "Grade · Look", ""],
        ),
        (
            Operation::SetBreakpoint {
                file: "welcome.hbt".into(),
                line: 12,
                on: true,
            },
            At::PreRun(KIND),
            [
                "조작 3 · 디버그: 중단점",
                "등급 · 실행",
                "file welcome.hbt · line 12 · on true",
            ],
            [
                "Operation 3 · Debug: Breakpoint",
                "Grade · Run",
                "file welcome.hbt · line 12 · on true",
            ],
        ),
        (
            Operation::StopRun,
            At::Refused(Refusal::TurnCancelled),
            ["조작 3 · 실행: 정지", "등급 · 안전 쪽", ""],
            ["Operation 3 · Run: Stop", "Grade · Safe side", ""],
        ),
        (
            Operation::OpenFolder {
                path: r"C:\EXAMPLE\elsewhere".into(),
            },
            At::Unavailable(
                r"Not a recent folder C:\EXAMPLE\elsewhere",
                r"최근 폴더가 아님 C:\EXAMPLE\elsewhere",
            ),
            [
                "조작 3 · 프로젝트: 폴더 열기",
                "등급 · 바꿈",
                r"path C:\EXAMPLE\elsewhere",
            ],
            [
                "Operation 3 · Project: Open folder",
                "Grade · Change",
                r"path C:\EXAMPLE\elsewhere",
            ],
        ),
    ];
    for (operation, at, korean, english) in cases {
        let icon = icon_of(at, 3);
        show(
            &mut cx,
            &panel,
            snapshot(vec![card(3, operation, at.state(3))]),
        );
        for (language, lines) in [(UiLanguage::Korean, korean), (UiLanguage::English, english)] {
            set_language(&mut cx, &panel, language);
            for line in lines.iter().filter(|line| !line.is_empty()) {
                assert!(drawn(&mut cx, line), "{line}");
            }
            let state = said(at, 3, language);
            assert!(status_drawn(&mut cx, icon, &state), "{state}");
        }
        set_language(&mut cx, &panel, UiLanguage::Korean);
    }
}

/// Acceptance 2 (the answers): only the card that waits for approval has the three answers, and
/// each gives its answer for that card; the cards that wait for the person's own window (the
/// arming dialog, the bench run confirmation, the pre-run confirmation, the wizard) and a
/// performing card have none. Catches answers on a card waiting for the arming dialog, and an
/// answer given for another card or as another answer.
#[test]
fn only_a_card_waiting_for_approval_has_the_three_answers_and_they_answer_it() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let seen = actions(&mut cx, &panel);
    show(
        &mut cx,
        &panel,
        snapshot(vec![
            card(1, Operation::BenchConnect, At::Arming(ASKED).state(1)),
            card(2, Operation::BenchConnect, At::BenchRun(WITHOUT).state(2)),
            card(3, save("a.hbt"), At::PreRun(ASKED).state(3)),
            card(
                4,
                Operation::NewProject {
                    folder: r"C:\EXAMPLE".into(),
                    project: "demo".into(),
                    profile: "board".into(),
                },
                At::Wizard(ASKED).state(4),
            ),
            card(5, save("b.hbt"), At::Doing(ASKED).state(5)),
            card(6, save("c.hbt"), At::Waiting.state(6)),
        ]),
    );
    let answering: Vec<u64> = panel.read_with(&cx, |p, _| {
        p.history
            .iter()
            .filter_map(|line| match line {
                HistoryLine::Answers { card } => Some(*card),
                _ => None,
            })
            .collect()
    });
    assert_eq!(answering, [6]);
    for label in ["text:허용", "text:이 대화에서 늘 허용", "text:거부"] {
        assert!(cx.debug_bounds(label).is_some(), "{label}");
    }
    for index in 0..3 {
        cx.update(|window, cx| {
            panel.read(cx).operation_focus[&6][index]
                .clone()
                .focus(window, cx)
        });
        key(&mut cx, "enter");
    }
    assert_eq!(
        answers(&seen),
        [
            (6, CardAnswer::Allow),
            (6, CardAnswer::AllowInConversation),
            (6, CardAnswer::Refuse),
        ]
    );
    // Answered, the card goes on with its rows and without its answers.
    show(
        &mut cx,
        &panel,
        snapshot(vec![card(6, save("c.hbt"), At::Doing(KIND).state(6))]),
    );
    let lines = panel.read_with(&cx, |p, _| p.history.clone());
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, HistoryLine::Answers { .. }))
    );
    assert!(cx.debug_bounds("text:거부").is_none());
}

/// Acceptance 2 (the keys, ux 8.1): Shift+Alt+A and Shift+Alt+X go to the card that has the
/// focus. With a permission card and an operation card both waiting, the focused operation card
/// takes them as [허용] and [거부], the focused permission card as its once choices, and with
/// neither focused nothing is chosen; Escape on an answer is [거부]. A card that comes to wait
/// while the history has the focus takes it on its [거부]; one that comes while a permission
/// card's choice has it leaves it there. Catches the keys going to the one permission card
/// while an operation card waits, and an operation card the keys cannot reach.
#[test]
fn the_answer_keys_go_to_the_card_with_the_focus() {
    let (mut app, model, panel, mut cx) = ready_panel();
    observe(
        &mut app,
        &model,
        &[include_str!("../../../../fixtures/s6/acp/titled-permission.json").to_owned()],
    );
    let token = model.read_with(&cx, |m, _| m.conversation().permissions[0].token);
    show(
        &mut cx,
        &panel,
        snapshot(vec![card(1, save("welcome.hbt"), At::Waiting.state(1))]),
    );
    painted(&mut cx, &panel);
    let seen = actions(&mut cx, &panel);
    let focus_answer = |cx: &mut VisualTestContext, card: u64, index: usize| {
        cx.update(|window, cx| {
            panel.read(cx).operation_focus[&card][index]
                .clone()
                .focus(window, cx)
        })
    };
    focus_answer(&mut cx, 1, 0);
    key(&mut cx, "shift-alt-a");
    focus_answer(&mut cx, 1, 1);
    key(&mut cx, "shift-alt-x");
    focus_answer(&mut cx, 1, 0);
    key(&mut cx, "escape");
    assert_eq!(
        answers(&seen),
        [
            (1, CardAnswer::Allow),
            (1, CardAnswer::Refuse),
            (1, CardAnswer::Refuse),
        ]
    );
    // The permission card's choice has the focus: its once choices.
    cx.update(|window, cx| {
        panel.read(cx).permission_focus[&token][0]
            .clone()
            .focus(window, cx)
    });
    key(&mut cx, "shift-alt-a");
    let selected = |seen: &RefCell<Vec<ConversationAction>>| {
        seen.borrow()
            .iter()
            .filter(|action| matches!(action, ConversationAction::Select(t, id) if *t == token && id == "a"))
            .count()
    };
    assert_eq!(selected(&seen), 1);
    // No card has the focus: nothing is chosen while both kinds wait.
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|window, cx| window.focus(&history, cx));
    let before = seen.borrow().len();
    key(&mut cx, "shift-alt-a");
    key(&mut cx, "shift-alt-x");
    assert_eq!(seen.borrow().len(), before);
    // A card that comes to wait while the history has the focus takes it on its [거부].
    show(
        &mut cx,
        &panel,
        snapshot(vec![
            card(
                1,
                save("welcome.hbt"),
                At::Refused(Refusal::Person).state(1),
            ),
            card(2, save("welcome.hbt"), At::Waiting.state(2)),
        ]),
    );
    let refuse_focused =
        cx.update(|window, cx| panel.read(cx).operation_focus[&2][2].is_focused(window));
    assert!(refuse_focused);
    // One that comes while a permission choice has the focus leaves it there.
    cx.update(|window, cx| {
        panel.read(cx).permission_focus[&token][0]
            .clone()
            .focus(window, cx)
    });
    show(
        &mut cx,
        &panel,
        snapshot(vec![
            card(2, save("welcome.hbt"), At::Waiting.state(2)),
            card(3, save("welcome.hbt"), At::Waiting.state(3)),
        ]),
    );
    let kept =
        cx.update(|window, cx| panel.read(cx).permission_focus[&token][0].is_focused(window));
    assert!(kept);
    // The operation cards end: the one permission card takes the keys again without the focus.
    show(
        &mut cx,
        &panel,
        snapshot(vec![card(3, save("welcome.hbt"), At::Withdrawn.state(3))]),
    );
    cx.update(|window, cx| window.focus(&history, cx));
    key(&mut cx, "shift-alt-a");
    assert_eq!(selected(&seen), 2);
}

/// Acceptance 3: an ended card stays in the history; with many cards only the rows in view are
/// built (the history is a virtual list), and the cards the card bound dropped are counted on a
/// line above the first card left. Catches cards drawn outside the virtual list (the first
/// card's head painted while the history shows its end), an ended card taken out of the
/// history, and dropped cards not said.
#[test]
fn ended_cards_stay_only_the_rows_in_view_are_built_and_dropped_cards_are_counted() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let mut many: Vec<OperationCard> = (1..=400)
        .map(|n| card(n, Operation::StopRun, At::Refused(Refusal::Person).state(n)))
        .collect();
    many[399] = card(400, Operation::StopRun, At::Withdrawn.state(400));
    let mut operate = snapshot(many);
    operate.dropped = 7;
    show(&mut cx, &panel, operate);
    let lines = panel.read_with(&cx, |p, _| p.history.clone());
    let card_rows = lines
        .iter()
        .filter(|line| matches!(line, HistoryLine::Operation { .. }))
        .count();
    assert_eq!(card_rows, 400 * 3);
    assert!(drawn(&mut cx, "조작 400 · 실행: 정지"));
    assert!(status_drawn(&mut cx, Icon::Info, "철회됨"));
    assert!(!drawn(&mut cx, "조작 1 · 실행: 정지"));
    let painted_count = painted(&mut cx, &panel).len();
    assert!(painted_count < 100, "{painted_count} texts painted");
    // From the top: the dropped cards' line, then the first card left.
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|window, cx| window.focus(&history, cx));
    key(&mut cx, "home");
    assert!(drawn(&mut cx, "생략된 조작 카드 · 7"));
    assert!(drawn(&mut cx, "조작 1 · 실행: 정지"));
    let dropped = cx
        .debug_bounds("text:생략된 조작 카드 · 7")
        .unwrap_or_else(|| panic!("the dropped line is drawn"));
    let first = cx
        .debug_bounds("text:조작 1 · 실행: 정지")
        .unwrap_or_else(|| panic!("the first card is drawn"));
    assert!(dropped.bottom() <= first.top(), "{dropped:?} {first:?}");
    assert!(!drawn(&mut cx, "조작 400 · 실행: 정지"));
    // Nothing dropped: no such line.
    show(
        &mut cx,
        &panel,
        snapshot(vec![card(1, Operation::StopRun, At::Withdrawn.state(1))]),
    );
    let lines = panel.read_with(&cx, |p, _| p.history.clone());
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, HistoryLine::DroppedOperations { .. }))
    );
}

/// The text of the `! conversation` line of a hand reference.
fn conversation_line(text: &str) -> &str {
    text.lines()
        .find_map(|line| line.strip_prefix("! conversation "))
        .unwrap_or_else(|| panic!("no conversation line"))
}

/// Acceptance 4 (the channel and setting 11): the line under the head says why the channel
/// cannot be used, in the words of the hand references (`ticket-refused`, `hello-required`,
/// `protocol-unsupported`) and of `ux.md` 3, and setting 11 has its line while it is on; an
/// open channel and setting 11 off have none. Catches a refused channel drawn as nothing, a
/// protocol error without the name of what was refused, and setting 11 on without its line.
#[test]
fn the_lines_under_the_head_say_the_channel_and_setting_11() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let reference = |name: &str| match name {
        "ticket-refused" => include_str!("../../../../fixtures/s10/control/ticket-refused.operate"),
        "hello-required" => include_str!("../../../../fixtures/s10/control/hello-required.operate"),
        _ => include_str!("../../../../fixtures/s10/control/protocol-unsupported.operate"),
    };
    let protocol = |name: &str| {
        let line = conversation_line(reference(name));
        line.strip_prefix("AI 조작 · 쓸 수 없음(통로 규약 오류 ")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{line}"))
            .to_owned()
    };
    let with_channel = |channel: ChannelState| OperateSnapshot {
        channel,
        ..snapshot(vec![])
    };
    for (channel, korean) in [
        (
            ChannelState::Ended(ChannelEnd::TicketRefused),
            conversation_line(reference("ticket-refused")).to_owned(),
        ),
        (
            ChannelState::Ended(ChannelEnd::Protocol(protocol("hello-required"))),
            conversation_line(reference("hello-required")).to_owned(),
        ),
        (
            ChannelState::Ended(ChannelEnd::Protocol(protocol("protocol-unsupported"))),
            conversation_line(reference("protocol-unsupported")).to_owned(),
        ),
        (
            ChannelState::Ended(ChannelEnd::Closed),
            "AI 조작 · 쓸 수 없음(통로가 닫힘)".to_owned(),
        ),
        (
            ChannelState::Ended(ChannelEnd::Io("EXAMPLE pipe fault".into())),
            "AI 조작 · 쓸 수 없음(통로가 닫힘: 운영체제 원문: EXAMPLE pipe fault)".to_owned(),
        ),
        (
            ChannelState::Unavailable(hbs_assist::HostMessage::render(|language| {
                match language {
                    hbs_assist::Language::English => r"no operation server C:\EXAMPLE\x.exe",
                    hbs_assist::Language::Korean => r"조작 서버 없음 C:\EXAMPLE\x.exe",
                }
                .to_owned()
            })),
            r"AI 조작 · 쓸 수 없음(조작 서버 없음 C:\EXAMPLE\x.exe)".to_owned(),
        ),
    ] {
        show(&mut cx, &panel, with_channel(channel));
        assert!(status_drawn(&mut cx, Icon::Warning, &korean), "{korean}");
        assert_eq!(panel.read_with(&cx, |p, _| p.operation_head.len()), 1);
    }
    set_language(&mut cx, &panel, UiLanguage::English);
    assert!(status_drawn(
        &mut cx,
        Icon::Warning,
        r"AI operations · Unavailable (no operation server C:\EXAMPLE\x.exe)"
    ));
    show(
        &mut cx,
        &panel,
        with_channel(ChannelState::Ended(ChannelEnd::TicketRefused)),
    );
    assert!(status_drawn(
        &mut cx,
        Icon::Warning,
        "AI operations · Unavailable (channel authentication failed)"
    ));
    set_language(&mut cx, &panel, UiLanguage::Korean);
    // An open channel, one the server has not greeted yet, no conversation: no line.
    for channel in [
        ChannelState::Open {
            server_version: "0.0.0".into(),
        },
        ChannelState::AwaitingServer,
        ChannelState::NotOpened,
    ] {
        show(&mut cx, &panel, with_channel(channel));
        assert_eq!(panel.read_with(&cx, |p, _| p.operation_head.len()), 0);
    }
    // Setting 11 on: its line, in both languages.
    let mut on = snapshot(vec![]);
    on.without_approval = true;
    show(&mut cx, &panel, on);
    assert!(status_drawn(
        &mut cx,
        Icon::Warning,
        "AI 조작 · 승인 없이 진행(설정 11)"
    ));
    set_language(&mut cx, &panel, UiLanguage::English);
    assert!(status_drawn(
        &mut cx,
        Icon::Warning,
        "AI operations · Proceeding without approval (setting 11)"
    ));
}

/// Acceptance 4 (the allowed list, `kind-allowed.operate`): each operation the person allowed in
/// the conversation has its line with its title and [거두기], in the order allowed; [거두기]
/// gives that operation to revoke, and once the list is empty there is no line. Catches a
/// list drawn in another order, a [거두기] that revokes another operation, and a line left
/// after the list emptied.
#[test]
fn each_allowed_operation_has_its_line_and_revoke() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let reference = include_str!("../../../../fixtures/s10/control/kind-allowed.operate");
    let allowed: Vec<&str> = reference
        .lines()
        .filter_map(|line| line.strip_prefix("! allowed "))
        .collect();
    let saving = save("welcome.hbt");
    assert_eq!(allowed, [saving.name(), "none"]);
    let opening = Operation::OpenDocument {
        path: "welcome.hbt".into(),
    };
    let mut operate = snapshot(vec![
        card(1, saving.clone(), At::Doing(KIND).state(1)),
        card(2, opening.clone(), At::Doing(KIND).state(2)),
    ]);
    operate.allowed = Arc::from([saving.name(), opening.name()]);
    show(&mut cx, &panel, operate.clone());
    let save_line = "AI 조작 · 늘 허용(이 대화) · 탭: 저장";
    let open_line = "AI 조작 · 늘 허용(이 대화) · 파일: 파일 열기";
    assert!(status_drawn(&mut cx, Icon::Info, save_line));
    assert!(status_drawn(&mut cx, Icon::Info, open_line));
    let head = panel.read_with(&cx, |p, _| p.operation_head.clone());
    let order: Vec<(&str, Option<&str>)> = head
        .iter()
        .map(|line| (line.text.as_ref(), line.revoke))
        .collect();
    assert_eq!(
        order,
        [
            (save_line, Some(saving.name())),
            (open_line, Some(opening.name()))
        ]
    );
    let first = cx
        .debug_bounds(status_selector(Icon::Info, save_line))
        .unwrap_or_else(|| panic!("the first line is drawn"));
    let second = cx
        .debug_bounds(status_selector(Icon::Info, open_line))
        .unwrap_or_else(|| panic!("the second line is drawn"));
    assert!(first.bottom() <= second.top(), "{first:?} {second:?}");
    let seen = actions(&mut cx, &panel);
    cx.update(|window, cx| {
        panel.read(cx).revoke_focus[saving.name()]
            .clone()
            .focus(window, cx)
    });
    key(&mut cx, "enter");
    let revoked: Vec<&str> = seen
        .borrow()
        .iter()
        .filter_map(|action| match action {
            ConversationAction::RevokeAllowed(name) => Some(*name),
            _ => None,
        })
        .collect();
    assert_eq!(revoked, [saving.name()]);
    set_language(&mut cx, &panel, UiLanguage::English);
    assert!(status_drawn(
        &mut cx,
        Icon::Info,
        "AI operations · Always allowed (this conversation) · Tab: Save"
    ));
    assert!(cx.debug_bounds("text:Revoke").is_some());
    set_language(&mut cx, &panel, UiLanguage::Korean);
    // The cards of an allowed operation all dropped: the line still has its title, from the
    // operation table.
    let mut bare = operate.clone();
    bare.cards = Arc::from([]);
    bare.allowed = Arc::from([saving.name()]);
    show(&mut cx, &panel, bare);
    assert!(status_drawn(&mut cx, Icon::Info, save_line), "{save_line}");
    // The list emptied: no line and no [거두기].
    let mut none = operate;
    none.allowed = Arc::from([]);
    show(&mut cx, &panel, none);
    assert_eq!(panel.read_with(&cx, |p, _| p.operation_head.len()), 0);
    assert!(cx.debug_bounds("text:거두기").is_none());
}

/// Each operation of the table, in its order, with arguments a test gives it, and the argument
/// line a card draws for it (none for an operation without arguments).
fn every_operation() -> Vec<(Operation, Option<&'static str>)> {
    let text = |t: &str| t.to_owned();
    vec![
        (Operation::GetState, None),
        (
            Operation::ListTests {
                file: Some(text("welcome.hbt")),
            },
            Some("file welcome.hbt"),
        ),
        (
            Operation::GetDiagnostics {
                file: Some(text("welcome.hbt")),
            },
            Some("file welcome.hbt"),
        ),
        (
            Operation::GetPlan {
                file: text("welcome.hbt"),
                profile: Some(text("board")),
            },
            Some("file welcome.hbt · profile board"),
        ),
        (Operation::GetRun, None),
        (
            Operation::ListRecords { offset: Some(64) },
            Some("offset 64"),
        ),
        (
            Operation::GetRecord {
                id: text("run-1"),
                offset: Some(32),
            },
            Some("id run-1 · offset 32"),
        ),
        (Operation::ListPacks, None),
        (Operation::ListProfiles, None),
        (Operation::ListBenches, None),
        (
            Operation::OpenFolder {
                path: text(r"C:\EXAMPLE\demo"),
            },
            Some(r"path C:\EXAMPLE\demo"),
        ),
        (
            Operation::NewProject {
                folder: text(r"C:\EXAMPLE"),
                project: text("demo"),
                profile: text("board"),
            },
            Some(r"folder C:\EXAMPLE · project demo · profile board"),
        ),
        (
            Operation::OpenExample {
                folder: text(r"C:\EXAMPLE"),
            },
            Some(r"folder C:\EXAMPLE"),
        ),
        (
            Operation::OpenDocument {
                path: text("welcome.hbt"),
            },
            Some("path welcome.hbt"),
        ),
        (
            Operation::NewTest {
                path: text("tests/new.hbt"),
            },
            Some("path tests/new.hbt"),
        ),
        (save("welcome.hbt"), Some("path welcome.hbt")),
        (
            Operation::ImportTest {
                source: text("old.csv"),
                target: text("tests/new.hbt"),
            },
            Some("source old.csv · target tests/new.hbt"),
        ),
        (
            Operation::ExportTest {
                source: text("welcome.hbt"),
                target: text("out.csv"),
            },
            Some("source welcome.hbt · target out.csv"),
        ),
        (
            Operation::ExportRecord {
                id: text("run-1"),
                format: RecordFormat::Lines,
                path: text("out.csv"),
            },
            Some("id run-1 · format lines · path out.csv"),
        ),
        (
            Operation::SetSetting {
                key: LookSetting::UiFontSize,
                value: SettingInput::Integer(14),
            },
            Some("key ui_font_size · value 14"),
        ),
        (
            Operation::ChooseDut {
                profile: text("board"),
            },
            Some("profile board"),
        ),
        (
            Operation::ChooseBench {
                bench: text("desk1"),
            },
            Some("bench desk1"),
        ),
        (
            Operation::ChooseTarget {
                target: RunTargetChoice::Simulated,
            },
            Some("target simulated"),
        ),
        (
            Operation::StartSimulation(SimulationStart {
                file: text("welcome.hbt"),
                test: Some(text("Power on")),
                tag: None,
                profile: Some(text("board")),
                debug: false,
            }),
            Some("file welcome.hbt · test Power on · profile board · debug false"),
        ),
        (
            Operation::DebugControl {
                action: DebugAction::StepOver,
            },
            Some("action step_over"),
        ),
        (
            Operation::SetBreakpoint {
                file: text("welcome.hbt"),
                line: 12,
                on: true,
            },
            Some("file welcome.hbt · line 12 · on true"),
        ),
        (
            Operation::ReplayPlan {
                file: text("welcome.hbt"),
                profile: None,
            },
            Some("file welcome.hbt"),
        ),
        (
            Operation::BenchDiscover {
                driver: text("std"),
                transport: text("serial"),
            },
            Some("driver std · transport serial"),
        ),
        (Operation::BenchConnect, None),
        (Operation::BenchPreflight, None),
        (
            Operation::StartBenchRun(BenchStart {
                file: text("welcome.hbt"),
                test: None,
                tag: Some(text("smoke")),
                debug: true,
            }),
            Some("file welcome.hbt · tag smoke · debug true"),
        ),
        (Operation::BenchClose, None),
        (Operation::StopRun, None),
        (Operation::PauseRun, None),
        (Operation::MakeSafe, None),
    ]
}

/// V2 of the fix round: the title of each of the thirty-five operations is the one of the
/// contract table (`hbs_assist.md` 「카드의 글」) in both languages, found by the operation's
/// name in the operation table. Catches a title that is not the table's (a palette title of
/// another command, a word changed in one language) and titles out of the table's order.
#[test]
fn the_title_of_each_operation_is_the_contract_tables() {
    let contract = include_str!("../../../../docs/interfaces/hbs_assist.md");
    let table: Vec<(&str, &str, &str)> = contract
        .split_once("| 동작 | 제목 (English / 한국어) |")
        .unwrap_or_else(|| panic!("the table of titles"))
        .1
        .lines()
        // The rest of the header's line, then the rows.
        .skip(1)
        .map(str::trim)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let name = cells.get(1)?.strip_prefix('`')?.strip_suffix('`')?;
            let (english, korean) = cells.get(2)?.split_once(" / ")?;
            Some((name, english, korean))
        })
        .collect();
    assert_eq!(table.len(), OPERATIONS.len(), "the rows of the table");
    let operations = every_operation();
    let names: Vec<&str> = operations.iter().map(|(op, _)| op.name()).collect();
    let listed: Vec<&str> = OPERATIONS.iter().map(|spec| spec.name).collect();
    assert_eq!(
        names, listed,
        "one operation of each row, in the table's order"
    );
    for ((operation, _), (name, english, korean)) in operations.iter().zip(&table) {
        assert_eq!(operation.name(), *name);
        let title = title_named(name).unwrap_or_else(|| panic!("no title for {name}"));
        assert_eq!((title.english, title.korean), (*english, *korean), "{name}");
    }
    assert_eq!(title_named("no such operation"), None);
}

/// The argument line names each argument the operation holds as the table spells it, in its
/// order, with its value as given, and leaves out an optional argument the agent did not give;
/// a value of a closed set is the table's spelling, a setting's value the text or the integer
/// given; an operation without arguments has no line. Catches an absent argument drawn as
/// empty, arguments drawn in another order, and a spelled value drawn as the program's name of
/// it (`Lines`, `UiFontSize`, `Text("dark")`).
#[test]
fn the_argument_line_names_each_given_argument() {
    let mut cases = every_operation();
    cases.extend([
        (Operation::ListTests { file: None }, None),
        (
            Operation::SetSetting {
                key: LookSetting::ThemeMode,
                value: SettingInput::Text("dark".into()),
            },
            Some("key theme_mode · value dark"),
        ),
        (
            Operation::ExportRecord {
                id: "run-1".into(),
                format: RecordFormat::Junit,
                path: r"C:\EXAMPLE\out.xml".into(),
            },
            Some(r"id run-1 · format junit · path C:\EXAMPLE\out.xml"),
        ),
        (
            Operation::ChooseTarget {
                target: RunTargetChoice::Bench,
            },
            Some("target bench"),
        ),
        (
            Operation::DebugControl {
                action: DebugAction::Continue,
            },
            Some("action continue"),
        ),
    ]);
    for (operation, line) in cases {
        assert_eq!(arguments_line(&operation).as_deref(), line, "{operation:?}");
    }
}

/// V2 of the fix round (acceptance 2): every operation that has arguments draws its argument
/// line on its card with the table's spellings, in both languages. Catches an argument line
/// left out of the drawn card and one drawn with the program's names of the spelled values.
#[test]
fn every_argument_line_is_drawn_with_the_tables_spellings_in_both_languages() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let drawn_lines: Vec<(Operation, &str)> = every_operation()
        .into_iter()
        .filter_map(|(operation, line)| line.map(|line| (operation, line)))
        .collect();
    assert_eq!(drawn_lines.len(), 24, "the operations with arguments");
    for language in [UiLanguage::Korean, UiLanguage::English] {
        set_language(&mut cx, &panel, language);
        for (operation, line) in &drawn_lines {
            show(
                &mut cx,
                &panel,
                snapshot(vec![card(1, operation.clone(), At::Waiting.state(1))]),
            );
            assert!(drawn(&mut cx, line), "{language:?}: {line}");
        }
    }
}

/// Ctrl+C on a row of an operation card copies the card's lines, as on a permission card's
/// row. Catches an operation card's row that copies nothing or one piece only.
#[test]
fn ctrl_c_copies_the_lines_of_the_chosen_operation_card() {
    let (_app, _model, panel, mut cx) = ready_panel();
    show(
        &mut cx,
        &panel,
        snapshot(vec![card(1, save("welcome.hbt"), At::Waiting.state(1))]),
    );
    let row = history_row(&mut cx, &panel, |line| {
        matches!(
            line,
            HistoryLine::Operation {
                card: 1,
                icon: None,
                ..
            }
        )
    });
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|window, cx| window.focus(&history, cx));
    key(&mut cx, "home");
    for _ in 0..row {
        key(&mut cx, "down");
    }
    key(&mut cx, "ctrl-c");
    assert_eq!(
        clipboard(&mut cx).as_deref(),
        Some("조작 1 · 탭: 저장\n등급 · 바꿈\npath welcome.hbt\n허용 기다림")
    );
}

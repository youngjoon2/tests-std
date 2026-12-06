//! Palette registrations and view identifiers of assembly part 3 (contract 49.31).
use hbs_shell::PROBLEMS_SHOW;
use hbs_ui::UiPhrase;

pub const COMMAND_VIEW_SOURCE: &str = "hbstudio.editor.view_source";
pub const COMMAND_VIEW_STEPS: &str = "hbstudio.editor.view_steps";
pub const COMMAND_VIEW_DIAGRAM: &str = "hbstudio.editor.view_diagram";
pub const COMMAND_PICK_DUT: &str = "hbstudio.workspace.pick_dut";

pub const SUBVIEW_SOURCE: &str = "source";
pub const SUBVIEW_STEPS: &str = "steps";
pub const SUBVIEW_DIAGRAM: &str = "diagram";

pub const PANEL_COMMAND: &str = "hbstudio.panel.command";
pub const PANEL_PROBLEMS: &str = "hbstudio.panel.problems";

/// Registration order after the commands of part 2. The shell owns the key for PROBLEMS_SHOW.
pub const COMMANDS_STAGE3: [(&str, UiPhrase); 5] = [
    (
        COMMAND_VIEW_SOURCE,
        UiPhrase::new("View: Source text", "보기: 원문"),
    ),
    (
        COMMAND_VIEW_STEPS,
        UiPhrase::new("View: Steps", "보기: 단계"),
    ),
    (
        COMMAND_VIEW_DIAGRAM,
        UiPhrase::new("View: Diagram", "보기: 다이어그램"),
    ),
    (
        PROBLEMS_SHOW,
        UiPhrase::new("Problems: Show problems", "문제: 문제 보기"),
    ),
    (
        COMMAND_PICK_DUT,
        UiPhrase::new(
            "Workspace: Choose DUT profile",
            "작업공간: DUT 프로필 고르기",
        ),
    ),
];

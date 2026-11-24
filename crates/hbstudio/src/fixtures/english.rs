//! The hand-written English of the assembly's fixed tables (S7-LANG2, ACC-7.5): the title of
//! every command of parts 1 to 4 by id, the menu labels and the changed-on-disk answers, in
//! the order of the Korean copies (`part1` to `part4`). Written by hand, not copied from the
//! product constants: a change of an English title in the product fails the copy test.

/// The commands of parts 1 to 4 as (id, English title), in registration order.
pub fn expected_english_titles() -> Vec<(&'static str, &'static str)> {
    vec![
        ("hbstudio.project.open_folder", "Project: Open folder"),
        ("hbstudio.project.rescan", "Project: Refresh"),
        ("shell.finder.file", "File: Find file"),
        ("hbstudio.file.new_document", "File: New document"),
        ("shell.settings.open", "Settings: Open settings"),
        (
            "hbstudio.settings.open_file",
            "Settings: Open settings file",
        ),
        ("hbstudio.editor.find", "Editor: Find"),
        ("hbstudio.editor.replace", "Editor: Replace"),
        ("hbstudio.window.close", "Window: Close"),
        (
            "hbstudio.editor.show_completions",
            "Editor: Show completions",
        ),
        ("hbstudio.editor.quick_fix", "Editor: Quick fix"),
        ("hbstudio.editor.next_diagnostic", "Editor: Next diagnostic"),
        (
            "hbstudio.editor.previous_diagnostic",
            "Editor: Previous diagnostic",
        ),
        ("hbstudio.editor.view_source", "View: Source"),
        ("hbstudio.editor.view_steps", "View: Steps"),
        ("hbstudio.editor.view_diagram", "View: Diagram"),
        ("shell.problems.show", "Problems: Show problems"),
        (
            "hbstudio.workspace.pick_dut",
            "Workspace: Choose DUT profile",
        ),
        ("shell.run.start", "Run: Start"),
        ("shell.run.stop", "Run: Stop"),
        ("shell.run.rerun", "Run: Rerun last run"),
    ]
}

/// The English labels of the app menu, in the order of `part1::expected_menu`.
pub fn expected_menu_english() -> [&'static str; 5] {
    ["Open folder", "New document", "Save", "Settings", "Quit"]
}

/// The English answers of the changed-on-disk question, in the order of
/// `part1::expected_changed_on_disk().choices`.
pub fn expected_changed_on_disk_english() -> [&'static str; 3] {
    ["Reload", "Overwrite", "Cancel"]
}

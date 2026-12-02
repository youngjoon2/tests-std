//! The tree of each key file of `fixtures/s12/keymap/`, built by hand over its text with
//! `TreeBuilder` (`hbs_keymap.md` 14: the trees are built by hand here, through `parse_toml` in
//! the tests of `hbs_files`). Every header, key and value is declared here in file order; the
//! builder checks that each stands at its place in the text and refuses a text that holds more.
//! The same calls build the tree of a file's CRLF version, since the builder skips line endings
//! of either kind between tokens.

use hbs_schema::Tree;
use hbs_schema::fixtures::{TreeBuilder, TreeItem};

fn version(builder: TreeBuilder<'_>) -> TreeBuilder<'_> {
    builder.pair("version", TreeItem::integer(1))
}

/// `[[<kind>]]`, `key = "<key>"`, `action = "<action>"`.
fn row<'a>(builder: TreeBuilder<'a>, kind: &str, key: &str, action: &str) -> TreeBuilder<'a> {
    builder
        .array_header(&[kind])
        .pair("key", TreeItem::text(key))
        .pair("action", TreeItem::text(action))
}

/// The same with `context = "<context>"` after them.
fn row_in<'a>(
    builder: TreeBuilder<'a>,
    kind: &str,
    key: &str,
    action: &str,
    context: &str,
) -> TreeBuilder<'a> {
    row(builder, kind, key, action).pair("context", TreeItem::text(context))
}

/// The tree of the key file `name` over `text`, or `None` for the file that is no TOML
/// (`syntax.keymap.toml`: its case is an error of `parse_toml`, which no tree reaches).
pub fn tree(name: &str, text: &str) -> Option<Tree> {
    let b = TreeBuilder::new(name, text);
    let built = match name {
        "empty.keymap.toml" => b,
        "version-only.keymap.toml" => version(b),
        "chord.keymap.toml" => row(version(b), "bind", "ctrl-k ctrl-r", "shell.run.start"),
        "unbind.keymap.toml" => row(version(b), "unbind", "ctrl-shift-m", "shell.problems.show"),
        "user-overlap.keymap.toml" => {
            let b = row(version(b), "bind", "ctrl-alt-p", "shell.palette.toggle");
            let b = row(b, "bind", "ctrl-alt-p", "shell.problems.show");
            let b = row(b, "bind", "f1", "shell.problems.show");
            row(b, "bind", "ctrl-/", "shell.problems.show")
        }
        "prefix.keymap.toml" => row(version(b), "bind", "ctrl-k", "shell.problems.show"),
        "unknown-action.keymap.toml" => {
            let b = row(version(b), "bind", "ctrl-alt-q", "shell.no_such_action");
            row(b, "unbind", "ctrl-alt-q", "shell.no_such_action")
        }
        "fields.keymap.toml" => version(b)
            .pair("theme", TreeItem::text("dark"))
            .array_header(&["bind"])
            .pair("key", TreeItem::text("ctrl-alt-q"))
            .pair("action", TreeItem::text("shell.problems.show"))
            .pair("when", TreeItem::text("editor"))
            .array_header(&["bind"])
            .pair("key", TreeItem::integer(5))
            .pair("action", TreeItem::text("shell.problems.show"))
            .array_header(&["bind"])
            .pair("key", TreeItem::text("ctrl-alt-q"))
            .array_header(&["unbind"])
            .pair("action", TreeItem::text("shell.problems.show"))
            .pair("context", TreeItem::integer(7)),
        "bad-key.keymap.toml" => {
            let mut b = version(b);
            for key in [
                "win-a",
                "ctrl-A",
                "ctrl-k ctrl-r ctrl-s",
                "ctrl-hyper",
                "ctrl-shift",
                "ctrl-k  ctrl-r",
                "ctrl-ctrl-a",
                "",
            ] {
                b = row(b, "bind", key, "shell.problems.show");
            }
            b
        }
        "locked.keymap.toml" => {
            let b = row(
                version(b),
                "unbind",
                "ctrl-shift-f12",
                "shell.safety.make_safe",
            );
            let b = row(b, "bind", "ctrl-shift-f12", "shell.problems.show");
            let b = row(b, "bind", "ctrl-shift-f12 ctrl-a", "shell.problems.show");
            let b = row(b, "bind", "ctrl-k ctrl-shift-f12", "shell.problems.show");
            let b = row(b, "bind", "Shift-CTRL-F12", "shell.problems.show");
            let b = row(b, "bind", "ctrl-alt-s", "shell.safety.make_safe");
            let b = row(b, "bind", "ctrl-alt-s", "hbstudio.bench.safe");
            let b = row_in(
                b,
                "bind",
                "ctrl-shift-f12",
                "editor.toggle_comment",
                "Editor",
            );
            let b = row_in(b, "bind", "ctrl-shift-f12", "shell.zoom.in", "Settings");
            let b = row(b, "bind", "ctrl-shift-f12", "shell.safety.make_safe");
            let b = row_in(
                b,
                "bind",
                "ctrl-shift-f12",
                "shell.safety.make_safe",
                "Settings",
            );
            let b = row_in(
                b,
                "unbind",
                "ctrl-shift-f12",
                "shell.safety.make_safe",
                "Shell",
            );
            row(b, "unbind", "ctrl-shift-f12", "shell.problems.show")
        }
        "policy.keymap.toml" => {
            let b = row(version(b), "bind", "ctrl-alt-k", "hbstudio.bench.keep");
            let b = row(b, "bind", "a", "shell.problems.show");
            let b = row(b, "bind", "shift-a", "shell.problems.show");
            let b = row(b, "bind", "enter", "shell.problems.show");
            let b = row(b, "bind", "ctrl-k escape", "shell.problems.show");
            let b = row(b, "bind", "alt-f4", "shell.problems.show");
            let b = row_in(b, "bind", "ctrl-alt-r", "shell.problems.show", "Editor");
            let b = row_in(b, "bind", "ctrl-alt-r", "shell.problems.show", "Workspace");
            let b = row(b, "bind", "ctrl-alt-r", "shell.run.start");
            let b = row(b, "bind", "f8", "shell.zoom.in");
            let b = row_in(b, "bind", "shift-f7", "editor.find.next", "FindBar");
            let b = row(b, "unbind", "escape", "review.cancel_confirmation");
            row(b, "unbind", "ctrl-alt-r", "shell.problems.show")
        }
        "syntax.keymap.toml" => return None,
        "version2.keymap.toml" => row(
            b.pair("version", TreeItem::integer(2)),
            "bind",
            "ctrl-k ctrl-r",
            "shell.run.start",
        ),
        "version-text.keymap.toml" => b.pair("version", TreeItem::text("1")),
        "shape.keymap.toml" => version(b).pair("bind", TreeItem::text("ctrl-k")),
        "mixed.keymap.toml" => {
            let b = row(version(b), "bind", "ctrl-k ctrl-r", "shell.run.start");
            let b = row_in(b, "unbind", "ctrl-shift-m", "shell.problems.show", "Shell");
            row_in(b, "bind", "ctrl-alt-=", "shell.zoom.in", "Settings")
        }
        other => panic!("{other} is no key file of the folder"),
    };
    Some(built.finish())
}

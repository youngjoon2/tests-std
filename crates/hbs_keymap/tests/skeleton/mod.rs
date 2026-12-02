//! The skeletons of contract change KEY-C (`hbs_keymap.md` 11.2): each function that needs the
//! rules answers `NotInThisStage` until package KEY-N1 fills it and removes the variant. The
//! three functions of the effective table take a `Catalog`, which only `Catalog::new` builds,
//! so they cannot be reached before KEY-N1 either.

use hbs_keymap::{
    ActionDecl, ActionId, Catalog, CatalogError, DefaultDecl, KeyContext, KeyError, KeyPolicy,
    KeySequence, KeymapFileError, decode_keymap,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem};

fn id(text: &str) -> ActionId {
    match ActionId::new(text) {
        Some(id) => id,
        None => panic!("{text} is an action id"),
    }
}

/// The parser answers `NotInThisStage` for a good and for a bad key text. Catches a skeleton
/// that answers a sequence (or a real error) before the package that owns the grammar.
#[test]
fn the_key_parser_is_a_skeleton() {
    for text in ["ctrl-k ctrl-s", "ctrl-shift-f12", "win-a", ""] {
        assert_eq!(
            KeySequence::parse(text),
            Err(KeyError::NotInThisStage),
            "{text}"
        );
    }
}

/// The catalog answers `NotInThisStage`, also for declarations that break a rule (two actions
/// with one id). Catches a skeleton that builds a catalog unchecked.
#[test]
fn the_catalog_is_a_skeleton() {
    let start = ActionDecl {
        id: id("shell.run.start"),
        contexts: vec![KeyContext::Shell],
        policy: KeyPolicy::ConfirmationFollows,
        passes_composition: false,
        shows_key_of: None,
    };
    let defaults = vec![DefaultDecl {
        keys: "f4".into(),
        action: id("shell.run.start"),
        context: KeyContext::Shell,
        fixed: false,
    }];
    assert_eq!(
        Catalog::new(vec![start.clone()], defaults.clone()),
        Err(CatalogError::NotInThisStage)
    );
    assert_eq!(
        Catalog::new(vec![start.clone(), start], defaults),
        Err(CatalogError::NotInThisStage)
    );
}

/// The decoder answers `NotInThisStage` for the tree of `chord.keymap.toml`, built by hand.
/// Catches a skeleton that answers rows (or a file error) before KEY-N1.
#[test]
fn the_file_decoder_is_a_skeleton() {
    let text = include_str!("../../../../fixtures/s12/keymap/chord.keymap.toml");
    let tree = TreeBuilder::new("chord.keymap.toml", text)
        .pair("version", TreeItem::integer(1))
        .array_header(&["bind"])
        .pair("key", TreeItem::text("ctrl-k ctrl-r"))
        .pair("action", TreeItem::text("shell.run.start"))
        .finish();
    assert_eq!(
        decode_keymap(&tree, text),
        Err(KeymapFileError::NotInThisStage)
    );
}

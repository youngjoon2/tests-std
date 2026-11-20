//! The project file `hbstudio.toml` (`hbs_bench.md` 23), row by row: the pins of `[pack]` and
//! `[type]`, and each finding with its kind, layer and range. The reading of versions is
//! `tests/versions`.

use hbs_bench::{PackPin, Project, TypePin, Version, VersionReq, decode_project};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, type_name};
use hbs_schema::{Layer, Spanned};

use crate::support::{assert_findings, cut, error, nth, only, whole};

/// A key of type name form, bare or dot-qualified (quoted); a version requirement for a pack;
/// a major for a type; each table in key order.
#[test]
fn the_pins_decode_in_key_order() {
    let text = "schema = 1\n\n[pack]\ndemo = \"=0.1.0\"\n\"acme.relay8\" = \"^1.2\"\n\n[type]\nsupply = 1\n\"demo.fan\" = 4294967295\n";
    let tree = TreeBuilder::new("pins", text)
        .pair("schema", TreeItem::integer(1))
        .header(&["pack"])
        .pair("demo", TreeItem::text("=0.1.0"))
        .pair("\"acme.relay8\"", TreeItem::text("^1.2"))
        .header(&["type"])
        .pair("supply", TreeItem::integer(1))
        .pair("\"demo.fan\"", TreeItem::integer(4_294_967_295))
        .finish();
    let decoded = decode_project(&tree);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(
        decoded.value,
        Some(Project {
            packs: vec![
                PackPin {
                    id: type_name("demo"),
                    version: Spanned {
                        value: VersionReq::Exact(Version {
                            major: 0,
                            minor: 1,
                            patch: 0,
                        }),
                        range: only(text, "\"=0.1.0\""),
                    },
                },
                PackPin {
                    id: type_name("acme.relay8"),
                    version: Spanned {
                        value: VersionReq::Caret {
                            major: 1,
                            minor: Some(2),
                            patch: None,
                        },
                        range: only(text, "\"^1.2\""),
                    },
                },
            ],
            types: vec![
                TypePin {
                    name: type_name("supply"),
                    major: 1,
                },
                TypePin {
                    name: type_name("demo.fan"),
                    major: u32::MAX,
                },
            ],
        })
    );

    // A file with `schema` only pins nothing.
    let text = "schema = 1\n";
    let tree = TreeBuilder::new("nothing", text)
        .pair("schema", TreeItem::integer(1))
        .finish();
    assert_eq!(
        decode_project(&tree).value,
        Some(Project {
            packs: Vec::new(),
            types: Vec::new(),
        })
    );
}

/// A bare version is no requirement (29, item 16); a key that is no type name form is
/// `name-invalid`; a value of another kind `value-type`; a major outside `u32`
/// `value-out-of-range`; `schema` is required and is 1.
#[test]
fn the_pins_have_the_findings_of_their_form() {
    let text = "colour = 1\n\n[pack]\nbare = \"1.2.3\"\ntilde = \"~1\"\nnumber = 1\n\"acme..x\" = \"=1.0.0\"\n\n[type]\nbelow = -1\nabove = 4294967296\nword = \"1\"\n\"supply@1\" = 1\n";
    let tree = TreeBuilder::new("refused", text)
        .pair("colour", TreeItem::integer(1))
        .header(&["pack"])
        .pair("bare", TreeItem::text("1.2.3"))
        .pair("tilde", TreeItem::text("~1"))
        .pair("number", TreeItem::integer(1))
        .pair("\"acme..x\"", TreeItem::text("=1.0.0"))
        .header(&["type"])
        .pair("below", TreeItem::integer(-1))
        .pair("above", TreeItem::integer(4_294_967_296))
        .pair("word", TreeItem::text("1"))
        .pair("\"supply@1\"", TreeItem::integer(1))
        .finish();
    let decoded = decode_project(&tree);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, whole(text)),
            error("key-unknown", Layer::Structure, only(text, "colour")),
            error("version-invalid", Layer::Syntax, only(text, "\"1.2.3\"")),
            error("version-invalid", Layer::Syntax, only(text, "\"~1\"")),
            error("value-type", Layer::Structure, cut(nth(text, "1\n", 2), 1)),
            error("name-invalid", Layer::Syntax, only(text, "\"acme..x\"")),
            error("value-out-of-range", Layer::Structure, only(text, "-1")),
            error(
                "value-out-of-range",
                Layer::Structure,
                only(text, "4294967296"),
            ),
            error("value-type", Layer::Structure, only(text, "\"1\"")),
            error("name-invalid", Layer::Syntax, only(text, "\"supply@1\"")),
        ],
    );
}

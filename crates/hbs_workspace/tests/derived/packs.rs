//! The notes of the packs a document uses (27.32 item 1, OD-39): the packs of the types its
//! `uses` lines bind and of the pack group commands its `call` lines name, whose state is not
//! `Enabled` (a verified product pack `Product` is noted too since the contract change S3-CS,
//! `ux.md` 3: the strip shows `제품 자리(확인됨)` where it showed `제품 자리(미검증)`), in the
//! registry's pack order, each once; a pack the document does not use is not noted.

use gpui::TestAppContext;
use hbs_catalog::PackState;
use hbs_schema::fixtures::type_name;
use hbs_workspace::PackNote;

use super::{open, open_folder, published};
use crate::support::{Scratch, Services, demo_project, product_place};

/// In the demo project, whose pack `demo` is `NotEnabled` and whose std pack is `Product` (the
/// bytes of the product pack table, S3-CS): a document that uses a type of each has both notes
/// in the registry's order; one that calls the demo pack's group only, the demo note; one that
/// uses a std type only, the std note; one that uses no pack, none.
#[gpui::test]
fn the_packs_a_document_uses_are_noted_with_their_state(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-packs");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &demo, cx);
    let demo_note = PackNote {
        pack: type_name("demo"),
        state: PackState::NotEnabled,
    };
    let std_note = PackNote {
        pack: type_name("std"),
        state: PackState::Product,
    };
    let cases: [(&str, &str, Vec<PackNote>); 5] = [
        (
            "both.hbt",
            "uses demo.fan cooler\nuses supply main\nuses relay ign\ntest T\n  main.on\n",
            vec![demo_note.clone(), std_note.clone()],
        ),
        (
            "group.hbt",
            "test T\n  call demo.spin_up fan=cooler\n",
            vec![demo_note.clone()],
        ),
        (
            "std.hbt",
            "uses supply main\ntest T\n  main.on\n  main.off\n",
            vec![std_note],
        ),
        ("none.hbt", "test T\n  wait 1 s\n", Vec::new()),
        (
            "own group.hbt",
            "group settle\n  wait 1 s\ntest T\n  call settle\n",
            Vec::new(),
        ),
    ];
    for (name, text, expected) in cases {
        let path = scratch.write(&["demo", "tests", name], text.as_bytes());
        let id = open(&services, &path, cx);
        let analysis = published(&services, id, cx);
        assert_eq!(*analysis.pack_notes, expected[..], "{name}");
    }
    scratch.finish();
}

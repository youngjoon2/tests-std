//! Fix round 1, G2 and G3 (acceptance 2): `list_profiles` and `list_benches` are the files of the
//! status bar's pickers, each as the engine reads it: a profile's parents as the chain read gives
//! them (nearest first), a bench file's devices by name and driver. A file that cannot be read is
//! `unreadable` with the read's own words. Nothing of where a device is.
use super::{facts, hand, hand_raw, json_text, settled};
use crate::aic_p::{LIMITS, Setup, operated_as};
use gpui::TestAppContext;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The project's DUT profiles `board`, `child` (it extends `board`) and `bad` (it extends a
/// profile that is not there), and the bench file `desk3` of two devices: `list_profiles` gives
/// `board` without parents, `child` with `board`, and `bad` unreadable with the words of the
/// chain read of it (`read_profile_chain`); `list_benches` gives desk3's two devices by name and
/// driver, without the address the file holds. Catches parents left out or in another order, a
/// profile whose chain cannot be read listed with no parents, a reason that is not the read's, a
/// device type made up and an address given.
#[gpui::test]
async fn the_pickers_files_are_read_as_the_engine_reads_them(cx: &mut TestAppContext) {
    if supervised("aic_f::pickers::the_pickers_files_are_read_as_the_engine_reads_them") {
        return;
    }
    let child: &[u8] = b"schema = 1\nname = \"child\"\nextends = \"board\"\n";
    let bad: &[u8] = b"schema = 1\nname = \"bad\"\nextends = \"missing\"\n";
    let desk = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/s2/example/benches/desk3.bench.toml"),
    )
    .unwrap();
    let desk: String = String::from_utf8(desk).unwrap();
    // Two devices of the example's bench file (its other devices are other drivers' tables).
    let end = desk.find("\n[device.t32]").unwrap();
    let desk = desk[..end].to_owned() + "\n";
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-pickers",
            settings: b"language = 'ko'\n",
            script: None,
            extra: &[
                ("child.dut.toml", child),
                ("bad.dut.toml", bad),
                ("desk3.bench.toml", desk.as_bytes()),
            ],
            trust: None,
            open: true,
            packs: true,
        },
    )
    .await;
    o.send(&hand("c-profiles", &[]));
    let outcome = settled(&mut o, 1, false).await.unwrap();
    let shown = facts(&outcome);
    assert!(shown.contains(&hand("f-profile-board", &[])), "{shown}");
    assert!(shown.contains(&hand("f-profile-child", &[])), "{shown}");
    let bad_path = o.project.join("bad.dut.toml");
    let [en, ko] =
        hbs_schema::language::Language::ALL.map(|lang| match hbs_workspace::read_profile_chain_in(
            &bad_path,
            &[],
            lang,
        ) {
            Err(error) => error.message_in(lang).replace(
                &*o.project.join("missing.dut.toml").to_string_lossy(),
                "missing.dut.toml",
            ),
            Ok(_) => panic!("the chain of bad cannot be read"),
        });
    let expected = hand_raw(
        "f-profile-bad",
        &[("EN", &json_text(&en)), ("KO", &json_text(&ko))],
    );
    assert!(shown.contains(&expected), "{shown}");
    o.send(&hand("c-benches", &[]));
    let outcome = settled(&mut o, 2, false).await.unwrap();
    let shown = facts(&outcome);
    assert!(shown.contains(&hand("f-bench-desk", &[])), "{shown}");
    assert!(!shown.contains("192.0.2"), "no address: {shown}");
    o.finish();
}

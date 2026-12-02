//! The 「이 PC」 section's model (package LB-G, ADR 0057; `hbs_view_bench.md` "P2-C"): the
//! local layer beside a bench read over the page's text, edited key by key with range patches
//! and checked as the engine checks it, written only while its bytes are the ones read, and a
//! local layer that cannot be used shown with its cause and never written. The bench files are
//! the hand layers of `fixtures/s11/bench_layers/` in a scratch folder.

use super::*;
use std::fs;

const SHARED: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.toml");
const LOCAL: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.local.toml");
const REFUSED_DRIVER: &str =
    include_str!("../../../../fixtures/s11/bench_layers/refused/driver/desk3.bench.local.toml");

/// A scratch folder with the hand shared layer and, when given, a local layer beside it.
fn bench(prefix: &str, local: Option<&str>) -> (PathBuf, PathBuf) {
    let folder = hbs_testkit::scratch_dir(prefix);
    let bench = folder.join("desk3.bench.toml");
    fs::write(&bench, SHARED).unwrap_or_else(|e| panic!("{e}"));
    let beside = folder.join("desk3.bench.local.toml");
    if let Some(local) = local {
        fs::write(&beside, local).unwrap_or_else(|e| panic!("{e}"));
    }
    (bench, beside)
}

/// The row of `device`'s `key`.
fn row<'s>(section: &'s LocalSection, device: &str, key: LocalKey) -> &'s LocalRow {
    section
        .rows
        .iter()
        .find(|row| row.device.as_str() == device && row.key == key)
        .unwrap_or_else(|| panic!("no row {device} {key:?}"))
}

fn index(section: &LocalSection, device: &str, key: LocalKey) -> usize {
    section
        .rows
        .iter()
        .position(|row| row.device.as_str() == device && row.key == key)
        .unwrap_or_else(|| panic!("no row {device} {key:?}"))
}

/// Catches a value shown as the bench file's that the local layer wrote (or the other way
/// round), a key neither layer writes shown with a value or a layer, rows in another order,
/// and a present layer read as absent: every key of the hand layers against `layered.cases`.
#[test]
fn the_rows_are_the_hand_layers_values_with_the_layer_that_wrote_each() {
    let (path, beside) = bench("lbg-local-rows", Some(LOCAL));
    let section = LocalSection::read(&path, SHARED.as_bytes());
    assert_eq!(section.state, LocalLayerState::Present);
    assert_eq!(section.path.as_deref(), Some(beside.as_path()));
    assert!(section.editable());
    let shown: Vec<(&str, LocalKey, Option<&str>, Option<BenchLayer>)> = section
        .rows
        .iter()
        .map(|r| (r.device.as_str(), r.key, r.value.as_deref(), r.layer))
        .collect();
    use BenchLayer::{Local, Shared};
    use LocalKey::{Address, Expect, Settings, Unit};
    assert_eq!(
        shown,
        [
            ("psu1", Address, Some("tcp:192.0.2.10:5555"), Some(Local)),
            ("psu1", Unit, None, None),
            (
                "psu1",
                Expect,
                Some(r#"{ model = "DP832", serial = "EXAMPLE0101" }"#),
                Some(Local)
            ),
            ("psu1", Settings, None, None),
            (
                "relay1",
                Address,
                Some("serial:usb=FFFF:0001:EXAMPLE0001"),
                Some(Local)
            ),
            ("relay1", Unit, None, None),
            ("relay1", Expect, None, None),
            (
                "relay1",
                Settings,
                Some("{ baud = 19200, dtr = false, rts = false }"),
                Some(Local)
            ),
            ("t32", Address, Some("tcp:localhost:20000"), Some(Shared)),
            ("t32", Unit, None, None),
            ("t32", Expect, None, None),
            ("t32", Settings, None, None),
            ("con1", Address, None, None),
            ("con1", Unit, None, None),
            ("con1", Expect, None, None),
            ("con1", Settings, None, None),
        ]
    );
    // Without the local layer every value is the bench file's, and the section says it is
    // absent.
    let (path, _) = bench("lbg-local-absent", None);
    let absent = LocalSection::read(&path, SHARED.as_bytes());
    assert_eq!(absent.state, LocalLayerState::Absent);
    assert_eq!(
        row(&absent, "psu1", Expect).value.as_deref(),
        Some(r#"{ model = "DP832" }"#)
    );
    assert_eq!(row(&absent, "psu1", Expect).layer, Some(Shared));
    assert_eq!(
        row(&absent, "relay1", Settings).value.as_deref(),
        Some("{ baud = 9600, dtr = false, rts = false }")
    );
    assert_eq!(row(&absent, "relay1", Settings).layer, Some(Shared));
    assert_eq!(row(&absent, "psu1", Address).value, None);
    assert_eq!(row(&absent, "psu1", Address).layer, None);
}

/// Catches a first edit that writes nothing, writes the shared file, makes a local layer the
/// engine refuses (no `schema` or `bench`), or does not create the file; and a write that
/// replaces a file which appeared after the read. The new file's bytes are the hand bytes.
#[test]
fn a_first_edit_makes_the_local_layer_beside_the_bench() {
    let (path, beside) = bench("lbg-local-create", None);
    let section = LocalSection::read(&path, SHARED.as_bytes());
    let at = index(&section, "psu1", LocalKey::Address);
    let lang = Language::Korean;
    // An empty input on an absent layer changes nothing.
    assert_eq!(section.edit(at, "  ", lang), Ok(None));
    let bytes = section
        .edit(at, "tcp:192.0.2.11:5555", lang)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&bytes),
        "schema = 1\nbench = \"desk3\"\n\n[device.psu1]\naddress = \"tcp:192.0.2.11:5555\"\n"
    );
    assert!(!beside.exists(), "an edit writes nothing");
    section
        .write(&bytes, lang)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(fs::read(&beside).unwrap_or_else(|e| panic!("{e}")), bytes);
    assert_eq!(fs::read_to_string(&path).unwrap_or_default(), SHARED);
    let again = LocalSection::read(&path, SHARED.as_bytes());
    assert_eq!(again.state, LocalLayerState::Present);
    let address = row(&again, "psu1", LocalKey::Address);
    assert_eq!(address.value.as_deref(), Some("tcp:192.0.2.11:5555"));
    assert_eq!(address.layer, Some(BenchLayer::Local));
    // The section read while the file was absent does not replace a file that appeared.
    let stale = section.write(b"schema = 1\nbench = \"desk3\"\n", lang);
    assert!(stale.is_err(), "{stale:?}");
    assert_eq!(fs::read(&beside).unwrap_or_else(|e| panic!("{e}")), bytes);
}

/// Catches an edit that rewrites the file (a comment or another key lost, the order changed),
/// a set that inserts a second key, a cleared key left in the file, a table typed as text, a
/// device's table appended twice, and an edit written over bytes that changed on disk.
#[test]
fn an_edit_changes_only_its_key_and_a_write_needs_the_bytes_read() {
    let commented = format!("# This PC only\n{LOCAL}# end\n");
    let (path, beside) = bench("lbg-local-edit", Some(&commented));
    let lang = Language::English;
    let section = LocalSection::read(&path, SHARED.as_bytes());
    // Set a key that is there: its value only.
    let edited = section
        .edit(
            index(&section, "psu1", LocalKey::Address),
            "tcp:192.0.2.12:5025",
            lang,
        )
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&edited),
        commented.replace("tcp:192.0.2.10:5555", "tcp:192.0.2.12:5025")
    );
    // A table typed: the one inline table, its comment dropped.
    let expect = section
        .edit(
            index(&section, "psu1", LocalKey::Expect),
            r#"{ serial = "EXAMPLE0202" } # mine"#,
            lang,
        )
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&expect),
        commented.replace(
            r#"{ model = "DP832", serial = "EXAMPLE0101" }"#,
            r#"{ serial = "EXAMPLE0202" }"#
        )
    );
    // A key the device's table does not have: one new line after its last pair.
    let unit = section
        .edit(index(&section, "relay1", LocalKey::Unit), "3", lang)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&unit),
        commented.replace(
            "settings = { baud = 19200, dtr = false, rts = false }\n",
            "settings = { baud = 19200, dtr = false, rts = false }\nunit = 3\n"
        )
    );
    // A device without a table here: a new table at the end.
    let t32 = section
        .edit(
            index(&section, "t32", LocalKey::Address),
            "tcp:127.0.0.1:20000",
            lang,
        )
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&t32),
        format!("{commented}[device.t32]\naddress = \"tcp:127.0.0.1:20000\"\n")
    );
    // An empty input removes the key's line; a key the layer does not write changes nothing.
    let cleared = section
        .edit(index(&section, "relay1", LocalKey::Settings), "", lang)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an edit"));
    assert_eq!(
        String::from_utf8_lossy(&cleared),
        commented.replace(
            "settings = { baud = 19200, dtr = false, rts = false }\n",
            ""
        )
    );
    assert_eq!(
        section.edit(index(&section, "con1", LocalKey::Unit), "", lang),
        Ok(None)
    );
    // Nothing was written by the edits; the write replaces the bytes read.
    assert_eq!(fs::read_to_string(&beside).unwrap_or_default(), commented);
    section
        .write(&edited, lang)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(fs::read(&beside).unwrap_or_default(), edited);
    // The section still holds the bytes before that write: a second write is changed on disk.
    let again = section.write(&unit, lang);
    assert!(again.is_err(), "{again:?}");
    assert_eq!(fs::read(&beside).unwrap_or_default(), edited);
}

/// Catches an edit the engine would refuse written anyway: an address of no transport, a unit
/// that is no integer, a value typed as a table that is not one, and a key the shared layer has
/// beside the table (two values). Nothing is written.
#[test]
fn an_edit_the_engine_would_refuse_is_refused_and_writes_nothing() {
    let (path, beside) = bench("lbg-local-refuse", Some(LOCAL));
    let lang = Language::Korean;
    let section = LocalSection::read(&path, SHARED.as_bytes());
    let address = section.edit(index(&section, "psu1", LocalKey::Address), "nowhere", lang);
    assert!(
        address
            .as_ref()
            .is_err_and(|e| e.starts_with("벤치 로컬 층 · ") && e.contains("address-invalid")),
        "{address:?}"
    );
    let unit = section.edit(index(&section, "psu1", LocalKey::Unit), "three", lang);
    assert_eq!(unit, Err("정수 필요".into()));
    let expect = section.edit(index(&section, "psu1", LocalKey::Expect), "\"DP832\"", lang);
    assert_eq!(
        expect,
        Err("인라인 표 하나 필요: { key = \"value\" }".into())
    );
    let two = section.edit(
        index(&section, "psu1", LocalKey::Expect),
        "{ model = \"X\" }\nmore = 1",
        lang,
    );
    assert!(two.is_err(), "{two:?}");
    assert_eq!(fs::read_to_string(&beside).unwrap_or_default(), LOCAL);
}

/// Catches a broken local layer shown as absent or as the bench file's values, edited, or
/// written over: a layer that writes a key of the shared layer (its cause names the local layer
/// and the finding), a folder at the layer's place, and a bench file of another name.
#[test]
fn a_broken_local_layer_is_shown_with_its_cause_and_left_as_it_is() {
    let (path, beside) = bench("lbg-local-broken", Some(REFUSED_DRIVER));
    let lang = Language::Korean;
    let section = LocalSection::read(&path, SHARED.as_bytes());
    let LocalLayerState::Unavailable(why) = &section.state else {
        panic!("{:?}", section.state)
    };
    assert!(
        why.korean.starts_with("벤치 로컬 층 · ") && why.korean.contains("local-key-not-allowed"),
        "{why:?}"
    );
    assert!(why.english.starts_with("Local bench layer · "), "{why:?}");
    assert!(section.rows.is_empty() && !section.editable());
    let edit = section.edit(0, "tcp:192.0.2.13:5555", lang);
    assert!(
        edit.as_ref().is_err_and(|e| e.starts_with("쓸 수 없음(")),
        "{edit:?}"
    );
    let write = section.write(b"schema = 1\nbench = \"desk3\"\n", lang);
    assert!(write.is_err(), "{write:?}");
    assert_eq!(
        fs::read_to_string(&beside).unwrap_or_default(),
        REFUSED_DRIVER
    );
    // A folder at the local layer's place cannot be read: unavailable, not absent.
    let (path, beside) = bench("lbg-local-folder", None);
    fs::create_dir(&beside).unwrap_or_else(|e| panic!("{e}"));
    let folder = LocalSection::read(&path, SHARED.as_bytes());
    assert!(
        matches!(&folder.state, LocalLayerState::Unavailable(why) if why.korean.starts_with("벤치 로컬 층 · ")),
        "{:?}",
        folder.state
    );
    // A bench file of another name has no local layer.
    let other = path.with_file_name("desk3.toml");
    fs::write(&other, SHARED).unwrap_or_else(|e| panic!("{e}"));
    let named = LocalSection::read(&other, SHARED.as_bytes());
    assert_eq!(named.path, None);
    assert!(
        matches!(&named.state, LocalLayerState::Unavailable(why) if why.korean.contains("<이름>.bench.toml")),
        "{:?}",
        named.state
    );
}

/// Package LB-G (ADR 0057): the saved files of an inspection carry the local layer read beside
/// the bench, by its path and the digest of its bytes, and none when the folder has none; a
/// local layer that is there and cannot be read stops the inspection with its cause after
/// `벤치 로컬 층`, never an inspection of the shared layer alone. Catches the local layer left
/// out (the engine then refuses the bench), read from another place, sent with another digest,
/// and an unreadable layer taken as absent.
#[test]
fn the_inspection_reads_the_local_layer_beside_the_bench() {
    let board = |path: &Path| {
        let dut = path.with_file_name("board.dut.toml");
        fs::write(
            &dut,
            include_str!("../../../../templates/welcome/board.dut.toml"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        fs::write(
            path.with_file_name("board.sim.toml"),
            include_str!("../../../../templates/welcome/board.sim.toml"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        dut
    };
    let (path, beside) = bench("lbg-local-files", Some(LOCAL));
    let saved = crate::saved_bench_files(&path, &board(&path)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(saved.bench.path.as_ref(), path.as_path());
    assert_eq!(saved.bench.digest, hbs_files::digest(SHARED.as_bytes()));
    let local = saved
        .bench_local
        .unwrap_or_else(|| panic!("the local layer"));
    assert_eq!(local.path.as_ref(), beside.as_path());
    assert_eq!(local.digest, hbs_files::digest(LOCAL.as_bytes()));
    assert_eq!(saved.chain.len(), 1);
    let (path, _) = bench("lbg-local-files-none", None);
    let saved = crate::saved_bench_files(&path, &board(&path)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(saved.bench_local, None);
    let (path, beside) = bench("lbg-local-files-folder", None);
    fs::create_dir(&beside).unwrap_or_else(|e| panic!("{e}"));
    match crate::saved_bench_files(&path, &board(&path)) {
        Err(
            error @ crate::BenchFilesError::Bench(hbs_files::bench_layers::BenchLayerError::Local(
                _,
            )),
        ) => {
            let words = error.message_in(Language::Korean);
            assert!(words.starts_with("벤치 로컬 층 · "), "{words}");
            assert!(words.contains(&beside.display().to_string()), "{words}");
        }
        other => panic!("{other:?}"),
    }
}

/// Package LB-G (ADR 0057): the bench panel's declarations are the bench both layers make with
/// the layer of each value, and a local layer that cannot be read, decoded or layered is the
/// error after `벤치 로컬 층`: its values are never shown as the bench file's. Catches the local
/// layer not read, its values given the shared layer, and a refused layer shown as absent.
#[test]
fn the_saved_declaration_is_the_layered_bench() {
    let (path, _) = bench("lbg-local-declared", Some(LOCAL));
    let layered = crate::saved_bench_declaration(&path).unwrap_or_else(|e| panic!("{e:?}"));
    let psu = layered
        .bench
        .devices
        .iter()
        .position(|d| d.name.as_str() == "psu1")
        .unwrap_or_else(|| panic!("psu1"));
    assert_eq!(layered.layers[psu].address, Some(BenchLayer::Local));
    assert_eq!(layered.layers[psu].expect, Some(BenchLayer::Local));
    assert_eq!(
        layered.bench.devices[psu]
            .address
            .as_ref()
            .map(|a| a.value.rest.as_str()),
        Some("192.0.2.10:5555")
    );
    let (path, _) = bench("lbg-local-declared-none", None);
    let shared = crate::saved_bench_declaration(&path).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(shared.bench.devices[psu].address, None);
    assert_eq!(shared.layers[psu].expect, Some(BenchLayer::Shared));
    let (path, _) = bench("lbg-local-declared-broken", Some(REFUSED_DRIVER));
    match crate::saved_bench_declaration(&path) {
        Err(why) => assert!(
            why.korean.starts_with("벤치 로컬 층 · ")
                && why.korean.contains("local-key-not-allowed"),
            "{why:?}"
        ),
        Ok(layered) => panic!("{layered:?}"),
    }
}

/// Package LB-G: the documents service's safety lock (FR-UXA-2) holds a bench's local layer as
/// it holds the bench file: while locked, an edit and a save of a `.bench.local.toml` document
/// are refused and nothing changes; unlocked, the edit goes through. Catches a local layer whose
/// address or identity clue can be changed from its source tab while the bench is armed.
#[gpui::test]
fn a_local_layer_document_is_read_only_while_the_safety_fields_are(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext;
    let (_, beside) = bench("lbg-local-lock", Some(LOCAL));
    let documents = cx.new(crate::Documents::new);
    documents
        .update(cx, |d, cx| d.open(&beside, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    cx.run_until_parked();
    let id = documents.read_with(cx, |d, _| d.ids()[0]);
    documents.update(cx, |d, cx| {
        let base = d
            .snapshot(id)
            .map(|s| s.revision)
            .unwrap_or_else(|| panic!("the local layer's document"));
        d.set_safety_locked(true);
        assert_eq!(
            d.move_lines(id, base, 0..1, 1, cx).map(|_| ()),
            Err(crate::EditFailure::SafetyLocked)
        );
        assert_eq!(
            d.save(id, cx).map(|_| ()),
            Err(crate::SaveError::SafetyLocked)
        );
        assert!(
            d.snapshot(id)
                .is_some_and(|s| !s.dirty && s.revision == base)
        );
        d.set_safety_locked(false);
        assert!(d.move_lines(id, base, 0..1, 1, cx).is_ok());
    });
}

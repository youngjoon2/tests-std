//! Package CSVD-G: the CSV draft import in the app (ADR 0056). The draft read of a CSV file and
//! its words, the `unconverted` lines an analysis publishes with their fix, the run that a
//! draft refuses, converting a line again after the pack's map changed, and the pack's map as
//! the pack manager says it. No `hbs.exe` is started.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_text::{ByteRange, LineId};
use hbs_workspace::scenario_file::{self, FileError};
use hbs_workspace::{
    CheckLayer, EditMerge, FixState, Language, ReconvertRefusal, RegistryState, RunInputsReason,
    RunInputsState, UnconvertedReason,
};

use crate::derived::{open, open_folder, published, text_of};
use crate::support::{Scratch, Services, example_project, product_place};

const STRICT_CSV: &str = include_str!("../../../../fixtures/s7/csv/draft/strict.csv");
const STRICT_HBT: &str = include_str!("../../../../fixtures/s7/csv/draft/strict.hbt");
const UNRESOLVED_CSV: &str = include_str!("../../../../fixtures/s7/csv/draft/unresolved.csv");
const UNRESOLVED_HBT: &str = include_str!("../../../../fixtures/s7/csv/draft/unresolved.hbt");
const PULSE_TYPE: &str = include_str!("../../../../fixtures/s7/csv/pulse.type.toml");

/// The pack `example` of the product place: the type `example.pulse@1` and a CSV map.
const PACK: &str = "id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"pulse.type.toml\", \"csv-map.toml\"]\n\n[[type]]\nfile = \"pulse.type.toml\"\n";
/// The map before: `Send` only.
const MAP_SEND: &str = "version = 1\n\n[[command]]\nnames = [\"Send\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n";
/// The map after: `Ping` too.
const MAP_PING: &str = "version = 1\n\n[[command]]\nnames = [\"Send\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n\n[[command]]\nnames = [\"Ping\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n";

/// A draft as the import writes it, by hand: a wait that converted, then two rows that did not,
/// then a `hold` line.
const DRAFT: &str = "test 1\n  step 1\n    wait 5 ms\n  step 2\n    unconverted unresolved '1,2,Ping,,0,핑'\n  step 3\n    unconverted unresolved '1,3,Mystery,a=1,0,it''s'\n  unconverted hold 'input.write'\n";

/// The slips: a draft read that writes other bytes than the strict conversion for a CSV that
/// converts, counts that are not by reason, a summary that names no reason or the wrong count,
/// a CSV with a form error that gets a draft, a `.hbt` source taken as a draft.
#[test]
fn a_csv_is_read_as_a_draft_with_its_counts_and_its_words() {
    let registry = hbs_catalog::fixtures::registry_csv_draft();
    let scratch = Scratch::new("csv-draft-read");
    let strict = scratch.write(&["strict.csv"], STRICT_CSV.as_bytes());
    let draft = scenario_file::read_draft(&strict, Some(&registry)).unwrap();
    assert_eq!(draft.text, STRICT_HBT);
    let (bytes, converted) =
        scenario_file::read(&strict, scenario_file::Format::Hbt, Some(&registry)).unwrap();
    assert!(converted);
    assert_eq!(draft.text.as_bytes(), bytes.as_slice());
    assert_eq!((draft.converted, draft.unconverted_lines()), (6, 0));
    let path = Path::new("D:\\example\\strict.hbt");
    assert_eq!(
        scenario_file::draft_summary(&draft, path, Language::English),
        "Draft (0 unconverted lines) · D:\\example\\strict.hbt · rows converted 6"
    );

    let unresolved = scratch.write(&["unresolved.csv"], UNRESOLVED_CSV.as_bytes());
    let draft = scenario_file::read_draft(&unresolved, Some(&registry)).unwrap();
    assert_eq!(draft.text, UNRESOLVED_HBT);
    assert_eq!(draft.unconverted, vec![(UnconvertedReason::Unresolved, 1)]);
    let path = Path::new("D:\\example\\unresolved.hbt");
    assert_eq!(
        scenario_file::draft_summary(&draft, path, Language::English),
        "Draft (1 unconverted lines) · D:\\example\\unresolved.hbt · rows converted 1 · Unresolved 1"
    );
    assert_eq!(
        scenario_file::draft_summary(&draft, path, Language::Korean),
        "초안(변환 안 된 줄 1) · D:\\example\\unresolved.hbt · 바뀐 행 1 · 풀리지 않음 1"
    );

    // A row that does not read has no draft: the strict refusal.
    let broken = scratch.write(
        &["broken.csv"],
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,\"open,0,\n",
    );
    assert!(matches!(
        scenario_file::read_draft(&broken, Some(&registry)),
        Err(FileError::Conversion(_))
    ));
    // Only a CSV test file has a draft; no registry is the registry's refusal.
    let hbt = scratch.write(&["x.hbt"], b"test X\n");
    assert!(matches!(
        scenario_file::read_draft(&hbt, Some(&registry)),
        Err(FileError::Format)
    ));
    assert!(matches!(
        scenario_file::read_draft(&unresolved, None),
        Err(FileError::Registry)
    ));
    scratch.finish();
}

/// A pack's map as the test reads it: the pack, its commands, its outer types with their pack.
type MapSaid<'a> = (&'a str, usize, Vec<(String, Option<&'a str>)>);

/// Writes the pack `example` with the map `map` into the product place `packs`.
fn write_pack(packs: &Path, map: &str) {
    let folder = packs.join("example");
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    for (name, text) in [
        ("pack.toml", PACK),
        ("pulse.type.toml", PULSE_TYPE),
        ("csv-map.toml", map),
    ] {
        std::fs::write(folder.join(name), text).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

/// The id of the line `number` (1-based) of `text`.
fn line_id(text: &hbs_text::TextDocument, number: usize) -> LineId {
    text.lines()[number - 1].id
}

/// The slips: an `unconverted` line not published, published with the `.hbt` spelling instead of
/// its row or with another reason; its finding without the fix of converting it again, or a
/// `hold` line offered one; a draft whose run inputs are ready (it would run); converting again
/// with the map of before (a stale registry), changing other bytes than the slot's line and the
/// `uses` line, or changing the text when the row still does not convert.
#[gpui::test]
fn a_drafts_lines_are_published_with_their_fix_and_refuse_its_run(cx: &mut TestAppContext) {
    let scratch = Scratch::new("csv-draft-analysis");
    let example = example_project(&scratch);
    let packs = product_place(&scratch);
    write_pack(&packs, MAP_SEND);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let path = example.join("tests/draft.hbt");
    std::fs::write(&path, DRAFT).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let analysis = published(&services, id, cx);
    let lines: Vec<(LineId, UnconvertedReason, &str)> = analysis
        .unconverted
        .iter()
        .map(|line| (line.line, line.reason, &*line.original))
        .collect();
    assert_eq!(
        lines,
        [
            (
                line_id(&text, 5),
                UnconvertedReason::Unresolved,
                "1,2,Ping,,0,핑"
            ),
            (
                line_id(&text, 7),
                UnconvertedReason::Unresolved,
                "1,3,Mystery,a=1,0,it's"
            ),
            (line_id(&text, 8), UnconvertedReason::Hold, "input.write"),
        ]
    );
    assert_eq!(
        analysis.unconverted[0].label(Language::Korean),
        "변환 안 된 줄(풀리지 않음) · 1,2,Ping,,0,핑"
    );
    assert_eq!(
        analysis.unconverted[2].label(Language::English),
        "Unconverted line (Holding not released) · input.write"
    );
    // Each line is `unconverted-line` on its node range; a row line's fix converts it again.
    let fixes: Vec<(ByteRange, &FixState)> = analysis
        .findings
        .iter()
        .filter(|f| f.diagnostic.kind.0 == "unconverted-line")
        .map(|f| {
            assert_eq!(f.layer, CheckLayer::Registry);
            (f.diagnostic.range, &f.fix)
        })
        .collect();
    assert_eq!(
        fixes,
        [
            (
                analysis.unconverted[0].range,
                &FixState::ConvertAgain(line_id(&text, 5))
            ),
            (
                analysis.unconverted[1].range,
                &FixState::ConvertAgain(line_id(&text, 7))
            ),
            (analysis.unconverted[2].range, &FixState::NoFixFunction),
        ]
    );
    // The draft runs on no target, saved or not.
    let inputs = services
        .analysis
        .read_with(cx, |analysis, _| analysis.run_inputs(id));
    assert_eq!(
        inputs,
        RunInputsState::Unavailable(RunInputsReason::Draft {
            path: Arc::from(path.as_path()),
            lines: 3,
        })
    );

    // With the map of before, the row still does not convert: its reason and its row.
    let reconvert = |line: LineId, cx: &mut TestAppContext| {
        let answer = Rc::new(RefCell::new(None));
        let put = Rc::clone(&answer);
        cx.update(|cx| {
            let task = services.analysis.read(cx).reconvert(id, line, cx).unwrap();
            cx.spawn(async move |_| *put.borrow_mut() = Some(task.await))
                .detach();
        });
        cx.run_until_parked();
        answer.borrow_mut().take().unwrap()
    };
    let answer = reconvert(line_id(&text, 5), cx);
    let Err(ReconvertRefusal::Refused(refusals)) = &answer.answer else {
        panic!("{answer:?}")
    };
    assert_eq!(
        hbs_workspace::reconvert_refusal_text(
            &ReconvertRefusal::Refused(refusals.clone()),
            Language::English
        ),
        "5 · Cannot convert (Unresolved: Ping) · 1,2,Ping,,0,핑"
    );
    assert_eq!(
        reconvert(line_id(&text, 8), cx).answer,
        Err(ReconvertRefusal::Hold)
    );
    assert_eq!(
        reconvert(line_id(&text, 3), cx).answer,
        Err(ReconvertRefusal::NotUnconverted)
    );

    // The pack's map names `Ping` now: the slot's line and a `uses` line change, nothing else.
    write_pack(&packs, MAP_PING);
    services
        .registries
        .update(cx, |registries, cx| registries.reload(cx));
    cx.run_until_parked();
    let answer = reconvert(line_id(&text, 5), cx);
    let Ok(reconverted) = &answer.answer else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (reconverted.rows, reconverted.uses, reconverted.holds),
        (1, 1, 0)
    );
    services
        .documents
        .update(cx, |documents, cx| {
            documents.edit(
                id,
                answer.revision,
                &reconverted.patches,
                EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(
        text_of(&services, id, cx).as_bytes(),
        "uses example.pulse input\ntest 1\n  step 1\n    wait 5 ms\n  step 2\n    # 핑\n    input.write\n  step 3\n    unconverted unresolved '1,3,Mystery,a=1,0,it''s'\n  unconverted hold 'input.write'\n"
            .as_bytes()
    );
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.unconverted.len(), 2);
    scratch.finish();
}

/// The slips: a pack's map not said, said with the count of the registry's entries (an entry the
/// registry leaves out is still one of the map), a type of its own pack named as outer, an outer
/// type without the pack that gives it.
#[gpui::test]
fn a_packs_map_is_said_with_its_commands_and_its_outer_types(cx: &mut TestAppContext) {
    let scratch = Scratch::new("csv-draft-maps");
    let packs = product_place(&scratch);
    let outer = format!(
        "{MAP_SEND}\n[[command]]\nnames = [\"Volt\"]\nkind = \"action\"\ntype = \"supply@1\"\nmember = \"on\"\nrole = \"fixed:main\"\nparams = {{}}\n"
    );
    write_pack(&packs, &outer);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let state = services.registries.read_with(cx, |r, _| r.state());
    let RegistryState::Ready(ready) = state.as_ref() else {
        panic!("{state:?}")
    };
    let maps: Vec<MapSaid<'_>> = ready
        .csv_maps()
        .iter()
        .map(|map| {
            (
                map.pack.as_str(),
                map.commands,
                map.outer_types
                    .iter()
                    .map(|(id, by)| (id.to_string(), by.as_ref().map(|p| p.as_str())))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        maps,
        [
            ("example", 2, vec![("supply@1".to_owned(), Some("std"))]),
            ("std", 1, vec![]),
        ]
    );
    scratch.finish();
}

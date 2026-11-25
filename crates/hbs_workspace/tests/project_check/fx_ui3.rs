//! Package FX-UI3 (FR judgment 96 on the FX-PRJ requests 1 and 3): the project check leaves out
//! the `.hbt` files a declaration says are no test files of their own, a DUT profile's procedure
//! file and a pack's group command file, and says how many and why; a name alone leaves nothing
//! out. Before a check is asked, the check says why it would not start, the reason the palette
//! shows the command off with.

use super::*;

/// A pack developer's folder: the project place of the regression project, opened by itself.
/// Its pack `lab` declares three group command files; each is left out as such, and nothing
/// else is a test file there. Catches the pack's command files checked as test files (the check
/// of before FX-UI3: three files of findings a `group` file has alone) and a file left out for
/// another reason.
#[gpui::test]
fn the_group_command_files_a_pack_declares_are_left_out(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-pack-groups");
    let project = multi_profile(&scratch);
    let packs = project.join(".hbstudio").join("packs");
    let services = services(&scratch, &packs, cx);
    let check_entity = check_of(&services, cx);
    assert_eq!(check(&check_entity, cx), Ok(()));
    let made = report(&check_entity, cx);
    assert_eq!(*made.folder, *project);
    assert!(made.files.is_empty(), "{:#?}", made.files);
    let mut left_out: Vec<(String, NotOnItsOwn)> = made
        .left_out
        .iter()
        .map(|file| (relative(&project, &file.path), file.why))
        .collect();
    left_out.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        left_out,
        ["charge", "check", "toggle"].map(|name| (
            format!(".hbstudio/packs/lab/commands/{name}.hbt"),
            NotOnItsOwn::PackGroupFile
        ))
    );
    scratch.finish();
}

/// The declaration, not the name: a file named like a procedure file that no profile declares is
/// checked as a test file, and one a profile declares under another name is left out. Catches a
/// rule made from the name (`*.proc.hbt`) in either direction.
#[gpui::test]
fn a_file_is_left_out_by_a_declaration_and_never_by_its_name(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-by-declaration");
    let project = multi_profile(&scratch);
    scratch.write(
        &["project", "tests", "spare.proc.hbt"],
        b"test Spare\n  wait 1 ms\n",
    );
    scratch.write(
        &["project", "duts", "plain.dut.toml"],
        b"schema = 1\nname = \"plain\"\nextends = \"nova_base\"\nprocedures = \"steps.hbt\"\n",
    );
    scratch.write(
        &["project", "duts", "steps.hbt"],
        b"group warm\n  wait 1 ms\n",
    );
    let services = services(&scratch, &project, cx);
    let check_entity = check_of(&services, cx);
    assert_eq!(check(&check_entity, cx), Ok(()));
    let made = report(&check_entity, cx);
    let checked: Vec<String> = made
        .files
        .iter()
        .map(|file| relative(&project, &file.path))
        .collect();
    assert!(
        checked.contains(&"tests/spare.proc.hbt".to_owned()),
        "{checked:#?}"
    );
    assert!(
        !checked.contains(&"duts/steps.hbt".to_owned()),
        "{checked:#?}"
    );
    assert!(
        made.left_out.iter().any(|file| {
            relative(&project, &file.path) == "duts/steps.hbt"
                && file.why == NotOnItsOwn::ProcedureFile
        }),
        "{:#?}",
        made.left_out
    );
    scratch.finish();
}

/// FX-PRJ request 1: what the check would refuse now, asked before it is run: no folder, a scan
/// that runs, then nothing once the folder is scanned; the same answer `check` gives. Catches a
/// command shown on while the check would refuse (before FX-UI3 the palette had no way to ask).
#[gpui::test]
fn the_check_says_why_it_would_not_start_before_it_is_asked(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-would-refuse");
    let folder = scratch.root().join("folder");
    scratch.write(&["folder", "tests", "a.hbt"], b"test A\n  wait 1 ms\n");
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    let check_entity = check_of(&services, cx);
    let would = |cx: &mut TestAppContext| check_entity.read_with(cx, |check, cx| check.refusal(cx));
    assert_eq!(would(cx), Some(ProjectCheckRefusal::NoFolder));
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(&folder, cx));
    assert_eq!(opened, Ok(()));
    assert_eq!(would(cx), Some(ProjectCheckRefusal::Scanning));
    cx.run_until_parked();
    assert_eq!(would(cx), None);
    assert_eq!(check(&check_entity, cx), Ok(()));
    scratch.finish();
}

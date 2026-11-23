#![cfg(test)]
use crate::support::{Scratch, Services, demo_project, product_place};
use gpui::TestAppContext;
use hbs_workspace::{ProjectFileProblem, ProjectFileState, RegistryReady, RegistryState};
use std::{fs, path::Path, sync::Arc};

fn ready(services: &Services, cx: &TestAppContext) -> RegistryReady {
    let state = services.registries.read_with(cx, |r, _| r.state());
    match state.as_ref() {
        RegistryState::Ready(ready) => ready.clone(),
        other => panic!("{other:?}"),
    }
}
fn plan(services: &Services, path: &Path, cx: &mut TestAppContext) -> Arc<hbs_plan::Plan> {
    services
        .documents
        .update(cx, |d, cx| d.open(path, cx))
        .unwrap_or_else(|error| panic!("opening test: {error:?}"));
    cx.run_until_parked();
    let id = services
        .documents
        .read_with(cx, |d, _| {
            d.ids()
                .into_iter()
                .find(|id| d.snapshot(*id).is_some_and(|s| s.path.as_ref() == path))
        })
        .unwrap_or_else(|| panic!("opened test missing"));
    services
        .analysis
        .read_with(cx, |a, _| a.snapshot(id))
        .unwrap_or_else(|| panic!("analysis missing"))
        .plan
        .clone()
        .unwrap_or_else(|| panic!("test has no plan"))
}
#[gpui::test]
fn the_plan_includes_only_reached_pack_files_and_shares_files_of_two_commands(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("workspace-reached");
    let product = product_place(&scratch);
    let demo = demo_project(&scratch);
    let pack = demo.join(".hbstudio/packs/demo");
    let manifest = pack.join("pack.toml");
    let commands = pack.join("commands/fan.hbt");
    let unused = pack.join("commands/unused.hbt");
    let original = fs::read_to_string(&manifest).unwrap_or_else(|error| panic!("{error:?}"));
    let more = original.replace(
        "\"commands/fan.hbt\"]",
        "\"commands/fan.hbt\", \"commands/unused.hbt\"]",
    ) + "\n[[command]]\nid = \"demo.spin_down@1\"\nfile = \"commands/fan.hbt\"\n\n[[command]]\nid = \"demo.unused@1\"\nfile = \"commands/unused.hbt\"\n";
    fs::write(manifest, more).unwrap_or_else(|error| panic!("{error:?}"));
    let group = fs::read_to_string(&commands).unwrap_or_else(|error| panic!("{error:?}"))
        + "\ngroup spin_down\n  param fan demo.fan\n  fan.stop\n";
    fs::write(&commands, group).unwrap_or_else(|error| panic!("{error:?}"));
    fs::write(&unused, "group unused\n  wait 1 ms\n").unwrap_or_else(|error| panic!("{error:?}"));
    let no = demo.join("tests/wait.hbt");
    fs::write(&no, "test Example\n  wait 1 ms\n").unwrap_or_else(|error| panic!("{error:?}"));
    let both = demo.join("tests/pair.hbt");
    fs::write(&both,"uses demo.fan cooler\ntest Example\n  call demo.spin_up fan=cooler speed=1200rpm\n  call demo.spin_down fan=cooler\n").unwrap_or_else(|error|panic!("{error:?}"));
    let services = Services::new(&product, cx);
    services
        .project
        .update(cx, |p, cx| p.open_folder(&demo, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    services.context.update(cx, |c, cx| {
        c.set(
            Some(demo.join("duts/rig_a.dut.toml").into()),
            None,
            None,
            cx,
        )
    });
    cx.run_until_parked();
    let ready = ready(&services, cx);
    assert_eq!(ready.pack_groups().len(), 3);
    assert!(ready.group_problem().is_none());
    let called =
        hbs_files::digest(&fs::read(&commands).unwrap_or_else(|error| panic!("{error:?}")));
    let other = hbs_files::digest(&fs::read(&unused).unwrap_or_else(|error| panic!("{error:?}")));
    let isolated = plan(&services, &no, cx);
    assert!(!isolated.files().contains(&called) && !isolated.files().contains(&other));
    let reached = plan(&services, &both, cx);
    assert_eq!(
        reached
            .files()
            .iter()
            .filter(|digest| *digest == &called)
            .count(),
        1
    );
    assert!(!reached.files().contains(&other));

    let mut ambiguous = ready.pack_groups().to_vec();
    let mut extra = ambiguous[0].clone();
    extra.file = "commands/different.hbt".into();
    let id = extra.id.clone();
    ambiguous.push(extra);
    let conflicted = RegistryReady::new(
        ready.snapshot().clone(),
        ready.project_file().clone(),
        ambiguous.into(),
    );
    assert_eq!(
        conflicted.group_problem(),
        Some(&hbs_plan::ReachError::OfferedTwice { id })
    );
    scratch.finish();
}
#[gpui::test]
fn project_inputs_report_the_shared_line_and_byte_limits_before_toml(cx: &mut TestAppContext) {
    let scratch = Scratch::new("workspace-project-limits");
    let product = product_place(&scratch);
    let project = scratch.write(&["project", "hbstudio.toml"], b"schema = 1\n");
    let services = Services::new(&product, cx);
    services
        .project
        .update(cx, |p, cx| {
            p.open_folder(
                project
                    .parent()
                    .unwrap_or_else(|| panic!("missing project directory")),
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    cx.run_until_parked();
    let limits = hbs_files::InputClass::Project.limits();
    for bytes in [
        vec![
            b'x';
            limits
                .line
                .unwrap_or_else(|| panic!("missing project line limit"))
                + 1
        ],
        vec![0xff; (limits.bytes + 1) as usize],
    ] {
        let Err(expected) = hbs_files::check_input_limits(&bytes, limits) else {
            panic!("over-limit fixture accepted")
        };
        fs::write(&project, bytes).unwrap_or_else(|error| panic!("{error:?}"));
        services.registries.update(cx, |r, cx| r.reload(cx));
        cx.run_until_parked();
        let ready = ready(&services, cx);
        assert!(
            matches!(ready.project_file(),ProjectFileState::Problem{path,problem:ProjectFileProblem::Input(hbs_files::InputError::Read{path:at,detail})} if path.as_ref()==project && *at==project && detail==&expected.to_string())
        );
    }
    scratch.finish();
}

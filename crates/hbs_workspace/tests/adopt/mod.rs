#![cfg(test)]
use crate::support::{Scratch, Services, demo_project, product_place};
use gpui::TestAppContext;
use hbs_workspace::{
    CheckLayer, InputLimitExceeded, Language, LayerReason, LayerState, ProjectFileFault,
    ProjectFileProblem, ProjectFileState, RegistryReady, RegistryState, layer_reason_with_cause_in,
};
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
/// The project file's exceeded input limit is a value the registry holds, and a test's registry
/// layer says it in the screen's language as the limit's words, not as the system's message.
/// Catches the limit held as the English `Display` of the value in the read detail of an
/// `InputError` (package FU-LANG: before, the Korean window read `{path} · 운영체제 원문:
/// Unavailable (input limit): …`), the line limit checked after the size, and a cause without
/// the file's path.
#[gpui::test]
fn project_inputs_report_the_shared_line_and_byte_limits_before_toml(cx: &mut TestAppContext) {
    let scratch = Scratch::new("workspace-project-limits");
    let product = product_place(&scratch);
    let project = scratch.write(&["project", "hbstudio.toml"], b"schema = 1\n");
    let test = scratch.write(&["project", "tests", "limit.hbt"], b"test T\n  wait 1 ms\n");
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
    services
        .documents
        .update(cx, |d, cx| d.open(&test, cx))
        .unwrap_or_else(|error| panic!("opening test: {error:?}"));
    cx.run_until_parked();
    let id = services
        .documents
        .read_with(cx, |d, _| {
            d.ids()
                .into_iter()
                .find(|id| d.snapshot(*id).is_some_and(|s| s.path.as_ref() == test))
        })
        .unwrap_or_else(|| panic!("opened test missing"));
    // The project row of the input table (`hbs_files.md` 35): 2097152 bytes, 65536 bytes a line.
    // A line one byte over, and a file one byte over that is no UTF-8 (the size comes first).
    let cases = [
        (
            vec![b'x'; 65_537],
            InputLimitExceeded::Line {
                line: 1,
                size: 65_537,
                limit: 65_536,
            },
            "Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes",
            "쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트",
        ),
        (
            vec![0xff; 2_097_153],
            InputLimitExceeded::Bytes {
                size: 2_097_153,
                limit: 2_097_152,
            },
            "Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes",
            "쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트",
        ),
    ];
    for (bytes, expected, english, korean) in cases {
        fs::write(&project, bytes).unwrap_or_else(|error| panic!("{error:?}"));
        services.registries.update(cx, |r, cx| r.reload(cx));
        cx.run_until_parked();
        let ready = ready(&services, cx);
        let problem = ProjectFileState::Problem {
            path: Arc::from(project.as_path()),
            problem: ProjectFileProblem::Limit(expected.clone()),
        };
        assert_eq!(ready.project_file(), &problem);
        let analysis = services
            .analysis
            .read_with(cx, |a, _| a.snapshot(id))
            .unwrap_or_else(|| panic!("analysis missing"));
        let reason = LayerReason::ProjectFile(ProjectFileFault::File {
            path: Arc::from(project.as_path()),
            problem: ProjectFileProblem::Limit(expected),
        });
        assert_eq!(
            analysis.layers[CheckLayer::Registry.index()],
            LayerState::Unavailable(reason.clone())
        );
        let file = project.display();
        let shown = [
            (
                layer_reason_with_cause_in(&reason, Language::English),
                format!("problem with the project file · {file}: {english}"),
            ),
            (
                layer_reason_with_cause_in(&reason, Language::Korean),
                format!("프로젝트 파일에 문제가 있음 · {file}: {korean}"),
            ),
        ];
        for (text, hand) in shown {
            assert_eq!(text, hand);
            assert!(
                !text.contains("운영체제 원문") && !text.contains("OS raw text"),
                "{text}"
            );
        }
    }
    scratch.finish();
}

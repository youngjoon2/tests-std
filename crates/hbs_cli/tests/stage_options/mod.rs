#![cfg(test)]
use super::support;
use hbs_cli::{
    Command, HostLimits, ImageOverride, Install, RunRequirement, UsageError, parse_args, run,
};
use hbs_record::{EventBody, ExitCode, RefusalStage};
use hbs_schema::{Name, UnitTable};
use std::{ffi::OsString, fs};

fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

#[test]
fn stage_options_validate_declarations_conflicts_and_preserve_equal_signs() {
    let base = [
        "run",
        "test.hbt",
        "--dut",
        "dut.toml",
        "--simulated",
        "--out",
        "out",
    ];
    let mut given = args(&base);
    given.extend(args(&[
        "--image",
        "app=folder/a=b.bin",
        "--require",
        "verified",
    ]));
    let Command::Run(request) = parse_args(&given).unwrap() else {
        panic!()
    };
    assert_eq!(
        request.images,
        [ImageOverride {
            name: Name::new("app").unwrap(),
            path: "folder/a=b.bin".into()
        }]
    );
    assert_eq!(request.require, Some(RunRequirement::Verified));
    for (extra, expected) in [
        (vec!["--bench", "x"], "conflict"),
        (vec!["--require", "declared"], "invalid"),
        (vec!["--image", "app="], "invalid"),
        (
            vec!["--image", "app=a", "--image", "app=b"],
            "duplicate-image",
        ),
    ] {
        let mut given = args(&base);
        given.extend(args(&extra));
        let actual = match parse_args(&given).unwrap_err() {
            UsageError::Conflict { .. } => "conflict",
            UsageError::InvalidValue { .. } => "invalid",
            UsageError::RepeatedImage { .. } => "duplicate-image",
            other => panic!("{other:?}"),
        };
        assert_eq!(actual, expected);
    }
    assert_eq!(
        parse_args(&args(&["run", "--arm", "permit"])),
        Err(UsageError::Missing { option: "--bench" })
    );
    // FR-FNB-22: a permit with `--simulated` is a conflict in either order, not a missing
    // `--bench` whose addition would then conflict. Before the fix both were Missing --bench.
    assert_eq!(
        parse_args(&args(&["run", "a.hbt", "--simulated", "--arm", "permit"])),
        Err(UsageError::Conflict {
            first: "--simulated",
            second: "--arm"
        })
    );
    assert_eq!(
        parse_args(&args(&["run", "a.hbt", "--arm", "permit", "--simulated"])),
        Err(UsageError::Conflict {
            first: "--arm",
            second: "--simulated"
        })
    );
    assert_eq!(
        parse_args(&args(&["run", "--bench", "file"])),
        Err(UsageError::Missing {
            option: "<test.hbt>"
        })
    );
    for command in ["check", "plan"] {
        for option in ["--image", "--require", "--arm", "--bench"] {
            // `check --bench <file>` is the bench file check since FX-PROF (`hbs_cli.md`
            // 20.5.2): there `--bench` without its value is missing, not unknown.
            let answer = if command == "check" && option == "--bench" {
                UsageError::Missing { option: "--bench" }
            } else {
                UsageError::Unknown {
                    argument: option.into(),
                }
            };
            assert_eq!(
                parse_args(&args(&[command, option])),
                Err(answer),
                "{command} {option}"
            );
        }
    }
    assert!(matches!(
        parse_args(&args(&["pack", "test", "folder"])).unwrap(),
        Command::PackTest(_)
    ));
    assert!(matches!(
        parse_args(&args(&["pack", "list"])).unwrap(),
        Command::PackList(_)
    ));
    pkx_forms();
    assert!(matches!(
        parse_args(&args(&["safe", "--bench", "bench"])).unwrap(),
        Command::Safe(_)
    ));
    assert!(matches!(
        parse_args(&args(&["probe", "--bench", "bench"])).unwrap(),
        Command::Probe(_)
    ));
}

/// Package PKX (ADR 0060, `hbs_cli.md` 「꾸러미 PKX」): the forms of `pack dev | digest |
/// install | disable`. `--expect` is required and is one digest of the one text form; `dev`
/// takes `--interpreter` as `enable` does and `digest` takes none; `disable` takes a pack id.
/// Catches an install without its stated digest, a malformed digest taken, and an option of one
/// form taken by another.
fn pkx_forms() {
    let digest = format!("sha256:{}", "a".repeat(64));
    assert_eq!(
        parse_args(&args(&[
            "pack",
            "install",
            "C:/example/pack.zip",
            "--expect",
            &digest
        ])),
        Ok(Command::PackInstall(hbs_cli::PackInstallRequest {
            source: "C:/example/pack.zip".into(),
            expected: hbs_schema::Digest::new(&digest).unwrap(),
        }))
    );
    assert_eq!(
        parse_args(&args(&["pack", "install", "C:/example/pack.zip"])),
        Err(UsageError::Missing { option: "--expect" })
    );
    for wrong in ["a".repeat(64), "sha256:ABC".into(), digest.to_uppercase()] {
        assert_eq!(
            parse_args(&args(&["pack", "install", "folder", "--expect", &wrong])),
            Err(UsageError::InvalidValue {
                option: "--expect",
                argument: wrong.clone().into(),
            })
        );
    }
    assert_eq!(
        parse_args(&args(&[
            "pack", "install", "folder", "--expect", &digest, "--expect", &digest
        ])),
        Err(UsageError::Repeated { option: "--expect" })
    );
    assert_eq!(
        parse_args(&args(&["pack", "digest", "folder"])),
        Ok(Command::PackDigest(hbs_cli::PackDigestRequest {
            source: "folder".into()
        }))
    );
    for (command, option) in [
        ("digest", "--expect"),
        ("digest", "--interpreter"),
        ("dev", "--expect"),
        ("enable", "--expect"),
        ("disable", "--interpreter"),
    ] {
        assert_eq!(
            parse_args(&args(&["pack", command, "folder", option, "x"])),
            Err(UsageError::Unknown {
                argument: option.into()
            }),
            "{command} {option}"
        );
    }
    assert_eq!(
        parse_args(&args(&[
            "pack",
            "dev",
            "folder",
            "--interpreter",
            "C:/example/runtime.exe"
        ])),
        Ok(Command::PackDevelop(hbs_cli::PackEnableRequest {
            folder: "folder".into(),
            interpreter: Some("C:/example/runtime.exe".into()),
        }))
    );
    assert_eq!(
        parse_args(&args(&["pack", "disable", "acme.relay8"])),
        Ok(Command::PackDisable(hbs_cli::PackDisableRequest {
            id: hbs_schema::fixtures::type_name("acme.relay8"),
        }))
    );
    assert_eq!(
        parse_args(&args(&["pack", "disable", "not an id"])),
        Err(UsageError::NotAName {
            option: "<id>",
            argument: "not an id".into(),
        })
    );
    assert_eq!(
        parse_args(&args(&["pack", "disable"])),
        Err(UsageError::Missing { option: "<id>" })
    );
}

#[test]
fn verified_requirement_is_a_recorded_preflight_refusal_without_a_simulator() {
    let root = hbs_testkit::scratch_dir("n6-verified");
    let project = root.join("project");
    support::copy_tree(&hbs_files::fixtures::example_project(), &project);
    let installed = root.join("installed");
    support::product_packs(&installed);
    let install = Install::beside(&installed.join("hbs.exe"));
    let out = root.join("runs");
    let mut request = support::request(
        &project.join("tests/s1_boot.hbt"),
        &project.join("duts/ecu_a.dut.toml"),
        &out,
    );
    request.require = Some(RunRequirement::Verified);
    let (mut said, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "1",
            &mut said,
            &mut err
        )
        .unwrap(),
        ExitCode::Errored
    );
    let events = support::record_lines(&support::run_folder(&out))
        .iter()
        .map(|line| {
            hbs_wire::record::decode_line(line, &UnitTable::product())
                .unwrap()
                .value
                .body
        })
        .collect::<Vec<_>>();
    assert!(events.iter().any(|event| matches!(event, EventBody::Refused(refused) if refused.stage == RefusalStage::Preflight && refused.preflight.iter().any(|reason| reason.kind == "verification-unavailable" && reason.place.is_none()))));
    assert!(matches!(
        events.as_slice(),
        [EventBody::Header(_), EventBody::Refused(_), EventBody::Tail]
    ));
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("hbs: [사전 점검] verification-unavailable: --require verified (이 실행의 드라이버 가운데 실장비에서 검증된 것이 없다. 이 판이 기록하는 수준은 선언됨과 자기 시뮬레이션과 일치뿐이다)")
    );
}

/// The second run starts the real simulator and waits for its answers, so the case runs in a
/// supervised worker (TS-11, review C-F1): a simulator that does not answer ends the case within
/// the supervisor's limit, which names it.
#[test]
fn image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it() {
    if support::supervised(
        "stage_options::image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it",
    ) {
        return;
    }
    let root = support::case_folder();
    let project = root.join("project");
    support::copy_tree(&hbs_files::fixtures::example_project(), &project);
    let installed = root.join("installed");
    support::product_packs(&installed);
    let install = Install::beside(&installed.join("hbs.exe"));
    let path = project.join("build/ecu_a/app.elf");
    let mut bytes = fs::read(&path).unwrap();
    bytes.push(0);
    let replacement = root.join("replacement.elf");
    fs::write(&replacement, &bytes).unwrap();
    let expected = hbs_files::digest(&bytes);
    let dut = project.join("duts/ecu_a.dut.toml");
    let profile = fs::read_to_string(&dut).unwrap();
    let profile = profile.replace("app = \"../build/ecu_a/app.elf\"", "app = { path = \"../build/ecu_a/app.elf\", sha256 = \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\" }");
    assert!(profile.contains("aaaaaaaa"));
    fs::write(&dut, profile).unwrap();
    let out = root.join("runs");
    let mut request = support::request(&project.join("tests/s2_flash.hbt"), &dut, &out);
    request.images.push(ImageOverride {
        name: Name::new("app").unwrap(),
        path: replacement,
    });
    let (mut said, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "1",
            &mut said,
            &mut err
        )
        .unwrap(),
        ExitCode::Errored,
        "{}",
        String::from_utf8_lossy(&err)
    );
    let events = support::record_lines(&support::run_folder(&out))
        .iter()
        .map(|line| {
            hbs_wire::record::decode_line(line, &UnitTable::product())
                .unwrap()
                .value
                .body
        })
        .collect::<Vec<_>>();
    let EventBody::Header(header) = &events[0] else {
        panic!()
    };
    assert!(
        header
            .images
            .iter()
            .any(|image| image.name.as_str() == "app" && image.input == expected)
    );
    assert!(events.iter().any(|event| matches!(event, EventBody::Refused(refused) if refused.preflight.iter().any(|reason| reason.kind == "image-digest-mismatch"))));

    // The same override and fixed hash, with a test whose plan never loads the image.
    fs::copy(support::built("hbs-sim.exe"), installed.join("hbs-sim.exe")).unwrap();
    let unused = project.join("tests/unused.hbt");
    fs::write(&unused, b"test Idle\n  step Wait\n    wait 1 ms\n").unwrap();
    request.tests[0].path = unused;
    request.out = root.join("unused-runs");
    let mut err = Vec::new();
    assert_eq!(
        run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "2",
            &mut Vec::new(),
            &mut err
        )
        .unwrap(),
        ExitCode::Clean,
        "{}",
        String::from_utf8_lossy(&err)
    );
    let lines = support::record_lines(&support::run_folder(&request.out));
    let EventBody::Header(header) = hbs_wire::record::decode_line(&lines[0], &UnitTable::product())
        .unwrap()
        .value
        .body
    else {
        panic!("missing header")
    };
    assert!(
        header
            .images
            .iter()
            .any(|image| image.name.as_str() == "app" && image.input == expected)
    );
}

/// The manual's 「이미지 바꿔치기」 as product behavior (BB3 FN-F16: before, this test read the
/// manual for four words and passed whatever the product did). An override replaces only an
/// image the first profile declares: a name it does not declare is refused before any run folder
/// (`--image`, the name in its words). An override whose file is not there is a preflight
/// refusal of the test that loads the image (`$dut.image.app`, `image-missing` on the name), and
/// the record's header then holds no image: it names an image by its digest, and a file not read
/// has none. Catches an undeclared name taken (the override dropped unseen), a folder made
/// for it, a missing file passed over, and a header that names an image it did not read.
#[test]
fn an_image_override_replaces_only_a_declared_image_and_is_checked_where_the_plan_loads_it() {
    let root = hbs_testkit::scratch_dir("bb3-image-override");
    let project = root.join("project");
    support::copy_tree(&hbs_files::fixtures::example_project(), &project);
    let installed = root.join("installed");
    support::product_packs(&installed);
    let install = Install::beside(&installed.join("hbs.exe"));
    let dut = project.join("duts/ecu_a.dut.toml");
    let out = root.join("runs");
    let mut request = support::request(&project.join("tests/s2_flash.hbt"), &dut, &out);
    request.images.push(ImageOverride {
        name: Name::new("nosuch").unwrap(),
        path: project.join("build/ecu_a/app.elf"),
    });
    let ran = run(
        &request,
        &install,
        &HostLimits::PRODUCT,
        "1",
        &mut Vec::new(),
        &mut Vec::new(),
    );
    match ran {
        Err(hbs_cli::CliError::RunOption {
            option: "--image",
            detail,
        }) => assert!(detail.english.contains("nosuch"), "{detail:?}"),
        other => panic!("{other:?}"),
    }
    assert!(!out.exists());
    request.images[0] = ImageOverride {
        name: Name::new("app").unwrap(),
        path: root.join("not-there.elf"),
    };
    let (mut said, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "1",
            &mut said,
            &mut err
        )
        .unwrap(),
        ExitCode::Errored,
        "{}",
        String::from_utf8_lossy(&err)
    );
    let events = support::record_lines(&support::run_folder(&out))
        .iter()
        .map(|line| {
            hbs_wire::record::decode_line(line, &UnitTable::product())
                .unwrap()
                .value
                .body
        })
        .collect::<Vec<_>>();
    assert!(events.iter().any(|event| matches!(event, EventBody::Refused(refused) if refused.stage == RefusalStage::Preflight && refused.preflight.iter().any(|reason| reason.kind == "image-missing"))), "{events:?}");
    let EventBody::Header(header) = &events[0] else {
        panic!("missing header")
    };
    assert!(
        header
            .images
            .iter()
            .all(|image| image.name.as_str() != "app"),
        "{:?}",
        header.images
    );
}

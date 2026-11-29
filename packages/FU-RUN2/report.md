# FU-RUN2 보고
- rev: 19 | package: FU-RUN2 | status: done
- branch: pkg/FU-RUN2 | commit: f910bbf27ed30bfc2d370a545679859f9737232a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더 쓰기를 막아 보고 본문을 여기에 넣는다. 첫 보고는 `report-r1.md`, 커밋 `600625b`다.)

## 변경 요약

**첫 보고 뒤에 한 일** (이 위의 커밋 `f910bbf`. base는 main `80c44b1`, 그 합침은 `c966901`)

1. **길 S(추가 2).**
   - `crates/hbs_station/Cargo.toml`: `[dependencies]`에 `hbs_catalog`, `[dev-dependencies]`에 `hbs_catalog`의 `fixtures`(std 레지스트리)를 더했다.
   - 같은 파일의 `fixtures` 주석을 사실대로 고쳤다: 이제 `hbs_schema`와 `hbs_catalog` 둘이 `fixtures` 기능을 가지고, fixture 코드는 그 어느 것도 이름하지 않는다.
   - `Cargo.lock`은 hbs_station의 의존 목록에 `"hbs_catalog"` 한 줄만 더해졌다.
2. **찾기 하나.** `hbs_station::monitor::bench_readings(report, registry)`(새 `BenchReading { role, reading: &Reading, verification }`)가 한 함수로 다 한다.
   - 하는 일: 관찰의 `role_type` 증거 → `Registry::lookup` → 타입의 읽기마다 그룹(없으면 `base`) → 역할에 배선된 장비의 그 능력 증거.
   - 첫 회차의 `reading_verification`은 이 안의 비공개 함수가 되었다.
3. **모니터.** `reading_levels`는 `bench_readings`의 답을 `Levels`로 옮길 뿐이다. 읽기가 레벨인지는 답의 `reading.class`를 읽는다.
4. **실행 패널(수용 2).** 새 입력 `RunPanel::set_registry(Option<Arc<RegistrySnapshot>>, cx)`를 두었다.
   - 타입은 `hbs_workspace::scenario_file::RegistrySnapshot`이다. 같은 내용 다이제스트와 세대면 아무것도 하지 않는다.
   - 벤치 실행의 멈춤에서 그 실행 연결의 관찰(세션이 같을 때만)과 레지스트리로 `bench_readings`를 부른다. 그 증거를 역할 읽기와 읽은 타깃의 `reading_text_in`에 넘긴다.
   - 레지스트리가 없거나, 그 연결의 관찰이 없거나, 역할이 타입되지 않았거나, 증거가 없으면 앞과 같이 `검증 수준 알 수 없음`이다.
5. **조립(수용 3).** `assembly_stage5.rs`의 `monitor_inputs`를 `registry_inputs`로 바꿔 불렀다.
   - 같은 레지스트리 스냅숏을 `RunPanel::set_registry`와 `MonitorPanel::set_inputs`에 준다.
   - 부르는 때는 앞과 같다: 창을 지은 뒤, 그리고 프로젝트·레지스트리 사건마다.
6. **보낼 수 없는 값(추가 3).** `hbs_view_monitor`의 `unsendable`이 고장의 `Debug` 철자 대신 고장의 글을 창의 언어로 받는다.
   - 받는 꼴은 `impl FnOnce(Language) -> String`이다.
   - 부르는 두 곳(`form.rs`의 `manual_argument`, `form/direct.rs`의 한계 수량)이 `|l| fault.message_in(l)`을 준다.
   - 줄은 `<인자> · 보낼 수 없는 값(<고장의 글>)` / `<argument> · Value cannot be sent (<fault words>)`이다.
7. **계약 문서 넷.**
   - `hbs_station.md`: 「FU-RUN2 · …」 절을 새 표면에 맞게 다시 썼다. 이 절은 첫 회차에 새로 쓴 것이고 아직 main에 없다.
   - `hbs_view_monitor.md`: FU-RUN2 절을 고쳤고, 「FX-UI2d · 보낼 수 없는 값」에 「뒤에 바뀜(FU-RUN2)」을 더했다.
   - `hbs_view_run.md`: FX-LIVE 역할 읽기 줄에 「뒤에 바뀜(FU-RUN2)」과 `set_registry`를 더했다.
   - `hbstudio.md`: 「멈춘 자리의 들여다보기」에 레지스트리 항목을 더했다. 시험 모듈 표에는 `fu_run2`와, 빠져 있던 `fu_gb`를 더하고 개수 「뒤에 바뀜」을 붙였다.
   - 절 제목은 바꾸지 않았다.

**첫 회차에 한 것(커밋 `600625b`, 바뀌지 않음)**
- 수준 철자의 낱말 `verification_level_in`을 두었다.
- 벤치 패널의 검증 행과 벤치 드라이버 수준이 station의 대응과 `capability_verification`을 쓴다(목표 3).
- `hbs_view_bench.md` 69행의 깨진 링크 셋을 `\[`로 고쳤다(추가 절).
- 「뒤에 바뀜(FU-RUN)」 셋에 main `db033b9`를 붙였다.

## 수용 기준별 근거

1. **찾기가 한 곳이고 두 뷰가 그것을 쓴다.** 찾기는 `bench_readings` 하나다. 모니터의 `reading_levels`와 실행 패널의 `inspection.rs`(`bench_levels`)가 부른다.
   - station `every_reading_of_a_typed_role_takes_its_own_capabilitys_evidence`. std `supply`로 읽기마다 제 그룹의 증거, 증거 없는 그룹, 목록에 없는 장비를 본다. 없는 타입, 타입 이름이 아닌 글, 글이 아닌 값, 두 주판(`registry_two_majors`)은 읽기가 없다.
     - 잡는 변이: 모든 읽기에 `base` 수준, 다른 능력의 수준, 레지스트리가 하나로 답하지 않는 이름의 타입 짐작.
   - station `a_readings_evidence_is_its_capabilitys_on_the_device_its_role_is_wired_to`(첫 회차).
     - 잡는 변이: 목록 자리로 장비를 고름, 그룹 무시, 다른 종류 증거.
   - 모니터 `each_reading_uses_its_bound_device_and_its_own_capability`. 늘렸다: 행의 레벨 여부와 증거가 `bench_readings`의 답 그대로인지 본다.
     - 잡는 변이: 모니터가 타입이나 증거를 따로 찾음.
2. **실행 패널의 벤치 값이 그 능력의 수준을 보인다.** `crates/hbs_view_run/tests/run/fu_run2.rs`. 레지스트리는 스크래치 제품 자리에 복사한 std 팩을 작업공간의 `Registries`가 읽은 것이다.
   - `each_bench_value_names_the_level_of_its_own_capability`(두 언어, 손 글):
     - `psu.output`(base)은 `선언됨`, `psu.watchdog_state`(`watchdog`)는 `자기 시뮬레이션과 일치`다. 같은 역할의 두 읽기가 다른 능력의 수준이다.
     - `psu.protection_state`(증거 없음)와 타입 없는 `fan`은 `검증 수준 알 수 없음`이다.
     - 읽은 타깃 `swd.state`는 제 장비의 수준을 보인다.
     - 잡는 변이: 한 역할의 모든 읽기에 한 수준, 다른 역할 장비의 수준, 지어낸 수준, 수준 없는 타깃.
   - `without_the_registry_or_the_runs_observation_no_level_is_named`. 레지스트리 없음(두 언어), 다른 연결(8)의 관찰, 관찰 없음이면 다섯 줄 모두 `검증 수준 알 수 없음`이다.
     - 잡는 변이: 레지스트리 없이 짐작, 다른 연결의 장비 수준.
3. **조립이 실행 패널에 레지스트리를 준다.** `crates/hbstudio/tests/fu_run2/mod.rs`의 `the_run_panel_knows_the_monitors_registry_and_names_each_bench_values_level`. 창 없는 조립, 시나리오 프로젝트의 std 레지스트리, station 시험 상대가 쥔 연결 7, 실행 모델의 손 벤치 멈춤으로 돈다. `psu.output`은 `선언됨`, `psu.watchdog_state`는 `자기 시뮬레이션과 일치`다.
   - 잡는 변이: 조립이 레지스트리를 주지 않음. 그러면 둘 다 `검증 수준 알 수 없음`이 된다.
4. **벤치 패널 검증 행의 글이 그대로.** 첫 회차의 `levels::a_capability_verification_row_keeps_its_words`와 `levels::a_bench_drivers_fact_names_its_devices_base_level`(두 언어, 손 글)이다. 앞의 패널 시험들도 그대로 통과한다.
5. **핵심 gate PASS.** main의 gate 정책(`links` 단계 포함)으로 돌렸다. 아래에 출력이 있다.
   - 추가 3의 시험 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`를 다시 썼다. 고장의 글이 창의 언어로 오는 것과 줄의 꼴을 두 언어 손 글로 본다.
     - 잡는 변이: 다른 언어의 고장 글, `Debug` 철자.
     - 진짜 `WireError`는 이 시험에서 만들 수 없다. 이 판의 값은 모두 철자가 있고, 이 크레이트는 `hbs_wire`를 이름하지 않는다. 그래서 고장의 글은 `message_in`의 `Unencodable` 꼴을 손으로 쓴 것이다. 부르는 곳이 `message_in`을 쓰는지는 diff로 본다.

## 설계 결정과 이유

- **찾기의 답은 반복자 하나다.** 답은 `&Reading`을 지니는 `BenchReading`이다.
  - 모니터는 그 답으로 띠(레벨 여부)를 읽는다.
  - 실행 패널은 catalog 타입을 이름하지 않고 필드만 읽는다. `hbs_view_run`의 `Cargo.toml`은 바뀌지 않았다.
  - 역할을 두 번 타입한 관찰은 두 번 주고, 두 뷰 모두 뒤의 것을 쓴다. 앞의 모니터 동작과 같다.
- **공개 표면.** `BASE_CAPABILITY`, `BenchReading`, `bench_readings`, `capability_verification`(벤치 패널의 장비 `base`), `verification_level_in`이다. 역할 → 장비 → 능력 증거 단계는 비공개다.
- **실행 패널은 실행의 연결의 관찰만 쓴다**(`observation.session == RunTarget::Bench { session }`). 다른 연결의 장비 증거를 붙이지 않기 위해서다.
- **`set_registry`는 한 번 받는 입력이다.** `set_loop_rounds`와 같은 꼴이고, 바뀌면 `show`로 행을 다시 짓는다. 행은 지금처럼 `show`에서 짓고 render에서 짓지 않는다.
- **`unsendable`은 닫힘을 받는다.** `WireError`는 `hbs_engine_client`나 `hbs_station`이 다시 내보내지 않는다. 그래서 모니터는 그 타입을 이름하지 못하고 메서드만 부를 수 있다.
- **`monitor_inputs`를 `registry_inputs`로 바꿨다.** 이제 두 패널에 주므로 앞의 이름은 틀린 이름이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FU-RUN2\scope.txt base=80c44b18b06c77bf149e13664681e90c0e284b02; 27 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 27 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START links
[gate] Links: 12 of 140 Markdown file(s): every link of the 5 changed, and the links to a changed path in 7 other(s); 61 relative link(s) checked, 25 with an anchor; 0 external link(s) not followed (no network)
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 847 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3331 files (3319 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 866 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_station, hbs_view_bench, hbs_view_monitor, hbs_view_run, hbstudio]; crate entries []; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1713 file(s) from 54 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 443 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

커밋 전의 작업 트리에서 돌렸고, 그 뒤 고친 것 없이 커밋했다. Markdown 링크는 이 gate의 `links` 단계가 확인했다(공통 규칙 6): 바뀐 문서 5개의 모든 링크와 다른 문서 7개의 바뀐 경로로 가는 링크, 깨진 것 0.

## 계약과 다른 점, 남은 것

1. **범위 밖 문서의 낡을 자리(고치지 않음).**
   - `docs/architecture/code-map/app.md` 1170행이 `Assembly::monitor_inputs`라고 적는다. 지금 이름은 `registry_inputs`다.
   - 같은 지도에서 hbs_station의 의존(`hbs_catalog`)과 `src/monitor/verification.rs`, 실행 패널의 새 입력, 모니터의 찾기 줄이 낡았다.
   - `docs/process/handover.md` 3.4절의 「실행 패널의 벤치 값 검증 수준」은 이제 닫혔다.
2. **문서 이력.** `hbs_view_run.md`의 FX-LIVE 4항 본문("검증 수준은 모니터 패널이 팩의 선언으로 보인다")과 「바로잡음(FU-RUN)」의 "지금도 `검증 수준 알 수 없음`"은 이력으로 두었다. 그 뒤에 「뒤에 바뀜(FU-RUN2)」을 붙였다(공통 규칙 4).
3. **「뒤에 바뀜(FU-RUN2)」에는 main 커밋이 없다.** 병합할 때 붙여 주세요.
4. **모니터의 관찰 선택(앞과 같음, 요구 밖).** 모니터는 벤치 연결의 값에 `BenchSnapshot::observation`을 세션 대조 없이 쓴다. 실행 패널은 실행의 연결과 세션이 같은 관찰만 쓴다.
5. **추가 3의 시험은 진짜 고장을 만들지 못한다**(위 수용 기준 5).

## 의존성과 lock 변경

- `crates/hbs_station/Cargo.toml`: `[dependencies] hbs_catalog.workspace = true`, `[dev-dependencies] hbs_catalog = { workspace = true, features = ["fixtures"] }`. 워크스페이스 안 간선이고 `layers.json`이 허용한다(model → `@pure_data`).
- `Cargo.lock`: hbs_station의 `dependencies`에 `"hbs_catalog"` 한 줄만 더해졌다. 새 외부 크레이트는 없다.

## 리드에게 요청

1. 병합할 때 「뒤에 바뀜(FU-RUN2)」(`hbs_view_monitor.md`, `hbs_view_run.md`, `hbstudio.md`)에 main 커밋을 붙여 주세요.
2. 「남은 것」 1의 범위 밖 문서(코드 지도, 이어받기 안내)를 문서 꾸러미에서 맞춰 주세요.

REPORT FU-RUN2 f910bbf27ed30bfc2d370a545679859f9737232a gate=PASS

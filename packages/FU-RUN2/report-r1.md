# FU-RUN2 보고
- rev: 19 | package: FU-RUN2 | status: blocked
- branch: pkg/FU-RUN2 | commit: 600625b8879729376f0ff4672fe5a9b95bad3318 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더의 `report.md` 쓰기를 막아 보고 본문을 여기에 넣는다.)

이 커밋의 트리에서 핵심 gate는 통과했다(아래 「gate 출력」). 막힌 것은 목표 2 하나다. 실행 패널이 벤치 값의 능력을 정하려면 `Registry::lookup`의 답을 읽어야 하는데, 범위 안의 어느 크레이트도 그 답을 읽을 수 없다(아래 「막힌 까닭」). 그래서 8절대로 마지막 줄은 `gate=FAIL`이다. 목표 1의 모니터·벤치 패널 몫, 목표 3, 목표 4의 일부, 추가 절(링크 셋)은 끝냈다.

## 변경 요약

- **찾기를 한 곳에(목표 1, 실행 패널 몫은 빠짐).** 새 파일 `crates/hbs_station/src/monitor/verification.rs`에 셋을 두었다.
  - `BASE_CAPABILITY`(`"base"`)
  - `capability_verification(device, capability)`: 장비의 그 능력의 첫 `verification` 증거가 관찰한 값
  - `reading_verification(report, role, group)`: 역할 → 그 역할을 가진 첫 채널의 장비 → 그 그룹(없으면 `base`)의 증거
- **모니터.** `hbs_view_monitor::reading_levels`는 레지스트리 몫(`role_type` → `Registry::lookup` → 읽기의 그룹과 레벨 여부)만 쥐고, 증거는 `reading_verification`에서 받는다.
- **벤치 패널의 벤치 드라이버 수준.** `evidence.rs`의 `level`이 장비의 `base` 증거를 `capability_verification`으로 찾는다. 같은 찾기의 셋째 사본이었다.
- **철자 → 낱말 대응을 한 곳에(목표 3).** `hbs_station::monitor::verification_level_in(lang, raw)`를 새로 두었다.
  - `reading_text_in`의 수준 자리가 이 함수를 쓴다.
  - 벤치 패널은 자기 `verification` 함수를 지우고 이 함수를 부른다.
  - 화면 글은 그대로다.
- **링크(추가 절).** `docs/interfaces/hbs_view_bench.md` 69행을 `\[탐색](…)`, `\[신원 확인](…)`, `\[연결](…)`로 고쳤다. 대괄호를 이스케이프했고 보이는 글은 같다.
- **계약 문서(목표 4의 일부).**
  - 새 절 셋: `hbs_station.md`의 「FU-RUN2 · 능력의 증거를 찾는 곳과 수준의 낱말」, `hbs_view_monitor.md`의 「FU-RUN2 · 증거를 찾는 곳」, `hbs_view_bench.md`의 「FU-RUN2 · 능력별 검증의 낱말과 증거」.
  - 「뒤에 바뀜(FU-RUN)」 셋(`hbs_view_monitor.md`에 둘, `hbs_view_run.md`에 하나)을 「뒤에 바뀜(FU-RUN, main `db033b9`)」로 바꿨다. `hbs_station.md`에는 그런 줄이 없었다.
  - 절 제목은 바꾸지 않았다.
  - `hbstudio.md`는 목표 2의 몫이라 고치지 않았다.
- **목표 2는 막힘.** 실행 패널(`hbs_view_run`)과 조립(`hbstudio`)의 코드는 고치지 않았다. 쓰지 않을 입력을 남기지 않기 위해서다.

## 수용 기준별 근거

1. **찾기가 한 곳이고 쓰는 쪽이 그것을 쓴다(일부 충족).**
   - station: `tests/monitor/verification.rs`의 `a_readings_evidence_is_its_capabilitys_on_the_device_its_role_is_wired_to`. 장비가 채널과 다른 차례로 있고, 한 역할에 채널이 둘이고, 같은 이름의 다른 종류 증거가 있고, 한 능력에 증거가 둘이고, 관찰 없는 증거와 목록에 없는 장비의 채널이 있다.
     - 잡는 변이: 목록의 자리나 뒤 채널로 장비를 고름, 그룹을 무시함, 종류를 보지 않음, 뒤의 증거를 고름, 없는 수준을 지어냄.
   - 모니터: `tests/levels/verification.rs`의 `each_reading_uses_its_bound_device_and_its_own_capability`를 늘렸다. 타입 `supply`의 모든 읽기가 station 찾기가 그 역할과 그룹에 주는 값을 받는지 본다.
     - 잡는 변이: 모니터가 다시 따로 찾아 한 읽기에 다른 장비나 다른 능력의 증거를 줌.
   - 벤치 패널: `src/evidence.rs`의 `levels::a_bench_drivers_fact_names_its_devices_base_level`. 두 언어로 본다. 다른 능력의 증거가 앞에 있어도 `base`의 것을 쓰고, `base` 증거가 없는 장비는 `알 수 없음`이며, 낱말은 station 찾기와 대응의 결과다.
     - 잡는 변이: 첫 검증 증거를 `base`로 씀, 수준을 지어냄.
   - 실행 패널은 충족하지 못했다(막힘).
2. **실행 패널 벤치 값의 수준: 충족하지 못함(막힘).**
3. **조립이 실행 패널에 레지스트리를 줌: 충족하지 못함(막힘).**
4. **벤치 패널 검증 행의 글이 그대로임.**
   - `src/evidence.rs`의 `levels::a_capability_verification_row_keeps_its_words`. 두 언어, 손 글로 두 철자, 모르는 철자, 관찰 없음, 글이 아닌 값을 본다. 잡는 변이: 낱말이 바뀌거나 뒤바뀜, 한 언어만 씀, 모르는 철자의 원문이 빠짐, 없는 값이 수준으로 보임.
   - station의 `a_levels_spelling_has_one_word_in_each_language`. 잡는 변이: 두 철자가 뒤바뀜, 원문이 빠짐.
   - 앞의 시험 `each_approval_fact_uses_its_own_status_axis_and_unknown_values_keep_the_raw_word`와 `tests/panel`의 `rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority`(채널 행의 `자기 시뮬레이션과 일치`)는 고치지 않았고 통과한다.
5. **핵심 gate PASS.** 아래 출력이다. 커밋 전의 작업 트리에서 돌렸고, 그 뒤 고친 것 없이 커밋했다.

## 막힌 까닭(목표 2)

- **모니터가 능력을 정하는 길.** 관찰의 `role_type` 증거(DUT 프로필의 맨 타입 이름, `crates/hbs_cli/src/bench/observation.rs`) → `Registry::lookup` → `TypeLookup::Found(t)` → 읽기의 `group`이다.
- **답을 읽으려면 열거형을 이름해야 한다.** `Registry::lookup`은 `hbs_catalog::TypeLookup`을 돌려준다. 이 열거형에는 메서드나 변환 impl이 하나도 없다(`crates/hbs_catalog/src/registry.rs`). 그래서 답을 읽으려면 패턴에 `hbs_catalog::TypeLookup`을 이름해야 한다.
- **범위 안의 크레이트는 그것을 이름하지 못한다.**
  - `hbs_view_run`의 의존(normal, dev 모두)에 `hbs_catalog`가 없다.
  - `hbs_workspace`는 `RegistrySnapshot` 하나만 다시 내보낸다(`scenario_file.rs`). 그래서 패널이 받은 스냅숏으로 쓸 수 있는 것은 id 찾기(`type_by_id`)와 필드뿐이고, 이름으로는 찾을 수 없다.
  - `hbs_station`도 `hbs_catalog`에 의존하지 않아 레지스트리 몫까지 station에 둘 수 없다.
  - 조립(`hbstudio`)도 `hbs_catalog`에 의존하지 않는다.
- **막는 것은 보호 경로다.** 의존을 더하려면 `crates/hbs_station/Cargo.toml`이나 `crates/hbs_view_run/Cargo.toml`, 그리고 `Cargo.lock`을 고쳐야 한다. 모두 보호 경로이고 이 scope에 `protected` 줄이 없다. `tools/policy/layers.json`은 두 간선을 모두 허용한다(model과 ui → `@pure_data`).
- **범위 안의 세 길은 보고 쓰지 않았다.**
  - `types()`와 `pins()`로 이름 찾기를 다시 지음: `lookup`의 규칙(고정, 둘 이상의 주판)을 베끼는 중복 구현이다.
  - 실행 계획의 역할 타입 id로 `type_by_id`를 씀:
    - 패널이 계획을 스스로 찾아야 한다. 조립의 `plan_roles`의 사본이고, 계획의 사실은 조립이 주는 것이 이 패널의 방식이다(`LoopRounds`).
    - 같은 값의 타입을 모니터와 다른 길로 정한다. 실행 중 문서를 고치면 모니터는 수준을, 패널은 `알 수 없음`을 보인다. 판정의 "한 찾기"에 어긋난다.
  - 모니터 크레이트의 함수를 조립이 닫힘으로 패널에 줌: 레지스트리를 준다는 판정과 다르고, 찾기가 station에 있지 않다.

## 설계 결정과 이유

- **자리는 `hbs_station::monitor`다.** `reading_text_in`과 같은 모듈이고, 세 뷰가 모두 의존한다.
  - station에는 catalog가 없으므로 레지스트리의 답 대신 그룹(`Option<&str>`)을 받는다.
  - "그룹이 없으면 `base`" 규칙도 station이 쥔다(`BASE_CAPABILITY`). 벤치 패널도 같은 상수를 쓴다.
- **공개 표면은 넷이다.**
  - `reading_verification`: 모니터가 쓴다.
  - `capability_verification`: 벤치 패널이 쓴다. 역할 없이 장비의 `base` 증거를 찾는다.
  - `verification_level_in`: 벤치 패널의 검증 행과 `reading_text_in`이 쓴다.
  - `BASE_CAPABILITY`
  - 역할 → 장비 단계는 비공개다.
- **벤치 패널의 `level`도 station의 찾기로 바꿨다.** 목표 3은 낱말만 말했지만 장비 → 능력 증거의 셋째 사본이었다. 글은 같다. 증거가 없을 때와 관찰이 없을 때 모두 `알 수 없음`이고, 글이 아닌 값은 앞처럼 그 값이다. 시험이 이것을 본다.
- **링크 확인 방법(공통 규칙 6).** pkg/FU-TOOL 커밋 `c5e845f`의 `tools/lib/links.ps1`을 이 worktree의 `target\` 아래에 꺼내, core 꼴로 `Test-MarkdownLinks -Changed`(이 꾸러미의 계약 다섯)를 돌렸다.
  - 결과: 문서 140개, 상대 링크 61개(앵커 25개) 확인, 깨진 것 0.
  - 새 절에는 링크를 넣지 않았다. 다른 문서의 절 이름은 「」 안의 글이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FU-RUN2\scope.txt base=db033b9feb378a29ac565db513bd54d7f1dc51d0; 12 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 12 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 847 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3326 files (3314 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 866 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_station, hbs_view_bench, hbs_view_monitor]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 918 file(s) from 25 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 217 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 worktree의 gate에는 아직 `links` 단계가 없다(base `db033b9`). 링크는 위 「설계 결정과 이유」의 방법으로 따로 확인했다.

## 계약과 다른 점, 남은 것

1. **목표 2가 막혀 남은 것.** 수용 기준 2와 3, 기준 1의 실행 패널 몫이 남았다.
   - `hbs_view_run.md` FX-LIVE 절의 「바로잡음(FU-RUN)」("실행 패널은 레지스트리를 받지 않아 … `검증 수준 알 수 없음`")은 지금도 맞다.
   - `hbs_station.md`의 새 절에 실행 패널이 아직 이것을 쓰지 않는다고 적었다.
2. **시험 환경.** `hbs_view_bench`의 `approval::tests::live::product_engine_evidence_is_painted_before_and_after_protection_readback`은 처음에 실패했다. 원인은 `target\debug\examples\approval_session.exe`가 11-26에 빌드된 낡은 파일이라 지금 팩의 다이제스트를 거부한 것이다.
   - `.\tools\cargo.ps1 build -p hbs_cli --examples`와 `-p hbs_driver_std --bins`로 다시 빌드한 뒤 통과했다.
   - 이 gate의 선택은 그 example을 빌드하지 않는다. FU-TOOL의 "testBins 셋과 example 빌드"가 다루는 빈 곳으로 보인다.
3. **범위 밖 문서(고치지 않음).** `docs/architecture/code-map/app.md`의 `hbs_station` 지도에 `src/monitor/verification.rs`가 없고, `hbs_view_monitor`의 찾기 줄도 낡았다.
4. **"두 뷰가 쓴다"의 시험은 결과의 일치를 본다.** 코드를 나눠 쓰는지는 diff로 본다. 따로 쓴 사본이 같은 결과를 내면 시험은 통과한다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **목표 2의 길을 정해 주세요.**
   - **권하는 길 S: `hbs_station` → `hbs_catalog`.**
     - 고칠 것: `crates/hbs_station/Cargo.toml`의 `[dependencies]`에 `hbs_catalog.workspace = true`, `[dev-dependencies]`에 `hbs_catalog = { workspace = true, features = ["fixtures"] }`. 같은 파일의 `fixtures` 주석("only hbs_schema has a `fixtures` feature")도 맞춘다.
     - scope에 둘 줄: `protected crates/hbs_station/Cargo.toml`, `protected Cargo.lock`.
     - 그러면 `role_type` → `Registry::lookup` → 그룹 → `reading_verification`이 모두 station의 함수 하나가 된다(`&hbs_catalog::Registry`를 받는다). 모니터의 `reading_levels`와 실행 패널이 그것을 쓴다.
     - 실행 패널은 조립이 `monitor_inputs`에서 주는 `RegistrySnapshot`의 `registry`를 넘길 뿐이라 catalog 타입을 이름하지 않는다. `hbs_view_run`의 `Cargo.toml`은 바뀌지 않는다.
     - 패널 시험의 레지스트리는 `hbs_view_bench` 시험처럼 `Registries`가 scratch 제품 자리의 std 팩을 읽게 해서 얻을 수 있다.
   - **다른 길 V: `hbs_view_run` → `hbs_catalog`.**
     - `crates/hbs_view_run/Cargo.toml`과 `Cargo.lock`을 고친다.
     - 패널이 `lookup`을 스스로 한다. 모니터와 세 줄짜리 사본이 생긴다.
   - **다른 길 P: 범위 안, 계획의 타입 id.** 위 「막힌 까닭」의 까닭으로 권하지 않는다.
2. **이 커밋의 몫(찾기, 낱말, 링크 셋, 문서)을 먼저 병합할지 정해 주세요.** 어느 길을 골라도 목표 2는 이 위에 더하면 된다.

REPORT FU-RUN2 600625b8879729376f0ff4672fe5a9b95bad3318 gate=FAIL

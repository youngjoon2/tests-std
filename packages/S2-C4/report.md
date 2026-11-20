# S2-C4 보고
- rev: 14 | package: S2-C4 | status: done
- branch: pkg/S2-C4 | commit: f0574a8143d9e987029084616a4618516f6f6dba | gate: PASS

이 꾸러미는 두 번 돌았다.
- **첫 실행**: 브리프의 일을 다 하고 `6ccb9a2b76fc295bd6f850a486317f2074dba755`를 gate=FAIL로 커밋했다. 원인은 범위 밖의 시험 하나였다.
- **마무리 실행**: 주도 세션이 범위를 넓힌 뒤(꾸러미 S2-C 결정 30절) 같은 worktree에서 `f0574a8143d9e987029084616a4618516f6f6dba`를 더해 핵심 gate를 통과시켰다.

첫 실행이 쓴 전체 보고는 남지 않았다. 첫 실행의 몫은 `git show 6ccb9a2`와 그 실행의 마지막 메시지에서 다시 적었다.

## 변경 요약

### 첫 실행 (`6ccb9a2`)

1. **조각이 파일 바이트를 싣는다(길 (a)).**
   - `TypeFilePart`에 `text`가 생겼다.
   - `PartProblem`의 내용 갈래가 그 파일의 바이트를 싣는다: `Manifest { diagnostics, text }`, `NotToml { .., text }`, `NotText { file, valid_up_to, bytes }`, `Findings { .., text }`.
   - `Registry::build`가 만드는 `Findings`에 타입 파일이나 명령 파일의 글을 넣는다. 그래서 바이트가 `RegistryProblem::Pack` 안에서도 문제와 함께 있다.
   - 발췌는 부르는 쪽이 `hbs_files::excerpt(bytes, range)`로 짓는다.
   - `hbs_files.md` 16.1절에 갈래마다의 표가 있다. 바이트를 싣지 않는 갈래와 그 이유도 적었다.
   - UTF-8이 아닌 매니페스트와 타입 파일은 이제 `NotToml`이 아니라 `NotText`다(29.1절).
2. **`debugger@1` 쌍둥이의 `reset`(쌍둥이의 꼴은 넓히지 않았다).**
   - `reset`은 모드를 새 상태 변수 `reset_mode`(처음 `none`)에 둔다.
   - 쌍둥이 규칙 둘이 같은 순간에 `halt`를 `state = halted`로, `run`을 `state = running`으로 옮긴다. 둘 다 `reset_mode`를 `none`으로 되돌린다. 사건은 내지 않는다.
   - 함께 바꾼 것: std 파일, `std_debugger_v1()`, 바이트 수와 줄 수(4801, 243), 다이제스트 다섯 자리.
   - `hbs_catalog.md`는 17.2절과 22절(13행, 25행)을 고쳤다.
   - `hbs_sim.md`는 13절만 고쳤다: 13.6, 13.9의 13행, 13.14의 9a~9d행.
3. **앱 자리.**
   - 새 함수 `hbs_files::app_places(executable) -> AppPlaces { folders: Result<AppFolders, AppFolderError>, product_packs }`. `KnownFolder`와 상수 `APP_FOLDER`, `PRODUCT_PACKS`가 함께 생겼다.
   - 폴더는 `SHGetKnownFolderPath`를 플래그 없이 불러 얻는다. 그래서 아무것도 만들지 않는다.
   - 실패는 `Call { folder, code, detail }`이다. fallback 폴더와 환경 변수 읽기는 없다. Windows가 아닌 시스템에서는 `NoCall`이다.
   - 제품 팩 자리는 `executable.with_file_name("packs")`이다.
   - `hbs_files.md`에 30절이 새로 생겼고 14절과 28절을 고쳤다.
4. **범위 패치의 규칙 (a)~(d)**를 `hbs_files.md` 21절에 적었다.
5. **`group_command`.**
   - 마디를 읽은 문서 `&TextDocument`를 받는다. 그래서 줄 번호가 그 파일의 실제 줄 번호다.
   - 새 갈래 `GroupCommandError::Param { line, diagnostic: Box<Diagnostic> }`: 범위나 기본값에 값이 없는 `param` 줄.
   - 새 갈래 `NotInDocument`: 마디의 줄이 그 문서에 없을 때. 줄 번호를 지어내지 않는다.
   - 고친 문서: `hbs_catalog.md` 23.1절, 23.6절, 23.12절 26~27행, 24절 15~16행.
6. **16.6절 "열거 필드는 그 열거의 낱말을 변수보다 먼저 읽는다"**를 규칙으로 적었다.
   - 쌍둥이 읽기의 `value`에서는 이 규칙이 빠져 있었다. S2-N6이 읽기 이름 대신 키 `value`로 필드를 찾았기 때문이다.
   - `crates/hbs_catalog/src/twin.rs`에서 고쳤다.
7. `hbs_catalog.md` 16.4절의 예 `demo.speed`를 `acme.speed`로 바꿨다.

### S2-C4 마무리

- **커밋**: `f0574a8143d9e987029084616a4618516f6f6dba`(`6ccb9a2` 위). 핵심 gate PASS.

**한 일**

1. **`crates/hbs_sim/tests/premises_s2/mod.rs`의 `the_debugger_twin_has_the_state_machine_tables_and_halted_event`.** 바꾼 것은 기대뿐이다. 근거는 `hbs_sim.md` 13.6절의 `Dh`, `Dr`과 `hbs_catalog.md` 17.2절이다.
   - 상태 변수는 `state`, `image`, `reset_mode`이고 모두 처음 값과 함께 본다.
   - 동작 항목의 차례는 `connect disconnect reset halt go load`다.
   - `reset` 항목의 `set`은 `reset_mode = {mode}` 하나다. `emit`, `put`, `later`는 비었다.
   - `reset`의 인자 `mode`는 `(halt|run)`의 열거다. 한계 종류와 기본값이 없다. 13.14절의 9d행이 이것에 기댄다.
   - 쌍둥이 규칙은 파일 차례로 정확히 `Dh`, `Dr` 둘이다. 각 규칙에는 조건 하나(`reset_mode == halt` 또는 `run`), `set`(`state = halted` 또는 `running`, 그리고 `reset_mode = none`), 빈 `emit`이 있다.
   - 기대한 `TwinRule`은 `hbs_script::fixtures::{condition, compare, word}`로 손으로 지었다.
   - "항목 없음" 목록에서 `reset`을 뺐다. 남은 것은 `wait_halt`, `write32`, `step`이다.
2. **`hbs_bench` 주석 둘에서 데모 팩의 이름을 뺐다.** 둘 다 S2-N7이 쓴 것이다.
   - `crates/hbs_bench/src/dut_file.rs` 404줄: `demo.fan`을 `acme.chamber`로 바꿨다. `hbs_schema.md` 5절에 있는 `TypeName`의 예다.
   - `crates/hbs_bench/src/project.rs` 152줄: `demo`를 `supply`로 바꿨다. 예제 프로젝트 `hbstudio.toml`의 `[type]` 키다. 함께 든 `"acme.relay8"`은 그 파일의 `[pack]` 키다.
3. **`docs/interfaces/demo-pack.md` 5절의 S2-C4 항목을 지금의 검색 결과로 고쳤다.**
   - `hbs_bench`(`src`)에는 이제 없다.
   - 남은 `hbs_schema/src/unit.rs` 31줄은 main에서 S2-C3 행 h1이 고쳤다. 이 가지에서는 손대지 않았다.
4. `cargo fmt --all`을 돌렸다(바뀐 것 없음). 핵심 gate를 통과시킨 그대로 커밋했다.

**계획과 달라진 곳과 이유**

- **`demo-pack.md` 5절도 고쳤다.** 이 행의 할 일 목록에는 없었다.
  - 첫 실행이 쓴 항목은 "남은 자리는 `hbs_bench`의 두 주석"이라고 적고 있었다. 주석을 고친 뒤 그 글을 두면 문서가 틀린다(결정 17절).
  - 경로는 범위의 `path`에 있다.
- **시험이 지시의 네 가지 말고 둘을 더 본다.** 둘 다 표가 기대는 fixture 사실이다.
  - `reset` 항목에 사건, `put`, `later`가 없다는 것. 13.9절 13행과 13.14절 9a~9c행이 "사건 없음"이다.
  - `reset` 인자의 꼴. 9d행이 기댄다.

**주도 세션에 넘길 요청**: 아래 "리드에게 요청" 1~5.

## 수용 기준별 근거

1. **조각의 바이트.** 근거는 `hbs_files.md` 16.1절(갈래마다 발췌나 없는 이유), 29.1절, 29.6절 11~12행이다. 시험은 둘이다.
   - `hbs_catalog/tests/build::a_problem_about_a_file_carries_the_bytes_of_that_file`
   - `hbs_files/tests/registry_load::every_load_problem_about_content_makes_its_excerpt_from_its_own_bytes`
2. **`debugger@1`의 `reset`.**
   - 파일과 fixture가 같다는 자료 시험(쌍둥이의 값 포함): `hbs_catalog/tests/std_files`, `std_decode`.
   - `reset` 항목과 규칙: `hbs_catalog/tests/std_types::the_debugger_twin_turns_each_reset_mode_into_its_state`.
   - 13절 표의 사실: `hbs_sim/tests/premises_s2::the_debugger_twin_has_the_state_machine_tables_and_halted_event`(이 실행).
   - `hbs_sim.md` 13.14절에 두 모드의 행(9a `halt`, 9b `run`)과 9c, 9d가 있다. 13.9절 13행이 `boot.hbt`의 `reset`이다.
3. **다이제스트 다섯 자리.**
   - 첫 실행이 각 값을 Git Bash `sha256sum`과 `Get-FileHash`로 따로 계산했다.
   - 이 실행에서 `debugger.type.toml`을 `sha256sum`으로 다시 쟀다. `bc5426d7…eb0df`, 4801바이트, 243줄로 같았다.

   | 무엇 | 다이제스트 |
   |---|---|
   | `debugger.type.toml` | `bc5426d7dd8b5c96f12225cb8e0bd6e9ac4861c01a81dc27381c59c1247eb0df` |
   | pack std | `cda20240ff301cd798ec25d42fc816d967193d7d4dcec3fed88bd955aacad17f` |
   | registry std | `666839687b3ee182418b49f4f44f6c477f0f1ade4ad8ad7c19f43d28b6c0cdb9` |
   | registry example | `3717f3f86d2baca66ebbd0704b806f4f07dc354d649d56ebfed12d9f58a1e89e` |
   | registry demo | `c934b114643ddaabfb62f63289f8c19602cb9e19dd784dd002b9c1b5c8ada52a` |

   적힌 자리는 `std.txt`, `registry.txt`, `demo.txt`, `hbs_files.md` 29.4절, `demo-pack.md` 4절, `hbs_catalog.md` 17.3절, fixture 함수다.
4. **팩 id `demo`.** 이 커밋에서 `demo-pack.md` 5절의 검색을 돌렸다. 결과는 두 곳이다.
   - `crates/hbs_run_store/src/units.rs` 67~104줄: `#[cfg(test)]` 모듈(49줄부터) 안이라 허용된다.
   - `crates/hbs_schema/src/unit.rs` 31줄: 이 가지의 기준 커밋에 있다. main(`50791db`)에서는 이미 `acme.speed`라서 병합하면 없어진다.

   `hbs_catalog.md`의 예와 std 팩에는 없다.
5. **앱 자리와 패치 규칙.** 패치 규칙 (a)~(d)는 `hbs_files.md` 21절에 있다. 앱 자리의 시험:
   - `hbs_files/tests/places`: 폴더의 꼴만 보고 실제 경로는 단언하지 않는다.
     - `the_app_folders_are_hbstudio_in_the_roaming_and_the_local_known_folder`
     - `asking_for_the_places_creates_no_folder`
     - `the_product_pack_place_is_packs_beside_the_executable`
     - `the_places_have_their_listed_shape`
   - `src/places.rs`의 단위 시험:
     - `the_folders_are_hbstudio_under_each_known_folder`
     - `a_failed_call_is_the_answer_and_the_product_place_stays`
     - `the_call_for_an_unknown_folder_id_is_its_failure`: 모르는 폴더 id로 실제 호출을 한다.
6. **핵심 gate PASS.** 범위의 `crate` 줄로 하류 크레이트도 돌았다. 실패와 무시는 0이다.

   | 크레이트 | 시험 수(lib/main + 통합) |
   |---|---|
   | `hbs_bench` | 3 + 200 |
   | `hbs_catalog` | 1 + 209 |
   | `hbs_cli` | 49 + 1 + 88 |
   | `hbs_engine` | 76 |
   | `hbs_files` | 3 + 132 |
   | `hbs_plan` | 1 + 35 |
   | `hbs_sim` | 1 + 124, 문서 시험 2 |
   | `hbs_simhost` | 1 + 29 외 |

첫 실행이 더한 그 밖의 시험:
- `hbs_catalog/tests/commands::group_command_of_a_param_line_without_a_value_names_the_line_and_the_finding`
- `hbs_catalog/tests/commands::group_command_of_a_node_not_from_the_document_is_not_in_the_document`
- `hbs_catalog/tests/schema::a_twin_reading_reads_a_word_of_its_enumeration_before_a_variable`

## 설계 결정과 이유

결정 30절이 1~4를 받아들였다.

1. **`reset`은 `reset_mode`와 규칙 둘로 했다. 꼴은 넓히지 않았다.**
   - 동작 항목에는 갈래가 없다(22절 13행).
   - `state = {mode}`를 바로 쓰면 `state` 읽기가 목록 밖 낱말 `halt`를 내어 `Mismatch`가 된다(`hbs_sim.md` 5.4절).
   - 규칙은 쉼에서 살아 있음이 될 때 한 번 적용되고, `reset_mode`를 되돌려 다시 쉰다. 그래서 같은 모드를 다시 불러도 다시 적용된다(9c행).
   - `halted{reason}`의 낱말에는 리셋이 없다. 그래서 사건을 지어내지 않았다.
2. **바이트를 조각과 문제 모두에 싣는다.**
   - 조각에만 두면 `build` 뒤의 `RegistryProblem::Pack`에 바이트가 없다. 레지스트리만 가진 쪽은 발췌를 짓지 못한다.
   - `hbs_catalog`은 `Excerpt`를 이름 짓지 못한다.
3. **`group_command`는 `&TextDocument`를 받는다.** 줄 id를 돌려주면 부르는 쪽마다 같은 대응을 다시 지어야 한다. 문서에 없는 마디는 `NotInDocument`로 답한다.
4. **`app_places`는 폴더를 만들지 않는다.** 플래그 없는 호출이기 때문이다.
   - 폴더 둘은 함께 있거나 함께 없다.
   - 제품 팩 자리는 언제나 지어진다.
   - Windows가 아닌 대상의 답은 `NoCall`이다(WU-8).
5. **UTF-8이 아닌 매니페스트와 타입 파일은 `NotText`다.** 명령 파일과 같게 했다.
6. **(이 실행) premises 기대는 손으로 지은 `TwinRule` 전체다.** `when.len()`만 보면 halt와 run이 뒤바뀌어도 잡지 못한다. 9a·9b행이 바로 그 대응이다. `hbs_script::fixtures`는 `activations` 시험도 쓴다.
7. **(이 실행) 주석의 새 예는 계약 문서에 이미 있는 이름이다.** `acme.chamber`, `supply`, `"acme.relay8"`이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C4\scope.txt base=64e08a27d901741ca866a4ef59d21e097ab9cdb4; 32 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 32 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 287 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 356 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1121 files outside legacy/ (1119 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 148 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_files, hbs_sim]; crate entries [hbs_catalog, hbs_files, hbs_plan, hbs_sim, hbs_engine, hbs_simhost, hbs_cli, hbs_bench]; readers of changed files [hbs_catalog (fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s2/packs/std/types/debugger.type.toml)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 792 file(s) from 34 dep-info file(s); none under legacy/, every .rs file scanned; 225 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 실행의 gate 전체 기록은 `D:\hbstudio-wt\n1\target\c4-gate2.txt`다. 첫 실행의 FAIL 기록은 `D:\hbstudio-wt\n1\target\c4-gate.txt`다.

## 계약과 다른 점, 남은 것

- **수용 기준 4**: 이 가지에는 `crates/hbs_schema/src/unit.rs` 31줄이 남아 있다. 브리프대로 손대지 않았다. main에서 고쳐졌으므로 병합하면 없어진다.
- **전체 gate**: `Cargo.lock`이 바뀌었다. gate가 적었듯 고른 크레이트 밖은 전체 gate가 본다.
- **본문은 다른 꾸러미의 몫이다.**
  - `reset` 규칙의 실제 고르기를 시험으로 옮기는 것은 S2-N10이다. 이 단계의 `hbs_sim`은 세계 `E`를 짓지 않는다.
  - 29.1절의 적재기 본문과 21절의 패치 본문은 S2-N8이다.
- **첫 실행의 FAIL 원인은 풀렸다.** `hbs_sim` 124개가 모두 통과한다.

## 의존성과 lock 변경

- **첫 실행**:
  - `crates/hbs_files/Cargo.toml`(보호, `protected` 줄에 있음)에 `[target.'cfg(windows)'.dependencies] windows = { version = "=0.62.2", features = ["Win32_System_Com", "Win32_UI_Shell"] }`를 더했다.
  - `Win32_UI_Shell`은 `SHGetKnownFolderPath`와 폴더 id에, `Win32_System_Com`은 `CoTaskMemFree`에 쓴다.
  - `Cargo.lock`(보호)은 `hbs_files` 항목에 `"windows 0.62.2"` 한 줄만 늘었다. `cargo update`는 쓰지 않았다.
  - `cargo deny`의 licenses와 sources는 ok다.
- **이 실행**: 의존성과 lock을 바꾸지 않았다.

## 리드에게 요청

1. **브리프에 넣을 것.** 결정 30절에 이미 적혀 있는 것을 빠짐없이 다시 적는다.
   - 새 `group_command` 시그니처(`&TextDocument`, `Param`, `NotInDocument`): S2-N9a, S2-CGb3.
   - 29.1절의 적재 규칙(문제의 바이트, 매니페스트와 타입 파일의 `NotText`, `TypeFilePart::text`)과 21절의 패치 규칙: S2-N8.
   - `reset` 규칙 둘과 `hbs_sim.md` 13.9절 13행, 13.14절 9a~9d행: S2-N10.
   - `hbs_files::app_places`: S2-G3b, S2-N16a.
2. **결정 행의 확인.** 대상은 `hbs_catalog.md` 22절 25~26행과 23.12절 25~27행, `hbs_files.md` 28절 17~18행과 29.6절 11~12행이다.
3. **병합할 때 겹치는 문서.**
   - `demo-pack.md`는 S2-C3의 범위에도 있다(결정 29절의 3, 3.7절). 이 꾸러미는 4절과 5절만 고쳤다.
   - `hbs_sim.md`는 이 꾸러미가 13절, S2-C3이 17~27절을 고친다.
   - `hbs_schema/src/unit.rs`의 고침은 main 쪽에서 온다.
4. **전체 gate.** `Cargo.lock`이 바뀌었으므로 병합 전에 전체 gate를 돌린다.
5. **`demo-pack.md` 5절 고침을 받아들일지 정해 달라.** 이 실행의 할 일 목록 밖이지만 범위 안이고, 이유는 "계획과 달라진 곳"에 있다.

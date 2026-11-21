# S2-G11 보고
- rev: 14 | package: S2-G11 | status: blocked
- branch: pkg/S2-G11 | commit: d70ab420f075d9ae284f4085d7c5e718aa236051 | gate: FAIL

## 변경 요약

### 본문

- **커밋**: `d70ab420f075d9ae284f4085d7c5e718aa236051`(base `94d86c4`). 이 행은 혼자 했다. 작업 트리는 깨끗하다.
  - 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌렸다.
  - inputs부터 clippy까지는 통과했다. tests 단계는 범위 밖 시험 둘에서 FAIL이다("계약과 다른 점, 남은 것").
- **한 일**
  1. **레지스트리 층과 벤치 층**(새 파일 `src/derived.rs`, 27.32의 1).
     - `.hbt`의 레지스트리 층: 닫힘(`close_imports`와 `read_import`)과 레지스트리의 팩 그룹 파일 모두로 `hbs_plan::build`를 프로필 없이 부른다. 그 `diagnostics()`에서 해석의 진단을 하나씩 뺀 나머지가 이 층의 발견이다.
     - 벤치 층: `build`를 다시 부른다. 넣는 것은 셋이다.
       - 문맥의 프로필(`read_profile_chain`, `decode_dut_layer`, `resolve_profile`)
       - 그 프로필의 절차 파일
       - 목록의 프로필(`listed_profiles`의 이름마다 S2-N16a의 `profile_beside`)
     - 벤치 층의 발견은 그 진단에서 프로필 없는 계획의 진단을 하나씩 뺀 나머지다.
     - 층이 돌지 않는 이유:
       - `NoDutProfile`
       - `DutProfileNotLoaded(Chain | Findings)`
       - `ProfileNotLoaded { name, problem }`. 이때 `dut-profile-unknown`은 내지 않는다.
       - `RegistryLoading`과 `ProjectFile`. 두 층 모두 같은 이유다.
     - `plan`은 세 층이 `Done`일 때 벤치 층의 계획이다.
     - TOML 종류는 그 종류의 복호기를 레지스트리 단위 표로 부른다.
       - 복호기에 주는 이름: 프로필은 `profile_name_of`, 매니페스트는 폴더 이름, 벤치는 `None`.
       - 나무가 없으면 `NotToml`이고, 벤치 층은 `NotThisKind`다.
     - 팩의 표시는 이 문서의 `uses` 줄의 타입과 `call` 줄의 팩 그룹에서 본다. 상태가 `Product`도 `Enabled`도 아닌 팩만, 레지스트리 차례로 낸다.
  2. **문서 옆의 파일**(새 파일 `src/beside.rs`, 27.31의 7).
     - 입력 세대 하나 동안 쥐는 표 하나를 분석과 완성이 함께 쓴다. 결정 28절의 2에 대한 답이다.
     - 표가 쥐는 것: import의 답, 프로필 사슬, 절차 파일, 정규 경로.
     - 글자를 칠 때는 다시 읽지 않는다. `inputs`에는 읽은 파일마다 다이제스트가 있다.
     - `unsaved_inputs`와 `UnsavedInputs`는 입력의 정규 경로를 저장 안 된 열린 문서의 파일과 견준다.
  3. **분석 서비스**(`analysis.rs`, `text_layer.rs`).
     - 위 둘을 배경 일에 이었다.
     - 결합하지 않는 이유를 키 옆에 쥔다. 그래서 `RegistryLoading`에서 `ProjectFile`로 이유만 바뀌어도 다시 분석한다.
       - 이렇게 하지 않으면, 첫 짓기가 쓸 수 없는 프로젝트 파일로 끝날 때 문서가 `RegistryLoading`에 머문다.
     - 문맥은 스냅샷 전체를 쥔다.
     - `LayerReason::NotInThisStage`를 지웠다. 크레이트에 단계 표지가 남지 않는다.
     - TOML 나무는 한 번만 해석하고, 텍스트 층과 복호기가 나눠 쓴다.
  4. **완성**(`completion.rs`, 27.33의 3). 요청한 때의 문맥 프로필과 그 절차 파일을 쓴다. 풀지 못하면 `None`이다.
  5. **계약 변경**(결정 28절의 1). `problems()`가 다른 짓기는 새 값과 새 세대를 낸다(`registry.rs`, 27.30의 6).
  6. **시험**(`tests/derived/`, 22개). 27.36의 사례 목록을 모두 덮는다.
     - `layers`
       - 말뭉치 `boot.hbt`와 `cycle.hbt`의 두 층. 두 층을 합치면 `error_corpus()`의 결합 줄과 같다.
       - 예제 테스트 여섯의 계획 일곱과 데모 `fan.hbt`의 계획 글이 기준 계획 글과 같다.
       - `suite.hbt`의 벤치 발견.
       - 층이 돌지 않는 이유마다 한 시험.
       - 문맥이 바뀌면 낡음이 되었다가 다시 현재가 된다.
     - `toml`: 복호기에 주는 이름, TOML 종류 모두, `NotToml`, `NotToml`이 레지스트리의 이유보다 먼저라는 것.
     - `beside`: 입력과 다이제스트, 글자를 칠 때 다시 읽지 않음, `unsaved_inputs`와 `UnsavedInputs`, 저장 뒤의 낡음, 절차 파일.
     - `packs`: 팩의 표시 다섯 경우.
     - `complete`: 표의 `EcuA` 경우 전부.
       - `a_role_without_uses`는 빠진 `uses` 줄을 같은 이력 걸음에 넣고, 되돌리기 한 번이 둘 다 되돌린다(결정 29절의 2).
       - 쓸 수 없는 프로필이면 `uses` 줄의 역할만 나온다.
     - `problems`: 문제만 바뀐 짓기의 새 값과 새 세대.
  7. **문서**(`hbs_workspace.md`).
     - 고친 곳: 머리의 상태, 27.28의 상태, 27.30의 6, 27.36의 표 한 줄, 27.37의 "S2-G11 뒤".
     - 새 27.40: 본문, 구현과 시험, 바뀐 기존 시험, 읽기 1~14, 시험하지 않은 것, 묻는 것 1~6.
- **계획과 달라진 곳과 이유.** 계약의 표면과 fixture는 고치지 않았다. 계약 변경은 결정 28절의 1 하나다. 글자가 정하지 않은 곳은 27.40의 읽기에 적었다. 요점은 넷이다.
  1. 팩 그룹 파일은 계약대로 모두 준다. 명령줄은 닿는 것만 주므로, 팩 그룹을 부르지 않는 테스트는 계획 글의 `file` 줄이 다를 수 있다(읽기 2).
  2. 절차 파일을 쓸 수 없으면 그 프로필을 쓰지 않는다(`DutProfileNotLoaded`). `ProfileProblem`에 그 갈래가 없어 `ChainError`의 갈래를 빌렸다(읽기 4).
  3. 벤치 파일의 복호기에는 이름을 주지 않는다(`None`). `hbs_files`에 벤치 파일의 이름을 짓는 함수가 없고, 이 크레이트는 파일 이름의 무늬를 갖지 않는다(읽기 6).
  4. 이유만 바뀐 키도 다시 분석한다. 그 사이 `freshness`는 `Current`로 답한다(읽기 10).

## 수용 기준별 근거

1. **계획 1.2절 "contract 27, part 3"의 사례마다 시험이 있다.** `tests/derived/`의 22개가 모두 통과한다.
   - 파생 계획: `the_plan_is_the_bench_layer_s_when_all_three_ran`
   - 레지스트리 층과 벤치 층의 진단: `the_registry_layer_is_the_binding_without_a_profile`, `the_bench_layer_is_what_the_profile_adds`, `toml::*`
   - `duts` 줄이 부르는 프로필이 공급되거나, 무엇이 없는지 말한다: `cycle.hbt`의 `ecu_b`, `a_listed_profile_that_is_missing_is_said_so`
   - 문맥이 바뀌면 낡음을 거쳐 현재가 된다: `a_context_change_makes_the_bench_layer_stale_then_current`
   - 입력이 없는 층은 `Unavailable(이유)`다:
     - `a_context_profile_that_cannot_be_used_is_said_so`
     - `a_project_file_that_cannot_be_used_binds_nothing`
     - `a_first_build_with_a_project_file_problem_is_analysed_again`
     - `a_toml_document_that_is_no_tree_has_nothing_to_decode`
     - `no_tree_comes_before_the_reason_of_the_registry`
   - **변이 확인.** 변이 열다섯을 넣었고 모두 위 시험이 잡았다. 도구와 기록은 `D:\hbstudio-wt\g1\target\s2g11\mut\`에 있고, 원본은 되돌렸다.
     - 해석의 진단을 빼지 않음
     - 벤치 층에서 해석의 진단만 뺌
     - 목록의 프로필을 주지 않음
     - 프로필과 매니페스트에 이름을 주지 않음
     - 입력을 한 번씩으로 줄이지 않음
     - 절차 파일을 읽지 않음
     - 표를 쓰지 않고 다시 읽음
     - 이유만 바뀐 것을 무시함
     - 정규 경로 대신 경로 글로 견줌
     - 저장 안 됨이 바뀌어도 다시 세지 않음
     - `problems()`를 견주지 않음
     - 완성에 프로필을 주지 않음
     - `call` 줄의 팩을 보지 않음
     - TOML에서 레지스트리의 이유를 `NotToml`보다 먼저 봄
   - 변이 하나("세 층이 `Done`일 때만"의 거름을 지움)는 동작이 같았다. 계획은 벤치 층만 짓기 때문에 그 거름이 남는 코드였다. 그래서 거름을 지웠다.
2. **크레이트에 단계 표지가 없다. 하류 시험과 핵심 gate가 통과한다.**
   - 단계 표지: `src/*.rs`에 `NotInThisStage`가 없다.
   - `hbs_view_source`: 시험 110개가 모두 통과한다.
   - `hbstudio`: 103개 가운데 1개가 실패한다.
   - 핵심 gate: tests 단계에서 FAIL이다.
   - 실패는 모두 범위 밖 시험이 옛 답을 고정해서다(아래).

## 설계 결정과 이유

- **두 번 결합하고 그 차를 낸다.** 진단에 층을 적는 칸이 없어서다(27.38의 읽기 5).
  - 차는 범위로 묶은 표로 구한다. 빼는 쪽의 진단 하나가 같은 진단 하나를 지운다.
  - 두 목록의 길이를 곱한 만큼 견주지 않는다.
- **문서 옆의 파일의 표를 하나로 했다**(`Beside`). 완성이 쥐던 import 표를 넓혀 분석과 나눠 쓴다.
  - 입력 세대가 오르면 비운다. 다른 세대의 일이 읽은 것은 놓지 않는다.
  - 정규 경로도 표에 쥔다. 그래서 글자를 칠 때 IO가 없다.
- **키 옆에 결합하지 않은 이유를 쥔다**(`Want`). 계약의 키를 바꾸지 않고, 이유만 바뀐 경우를 다시 분석하려는 것이다.
- **`UnsavedInputs`는 `Updated` 다음에 낸다.** 집합은 발행하기 전에 구해 둔다. 그래서 `Updated`를 받은 쪽이 `unsaved_inputs`를 물으면 이미 새 집합이다.
- **TOML 나무는 한 번 해석한다.** 텍스트 층과 복호기가 같은 `parse_toml` 결과를 쓴다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 893 file(s) from 25 dep-info file(s); none under legacy/, every .rs file scanned; 328 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] FAIL [tests]: cargo test failed (exit 101)
```

- 앞 단계(inputs, toolchain, paths, format, layers, scans, dependencies)는 통과했다. paths는 바뀐 경로 15개를 모두 허용했다.
- tests 단계에서 실패한 것은 `hbs_workspace`의 `analysis::text` 시험 둘이다(290 통과, 2 실패).
- gate는 그 실패에서 멈춰 `hbstudio`의 시험을 돌리지 않았다. `hbstudio`의 실패 하나는 따로 돌린 하류 시험에서 보았다.
- 전체 기록: `D:\hbstudio-wt\g1\target\s2g11\gate.log`

## 계약과 다른 점, 남은 것

- **다른 점**: 계약 변경 하나(27.30의 6, 결정 28절의 1). 그 밖의 읽기는 27.40에 있다.
- **남은 것: 범위 밖 시험 셋이 바뀐 동작의 옛 답을 고정한다.** 계획 G-16이 막으려던 경우다. 범위 안의 일은 다 했다. 바꿀 기대는 시험마다 아래와 같다.
  1. **`crates/hbs_workspace/tests/analysis/text.rs:98`**, `the_first_analysis_of_the_example_is_its_text_layer`
     - 지금 단언: `assert_eq!(analysis.findings, done.findings)`
     - 관찰: `ANALYSIS_TEXT`의 `main.on`(52..59)에 레지스트리 층의 경고 둘(`energize-unset`, `left-held`)이 더 있다.
     - 바꿀 기대: 텍스트 층의 발견(`layer == CheckLayer::Text`)만 `done.findings`와 견준다.
  2. **`crates/hbs_workspace/tests/analysis/text.rs:193`**, `a_toml_document_has_the_tokens_and_tables_of_its_tree`
     - 지금 단언: `assert!(analysis.findings.is_empty())`
     - 관찰: `board.dut.toml`의 글에 DUT 층 복호기의 발견이 있다(`key-missing` 넷, `name-invalid`, `value-type`, `key-unknown` 셋).
     - 바꿀 기대: 텍스트 층의 발견이 없다는 것만 본다. 예: `all(|f| f.layer != CheckLayer::Text)`
  3. **`crates/hbstudio/tests/scenario/commands.rs:146~151`**(실패는 159행), `the_diagnostic_commands_go_to_the_next_and_the_previous_mark`
     - 지금: 표식의 시작을 텍스트 층의 발견에서만 모은다. 원문 뷰는 모든 층의 발견에 표식을 그린다.
     - 관찰: "next from the start"가 52(레지스트리 층의 `main.on`)이고, 시험의 기대는 62다.
     - 바꿀 기대: 텍스트 층으로 거르는 `.filter`를 지운다.
       - 그러면 시작은 [52, 62, 104]이고 first는 52, last는 104다. 세 단언이 그대로 선다.
       - 머리 주석의 "two marks"도 고친다.
- **시험하지 않은 것**
  - 경로가 유니코드가 아닌 문서의 import. 그런 이름을 만들 수단이 없다. 이 경우 그 import 줄은 `import-missing`이 된다.
  - 사슬의 파일을 `parse_toml`이 거절하는 경우. `read_profile_chain`이 같은 바이트를 먼저 거절하므로 생기지 않는다.
  - 절차 파일의 경로 규칙 거절과, UTF-8이 아닌 절차 파일. 없는 절차 파일은 시험했다.
  - 정규 경로를 짓지 못한 입력.
  - 팩 표시에서 `Product`와 `Enabled` 상태를 거르는 것. 2단계에는 그 상태의 팩을 만들 수단이 없다.

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. **범위 밖 시험 셋을 고쳐 달라**("남은 것"의 1~3). 고친 뒤 핵심 gate를 다시 돌려 달라.
2. **계획 입력의 팩 그룹 파일**(27.40의 묻는 것 1)
   - 계약은 레지스트리의 팩 그룹 파일을 모두 주고, 명령줄은 `call` 줄이 닿는 것만 준다(`hbs_cli.md` 20.17의 3).
   - 그래서 팩 그룹을 부르지 않는 테스트(예: 데모의 `fan_limit.hbt`)는 계획 글의 `file` 줄이 명령줄의 것과 다르다.
   - 같게 하려면 닿는 팩 그룹을 고르는 함수 하나가 N 차선에 있어야 한다.
3. **절차 파일을 쓸 수 없는 이유의 갈래**(묻는 것 2). `ProfileProblem`에 `Procedures(InputError)` 같은 갈래를 둘지 정해 달라. 지금은 `ChainError`의 갈래를 빌려, 사슬의 오류처럼 보인다.
4. **벤치 파일의 이름 함수**(묻는 것 3). `hbs_files`에 프로필의 `profile_name_of` 같은 벤치 파일용 함수가 생기면, 그 이름을 `decode_bench`에 준다.
5. **이유만 바뀐 키**(묻는 것 4). `AnalysisKey`에 결합하지 않은 이유를 실을지 정해 달라. 계약 27의 변경이다.
6. **경로가 유니코드가 아닌 문서의 import**(묻는 것 6). 지금은 `import-missing`이라는, 사실과 다른 발견이 된다.
7. **27.40의 읽기 1~14를 받아들이거나 고쳐 달라.** 특히 볼 것:
   - 2: 팩 그룹 파일을 모두 준다.
   - 4: 절차 파일을 쓸 수 없으면 그 프로필을 쓰지 않는다.
   - 5: `NotToml`이 레지스트리의 이유보다 먼저다.
   - 6: 매니페스트에는 폴더 이름, 벤치 파일에는 `None`을 준다.
   - 10: 이유만 바뀐 키.
8. **보고 파일.** Write 도구가 `report.md`를 쓰는 것을 막았다. 이 내용을 `D:\hbstudio-wt\coord\packages\S2-G11\report.md`로 저장해 달라.

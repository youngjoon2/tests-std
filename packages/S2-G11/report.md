# S2-G11 보고
- rev: 14 | package: S2-G11 | status: done
- branch: pkg/S2-G11 | commit: 83b482bfdc10ea05b0d8779b9a1a5b089919405a | gate: PASS

(첫 실행 `d70ab42`는 gate FAIL이었다. 아래 "본문"은 그 실행의 기록이고, "본문 2"가 같은 가지에 더한 커밋이다. 머리, 수용 기준 2, gate 출력, 남은 것, 요청은 본문 2 뒤의 사실로 고쳤다.)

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

### 본문 2

- **커밋**: `83b482bfdc10ea05b0d8779b9a1a5b089919405a`(부모 `d70ab42`). 이 행은 혼자 했다. 커밋한 뒤 깨끗한 작업 트리에서 핵심 gate를 돌렸고 PASS다. 작업 트리는 깨끗하다.
- **한 일**
  1. **앞 꾸러미의 시험 셋**(S2-CG 결정 32절이 범위에 더한 두 파일). 첫 보고의 "남은 것" 1~3대로 바꿨다. 다른 단언은 그대로다.
     - `crates/hbs_workspace/tests/analysis/text.rs`, `the_first_analysis_of_the_example_is_its_text_layer`(98행).
       - 바꾼 것: `findings` 전체 대신 텍스트 층의 발견(`layer == CheckLayer::Text`, 발행한 차례)을 `analysis_example().done.findings`와 견준다.
       - 근거: `done`의 발견은 텍스트 층의 둘뿐이다(27.36의 표). `ANALYSIS_TEXT`의 `main.on`에는 레지스트리 층의 경고 `energize-unset`, `left-held`가 있다. 이 시험은 S2-G8의 것이고 레지스트리 층과 벤치 층을 보지 않는다(계획 10.2, G-16, 27.36의 "분석").
     - 같은 파일, `a_toml_document_has_the_tokens_and_tables_of_its_tree`(193행).
       - 바꾼 것: "발견이 없다"를 "텍스트 층의 발견이 없다"로. 텍스트 층의 발견을 모아 빈 목록과 견준다. 실패하면 그 발견이 보인다.
       - 근거: TOML 문서의 텍스트 층에는 발견이 없다(27.32의 2). `board.dut.toml`의 글에 대한 DUT 층 복호기의 지적(`key-missing` 넷 등)은 레지스트리 층의 것이다. 그 지적은 `derived`의 `toml`이 본다.
     - `crates/hbstudio/tests/scenario/commands.rs`, `the_diagnostic_commands_go_to_the_next_and_the_previous_mark`.
       - 바꾼 것: 표식의 시작을 모을 때 텍스트 층으로 거르는 `.filter`를 지웠다. 쓰지 않게 된 `CheckLayer` 가져오기도 지웠다. 머리 주석의 "two marks"는 "marks at more than one place"로 고쳤고, 모든 층의 표식이라는 이유를 적었다.
       - 근거: 원문 뷰는 층과 상관없이 발견마다 표식을 그린다(`hbs_view_source.md` 9.4의 2, `decorations_of`). 다음 진단과 이전 진단은 그 표식 위를 움직인다(`hbs_ui.md` 28.7). 시작은 52(레지스트리 층의 `main.on`), 62, 104이다. first는 52, last는 104이고 세 단언이 그대로 선다.
  2. **절차 파일의 이유 갈래**(결정 32절의 3, 계약 27의 작은 변경).
     - 새 표면(`analysis.rs`, `lib.rs`가 넘겨줌): `ProfileProblem::Procedures(ProcedureProblem)`.
     - 새 타입 `#[non_exhaustive] pub enum ProcedureProblem` 의 갈래 둘:
       - `Input(InputError)`: 경로 규칙의 거절(`PathForm`, 쓴 글 그대로), 읽지 못한 파일(`Read`)
       - `NotText { path: Arc<Path>, valid_up_to: usize, excerpt: Option<Box<Excerpt>> }`: UTF-8이 아닌 바이트
     - `derived.rs`의 `procedure`가 세 실패를 이 갈래로 낸다. `ChainError`의 갈래는 더 빌리지 않는다.
     - 문서(`hbs_workspace.md`)
       - 27.29의 블록에 두 줄을 적었다. 27번 머리의 상태 문장에 블록에 더한 것을 적었다. `#[non_exhaustive]` 목록에 `ProcedureProblem`을 더했다.
       - 27.38 읽기 5에 셋째 갈래를 적었다. 27.37에 결정 32절의 예외를 적었다.
       - 27.40: 계약 변경은 둘, 읽기 4를 새로 씀, "바뀐 기존 시험" 셋과 근거, 읽기가 받아들여졌다는 것, "시험하지 않은 것"에서 절차 파일을 뺌, "묻는 것"을 "물은 것과 그 답"(결정 32절의 1~5)으로.
     - 시험(`tests/derived/beside.rs`)
       - 고친 것: `the_procedure_file_of_the_profile_is_read_beside_it`의 없는 파일은 `Procedures(Input(Read { path }))`다. 레지스트리 층은 `Done`이고, `inputs`는 프로필 파일 하나다.
       - 새 시험: `a_procedure_file_that_cannot_be_used_is_its_own_reason`
         - 경로 규칙의 거절: `procedures = "절차\\a.hbt"`이면 `Procedures(Input(PathForm { text: "절차\a.hbt" }))`.
         - UTF-8이 아닌 절차 파일: `Procedures(NotText { path, valid_up_to: 28, excerpt })`. 발췌는 손으로 쓴 값이다: 2줄 11칸, `  wait 1 s\xFF`.
         - 두 경우 모두: 레지스트리 층은 `Done`, 벤치 층의 발견 없음, `plan` 없음, `inputs`는 프로필 파일 하나.
- **변이 확인.** 일곱 가지 변이를 넣었고 모두 잡혔다. 도구, 목록, 기록은 `D:\hbstudio-wt\g1\target\s2g11\mut2\`에 있다. 원본은 되돌렸다(`git status` 깨끗).
  - 경로 규칙의 거절을 `Chain(Input)`으로: 새 시험
  - 읽지 못한 파일을 `Chain(Input)`으로: `the_procedure_file_of_the_profile_is_read_beside_it`
  - UTF-8 아님을 `Chain(NotText)`으로: 새 시험
  - 발췌를 `None`으로: 새 시험
  - 레지스트리 층의 발견에 `Text` 층을 붙임: `analysis::text::the_first_analysis...`와 다른 다섯
  - TOML 복호기의 발견에 `Text` 층을 붙임: `analysis::text::a_toml_document...`와 `derived::toml`의 둘
  - 원문 뷰가 텍스트 층의 발견에만 표식을 그림(`hbs_view_source`의 `decorations_of`, 시험 동안만 바꿨다): `the_diagnostic_commands_go_to_the_next_and_the_previous_mark`
- **계획과 달라진 곳과 이유**
  1. **`ProcedureProblem`이라는 둘째 타입.** 결정은 "입력 오류를 가진 `Procedures`"다. 그러나 `InputError`에는 UTF-8이 아닌 바이트의 갈래가 없다(`Read`, `DigestMismatch`, `PathForm`).
     - `Read`의 `detail`에 글을 지으면 시스템의 글이 아닌 것을 시스템의 글로 보인다.
     - 그래서 `Procedures`가 `ProcedureProblem`을 지니고, 그 `Input(InputError)`가 입력 오류를 그대로 싣는다.
     - `NotText`는 `ChainError::NotText`와 같은 값이다. 경로만 이 크레이트의 꼴 `Arc<Path>`다(`FileFindings`, `AnalysisInput`과 같다).
  2. **UTF-8이 아닌 절차 파일은 `inputs`에 없다.** 읽었지만 쓰지 않은 파일이고, 사슬의 `NotText`도 `inputs`에 없다(읽기 4, 8).
     - `Documents`는 그런 파일을 열지 않는다(`OpenError::InvalidUtf8`). 그러므로 `unsaved_inputs`에도 닿지 않는다.
     - 시험이 이것을 고정한다.
  3. 목록의 프로필은 절차 파일을 읽지 않는다(A8). 그래서 `Procedures`는 `DutProfileNotLoaded`에만 나온다. 원문 뷰는 `DutProfileNotLoaded(_)`의 안을 보지 않으므로(`DUT 프로필을 읽지 못함`) 뷰를 고치지 않았다. 하류 시험이 통과한다.

## 수용 기준별 근거

1. **계획 1.2절 "contract 27, part 3"의 사례마다 시험이 있다.** `tests/derived/`의 23개(본문 22, 본문 2가 하나 더함)가 모두 통과한다.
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
     - 절차 파일의 세 이유(본문 2): `the_procedure_file_of_the_profile_is_read_beside_it`, `a_procedure_file_that_cannot_be_used_is_its_own_reason`
   - **변이 확인.** 본문 2의 변이 일곱은 "본문 2"에 있다. 본문의 변이 열다섯을 넣었고 모두 위 시험이 잡았다. 도구와 기록은 `D:\hbstudio-wt\g1\target\s2g11\mut\`에 있고, 원본은 되돌렸다.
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
2. **크레이트에 단계 표지가 없다. 하류 시험과 핵심 gate가 통과한다.** (본문 2 뒤, 커밋 `83b482b`)
   - 단계 표지: `crates/hbs_workspace/`에 `NotInThisStage`가 없다.
   - gate의 tests 단계에서:
     - `hbs_workspace`: 293개(단위 16개 따로)가 모두 통과한다.
     - `hbs_view_source`: 110개가 모두 통과한다.
     - `hbstudio`: 103개가 모두 통과한다.
   - 핵심 gate: PASS다.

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

본문 2의 커밋 `83b482bfdc10ea05b0d8779b9a1a5b089919405a`, 깨끗한 작업 트리에서 돌렸다. 요약부 원문:

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 893 file(s) from 25 dep-info file(s); none under legacy/, every .rs file scanned; 328 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- paths는 base 뒤에 바뀐 경로 17개를 모두 허용했다.
- 선택된 크레이트: 바뀐 파일의 주인 `hbs_workspace`, `hbstudio`, 그리고 범위의 크레이트 `hbs_view_source`, `hbstudio`.
- 전체 기록: `D:\hbstudio-wt\g1\target\s2g11\gate2.log`. 첫 실행의 FAIL 기록은 `gate.log`다.

## 계약과 다른 점, 남은 것

- **다른 점**: 계약 변경 둘이다.
  - 27.30의 6: 결정 28절의 1.
  - `ProfileProblem::Procedures(ProcedureProblem)`: 결정 32절의 3. 27.29의 블록과 27.40의 읽기 4에 적었다.
  - 그 밖의 읽기는 27.40에 있고, 결정 32절의 1이 받아들였다.
- **남은 것**
  - 첫 보고의 "남은 것" 1~3은 본문 2가 했다.
  - 범위 안에 남은 일은 없다.
  - 2단계의 한계로 둔 것: 팩 그룹 파일(결정 32절의 2).
  - 단계 전체 검토로 간 것: 벤치 파일의 이름, 유니코드가 아닌 경로의 import(32절의 4).
- **시험하지 않은 것**
  - 경로가 유니코드가 아닌 문서의 import. 그런 이름을 만들 수단이 없다. 이 경우 그 import 줄은 `import-missing`이 된다.
  - 사슬의 파일을 `parse_toml`이 거절하는 경우. `read_profile_chain`이 같은 바이트를 먼저 거절하므로 생기지 않는다.
  - 정규 경로를 짓지 못한 입력.
  - 팩 표시에서 `Product`와 `Enabled` 상태를 거르는 것. 2단계에는 그 상태의 팩을 만들 수단이 없다.
  - 절차 파일의 세 이유는 본문 2가 시험했다.

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`은 그대로다.

## 리드에게 요청

첫 보고의 요청은 결정 32절이 답했다.
- 1(범위 밖 시험 셋)과 3(절차 파일의 이유)은 본문 2가 했다.
- 2, 4, 5, 6은 결정대로 문서에 적었다(27.40의 "물은 것과 그 답").
- 7(읽기 1~14)은 받아들여졌다.
- 8(보고 파일)은 이번에는 이 파일에 직접 썼다.

본문 2의 요청:

1. **`ProcedureProblem`의 꼴을 받아들이거나 고쳐 달라**("본문 2"의 "달라진 곳" 1).
   - 결정의 글은 "입력 오류를 가진 `Procedures`"다. `InputError`에 UTF-8 아님의 갈래가 없어 `Input(InputError)`와 `NotText { path, valid_up_to, excerpt }` 둘을 가진 타입 하나를 더했다.
   - 새 공개 타입이므로 27.29의 블록에 적었다. `tests/surface/contract27b`는 범위 밖이라 그 타입의 trait 시험(`value::<..>()`)을 더하지 않았다. `Clone, Debug, PartialEq, Eq`는 `tests/derived`의 `assert_eq!`가 쓴다.
2. **원문 뷰의 글**(단계 끝의 문서 정리로). `hbs_view_source`는 `DutProfileNotLoaded(_)`를 모두 `DUT 프로필을 읽지 못함`으로 보인다. 그래서 프로필 사슬의 오류와 절차 파일의 오류가 같은 글이다. 절차 파일이라고 보일지는 `ux.md`와 원문 뷰의 몫이다. 이 꾸러미는 뷰를 고치지 않았다(G-16).
3. **27.40의 새 문장을 받아들이거나 고쳐 달라.** 읽기 4는 결정 32절의 3대로 고쳤다. 그 밖에 바뀐 것: "바뀐 기존 시험"의 근거, "물은 것과 그 답", 27.37과 27.38에 단 한 줄씩.

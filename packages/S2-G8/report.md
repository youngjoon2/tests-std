# S2-G8 보고
- rev: 14 | package: S2-G8 | status: done
- branch: pkg/S2-G8 | commit: 4969df2d88fc5554a57681b24bc6ce0e6f8bb570 | gate: PASS

## 변경 요약

### 본문

- **커밋**: `4969df2d88fc5554a57681b24bc6ce0e6f8bb570`(base `e0bfce4`). 이 행은 혼자 했다. 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌아 통과했다. 작업 트리는 깨끗하다.
- **한 일.**
  1. **레지스트리 공급**(`registry.rs`, `hbs_workspace.md` 27.30 전체).
     - 뿌리에서 프로젝트를 찾는다(`find_project(<뿌리>\hbstudio.toml)`). `hbstudio.toml`을 읽고, 해석하고, 복호한다. 결과는 `Read`, `Problem { Unreadable | NotToml | Decode }`, `NotFound`, `SearchFailed`, `NoFolder` 가운데 하나다.
     - 자리는 제품 자리와, 쓸 수 있는 프로젝트 파일이 있고 그 폴더가 있을 때의 프로젝트 자리다. 짓기는 `load_registry(&자리, 프로젝트, &[])`와 `Registry::build(조각, UnitTable::product())`다.
     - 내용 다이제스트는 `registry_content_digest`(고른 팩과 `pins()`)다.
     - 팩 그룹 파일: 레지스트리의 `Group`·`Pack` 명령에 맞는 `GroupFilePart`를 배경에서 해석해 명령 차례로 낸다.
     - 세대는 `content`나 `project_file`이 다를 때만 오른다. 같으면 `Ready(발행한 값)`이다. 비교는 배경에서 한다.
     - 다시 짓는 때:
       - `new`, `reload`.
       - 프로젝트의 `NoFolder`, `Failed`, 다른 세대의 `Ready`.
       - 프로젝트 파일이나 자리 아래 파일의 `Saved`. 정규 경로로 견준다.
     - 짓기는 한 번에 하나이고, 도는 동안의 요청은 하나로 합친다. 그 사이에 폴더가 바뀐 결과는 놓지 않는다(G-10).
     - `RegistryState::NotInThisStage`를 지웠다.
  2. **분석**(`analysis.rs`, 27.31의 1~6).
     - 네 서비스의 사건을 따른다. 열린 문서마다 키(판, 레지스트리 세대, 입력 세대, 문맥 세대)로 분석을 요청한다. `new` 앞에 열린 문서도 곧바로 분석한다.
     - 일정은 새 파일 `schedule.rs`에 있다. 순수 자료이고 단위 시험이 넷이다.
       - 문서마다 하나가 돌고 하나가 기다린다.
       - 모두 합쳐 `ANALYSES_RUNNING_MAX`개까지 돈다.
       - 마지막으로 바뀐 문서가 먼저다.
       - 닫힌 문서의 분석은 끝날 때까지 도는 자리를 쥔다.
     - 발행은 그 순간의 판이 키의 판일 때만 한다.
     - 키가 바뀌면, 발행한 분석이 있는 문서에 곧바로 `Stale`을 낸다. `now`는 지금 값이다. 닫힌 문서는 아무것도 남기지 않는다.
     - 같은 판을 다시 분석할 때(다른 세대)는 발행한 텍스트 층을 그대로 쓴다.
     - 층은 이렇다: `.hbt`는 `[Done, NotInThisStage, NotInThisStage]`, TOML 종류는 `[Done, NotInThisStage, NotThisKind]`, `Other`는 셋 다 `NotThisKind`.
  3. **텍스트 층**(새 파일 `text_layer.rs`, 27.32).
     - `.hbt`: `hbs_script::parse`, `tokens`, `outline`을 쓴다. 개요 항목의 범위는 `LineId` 표로 찾은 줄의 내용이다. 테스트 항목의 `TestKey`는 색인과 같은 함수다(`index.rs`에서 `test_key`로 꺼냈다). 진단마다 `quick_fix`의 답이 붙는다(`Fix`, `NoFix`, `Refused`).
     - TOML: `parse_toml`의 나무에서 토큰(`TableKey`, `Key`, `Text`, `Integer`, `Bool`, `Other`)과 표의 개요를 짓는다. 해석기의 거절은 `not_toml`이다.
  4. **완성**(`completion.rs`, `analysis.rs`, 27.33, 프로필 없이).
     - 거절의 차례: `UnknownDocument`, `StaleBase`, `Unavailable(NotThisKind)`, `RegistryLoading`, `ProjectFile`. 거절한 호출은 요청 번호를 쓰지 않고 사건이 없다.
     - 답은 배경에서 짓는다. 입력은 `close_imports`와 `read_import`의 닫힘(저장된 바이트), 팩 그룹 파일, 레지스트리, `dut: None`이다.
     - 후보의 차례와 자름은 계약 25 그대로다. 항목의 팩은 27.33의 5의 표대로다.
     - `base`의 해석은 셋 가운데 하나를 쓴다: 발행된 것, 도는 것, 기다리는 것(그것이 돌 때). 그 해석이 오지 않게 되면(기다리던 분석이 다른 판으로 바뀜, 문서가 닫힘) 답이 한 번 해석한다. 요청마다 답은 꼭 하나다.
     - import를 읽은 답은 입력 세대 하나 동안 쥔다. `InputsChanged`가 비운다.
     - `AnalysisError::NotInThisStage`를 지웠다.
  5. **시험**(27.36의 사례 목록 전부). `tests/registry/`:
     - `places`: 제품 자리만, 예제 프로젝트, 데모 프로젝트와 팩 그룹 파일, 프로젝트 아래의 폴더, 팩 폴더 없는 프로젝트, 깨진 매니페스트와 그 발췌.
     - `project_file`: `NotToml`, `Decode`, `Unreadable`, `SearchFailed`. 모두 프로젝트 없이 짓는다.
     - `rebuild`:
       - 바뀌지 않은 다시 훑기.
       - 팩 파일의 `Saved`, 프로젝트 파일의 `Saved`, 그 밖의 `Saved`.
       - 폴더를 닫음.
       - 합친 요청과 `Loading`의 `previous`.
       - 다른 폴더를 연 사이에 끝난 짓기.
  6. **시험**, `tests/analysis/`:
     - `text`:
       - 예제의 첫 발행이 `analysis_example().done`의 텍스트 층과 같다. 발행 전에는 `None`이다.
       - TOML의 토큰과 표, 해석되지 않는 TOML.
       - `Other`와 `settings.toml`.
       - TS-3의 탭, 전각 빈칸, 둥근 따옴표, 충돌 표식, 그리고 수정의 적용.
     - `schedule`:
       - 글자를 친 뒤의 `Stale`, 옛 판의 결과를 버림.
       - 입력, 레지스트리, 문맥 세대마다 `Stale`, `now`, `freshness`.
       - 여러 문서, 닫은 문서.
     - `complete`:
       - `completion_cases()`의 프로필 없는 경우 전부, 항목의 팩, 거절 다섯.
       - 일정의 모든 상태에서 요청마다 답이 하나다.
       - 바뀐 판의 목록, 저장된 바이트의 import.
     - 단계 표지의 시험 둘은 지웠다(결정 9절).
  7. **문서**(`hbs_workspace.md`). 머리의 상태, 27.28의 상태, 27.36의 표 한 줄, 27.37의 "S2-G8 뒤"를 고쳤다. 새 27.39를 더했다: 본문, 구현과 시험, 읽기 열여섯, 시험하지 않은 것, 묻는 것 둘.
- **계획과 달라진 곳과 이유.** 계약 문서의 표면과 fixture는 고치지 않았다. 계약의 글자가 정하지 않은 곳은 27.39의 읽기 1~16에 적었다. 요점:
  1. `find_project`는 준 경로의 폴더부터 본다. 뿌리 자신을 먼저 보도록 `<뿌리>\hbstudio.toml`을 준다(읽기 1).
  2. 완성이 쓰는 해석에 "기다리는 것(그것이 돌 때)"을 더했다. 계약은 "발행했거나 돌고 있는 것"이다. 그 해석이 오지 않게 되면 답이 한 번 해석한다. 요청마다 답 하나를 지키려는 것이다(읽기 10).
  3. 완성의 import 답을 입력 세대마다 쥔다. 27.31의 7("글자를 칠 때마다 읽지 않는다")을 완성에도 적용했다(읽기 11).
  4. 레지스트리 층이 `NotInThisStage`인 동안에도 `.hbt`와 TOML 문서의 `key.registry`는 결합할 레지스트리의 세대다(읽기 6). 그래서 레지스트리 세대가 바뀌면 `Stale`이 나오고, `freshness`가 S2-G11 뒤와 같다.
  5. 계획 4.3의 23은 "이 크레이트가 처음 200개를 남긴다"였다. 계약 27.33의 6대로 다시 자르지 않았다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청".

## 수용 기준별 근거

1. **계획 1.2절 "contract 27, part 2"의 사례마다 시험이 있다.**
   - 레지스트리 공급:
     - std 팩과 프로젝트 팩에서의 공급: `registry::places`.
     - 깨진 매니페스트는 그 팩만 끈다: `a_broken_manifest_leaves_out_that_pack_only`.
     - 복호하지 못한 프로젝트 파일은 상태이고 결합하지 않는다: `registry::project_file`의 넷, `analysis::complete::a_request_is_refused_without_a_registry_to_bind_against`.
     - 내용이 바뀔 때만 새 세대: `an_unchanged_rescan_gives_no_new_generation`, `a_saved_project_file_builds_a_new_generation`.
     - 팩 파일의 `Saved`에 다시 짓기: `a_saved_pack_file_builds_a_new_generation`.
   - 분석:
     - 리비전 키: `analysis::text::the_first_analysis_of_the_example_is_its_text_layer`.
     - 하나가 돌고 하나가 기다림: `schedule.rs`의 단위 시험 넷, `every_document_is_analysed_however_many_wait`.
     - 옛 리비전의 결과를 내지 않음: `typing_makes_the_analysis_stale_and_drops_the_older_result`.
     - 입력이 바뀌면 `Stale`, 층마다의 신선도: `a_new_input_generation…`, `a_new_registry_generation…`, `a_new_context…`.
     - 찾은 것마다의 고침: `the_oddities_of_ts3_are_findings_with_their_fixes`, 그리고 예제의 `window-not-attached`(첫 발행 시험이 `findings`를 견준다).
   - 변이로 확인했다. 도구는 `D:\hbstudio-wt\g1\target\mutation\`에 있고 원본은 되돌렸다. 넣은 변이는 열이다:
     - 판을 보지 않고 발행한다.
     - 늦은 짓기를 놓는다.
     - `find_project(뿌리)`로 부른다.
     - import 표를 비우지 않는다.
     - `refresh`의 `Stale`을 없앤다.
     - 멤버의 팩을 `NoPack`으로 한다.
     - 프로젝트 자리를 늘 준다.
     - 늘 새 세대를 낸다.
     - `Saved`로 다시 짓지 않는다.
     - 요청을 합치지 않는다.

     변이마다 위의 시험이 실패했다.
2. **같은 입력에서 완성이 `completion_cases()`와 같다.**
   - `analysis::complete::the_completion_is_the_table_of_contract_25`가 프로필 없는 경우 일곱을 본다. 항목(글, 종류, 도움말, 패치)과 `left_out`이 표의 것과 같다.
   - 레지스트리는 그 경우의 것을 짓는 폴더에서 온다: `Std`는 제품 자리만, `Demo`는 데모 프로젝트를 연 폴더다.
   - 프로필 있는 경우는 S2-G11의 몫이다(27.33의 7).
3. **2부 골격이 없고, 하류 시험과 핵심 gate가 통과한다.**
   - `RegistryState::NotInThisStage`와 `AnalysisError::NotInThisStage`가 없다. 남은 표지는 3부의 `LayerReason::NotInThisStage` 하나다.
   - gate가 세 뷰와 `hbstudio`의 시험을 돌렸다(아래 "gate 출력"). `hbs_workspace`는 통합 시험 270, 단위 시험 16, 문서 시험 5가 통과했다.

## 설계 결정과 이유

- **일정을 순수 자료로 떼었다**(`schedule.rs`). 공개 표면으로는 도는 분석의 수를 볼 수 없다. 그래서 한도와 차례는 단위 시험이 보고, 통합 시험은 결과(빠지는 문서 없음, 옛 판의 결과 버림)를 본다.
- **텍스트 층을 따로 둔 모듈로 했다**(`text_layer.rs`). 배경에서만 도는 순수 함수다. S2-G11이 레지스트리 층을 더해도 서비스 코드와 섞이지 않는다.
- **같은 판의 텍스트 층을 다시 쓴다.** 세대만 바뀐 다시 분석은 해석을 다시 하지 않는다. 텍스트 층을 골라내는 일도 배경에서 한다.
- **완성의 답이 해석을 빌리는 자리는 셋이다**(발행된 것, 도는 것, 기다리는 것). 같은 판을 두 번 해석하지 않으면서도 요청마다 답 하나를 지킨다.
- **레지스트리의 비교를 배경에서 한다.** `project_file`의 비교가 파일의 글을 견주므로 전경에서 하지 않는다.
- **`Saved`를 정규 경로로 견준다.** 문서 서비스의 파일 경로가 정규 경로다. 그래서 짓기가 자리와 프로젝트 파일의 정규 경로도 함께 구한다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_workspace]; crate entries [hbs_view_source, hbs_view_explorer, hbs_view_settings, hbstudio]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 906 file(s) from 29 dep-info file(s); none under legacy/, every .rs file scanned; 333 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(전체 기록은 `D:\hbstudio-wt\g1\target\gate-s2g8.log`)

## 계약과 다른 점, 남은 것

- **다른 점**: 없다. 계약의 글자가 정하지 않은 곳의 읽기는 `hbs_workspace.md` 27.39에 있다.
- **남은 것**(S2-G11): 레지스트리 층과 벤치 층, `plan`, `inputs`, `pack_notes`, `unsaved_inputs`, 완성의 프로필.
- **시험하지 않은 것.**
  - `FixState::Refused`: 서비스는 같은 문서와 그 해석의 진단으로 묻는다. 그래서 `quick_fix`가 `NotOfThisDocument`를 답하지 않는다. 공개 표면으로 그 경우를 만들 수단이 없다.
  - `SearchFailed(Read)`: 시스템의 실패를 만들 수단이 없다. `ParentSegment`는 시험했다.
  - `찾는 중`의 표시: 원문 뷰의 것이다. 여기서는 발행 전의 `None`을 본다.

## 의존성과 lock 변경

없다. 매니페스트와 `Cargo.lock`을 고치지 않았다.

## 리드에게 요청

1. **세대 없이 바뀐 문제**(27.39의 읽기 5, 묻는 것 1). 27.30의 6대로 `content`와 `project_file`이 같으면 새 값이 없다. 그래서 고르지 않은 팩의 문제만 바뀐 짓기(깨진 매니페스트가 다르게 깨짐)는 발행한 `problems()`를 바꾸지 않는다. 새 값을 내려면 "`problems()`가 다르면"을 더하는 계약 변경이다.
2. **import를 쥐는 표**(묻는 것 2). 완성은 입력 세대 하나 동안 import를 쥔다. 이 표를 S2-G11이 레지스트리 층의 닫힘에 나눠 쓸지 정해 S2-G11의 지시에 넣어 달라.
3. **S2-G9에 알릴 것.** TOML 문서의 레지스트리 층도 S2-G11까지 `Unavailable(NotInThisStage)`다(읽기 7). 원문 뷰는 그 이유를 FB-2의 꼴로 보인다(계획 10.2).
4. **27.39의 읽기 1~16**을 받아들이거나 고쳐 달라. 특히 볼 것:
   - 1: `find_project`에 `<뿌리>\hbstudio.toml`을 준다.
   - 2: "없음"이 아닌 프로젝트 자리는 준다.
   - 6: S2-G8의 `key.registry`.
   - 10: 기다리는 분석의 해석을 빌린다.
5. **보고 파일.** 이 실행에서는 Write 도구가 `report.md`를 쓰는 것을 막았다. 이 내용을 `D:\hbstudio-wt\coord\packages\S2-G8\report.md`로 저장해 달라.

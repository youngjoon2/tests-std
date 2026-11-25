# FX-GEN-W 보고
- rev: 16 | package: FX-GEN-W | status: done
- branch: pkg/FX-GEN-W | commit: a160368200e8babc6dab08aaf085d394e3e16758 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적과 판단마다 한 일이다. 시험은 모두 핵심 gate에서 돈다(`hbs_workspace`, `hbs_view_source`, `hbs_view_problems`, `hbs_view_command`, `hbstudio`). "변이"는 고치기 전 코드에서 그 시험이 잡는 실패다. 작업공간 시험은 `hbs.exe`를 띄우지 않는다.

- **D-19, D-22 (GEN-X-01, GEN-R-1, GEN-V-01, GEN-V-07 / GEN-R-4, GEN-V-06, GEN-X-04): 고침.**
  - 벤치 층이 명령줄 적재기(`hbs_cli.md` 20.4의 A6·A8·A10)와 같은 입력을 계획에 준다.
    - 문맥 프로필과 `duts`의 목록 프로필마다, 사슬에서 `procedures`를 쓴 층마다 절차 파일을 읽는다(가까운 층부터, `DutLayer::procedures`).
    - 절차 파일마다 import 닫힘을 테스트 파일처럼 읽는다(`close_imports`, 같은 읽기 표).
    - `files`의 차례는 A10과 같다: 문서와 닫힘, 문맥 프로필의 절차 파일들, 목록 프로필의 절차 파일들, 팩 그룹 파일.
    - 계획은 `hbs_plan::build_with(입력, ProcedureLayers)`다. 팩 그룹 도달은 문서·닫힘·문맥 프로필의 절차 파일에서만 찾는다(A10과 같다).
  - 시험: `derived::multi_profile::a_listed_profile_is_held_against_its_own_procedures_and_roles`.
    - 변이 1(실행해 확인함): 목록 프로필을 `procedures: None`으로 넘기던 이전 코드. `nova_can × nova_a` 26행에 `unresolved` "DUT profile nova_b names no procedure file, so it has no group boot."가 서서 실패한다.
    - 변이 2(실행해 확인함): `ProcedureLayers` 없이 결합. `procedures × nova_a` 12행·18행에 `unresolved`(nova_b의 `settle`, `purge`)가 서서 실패한다.
- **D-21 (GEN-X-03, GEN-R-6, GEN-V-03): 고침.**
  - 목록 프로필의 처리:
    - 파일이 없으면(`try_exists`가 거짓) 입력에서 뺀다. 계획이 그 이름에 `dut-profile-unknown` 경고를 세운다.
    - 있는데 쓸 수 없으면(사슬, 복호, 절차 파일) `Listed::NotLoaded`로 넘긴다. 계획이 `dut-profile-unreadable` 경고를 세운다.
    - 어느 쪽이든 층은 돈다.
  - 문맥 프로필 자신을 쓸 수 없으면 지금처럼 `DutProfileNotLoaded`다.
  - `LayerReason::ProfileNotLoaded`는 쓰이지 않게 되어 지웠다. 함께 고친 것: 손으로 지은 분석 fixture, 원문 뷰와 문제 패널의 시험, 계약 표.
  - 시험: `derived::layers::a_listed_profile_that_is_missing_or_unreadable_is_said_on_its_name`(이전 `a_listed_profile_that_is_missing_is_said_so`를 바꿈), `derived::multi_profile::a_removed_board_is_a_warning_on_its_name_and_an_added_board_checks_clean`.
  - 변이:
    - 이전 코드는 층 전체가 `Unavailable(ProfileNotLoaded)`라 `layers == [Done; 3]`에서 실패한다.
    - 없음을 읽지 못함으로 다루면 종류(`dut-profile-unreadable`)가 달라 실패한다. 이 변이는 실행하지 않았고, 단언이 종류를 본다.
- **D-20, D-23: 계획이 주는 대로 보인다.** 작업공간이 계획을 명령줄과 같은 입력으로 부른다.
  - 시험:
    - `derived::multi_profile::a_role_only_skipped_tests_use_is_no_error`(D-20).
    - 첫 시험의 `selftest_listed`(D-23). orion에서 1행 "DUT profile nova_a does not declare the role btn."이 서고, 데이터의 프로필이 nova_a다.
  - 변이 1에서 `nova_can × orion`이 26행 `unresolved` 둘로 실패한다(실행해 확인함).
- **D-19·D-21의 저장한 실행 입력 몫: 고침.** `Analysis::run_inputs`의 목록 프로필 파일을 명령줄 A8·A12와 같게 했다.
  - 읽은 목록 프로필마다 사슬, 그다음 절차 파일들과 그 닫힘이다.
  - 없거나 읽지 못한 프로필은 파일이 없고, 실행 입력은 `Ready`다.
  - 시험: `derived::multi_profile::the_run_inputs_name_the_listed_profiles_as_the_command_line_does`.
  - 변이: 이전 코드는 목록 프로필의 절차 파일을 싣지 않았다(다이제스트가 명령줄과 다름). 또 nova_b가 없으면 `Unavailable(Input)`이라 "not ready"로 실패한다.
- **GEN-X-05: 고침(작업공간의 분석 몫).** 벤치 파일 문서의 레지스트리 층이 경고를 단다. 대상은 `[dut.<이름>]`의 이름 가운데 프로젝트에 그 프로필이 없는 것이다. 명령줄 몫의 코드와 글은 "리드에게 요청" 4.
  - 시험: `derived::multi_profile::a_bench_file_that_names_a_removed_profile_is_warned_on_that_name`.
  - 변이: 이전 코드에는 그 발견이 없다.
- **FX-UI1b 요청 2(`LayerReason::ProjectFile`의 원인): 고침.**
  - `LayerReason::ProjectFile(ProjectFileFault)`로 바꿨다. 공개 열거의 계약 변경이고, 새 `ProjectFileFault`는 `Search(FindProjectError)`와 `File { path, problem: ProjectFileProblem }`이다.
  - `layer_reason_with_cause_in`이 두 언어로 ` · {원인}`을 붙인다. 그래서 원문 뷰의 띠와 완성 거절, 문제 패널이 원인을 보인다. 짧은 글(`layer_reason_text_in`)은 그대로다.
  - 시험:
    - `derived::layers::each_project_file_fault_is_said_after_the_reason_in_both_languages`(원인 다섯 꼴 × 두 언어)
    - `derived::layers::a_project_file_that_cannot_be_used_binds_nothing`
    - `analysis::complete::a_request_is_refused_without_a_registry_to_bind_against`
    - `hbs_view_problems` `surface::tables::each_label_and_reason_has_its_contract_source`(두 언어)
    - `hbs_view_source`의 `part2::strip::each_variant_of_the_example_gives_its_strip`, `surface::part2::the_strip_words_are_the_contracts`, `fixture::part2::every_text_of_part_2_is_stated_in_the_contract_table`
    - `hbs_view_command` `form::state`
  - 변이: 원인이 없으면 ` · {원인}`이 없어 실패한다.
- **병합 간섭(`scenario_state::a_test_case_must_release_each_role_before_its_boundary_in_both_formats`): 고침.**
  - 시험이 타입 `supply`를 `alpha` 팩에 넣던 것을 id가 `std`인 팩(첫 팩의 사본)에 넣는다. GEN-R-15에 따라 이름공간 밖의 타입 id는 std 팩만 쓸 수 있다.
  - 동작은 고치지 않았다. 지금 통과한다.
- **D-22에 딸린 것(경로가 유니코드가 아닌 절차 파일).**
  - 그런 절차 파일에 `import` 줄이 있으면 import를 읽을 수 없다. 이때 `ProcedureProblem::NotUnicode { path }`(계약 변경)로 그 프로필을 쓰지 않는다. 문서의 27.42 규칙과 같다.
  - 시험: `derived::unicode::a_procedure_file_whose_path_is_not_unicode_and_that_imports_is_its_own_reason`(두 언어의 원인 포함).
- **D-19에 딸린 것(구조 편집과 완성).**
  - 구조 편집의 넣기 검사(`check_insertion`)가 벤치 층이 준 입력으로 `build_with`를 부른다. 입력에는 목록 프로필의 절차 파일 자리와 `ProcedureLayers`가 든다.
  - 전에는 목록 프로필을 `procedures: None`으로 넘겼다. 그래서 `duts`에 프로필이 둘인 테스트에 `call dut.<그룹>`을 넣으면 `unresolved`로 거절됐다.
  - 완성은 먼 층까지 모두 읽고, 가장 가까운 층의 절차 파일만 준다. 계약 25의 입력이 절차 파일 하나이기 때문이다.

## 수용 기준별 근거

1. 회귀 프로젝트로 작업공간 분석의 벤치 층 발견을 본다: `crates/hbs_workspace/tests/derived/multi_profile.rs`의 다섯 시험.
   - 프로젝트는 `fixtures/s8/multi_profile/`의 사본이다. 서비스는 실제 서비스이고 `hbs.exe`는 띄우지 않는다.
   - 기대는 `crates/hbs_cli/tests/fx_gen`이 같은 파일과 같은 실행 프로필에 기대하는 것을 손으로 옮겼다.
     - 종료 코드: 0이면 레지스트리 층과 벤치 층에 심각도 error·unresolved가 없다. 1이면 그 목록이다.
     - 그 시험이 적은 글: "DUT profile nova_a: its procedure file has no group selftest.", "DUT profile nova_a does not declare the role btn.", "DUT profile nova_b: missing (there is no profile of this name)."
     - 줄 번호는 fixture에서 손으로 셌다.
   - 칸 1, 목록 프로필의 절차 그룹:
     - `nova_can`×nova_a·nova_b, `procedures`×nova_a·nova_b·orion, `all_boards`×세 보드, `listed`×nova_a·orion이 0이다.
     - `procedures`×nova_b의 계획에 `wait 12 ms`가 있다.
     - `selftest_listed`×nova_a는 `role-undeclared` 1행과 `unresolved` 11행이다.
     - `selftest_listed`×orion은 같은 두 진단이고, 프로필이 nova_a다.
   - 칸 2, 지운 프로필:
     - nova_b와 그 절차 파일을 지우고 다시 훑는다.
     - `listed`×nova_a는 0이고, 10행에 `dut-profile-unknown`이 선다.
     - `nova_can`×nova_a는 0이고, 25·34행에 `dut-profile-unknown`이 선다.
     - `all_boards`×orion은 0이고 이름의 경고가 없다.
   - 칸 3, 쓰이지 않는 역할: `nova_can`×orion, `orion_io`×nova_a·nova_b·orion, `limits_orion`×nova_a가 0이다.
   - 변형:
     - 보드 지움은 칸 2와 같다.
     - 보드 더함은 `nova_c`를 더한 경우다. `all_boards`×nova_c, `nova_can`×nova_c, `all_boards`×nova_a가 0이다.
     - 실행 입력과 벤치 파일 시험에서도 지움을 본다.
2. 화면 글은 두 언어다. 새 상태 낱말은 짓지 않았다. 새 라벨(영어 / 한국어):
   - "The open folder's path is not absolute" / "연 폴더의 경로가 절대 경로가 아님"
   - "The open folder's path has a .. segment" / "연 폴더의 경로에 .. 조각이 있음"
   - 원인의 꼴: `{경로}: {시스템의 글}`, `{경로}: {TOML 거절의 글}`, `{파일}:{줄}: {메시지}` + " and {n} more" / " 외 {n}건". 마지막 꼴은 이미 있던 것이다.
   - 절차 파일 `NotUnicode`의 원인: "{path}: Could not read imported file: path is not Unicode" / "{경로}: 들여올 파일을 읽지 못함: 경로가 유니코드가 아님". 있던 PathNotUnicode 글을 다시 썼다.
   - 벤치 파일의 경고: "DUT profile {name}: missing (there is no profile of this name in the project)." / "DUT 프로필 `{name}`이 없다(프로젝트에 이 이름의 프로필이 없다)."
- 공통 규칙 4절:
  - 지적마다 고쳤다(위).
  - 계약 문서는 판단대로 고쳤다. 절은 파일 끝에 붙이지 않고 다루는 절 곁에 두었다.
    - `hbs_workspace.md`: 27.29의 표면 블록, 27.32의 1과 2, 27.36의 표와 사례, 27.40의 읽기 3·4·8·13·14에 고친 곳을 가리킴, 새 하위 절 **27.40.1**(27.40 바로 뒤), FX-UI1b 절의 두 문장.
    - `hbs_view_source.md`: 9.9의 표(ProjectFile 행, NotUnicode 행, ProfileNotLoaded 행 지움), 9.15의 4.
    - `hbs_view_problems.md`: 3절, FX-UI1b 절.
  - 핵심 gate PASS.

## 설계 결정과 이유

- **두 적재기가 갈리지 않게 하는 법.**
  - 이 꾸러미는 `hbs_plan`, `hbs_files`, `hbs_cli`를 고칠 수 없다. 그래서 공용 함수 하나로 모으지 못했다.
  - 대신 작업공간이 같은 `hbs_files` 읽기(`read_profile_chain`, `profile_beside`, `resolve_sibling`, `read_import`)와 같은 계획 입력(`build_with`, `ProcedureLayers`, `Listed`)을 A6·A8·A10의 차례 그대로 쓴다.
  - 두 쪽의 같음은 같은 회귀 fixture에 대한 손 기대(`fx_gen`과 `multi_profile`)가 지킨다.
  - 한 함수로 모으는 일은 요청 1이다.
- **`Listed::NotLoaded.reason`의 언어.** 계획은 그 String 하나를 자기 두 언어 문장 뒤에 그대로 붙인다. 그래서 벤치 층이 원인을 말하는 글의 영어 판을 준다. 계약 25가 읽개의 글에 하는 것(FR-FNA-28)과 같다. 두 언어 이유는 요청 2.
- **`ProjectFileFault`를 새로 둔 까닭.**
  - `ProjectFileState`를 그대로 싣지 않은 까닭: 그러면 결합하는 상태(`NoFolder`, `NotFound`, `Read`)도 이유에 담길 수 있다.
  - `ProjectFileFault::of`가 원인이 있는 두 상태만 만든다.
- **사슬의 입력 차례.** 프로필이 풀리면 사슬을 먼저 `inputs`에 넣고 그다음 절차 파일을 읽는다(`read_profile`). 그래서 절차 파일이 실패해도 사슬은 입력이다(27.40 읽기 4의 기존 약속).
- **목록 프로필의 "없음".** 읽기 표(`beside.rs`)에 `there`(`try_exists`)를 더했다. 입력 세대 하나 동안 한 번만 묻고, 결과는 A8과 같다.
- **GEN-X-05의 규칙.**
  - 프로젝트의 프로필: 연 폴더의 완료된 훑기가 보인 `DutProfile` 파일 가운데 프로젝트 폴더 안의 것의 `profile_name_of`다. 프로젝트 폴더는 프로젝트 파일의 폴더이고, 없으면 연 폴더다.
  - 모르면 보지 않는다. 모르는 때: 훑기가 끝나지 않음, 잘림, 연 폴더가 프로젝트 폴더 아래, 벤치 파일이 프로젝트 밖. 사실이 아닌 "없음"을 짓지 않으려는 것이다.
  - 종류 철자는 계획이 같은 사실에 쓰는 `dut-profile-unknown`을 다시 썼다(FX-UI1의 `toml-syntax`와 같은 꼴). 이 크레이트는 진단 종류를 새로 짓지 않는다.
  - 훑기가 끝나면 입력 세대가 오르므로 다시 분석한다.
- **`ListedRead::Loaded`는 `Box`.** clippy의 `large_enum_variant` 때문이다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_view_command, hbs_view_problems, hbs_view_source, hbs_workspace]; crate entries [hbstudio]; readers of changed files [hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1660 file(s) from 57 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 388 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
(커밋 a160368 위에서 돌렸다. 작업 트리는 깨끗하다.)

## 계약과 다른 점, 남은 것

- **완성과 폼의 먼 층.**
  - 완성의 `dut.` 후보는 가장 가까운 층의 절차 파일에서만 온다.
  - `hbs_plan::form`(폼 답)은 `ProcedureLayers`를 받지 않는다.
  - 둘 다 계약 25의 표면 때문이다(요청 3).
- **프로필 사슬 풀이의 경고와 힌트는 앱에 보이지 않는다.** 예는 D-27의 `features-dropped`(nova_c)다.
  - 쓰는 프로필은 풀이의 진단을 버리고, TOML 문서의 레지스트리 층은 파일 하나의 복호기만 돈다.
  - 명령줄은 그 힌트를 프로필 파일의 줄로 쓴다. 전부터 있던 것이고, 세 칸 밖이다(요청 5).
- **목록 프로필 TOML 파일의 경고**는 테스트 문서의 발견이 아니다. 그 파일을 열면 그 문서의 레지스트리 층에 보인다. 이전과 같다.
- **기록 머리.** 저장한 실행 입력의 실행 프로필 절차 파일은 여전히 가장 가까운 것 하나다. D-22의 기록 몫은 FX-GEN2의 일이다.
  - 그래서 계획이 먼 층의 줄을 돌리는 테스트(예: `procedures`×nova_b)를 앱에서 돌리면 `hbs.exe`가 명령줄처럼 멈출 것이다. 실행 시험은 하지 않았다.
  - 목록 프로필 몫의 다이제스트는 이제 명령줄 A12와 같다.
- **fixture를 바꿨다.** `hbs_workspace::fixtures::analysis_example().unavailable`이 다섯에서 넷이 되었다. `ProfileNotLoaded`를 지웠고, `ProjectFile`은 원인(읽지 못한 `C:\hbs-fixture\프로젝트 폴더\hbstudio.toml`, os error 5)을 싣는다. 계약 변경이 강제한 것이다. 성질 시험(`fixture::contract27b`)과 뷰의 시험을 함께 고쳤다.
- 루트 `fixtures/`, `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `hbs_cli`는 고치지 않았다.
- `hbs_view_diagram`, `hbs_view_steps`는 범위 안이지만 바꿀 것이 없었다. 짧은 글 `layer_reason_text_in`을 쓴다.
- 소유자 확인 필요: 원문 뷰 띠와 문제 패널에서 `프로젝트 파일에 문제가 있음 · {원인}`의 길이와 잘림, 벤치 파일의 남은 이름 경고 밑줄.

## 의존성과 lock 변경
없음.

## 리드에게 요청

1. **적재 규칙을 한 함수로.** A6·A8·A10의 입력 조립(층별 절차 파일과 닫힘의 자리, `Listed`, `ProcedureLayers`, 팩 그룹 도달 범위)을 N 차선(`hbs_plan`이나 `hbs_files`)의 함수 하나로 두면 좋겠다. 명령줄과 작업공간이 같이 부르게 하려는 것이다. 지금은 두 곳이 같은 규칙을 따로 적고, 회귀 fixture의 두 시험이 같음을 지킨다.
2. **`hbs_plan::Listed::NotLoaded.reason`을 두 언어로.** 예: `Wording`. 지금 앱은 영어 이유를 주어 한국어 문장 안에 영어 원인이 들어간다. 명령줄도 콘솔 언어의 글 하나를 준다.
3. **완성과 폼의 먼 층(D-22).** `hbs_plan::CompletionInput`과 `hbs_plan::form`이 `ProcedureLayers`를 받게 하면, 먼 층 그룹의 `dut.` 후보와 폼이 나온다.
4. **GEN-X-05의 명령줄 몫(FX-GEN2).** 작업공간과 같은 진단을 쓰면 된다.
   - 종류 `dut-profile-unknown`(계획의 철자), 심각도 warning, 층 `binding`, 범위는 벤치 파일 `dut` 표의 그 키(`[dut.<이름>.wiring]`의 `<이름>`), 데이터 `None`.
   - 글: "DUT profile {name}: missing (there is no profile of this name in the project)." / "DUT 프로필 `{name}`이 없다(프로젝트에 이 이름의 프로필이 없다)."
   - 규칙:
     - 프로젝트의 프로필은 프로젝트 폴더 안 `*.dut.toml`의 `profile_name_of`다. 프로젝트 폴더는 프로젝트 파일의 폴더이고, 없으면 연 폴더다.
     - 모르면 보지 않는다.
     - 이름이 아닌 키는 복호기의 지적뿐이다.
5. **풀이 진단의 표시.** 사슬 풀이의 경고와 힌트(`features-dropped` 등)를 앱 어디에 보일지 정해야 한다. 프로필 문서의 레지스트리 층에 사슬 풀이를 더하는 G 꾸러미가 있으면 된다.

REPORT FX-GEN-W a160368200e8babc6dab08aaf085d394e3e16758 gate=PASS

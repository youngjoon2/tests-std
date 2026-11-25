# FX-PRJ 보고
- rev: 16 | package: FX-PRJ | status: done
- branch: pkg/FX-PRJ | commit: 9b3cd09d84f6517e1d5c5bd668885ae983624c85 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **FR-UXA-45, FR-GAP-19 (같은 원인, 한 번에 고침).** 문제 패널이 열린 문서만 보던 것을, 요청으로 도는 프로젝트 검사와 패널의 `프로젝트` 범위로 고쳤다. 시험:
  - `hbs_workspace` `tests/project_check/mod.rs`: `every_test_file_is_checked_as_hbs_check_checks_it`, `a_report_is_stale_after_a_change_and_kept`, `the_files_past_the_bound_are_counted_and_an_unreadable_file_says_why`, `a_new_request_ends_the_running_one_and_another_folder_drops_the_report`
  - `hbs_view_problems` `tests/problems/fx_prj.rs`: `the_project_section_shows_the_report_apart_from_the_open_documents`, `a_project_finding_asks_for_its_line_in_the_text_it_was_checked_in`, `the_project_section_words_are_in_both_languages`
  - `hbstudio` `tests/fx_prj/mod.rs`: `the_palette_checks_every_file_as_hbs_check_and_a_saved_profile_makes_it_stale`, `a_project_over_the_bound_says_so_and_how_many_are_left`, `a_finding_opens_its_unopened_file_at_its_line`
  - 고치기 전 코드에서의 실패: 고치기 전에는 프로젝트 검사의 표면이 없었다. 그래서 위 시험은 짓지도 못한다. 지적의 실패 방식(열지 않은 파일의 발견을 볼 길이 없음)이 그것이다. 각 시험이 잡는 변이는 아래 "수용 기준별 근거"에 적었다.
- **`hbs_workspace`.**
  - 새 서비스 `ProjectCheck`(`src/project_check.rs`)와 `Analysis::project_check()`를 더했다. 앱이 쓰는 엔티티 하나는 `Analysis::new`가 만든다.
  - 분석의 `.hbt` 갈래를 `script_beyond`로 떼어 냈다(동작은 그대로다). 그 위에 `check_script`(텍스트 층과 그 뒤의 두 층)를 두어 분석과 프로젝트 검사가 같은 함수를 부른다. `usable`은 크레이트 안에 열었다.
- **`hbs_view_problems`.**
  - `ProblemsScope::Project` 범위를 더했다.
  - 머리 줄에 범위 단추 둘(`열린 문서`, `프로젝트 · 파일 n개`), 신선도 낱말, [`프로젝트 검사`] 단추를 두었다.
  - 프로젝트 범위에는 입력 세대 줄, 상태 줄, 고정 높이 가상화 나무(`project_rows.rs`)가 있다.
  - 발견 행의 줄로 가기는 `Navigator::request_line`을 쓴다. 두 언어의 글은 `project_labels.rs`에 있다.
  - `rows.rs`의 발견 배치, 층 요약, 행 글을 함께 쓰도록 떼어 냈다(열린 문서 행의 동작은 그대로다).
- **`hbstudio`.**
  - 팔레트 명령 `문제: 프로젝트 검사`를 더했다. 표는 `src/commands_prj.rs`, 하는 일은 `src/assembly_problems.rs`에 있고, `assembly_commands.rs`가 `#[path]`로 둘 다 읽는다.
  - 명령 사슬에서는 `COMMANDS_WAVE2`와 FX-RES 표 사이에 주석 한 줄과 함께 한 줄을 더했다. `scenario::commands`의 명령 수에 `+ 1`을 더했다.
- **계약.**
  - `hbs_workspace.md` 27.32.1: 표면, 규칙 1~5, 바뀐 것, 시험.
  - `hbs_view_problems.md`: 1.1을 새로 쓰고 1·2·3절의 범위 문장을 고쳤다.
  - `hbstudio.md` 49.31.2: 명령, 거절, 가용성, 줄로 가기, 시험.
  - 절은 다루는 절의 하위 절로 두었고, 파일 끝에 붙이지 않았다.

## 수용 기준별 근거

공통 규칙 4절:

1. 지적 둘은 "고쳤다"이고 시험은 위에 적었다.
2. 4절의 판단(D-1~D-28)이 걸린 지적은 없다. 지시의 판단 1~5는 세 계약 문서에 적었다.
3. 소유자 확인이 필요한 것은 아래 "소유자 확인 필요"에 적었다.
4. 핵심 gate가 PASS다.

지시의 수용 기준:

1. **열지 않은 파일의 발견이 `hbs check`와 같다.** 시험은 `hbs_workspace`의 `every_test_file_is_checked_as_hbs_check_checks_it`와 `hbstudio`의 `the_palette_checks_every_file_as_hbs_check_and_a_saved_profile_makes_it_stale`다.
   - 방법: `fixtures/s8/multi_profile` 사본에서 nova_a로 검사한다.
   - 13개 테스트 파일마다, `crates/hbs_cli/tests/fx_gen`이 적은 `hbs check` 종료 코드와 비교한다. 종료 코드가 1인 파일에만 오류나 풀리지 않음이 있다. `selftest_listed`는 정확히 (`role-undeclared`, 1행)과 (`unresolved`, 11행)이고, 글은 `DUT profile nova_a: its procedure file has no group selftest.`다.
   - 출처: 열지 않은 파일은 `Disk`이고 그 글이 디스크의 바이트와 같다. 열린 `listed.hbt`는 `Editor { document, revision }`이고, 글은 편집기의 것이며, 발견이 그 문서 분석의 발견과 같다.
   - 잡는 변이: 프로필의 절차 파일이나 목록 프로필 없이 묶기(종료 코드 0인 파일에 발견이 생김), 열린 문서를 저장된 바이트로 검사, 빠진 파일(이름 목록).
2. **검사 뒤 프로필 파일을 바꾸면 낡음이다.** 시험은 `hbstudio`의 같은 시험(nova_a.dut.toml을 고쳐 저장), `hbs_workspace`의 `a_report_is_stale_after_a_change_and_kept`, 뷰의 `the_project_section_shows_the_report_apart_from_the_open_documents`(문맥 바꿈)다.
   - `hbs_workspace` 시험이 보는 바뀜은 넷이다: 프로필 바꿈, 프로필 파일 저장, 열린 검사 파일 편집, 팩을 바꾼 레지스트리 다시 짓기.
   - 확인하는 것: `낡음`이 되고, 같은 보고(`Arc::ptr_eq`)가 남고, 단계가 `Idle`이다(몰래 다시 돌지 않음).
   - 잡는 변이: 키나 편집을 보지 않는 신선도, 보고를 지우거나 다시 돌리기.
3. **상한을 넘으면 넘은 사실과 남은 수가 보인다.** 시험은 `hbstudio`의 `a_project_over_the_bound_says_so_and_how_many_are_left`와 `hbs_workspace`의 `the_files_past_the_bound_are_counted_and_an_unreadable_file_says_why`다.
   - `hbstudio`: 503개 파일에서 `over == (500, 3)`이고 머리가 `프로젝트 · 파일 500개`다. 그린 첫 행은 `테스트 파일이 상한 500개를 넘음: 검사하지 않은 파일 3개`이고, 지은 행은 100개보다 적다.
   - `hbs_workspace`: 상한 3일 때 `left 2`다. 2 MiB+1 파일은 `NotRead(TooLarge)`, UTF-8이 아닌 파일은 `NotRead(InvalidUtf8)`다.
   - 잡는 변이: 조용히 자르기, 너무 큰 파일을 버리거나 통째로 읽기.
4. **발견에서 열지 않은 파일의 그 줄로 간다.** 시험은 `hbstudio`의 `a_finding_opens_its_unopened_file_at_its_line`과 뷰의 `a_project_finding_asks_for_its_line_in_the_text_it_was_checked_in`이다.
   - `hbstudio`: 열리지 않은 `selftest_listed.hbt`의 11행 발견 행에서 Enter를 누르면, 파일이 열리고 캐럿이 11행에 있고 상태 줄이 없다.
   - 뷰: 줄 요청이 검사한 글, 경로, 줄을 싣는다. 거절 답은 상태 줄이 된다.
5. **새 라벨은 두 언어이고 새 상태 낱말은 없다.** 시험은 `the_project_section_words_are_in_both_languages`(글의 짝과 계약 문서에 적힌 글)와 `hbstudio`의 영어 전환(그린 글이 영어만인지)이다. 상태 낱말은 `찾는 중`, `현재`, `낡음`, `쓸 수 없음(이유)`만 쓴다.

추가로, 다시 부르면 앞 검사가 끝나고 보고는 하나만 나오며, 다른 폴더를 열면 보고를 버린다(`a_new_request_ends_the_running_one_and_another_folder_drops_the_report`). 이 시험은 앞 검사 결과가 놓이지 않는 것을 잡는다. 멈춤 깃발 자체를 관찰하지는 않는다.

## 설계 결정과 이유

1. **서비스를 `Analysis`가 만든다.**
   - 모델 묶음 `Models`는 `assembly.rs`에 있고 범위 밖이다. `Analysis`는 필요한 네 서비스(문서, 프로젝트, 레지스트리, 문맥)를 다 받는다.
   - 그래서 `Analysis::new`가 `ProjectCheck::new`를 만들고 `project_check()`로 내준다. 뷰(`create_problems`)와 조립의 명령이 같은 엔티티에 닿고, `ProblemsServices`의 서명은 그대로다.
   - 시험은 `ProjectCheck::with_limit`로 작은 상한을 준다(`ScanLimits`와 같은 방식).
2. **같은 검사.** 분석의 `.hbt` 갈래를 `script_beyond`로 떼어 냈고, 프로젝트 검사는 `check_script`(`TextLayer::of_script`와 `script_beyond`)를 부른다. 그래서 둘이 갈라질 수 없다. 입력 조립은 이미 `hbs_plan::assemble`이다(27.40.2). 한 검사에 읽개 하나를 써서 사슬과 import를 파일마다 다시 읽지 않는다.
3. **범위.**
   - 프로젝트 폴더는 레지스트리가 찾은 `hbstudio.toml`의 폴더이고, 없으면 연 폴더다. 레지스트리가 다른 폴더의 것으로 보이면 연 폴더를 쓴다.
   - 그 아래에서 훑기가 보인 `FileKind::Test` 파일을 모두 검사한다. `kind_of`가 그렇게 말하므로 절차 파일과 그룹 명령 파일(`.hbt`)도 든다. 이름에서 뜻을 추론하지 않았다.
   - 훑기가 잘렸으면 그 사실을 행으로 보인다.
4. **신선도.**
   - 보고의 키는 입력 세대(`Project::inputs`: 저장, 다시 훑기, 폴더 바뀜), 결합한 레지스트리 세대, 문맥 세대다.
   - 여기에 더해, 검사한 파일의 열린 문서가 바뀌거나(`Changed`) 저장 안 된 편집으로 검사한 문서가 닫히면 낡음이다. 파일은 정규 경로로 맞춘다. 검사가 도는 동안 생긴 바뀜도 끝날 때 반영한다.
5. **폴더가 바뀌면 보고를 버린다.** 다른 폴더나 폴더 없음은 그 보고의 범위가 아니다. 판단 3의 "지우지 않는다"는 같은 폴더 안의 파일, 프로필, 팩 바뀜에 대한 것으로 읽었다. 폴더 상태가 바뀌면 거절한 단계(예: 훑는 중)는 `Idle`로 돌아간다.
6. **상한.** 파일 수는 `PROJECT_CHECK_FILES_MAX = 500`([출발점])이다. 파일 크기는 문서를 여는 한도 `DOCUMENT_MAX_BYTES`(2 MiB, `hbs check`의 Test 한도와 같다)이고, 읽기는 문서를 여는 규칙(`disk::read_document`)을 그대로 쓴다. 그래서 검사한 파일은 줄로 가기에서 열 수 있다. 시험 디버그 빌드에서 503개를 1초 안에 검사했다.
7. **끝내기.** 다시 부르면 도는 검사의 `AtomicBool` 멈춤 깃발을 세워 다음 파일 앞에서 멈추고, 번호가 다른 결과는 놓지 않는다(`Project`의 훑기와 같은 방식). 새 보고가 올 때까지 앞 보고가 남는다.
8. **범위 전환.**
   - 처음에는 두 나무를 위아래로 나눴다. 조립의 아래 패널 높이에서는 프로젝트 쪽에 한 줄만 그려졌다(hbstudio 시험에서 관찰). 그래서 한 번에 한 범위를 보이게 했다.
   - 기존 `ProblemsFrame::scope`(`OpenDocuments`)에 `Project`를 더했다. 머리가 범위를 말하고, 두 범위의 행은 섞이지 않는다.
   - 처음 범위와 기존 행, 시험은 그대로다. `Focusable`은 보이는 범위의 나무다.
9. **줄로 가기.** 검사한 글과 줄로 `Navigator::request_line`을 부른다. 조립의 기존 길(49.4)이 파일을 열고, 줄을 비교해 지금 글의 그 줄을 찾는다. 그래서 편집기의 글로 검사했든 디스크의 바이트로 검사했든, 낡은 보고든 같은 길이고, 줄이 사라졌으면 그 답을 보인다.
10. **메모리.** 보고는 줄로 가기를 위해 검사한 글(`Arc<TextDocument>`)을 쥔다. 열린 문서의 글은 공유한다. 상한(500 × 2 MiB)이 끝이다.
11. `FileCheck::Checked`의 `layers`는 `Box<[LayerState; 3]>`다(clippy `large_enum_variant`).

### 새 화면 라벨 (영어 / 한국어)

- `Problems: Check project` / `문제: 프로젝트 검사` (팔레트)
- `Check project` / `프로젝트 검사` (단추)
- `Project` / `프로젝트`
- `Project · {n} files` / `프로젝트 · 파일 {n}개`
- `Checked at input generation {i} · registry generation {r} · context generation {c}` / `검사한 때 입력 세대 {i} · 레지스트리 세대 {r} · 문맥 세대 {c}`
- `no registry` / `레지스트리 없음`
- `Editor text` / `편집기의 글`
- `File on disk` / `디스크의 파일`
- `More test files than the limit of {limit}: {left} files not checked` / `테스트 파일이 상한 {limit}개를 넘음: 검사하지 않은 파일 {left}개`
- `The folder has more than {limit} entries: files past them are not known and not checked` / `폴더의 항목이 {limit}개를 넘음: 그 뒤의 파일은 알지 못해 검사하지 않음`
- `No test files in the project` / `프로젝트에 테스트 파일 없음`
- 거절의 이유: `No folder open` / `열린 폴더 없음`, `The folder is being scanned` / `폴더를 훑는 중`, `Could not read the folder: {…}` / `폴더를 읽지 못함: {…}`
- `쓸 수 없음(…)`에 싸는 글은 기존 것이다. 문서를 여는 오류(`open_error_text_in`)와 `Pack location unavailable` / `팩 자리를 받지 않음`.

## gate 출력

```
test result: ok. 250 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.79s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.57s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(선택: 바뀐 파일의 주인 [hbs_view_problems, hbs_workspace, hbstudio], 범위 파일의 crate 항목 [hbstudio], 해석되지 않은 읽기 [hbs_bench]. gate는 커밋한 트리 그대로에서 돌았다. 커밋 뒤 작업 트리는 깨끗하다.)

## 계약과 다른 점, 남은 것

- **`mod fx_prj;`의 자리.** rustfmt가 한 덩어리 안의 `mod` 줄을 정렬하므로, `mod lang;` 바로 다음 줄에 두면 `mod fixture;` 뒤로 옮겨진다. 그래서 `mod lang;` 다음에 빈 줄 하나를 두고 새 덩어리의 첫 줄로 두었다(`mod fx_prj;` 다음이 `mod run;`). `mod lang;`과 `mod run;`의 줄은 바뀌지 않았다.
- **팔레트의 가용성.** 가용성 검사는 `assembly_register.rs`에 있고, 이 꾸러미가 고치지 않는다. 그래서 명령은 늘 켜진 모양이다. 쓸 수 없을 때(폴더 없음, 훑는 중, 분석 없음)는 돌린 뒤에 패널의 상태 줄과 경고 알림이 이유를 말한다(FX-BRK와 같은 사정).
- **한 번에 한 범위.** 패널은 열린 문서와 프로젝트를 한 번에 하나만 보인다(결정 8). 둘을 함께 보이는 배치를 원하면 리드의 판단이 필요하다.
- **절차·그룹 `.hbt`.** 이 파일들도 검사에 든다(결정 3).
- **설계 문서의 문장.** 설계 16장 UC-3.4 흐름 1의 "4단계를 다시 정할 때 본다(ADR 0032의 Q)", `ux.md` 2.1 문제 행과 팔레트 목록, 설명서의 문제 패널 절은 범위 밖이라 고치지 않았다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 보호 경로를 바꾸지 않았다.

## 리드에게 요청

1. `assembly_register.rs`의 가용성 검사에 `hbstudio.problems.check_project`를 더해 주기를 요청한다. 폴더 없음, 훑는 중, 팩 자리 없음이면 그 이유로 끈 모양이 되게 한다(FX-AI 병합 뒤).
2. 문서 꾸러미에 다음을 요청한다.
   - ADR: ADR 0032 Q를 닫는 결정. 내용은 지시의 판단 1~5와 위 결정 5·6·8이다.
   - 설계 16장 UC-3.4 흐름 1의 문장 고침.
   - `ux.md` 2.1 문제 행: 프로젝트 범위, [프로젝트 검사], Zed project diagnostics와의 차이. 차이는 요청으로만 돌고 한 번에 한 범위를 보인다는 점이다.
   - 팔레트 목록에 `문제: 프로젝트 검사`를 더함.
   - 설명서의 문제 패널 절.
3. 절차 파일과 그룹 명령 파일(`.hbt`)을 프로젝트 검사에서 뺄지 판단을 요청한다. 지금은 `FileKind::Test`라 든다.

## 소유자 확인 필요

- 문제 패널 머리 줄의 모양과 간격: 범위 단추 둘(고른 쪽의 강조), [프로젝트 검사] 단추, 프로젝트 범위의 신선도 낱말.
- 입력 세대 줄과 상태 줄(`찾는 중`, 거절)의 자리.
- 프로젝트 범위에서 파일 행, 보조 글(`편집기의 글` / `디스크의 파일`), 층 요약, 발견 행의 모양.
- 아래 패널이 낮을 때와 503개 파일일 때 넘은 사실 행의 모양.

REPORT FX-PRJ 9b3cd09d84f6517e1d5c5bd668885ae983624c85 gate=PASS

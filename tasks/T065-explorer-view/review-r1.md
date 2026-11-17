# T065 리뷰 (r2 커밋, 첫 리뷰)
- task: T065-explorer-view | round: 2 | reviewed_commit: f6189deafa4a33fd3a48a1e79eb4a2c9efcb98dd
- main_at_review: cd15706b1d50a79266cf9dd0a8e9e3da875e8115 | merge_tree: 65aad8060b7b90f7d59c47cad87232fb7f78bff3
- gate_on_merge: PASS | verdict: 수정 필요

리뷰어: reviewer-hbstudio-3(UI 짝, 운영 변경 2026-11-17 결정 기록 33). 리뷰 깊이: 전체(아직 리뷰하지 않은 내용의 rebase 회차). 지시서 초안은 reviewer-hbstudio-1이 썼다. 판정 전에 main이 움직여 새 main 위에서 재게이트했다(`review-r1-regate.md`).

## 수행한 검증

### 시험 병합과 gate (reviewer.md 3절)

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 13.3 GiB(8 GiB 이상) |
| 1~2 | main = `cd15706…`. detached |
| 3 | `git merge --no-ff --no-edit f6189de…` 충돌 없음. 28개 경로, 3520줄 추가·5줄 삭제 |
| 4 | merge_tree `65aad8060b7b90f7d59c47cad87232fb7f78bff3` |
| 5 | main의 gate 사본, `-ChangeBase cd15706…`로 PASS. PowerShell 도구에서 직접. 시험 결과 95개 단위 모두 ok, FAILED 0 |
| 6 | 전체 diff를 읽었다(모델 `hbs_project`의 `read_subdirectory`·`open_entry`·폴더 교체, 뷰 `hbs_view_explorer` 다섯 파일과 시험, 키트 아이콘, `hbstudio` 조립, 접점 문서 둘). 바뀐 경로 28개가 모두 수정 가능 경로 안 |
| 7 | 변이 7개, 리뷰어 시험 1개(아래) |

- r1(1d69646)과 r2(f6189de)는 `git range-diff`로 비교했다. 차이는 충돌한 세 파일(`Cargo.toml`, `Cargo.lock`, `crates/hbs_ui/NOTICE.md`)의 주변 문맥뿐이다. 내용은 같다.
- 새 아이콘 7개의 SHA-256을 review-3에서 다시 계산했다. 모두 `crates/hbs_ui/NOTICE.md`의 값과 같다. upstream `raw.githubusercontent.com/lucide-icons/lucide/0.577.0/icons/<file>.svg`를 받아 계산한 값과도 같다. 기존 13개 파일은 바뀌지 않았다. 새 파일에 CR 바이트가 없다.
- 백업 권한 맥락: 이 작업은 새 파일 IO 코드를 쓰지 않는다(`read_subdirectory`는 기존 `list_directory`를 부른다). 그래도 폴더 읽기를 다루므로 Git Bash에서 띄운 PowerShell로 `hbs_view_explorer`(15)와 `hbs_project`의 `workspace::` 시험(6)을 한 번 더 돌렸다. PowerShell에서와 같이 모두 통과했다.
- 제품 코드(`hbs_view_explorer/src`의 시험 밖, `folders.rs`, `service.rs`의 추가분)에 파일·프로세스·환경 변수 호출, `unwrap`·`expect`, `#[allow]`가 없다(grep).

### 구현을 읽기 전에 정한 기대값(지시서와 문서에서)

| 입력 | 기대 | 근거 |
|---|---|---|
| `# 😀한한`에서 `한` 찾기 | 첫 일치는 문자 위치 3(`#`, 공백, 😀 다음), 일치 2개, 행이 아님 | 결정 5(Unicode scalar, 겹치지 않는 셈은 구현이 정함) |
| `#` + 공백 + `a`×50000 + `한` + … | `한`의 문자 위치 50002. 발췌는 그 앞 24자부터라 강조는 발췌의 바이트 24..27 | 결정 5, 상수(보고서) |
| 같은 경로를 다시 고름 | 프로젝트 그대로, 목록만 다시 읽음 | 결정 1 |
| 미저장 문서가 있는 채 다른 폴더 | 확인. 확인하는 사이 편집되면 다시 확인 | 결정 1, I9 |
| 저장 중 문서가 있는 채 폴더 바꾸기·문서 닫기 | 바꾸지 않음·닫지 않음, 이유 표시 | 결정 1·3 |
| TC 목록 | 파일에서 처음 나온 순서, 떨어진 행도 그 슬롯의 행 수, 번호를 읽지 못한 행은 따로 셈 | 결정 4, HC-149 |

구현과 시험의 기대값이 위와 맞는다(`literal_search_covers_physical_lines_and_unicode_scalar_offsets`, `search_limits_are_explicit_and_long_line_excerpts_are_bounded`, `tc_counts_follow_first_occurrence_and_include_nonadjacent_rows`, 모델 `folder_change_checks_saving_again_and_reconfirms_new_dirty_revisions`).

### 변이 (review-3에서 하나씩 적용하고 그 패키지의 lib 시험을 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| M1 | `view.rs`의 `close_selected`와 `confirm`에서 "저장 중이면 닫지 않음" 분기 둘을 지움 | **살아남음**(탐색 15개 모두 통과). F2 |
| M2 | `folders.rs`의 `discard_documents`에서 저장 중 검사를 지움 | 잡힘(`folder_change_checks_saving_again…`) |
| M3 | `folders.rs`의 확인 승인 조건(보인 목록·stamp와 지금이 같음)을 "확인 상태이기만 하면"으로 | 잡힘(같은 시험) |
| M4 | `view.rs`의 `publish_search`에서 검색어 비교를 지움 | 살아남음. 요청 토큰 비교가 같은 경우를 막는다(관찰 3) |
| M5 | `data.rs`의 색인에 없는 행 수를 0으로 | 잡힘(TC 시험 둘) |
| M6 | `view.rs`의 `select`에서 지금 스냅샷 stamp와의 비교를 지움 | 살아남음. `activate_index`의 앞선 검사가 막는다(관찰 3) |
| M7 | `hbstudio`의 제목 연결에서 파일 이름을 빈 값으로 | 잡힘(`title_connector_tracks_folder_file_switch_and_closed_document`) |

### 리뷰어 시험 (끝나고 지웠다)

탐색 시험 모듈에 시험 하나를 잠시 더해 `cargo test --locked -j 4 -p hbs_view_explorer --lib reviewer_probe`로 돌렸다.
- 입력: 폴더 A를 열고 깨끗한 문서 하나를 연다. 폴더 B로 `prepare_folder`를 보내되 실행기를 돌리지 않아 읽기가 끝나지 않은 상태로 둔다. 그 상태에서 열린 문서 목록의 그 문서를 골라 닫기(`close_selected`)를 한다. 그 뒤 실행기를 끝까지 돌린다.
- 기대: B로 바뀐다(결정 1: 폴더 바꾸기는 그 요청의 완료·취소·새 요청으로만 끝난다).
- 관찰: 프로젝트가 A 그대로이고 폴더 바꾸기 상태가 사라졌다. 화면에 아무 문구도 없다. F1
- 실패한 시험이 남긴 `target\` 아래 폴더 둘은 지웠다. 시험 코드도 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 매니페스트의 일반 의존: gpui, hbs_ui, hbs_project, hbs_doc. dev: gpui test-support. gate 구조 검사 PASS. 보고서 r1에 `cargo tree` |
| 2 | 확인됨 | 뷰가 다른 뷰·IO 계층을 참조하지 않는다. 파일·프로세스 호출 없음(grep). 목록은 `refresh_directory`·`read_subdirectory`, 열기는 `open_entry`·`open_path` |
| 3 | 확인됨 | `folder_read_expand_refresh_failure_and_file_open_share_workspace`, `file_first_root_dirty_switch_cancel_confirmation_and_close_release_entities`, `cancelled_picker_changes_nothing_and_failed_file_open_keeps_visible_document` |
| 4 | 확인됨 | 모델 `folder_change_checks_saving_again…`(M2·M3가 잡힘), 앱 `explorer_menu_reopens_left…`(메뉴가 좌측을 연다). 다만 F1이 확인 상태를 다른 조작이 말없이 지우는 경우를 보였다 |
| 5 | 확인됨 | `folder_read_expand…`, `link_kinds_lossy_names_empty_and_failed_folders_are_explicit`, 모델 `subdirectory_task…` |
| 6 | 확인됨 | `tree_does_not_poll_and_lost_items_disappear_after_explicit_refresh` |
| 7 | 확인됨 | `virtual_tree_and_fifty_thousand_line_search_only_construct_visible_rows` |
| 8 | 확인됨 | 키·클릭으로 열기, 같은 엔터티, 비 UTF-8 오류 |
| 9 | **미충족** | 미저장 닫기의 확인·취소, 보이는 문서 "없음", weak handle 해제는 시험이 있다. "저장 중이면 닫히지 않는다"를 확인하는 시험이 없다(보고서 r1도 "분기와 함께 검토"라고 적었다). M1이 살아남는다. F2 |
| 10 | 확인됨 | M5가 잡힘 |
| 11 | 확인됨 | `tc_and_slot_selection_follow_stamp_and_missing_has_no_highlight`. M6은 관찰 3 |
| 12·13 | 확인됨 | 위 기대값과 같다 |
| 14 | 확인됨 | `search_selection_and_latest_request_never_rebind_old_coordinates`(토큰). M4는 관찰 3 |
| 15·16 | 확인됨 | 같은 시험, 가상화 시험 |
| 17 | 확인됨 | `navigation_shows_all_outcomes_and_requires_an_explicit_ambiguous_choice` |
| 18 | 확인됨 | `composing_keys_do_not_activate_the_explorer_and_tab_stays_in_region`, 앱 시험(문맥, 등록 순서, 예약 키·셸 키 불사용) |
| 19 | 확인됨 | 크기·지문 시험, NOTICE의 SHA-256, upstream 대조(리뷰어) |
| 20 | 확인됨 | `hbstudio`의 바뀐 것은 패널·메뉴·키 등록·제목 연결과, 메뉴에서 좌측을 여는 줄(결정 1이 허락한 방식)뿐. M7이 잡힘 |
| 21 | 확인됨 | 보고서 r1의 10분 점검표 |
| 22·23 | 확인됨 | 보고서, gate PASS(경로 28개 허용) |

## 결함

F1 [주요] `crates/hbs_view_explorer/src/view.rs`의 `cancel_confirmation`, `close_document`, `sync_confirmation`.
   어긴 요구: 매니저 결정 1(폴더 바꾸기의 순서: 읽기 → 확인 → 바꾸기, 취소는 사용자의 취소), "그 밖의 제약"의 "숨은 상태와 fallback이 없다", `reviewer.md` 4절 3(결과를 버리는 곳).
   실패 방식: 폴더 바꾸기와 문서 닫기의 두 확인이 서로를 말없이 지운다.
   - (가) 폴더 바꾸기를 요청해 목록을 읽는 중(또는 확인을 기다리는 중)에 열린 문서 하나를 닫으면, 그 요청이 사라진다. 프로젝트는 그대로이고, 확인도 오류도 남지 않는다. 깨끗한 문서를 닫아도 같다.
     - 재현: 위 "리뷰어 시험". 기대는 B, 관찰은 A
     - 원인 자리: `close_document`가 `cancel_confirmation`을 부르고, `cancel_confirmation`은 늘 `Workspace::cancel_folder_change`를 부른다. 문서 닫기 확인의 "취소" 단추도 같은 함수라, 그것을 눌러도 진행 중인 폴더 요청이 사라진다.
   - (나) 폴더 바꾸기 확인(미저장 목록)이 떠 있는 동안 열린 문서 목록에서 미저장 문서를 닫으려 하면, 닫기 확인이 만들어졌다가 `sync_confirmation`에서 바로 지워진다. 그 닫기 요청은 아무 문구 없이 사라진다. 코드로 확인했고 시험으로 재현하지는 않았다.
   - 기대: 한 조작이 다른 조작의 요청을 말없이 없애지 않는다. 막아야 하면 그 이유가 보인다.

F2 [주요] `crates/hbs_view_explorer/src/tests.rs`. 어긴 요구: 수용 기준 9("…저장 중이면 닫히지 않는다"), TS-1.
   실패 방식: 저장 중인 문서를 닫는 조작을 시험하는 곳이 없다.
   - M1(`close_selected`와 `confirm`의 저장 중 분기 둘을 지움)에서 탐색 시험 15개가 모두 통과한다.
   - 이 분기가 지켜 주는 것: 저장 도중에 문서 엔터티를 놓지 않는 것(결정 1·3, ER-7). 회귀가 나도 gate가 잡지 못한다.
   - 모델에는 저장을 붙잡아 두는 시험 수단이 이미 있다. 폴더 바꾸기 쪽은 그것으로 같은 경우를 시험했다(`folder_change_checks_saving_again…`).

F3 [경미] `crates/hbs_view_explorer/src/navigation.rs`의 `problem()`(`{:?}`로 컬럼), `request`(`{:?}`로 입력 값). 어긴 요구: 매니저 결정 6("사유의 한국어 문구 표는 이 뷰의 상수다").
   실패 방식: 위치 조회의 미확정 사유가 `Tc: 둘레 공백`처럼 Rust의 Debug 이름으로 보인다. 요청 줄은 `TC " 1" · Sequence "1"`처럼 Debug 따옴표와 escape가 붙는다. 뜻은 읽히고 동작에는 영향이 없다. T066 리뷰의 F1과 같은 종류다.

## 이전 결함의 상태

첫 리뷰라 없음.

## 지시서의 문제

- **원문 뷰의 확정하지 않은 줄 편집.** 지시서는 폴더 바꾸기와 문서 닫기 전에 미저장 "문서"를 확인하라고 했다. 원문 뷰에서 확정하지 않은 줄 편집(문서 모델 밖의 글자)은 다루지 않았다. 폴더를 바꾸거나 그 문서를 닫으면 그 글자는 말없이 사라진다. 탐색 뷰는 다른 뷰를 볼 수 없으니 개발자의 결함으로 세지 않았다. 창을 닫을 때의 확인 작업(`notes\drafts\close-unsaved-brief.md` 결정 2)이 같은 상태를 다룬다. 그 작업에서 폴더 바꾸기와 문서 닫기도 함께 볼지 정하면 된다.

관찰(결함 아님)
1. `hbs_view_explorer::create`가 자기 모양 객체(`UiAppearance::defaults`)를 만든다. 셸의 모양 객체와 따로라, 설정 화면이 셸의 모양을 바꿔도 탐색 패널은 따라가지 않는다. 원문 뷰(T064)와 같은 꼴이고 지시서가 정하지 않았다. 보드의 M2-A가 이 줄을 다룬다고 들었다.
2. 메뉴로 폴더를 열 때 확인이 떠도 포커스는 확인 단추로 옮겨지지 않는다. Esc(`ExplorerConfirmation` 문맥)는 포커스가 패널 안에 있을 때만 닿는다. 키보드만으로는 Tab으로 패널에 들어가야 한다. 사용자 점검표 1·4번에서 함께 보면 좋다.
3. M4와 M6은 앞선 검사(요청 토큰, `activate_index`의 stamp 검사)가 같은 경우를 막아서 살아남았다. 두 번째 방어선이라 결함으로 세지 않았다.
4. 보고서의 점검표는 dev-b worktree의 debug exe를 띄우게 되어 있다. 사용자 점검에는 release를 따로 빌드해 주는 것이 좋다.
5. 보고서 r1의 머리에는 Instruction-Rev 10이 적혀 있다(그때 AGENTS.md가 10이었다). r2는 11이다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 Windows의 폴더 고르기 창, 한글 IME, 글리프, 아이콘 선명도, 높은 DPI, 좁은 창에서 확인 단추의 접근 | 창 없는 시험과 그리기 기록으로만 봤다. 실행 파일을 띄우지 않았다. 사용자 확인 필요 |
| F1 (나)의 시험 재현 | 코드로 확인했다 |
| 네트워크 폴더·느린 폴더에서의 읽기 시간 | 재지 않았다. F1 (가)가 실제로 얼마나 자주 일어날지는 읽기 시간에 달렸다 |
| 성능 목표 | 재지 않았다. 확인한 것은 만들어진 행 수가 보이는 범위에 비례한다는 것뿐이다 |
| 실제 hilbench | 이 작업은 hilbench와 무관하다 |

## gate 출력

시험 병합 트리(main cd15706 위)에서 main의 gate 사본을 돌렸다. 로그(review worktree `target\t065-r2-gate.log`)의 머리, 이 패키지의 시험, 끝부분이다.

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md; change-base=cd15706b1d50a79266cf9dd0a8e9e3da875e8115
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
[gate] START format
[gate] START clippy
[gate] START tests
     Running unittests src\lib.rs (target\debug\deps\hbs_view_explorer-be3a0833e6675c8e.exe)
running 15 tests
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
...
[gate] START dependencies
[gate] Architecture: 17 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
licenses ok, sources ok
[gate] START paths
[gate] Paths: 28 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

`test result: ok`가 95번, `FAILED`가 0번이다. 실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit=0`.

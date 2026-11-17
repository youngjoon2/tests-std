# T065 r1 보고
- Instruction-Rev: 10
- task: T065-explorer-view | round: 1 | status: done
- branch: task/T065-explorer-view | commit: 1d69646d8418981533b3752d3830a2856409755d | gate: PASS

## 변경 요약

- 좌측 탐색 패널: 파일 나무, 열린 문서, TC·슬롯, 보이는 문서 검색, 위치로 이동.
- 폴더 열기는 새 root 목록 읽기 성공 뒤 저장 중 검사와 미저장 확인을 거쳐 교체한다. 오류·취소는 기존 문서를 유지한다. 메뉴는 좌측 영역을 먼저 연다.
- 하위 폴더 읽기와 상대 파일 열기, 폴더 교체 상태를 기존 모델 표면에 더했다. 원문 뷰는 바꾸지 않았다.
- Lucide 0.577.0 아이콘 7개와 출처·해시 시험을 추가했다. 앱에는 패널·메뉴·키 등록·제목 연결을 추가했다.
- 실제 창·실행 파일·AI 에이전트·hilbench를 띄우지 않았다. 입력·그리기 검증은 GPUI 시험 플랫폼 안에서만 했다.

## 수용 기준별 근거

아래 탐색 시험은 `crates/hbs_view_explorer/src/tests.rs`에 있다. 모델 시험은
`crates/hbs_project/src/workspace/tests.rs`, 조립 시험은 `crates/hbstudio/src/main.rs`다.

| 기준 | 근거 |
|---|---|
| 1·2 경계 | gate 구조·의존 검사와 아래 cargo tree. 제품 뷰에 파일·프로세스·네트워크 호출·Editor 사용 없음. 모델 서비스만 호출 |
| 3 폴더 열기 | `folder_read_expand_refresh_failure_and_file_open_share_workspace`, `file_first_root_dirty_switch_cancel_confirmation_and_close_release_entities`, `cancelled_picker_changes_nothing_and_failed_file_open_keeps_visible_document` |
| 4 확인·저장 중·닫힌 좌측 | `file_first_root_dirty_switch_cancel_confirmation_and_close_release_entities`, 모델 `folder_change_checks_saving_again_and_reconfirms_new_dirty_revisions`, 앱 `explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection` |
| 5 종류·순서·한도·오류 | `folder_read_expand_refresh_failure_and_file_open_share_workspace`, `link_kinds_lossy_names_empty_and_failed_folders_are_explicit`, 모델 `subdirectory_task_keeps_root_publication_and_returns_errors_without_substitutes` |
| 6 명시 다시 읽기 | `tree_does_not_poll_and_lost_items_disappear_after_explicit_refresh`, `folder_read_expand_refresh_failure_and_file_open_share_workspace`. 읽기 횟수와 시험 실행기 시각·활성 사건으로 확인 |
| 7 나무 가상화 | `virtual_tree_and_fifty_thousand_line_search_only_construct_visible_rows`: 4,096개+한도 행의 처음·가운데·끝에서 실제 생성 수 < 40, paint 수+4 이하 |
| 8 파일 열기 | `tree_keyboard_opens_root_relative_csv_and_keeps_folder_cursor_on_expand`, `tree_pointer_opens_csv_without_a_second_activation_or_list_reentry`, `cancelled_picker_changes_nothing_and_failed_file_open_keeps_visible_document`. 키·클릭, 같은 파일 엔터티 재사용·비 UTF-8 오류 확인 |
| 9 문서 목록·닫기 | `file_first_root_dirty_switch_cancel_confirmation_and_close_release_entities`: root 밖 문서, 미저장 확인·취소, visible 비움, weak handle 해제. 저장 중 닫기 거절은 현재 DocumentSnapshot.saving을 확인하는 close_selected/confirm 분기와 함께 검토 |
| 10 TC 수·슬롯 수·미색인 | `tc_counts_follow_first_occurrence_and_include_nonadjacent_rows`, `tc_and_slot_selection_follow_stamp_and_missing_has_no_highlight`. MIXED_TC 및 손으로 쓴 비인접 fixture |
| 11 공유 선택·stamp | `tc_and_slot_selection_follow_stamp_and_missing_has_no_highlight`. 준비 결과·화면 stamp와 실제 현재 문서 stamp를 모두 확인한 뒤 select |
| 12 검색 규칙 | `literal_search_covers_physical_lines_and_unicode_scalar_offsets`: 한글·BMP 밖 문자·대소문자·주석·헤더·깨진 행·인용 줄바꿈·BOM·줄바꿈·빈 검색어 |
| 13 결과/발췌 한도 | `search_limits_are_explicit_and_long_line_excerpts_are_bounded`: 4,097줄과 10만 글자 줄, 손으로 센 문자 위치·UTF-8 강조 경계 |
| 14 최신 승리 | `search_selection_and_latest_request_never_rebind_old_coordinates`: 이전 토큰/검색어/stamp의 완료를 새 요청 뒤 명시적으로 전달. sleep 없이 거절 확인 |
| 15 결과 선택 | 같은 시험에서 행은 Row, 주석은 기존 선택 유지와 줄 번호·이유 표시 |
| 16 검색 가상화 | `virtual_tree_and_fifty_thousand_line_search_only_construct_visible_rows`: 5만 줄에서 결과 한도·처음·가운데·끝의 생성 수 확인 |
| 17 위치 이동 | `navigation_shows_all_outcomes_and_requires_an_explicit_ambiguous_choice`: 다섯 갈래·후보 직접 선택·둘레 공백·명령 없음·편집 뒤 낡음 |
| 18 키·IME | `composing_keys_do_not_activate_the_explorer_and_tab_stays_in_region`, 앱 `explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection`. 문맥·등록 순서·예약 키 불사용 |
| 19 아이콘 | 기존 `icons::tests::all_lucide_bytes_match_the_pinned_upstream_release`를 20개로 확장. 길이·FNV-1a, NOTICE에 SHA-256·원출처. 기존 13개 SVG 변경 없음 |
| 20 조립·제목·회귀 | 앱 `title_connector_tracks_folder_file_switch_and_closed_document`, 기존 앱·셸·원문 시험을 포함한 전체 gate |
| 21 사용자 확인 | 아래 10분 점검표 |
| 22 수·시간·출처 | 최종 실행 통계 및 출처 절 |
| 23 gate·경로 | 아래 최종 gate 출력. 모든 변경이 지시서의 허용 경로 안 |

## 설계 결정과 이유

1. **폴더 교체**: Workspace에 준비 상태를 더해 메뉴와 버튼이 동일한 절차를 쓴다. 읽기 실패는 빈 목록으로 치환하지 않는다. 미저장 경로 전체를 별도 VirtualList로 보이고 확인/취소를 Button으로 구성한다. 확인 뒤 문서 revision이 달라졌으면 새 확인을 요구하며, 저장 중은 교체를 거절한다. 고르기 취소는 아무 모델 메서드도 부르지 않는다.
2. **확인의 위치**: 메뉴 콜백이 `Shell::set_open(Left, true)`를 먼저 부른다. 확인과 오류는 탐색의 페이지 전환부 위에 항상 있다. 화면이 너무 작아 셸이 좌측을 숨기는 배치는 기존 셸의 공간 제한 정책이며, 실제 최소 창 크기에서의 가독성은 사용자 확인 사항이다.
3. **모델 접점**: 하위 폴더 Task는 결과를 호출자에 돌려주고 root publication을 건드리지 않는다. `open_entry`는 OsString 상대 경로를 Project::open에 그대로 보낸다. 절대 파일 열기와 공통 내부 게시 함수를 써서 동시에 여러 열기에서도 마지막 요청만 visible을 결정한다.
4. **패널 구성**: 파일·열린 문서·TC·검색·위치 버튼으로 페이지를 바꾼다. 좌측 폭에서 다섯 목록의 높이를 동시에 나누지 않기 위해서다. 탭 순서는 보이는 페이지의 버튼·입력·목록·확인으로 돌며 셸 FocusRegion을 사용한다. 페이지/확인 숨김은 restore_hidden_focus, 가상 행 제거는 계속 살아 있는 목록 handle로 처리한다. 나무의 선택과 펼침은 원래 경로로 유지한다.
5. **파일 나무**: 모델의 순서를 바꾸지 않고 숨김·시스템 문구도 붙인다. 표시 손실을 알리며 lossy 이름을 ID로 쓰지 않는다. 링크 종류는 표시만 한다. 최초 펼침 1회 및 명시 다시 읽기만 있고 폴링·활성 시 재조회는 없다.
6. **준비와 수명**: 나무·TC·검색·위치 결과의 전체 순회는 백그라운드에서 수행한다. 목록 render는 보이는 행만 만든다. 준비 중에는 진행 문구만 보이며 빈 결과로 표시하지 않는다. 열린 문서 행은 WeakEntity를 보관한다. 프로젝트 변경 시 관찰·작업을 놓고, 사용하던 스냅샷·준비 목록의 해제도 백그라운드로 넘긴다. 문서를 닫은 뒤 실제 weak handle이 사라지는 것을 시험한다.
7. **검색**: 원문 그대로, 대소문자 구분, 겹치지 않는 부분 일치다. Unicode 정규화·공백 trim 없음. 물리 줄별 하나의 결과, 최대 `SEARCH_LIMIT=4096`, 첫 일치 앞 `CONTEXT_BEFORE=24`자부터 `EXCERPT_LIMIT=120`자다. 긴 줄의 복사를 제한하면서 문맥을 제공하기 위한 ST-3 상수다. 문자 좌표는 Unicode scalar, 그리는 경계에서만 UTF-8 바이트 범위로 변환한다. 초과와 앞/뒤 잘림을 표시한다.
8. **선택·위치**: 계산 결과의 stamp 외에 조작 순간 Workspace.visible의 실제 stamp도 확인한다. 행이 아닌 검색 결과는 선택을 바꾸지 않는다. 위치 입력은 그대로 전달하며 Command가 빈 경우만 None이다. LookupError의 부분 관찰을 완전한 Exact 등으로 승격하지 않는다.

키 배치:

| 문맥 | 키 | 동작 |
|---|---|---|
| Explorer | Ctrl+Shift+O / Ctrl+R | 폴더 열기 / root와 펼친 폴더 다시 읽기 |
| ExplorerList | Enter | 선택 항목 활성 |
| ExplorerTree | Right / Left | 펼치기 / 접기 |
| ExplorerDocuments | Delete | 문서 닫기(미저장 확인) |
| ExplorerConfirmation | Esc | 확인 취소 |
| 입력 | Enter | 검색 결과에 포커스 / 위치 조회 |
| 키트 | Tab·Shift+Tab, Up·Down·Home·End | 영역 안 순환·목록 이동 |

## gate 출력

최종 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md
```

최종 gate 실측 시간은 127.859초다. 총 811개 통과, 실패 0, 무시 0이다.
시험 출력 92개 실행 단위의 시간 합은 94.38초이며, gate 벽시계 시간과 구분한다.
새 시험은 탐색 15개·모델 2개·앱 2개, 총 19개다.

| 관련 시험 실행 단위 | 통과 수 | 실행 시간 |
|---|---:|---:|
| hbs_view_explorer | 15 | 0.29초 |
| hbs_project | 93 | 1.68초 |
| hbs_ui | 67 | 0.20초 |
| hbstudio 단위 시험 | 5 | 0.08초 |
| hbs_view_source 회귀 | 17 | 1.35초 |

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-a74a294cd07044b28638cca60cf74e5c.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 28 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 추가한 메뉴 시험이 Shell 중복 갱신을 검출했다. 메뉴 콜백의 좌측 열기와
고르기 시작을 window.defer로 넘겨 수정했으며, 같은 시험이 최종 gate에서 통과했다.
당시 원인 메시지와 종료 부분 원문(개인 캐시 경로가 든 위치 행은 제외):

```text
cannot update hbs_shell::shell::Shell while it is already being updated
```

```text
test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
[gate] FAIL [tests]: cargo failed (exit 101)
```

gate 뒤 사용자 점검용 실행 파일을 `cargo build --locked -j 4 -p hbstudio`로
빌드했다. 실제 실행은 하지 않았다. 빌드 종료 출력:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.31s
```

## 접점

`docs/interfaces/hbs_project.md` 12절에 추가 제안과 소비자 fixture를 적었다.
T038·T051·T061·T064의 기존 설명 절은 그대로다.

- `Project::read_subdirectory(relative, cx)`
- `Workspace::open_entry(relative, cx)` 및 ProjectNotOpen/RelativeFileRequired 오류
- `prepare_folder`, `folder_change`, `confirm_folder_change`, `cancel_folder_change`, `report_folder_error`
- `FolderChange`, `FolderStatus`, `DiscardDocument`

기존 set_project/show_document/open_path의 공개 시그니처·의미는 유지한다.
set_project는 추가된 폴더 준비 상태도 무효화하며, open_path와 open_entry가 같은
내부 열기 게시 절차를 공유한다. 폴더 이름의 정확한 경로 값이 같으면 새 Project를
만들지 않고 목록만 읽는다. 다른 철자로 같은 폴더를 고르면 새 Project가 되는 한계를
12절에 명시했다. 파일 정체의 중복 판단은 기존 볼륨·파일 ID 규칙 그대로다.

키트는 Folder/FolderOpen/File/Search/Refresh/Link/Down 아이콘만 더했다.
접점 3 문서는 허용된 아이콘 출처 목록만 고쳤다.

## 지시서와 다른 점, 남은 것

- 새 파일 IO 구현·외부 의존·설정·환경 변수·폴링·실행 서비스 연결 없음.
- 보고서 Instruction-Rev는 실제 AGENTS.md와 필독에 지정된 10을 사용했다(지시서 머리에는 11로 적혀 있음).
- T064 원문 뷰는 현재 공유 선택의 Row에 반응한다. TC·슬롯을 원문 뷰에서 어디로 넘길지는 지시서가 T064 범위로 정했고, 이 작업은 그 코드를 바꾸지 않았다. 탐색의 TC·슬롯 공유 선택·자체 강조는 시험했다.
- 실제 Windows 폴더 고르기 창·IME·글꼴·높은 DPI·아이콘 선명도는 사용자 확인 필요다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 패키지 일반 의존은 gpui, hbs_ui, hbs_project, hbs_doc뿐이다. dev 의존은 gpui의
test-support다. lock에는 새 패키지와 hbstudio의 연결만 추가했다. 기존 외부 패키지
버전·출처 변경 없음. hbs_project와 hbs_ui의 매니페스트 변경 없음.

```text
hbs_view_explorer v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_explorer)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

- Lucide 0.577.0 원본 SVG 7개: `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/icons/<file>.svg`. ISC 및 Feather MIT. SHA-256은 hbs_ui/NOTICE.md, 원문 라이선스는 기존 assets/lucide/LICENSE. 다운로드 중간 파일은 target/t065-lucide 아래에 있다.
- GPUI API·창 없는 시험 패턴은 기존 키트/원문 모듈과 Apache-2.0 GPUI 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 app.rs, platform.rs, window.rs, app/context.rs, app/test_context.rs, elements/div.rs를 참고했다. 새 뷰의 NOTICE.md에도 기록했다. GPL 크레이트 열람·복사 없음.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. TC 색인과 위치 찾기는 기존 hbs_doc의 해석·가정·미확정을
그대로 사용하며 실행 순서·명령 지원·실행 가능·검사 성공·HW 결과를 주장하지 않는다.

## 매니저에게 요청

- 접점 2의 추가 표면과 접점 3의 아이콘 추가를 리뷰·병합으로 확정해 달라.
- TC·슬롯 선택에 대한 원문 뷰의 반응은 T064 후속 필요 여부를 확인해 달라. 여기서는 범위 밖 코드를 고치지 않았다.

## 사용자 확인 필요 — 10분 점검표

실행 명령(사용자가 직접 실행):

```powershell
& 'D:\hbstudio-wt\dev-b\target\debug\hbstudio.exe'
```

1. (1분) 폴더 열기로 한글·공백 이름의 시험 폴더를 고른다. 좌측을 닫은 뒤 메뉴의 폴더 열기를 눌러 좌측이 다시 열리고 오류/확인이 보이는지 확인한다.
2. (1분) 파일 페이지에서 하위 폴더를 펼치고 접는다. CSV/CSV 대문자 확장자·빈 폴더·이름이 보이는지 확인한다. 폴더 안 파일을 바꾼 뒤 다시 읽기를 눌러 관찰 목록과 펼침을 확인한다.
3. (1분) 파일을 열고 열린 문서 페이지에서 두 문서를 오간다. 전체 경로 툴팁, 보이는 문서·미저장 표시를 확인한다. 원문을 편집한 뒤 닫기/취소를 모두 확인한다.
4. (1분) 미저장 문서를 둔 채 다른 폴더를 고른다. 모든 미저장 이름과 편집 손실 안내, 취소 시 유지, 확인 시 문서 없음 상태를 확인한다.
5. (1분) TC·슬롯을 고르고 탐색의 공유 선택 강조를 확인한다. 원문 뷰의 반응도 기록한다(현재 Row 반응과 TC·슬롯 후속 범위를 구분).
6. (2분) 한글 IME로 검색어를 조합하면서 Enter/Esc/방향키를 누른다. 조합 중 폴더/선택 조작이 실행되지 않는지, 확정 후 검색되는지 확인한다. 행 결과·주석 결과를 각각 고른다.
7. (1분) 같은 TC/Sequence/Command가 반복된 문서에서 위치 조회를 한다. 모호 후보를 직접 고르기 전에는 선택이 바뀌지 않는지 확인한다. Command를 비우고 슬롯까지 결과도 확인한다.
8. (2분) 제목 표시줄의 폴더·파일 이름, 아이콘 7종, 높은 DPI에서 글자·경계·검색 강조·툴팁 가독성을 확인한다. 페이지 버튼과 Tab 이동, 좁은 창의 확인 버튼 접근도 확인한다.

## 사용자 지시

> [dev-b] T065 r1: D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md를 읽고 수행

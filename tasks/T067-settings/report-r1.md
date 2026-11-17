# T067 r1 보고
- Instruction-Rev: 10
- task: T067-settings | round: 1 | status: done
- branch: task/T067-settings | commit: 64c8e005019a69bdc8c39b306fea3050aa1c6969 | gate: PASS

## 변경 요약

여덟 항목의 설정 서비스와 설정 패널·상태 표시줄 항목을 구현했다. 설정은 엄격한 UTF-8 JSON 객체이며, 변경한 값의 자리만 바꾸고 나머지 원문을 보존한다. 읽기·해석·경로 관찰·저장은 하나의 백그라운드 FIFO에서 수행한다. 적용 상태를 먼저 게시한 뒤 저장하고, 외부 변경·쓰기 실패·잘못된 값·깨진 파일을 구분한다.

패널은 키트의 모양 객체, 입력창, 버튼, 가상 목록, 포커스 영역을 쓴다. 파일 경로·저장 상태·견본 표시를 스크롤 밖 머리에 두었다. 경로는 Enter/포커스 이탈에서 확정하며 Escape는 미확정 입력을 버린다. 조합 중 문자열은 Enter로 저장하지 않는다. 제품 등록과 경로 소비는 이번 범위 밖이다.

실제 AppData를 사용하지 않는 `settings` 견본을 추가했다. 실제 창·에이전트·hilbench는 실행하지 않았다. 시험의 입력·활성화는 GPUI 시험 플랫폼 안의 가짜 사건뿐이다.

## 수용 기준별 근거

모델 시험은 `crates/hbs_project/src/settings/tests.rs`, 화면 시험은 `crates/hbs_view_settings/src/tests.rs`, 견본 시험은 `crates/hbs_view_settings/examples/settings.rs`에 있다. 아래 시험 이름은 해당 파일 안의 함수 이름이다.

| 기준 | 근거 |
|---|---|
| 1 | gate의 의존 방향·라이선스 검사 PASS. 일반 의존 세 개. 아래 `cargo tree` 출력 참조. `hbs_project` 매니페스트는 `Win32_UI_Shell` 한 feature만 추가 |
| 2 | gate 경로 검사: 허용된 16개 파일. `lib.rs`는 `pub mod settings;` 한 줄. 제품의 프로세스 실행·환경 변수 읽기·인자 해석 없음. 견본의 `current_exe`는 격리 폴더 산출에만 사용 |
| 3 | `missing_read_does_not_create_and_first_write_contains_only_selected_item`: 없는 파일을 읽거나 빈 항목을 초기화해도 디렉터리·파일 미생성 |
| 4 | `all_eight_values_and_unknown_values_are_distinct`, `panel_loading_defaults_read_values_and_keyboard_theme_save`: 여덟 값과 모양 객체의 테마·두 크기 확인 |
| 5 | 서비스 생성 직후 `Loading`, 위 화면 시험에서 읽기 전 패널의 읽는 중 확인 |
| 6 | `broken_files_block_every_edit_and_keep_original_bytes`: 비 UTF-8/빈 파일/구문/주석/끝 쉼표/배열/중복 키/상한 초과와 원문 불변. `status_item_exposes_invalid_broken_conflict_unavailable_and_unsaved`: 깨진 파일 상태 표시·기본값 알림·버튼으로 덮어쓰기 불가 |
| 7 | `all_eight_values_and_unknown_values_are_distinct`, `invalid_paths_never_use_default_file`, 화면의 상태 항목 시험: 모르는 테마·잘못된 크기·잘못된 경로의 원문과 이유, 모양 기본값 예외, 경로의 기본 위치 대체 금지 |
| 8 | `font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization`: 모르는 키 1,000개에서 생성 행 수 30 미만. `unknown_large_numbers_are_preserved_and_nesting_is_bounded`: 부동소수 범위를 넘는 모르는 숫자도 보존 |
| 9 | 바이트 시험의 BOM/CRLF, `unavailable_directory_and_unknown_location_have_different_edit_policy`, `linked_settings_and_uncreatable_parent_are_preserved`: 폴더·hard link 원본 보존과 위치 조회 실패. reparse 거절은 코드 확인; 실제 symlink 생성 시험은 미실시 |
| 10 | `absent_hilbench_uses_only_explicit_local_base`, `paths_are_observed_only_on_read_or_that_path_change`, `invalid_paths_never_use_default_file`: 시험 Local 바탕, 기본 파일 존재/부재, 명시 경로·한글/공백·잘못된 확장자·폴더·부재. 화면은 경로와 실행해 보지 않았다는 사실 표시 |
| 11 | `codex_requires_both_explicit_paths_and_correct_extensions`: node/entry 각각의 부재·확장자, 진입 파일 옆 node를 대체로 사용하지 않음, 두 파일이 있을 때만 합성 상태 사용 가능 |
| 12 | 위 모델 시험과 `presentation::path_help`, `path_notice`: 빈 Claude/Copilot은 사용 불가, PATH 검색 없음, M1 미정 표시 |
| 13 | `paths_are_observed_only_on_read_or_that_path_change`: 파일 삭제 후에도 다른 항목 편집으로 관찰이 갱신되지 않고, 명시적 다시 읽기에서 바뀜 |
| 14 | `presentation::path_help`: hilbench 다음 연결, 에이전트 다음 실행, 진행 중 대화 유지 문구 |
| 15 | 화면의 테마 키보드 시험과 글꼴 경계 시험, `SettingsAppearance` 관찰 연결. `delayed_first_save_publishes_applied_value_and_never_overtakes_later_save`: 저장을 보류한 동안 적용 값/Saving 게시 확인 |
| 16 | `bytes_outside_changed_value_survive_bom_crlf_unknown_invalid_and_korean`: 손작성 기대 바이트와 동일. CRLF/BOM/모르는 값/다른 잘못된 값/한글/공백 보존 |
| 17 | `insert_and_remove_preserve_neighbors_and_empty_object_whitespace`, 없는 파일 첫 저장 시험: 삽입 범위 외 불변, 유효한 재해석, 첫 항목만 생성 |
| 18 | 같은 삽입·삭제 시험과 화면 글꼴 초기화 시험: 처음/중간/마지막/유일한 키 삭제, 다른 원문 보존 |
| 19 | `committed_path_enter_blur_empty_escape_and_ime_have_distinct_effects`: 미확정 입력 무저장, Enter/blur 확정, 빈 입력 삭제, Escape 복원, IME 조합 중 Enter 무저장, 한글 UTF-8 직접 기록 |
| 20 | `external_edit_is_reloaded_without_overwrite`, 화면 상태 항목 시험: 외부 바이트 유지, 다시 읽은 테마와 외부 변경 알림 |
| 21 | `readonly_failure_keeps_applied_value_then_reload_discards_it_without_temp`, `replacement_lock_failure_removes_temp_and_keeps_original`, `parent_creation_failure_retains_applied_value_without_a_file`: 적용 유지, 원본 유지, 임시 파일 없음, 다시 읽기 알림. 화면 상태 항목 시험은 상태 표시줄까지 확인 |
| 22 | `fifo_service_publishes_only_in_request_order`, `delayed_first_save_publishes_applied_value_and_never_overtakes_later_save`: 16→17→18 순서와 최종 18, oneshot으로 앞 저장 지연 제어, sleep 없음 |
| 23 | 없는 파일 시험·깨진 파일 시험·화면 생성/다시 읽기 시험에서 무쓰기 확인 |
| 24 | `SettingKey::ALL` 여덟 항목과 render의 모양/연동 두 묶음. 저장 키는 여덟 개뿐. UI 상태 키 없음 |
| 25 | `Notice`는 키트 아이콘+문구+전체 툴팁. 모르는 항목은 Warning+키+원문. 고정 머리의 경로·파일 상태·저장 상태는 Tab 순환 후에도 같은 bounds라는 시험 포함. 실제 시각 확인은 점검표 |
| 26 | 글꼴 경계/잘못된 값 시험, 키보드 테마 시험. 16개 버튼·5개 입력·가상 목록의 총 22개 포커스를 Tab으로 한 바퀴 돌고 처음으로 돌아옴 |
| 27 | 뷰 고유 키 바인딩 없음. 견본/시험 앱은 키트 초기화 뒤 `install_text_input_keymap`을 마지막에 호출. 예약 키·셸 키·Ctrl+, 미등록 |
| 28 | `status_item_exposes_invalid_broken_conflict_unavailable_and_unsaved`: 잘못된 값/깨진 파일/외부 변경/읽기 불가/저장 실패 각각 상태 표시줄 문자열 확인 |
| 29 | 아래 release 빌드 결과. 견본의 `roots` 시험은 exe 아래 바탕과 격리 제목을 확인. 견본은 `known_folders()`를 호출하지 않음 |
| 30 | 아래 15분 사용자 확인 점검표 |
| 31 | `docs/interfaces/hbs_project_settings.md`: 공개 표면·호출 순서·파일 형식·바이트 범위·오류·저장·경로·제한·fixture |
| 32 | 아래 시험 수/시간·gate 시간·출처/라이선스 |
| 33 | 최종 gate PASS. 커밋은 허용된 16개 파일뿐이며 커밋 뒤 `git status --porcelain` 출력 없음 |

## 설계 결정과 이유

### 파일과 원문

파일은 Roaming AppData known folder 아래 `hbstudio/settings.json` 하나다. `known_folders()`는 Windows API만 쓴다. 환경 변수/PATH/다른 위치 검색은 없다. 시험과 견본은 두 바탕 폴더를 명시적으로 주입한다. main의 설정 위치 결정(1814c55)도 Roaming을 선택하여 지시서의 권고와 일치한다.

키는 최상위 `theme`, `ui_font_size`, `buffer_font_size`, `hilbench_path`, `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path` 여덟 개다. 별도 schema/version 키는 없다. `serde_json::RawValue`로 JSON 문법을 검사하고 span 스캐너로 모든 객체의 중복 키와 최상위 필드 범위를 찾는다. 모르는 큰 숫자도 원문으로 보존한다. 크기 상한은 1 MiB: 여덟 항목과 수천 개의 모르는 항목을 수용하되 입력 메모리를 제한한다. 재귀 깊이는 128로 제한하고 초과 파일을 덮어쓰지 않는다.

기존 값은 값 토큰만 교체한다. 첫/중간 키 삭제는 해당 키의 시작부터 다음 키 직전까지(뒤 쉼표 포함), 마지막 키는 앞 값 끝부터 해당 값 끝까지(앞 쉼표 포함), 유일한 키는 키 시작부터 값 끝까지다. 추가는 마지막 값 뒤 또는 빈 객체의 여는 중괄호 뒤에 새 토큰만 삽입한다. 원래 CRLF·BOM·순서·공백·다른 잘못된 값·모르는 키는 재직렬화하지 않는다. 새 한글은 UTF-8 문자 그대로 쓴다. 상세한 범위와 예는 접점 설명에 있다.

### 순서와 상태

파일당 서비스 하나와 FIFO 작업자 하나를 둔다. 한 변경은 검증/원문 편집 → 적용 값과 `Saving` 게시 → 포그라운드 수신 확인 → 저장 → 결과 게시 순서다. 빠른 글꼴 클릭은 `StepFont`를 FIFO 안에서 계산하여 이전 게시 값 기준의 중복 증감을 막는다. 읽기는 `Reload`를 명시적으로 보낼 때만 한다.

쓰기 직전과 임시 파일 교체 직전에 마지막 읽기 바이트와 비교한다. 외부 변경이면 재시도 없이 다시 읽고 해당 항목에 외부 변경 상태를 남긴다. 쓰기 실패는 적용 값을 유지한다. 다시 읽기가 미저장 변경을 버렸다는 상태도 별개다. 파일 읽기만 성공한 상태를 저장됨이라고 부르지 않는다.

| 상태/이유 | 화면 문구의 핵심 | 아이콘 |
|---|---|---|
| 최초 읽기 전 | 읽는 중 | Info |
| 항목 없음 | 비었음; 모양이면 기본값 사용 | Info |
| 유효한 값 | 설정 값 | Info |
| 잘못된 모양 | 원문·이유 + 기본값으로 그림(system/16px/15px) | Error |
| 잘못된 경로 | 사용 불가(설정 오류) + 이유 | Error |
| 깨진/읽을 수 없는 파일 | 깨진 설정 파일/설정 파일 사용 불가 + 줄·발췌/OS 원인 | Error |
| 모르는 키 | 이 버전이 모르는 설정 · 원문 보존 | Warning |
| 파일 관찰 성공 | 파일 있음 · 경로 · 실행해 보지 않았다 | Info |
| 경로 부재/형식 오류 | 사용 불가 + 기본/명시 경로와 이유 | Error |
| 저장 중/완료 | 저장 중 / 저장됨 | Info |
| 저장 실패 | 저장 안 됨 + 원인 | Error |
| 외부 변경 | 바꾼 것을 저장하지 않았다(파일이 밖에서 바뀜) | Error |
| 다시 읽기로 미저장 값 버림 | 저장 안 됨인 변경을 버리고 파일의 값으로 돌아옴 | Info |

금지 표시·디스크 전용 아이콘은 현 키트에 없으므로 Error/Info와 고정 문구를 결합했다. 새 아이콘이나 키트 변경은 없다. 색 없이도 텍스트와 모양으로 구분하며, 잘린 설명은 키트의 전체 툴팁으로 읽는다.

### 시험과 빌드

새 시험은 총 24개다: 설정 모델 18개, 화면 5개, 견본 1개. 최종 gate에서 모델 시험을 포함한 `hbs_project` 105개는 1.58초, 화면 5개는 0.64초, 견본 1개는 0.00초였다. 모델 18개만의 분리 시간은 측정하지 않았다. 시험은 실제 Windows 창이 없는 플랫폼에서 실행했다. 최종 gate 전체 시간은 116.181초다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T067-settings\brief.md
cargo build --locked --release -p hbs_view_settings --example settings -j 4
```

릴리스 빌드는 성공했다. 명령 전체 176.716초, cargo 출력은 다음과 같다.

```text
    Finished `release` profile [optimized] target(s) in 2m 56s
```

견본 exe: `D:\hbstudio-wt\dev-a\target\release\examples\settings.exe`.
견본 설정 파일: `D:\hbstudio-wt\dev-a\target\release\examples\t067-settings-example\settings\settings.json`.
견본 Local 바탕은 같은 전용 폴더의 `local`이다. 개발자가 이 견본을 띄우지는 않았다.

### 사용자 확인 필요: 15분 점검표

사용자가 아래 명령으로 실행한다.

```powershell
& 'D:\hbstudio-wt\dev-a\target\release\examples\settings.exe'
```

1. **1분:** 창 제목과 패널 머리의 `개발용 견본 — 실제 설정 파일이 아님`, 전용 폴더 경로를 확인한다. 창 아래까지 스크롤해도 파일 경로/저장 상태가 머리에 남는지 본다.
2. **2분:** system/light/dark를 바꾸어 바로 반영·저장되는지 본다. system에서 Windows 밝기 설정을 바꾸어 알림을 따라 바뀌는지 확인한다.
3. **2분:** UI/내용 글꼴을 각각 바꾼다. 글자와 관련 치수가 함께 바뀌는지, 12/24 경계 버튼의 이유가 보이는지 본다. 기본값으로 복구한다.
4. **3분:** 가짜 한글·공백 경로를 입력한다. 조합 중 Enter, 확정 후 Enter, Tab 이탈, Escape, 빈 칸 확정을 비교한다. 긴 경로의 편집·잘림·전체 툴팁을 확인한다. 실제 실행은 요청하지 않는다.
5. **3분:** 위 견본 JSON만 메모장으로 연다. 모르는 키, `"theme":"Dark"`, 잘못된 쉼표를 각각 넣고 파일 다시 읽기를 누른다. 원문/이유/모양 기본값/편집 비활성/상태 표시줄이 맞는지 본다. 정상 JSON으로 고친 뒤 다시 읽는다.
6. **2분:** 마우스를 쓰지 않고 Tab/Shift+Tab과 Enter/Space로 테마·글꼴·다섯 경로·각 기본값·다시 읽기·모르는 목록을 이동한다. 포커스가 있는 조작과 설명이 스크롤 안에서 보이는지 확인한다.
7. **2분:** 색에 의존하지 않고 아이콘·문구만으로 상태를 구분할 수 있는지, 높은 DPI에서 글자·입력·툴팁·상태 표시줄이 겹치지 않는지 본다. 필요하면 DPI를 바꾸고 견본을 다시 연다.

이는 미실시 사용자 확인 항목이다. 시험 플랫폼 결과를 실제 IME·OS 알림·시각 품질의 확인으로 대신하지 않았다.

## gate 출력

최종 gate의 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-23a6b79c51e541d68f148fbaee8e6480.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 16 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최종 실행의 실패 부분은 없다. 개발 중 한 번 기존 `hbs_agent`의 `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`가 `AlreadyCancelled` 기대에서 실패했다. 범위 밖 코드는 수정하지 않았고 이후 전체 gate에서는 통과했다.

## 접점

새 제안: `docs/interfaces/hbs_project_settings.md`, `hbs_project::settings` 공개 표면, `settings::fixtures::ALL` 손작성 fixture.

다음 조립 작업의 순서는 다음과 같다.

1. 백그라운드에서 `known_folders()`로 Roaming 설정 바탕과 Local hilbench 기본 바탕을 얻는다. 오류를 그대로 `SettingsLocations`에 보존한다.
2. `SettingsService::new`로 entity를 만들고 `submit(SettingsCommand::Reload)`의 완료를 기다린다. 최초 창을 언제 만들지는 후속 조립에서 결정하며 기본값 창을 먼저 보이게 할 필요가 없다.
3. 창의 `UiAppearance`와 `SettingsAppearance::new`를 연결한다. 패널이 숨겨져도 서비스와 이 연결을 유지한다. `SettingsPanel::new(service,appearance,banner,window,cx)`는 내부 연결도 소유한다.
4. 패널 열기에서 `Reload`를 요청한다. 패널 생성 자체는 IO하지 않는다. `SettingsStatus::new`를 셸 상태 표시줄 항목 콜백에 연결한다.
5. 이 뷰의 키 등록 함수는 없다. 앱은 키트 계약대로 `install_text_input_keymap`을 마지막에 호출한다. Ctrl+,와 패널 등록은 별도 작업이다.
6. 후속 hilbench/에이전트 작업은 snapshot의 개별 경로 상태와 Codex 두 경로 상태를 소비한다. `FilePresent`를 실행·프로토콜 호환 검증으로 해석하지 않는다.

## 지시서와 다른 점, 남은 것

범위를 넓히지 않았다. 제품 실행 파일 등록·Ctrl+,·경로 소비·파일 선택/다른 프로그램 열기는 의도대로 미구현이다. 실제 시각 확인은 위 점검표에 남겼다.

저장은 두 차례 바이트 비교와 같은 폴더 임시 파일의 rename으로 구성한다. 마지막 비교와 rename 사이의 외부 쓰기에 대한 원자적 CAS, 조상 폴더 교체 잠금, 전원 차단 복구, 이전 ACL/ADS/파일 ID 계승은 보장하지 않는다. 일반 파일과 hard link 거절은 시험했다. symlink/junction 생성은 환경 권한에 의존하므로 이번 시험에서 만들지 않았고 reparse 거절 코드를 확인했다. 임시 정리 자체까지 OS가 거절하면 남은 경로와 원인을 오류에 붙이며 성공으로 표시하지 않는다. readonly·교체 잠금·부모 생성 실패 시험에서는 원본 유지와 임시 파일 미잔존을 확인했다.

지정된 `3100ed9ae874a820165c900276059a113f4fb985`에서 작업 브랜치를 만들었다. 보고 직전 main은 `863639d8bc3f8f79ee30cc2fe1c372b0d3bbb58b`이며, 기준 이후 변경은 T066과 문서 변경으로 T064는 아직 병합되지 않았다. 지시서의 조건부 rebase 조건이 성립하지 않아 rebase하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 외부 패키지는 없다. root members에 새 뷰 하나, lock에 `hbs_view_settings` 항목만 추가했다. 모델의 `windows = 0.62.2`에 `Win32_UI_Shell` feature만 더했다. 뷰의 일반 의존은 gpui/hbs_ui/hbs_project, 개발 의존은 gpui test-support/gpui_platform이다.

`cargo tree --locked -p hbs_view_settings -e normal --depth 1` 출력:

```text
hbs_view_settings v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_settings)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_ui)
```

모델·패널·상태 모델은 직접 구현했다. 견본과 창 없는 시험 초기화는 기존 키트 예제/시험에서 쓰는 공개 GPUI API 패턴을 따른다. 원출처는 <https://github.com/zed-industries/zed>, 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 `crates/gpui/examples/hello_world.rs`, `on_window_close_quit.rs`, `crates/gpui/src/app/test_context.rs`이며 Apache-2.0이다. GPL 구현은 사용하지 않았다. 기록은 새 뷰의 `NOTICE.md`에 있다. 아이콘은 기존 키트 제공분을 사용하며 새 asset은 없다.

## "연동 미검증"으로 둔 가정

`docs/contracts/assumed-contract.md`에 다음 항목을 추가할 것을 제안한다(이 파일은 수정하지 않음).

- **제안: hilbench 기본 경로의 Windows known folder 해석.** 문서 04 머리말의 `%LOCALAPPDATA%\hilbench\bin\hilbench.exe`를 Local AppData known folder 아래 경로로 해석한다. 환경 변수를 사용자가 바꾼 경우 두 위치가 다를 수 있으므로 같은 위치라고 확정하지 않는다. 화면에 실제 기본 경로와 `연동 미검증`을 표시한다. 설정 값이 잘못되었을 때 이 경로로 대체하지 않는다.
- 파일 있음은 해당 도구의 정체·실행 가능성·대역 여부·프로토콜 호환 검증이 아니다. 화면에 실행해 보지 않았다고 적는다. Claude/Copilot 경로가 어댑터인지 CLI인지는 M1 미정으로 유지했다.

## 매니저에게 요청

추가 의존성과 타 접점 변경 요청은 없다. 위 설정 접점과 기본 위치 가정의 검토, 후속 조립 작업 및 사용자 시각 확인을 요청한다. 실제 symbolic link/junction 및 백업 권한이 켜진 실행 맥락 확인은 이번 개발 시험의 확인 범위 밖이다.

## 사용자 지시

> [dev-a] T067 r1: D:\hbstudio-wt\coord\tasks\T067-settings\brief.md를 읽고 수행

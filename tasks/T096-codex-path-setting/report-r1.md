# T096 r1 보고
- Instruction-Rev: 13
- task: T096-codex-path-setting | round: 1 | status: done
- branch: task/T096-codex-path-setting | commit: 19e552db230779b381a13b2f046127f83d02c228 | gate: PASS

## 변경 요약

설정 9번을 `SettingKey::CodexCli` / `codex_cli_path`로 추가했다. 기존 여덟 항목의 인덱스와 생성 서명을 유지한다. 설정 화면의 경로 순서는 hilbench, Claude, Codex node, Codex 진입 파일, Codex CLI, Copilot이다.

`SettingsSnapshot::codex_availability()`가 세 경로를 판정한다. 모두 FilePresent면 `FilesPresent`, 아니면 사용할 수 없는 모든 키와 기존 PathState를 `Unavailable { paths }`로 반환한다. 화면은 이 결과를 표시하며 자체적으로 두 경로를 판정하던 코드를 제거했다.

기준은 지시서의 `8f4dd1fc8def6497184811bb8e3d5817e983d85a`다. 변경은 허용된 7개 파일뿐이며 매니페스트·lock·실행 줄은 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1. 수정 범위와 기존 시험 | gate paths가 7개 파일 모두 허용으로 판정했다. 기존 설정 시험을 유지·확장했고 지식 공급 9개, 지식 뷰 2개도 통과했다. 생성 서명 변경 없음 |
| 2. 파일 값·기존 파일·바이트 | `cli_invalid_file_values_and_rejected_edits_keep_raw_bytes`: 상대 경로, 다른 확장자, 빈 문자열, 비문자열, 주변 따옴표, 금지 성분을 Invalid로 보이고 원문·이유·파일 바이트를 보존한다. `.ExE`는 허용한다. `legacy_eight_settings_read_without_migration_or_cli_default`: 기존 손작성 여덟 키의 값·인덱스를 유지하며 CLI만 Empty, 자동 쓰기 없음. `cli_insert_replace_and_remove_preserve_every_neighbor_byte`: BOM, CRLF/혼합 줄바꿈, 한글, escape된 키, 모르는 값, 잘못된 이웃 값을 보존하며 CLI 값 교체·삽입·첫/중간/마지막/유일 키 삭제 범위를 확인 |
| 3. 경로 관찰 | `cli_observation_on_read_reload_and_only_its_own_edit`: 처음 읽기·다시 읽기에서 CLI 관찰, CLI 변경 때 다른 경로의 삭제 미반영, 다른 경로 변경 때 CLI 삭제 미반영, 다시 읽기로 반영, 폴더 거절을 확인 |
| 4. Codex 판정 | `codex_model_reports_all_three_paths_and_every_blocking_state`: 초기 Checking 세 개, 파일 존재 여부 8가지 조합, CLI만 비었음, 설정 오류·파일 없음·비었음이 동시에 있을 때 모든 키와 상태를 확인. 가짜 일반 파일만 사용하며 실행하지 않음. UI의 `cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset`가 CLI만 없음·세 파일 있음·node와 CLI가 함께 불가인 표시를 확인 |
| 5. 화면과 입력 | 위 UI 시험에서 그리기 기록의 행 위치로 node→entry→CLI→Copilot 순서를 확인. 도움말, 상태, 기본값으로 버튼의 키 삭제, 잘못된 확장자와 줄바꿈 거절, Copilot 입력 매핑 확인. `committed_path_enter_blur_empty_escape_and_ime_have_distinct_effects`는 기존 hilbench와 새 CLI 양쪽에서 Enter·blur·빈 입력·Escape·한글 조합을 확인. `font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization`는 24개 포커스 대상과 경로 입력의 정확한 순서를 확인 |
| 6. 기존 여덟 항목 | hilbench 기본 위치/오류 시 대체 금지, Claude 경로 관찰, node/entry 확장자, 모양 기본값·범위·오류 상태, FIFO 저장·외부 변경·쓰기 실패의 기존 시험을 유지. CLI 추가로 바뀌는 길이와 테스트 이름·Tab 대상 수만 확장 |
| 7. 접점 문서 | `docs/interfaces/hbs_project_settings.md`에 아홉 키, 여섯 경로, exe 다섯 항목, CLI 키와 확장자 검증, 세 경로 판정과 표시 순서, fixture를 반영 |
| 8. 검증·시간·커밋 | 전체 gate PASS, 최종 소요 423.285초. 커밋 뒤 `git status --porcelain=v1` 출력 없음. `git diff --check` 통과 |

시험 수와 시간은 최종 gate의 출력 기준이다.

| 시험 | 수 | 시간 |
|---|---:|---:|
| 설정 모델 | 23개(기존 18 + 신규 5) | 포함 패키지 hbs_project 222개가 9.45초. 설정만의 시간은 분리 측정하지 않음 |
| 지식 공급 | 9개 | 위 hbs_project에 포함. 분리 시간 미측정 |
| 설정 화면 | 6개(기존 5 + 신규 1, 기존 입력/Tab 시험 확장) | 1.92초 |
| 설정 견본 | 1개 | 0.00초 |
| 지식 뷰 | 2개 | 0.23초 |
| 전체 워크스페이스와 문서 시험 | 1,154개 통과, 실패·무시 없음 | 최종 gate 전체 423.285초, test 빌드 출력 2분 25초 |

최종 gate 외에 첫 두 gate는 Clippy의 컴파일 단계에서 각각 27.039초, 12.818초에 끝났다. 원인은 새 그리기 기록용 표식의 타입과 시험 문자열 수명이었고 수정 후 최종 gate를 처음부터 실행했다. gate 세 번의 총 시간은 463.142초다. 별도 cargo 시험이나 실제 프로그램 실행은 하지 않았다.

## 설계 결정과 이유

- 파일 키는 기존 명명과 같은 `codex_cli_path`로 정했다. enum과 ALL에는 끝에 더해 기존 인덱스를 유지하고, PATHS는 화면·관찰 순서인 3·4·9 순서로 둔다. `path(key)`는 PATHS에서 찾아 항목 인덱스와 표시 순서를 혼동하지 않는다. 배열 길이는 ALL/PATHS 길이를 사용한다.
- 판정은 최근 PathState만 읽는 모델 메서드다. 성공 이름을 `FilesPresent`로 정해 실행 가능·정체·호환을 보장하는 뜻을 피했다. 실패는 모든 해당 키와 기존 상태를 그대로 반환하며 새 IO·탐색·설정·환경 변수 읽기는 없다.
- 수용 기준 2에 따라 새 CLI의 잘못된 확장자는 파일 값 자체의 Invalid이며 편집도 거절한다. 기존 여덟 항목의 확장자 관찰 동작은 바꾸지 않았다. 일반 파일 여부 관찰과 조건부 저장은 기존 공통 경로를 사용한다.
- 입력 컨트롤과 사건 처리는 기존 경로 칸의 공통 구현을 그대로 확장했다. 별도 창·검색·컨트롤 재설계는 하지 않았다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T096-codex-path-setting\brief.md
```

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-fb67a82ffc794edcbf313b6583850451.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T096 gate elapsed_seconds=423.285 exit=0
```

첫 실행의 실패 부분 원문(수정 완료: 불필요한 `.id` 제거, Div에 기록 표식만 유지):

```text
error[E0308]: mismatched types
   --> crates\hbs_view_settings\src\lib.rs:315:9
    |
314 |       fn row(&self, key: SettingKey) -> Div {
    |                                         --- expected `gpui::Div` because of return type
315 | /         div()
316 | |             .id(("settings-row", key.index()))
317 | |             .debug_selector(move || format!("settings-row-{}", key.name()))
318 | |             .flex()
...   |
333 | |                 .content_style(true),
334 | |             )
    | |_____________^ expected `Div`, found `Stateful<Div>`
    |
    = note: expected struct `gpui::Div`
               found struct `gpui::Stateful<gpui::Div>`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `hbs_view_settings` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T096 gate elapsed_seconds=27.039 exit=1
```

두 번째 실행의 실패 부분 원문(수정 완료: 시험의 selector를 정적 문자열로 제공):

```text
error[E0716]: temporary value dropped while borrowed
   --> crates\hbs_view_settings\src\tests.rs:313:32
    |
313 |             f.cx.debug_bounds(&format!("settings-row-{key}"))
    |             -------------------^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-
    |             |                  |
    |             |                  creates a temporary value which is freed while still in use
    |             argument requires that borrow lasts for `'static`
...
316 |                 .y
    |                  - temporary value is freed at the end of this statement

For more information about this error, try `rustc --explain E0716`.
error: could not compile `hbs_view_settings` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T096 gate elapsed_seconds=12.818 exit=1
```

## 접점

- 제안: `SettingKey::CodexCli`, `SettingsSnapshot::codex_availability()`, `CodexAvailability::{FilesPresent, Unavailable { paths }}`. 후속 A4가 같은 판정을 쓸 수 있다. 각 경로 조회는 `snapshot.path(key)`다.
- 설명: `docs/interfaces/hbs_project_settings.md`의 파일 형식·경로 상태.
- 소비자 fixture: `hbs_project::settings::fixtures::ALL`. 아홉 값과 명백한 가짜 경로만 담는다. FilePresent의 증거로 쓰는 fixture가 아니다.
- `SettingsService`, `SettingsPanel`, `SettingsAppearance`, `SettingsStatus` 생성 서명은 그대로다.

## 지시서와 다른 점, 남은 것

구현 범위의 차이 없음. `CODEX_PATH` 실제 전달, `CODEX_HOME`, Claude/Copilot 경로 의미, 설정 창 2차, 조립 변경은 지시서대로 후속 범위다.

사용자 확인 필요: 실제 Windows IME, 글리프·도움말 시각 품질, 높은 DPI에서의 표시. 이번에는 실제 창을 띄우거나 화면을 읽거나 데스크톱 입력을 보내지 않았다. UI 검증은 시험 플랫폼 사건과 프로그램의 그리기 기록이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 외부 코드·크레이트를 추가하지 않았다. 기존 프로젝트 시험 도우미와 컨트롤을 확장했으며 기존 `NOTICE.md`는 그대로다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 기존 hilbench 기본 위치 표시는 유지한다. `CODEX_PATH` 전달은 ADR 0012·0015와 ST-7의 결정대로 도움말에 연동 미검증으로 표시했다. 실행으로 확인하거나 환경 변수에 실제로 전달하지 않았다. 전달 구현과 가정 목록 등록은 후속 A4 범위다. 세 파일 존재는 CLI 정체·실행·어댑터 호환·격리의 증거가 아니다.

## 매니저에게 요청

없음. 설정 접점의 추가 표면을 리뷰·병합한 뒤 A4와 설정 창 2차에서 사용할 수 있다.

## 사용자 지시

> [dev-a] T096 r1: D:\hbstudio-wt\coord\tasks\T096-codex-path-setting\brief.md를 읽고 수행

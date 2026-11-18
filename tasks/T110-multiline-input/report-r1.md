# T110 r1 보고
- Instruction-Rev: 13
- task: T110-multiline-input | round: 1 | status: done
- branch: task/T110-multiline-input | commit: 623ee6f3a79d61d4b3bdd365934f4f1dfc947c9a | gate: PASS
- base: 5562b1b8c19177fc0a29dc1a58292e905a034089

## 변경 요약

키트에 여러 줄 대화 입력 `TextArea`를 추가했다. 확정 값과 조합 표시를 분리하고,
Enter 보내기·Shift+Enter 줄바꿈, 감싼 줄 이동·선택, LF 정규화, 64KiB 초과 전체 거절,
4~12줄 높이, 세로 휠·기존 Scrollbar, 후보 경계를 제공한다.

`TextInput`의 공개 표면·사건·기존 오류 뜻·24개 편집 키 보호는 유지했다.
UTF-16 변환은 기존 InputBuffer에 모드를 추가해 공유하고, 창별 약한 참조 기반
조합 이전 레지스트리는 `input_focus.rs`로 분리해 두 종류의 입력을 연결했다.
기존 한 줄·콤보박스 시험 파일은 수정하지 않았다.

갤러리에 UI/내용 역할의 여러 줄 입력과 확정 값·조합·보내기/취소 기록을 추가했다.
접점 3 문서에는 T110 새 절과 T058의 한 줄 참조만 추가했다.

## 수용 기준별 근거

시험 이름은 별도 표기가 없으면 `text_area::tests::` 아래에 있다.

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths, `git diff --check`. 변경은 키트와 접점 3뿐. Cargo.toml/lock 불변 |
| 2 한 줄 그대로 | 기존 `text_input::tests`, `combobox::tests`, 뷰·셸·실행 파일 시험 모두 gate에서 실행. 기존 테스트 파일 변경 없음 |
| 3 키 | `enter_submits_shift_enter_inserts_and_escape_preserves_value`, `preedit_enter_and_shift_enter_keep_native_route_without_sending_or_newline`, `vertical_navigation_preserves_column_and_shift_extends_between_rows`, `keyboard_only_region_entry_submit_and_exit_keeps_tabs_out_of_value` |
| 4 IME | `later_line_utf16_overlay_errors_and_empty_composition_are_atomic`, `scalar_editing_crosses_newlines_without_splitting_surrogates`, `tab_crosses_single_and_multiline_*`, `click_crosses_single_and_multiline_*`. native 결과 있음/없음 양쪽 순서를 확인 |
| 5 줄바꿈·크기 | `paste_normalizes_only_line_endings_and_rejects_whole_oversized_values`, `platform_paste_and_set_during_preedit_keep_composition_and_selection`, 새 InputBuffer 순수 시험 |
| 6 높이·감기·스크롤 | `height_grows_from_four_to_twelve_rows_then_scrolls_and_reveals_caret`, `wrapped_rows_drive_navigation_selection_and_scrolled_ime_coordinates`, `composition_spanning_wrapped_rows_has_each_visible_range_and_candidate_bounds`, `scrollbar_track_and_drag_move_the_same_viewport_without_moving_focus` |
| 7 키 보호 | `key_protection_is_narrow_and_shell_bindings_survive_noncomposing_area`, 기존 문맥 없는 등록 거절·재호출 불변·늦은 등록 위반 진단 시험 |
| 8 포커스·비활성 | 키보드 순환, 단일/여러 줄 교차 이전, `disabling_commits_preedit_once_then_rejects_all_native_edits`, `placeholder_is_display_only_and_has_minimum_height_in_both_font_roles` |
| 9 비용 | `appearance_and_width_reflow_while_idle_selection_and_scroll_reuse_layout`, `upper_bound_character_replacement_and_visible_paint_measurement`, layout 캐시 시험 3개. 측정 원문은 아래 |
| 10 견본 | gallery의 기존 시험과 새 `gallery_records_multiline_events_values_and_recovers_area_focus` 시험. release 빌드 기록은 아래 |
| 11 사용자 점검 | 아래 10개 항목을 모두 '확인 못함 — 사용자 확인 필요'로 남김. 실제 창/입력/화면 읽기 없음 |
| 12 보고 | 이 보고서, 최종 gate 원문, 커밋·깨끗한 작업 트리 확인 |

추가 회귀는 세로 이동 뒤 붙여넣기/줄바꿈의 목표 열 갱신, 감싼 줄 End의 native 선택
위치, 좁은 폭에서의 커서/후보 클립, 보내기·취소·복사 후 선택·커서 보존을 확인한다.

## 설계 결정과 이유

### 키·값 계약

| 키 | 비조합 활성 상태 |
|---|---|
| Enter / Escape | Submitted(value) / Cancelled 사건만 발행. 값·선택·커서 유지. held 반복은 사건 없음 |
| Shift+Enter | 선택을 LF 하나로 교체하거나 커서에 LF 삽입 |
| Left/Right, Shift 조합 | Unicode scalar 이동/선택 확장 |
| Up/Down, Shift 조합 | 감싼 시각 줄 이동. 연속 세로 이동은 목표 x 유지 |
| Home/End | 현재 시각 줄 시작/끝 |
| Ctrl+Home/End, Shift 조합 | 전체 값 시작/끝 및 선택 확장 |
| Backspace/Delete | scalar 또는 선택 삭제. 줄 경계의 LF도 삭제 |
| Ctrl+A/C/X/V | 전체 선택/복사/잘라내기/붙여넣기 |
| Tab/Shift+Tab | 탭 삽입 없이 기존 focus_scope/FocusRegion 이동 |
| Ctrl+Enter, PageUp/PageDown 등 | 부품이 소비하지 않고 앱 바인딩으로 전달 |

조합 또는 이전 대기 중에는 native 경로를 유지하며 보내기·줄바꿈·취소를 만들지
않는다. 조합 중 Enter/Shift+Enter의 실제 결과는 native handler가 확정해야 반영된다.
확정 값 Changed와 조합 표시를 합치지 않는다(WU-5/6). 편집 단위는 scalar이며
전체 grapheme 편집기를 구현했다고 주장하지 않는다.

새 문맥은 `HbsTextInput HbsTextArea`이고 조합/이전 대기에는 `composing`을 더한다.
새 보호 5개 `shift-enter`, `ctrl-home`, `ctrl-end`, `ctrl-shift-home`, `ctrl-shift-end`는
`HbsTextArea`에만 둔다. 기존 설치 함수가 앱 바인딩 뒤 한 번 등록하므로 실행 파일
변경이나 별도 설치 함수가 없다. 기존 24개 보호와 문맥 없는 등록 거절은 그대로다.

입력·조합·붙여넣기·set_value의 CRLF와 단독 CR만 LF로 정규화한다. 다른 글자,
탭·제어 문자는 보존한다. 대화 초안은 TC 원문 파일이 아니므로 이 정책을 공개했다.
정규화한 값/표시의 UTF-8 상한은 **65,536바이트**다. 일반 대화 초안의 공간을
제공하면서 배치·기하·메모리 비용을 유한하게 두기 위한 Studio 상수(ST-3)이며
에이전트 서버 한도라는 뜻이 아니다. 초과 입력은 잘라 넣지 않고 전체 거절한다.
새 `InputError::TooLarge { limit }`를 추가했으며 기존 갈래 의미는 바꾸지 않았다.
경로 밖 네 뷰는 Rejected 값을 `to_string()`으로 표시하며 InputError의 exhaustive
분기가 없음을 검색했다. 키트의 기존 TextInputEvent 다섯 갈래도 그대로다.

### 높이·배치·포커스

최소 **4줄**은 ux 8.1/참고서 4.1, 최대 **12줄**은 대화 기록 공간과 입력 공간을
함께 확보하기 위한 **[출발점]**이다. 호출자 설정은 두지 않는다. 1.5em 줄 높이와
T058의 여백·색 토큰을 쓰며 가로 스크롤 없이 scalar 경계에서 감싼다. 한 scalar가
폭보다 커도 원문을 버리지 않고 그리기를 클립한다. 커서와 후보 좌표도 클립한다.
휠과 기존 T071 Scrollbar가 하나의 ScrollHandle을 공유한다.

논리 줄 내용·모양별 ShapedLine을 캐시하고 폭 변경은 glyph 재배치 없이 감기만
다시 계산한다. 바뀌지 않은 줄 및 같은 내용의 줄을 재사용한다. 빈 줄 수가 많아도
빈 ShapedLine은 공유하고 사라진 초안의 캐시는 폐기한다. 단순 커서 이동·유휴는
다시 shape하지 않는다. paint와 관측 경계는 보이는 시각 줄만 처리한다.
값 변경 때 전체 줄 범위 색인 재작성은 O(N)이며 완전한 증분 문서 모델은 아니다.
64KiB 상한과 측정으로 비용을 드러냈다. byte 순서가 아닌 glyph의 GPUI cursor
내부 split 경로까지 선형 비용이라고 주장하지 않는다. RTL·ligature·ZWJ의 복잡한
시각적 줄 분할은 별도로 확인하지 않았으며 한글·ASCII·BMP 밖 문자 시험과 구분한다.

T058의 한 paint 비수신 handler 유지→다음 프레임 로컬 확정→포커스 이동 순서를
공유한다. 키트 내 전환 시험의 두 native callback 순서를 검증했으며 native 완료
응답을 받은 것으로 해석하지 않는다. 창 비활성화 뒤 늦은 RESULTSTR 중복 가능성은
그대로다. 정상 반복 입력을 훼손하는 문자열 중복 제거 필터는 넣지 않았다.

## gate 출력

최종 명령: env.ps1 확인 뒤 지시서의 gate를 자기 worktree에서 실행했다. cargo는
한 번에 하나, gate의 `-j 2`를 사용했다. 최종 시간·시험 합계:

- 최종 gate **738.508초**, 134개 완료 suite 합계 **1397 passed / 0 failed / 0 ignored**.
- suite가 보고한 시험 시간 합 **361.130초**. 전체 wall time과 구분한다.
- 키트 113개(1.25초)와 갤러리 2개(0.66초)를 포함한다. 새 시험은 TextArea 28개 + 배치 3개 + 버퍼 4개 + 갤러리 1개 = **36개**다.
- 상세 로그는 자기 worktree의 `target/t110/gate-final.log`, 측정은 `target/t110/ui-measure.log`에 있으며 커밋하지 않았다.

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-e925813907ec4adcbe38195d91359e62.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

중간 검증 실패와 수정:

1. 최초 gate는 갤러리 추가 부분의 rustfmt 차이로 12.579초에 중단했다. 형식을 적용했다.

```text
[gate] FAIL [format]: cargo failed (exit 1)
```

2. 다음 gate는 새 회귀 fixture 작성 중 함수 선언의 fn 누락으로 38.721초에 중단했다. 선언을 고쳤다.

```text
error: missing `fn` for function definition
    --> crates\hbs_ui\src\text_area_tests.rs:1112:1
1112 | fn_shift_enter_after_vertical_motion_resets_the_next_down_column() {
[gate] FAIL [clippy]: cargo failed (exit 101)
```

3. 세 번째 gate는 697.844초였다. 키트 111개가 통과했으나 갤러리의 새 숨김 포커스 fixture가 실패했다.
   UI16의 300 DIP는 숨김 조건(16rem 미만)이 아니었다. 새 시험의 폭을 240 DIP로 바꾸고 resize 전 포커스 전제도 확인한다. 제품 포커스 계약이나 기존 시험의 기대를 바꾸지 않았다.

```text
test result: ok. 111 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.24s
---- tests::gallery_records_multiline_events_values_and_recovers_area_focus stdout ----
thread 'tests::gallery_records_multiline_events_values_and_recovers_area_focus' (69364) panicked at crates\hbs_ui\examples\gallery.rs:890:36:
assertion failed: view.read(cx).focus.is_focused(window)
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
[gate] FAIL [tests]: cargo failed (exit 101)
```

추가 경계 보완 후 키트 113개를 --nocapture로 실행해 모두 통과(시험 1.80초, 빌드 포함 35.079초)했고 아래 측정을 수집했다. 최종 gate는 모든 보완이 끝난 소스로 다시 실행했다.

상한 값에서 한 scalar 교체 및 frame 제출 측정 원문:

```text
T110 65536 bytes, one scalar replacement: handler=10721 us, draw=961 us (TestPlatform/debug; no performance target asse
rted)
```

이는 TestPlatform/debug, 64KiB(`abc\n` 반복), 500×850 가상 창의 한 표본이다.
handler와 draw 시간을 분리했다. 동시에 실행되는 다른 프로그램의 부하는 통제하지
않았고 표시 주사율·GPU 완료·실제 표시 시각·가림은 측정하지 않았다. 중앙값·p95·p99는
표본 1개로 산출하지 않는다. 실제 R2/R6 합격 주장 없이 사용자 점검으로 남긴다.

release 견본 빌드: `cargo build --locked --release -p hbs_ui --example gallery -j 2`.
종료 코드 0, 전체 **41.123초**, cargo 보고 40.68초. 프로그램은 실행하지 않았다.

```text
    Finished `release` profile [optimized] target(s) in 40.68s
```

사용자가 직접 실행할 파일:

```powershell
& 'D:\hbstudio-wt\dev-b\target\release\examples\gallery.exe'
```

커밋 후 `git status --porcelain=v1` 출력은 비어 있다. 허용된 11개 경로를 모두 커밋했다.

## 접점

접점 3에 `TextArea`, `TextAreaEvent`, `TextAreaFrame`, 고정 상수와 `TEXT_AREA_CONTEXT`를
제안한다. 설명은 `docs/interfaces/hbs_ui.md` T110절, 호출자 예는
`crates/hbs_ui/examples/gallery.rs`, 재사용 시험 fixture는
`crates/hbs_ui/src/text_area_tests.rs`다. 다른 뷰·실행 파일·모델 접점은 변경하지 않았다.

## 지시서와 다른 점, 남은 것

구현 범위 차이는 없다. 지정 기준 커밋에서 브랜치를 만들었고 T108의 이전 작업
브랜치 커밋을 가져오거나 다시 쓰지 않았다. 새 설정·의존·환경 변수·fallback 없음.
실제 IME, 후보 창, 높은 DPI, 사용자 체감은 아래 점검이 필요하다. UIA 지원을
구현하거나 확인했다고 주장하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

매니페스트·lock·외부 의존 변경 없음. 기존 gpui와 test-support만 사용했다.
T058/T004의 내부 입력·시험 패턴을 재사용했다. GPUI API 근거는
`https://github.com/zed-industries/zed`의 고정 커밋
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0,
`crates/gpui/src/{window.rs,elements/div.rs,text_system.rs,app/test_context.rs}` 및
`crates/gpui/src/text_system/{line.rs,line_layout.rs}`다. 출처는 파일 머리와
`crates/hbs_ui/NOTICE.md`에 기록했다. GPL 크레이트 소스를 열거나 가져오지 않았다.

## "연동 미검증"으로 둔 가정

hilbench 연동과 무관하므로 assumed-contract 추가 제안은 없다. 실제 Windows IME
순서·후보 위치는 미검증이며 시험 플랫폼 관찰을 실제 입력기 동작이라고 쓰지 않았다.

## 매니저에게 요청

새 의존·허용 경로·다른 접점 변경 요청 없음. 접점 3 추가 제안과 사용자 점검표의
검토가 필요하다.

## 사용자 지시

> [dev-b] T110 r1: D:\hbstudio-wt\coord\tasks\T110-multiline-input\brief.md를 읽고 수행

## 사용자 확인 필요 점검표

실제 실행·데스크톱 입력·스크린샷·창 목록/상태 읽기는 하지 않았다. 사용자가 release
gallery와 메모장을 나란히 열고 15분 동안 아래 항목을 비교한다. 예시 글자는
“한글”, “한”, “글”, “abc”, “A😀한Z”만 쓴다. Enter 보내기는 갤러리 사건 기록으로
확인한다. 항목마다 같음/다름/확인 못함과 관찰 내용을 적는다.

| # | 조작 | 현재 기록 |
|---|---|---|
| 1 | ㅎ→하→한, ㄱ→그→글, Space. 표시/확정 값 분리 | 확인 못함 — 사용자 확인 필요 |
| 2 | “한” 조합 중 Enter는 확정만, 다음 Enter만 보내기 기록 | 확인 못함 — 사용자 확인 필요 |
| 3 | 조합 중/밖 Shift+Enter. 중복 없음, 조합 밖에서만 LF | 확인 못함 — 사용자 확인 필요 |
| 4 | 조합 중 Tab/Shift+Tab, 한 줄 입력 클릭, 같은 입력 다른 줄 클릭 | 확인 못함 — 사용자 확인 필요 |
| 5 | 조합 중 다른 창 이동·복귀 후 “글”. T058 중복 한계 비교 | 확인 못함 — 사용자 확인 필요 |
| 6 | 메모장 여러 줄 복사·붙여넣기. 같은 줄 수, 기록 CR 0 | 확인 못함 — 사용자 확인 필요 |
| 7 | 4줄 이후 성장, 12줄 이후 휠/막대 스크롤, 입력 커서 가시성 | 확인 못함 — 사용자 확인 필요 |
| 8 | 마지막 줄/스크롤 뒤 첫 줄 조합 후보 위치·한자 변환 | 확인 못함 — 사용자 확인 필요 |
| 9 | Up/Down/Home/End/Ctrl+Home·End, Shift 선택, Ctrl+A/C/X/V | 확인 못함 — 사용자 확인 필요 |
| 10 | 150% DPI, UI/내용 글꼴 역할, 긴 줄 감기 | 확인 못함 — 사용자 확인 필요 |

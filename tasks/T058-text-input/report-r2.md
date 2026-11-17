# T058 r2 보고
- Instruction-Rev: 10
- task: T058-text-input | round: 2 | status: done
- branch: task/T058-text-input | commit: 871a951cfaeb674fdb010dfbceabd0487103419b | gate: PASS
- base: bd2a3c2939b77f0a53c5b4bef71f49ba5a4e37f7 (T055 포함)
- 이어받은 r1 커밋: 873a64edfd97005e7ab3b4b4b40d0abda7d1ae80. 이번 회차에는 이를 다시 쓰지 않고 후속 커밋을 추가했다.

## 변경 요약

한 줄 입력창 `TextInput`을 구현했다. 확정 값과 조합 표시, 엄격한 UTF-16 범위,
선택·편집·시험 클립보드, 값 변경·확정·취소·거절 사건, 두 글자 역할과 가로 넘김을
제공한다. Tab과 입력창 클릭은 이전 handler를 한 paint 동안 비수신 상태로 유지한
뒤 조합을 마무리하고 포커스를 옮긴다.

r1의 키 보호 차단은 v2 결정 10의 공동 계약으로 해결했다. 모든 앱 바인딩에 문맥을
두고 먼저 등록한 다음 `install_text_input_keymap`을 호출한다. 셸 fixture와 실제 앱
초기화가 이 순서를 따른다. r1의 고정 상태 전달 probe는 삭제하고 제품 입력창 시험과
계약 위반 진단 시험으로 교체했다.

T054·T055 공개 표면은 유지했다. 접점 3에 입력창·사건·호출자 의무와 한계를 추가하고,
접점 4에 등록 의무 한 줄을 추가했다. T055까지의 접점 3 문서 접두부가 그대로임을
확인했다. 갤러리에 실제 입력창 A/B, 비활성 입력창, 값/조합 표시와 1만 글자 예시를
넣었고 좁은 창에서 숨겨지는 새 부품의 포커스도 복구한다.

## 수용 기준별 근거

시험 이름의 `text_input::tests::` 접두부는 아래 표에서 생략했다.

| 기준 | 근거 |
|---|---|
| 1 값·조합 분리 | `handler_hangul_steps_publish_only_committed_values`: ㅎ→하→한, ㄱ→그→글 각각의 값·조합·Changed 사건 확인. 조합 표시에는 밑줄 사용(WU-6, 접점 4.3) |
| 2 UTF-16·원자적 거절 | `handler_utf16_errors_preserve_value_preedit_selection_and_emit_reasons`, `input_buffer::tests::utf16_overlay_rejection_and_idempotent_commit`. 한글과 😀 혼합, surrogate 중간·값 밖·조합 선택 오류에서 상태 보존(WU-5, G11). `small_generated_ranges_are_atomic_and_round_trip_at_scalar_boundaries`는 길이 0~3의 156개 문자열, 인접·역전·극단 범위와 교체/조합/선택을 검사 |
| 3 반복 확정·정상 반복 입력 | 위 두 모델/handler 시험에서 반복 unmark와 같은 명시 범위 replace의 멱등성, 정상 “한한”·“한글글” 보존 |
| 4 네 포커스 순서 | `tab_handoff_with_result`, `tab_handoff_without_result`, `mouse_handoff_with_result`, `mouse_handoff_without_result`. 비수신 paint 유지, 이전 입력에 한 번 확정, 새 입력에 섞이지 않음. 로컬 확정 제거 변이에서 결과 없는 두 시험 모두 실패(아래 원문) |
| 5 IME 키 우선권 | `composing_keys_keep_native_route_and_block_parent_actions_and_widget_events`: Enter/Esc/방향키/Home/End/Backspace/Delete 및 앱 키와 연속 키 접두부. native 전달 가능, 부모 action·위젯 사건·연속 키 대기 없음. `context_free_registration_is_rejected_before_installing_protection`와 두 `violating_late_*_registration_breaks_protection`은 의무 위반을 검증. `hbstudio::tests::startup_protects_shell_bindings_only_while_input_is_composing`은 실제 초기화 순서 검증(결정 10) |
| 6 편집·비활성 | `scalar_navigation_shift_selection_deletion_and_confirmation_events`, `disabled_input_rejects_handlers_and_does_not_edit_on_keys_or_paste`, `empty_preedit_releases_native_key_delegation`. Unicode scalar 경계 사용. 읽기 전용과 undo는 제공하지 않음 |
| 7 클립보드·줄바꿈 | `test_clipboard_copy_cut_paste_and_multiline_rejection`: TestPlatform에서만 C/X/V, CR/LF 전체 거절과 사건, 조합 중 Ctrl+V native 위임 및 직접 paste callback 거절. 공백 치환 없음(결정 7) |
| 8 후보 경계 | `long_value_scroll_and_ime_geometry_use_current_caret`: handler의 UTF-16 범위 경계가 실제 제출한 커서 위치·높이와 같음. 실제 후보 창은 사용자 확인 |
| 9 두 글자 역할·크기 | `font_roles_scale_actual_bounds_placeholder_and_caret_and_reuse_shaping`: UI/내용의 (12,24), (16,16), (24,12) 조합, 실제 배치 높이·여백·커서·자리표시·비활성·포커스. 유휴/선택 이동 재배치 없음. 색은 기존 테마 토큰 사용 |
| 10 긴 값 | `long_value_scroll_and_ime_geometry_use_current_caret`, `measure_one_character_input_after_ten_thousand_characters`: 커서/조합 가로 넘김, 1만 글자 뒤 한 글자 입력·draw 시간 측정 |
| 11 비활성화 반례 | 접점 문서에 조건·결과·이유·사용자 점검 명시. 잘못된 중복을 기대값으로 고정한 시험 없음. 정상 반복 입력은 보존 |
| 12 접점 문서 | `docs/interfaces/hbs_ui.md`의 T058 절: 공개 표면·사건·범위·키·이전·줄바꿈·한계·G1~G11/K1~K2·호출자가 가정하면 안 되는 것. 기존 U1b 미완료 표의 첫 줄을 추가 설명으로 닫음 |
| 13 제품 견본·점검표 | `crates/hbs_ui/examples/gallery.rs`, 아래 사용자 점검표. 빌드만 했으며 실제 창은 열지 않음 |
| 14 수·시간·출처 | 아래 검증 기록과 출처 절 |
| 15 gate·범위 | 최종 gate PASS. 허용 파일 14개만 변경. 매니페스트·lock·gpui 변경 없음. 커밋 후 작업 트리 깨끗함 |

T055와의 결합은 `region_tab_and_shift_tab_cycle_with_input_handoff`로 확인했다.
갤러리의 기존 시험 `gallery_keeps_list_bounded_at_font_extremes_and_recovers_hidden_focus`를
확장해 오른쪽 영역 높이와 새 입력창 3개·버튼 2개의 숨김 시 포커스 복구도 확인했다.

## 설계 결정과 이유

- 조합을 표시 문자열 위의 범위와 원래 내용으로 보관한다. 값은 조합이 대체한 원래 내용을 유지하며, 확정될 때만 Changed가 발생한다. UTF-16↔UTF-8 검증은 `input_buffer.rs`에 모았다. 잘못된 범위를 자르거나 보정하지 않는다.
- 키맵 설치 시 이미 등록된 문맥 있는 바인딩과 연속 키의 모든 접두부/완성형을 수집하고 조합 문맥의 NoAction으로 보호한다. 바인딩을 삭제하거나 복구하는 상태 기계는 두지 않았다. 문맥 없는 기존 바인딩은 설치 오류이며, 보호 이후 등록은 계약 위반이다. 설치 재호출로 늦은 등록을 수선하지 않는다.
- 조합 중 키 리스너는 native 경로를 열어 둔다. `stop_propagation`을 IME 소비 수단으로 쓰지 않는다. 부모의 raw keydown으로 계약을 우회해서는 안 된다는 의무도 적었다.
- 창별 활성 입력은 약한 참조로 보관한다. 초기 focus가 구독 활성화보다 앞설 수 있어 focus callback뿐 아니라 실제 focused paint에서도 등록한다. Tab/클릭 이전은 paint에서 다음 프레임을 예약하고, 로컬 확정 후 포커스 동작을 실행한다. 변경한 기존 focus API는 없고 내부 이전 경로만 연결했다.
- 값/조합/글꼴/테마/비활성 변경 때 글자 배치를 갱신하고 render는 보관된 ShapedLine을 사용한다. 유휴·선택 이동은 다시 shape하지 않는다. 내용 폭 안에 들어가는 조합은 전체를, 더 긴 조합은 커서를 노출한다.
- 줄바꿈은 전체 거절한다. 비조합 Enter/Escape는 저장·복원을 수행하지 않고 사건만 보낸다. 조합 중 paste callback은 조합을 보존하고 거절한다.

## gate 출력

최종 명령(자기 worktree, env 확인 뒤):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T058-text-input\brief-v2.md
```

최종 전체 시간은 **110.740초**다. 전체 시험 결과의 passed 합계는 **680**, failed/ignored는
0이다. 각 시험 실행 파일이 출력한 실행 시간의 합은 92.810초이며 gate 전체 wall time과
구분한다. 그중 hbs_ui 48개(0.06초), 갤러리 1개(0.21초), 셸 단위 시험 11개(0.29초),
실행 파일 단위 시험 3개(0.02초)가 통과했다. 이번 입력 시험은 제품 18개+모델 2개다.

최종 요약부 원문:

```text
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 14 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

진행 중 실패도 수정했다. 처음 두 번은 시험 키 문자열 수명/불필요 mut 및 변환의
컴파일·clippy 오류였다. 다음에는 초기 포커스 등록 누락으로 이전 시험 5개가 실패했고,
focused paint 등록으로 고쳤다. 이후 전체 gate가 한 번 통과했다(118.104초).
갤러리의 좁은 폭 보완 뒤 추가한 경계 시험은 관찰 API 호출 위치와 debug selector
누락을 각각 고친 뒤 통과했다. 해당 실패 부분 원문:

```text
error[E0521]: borrowed data escapes outside of method
error: variable does not need to be mutable
error: could not compile `hbs_ui` (lib test) due to 2 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)

error: useless conversion to the same type: `std::string::String`
error: could not compile `hbs_ui` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)

assertion failed: input.pending.is_some()
  left: ("", Some("한"), 1..1)
 right: ("한", None, 1..1)
test result: FAILED. 43 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
[gate] FAIL [tests]: cargo failed (exit 101)

error[E0599]: no method named `debug_bounds` found for mutable reference `&mut gpui::Window` in the current scope
[gate] FAIL [clippy]: cargo failed (exit 101)

called `Option::unwrap()` on a `None` value
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
[gate] FAIL [tests]: cargo failed (exit 101)
```

로컬 확정 제거 변이: `finish_handoff`의 `commit_local` 호출만 일시 제거하고
`cargo test --locked -p hbs_ui --lib -j 4 handoff_without_result`를 실행했다.
Tab·마우스 두 시험은 다음 draw의 blur가 결함을 가리기 전에 이전 값을 읽는다.
둘 다 `left: ""`, `right: "한"`으로 실패했다. 종료 코드 101, 원본 바이트 복원 후
최종 gate에서 정상 통과했다.

```text
failures:
    text_input::tests::mouse_handoff_without_result
    text_input::tests::tab_handoff_without_result

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 46 filtered out; finished in 0.01s
```

1만 글자 측정은 제품 시험 18개를 `--nocapture`로 실행해 수집했다(18 passed, 0.03초).
1만 개의 “가” 뒤 “나” 하나의 handler 처리와 draw를 합한 **한 번의 관측값**이다.
TestPlatform/debug 결과이며 성능 목표를 충족했다거나 실제 IME 지연이라고 주장하지 않는다.

```text
T058 10000 chars, handler + draw: 4354 us (TestPlatform; no performance target asserted)
```

갤러리는 `cargo build --locked -p hbs_ui --example gallery -j 4`로 빌드했다.
종료 코드 0, wall time 9.053초. 실행하지 않았다.

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.92s
```

로컬 검증 기록은 자기 worktree의 `target/t058-r2-*.log`에 있다. 최종 gate 기록은
`target/t058-r2-gate-delivery-3.log`, 변이는 `target/t058-r2-mutation.log`,
측정은 `target/t058-r2-input-tests.log`, 빌드는 `target/t058-r2-gallery-build.log`다.
이 파일들은 커밋하지 않았다.

## 접점

접점 3 추가 제안: `TextInput`, `InputTextStyle`, `InputFrame`, `InputError`,
`TextInputEvent`, `install_text_input_keymap`과 두 키 문맥 상수.
설명은 `docs/interfaces/hbs_ui.md`, 컴파일되는 사용 예는 `crates/hbs_ui/examples/gallery.rs`,
제품 동작 fixture는 `crates/hbs_ui/src/text_input_tests.rs`다.
기존 T054/T055 공개 시그니처는 바꾸지 않았다. 접점 4에는 결정 10의 호출자 의무만 추가했다.

## 지시서와 다른 점, 남은 것

v2 머리말의 r2/`report-r2.md`와 확장된 수정 범위를 적용했다. 아래쪽 보고 footer에
남아 있는 r1/`brief.md`는 적용하지 않았으며 gate에는 `brief-v2.md`를 전달했다.
그 외 범위 차이는 없다. T055를 포함한 지정 기준 위에서 시작해 추가 rebase는 필요 없었다.

실제 Windows IME, 후보 창 위치, 글리프 모양/fallback, 한·영/한자, 다른 창 복귀는
**사용자 확인 필요**다. 데스크톱 입력 합성·스크린샷·창 열거·실제 clipboard 접근은 하지 않았다.
아래 표도 미실행 상태다.

알려진 한계: 조합 중 창 비활성화로 로컬 확정한 뒤 늦은 native RESULTSTR가 오면
같은 음절이 중복될 수 있다. 공개 handler에는 native 완료 응답/조합 세션 식별이 없다.
입력창 사이 이전의 시험 두 순서가 모든 실제 입력기 순서를 보장하지도 않는다.
문자열 일치로 제거하면 정상 반복 입력을 훼손하므로 그런 필터는 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 의존성·매니페스트·lock·고정 gpui 커밋 변경 없음. 승인된 gpui test-support만 사용했다.
- 내부 T004: 브랜치 `task/T004-ime-input`, 커밋 `83c7f252988538014955ff788bc7954438a1b53b`의 `spikes/ime/src/buffer.rs`, `input.rs`, `input_tests.rs`. 원본 프로젝트의 조합 모델, 공개 handler·paint 이후 이전 시험 방식을 제품에 맞게 고쳤다.
- 외부 근거/응용: `https://github.com/zed-industries/zed`, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0. `crates/gpui/examples/input.rs`, `src/window.rs`, `src/app/{context,test_context}.rs`, `src/text_system/line.rs`, `src/keymap.rs`, `src/keymap/binding.rs`, `src/platform/keystroke.rs`. Windows 동작 근거 G1~G11은 접점 문서에 별도로 대응했다.
- 파일 머리와 `crates/hbs_ui/NOTICE.md`에 출처를 적었다. Apache 전문은 기존 `assets/LICENSE-GPUI-APACHE`를 유지했다. GPL 크레이트 소스를 사용하지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench 연동을 추가하지 않았다. Windows IME의 미확인 사항은 위 한계와
아래 사용자 확인으로 명시했으며 TestPlatform 관찰을 실제 입력기 사실로 쓰지 않았다.

## 매니저에게 요청

새 의존성·범위·접점 변경 요청 없음. 결정 10에 따른 접점 추가와 위 사용자 점검을
리뷰해 주면 된다. r1에서 요청한 키 바인딩 계약 결정은 이번 v2로 해결됐다.

## 사용자 지시

> [dev-a] T058 r2: D:\hbstudio-wt\coord\tasks\T058-text-input\brief-v2.md를 읽고 수행

## 사용자 IME 점검표 — 아직 실행하지 않음

사용자가 직접 실행할 PowerShell 명령 한 줄:

```powershell
& 'D:\hbstudio-wt\dev-a\target\debug\examples\gallery.exe'
```

오른쪽의 입력 A(UI), 입력 B(내용), 비활성 입력이 실제 제품 부품이다. 확정 값과
조합 문자열은 각 입력 아래 표시한다. 사건/거절은 견본의 상태 문구에서 확인한다.
파일 기록은 남기지 않는다. 예시 문자열만 사용하고 개인정보는 입력하지 않는다.

Microsoft 한국어 입력기를 사용하는 메모장과 이 갤러리에서 같은 순서로 직접 조작한다.
각 항목 전에 입력창 클릭→Ctrl+A→Backspace로 비운다. 조합 때문에 전체 선택이 되지
않으면 먼저 Enter로 조합을 끝낸다. 두벌식 `gksrmf`는 “한글”, `gks`는 “한”이다.
다른 배열이면 같은 글자를 입력한다. 입력 A/B의 Tab 이동은 메모장의 탭 문자 삽입과
다른 UI 기능이므로 조합 종료·문자 보존을 비교하고, 메모장에서는 다른 열린 창으로의
이탈·복귀 결과도 기록한다. “같음”을 미리 채우지 않는다.

| # | 직접 할 조작과 관찰 | 같음/다름/확인 못함 및 두 앱에서 본 차이 |
|---|---|---|
| 1 | “한글” 조합 후 Space. ㅎ→하→한, ㄱ→그→글의 밑줄/조합 표시와 확정 값 분리 확인 | ___ |
| 2 | A에서 “한” 조합 중 Tab, B에서 “글”. A에 한 번만 남고 B에 섞이지 않는지. Shift+Tab도 확인 | ___ |
| 3 | “한” 조합 중 B 클릭 후 “글”. 같은 입력 안 다른 위치 클릭도 확인. 메모장은 다른 열린 창으로 이탈·복귀하여 비교 | ___ |
| 4 | “한” 조합 중 Enter. 글자 확정과 사건을 관찰. 한 줄 입력은 메모장의 줄바꿈을 지원하지 않음 | ___ |
| 5 | “한” 조합 중 Esc. 취소/확정/유지 중 실제 결과와 원래 글자 보존 기록 | ___ |
| 6 | “한” 조합 중 Backspace를 한 번씩. 조합이 빈 뒤 abc를 넣고 Backspace가 다시 동작하는지도 확인 | ___ |
| 7 | abc 뒤 “한” 조합. Left/Right/Home/End 각각 새로 시작해 조합 종료·커서·중복을 비교. 비조합 Shift 선택도 확인 | ___ |
| 8 | “한” 조합 중 한/영 전환 후 abc, 한글로 전환해 “글”. 포커스 이동 전후 모드도 확인 | ___ |
| 9 | “한” 입력 후 한자 키. 후보 표시·커서 근처 위치·선택/취소·중복 확인. 창을 직접 옮긴 뒤에도 비교 | ___ |
| 10 | “한” 조합 중 다른 열린 창으로 이동했다 복귀하고 “글”. 확정/조합 상태와 “한한” 중복 여부 기록(알려진 한계) | ___ |
| 11 | 상단 UI 12/16/24와 내용 12/16/24를 각각 선택. A/B의 글자·여백·높이·커서·밑줄·자리표시·포커스·비활성 모양 확인. 한글 fallback face를 추측하지 않음 | ___ |
| 12 | “긴 예시 값 (1만 글자)” 선택 후 Home/End·방향키·한글 조합. 가로 넘김 속에서도 커서/조합이 보이는지 확인 | ___ |
| 13 | “입력 비우기” 후 한글😀abc를 선택해 Ctrl+C/X/V. 조합 중 붙여넣기의 실제 입력기 동작도 기록 | ___ |
| 14 | 메모장에서 두 줄 “한”/“글”을 복사해 붙여넣기. 기존 값 전체가 유지되고 “줄바꿈은 넣을 수 없음”이 보이는지 확인 | ___ |
| 15 | 창 폭을 좁혀 입력 영역을 숨겼다 넓히기. 포커스 복구와 스크롤을 확인하고 정상 X로 종료. 파일 로그는 없음 | ___ |

점검 결과에는 표의 번호와 입력 예시, 메모장/갤러리에서 각각 본 결과만 적는다.
실제 native 완료/후보 창/메모장 동등성에 대한 판단은 이 점검 전까지 보류한다.

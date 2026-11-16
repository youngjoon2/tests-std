# T004 r1 보고
- Instruction-Rev: 2
- task: T004-ime-input | round: 1 | status: partial
- branch: task/T004-ime-input | commit: 5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76 | gate: FAIL
- base: 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60

## 변경 요약

`spikes/ime/`에 독립 워크스페이스, 직접 만든 A/B 한 줄 입력창, 확정 값/조합 분리 표시,
UTF-16 범위 처리, 비동기 사건 기록, 시스템 글꼴 5종 비교 화면을 구현했다.
GPUI 소스·T002 파일·공용 설정은 변경하지 않았다. 커밋은 구현 `c12ea96`과 최종 서식 `5d85ebd` 두 개다.

**빌드와 자동 시험은 통과했다. 실제 화면 확인을 완료하지 못해 gate는 보수적으로 FAIL이다.**
release 실행으로 대상 제목을 가진 네이티브 창과 활성화/좌표 callback까지 확인했으나,
읽기 전용 캡처 도구가 대상 창의 픽셀을 분리하지 못했다. 수용 기준 1의 실화면 표시를 PASS로 주장하지 않는다.
사용자 작업을 방해할 창 활성화·키·마우스 입력은 보내지 않았고, 실행한 자기 PID만 종료했다.
글꼴 PNG도 저장하지 않았다. 수용 기준 7의 캡처 불가 시 사유 보고를 적용한다.

공개 GPUI API로 **이전 입력 handler를 한 프레임 입력 불가로 유지한 뒤 포커스를 옮기는 후보 방법**을 만들었다.
이 방법의 TestPlatform 사건 순서는 통과하지만 Windows IME의 실제 완료 결과 전달은 아직 사용자 확인 필요다.
창 비활성화 후 늦게 확정 결과가 도착하는 경우에는 글자가 중복되는 반례가 남는다.
이 한계를 화면·README·점검표에 표시했으며, 메모장과 같다고 결론내리지 않는다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1. 두 입력창, 상태 분리, 콘솔 없는 exe | 구현/헤드리스 렌더/실제 창 생성 확인. `Spike::new`의 A/B entity, `TextInput::render`의 확정 값/조합 표시. 실제 실행 PID 63672에서 제목 `T004 IME input spike`, 활성화 callback와 유효한 bounds callback 확인. PE OptionalHeader Subsystem=2(Windows GUI), `windows_subsystem="windows"`. **실화면과 탐색기 실행 직접 관찰은 미확인 → 전체 기준은 미완료** |
| 2. 조작별 의도·근거·확인 방법 | 아래 표. 실제 입력기가 필요한 모든 칸을 사용자 확인 필요로 구분 |
| 3. 창 없는 조합·포커스 시험 | `cargo test --locked`: 23 passed. 16개 모델 시험, 6개 GPUI TestPlatform 시험, 1개 기록 시험. 아래 반례 2개는 결함 재현이지 정상 동작 인증이 아님 |
| 4. 15분 사용자 점검표 | 같은 폴더 `ime-checklist.md`. release 경로, 10개 IME 조작, 글꼴, 정상 X 종료와 프로세스 확인, 결과 칸 포함 |
| 5. 사건 순서 기록 | `src/trace.rs`. 순서 번호, A/B, 입력·포커스·범위 callback와 입력 상태를 실행별 `target/t004-ime-events/events-*.log`로 기록. worker에서 매 사건 flush. 정상 종료는 drain/join. 점검표에 파일 전달 방법 포함 |
| 6. GPUI 제약과 미해결 항목 | 아래 소스 근거와 창 비활성 반례. native 완료 성공 응답/세션 식별 정보가 공개 handler 계약에 없어 현재 방식의 보장은 불충분. 포크는 하지 않았고 제안만 기록 |
| 7. 글꼴 화면/PNG/관찰 | 동일 실행 파일에 5개 조합 구현. PNG 없음: 대상 창 픽셀이 분리되지 않는 캡처를 폐기. 기준선·줄 높이·글자 폭의 시각적 평가는 미확인. 아래에 지정 크기와 확인 범위를 분리 기록 |
| 8. 재현 명령 | 아래 명령 및 `spikes/ime/README.md`. debug/release locked 빌드 통과 |

자동 시험에서 실제 Windows 창, 메모장, OS 입력 합성, 네트워크, sleep을 사용하지 않는다.
TestPlatform의 가상 창에 callback와 이벤트를 직접 전달한다. 테스트 기록 파일도 worktree target에만 쓴다.

## 설계 결정과 이유

### 조합 모델과 입력창 사이 이동

`TextBuffer`는 표시 문자열과 preedit 원래 치환 범위를 함께 보존한다. 확정 값은 preedit를 제외하고
원래 값을 유지한다. RESULTSTR는 marked 범위를 치환하고, unmark는 삽입 없이 표시 중인 값을 확정한다.
반복 unmark가 중복 삽입하지 않으며 같은 문자열을 연달아 입력하는 정상 입력도 삭제하지 않는다.
UTF-16 surrogate 중간과 UTF-8 경계 오류는 상태 변경 없이 거부한다. 한글·BMP 밖 문자 시험을 포함한다.

Tab/클릭 이동은 다음 순서다.

1. 이전 입력창의 handler와 포커스를 유지하고 `accepts_text_input=false` 상태를 그린다.
2. GPUI Windows backend가 true→false 전환에서 `ImmNotifyIME(CPS_COMPLETE)`를 요청한다.
3. 기대하는 native RESULTSTR를 이전 입력창의 marked 범위에 치환한다.
4. 비활성 handler를 그린 paint에서 예약한 다음 프레임 callback이 local unmark 후 새 포커스로 옮긴다.

이 callback는 paint 이전이 아니라 **paint에서** 예약해야 한다. GPUI `on_next_frame`은 다음 draw 전에 실행된다.
마우스는 `track_focus`의 기본 즉시 이동을 `window.prevent_default()`로 차단한다.
초기 헤드리스 마우스 시험이 이 문제로 실패했으며, 수정 후 실제 dispatch→paint→다음 프레임 경로가 통과했다.

좌표 갱신도 새 ShapedLine과 bounds를 저장한 paint 뒤에 dirty 상태일 때만 예약한다.
이전 layout과 다른 문자열을 사용해 후보 위치를 계산하거나, 매 paint마다 다음 프레임을 예약하는 루프를 피했다.
조합 중 Tab 이외의 편집 키는 native IME에 넘긴다. GPUI keydown이 먼저 온다는 사실만으로
IME가 그 키를 소비하지 않았다고 판단할 수 없기 때문이다.

### GPUI 소스 근거

모두 저장소 `https://github.com/zed-industries/zed`, 커밋
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 로컬 소스로 확인했다.
아래 경로는 그 저장소 기준이며 GPL 크레이트는 열지 않았다.

| 약칭 | 경로·행 | 확인한 사실 |
|---|---|---|
| G1 | `crates/gpui_windows/src/events.rs:729–773` | RESULTSTR를 replace로 먼저 보내고 COMPSTR를 mark로 보낸다. lparam=0이면 replace(None, ""). 빈 COMPSTR 경로도 있음 |
| G2 | `crates/gpui_windows/src/events.rs:88–164,658–662` | START는 후보 위치 갱신. END를 명시 처리하지 않으며 Windows backend가 unmark callback를 호출하지 않음 |
| G3 | `crates/gpui/src/window.rs:2621–2630`, `crates/gpui_windows/src/window.rs:715–720` | focus/handler 교체 자체는 조합 완료를 호출하지 않음 |
| G4 | `crates/gpui_windows/src/events.rs:694–721,1392–1400` | 현재 HWND가 OS focus이고 accepts_text_input true→false일 때 CPS_COMPLETE. request_frame 반환 후 수행 |
| G5 | `crates/gpui/src/window.rs:2008–2042,5648–5655` | next-frame callback는 draw 전 실행. handle_input은 현재 focus의 handler만 설치 |
| G6 | `crates/gpui_windows/src/platform.rs:605–608,1205–1212`, `crates/gpui_windows/src/events.rs:426–450` | GPUI keydown 처리 후 미소비 키가 TranslateMessage/DispatchMessage로 진행 |
| G7 | `crates/gpui_windows/src/events.rs:1572–1633`, `crates/gpui_windows/src/keyboard.rs:148–171` | Hangul/Hanja의 명시 매핑 없음. MapVirtualKeyW가 0이면 GPUI 키 없이 OS 경로 진행 가능. 한자 불가능이라고 단정할 수 없음 |
| G8 | `crates/gpui_windows/src/events.rs:645–691`, `crates/gpui_windows/src/window.rs:1066–1074`, `crates/gpui/src/window.rs:6943–6951` | 선택 bounds로 후보 위치 계산; x와 y+높이/2를 물리 좌표로 변환, CFS_POINT/CFS_CANDIDATEPOS. 좌표 invalidation 공개 API 존재 |
| G9 | `crates/gpui_windows/src/events.rs:798–844`, `crates/gpui/src/window.rs:2181–2205,3772–3786` | 활성 상태 callback는 비동기 경로. 이 경로 자체에는 조합 완료 요청 없음 |
| G10 | `crates/gpui/src/elements/div.rs:2824–2840` | track_focus의 mousedown 기본 동작이 즉시 포커스 이동. prevent_default로 억제 가능 |
| G11 | `crates/gpui/src/platform.rs:2332–2395` | InputHandler 범위 단위는 UTF-16 |

### 조작별 의도, 근거, 확인 방법

아래는 **의도**이며 메모장의 실측 결과가 아니다. 시험명은 `src/input_tests.rs`, 모델 시험은 `src/buffer.rs`에 있다.

| 조작 | 의도한 동작 | 근거 / 자동 시험 사건 순서 | 확인 방법 |
|---|---|---|---|
| “한글” 조합 | 조합 중 값에 미반영, 확정 시 한 번씩 반영 | G1/G11. `handler_hangul_result_then_new_preedit_keeps_committed_value_separate`: mark(ㅎ→하→한), replace(한), mark(ㄱ→글), replace(글). 모델 시험에는 그 단계도 포함 | callback 순서 자동 시험 통과 / 실제 입력은 사용자 확인 필요 |
| 조합 중 Tab | 이전 음절 확정 후 A↔B, 새 입력창에 이전 조합이 섞이지 않음 | G3/G4/G5. `tab_listener_disables_old_handler_before_painted_frame_focus_transfer`: 실제 가상 key dispatch→disabled paint→A에 RESULTSTR→next frame→B | 해당 순서 자동 통과 / CPS_COMPLETE 실제 결과·한/영 유지 사용자 확인 필요 |
| 조합 중 다른 입력창 클릭 | Tab과 동일하게 이전 handler로 결과를 받은 뒤 이동 | G3/G4/G5/G10. `mouse_listener_disables_old_handler_before_painted_frame_focus_transfer`: B bounds의 가상 mouse dispatch 후 같은 순서 | 해당 순서 자동 통과 / 실제 마우스·IME 사용자 확인 필요 |
| Enter | native IME가 조합을 처리하도록 넘김. 확정 결과가 오면 치환. 한 줄 입력창에는 줄바꿈 없음 | G1/G6. `marked_editing_keys_and_modifiers_wait_for_native_ime_callbacks`에서 Enter가 preedit를 조기에 바꾸지 않음 | 키 위임 자동 통과 / native 결과와 메모장 비교 사용자 확인 필요 |
| Esc | native 취소/유지 결과를 그대로 반영 | G1/G2/G6. marked key 위임, replace("") 취소 모델 시험, `empty_compstr_clears_mark_and_restores_ordinary_backspace` | callback 처리 자동 통과 / 실제 Esc 의미 사용자 확인 필요 |
| Backspace | 조합 중 자모 처리는 IME에 맡기고, 조합 종료 후 일반 삭제 | G1/G2/G6. marked key 위임, 빈 COMPSTR→mark 제거→ordinary Backspace 시험 | 자동 통과 / 실제 자모 단계 사용자 확인 필요 |
| 왼쪽·오른쪽·Home·End | 조합 중 native 처리, 비조합에서는 해당 커서 이동 | G6/G11. marked key 위임 시험 및 UTF-8/UTF-16 scalar 경계 모델 시험 | 자동 통과 / native 조합 종료·커서 위치 사용자 확인 필요 |
| 한/영 전환 | 앱이 모드를 직접 바꾸지 않고 입력기가 전달하는 결과를 수용 | G1/G7. 명시 전환 API/키 매핑 추가 없음. 입력 handler를 일시 비활성화한 뒤 모드가 유지되는지는 미확정 | 사용자 확인 필요, 자동 전환 시험 없음 |
| 한자 키/후보 위치 | native 후보 선택과 확정을 수용하고 현재 선택 bounds 제공 | G7/G8. fresh layout 이후 좌표 invalidation. 한자 키 자체를 지원/미지원으로 단정하지 않음 | 사용자 확인 필요. 후보 창·실제 위치 시험 없음 |
| 창 비활성 후 복귀 | 원래 입력창에서 음절 한 번만 확정되는 것을 목표 | G9. `unresolved_deactivate_then_late_result_duplicates`: mark(한)→local unmark→late replace(한)에서 **한한 반례** | **미해결**. 반례 자동 재현 / 실제 Windows가 이 순서를 만드는지 사용자 확인 필요 |

### 미해결 제약과 제안

- G4의 완료 요청 결과는 위젯에 성공/실패로 돌아오지 않는다. 따라서 프레임 경로의 성공은
  **모형으로 전달한 RESULTSTR 순서에 대한 성공**이다. 호출 실패, 늦은 native 결과, 포커스를 빨리 연속 이동하는
  순서까지 안전하다고 주장하지 않는다.
- 창 비활성 시 local unmark 뒤 RESULTSTR가 도착하면 중복된다. 두 진단 시험
  `local_unmark_alone_is_not_a_native_completion_barrier`와 `unresolved_deactivate_then_late_result_duplicates`는
  이 문제를 노출한다. 23개가 통과했다는 수치는 이 두 항목이 정상이라는 뜻이 아니다.
- 공개 API만으로 모든 방식이 불가능하다고 입증한 것은 아니다. 이번 후보 구현이 보장하지 못하는 부분이다.
  사용자 기록에서 문제가 확인되면 GPUI에 native 조합 세션/완료·취소 종료 통지와 완료 결과를 노출하고,
  handler 이동 전 결과 수신을 보장하는 접점을 제안할 수 있다. 포크/수정 결정은 사용자에게 남긴다.
- HWND에 대한 직접 FFI나 새 의존성, private GPUI 필드 접근을 추가하지 않았다. UI callback 안의
  ImmNotifyIME 직접 호출은 native 재진입 중 entity borrow 실패 위험도 있어 이번 후보에서 제외했다.

### 글꼴 재료와 확인 한계

같은 문장 `BenchScript TC#12 | 한글 테스트 Ag09 → ± Ω [] {} , : ;`를 아래 지정으로 그린다.

| 용도 | 명시 지정 | 크기 / 줄 상자 |
|---|---|---|
| UI | Segoe UI + Malgun Gothic | 16px / 26px |
| UI | Malgun Gothic | 16px / 26px |
| 원문 | Consolas + Malgun Gothic | 15px / 26px |
| 원문 | Consolas + GulimChe | 15px / 26px |
| 원문 | GulimChe | 15px / 26px |

시스템의 `segoeui.ttf`, `malgun.ttf`, `consola.ttf`, `gulim.ttc` 존재만 확인했다.
추가 글꼴 다운로드·번들·설치는 없다. 각 glyph의 실제 font face 선택은 계측하지 않았다.
원문 조합의 영문/한글 전체가 일정한 폭이라고 단정하지 않는다.
기준선, 실제 ink 높이, 숫자·영문·한글 폭의 눈에 띄는 차이는 **캡처 실패로 관찰하지 못했다**.
26px는 측정값이 아닌 비교용으로 동일하게 지정한 줄 상자다. 사용자 점검표에서 선호 조합과 차이를 받는다.

캡처는 computer-use 스킬의 `sky.list_windows`로 자기 창 하나를 선택하고 `get_window_state`만 호출했다.
반환 이미지가 대상 창만의 픽셀을 보장하지 못해 저장·첨부하지 않았다. 창 활성화, 키 입력,
마우스 입력, 닫기 입력, 한/영 상태 변경은 하지 않았다. 실행은 한 번뿐이고 PID 63672를 경로 확인 후 종료했다.
이 종료는 정상 X 종료 검증이 아니며, X 종료는 점검표 항목 12다.

### 재현 명령

```powershell
Set-Location D:\hbstudio-wt\dev-b
. .\ops\env.ps1
Set-Location spikes\ime
cargo build --locked
cargo build --locked --release
cargo test --locked
..\..\target\release\hbstudio-ime-spike.exe
```

최종 release SHA-256: `546920A8C592A62CA3491561F8C76D4FFE25604ECBFA1537C437E89FBFB31509`.
실제 창 관찰 후 최종 경고 문구·서식을 수정해 다시 빌드했다. 최종 exe를 재실행하지 않아
실제 화면을 추가 확인했다고 주장하지 않는다. 이 차이는 조합 로직 변경이 아니다.

## gate 출력

main gate는 이 독립 워크스페이스를 다루지 않으므로 지시서의 세 명령으로 검증했다.
Rust 1.98.1 MSVC 환경 확인 후 실행했다. 최종 빌드 출력 마지막 부분은 다음과 같다.

```text
> cargo build --locked
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\ime)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.30s
> cargo build --locked --release
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\ime)
    Finished `release` profile [optimized] target(s) in 5.29s
> cargo test --locked
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
> cargo clippy --locked --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.63s
> cargo clippy --locked --bin hbstudio-ime-spike -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.77s
> cargo fmt --check -- --config newline_style=Unix
(no output, exit 0)
> git diff --cached --check
(no output, exit 0)
```

시험/기본 clippy 검증 뒤 변경은 최종 상태 문구와 rustfmt뿐이다. 최종 소스로 dev/release를 다시 빌드했다.
Rust 소스와 커밋 파일의 LF를 확인했다. 작업 트리는 깨끗하다.

작업 중 발견·수정한 실패도 남긴다.

```text
---- input::tests::mouse_listener_disables_old_handler_before_painted_frame_focus_transfer stdout ----
assertion failed: input.focus.is_focused(window)
test result: FAILED. 22 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
```

위 실패는 기본 mouse focus를 억제해 수정했다. 초기 offline lock 생성은 optional test-support 의존 해결에
실패해 통상 lock 생성으로 해결했으며, 최종 검증은 모두 --locked다.
초기 clippy 명령은 테스트까지 unwrap/expect 금지를 적용해 70개 오류를 냈다. AGENTS가 금지한 것은
테스트 밖 사용이므로 all-targets는 warnings를 검사하고, production binary에 해당 금지를 적용했다.
별도로 역전 범위 fixture의 clippy 지적은 `Range { start: 3, end: 1 }`로 의도를 명시해 수정했다.
최종 문구 변경 후 rustfmt check 실패도 서식 커밋으로 수정했다. 검증 실패를 숨기기 위한 allow/ignore는 없다.

## 접점

제품 접점 변경·제안 없음. 스파이크 내부 모델과 callback 경로만 있다.

## 지시서와 다른 점, 남은 것

- 실제 화면·메모장·입력기·후보 창·정상 종료는 사용자 확인 필요. 캡처 PNG와 시각적 글꼴 평가는 제공하지 못했다.
- 창 비활성 후 늦은 RESULTSTR의 중복 반례는 남아 있다. WU-6의 포커스 이탈 확정을 local unmark로
  구현했지만 native 조합 수명과 완전히 연결하지 못한다. 제품 사용 준비 완료가 아니다.
- 입력창 간 완료 경로는 GPUI 공개 API만 사용하지만 native 성공 확인이 없으므로 실제 사용자 기록이 필요하다.
- 일반 여러 줄 편집, undo, 스크롤, clipboard, grapheme 전체 편집, 가상 목록, 캡처 자동화는 추가하지 않았다.
- 시스템 설치·다른 앱 실행·실제 에이전트 프로세스 실행·hilbench 탐색/실행 없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 직접 의존성은 승인된 gpui/gpui_platform 두 개, T002와 같은 전체 rev다. production feature는 기본값이다.
- test 전용 gpui `test-support`를 켰다. 실제 데스크톱 없이 TestPlatform, draw, dispatch, next-frame을 시험하기 위해서다.
- Cargo.lock은 외부 636개 package를 고정한다. 실제 Windows normal/build 그래프는 자기 package 포함 273개로
  T002와 같은 규모이며 GPL Zed package가 없다. lock에는 플랫폼/optional 의존도 들어간다.
- 추가 patch/rustflags/외부 직접 크레이트 없음. 런타임과 테스트의 이벤트 기록은 std 전용 worker다.
- `src/input.rs`: Zed 고정 커밋의 `crates/gpui/examples/input.rs`(Apache-2.0)에서 handler/Element 구조를 변형.
- `src/main.rs`: 같은 커밋의 `crates/gpui/examples/hello_world.rs`, `on_window_close_quit.rs`(Apache-2.0)에서 창 수명 패턴 변형.
- `src/input_tests.rs`: 같은 커밋의 `crates/gpui/src/window.rs` TestAppContext/draw 시험 패턴 참고·변형.
- 위 파일 머리 주석과 `spikes/ime/NOTICE` 양쪽에 저장소·커밋·경로·라이선스를 남겼고 Apache 전문을 포함했다.
  buffer/trace는 자체 작성이다. GPL 소스를 열거나 복사하지 않았다.

## "연동 미검증"으로 둔 가정

hilbench와 무관하므로 assumed-contract 제안 없음. 실제 IME·native 사건 순서의 미검증은 위에 별도 표시했다.

## 매니저에게 요청

1. 첨부 점검표로 실제 Microsoft 한국어 IME와 메모장 비교를 진행하고, 해당 events 로그를 함께 받아 달라.
2. 화면 표시/글꼴/정상 종료를 사용자에게 확인받기 전 gate FAIL을 PASS로 바꾸지 않는다.
3. 창 비활성 또는 빠른 포커스 이동에서 중복이 확인되면 위 native 완료 통지 접점 제안을 검토해 달라.
   포크 여부·글꼴 최종 선택은 이번 보고로 확정하지 않는다. 이 스파이크는 main 병합 대상이 아니다.

## 사용자 지시

> [dev-b] T004 r1: D:\hbstudio-wt\coord\tasks\T004-ime-input\brief.md를 읽고 수행

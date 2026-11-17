# T058 r1 보고
- Instruction-Rev: 10
- task: T058-text-input | round: 1 | status: blocked
- branch: task/T058-text-input | commit: 873a64edfd97005e7ab3b4b4b40d0abda7d1ae80 | gate: FAIL
- brief base: db6eb47344b3812a8f6c0b9f74bd6e9d595afc14
- rebased base: bd2a3c2939b77f0a53c5b4bef71f49ba5a4e37f7 (T055 포함)

## 변경 요약

제품 입력창을 완성하지 못했다. 조합 중인 키를 native 입력기에 넘기면서 다른 앱
키 바인딩은 막는 요구(수용 기준 5, WU-6, 접점 4.3)에서 계약 결정을 요청한다.
지시서 매니저 결정 1의 “공개 API로 필요한 것을 할 수 없으면 멈추고 보고한다”에
따라, 확인한 공개 API 후보들의 실패를 재현하는 시험과 근거만 커밋했다.

추가한 것은 창 없는 키 전달 재현 시험 6개, 그 시험의 등록, 출처 고지,
접점 3 문서의 미완료 조사 절이다. 기존 T054·T055 공개 표면은 바꾸지 않았다.
gpui 수정, 플랫폼 API 호출, 의존성·매니페스트·lock 변경은 없다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1~3 값·조합 분리, UTF-16, 반복 확정 | 미구현. T004 모델과 시험을 읽었으나 제품으로 옮기지 않았다 |
| 4 포커스 이동과 로컬 확정 변이 | 미구현·미검증. T004 r2의 결과 미수신 시험과 F2 변이 확인을 읽었다. 이번 코드에는 입력창이 없어 변이를 실시하지 않았다 |
| 5 조합 중 키 보호 | 차단 조사. `input_routing_tests.rs`의 아래 6개 시험. 실제 조합 callback이 아니라 **조합 중 상태를 고정한 전달 경로 probe**다. 수용 기준 전체를 검증하는 제품 시험으로 세지 않는다 |
| 6~10 편집·클립보드·후보 경계·모양·긴 값 | 미구현. 1만 글자 입력 시간도 미측정 |
| 11 기존 창 비활성 반례 | 설명 문서에 조건·결과·이유·사용자 확인 항목을 남겼다. 잘못된 중복 결과를 기대값으로 고정하는 시험은 추가하지 않았다 |
| 12 접점 문서 | 조사 절만 추가. 공개 표면·사건·조합 모델을 제안하지 않았으며 접점 4.3 첫 줄은 미완료라고 명시 |
| 13 제품 견본·사용자 점검 | 미완료. 제품 입력창이 없으므로 사용자에게 실행·점검을 요청하지 않는다. 아래에 재개 후 필요한 점검 항목을 남겼다 |
| 14 시험 수·시간·출처 | 아래 검증 기록과 출처 절 |
| 15 gate·범위 | gate FAIL. 네 재현 시험이 필요한 동작을 만족하지 못한다. 변경 4파일은 모두 허용 범위이며 매니페스트·lock 불변 |

## 설계 결정과 이유

### 문제가 되는 두 요구

T004의 keydown 처리는 조합 중이면 반환하여 IME에 맡긴다. 그러나 고정 gpui는
keydown 리스너보다 먼저 키 바인딩의 action을 호출한다. 따라서 반환만으로는
입력창 자신의 편집만 멈출 뿐 다른 바인딩을 보호하지 못한다.

`stop_propagation`으로 action을 막는 interceptor는 공개 API지만, Windows
backend가 같은 `propagate=false`를 “처리 완료”로 사용한다. 이 결과는 native
TranslateMessage/DispatchMessage 경로도 건너뛰게 한다. 따라서 이것을 제품의
IME 해결책으로 넣지 않았다. `prevent_default`로 이 둘을 분리하는 경로도
확인한 코드에는 없다.

`NoAction`을 조합 문맥에 등록하면 앞서 등록된 부모 문맥 바인딩에는 효과가 있다.
이 방법은 성공하는 대조 시험도 함께 두었다. 다만 문맥 없는 바인딩은 가장 깊은
문맥과 동급이고, 같은 깊이에서는 나중 등록이 우선한다. 나중에 등록된 전역
바인딩으로 보호가 깨지는 재현도 함께 두었다.

**공개 API로 모든 구현이 불가능하다고 입증한 것은 아니다.** 입력창만으로
일반적인 보호를 보장하는 설계를 찾지 못했다. 키맵 등록 순서·문맥을 호출자와
공유하는 계약으로 제한하면 구현할 여지가 있다. 그러한 제한은 지시서에 명시돼
있지 않아 임의로 수용 기준을 좁히거나 다른 모듈 담당의 의무로 만들지 않았다.
특히 “나중 등록 전역 바인딩” 시험은 추가로 발견한 조합 조건이며, 지시서가
그 등록 시나리오를 별도 요구했다고 주장하지 않는다.

앱 전체 바인딩을 입력 때마다 삭제·복원하는 방법은 다른 호출자의 키맵을
입력창이 바꾸게 되므로 채택하지 않았다. gpui 포크도 요청 없이 시작하지 않았다.

### 재현 시험

모든 시험은 `gpui::TestAppContext`의 가상 창에서 `Window::dispatch_event`를
호출한다. 실제 창이나 입력기를 사용하지 않는다. 조합 여부는 `Rc<Cell<bool>>`로
고정하고, 부모 action 호출 수·입력창 편집 호출 수·native 전달 가능 여부를 센다.
8개 키(Enter, Esc, 좌·우·위·아래, Backspace, Delete)를 각각 같은 조건으로 보낸다.
UTF-16·텍스트 모델을 시험한 것으로 해석하면 안 된다.

| 시험 | 결과 | 드러난 것 |
|---|---|---|
| `unmarked_probe_still_dispatches_application_bindings` | PASS | 조합이 아닌 대조 상태에서 바인딩이 실제로 호출됨 |
| `composing_delegate_must_not_dispatch_application_bindings` | FAIL | T004식 반환 정책 전에 action이 1회 실행됨 |
| `composing_listener_stop_must_keep_native_route_open` | FAIL | 바인딩이 없어도 리스너의 전파 중단이 native 전달을 막음 |
| `composing_interceptor_stop_must_keep_native_route_open` | FAIL | action은 0회지만 native 전달도 막힘 |
| `scoped_no_action_guard_suppresses_earlier_parent_bindings` | PASS | 앞서 등록된 부모 바인딩은 억제하고 native 전달은 유지 |
| `scoped_no_action_guard_must_survive_later_global_bindings` | FAIL | 뒤에 등록된 전역 바인딩은 action 1회 실행 |

실패 시험의 기대값은 `(native 전달 가능=true, action=0, edit=0)`이다.
잘못된 현재 결과에 맞춰 기대값을 낮추거나 ignore/should_panic으로 통과시키지 않았다.
이 커밋은 병합 준비가 된 제품이 아니라 **차단 근거를 남긴 중간 커밋**이다.

### 소스 근거와 T055

고정 gpui의 상세 파일·행 표는 `docs/interfaces/hbs_ui.md`의 T058 조사 절에 있다.
주요 경로는 `gpui/src/window.rs:6272,6355,6434,6507`,
`gpui/src/keymap.rs:148,215`, `gpui/src/app.rs:2716,2767`,
`gpui_windows/src/events.rs:426,1645`, `gpui_windows/src/platform.rs:605,1205`다.

요구된 기준 커밋에서 브랜치를 만들었다. 최초 gate 뒤 T055의 main 병합을
확인해 매니저 결정 9대로 `bd2a3c2` 위로 rebase했다. 접점 문서 끝의 충돌은
T055 절을 그대로 보존하고 T058 절을 이어 붙여 해결했다. NOTICE와 lib의 추가는
자동 병합됐다. 보고 전에 커밋을 공개한 적이 없어 보고 커밋 재작성은 아니다.
rebase 후 gate를 다시 실행했다. 제품 입력창과 영역 포커스 순환의 통합 동작은
입력창 미구현으로 여전히 미검증이다.

## gate 출력

최초 gate는 68개 완료 suite에서 641 passed, 4 failed였다.
`hbs_ui`는 기존 28개와 대조 2개 PASS, 새 재현 4개 FAIL, 합계 34개/0.06초다.
시험별 reported time 합계는 87.18초이며 서로 다른 시험의 단순 합이다.
gate 로그 생성부터 마지막 출력까지 127.656초였다(Stopwatch 측정이 아닌 파일
시각 차이). 형식·clippy는 통과했고 tests에서 종료하여 이후 의존성·경로 gate
단계는 실행되지 않았다.

최종 명령은 `. .\ops\env.ps1` 뒤 다음과 같다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T058-text-input\brief.md
```

최종 gate 전체 시간은 Stopwatch로 **109.388초**다. 완료된 69개 suite의 합계는
**652 passed, 4 failed**이며 보고된 시험 시간 합은 **82.81초**다.
`hbs_ui` 34개는 30 passed / 4 failed, 0.05초다. 새 6개 중 2개 PASS / 4개 FAIL이며
기존 28개는 모두 PASS다. 최종 gate도 형식·clippy 통과 뒤 tests 단계에서 종료했다.
뒤의 의존성·경로 검사는 gate PASS로 주장하지 않는다. 별도로 `git diff main...HEAD`
범위 4파일, manifest/lock 변경 없음, `git diff --check` 통과를 확인했다.

최종 실패 부분과 마지막 요약 원출력:

```text
---- input_routing_tests::scoped_no_action_guard_must_survive_later_global_bindings stdout ----

thread 'input_routing_tests::scoped_no_action_guard_must_survive_later_global_bindings' (74704) panicked at crates\hbs_ui\src\input_routing_tests.rs:167:9:
assertion `left == right` failed: (key, native route, action, edit)
  left: [("enter", false, 1, 0), ("escape", false, 1, 0), ("left", false, 1, 0), ("right", false, 1, 0), ("up", false, 1, 0), ("down", false, 1, 0), ("backspace", false, 1, 0), ("delete", false, 1, 0)]
 right: [("enter", true, 0, 0), ("escape", true, 0, 0), ("left", true, 0, 0), ("right", true, 0, 0), ("up", true, 0, 0), ("down", true, 0, 0), ("backspace", true, 0, 0), ("delete", true, 0, 0)]

---- input_routing_tests::composing_listener_stop_must_keep_native_route_open stdout ----

thread 'input_routing_tests::composing_listener_stop_must_keep_native_route_open' (58172) panicked at crates\hbs_ui\src\input_routing_tests.rs:167:9:
assertion `left == right` failed: (key, native route, action, edit)
  left: [("enter", false, 0, 0), ("escape", false, 0, 0), ("left", false, 0, 0), ("right", false, 0, 0), ("up", false, 0, 0), ("down", false, 0, 0), ("backspace", false, 0, 0), ("delete", false, 0, 0)]
 right: [("enter", true, 0, 0), ("escape", true, 0, 0), ("left", true, 0, 0), ("right", true, 0, 0), ("up", true, 0, 0), ("down", true, 0, 0), ("backspace", true, 0, 0), ("delete", true, 0, 0)]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- input_routing_tests::composing_interceptor_stop_must_keep_native_route_open stdout ----

thread 'input_routing_tests::composing_interceptor_stop_must_keep_native_route_open' (38748) panicked at crates\hbs_ui\src\input_routing_tests.rs:167:9:
assertion `left == right` failed: (key, native route, action, edit)
  left: [("enter", false, 0, 0), ("escape", false, 0, 0), ("left", false, 0, 0), ("right", false, 0, 0), ("up", false, 0, 0), ("down", false, 0, 0), ("backspace", false, 0, 0), ("delete", false, 0, 0)]
 right: [("enter", true, 0, 0), ("escape", true, 0, 0), ("left", true, 0, 0), ("right", true, 0, 0), ("up", true, 0, 0), ("down", true, 0, 0), ("backspace", true, 0, 0), ("delete", true, 0, 0)]

---- input_routing_tests::composing_delegate_must_not_dispatch_application_bindings stdout ----

thread 'input_routing_tests::composing_delegate_must_not_dispatch_application_bindings' (51988) panicked at crates\hbs_ui\src\input_routing_tests.rs:167:9:
assertion `left == right` failed: (key, native route, action, edit)
  left: [("enter", false, 1, 0), ("escape", false, 1, 0), ("left", false, 1, 0), ("right", false, 1, 0), ("up", false, 1, 0), ("down", false, 1, 0), ("backspace", false, 1, 0), ("delete", false, 1, 0)]
 right: [("enter", true, 0, 0), ("escape", true, 0, 0), ("left", true, 0, 0), ("right", true, 0, 0), ("up", true, 0, 0), ("down", true, 0, 0), ("backspace", true, 0, 0), ("delete", true, 0, 0)]


failures:
    input_routing_tests::composing_delegate_must_not_dispatch_application_bindings
    input_routing_tests::composing_interceptor_stop_must_keep_native_route_open
    input_routing_tests::composing_listener_stop_must_keep_native_route_open
    input_routing_tests::scoped_no_action_guard_must_survive_later_global_bindings

test result: FAILED. 30 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

error: test failed, to rerun pass `-p hbs_ui --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

완성된 입력창 접점 제안 없음. 미완료 사유만 `docs/interfaces/hbs_ui.md`에 추가했다.
상대 트랙이 쓸 제품 fixture도 아직 없다. 전달 경로 재현은
`crates/hbs_ui/src/input_routing_tests.rs`다.

## 지시서와 다른 점, 남은 것

키 전달 계약 조사 단계에서 중단했다. 값·조합 모델, 편집·선택·클립보드,
포커스 이전, 후보 경계, 크기·스크롤·성능, 견본 추가는 모두 남아 있다.
실제 입력기·메모장 동등성·글꼴 fallback에 대한 주장은 없다.
실제 창 실행, 창 목록·화면 읽기, 스크린샷, 입력 합성, 실제 클립보드 접근은 없다.

### 재개 후 제품 견본에 붙일 사용자 점검 항목

아래는 **현재 실행할 수 있는 점검표가 아니다**. 제품 입력창 A/B와 실행 명령이
준비된 뒤 한 번만 사용자에게 전달해야 한다. 이번 견본에는 입력창이 없으므로
명령을 제시해 점검 가능한 것처럼 만들지 않는다. 입력 사건 기록도 만들지 않았다.

개인 정보 대신 “한글”, “한”, “글”, “abc”, “A😀한Z”만 사용한다. Microsoft 한국어
입력기를 쓰는 메모장과 제품에서 같은 순서로 조작하고 “같음/다름/확인 못함” 및
각 앱에서 본 결과를 적는다. 메모장의 Tab 삽입과 제품의 필드 이동은 비교 대상이
다르므로 조합 종료와 글자 보존만 비교한다. 매 항목 전 확정 뒤 입력을 비운다.

| # | 점검할 조작 | 결과 기록 |
|---|---|---|
| 1 | ㅎ→하→한, ㄱ→그→글, Space. 표시와 확정 값의 분리 | 미실시 |
| 2 | “한” 조합 중 Tab·Shift+Tab, 다른 필드에서 “글” | 미실시 |
| 3 | “한” 조합 중 다른 필드·같은 필드의 다른 자리 클릭 | 미실시 |
| 4 | 조합 중 Enter. 종료·중복 여부, 줄바꿈 차이 | 미실시 |
| 5 | 조합 중 Esc. 취소/확정/유지와 원문 | 미실시 |
| 6 | 조합 중 Backspace 단계, 조합 종료 후 abc 삭제 | 미실시 |
| 7 | abc 뒤 “한” 조합, 화살표·Home·End를 각각 새로 시작 | 미실시 |
| 8 | 한/영 전환 후 abc, 다시 “글”, 필드 이동 전후 모드 | 미실시 |
| 9 | 한자 키, 후보 선택·취소, 후보 위치, 창 이동 후 위치 | 미실시 |
| 10 | 조합 중 다른 창으로 이동·복귀 후 “글”, “한한” 중복 여부 | 미실시 |
| 11 | UI·내용 스타일 각각 크기 12·16·24의 여백·커서·밑줄 | 미실시 |
| 12 | 예시 문자열을 반복한 긴 값, 가로 넘김과 커서·조합 가시성 | 미실시 |
| 13 | 복사·잘라내기·붙여넣기, 조합 중 붙여넣기 정책 | 미실시 |
| 14 | CR/LF 포함 붙여넣기 거절 문구, 값 불변 | 미실시 |

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·feature·매니페스트·lock 변경 없음. 고정 gpui의 test-support만 사용했다.
GPL 크레이트 소스를 열거나 복사하지 않았다.

- GPUI 시험 API 패턴: `https://github.com/zed-industries/zed`,
  `e8bc16acee5ae1937600d571d441c4b5d7b0d288`,
  `crates/gpui/src/{app/test_context.rs,keymap.rs,window.rs}`, Apache-2.0.
- 조합 중 반환 정책의 출처: `task/T004-ime-input`,
  `83c7f252988538014955ff788bc7954438a1b53b`, `spikes/ime/src/input.rs`.
  이 파일의 upstream은 같은 gpui 커밋의 `crates/gpui/examples/input.rs`, Apache-2.0.
  전체 모델·렌더·기록 코드는 옮기지 않았다.
- 파일 머리와 `crates/hbs_ui/NOTICE.md`에 양쪽 출처를 적었으며 기존
  `assets/LICENSE-GPUI-APACHE` 전문을 유지했다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관한 조사이며 assumed-contract 추가 제안은 없다.
native IME의 실제 순서는 미검증이다. 가상 dispatch 결과를 실제 입력기의
소비·확정 순서라고 해석하지 않는다.

## 매니저에게 요청

키맵을 등록하는 쪽과 공유할 계약을 정해 주기 바란다. 권고는 gpui를 바꾸기 전에,
**조합 중 제외할 문맥과 키맵 등록 순서를 접점 3의 호출자 의무로 제안할 수 있는지**
확인하는 것이다. 성공한 `NoAction` 대조 시험이 이 방향의 근거다. 바인딩을
등록하는 셸·향후 뷰 담당과 함께 검토할 사항이며, 이 입력창이 모든 임의 전역
바인딩을 단독으로 보호한다고 약속해서는 안 된다.

이는 코드 수정 허락을 일반적으로 다시 묻는 것이 아니다. 지시서 매니저 결정 1과
AGENTS.md 8절의 “남의 접점에서 바꿀 것이 있으면 직접 고치지 말고 보고서에 요청”에
따른 범위·계약 질문이다. 그 공동 제약을 허용하지 않는다면 native 전달과 앱 동작
전달을 분리하는 공개 접점의 검토가 필요하다. 이번 보고로 gpui 포크를 결정하지 않는다.

## 사용자 지시

> [dev-a] T058 r1: D:\hbstudio-wt\coord\tasks\T058-text-input\brief.md를 읽고 수행

# T055 r1 보고
- Instruction-Rev: 10
- task: T055-shell | round: 1 | status: blocked
- branch: task/T055-shell | commit: 5291dd1942c99dd2c19df0ca8a213341476e1798 | gate: FAIL

## 변경 요약

수용 기준 12의 **영역 내부 Tab/Shift+Tab 순환**을 현재 접점 3으로 제공할 수 없어 중단했다.
`hbs_ui::focus_scope`는 창 전체의 순번을 이동하며 영역 경계를 받지 않는다.
GPUI의 `tab_group`을 조합해도 영역 밖으로 이동한다. 두 방향 모두 창 없는 시험으로 재현했다.

지시서 매니저 결정 1은 키트 변경과 셸 안의 키트 모방을 금지하고, 필요한 기능이 없으면
보고서로 요청하도록 한다. `AGENTS.md` 7절의 범위 밖 변경 필요 시 중단 원칙에 따라
셸에 별도의 Tab 순회 부품을 만들지 않았다. 키트의 현재 동작이 T054 계약 위반이라는
주장은 아니다. T055가 필요로 하는 계약이 현재 표면에 없다는 요청이다.

중간 커밋에는 다음만 있다.

- `crates/hbstudio/tests/region_focus.rs`: 영역 둘과 버튼 네 개로 기준 12를 검증하는 시험 두 개.
- `crates/hbstudio/Cargo.toml`, `Cargo.lock`: 허용된 `hbs_ui` 의존 연결 한 줄씩.
- `crates/hbstudio/NOTICE.md`: 시험 API 사용의 출처 고지.

`hbs_shell` 제품 구현과 접점 4 문서는 아직 만들지 않았다. 기존 앱의 조립 코드도 그대로다.
이 커밋은 병합 가능한 완료본이 아니라 차단 근거를 보존한 중간 커밋이다.
작업 트리는 커밋 뒤 깨끗하다. 실제 앱을 띄우거나 데스크톱 입력·화면 읽기를 수행하지 않았다.

## 수용 기준별 근거

| 기준 | 결과 | 근거 |
|---|---|---|
| 1~11 | 미구현 | 접점 3의 부족을 확인한 뒤 제품 구현 중단. `hbs_shell` 패키지가 없어 요청된 `cargo tree --locked -p hbs_shell -e normal --depth 1`도 실행하지 않음 |
| 12 | 미충족, 재현됨 | 아래 두 시험에서 영역 내부 일반 이동은 성공하지만 경계 순환이 실패 |
| 13~14 | 미구현 | 상태 값과 등록 접점 미제안. 재현용 영역은 제품의 패널 등록 증명이 아님 |
| 15 | 기존 종료 계약만 확인 | T049의 두 시험 통과. 셸 조립과 모양 값 전달은 미구현 |
| 16 | 미구현 | `docs/interfaces/hbs_shell.md` 미작성. 미완성 표면을 확정 제안처럼 내놓지 않음 |
| 17 | 후속 점검표 있음 | 아래 사용자 확인 필요 점검표. 현재는 셸 미구현이라 수행 대기 |
| 18 | 기록함 | 아래 시험 수·시간과 출처 |
| 19 | FAIL | 최종 gate는 두 재현 시험 실패로 tests 단계 종료. 변경한 네 경로는 모두 허용 범위 |

재현 결과(배열 인덱스 0=A1, 1=A2, 2=B1, 3=B2):

| 시험 | 먼저 확인한 동작 | 요구된 경계 동작 | 실제 |
|---|---|---|---|
| `tab_wraps_inside_the_current_region` | A1 → A2 성공 | A2 → A1 | A2 → B1 |
| `shift_tab_wraps_inside_the_current_region` | A2 → A1 성공 | A1 → A2 | A1 → B2 |

키트의 문서대로 창을 `focus_scope`로 한 번 감쌌고, 각 영역은 GPUI `tab_group`으로
묶었다. 영역 컨테이너는 tab stop에서 제외했다. 각 시험은 `simulate_keystrokes` 이후
실제 `FocusHandle::is_focused`를 조사한다. 기대값을 현재의 영역 이탈 동작으로 바꾸거나
`#[ignore]`로 숨기지 않았다. 입력·그리기는 전부 GPUI TestPlatform 안에서만 이루어진다.

## 설계 결정과 이유

1. 현재 표면을 먼저 확인했다. `docs/interfaces/hbs_ui.md:125~126`은 창 내용에 한 번
   적용하는 scope와 창 전체 순번을 명시한다. `crates/hbs_ui/src/focus.rs:14~35`는
   `Window::focus_prev/next`를 호출하며 범위나 자식 집합을 전달하지 않는다.
   같은 파일의 `restore_hidden_focus`는 숨기는 하위 트리의 복귀용이고 Tab 경계 정책이 아니다.
2. GPUI의 기존 그룹 기능으로 해결되는지 확인했다. 고정 커밋의
   `crates/gpui/src/elements/div.rs:839~850`에서 `tab_group`은 순번 경로의 그룹이며,
   `crates/gpui/src/tab_stop.rs:119~194`의 다음/이전 이동은 전체 순서를 순회한다.
   실제 조합 시험도 양 방향 영역 이탈을 보인다.
3. 셸에서 Tab 사건을 다시 처리하고 자식 포커스 순서를 직접 유지하는 방안은
   키트의 포커스 처리 역할을 중복하는 것으로 판단했다. 영역별로 `focus_scope`를
   중첩하는 것도 공개 계약의 “창에 한 번”과 맞지 않고 순회 범위를 제한하지 않는다.
   따라서 이 방안을 임의로 도입하지 않고 매니저 결정 1에 따른 접점 변경 요청을 낸다.
4. 등록될 패널의 내부 컨트롤과 탭 넘김 버튼까지 다뤄야 하므로, 셸이 아는 버튼 몇 개만
   수동 순환하는 시험 전용 해결은 NFR-3을 충족시키지 못한다.
5. 이 차단은 디버거 예약 키나 영역 간 이동 키의 선택과 무관하다. 예약 키를 쓰는
   우회나 키맵 설정을 추가하지 않았다.

## gate 출력

명령은 두 번 모두 다음과 같다. 각 호출 전에 자기 worktree에서 `ops/env.ps1`을 실행했고
Rust 1.98.1 MSVC를 확인했다. cargo는 동시에 실행하지 않았다. gate 자체의 `-j 4`를 사용했다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T055-shell\brief.md
```

| 호출 | 전체 벽시계 시간 | 결과 |
|---|---:|---|
| 첫 gate | 9.0959192초 | 새 시험의 borrow 오류 E0502로 clippy 단계 실패. 포커스 handle을 먼저 clone하도록 수정 |
| 두 번째 gate | 122.7642477초 | format·clippy 통과. tests에서 기준 12의 두 assertion 실패 |

두 번째 gate의 완료된 시험 요약 65개를 합하면 565 통과, 2 실패, 무시 0이다.
각 test result가 출력한 시간 합계는 84.35초다(컴파일과 gate 검사 시간 제외).
새 재현 시험은 2개, 0.01초, 둘 다 실패다. 기존 `hbs_ui` 28개는 0.06초에 통과했고
gallery 1개도 통과했다. 기존 `hbstudio` 창 종료 시험 2개는 0.00초로 통과했다.
실패로 cargo test가 종료되어 이후 문서 시험 및 gate의 dependencies·paths 단계는
실행되지 않았다. 전체 gate PASS로 간주하지 않는다.

첫 gate 실패 부분:

```text
error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
  --> crates\hbstudio\tests\region_focus.rs:87:28
   |
87 |     cx.update(|window, cx| window.focus(&view.read(cx).buttons[0], cx));
   |                            ^^^^^^^-----^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^
   |                            |      |                |
   |                            |      |                immutable borrow occurs here
   |                            |      immutable borrow later used by call
   |                            mutable borrow occurs here

error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
   --> crates\hbstudio\tests\region_focus.rs:106:28
    |
106 |     cx.update(|window, cx| window.focus(&view.read(cx).buttons[1], cx));
    |                            ^^^^^^^-----^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^
    |                            |      |                |
    |                            |      |                immutable borrow occurs here
    |                            |      immutable borrow later used by call
    |                            mutable borrow occurs here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `hbstudio` (test "region_focus") due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 gate의 마지막 요약부와 실패 부분:

```text
     Running unittests src\main.rs (target\debug\deps\hbstudio-b8840e8902bf5b32.exe)

running 2 tests
test tests::opens_one_named_empty_window_and_requests_quit_after_close ... ok
test tests::closing_a_window_keeps_the_app_running_while_another_is_open ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\region_focus.rs (target\debug\deps\region_focus-2d5d20b7fa8d1d78.exe)

running 2 tests
test shift_tab_wraps_inside_the_current_region ... FAILED
test tab_wraps_inside_the_current_region ... FAILED

failures:

---- shift_tab_wraps_inside_the_current_region stdout ----

thread 'shift_tab_wraps_inside_the_current_region' (58880) panicked at crates\hbstudio\tests\region_focus.rs:118:5:
assertion `left == right` failed: T055 #12: A1 -> A2; Shift+Tab must not enter region B
  left: Some(3)
 right: Some(1)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tab_wraps_inside_the_current_region stdout ----

thread 'tab_wraps_inside_the_current_region' (74140) panicked at crates\hbstudio\tests\region_focus.rs:96:5:
assertion `left == right` failed: T055 #12: A2 -> A1; Tab must not enter region B
  left: Some(2)
 right: Some(0)


failures:
    shift_tab_wraps_inside_the_current_region
    tab_wraps_inside_the_current_region

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p hbstudio --test region_focus`
[gate] FAIL [tests]: cargo failed (exit 101)
```

전체 로그는 자기 worktree의 `target/t055-gate-first.log`, `target/t055-gate-second.log`에 있다.
`git diff --cached --check`는 통과했다. 변경한 Rust·매니페스트·lock에 CR 바이트가 없다.

## 접점

접점 4 제안은 없음. 접점 3의 확장이 먼저 필요하다.
상대 담당자가 재현할 자료는 `crates/hbstudio/tests/region_focus.rs`다.
필요한 보장은 아래 “매니저에게 요청”에 적었다. 새 타입 이름이나 시그니처는 강제하지 않는다.

## 지시서와 다른 점, 남은 것

- 셸 제품 구현·상태 값·패널 등록·키맵·접점 문서를 완료하지 못했다.
- 지시서의 키트 변경 금지와 중복 구현 금지에 따라 중단했다. 허용되지 않은 경로는 수정하지 않았다.
- 기존 앱은 T049의 빈 창 상태다. 재현 fixture는 제품용 자리표시 뷰 모듈이 아니다.
- 기준 12는 유효한 요구로 유지한다. 창 전체 Tab 순회로 요구를 완화하지 않았다.

### 사용자 확인 필요 점검표

아래는 셸 구현 완료 후의 점검표다. 이번 회차는 모두 **수행 대기**이며 지금의 빈 창으로
셸 수용 여부를 확인할 수 없다. release 빌드와 실제 앱 실행도 이번 회차에는 하지 않았다.
완성본의 실행 명령은 worktree 기준 `& .\target\release\hbstudio.exe`다.

| 항목 | 상태 |
|---|---|
| 제목 표시줄 끌기, 두 번 클릭 최대화·복원 | 사용자 확인 필요 / 구현 후 |
| 최대화 버튼의 스냅 레이아웃 | 사용자 확인 필요 / 구현 후 |
| 네 변·모서리 크기 조절과 최대화 때 잘림 | 사용자 확인 필요 / 구현 후 |
| 최소화·최대화·닫기 버튼 셋, 마지막 창 닫기 종료 | 사용자 확인 필요 / 구현 후 |
| Alt+Space 시스템 메뉴 | 사용자 확인 필요 / 구현 후 |
| 좁은 창과 12·16·24 글꼴의 모양·가독성 | 사용자 확인 필요 / 구현 후 |
| 상태 표시줄의 좁은 폭과 키보드로 이동한 항목의 노출 | 사용자 확인 필요 / 구현 후 |
| 첫 화면 깜빡임 | 사용자 확인 필요 / 구현 후 |
| 높은 DPI와 배율이 다른 화면으로 옮길 때의 모양 | 사용자 확인 필요 / 구현 후 |

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 `hbstudio -> hbs_ui` 일반 의존 하나를 추가했다. lock 변화도 해당 연결 한 줄뿐이다.
  새 외부 패키지나 버전 변경은 없다. `hbs_shell` 의존은 아직 추가하지 않았다.
- 시험 API 사용은 저장소의 `crates/hbs_ui/src/tests.rs`와 GPUI의
  `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/elements/div.rs`를 참고했다.
  upstream은 `https://github.com/zed-industries/zed`, 고정 커밋
  `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0이다.
  시험 머리 주석과 `crates/hbstudio/NOTICE.md`에 고지했고 기존 `LICENSE-GPUI-APACHE`를 사용한다.
- 두 영역 fixture와 경계 assertion은 직접 작성했다. T009 스파이크 소스를 옮기지 않았다.
  스파이크 보고서·리뷰·점검표는 필독 자료로 읽었다. GPL 크레이트 소스를 열거나 옮기지 않았다.

## "연동 미검증"으로 둔 가정

없음. 외부 도구의 동작이나 장비 의미를 추가하지 않았다.

## 매니저에게 요청

접점 3 담당에게 **영역 범위 안의 포커스 순환**을 별도 작업으로 요청해 달라.
필요한 보장은 다음과 같다.

- 부모가 정한 영역에서 Tab/Shift+Tab이 보이는 자식 컨트롤 사이를 순환하고 형제 영역으로 나가지 않는다.
- 동적으로 생기거나 사라지는 자식과 탭 넘김 버튼을 처리한다. 셸이 모든 패널 내부 handle 목록을 복제하지 않아도 된다.
- 영역 사이 이동은 셸이 별도 키로 정할 수 있고, 숨기는 영역의 복귀는 기존 `restore_hidden_focus`와 조합할 수 있다.
- 떠 있는 메뉴의 기존 Tab·Escape 처리와 포커스 복귀를 유지한다.

질문: 위 접점 확장을 먼저 확정하고 T055를 재개할 새 기준 커밋을 지정할 수 있는가?
혹은 셸이 별도의 범위 내 Tab 처리기를 소유하도록 경계를 바꾸려는 의도라면,
매니저 결정 1 및 `interfaces.md` 4.3의 입력 처리 집중 규칙과의 관계를 수정 전달로 명시해 달라.
후자는 현재 지시서에서 임의로 허용된 것으로 해석하지 않았다.

## 사용자 지시

> [dev-a] T055 r1: D:\hbstudio-wt\coord\tasks\T055-shell\brief.md를 읽고 수행

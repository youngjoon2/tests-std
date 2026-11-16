# T004 r2 보고
- Instruction-Rev: 5
- task: T004-ime-input | round: 2 | status: done
- branch: task/T004-ime-input | commit: 83c7f252988538014955ff788bc7954438a1b53b | gate: PASS
- base: 5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76

## 변경 요약

F2를 해결했다. `spikes/ime/src/input_tests.rs`에 native RESULTSTR가 오지 않은 상태에서
Tab과 다른 입력창 클릭으로 포커스를 옮기는 GPUI TestPlatform 시험 2개를 추가했다.
기존 native 결과 수신 시험과 포커스 이동 검증 helper를 공유하고, 마우스 사건 전달도 공통 helper로 묶었다.
제품 동작 코드는 변경하지 않았다.

최종 빌드와 시험 25개가 통과했다. `finish_focus`의 `self.buffer.unmark()` 한 줄만 임시로
제거하면 기존 23개는 통과하고 새 2개는 실패함을 확인한 뒤, 원본 바이트를 복원했다.
이번 gate PASS는 r2의 F2와 지정 검증 범위에 대한 판정이다. 실제 Windows IME 동작이나
메모장과의 일치가 확인되었다는 뜻은 아니다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| F2 / 수용 기준 3: 조합 중 포커스 이동에서 확정 값 누락·중복 방지 | `tab_focus_transfer_without_native_result_commits_preedit`, `mouse_focus_transfer_without_native_result_commits_preedit`. A에 ㅎ→하→한 조합 callback, 실제 가상 Tab 또는 B MouseDown dispatch, 입력 불가 paint, native 결과 없이 다음 프레임 callback 실행. A 표시·확정 값 모두 `한`, 조합 없음, 확정/조합 라벨, 커서, pending 상태 해제, A→B 포커스와 B의 빈 값·조합 없음까지 검사 |
| TS-1: 동작이 깨지면 시험 실패 | `finish_focus`의 local unmark 한 줄을 제거한 변이검증에서 새 시험 2개가 확정 값 `""` / 기대 `"한"`으로 실패. 아래 실제 실패 출력 수록 |
| 기존 native 결과 수신 경로 보존 | 기존 Tab·마우스 시험 2개는 disabled paint와 다음 프레임 사이에 RESULTSTR를 넣는 순서를 계속 검증 |
| r2 지정 검증 | Rust 1.98.1 MSVC 환경에서 `cargo build --locked`, `cargo test --locked` 통과. fmt 및 all-targets clippy도 통과 |

그 밖의 수용 기준은 이번 수정 대상이 아니다. 실제 입력기·화면·글꼴·정상 종료는 기존 점검표에 따른 사용자 확인 필요다.

## 설계 결정과 이유

시험은 모델의 `unmark`나 `finish_focus`를 직접 호출하지 않는다.
실제 리스너가 포커스 이동을 요청하고 `TextElement::paint`가 예약한 callback을
`simulate_next_frame`으로 실행한다. 결과 미수신 경우에는 replace/unmark callback도 넣지 않는다.

포커스 이동 후 추가 draw를 하기 전에 상태를 검사한다. 다음 draw에서 전달되는
`on_blur → commit_local`이 `finish_focus`의 확정 누락을 가릴 수 있기 때문이다.
화면이 사용하는 확정 값·조합 라벨도 검사하여, 조합 표시가 남는 실패를 함께 검출한다.
각 입력 경로와 native 결과 유무를 별도 시험으로 두어 실패한 순서가 시험명으로 드러나게 했다.

## gate 출력

독립 워크스페이스이므로 main gate 대신 fix-r2.md에 지정된 명령으로 검증했다.
worktree 루트에서 다음 순서로 재현한다.

```powershell
. .\ops\env.ps1
Set-Location spikes\ime
cargo build --locked
cargo test --locked
cargo fmt --check -- --config newline_style=Unix
cargo clippy --locked --all-targets -- -D warnings
```

최종 소스 검증의 출력 마지막 부분:

```text
> cargo build --locked
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\ime)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.37s
> cargo test --locked
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\ime)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.54s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
> cargo fmt --check -- --config newline_style=Unix
(no output, exit 0)
> cargo clippy --locked --all-targets -- -D warnings
    Checking hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\ime)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.35s
> git diff --cached --check
(no output, exit 0)
```

변이검증: `src/input.rs`의 `finish_focus`에서 `self.buffer.unmark()` 한 줄만 제거하고
`cargo test --locked`를 실행했다. 의도한 결함 주입의 실제 실패 부분:

```text
---- input::tests::mouse_focus_transfer_without_native_result_commits_preedit stdout ----

thread 'input::tests::mouse_focus_transfer_without_native_result_commits_preedit' (78932) panicked at src\input_tests.rs:127:13:
assertion `left == right` failed
  left: ""
 right: "한"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- input::tests::tab_focus_transfer_without_native_result_commits_preedit stdout ----

thread 'input::tests::tab_focus_transfer_without_native_result_commits_preedit' (73028) panicked at src\input_tests.rs:127:13:
assertion `left == right` failed
  left: ""
 right: "한"


failures:
    input::tests::mouse_focus_transfer_without_native_result_commits_preedit
    input::tests::tab_focus_transfer_without_native_result_commits_preedit

test result: FAILED. 23 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

error: test failed, to rerun pass `--bin hbstudio-ime-spike`
mutation_exit_code=101; production source restored
```

변이검증 뒤 production 파일은 원본 바이트로 복원했고, 위 최종 검증을 실행했다.
변경 파일은 시험 파일 하나이며 LF를 확인했다. r1 커밋 위에 새 커밋을 추가했고 작업 트리는 깨끗하다.

## 접점

없음.

## 지시서와 다른 점, 남은 것

지시서와 다른 점 없음. 실행 파일을 띄우지 않았고, 화면·창 조회, 스크린샷, 데스크톱 입력 합성을 하지 않았다.
T007 생성물은 변경에 포함하지 않았다.

창 비활성 후 늦게 오는 확정 결과의 중복 반례는 수정 전달에서 보류한 대로 남겨 두었다.
실제 입력기 동작은 사용자 확인 필요이며, 이번 시험 통과로 해당 반례가 해결되었다고 주장하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·feature·lock 변경 없음. 새 외부 코드 도입 없음.
수정 파일의 기존 GPUI 시험 scaffolding 출처는 파일 머리와 NOTICE에 유지되어 있다:
`https://github.com/zed-industries/zed`, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`,
`crates/gpui/src/window.rs`, Apache-2.0. 추가한 사건 순서와 assertion은 이 스파이크 요구를 위해 작성했다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관한 작업이다. 실제 IME의 미확인 범위는 위에 별도로 적었다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T004 r2: D:\hbstudio-wt\coord\tasks\T004-ime-input\fix-r2.md를 읽고 수행

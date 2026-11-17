# T056 r2 리뷰
- task: T056-test-supervisor-output | round: 2 | reviewed_commit: 1105f29dbcfd6e361ba9c78d149c8aaa89845311
- main_at_review: d9a11143013e6e683b0fd412a148f39586260e1b | merge_tree: b3ea8344d15bed41d25365b7779d5c44d1a2b0ba
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- main d9a1114에 detached로 서서 1105f29를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 b3ea8344d15bed41d25365b7779d5c44d1a2b0ba다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(12:42:56~12:44:33, 백업·복원 권한이 꺼진 맥락). PASS다. 시험 결과 줄 506개가 모두 ok, 합계 506 passed, FAILED 0이다.
- 판정 직전에도 main은 d9a1114 그대로였다.
- r1(5c2e538)에서 r2로 바뀐 파일은 `crates/hbs_rpc/tests/support/bounded_tests.rs` 하나다(59줄 더함, 22줄 뺌). 기준 main부터 쌓인 경로는 r1과 같은 셋이다. 제품 소스, 매니페스트, lock은 바뀌지 않았다.
- 수정 전달의 범위대로 r1에서 확인한 나머지(재현 시험, 고치기 전 감독, 두 실행 맥락, 중계의 범위)는 다시 하지 않았다. 바뀐 파일만 읽었다.

### F1: 리뷰어가 M1을 다시 걸었을 때

- **변이.** r1의 M1과 같다. `bounded.rs:263`의 `return block_on_with_diagnostics(future, std::io::stderr().lock());`를 기준 커밋의 `eprintln!("waiting at {} for {}", …)` 세 줄로 바꾸고 `futures::executor::block_on(future)`로 넘어가게 했다.
- **명령.** `cargo test --locked -j 4 --no-fail-fast -p hbs_rpc --test transport support::bounded_tests`
- **결과.** 잡혔다. `closed_diagnostics_preserve_values_panics_and_fixture_drop` 하나가 FAILED(6 ok, 1 FAILED, exit 101)였다.
  - 기록에는 자식의 `closed-stderr worker: panicked at …\std\src\io\stdio.rs:1166:9:`와 `failed printing to stderr: … (os error 232)`가 남았다.
  - 그 뒤 `diagnostics changed the future value` 단정이 실패했다.
- 끝난 뒤 원래 바이트로 되돌렸고, `git status --porcelain`은 비어 있다.

### 보강한 시험이 실제 경로를 타는가

`closed_diagnostics_preserve_values_panics_and_fixture_drop`을 처음부터 끝까지 읽었다.

- **들어가는 길.** 이제 `bounded::supervise`로 감독 아래에서 돈다. 작업자(인자에 `T040-bounded-test-worker`)는 같은 시험 실행 파일을 자식으로 띄운다.
  - 자식의 인자는 작업자 자신의 인자 전부(`--exact <이 시험>`, `--nocapture`, 작업자 표식)에 `--skip T056-closed-stderr-worker`를 더한 것이다.
  - 자식의 stderr는 읽는 쪽을 이미 닫은 실제 파이프다. 그래서 자식 안의 `bounded::block_on`은 작업자 분기를 타고 실제 `std::io::stderr()`에 쓴다.
- **fixture 확인.** 자식은 먼저 `io::stderr().write_all(b"probe")`가 `BrokenPipe`인지 단정한다.
- **단정.**
  - `block_on`의 반환값 17
  - 원래 future의 panic 문구
  - 정상 Drop과 되감기 중 Drop의 `(되감기 여부, 값 42)`가 `[(false, true), (true, true)]`
- **이중 panic 방지.** Drop 안에서 `catch_unwind`로 결과를 모으므로, 회귀가 있어도 일부러 이중 panic을 만들지 않는다. M1에서도 자식은 보통의 실패(101)로 끝났다.
- **부모의 확인.** 부모 작업자는 자식의 성공 종료와, 자식 폴더의 `worker-entered`가 이 시험의 이름인지를 확인한다. 이 단정 때문에 자식이 시험을 하나도 돌리지 않고 0으로 끝나도 통과하지 않는다.
- **panic hook.** 자식만 바꾼다. 문구를 닫히지 않은 stdout으로 보내므로, 실패의 원문이 중계의 꼬리에 남는다(위 M1 기록).

### 새 자식 프로세스가 감독의 트리 안에서 돌고 끝나는가

- **탐침.** 자식 쪽 분기의 첫 줄(`// Only this isolated child changes its hook` 앞)에 `bounded::block_on(std::future::pending::<()>())`를 넣어 자식이 끝나지 않게 했다. 그리고 `-p hbs_rpc --test transport support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop -- --exact`를 돌렸다.
- **관측.** 도는 동안 review worktree `target` 아래의 실행 파일인 프로세스만 `Win32_Process`의 실행 파일 경로 조건(WQL)으로 조회했다. 부모 사슬은 다음과 같았다. 넷 모두 같은 시험 실행 파일이다.
  - 감독 시험 프로세스
  - → 중계(명령줄에 `T056-output-relay`)
  - → 작업자(`T040-bounded-test-worker`)
  - → 새 자식(`T056-closed-stderr-worker`)
- **결과.**
  - 30.05초에 `Err("deadline exceeded")`로 실패했다. 기록에 `transport end: Some(StdoutClosed)`가 남았다.
  - 끝난 뒤 남은 프로세스는 0개였다.
  - 작업자의 `wait()`는 시험 안에서 상한이 없지만, 케이스 30초와 Job 회수가 넷을 함께 끝냈다.
- 끝난 뒤 원래 바이트로 되돌렸고, `git status --porcelain`은 비어 있다.

### 상한과 폴더 규칙

- **상한.** `CASE_LIMIT` 30초와 `REAP_LIMIT` 10초는 바뀌지 않았다(r2는 `bounded.rs`를 고치지 않았다). 새 자식도 그 안이다(위 탐침).
- **폴더.** 자식의 작업 폴더는 `bounded::directory("closed-stderr")`다(`bounded.rs:250-258`).
  - 작업자의 현재 폴더, 곧 감독이 배타적으로 만든 케이스 폴더 아래에 `create_dir`로 새로 만든다.
  - 자식의 `worker-entered`도 그 안에 `create_new`로 쓴다. 케이스 폴더의 `worker-entered`와 겹치지 않는다.
  - 성공하면 케이스 폴더째 지워진다(기존 코드).
- **실패한 케이스의 폴더.** M1과 무응답 탐침이 남긴 케이스 폴더는 실패한 시험의 것이라 TS-12대로 남는다. 다른 폴더는 건드리지 않았다.

## 수용 기준 대조

r1에서 확인된 기준(1, 2, 4, 5, 6)은 바뀐 것이 없다. gate가 다시 통과했다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 3 닫힌 출력과 Drop | 확인됨 | 작업자가 실제로 쓰는 `block_on`이 닫힌 실제 stderr에서 값, 원래 panic, 두 Drop을 보존한다. M1에서 실패한다 |
| 5 상한·폴더·이름 확인 | 확인됨 | 새 자식도 케이스 상한과 Job 안이다. 폴더는 케이스 폴더 아래이고, 이름 확인이 더해졌다 |
| 6 범위·gate | 확인됨 | r2의 변경은 시험 파일 하나다. gate PASS |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r1 F1 [주요] 작업자가 실제로 쓰는 진단 경로(`block_on`)가 수용 기준 3의 시험에 들어가지 않음 | 해결 | 위 "F1: 리뷰어가 M1을 다시 걸었을 때" |

## 지시서의 문제

없음(r1의 1은 보고서에서 바로잡혔다).

## 관찰(결함 아님)

1. r1의 관찰 2(꼬리의 순서)와 3(stderr 잠금을 놓는 시점)은 수정 전달대로 이번에 다루지 않았다. 시험의 결과에는 영향이 없다.

## 확인하지 못한 것과 이유

- 이중 panic의 중단 경로: 일부러 일으키지 않았다.
- 두 번째 맥락(백업 권한이 켜진 실행): 이번 회차는 파일을 다루는 코드를 바꾸지 않아 다시 돌리지 않았다. r1에서 같은 결과를 확인했다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다(12:42:56~12:44:33). 시험 병합 트리는 b3ea8344, `-ChangeBase d9a11143013e6e683b0fd412a148f39586260e1b`다. 시험 줄은 줄였다(시험 결과 줄 506개 모두 ok, 합계 506 passed, FAILED 0):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md; change-base=d9a11143013e6e683b0fd412a148f39586260e1b
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

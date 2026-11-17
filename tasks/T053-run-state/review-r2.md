# T053 r2 리뷰
- task: T053-run-state | round: 2 | reviewed_commit: 09b50b6c3478a1a53cfc266d3235b85c6ee63e9c
- main_at_review: 9410c8aca12e9063ba0749fb0d9128e331725e41 | merge_tree: 95fcae6195020158bb8062a4c1a1c61d14e6d0d0
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

이 작업의 첫 리뷰다. r1은 지시서가 수정 가능 경로에 `Cargo.lock`을 빠뜨려 gate의 경로 검사만 실패했다. 코드는 r1과 같은 커밋이다. 구현 설명은 `report-r1.md`에 있다.

## 수행한 검증

### 시험 병합과 gate

- main 9410c8a에 detached로 서서 09b50b6을 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 95fcae6195020158bb8062a4c1a1c61d14e6d0d0다.
- main의 gate 사본을 `brief-v2.md`로 돌렸다(PowerShell 도구 직접, 14:14:29~14:16:11). PASS다. 시험 결과 줄 621개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 12개이고 모두 수정 가능 경로 안이다: `hbs_project`의 매니페스트, `src/lib.rs`, 새 `src/run/` 여섯 파일, 시험 둘, 설명 문서, lock.
  - lock은 `hbs_project` 항목에 `futures`, `hbs_hilbench`, `hbs_rpc`, `serde_json` 네 이름이 더해진 것뿐이다.
  - 매니페스트는 지시서의 승인된 의존과 같다. 일반 의존은 `futures =0.3.34`(`std`·`async-await`)와 `serde_json =1.0.154`(`preserve_order`·`raw_value`)이고, dev 의존에 `executor`를 더했다. 대역과 gpui 의존은 없다.
- **두 번째 맥락.** Git Bash → `powershell.exe`(백업·복원 권한 "사용")에서 `cargo test --locked -j 4 --no-fail-fast -p hbs_project`를 돌렸다. 60개 모두 통과해 직접 실행과 같다. 상태 파일을 쓰고 지우는 코드가 있어서 돌렸다. 끝난 뒤 `target\t038-files-*`는 0개였다.
- **스레드·타이머·환경 변수.** `src/run`에서 `thread::spawn`, `sleep`, `Instant::now`, `SystemTime`, `std::env`, `Command::new`, 대역 이름을 찾았다. 제품 코드에는 하나도 없다. 시험 모듈 안의 `env!("CARGO_MANIFEST_DIR")`(시험 폴더)와 시험 guard의 `thread::panicking`만 나온다.

### 매니저가 짚은 결정

| 결정 | 코드에서 확인한 것 | 변이 |
|---|---|---|
| 3 상태 파일을 못 읽으면 닫힌 쪽 | `open`이 열기 실패와 해석 실패를 모두 `storage_error`에 둔다(원문 바이트 포함). `storage_ready()`가 `start_availability`, `connect`, `persist`를 모두 막으므로 새 실행도 쓰기도 없다. 손상된 파일은 덮지 않는다 | R1(저장 오류 무시): 잡힘 2개 |
| 4 terminal 전 새 실행 차단 | `blocks_start = retained && !terminal_observed()`. 결과 불명(job_id 없음)과 찾지 못함도 사용자가 지울 때까지 막는다. 상태 파일과 모델은 작업 폴더마다라 다른 폴더는 막지 않는다 | R3a(막지 않음): 잡힘 10개. R3b(terminal 뒤에도 막음): 잡힘 2개 |
| 5 재연결은 사용자 동작으로만 | `poll_job`·`query_due`는 연결된 세션에서만 참이다. 끊긴 뒤 스스로 연결하는 길이 없다. 다시 연 기록은 `Observation::Stopped`이고, `reconnect`가 같은 job_id로 조회 하나를 보낸다(시작 없음) | R4(복원한 job을 Watching으로): 잡힘 3개 |
| 7 사건을 늘 비움, 끊김의 표시 | `EventDriver`는 응답이나 UI와 무관하게 스트림을 끝까지 읽는다(poll마다 64개, 이력 16개와 버린 수). `Ended`는 `Disconnected(Transport)`이고, `Ended` 없는 스트림 끝(`QueueFull` 포함)은 마지막 Fault를 담은 `Disconnected(StreamEnded)`, 드라이버를 놓으면 `DriverDropped`다. job 상태와 기록은 바뀌지 않는다 | R5(스트림 끝을 끊김으로 안 봄): 잡힘 3개. R6(`Ended`를 끊김으로 안 봄): 잡힘 2개 |
| 9 T051 F1 AclGuard | guard가 실패를 값으로 받는다. 되감기 중이면 stderr에 적고(쓰기 실패도 무시) 원래 panic을 남긴다. 정상 drop이면 panic한다. `run_script`의 unwrap·assert도 `try_run_script`의 오류 값이 되었다. 새 시험이 두 경우를 주입해 확인한다 | 시험 자체가 변이를 주입한다 |

그 밖의 변이:
- R8(조회 간격 없음): 잡힘 2개(주입 시각 0/999/1000ms 시험).
- R7(관찰 중이 아닐 때도 조회): 살아남음. 관찰을 멈추거나 "찾지 못함"이 되면 관찰 대상 id나 다음 조회 시각이 함께 비워지므로, 이 조건은 나머지 조건과 겹친다. 관찰되는 동작이 바뀌지 않는 변이다.

변이는 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_project`로 돌렸다(PowerShell 직접). 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록은 지웠다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1·2 시작 | 확인됨 | mock만, 명시 인자만, 저장 안 됨·바깥 변경·상태 문제에서 송신 0. 세 결과와 송신 수(보고서 표의 시험) |
| 3 결정 4 | 확인됨 | 위 표. R3a·R3b |
| 4·5·6 보관과 해소 | 확인됨 | 다시 열기, 손상·모르는 판·읽기 실패에서 바이트 불변, `forget`이 취소를 보내지 않음. R1·R4 |
| 7~11 관찰과 재연결 | 확인됨 | 주입 시각 1초, 모르는 상태 계속, 멈춤은 취소 아님, 취소 한 번, 재연결은 조회 하나. R8 |
| 12·13 연결 끊김과 사건 비우기 | 확인됨 | 위 표. R5·R6 |
| 14·15 결과와 실행 당시 바이트 | 확인됨 | 요약은 terminal에 한 번이고 판정이 없다. 어긋남을 따로 낸다. 바이트·revision이 편집·저장 뒤에도 그대로다(보고서 표의 시험) |
| 16 문서 | 확인됨 | 9절에 표면·전이·보관·재연결·조회·사건 구동·끊김이 있다. 가정 금지에는 지시서의 다섯과 넷이 더 있다 |
| 17 의존·gate | 확인됨 | 위 |

## 결함

없음.

## 이전 결함의 상태

없음(첫 리뷰).

## 지시서의 문제

없음(r1의 경로 빠짐은 brief-v2로 고쳐졌다).

## 관찰(결함 아님)

1. **R7은 동작이 같은 변이다**(위). 조건 하나를 지워도 바뀌는 것이 없다.
2. **사건 비우기는 호출자가 `EventDriver`를 모델의 수명 내내 돌리는 것에 기댄다.** 문서와 보고서의 "gpui 후속 작업이 이어 받을 것"에 적혀 있다. 화면 연결 작업의 수용 기준으로 옮길 자리다.
3. 상태 파일이 모두 해소되어 지워져도 같은 폴더의 `.lock` 이름은 남는다. 보고서에 적혀 있다.

## 확인하지 못한 것과 이유

- 실제 hilbench: 이 PC에 없다. HC-168·215~224는 연동 미검증이다.
- gpui 연결과 화면: 범위 밖이다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 95fcae61, `-Brief ...\brief-v2.md -ChangeBase 9410c8aca12e9063ba0749fb0d9128e331725e41`다. 시험 줄은 줄였다(621개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T053-run-state\brief-v2.md; change-base=9410c8aca12e9063ba0749fb0d9128e331725e41
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 12 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

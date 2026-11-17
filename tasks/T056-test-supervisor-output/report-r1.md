# T056 r1 보고
- Instruction-Rev: 10
- task: T056-test-supervisor-output | round: 1 | status: done
- branch: task/T056-test-supervisor-output | commit: 5c2e538b366cfaa26a4e7832d52070828e6b0abb | gate: PASS

## 변경 요약

- 시험 지원 파일 세 개만 변경했다: `crates/hbs_rpc/tests/support/bounded.rs`, `bounded_tests.rs`, 새 `worker_output.rs`.
- 감독의 OwnedTree 안에서 시험 전용 중계 프로세스가 실제 libtest 작업자를 실행한다. 작업자의 stdout/stderr는 각각 전용 스레드가 원문 바이트로 계속 비우며, 스트림마다 마지막 64 KiB를 고정 크기 파일에 기록한다. 작업자 출력은 제품 RPC 사건 큐를 통과하지 않는다.
- 감독은 작업자 종료까지 사건을 소비하지 않아도 된다. 중계 프로세스는 작업자의 종료 코드를 전달하며, 감독은 기존 진입 이름 확인과 트리 회수가 모두 성공해야 케이스 폴더를 삭제한다.
- `block_on`의 진단 쓰기는 `Write` 오류를 무시하고 원래 future를 실행한다. stderr 잠금은 future 실행 전에 해제한다. 전송 종료 원인은 출력 꼬리와 별도로 실패 메시지에 기록한다.
- 기존 시험의 본문·기대값, 제품 소스, 매니페스트, lock, 문서를 변경하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 늦은 감독과 다량 출력에도 실제 결과 보존 | `support::bounded_tests::slow_supervisor_preserves_success_and_failure_after_output_burst`. 감독은 작업자 종료까지 사건을 전혀 소비하지 않는다. 작업자는 stdout/stderr에 각각 128 KiB와 끝 표식을 쓴다. 성공은 성공하고, 의도한 실패는 종료 코드 101·원래 단정 문구·양쪽 끝 표식이 감독 메시지에 남는다. 실패 케이스의 출력 성공 기록은 `[1]`, 진입 기록은 실제 시험 이름과 일치한다. 각 출력 파일 크기는 헤더 포함 65,544바이트다. |
| 2 같은 재현이 이전 감독에서 실패 | 아래의 이전 코드 실험. 기존 `drive`, `supervise`, `run_case`, `block_on`을 기준 커밋의 코드로 복원하고, 늦은 읽기 조건만 주입했다. 같은 회귀 시험이 실패하고 작업자의 출력 쓰기 성공 기록은 `[0]`이었다. 실행 뒤 수정본 바이트를 정확히 복원했다. |
| 3 닫힌 출력과 Drop에서 결과 보존 | `closed_diagnostics_preserve_values_panics_and_fixture_drop`. 실제 `std::io::pipe()`의 읽는 쪽을 닫아 `BrokenPipe`를 먼저 확인한다. 같은 진단 helper를 통한 future 값 17, 원래 future panic 문구, 정상 Drop 및 되감기 중 Drop의 값 42가 모두 보존된다. Drop 시험 내부에는 회귀를 잡는 `catch_unwind`가 있어 구현을 깨뜨려도 의도적인 이중 panic/abort를 만들지 않는다. |
| 4 전송 종료 원인 보존 | `transport_end_reason_survives_a_full_event_batch`. 중계의 제어 stdout에 32줄을 써 실제 `QueueFull`을 만들고, 작업자는 별도의 원래 단정으로 실패한다. 실패 메시지에 원래 단정과 `transport end: Some(Fault(`, `QueueFull`, `event capacity exceeded`가 함께 있음을 단정한다. 종료 이유 누락 변이에서 이 시험은 실패한다. |
| 5 기존 기대와 상한·폴더 규칙 유지 | 전체 gate 506개 PASS. `hbs_rpc`, `hbs_hilbench`, `hbs_hilbench_double`의 기존 시험 포함. 폴더 충돌·동시 예약 시험과 시험 0개 선택 거절 시험도 통과한다. 시작 10초, 케이스 30초, 회수 10초는 그대로이며 아래 무응답 변이에서 30.028초 실패와 프로세스 0개를 확인했다. |
| 6 허용 범위·gate | gate의 경로 검사: 허용된 3개 경로. 제품 소스·매니페스트·lock diff 없음. gate exit 0, 109.3435143초. |

### 이전 감독으로 같은 회귀 시험 실행

명령:

```text
cargo test -p hbs_rpc --test transport -j 4 slow_supervisor_preserves_success_and_failure_after_output_burst -- --test-threads=1
```

기준 `d9a11143013e6e683b0fd412a148f39586260e1b`의 감독 함수들을 임시로 되돌렸다. 유일한 실행 조건 주입은 `run_case`에서 작업자 종료를 기다리는 동안 `drive`를 호출하지 않는 것이다. 이것은 고친 코드와 같은 늦은 읽기 조건을 만들며, 부하·sleep·되풀이 경쟁에 기대지 않는다. 새 진단 helper 등 다른 새 시험이 컴파일되는 데 필요한 정의는 남겼지만 이 재현의 이전 감독 경로에서는 쓰지 않는다.

최종 재현 출력 원문:

```text
OLD_SUPERVISOR_EXIT=101
test support::bounded_tests::slow_supervisor_preserves_success_and_failure_after_output_burst ... FAILED
waiting for test support::bounded_tests::output_burst_worker (all peer replies/events and cleanup), limit=30s, elapsed=35.0162ms: Ok(Ok(Exit { code: Some(101) }))
successful noisy worker must pass: Any { .. }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.13s
error: test failed, to rerun pass `-p hbs_rpc --test transport`
RESTORED_EXACT_BYTES=True
```

이 작업자의 `burst-output-ok` 파일은 `[0]`이었다. 원래는 통과할 작업자가 파이프 쓰기 실패로 101이 된 것이다. 출력 쓰기 실패를 단정하는 시점에는 fixture가 없고, 의도적인 이중 panic/abort는 일으키지 않았다. 출력 성공 기록을 더하기 전의 1차 실행도 같은 시험이 101로 실패했다(0.12초). 최종 소스의 동일 회귀는 gate에서 통과했다.

임시 변경은 `finally`에서 원본 바이트로 복원했다. 복원한 `bounded.rs`와 저장해 둔 수정본의 SHA-256은 모두 `69C098BA648C8AA7307024C03DE45725256828B4ACBDB5A2A8FD136D76285E8F`다. 임시 파일·스크립트·실행 기록은 자기 worktree의 `target/t056`에만 두고 커밋하지 않았다.

### 추가 변이 검증

각 명령은 `cargo test -p hbs_rpc --test transport -j 4 <시험 이름> -- --test-threads=1`이다. 한 번에 cargo 하나만 실행했고 각 변이 후 원래 바이트를 복원했다.

| 임시 변경 | 시험 | 결과 | 명령 시간 / 남은 프로세스 |
|---|---|---|---|
| 진단 쓰기의 오류 무시를 `expect`로 변경 | `closed_diagnostics_preserve_values_panics_and_fixture_drop` | FAIL 101. `T056 mutation diagnostic write failure: Os { code: 232, kind: BrokenPipe, ... }` | 1.937초 / 0 |
| 감독이 읽은 종료 원인을 `None`으로 변경 | `transport_end_reason_survives_a_full_event_batch` | FAIL 101. `transport end: None`을 검출 | 1.758초 / 0 |
| 출력 작업자가 `bounded::block_on(pending())`에서 멈춤 | `support::bounded_tests::output_burst_worker` | FAIL 101. 케이스 30.0282782초에 `deadline exceeded`. 종료 뒤에도 출력 파일에서 `waiting at crates\hbs_rpc\tests\support\bounded_tests.rs:138:5 for ()`가 읽힘 | 31.787초 / 0 |

무응답 변이의 메시지 원문:

```text
waiting for test support::bounded_tests::output_burst_worker (all peer replies/events and cleanup), limit=30s, elapsed=30.0282782s: Err("deadline exceeded")
waiting at crates\hbs_rpc\tests\support\bounded_tests.rs:138:5 for ()
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 29 filtered out; finished in 30.15s
```

### 폴더·프로세스 확인

정상 gate 직전과 직후에 아래 묶음의 재귀 디렉터리 목록 및 모든 파일의 SHA-256을 비교했다. 변이에서 의도적으로 남긴 실패 폴더도 직전 목록에 포함해 보존했다.

| target 하위 묶음 | 재귀 폴더 수 전 → 후 | 파일 수 전 → 후 |
|---|---:|---:|
| rpc-tests | 2280 → 2280 | 2496 → 2496 |
| mcp-tests | 1877 → 1877 | 1863 → 1863 |
| mcp-stdin-tests | 1 → 1 | 0 → 0 |
| inspect-tests | 863 → 863 | 848 → 848 |
| acp-tests | 216 → 216 | 374 → 374 |

비교 결과 `SNAPSHOT_CHANGES=0`: 새로 남은 항목, 사라진 기존 항목, 바뀐 기존 파일 모두 0개다. 대역 패키지의 다섯 시험 폴더 이름 패턴에 맞는 폴더도 gate 뒤 0개였다. 각 변이 뒤 및 최종 gate 뒤 자기 worktree의 `target` 아래 실행 파일인 `Win32_Process`를 경로로 한정해 조회했고, 최종 `REMAINING_PROCESSES=0`이었다. 창 정보는 읽지 않았다. 종료는 감독이 소유한 Job으로만 했다.

## 설계 결정과 이유

1. 기존 접점 10의 OwnedTree 시작·회수 기능을 그대로 사용한다. 중계가 실행되기 전에 이미 Job 소유권이 확정되고, 그 안에서 네이티브 `Command`로 실행하는 작업자가 같은 Job에 속한다. 추가 실행은 시험당 중계 프로세스 하나다. 새 제품 API나 의존성 없이 출력과 프로세스 소유권을 분리하기 위한 비용이다.
2. 실제 작업자 출력은 전용 읽기 스레드 둘이 계속 비운다. 원형 파일에는 8바이트 누적 길이와 최대 64 KiB만 기록한다. 출력량에 비례해 메모리나 파일이 커지지 않고, timeout으로 중계가 끝나도 이미 기록한 진단을 읽을 수 있다. 기록 파일 오류가 생겨도 파이프는 끝까지 비운 뒤 명시적인 캡처 실패를 보고한다. 강제 종료 도중의 마지막 기록을 원자적인 스냅샷이라고 보장하지는 않는다.
3. 중계의 libtest 앞부분 외에는 작업자 stdout/stderr가 감독 RPC에 들어오지 않는다. 중계는 실제 작업자 종료 코드를 전달하고 자체 libtest 결과를 쓰기 전에 종료한다. `worker-entered`는 실제 작업자만 배타적으로 기록한다. 감독의 시험 0개 거절·이름 일치 검증은 그대로다.
4. 전송 종료 이유를 `Connection::end_reason()`으로 별도 보관한다. 큐의 예약된 마지막 오류 사건이 한 poll의 사건 개수 뒤에 있거나, 출력 꼬리가 잘려도 원인이 사라지지 않는다. 소비한 Fault도 종류·operation·detail·발췌를 담는 Display로 기록한다.
5. 진단 쓰기는 결과에 관여하지 않는다. `block_on`의 동일 helper를 닫힌 실제 파이프에 연결해 반환값과 panic, fixture Drop을 검증했다. Drop 안의 회귀 시험은 오류를 검출하면서도 중단 경로를 일부러 만들지 않게 방어했다.
6. 새 환경 변수·설정·fallback 경로·의존성은 없다. 작업자는 현재 시험 실행 파일을 argv로 실행하며 `CREATE_NO_WINDOW`를 명시한다. 케이스의 모든 새 파일은 이미 배타적으로 확보한 자기 폴더에만 둔다.

## gate 출력

실행: PowerShell에서 `. .\ops\env.ps1` 후 다음 명령을 직접 실행했다.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md
```

exit 0, 109.3435143초, 시험 506개 PASS. 실패 부분 없음. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-843691203ea8452584a2e8c56e403de4.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 제품 접점 변경 없이 시험 지원 코드만 변경했다.

## 지시서와 다른 점, 남은 것

요구사항에서 남은 것은 없음. 실제 소스에서 공통 감독을 포함하는 패키지는 `hbs_rpc`, `hbs_hilbench`, `hbs_agent`다. `hbs_hilbench_double`은 기존 자체 감독을 사용한다. 공통 파일 변경은 `hbs_agent` 시험에도 적용되며, 그 패키지 파일을 고치지 않고 전체 gate로 함께 검증했다. 지시서에 명시된 대역 패키지 시험 역시 gate에서 통과했다.

OS 종료 완료 시간에 대한 접점 10의 제한은 그대로다. 이번 무응답 실험에서는 소유 트리 회수가 완료되고 남은 프로세스가 0개였다는 것까지 확인했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 std·futures·hbs_rpc만 사용했고 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench에 관한 새 가정이나 동작 변경이 없다. 실제 hilbench·장비·AI 에이전트를 실행하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T056 r1: D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md를 읽고 수행

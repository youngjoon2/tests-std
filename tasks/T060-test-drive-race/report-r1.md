# T060 r1 보고
- Instruction-Rev: 10
- task: T060-test-drive-race | round: 1 | status: done
- branch: task/T060-test-drive-race | commit: fc67f6b8a3562833475f5d90a096abb64fe26e23 | gate: PASS
- base: d9a11143013e6e683b0fd412a148f39586260e1b

## 변경 요약

- 허용된 시험 파일 세 개만 변경했다: `crates/hbs_hilbench/src/inspect_tests.rs`, `job_tests.rs`, 새 `drive_tests.rs`.
- 공통 구동 본문을 `drive_until`로 모았다. 응답이 준비되면 값을 보관하고, 호출자가 요구한 ping 쓰기 완료 사건까지 수집한 뒤 반환한다. 완료된 응답 future를 다시 poll하지 않는다. 응답만 필요한 기존 `drive` 호출은 사건을 추가로 기다리지 않는다.
- 검사·job 시험의 기존 `ServerRequest { reply: Ok(()), .. }` 단정과 원문·요청·호출 횟수 단정을 그대로 유지했다. 초기화와 앞선 호출의 ping 사건을 각각 수집해 다음 호출의 단정에 섞이지 않게 했다.
- 두 기존 시험에 같은 결정적 재현 도우미를 적용했다. 실제 MCP 사건의 원문과 쓰기 결과를 보관했다가 실제 응답을 관측한 뒤 전달한다. 응답 관측 뒤에도 한 번의 `Pending`/wake 경계를 반드시 거친다. 제품 hook, sleep, 부하 주입, 성공 사건 대체는 없다.
- 사건이 없는 열린 스트림은 기존 감독의 케이스 30초 상한을 받는다. 응답 수신 뒤 기다리는 사건 이름과 지금까지 본 사건을 진단에 남긴다. 사건 없이 스트림이 끝나면 기다리던 사건 이름과 함께 즉시 실패한다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 응답 우선 순서에서도 두 시험의 단정 통과 | `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`, `shared_session_prepares_once_interleaves_features_and_drives_ping` 모두 `response_before_ping`을 거쳐 기존 사건 단정을 통과했다. 단독 패키지 시험 25개 및 전체 gate에서 PASS. |
| 2 같은 재현이 이전 drive에서 실패 | 기준 커밋의 원래 `drive` 본문으로 공통 구동 본문만 임시 교체했다. 두 기존 시험 모두 원래 ping 성공 사건 단정에서 실패했다. 아래 원문과 복원 확인 참조. |
| 3 사건 부재는 상한 안에서 진단 가능한 실패 | 실제 응답을 관측한 이후 사건 전달을 영구 보류하는 변이에서 케이스 30.0268035초에 `deadline exceeded`. 기다리는 `server-ping reply write completion`과 `observed=[]`가 기록됐다. 명령 전체 31.9247587초. 복원 뒤 남은 자기 target 프로세스 0개. |
| 4 다른 단정 조사와 처리 | 아래 조사 표. 반환 사건 목록을 단정하는 곳은 지시서의 두 시험뿐이었다. job 시험의 앞선 inspect 호출도 ping 수집을 완료하게 했다. 나머지 응답 전용 호출의 기대는 바꾸지 않았다. |
| 5 범위·제품 불변·gate | 기준부터 변경된 파일은 위 시험 파일 세 개뿐. 제품 소스, 접점 문서, 매니페스트, lock, 시험 감독에 diff 없음. gate 첫 실행 PASS, 504 passed, 0 failed, 89.6392518초. 커밋 후 작업 트리 깨끗함. |

### 추가 회귀 시험

- `inspect_tests::drive_tests::earlier_ping_is_retained_until_response_ready`: 사건을 먼저 전달하고 응답을 준비시키는 고정 순서에서 사건과 응답 값을 모두 보존한다.
- `inspect_tests::drive_tests::ready_response_waits_for_matching_ping_across_pending`: 응답이 먼저 준비되어도 대기하며, 다른 ID의 ping으로 끝나지 않는다. 정확한 ping이 온 뒤 원래 응답과 두 사건을 돌려준다. 이미 완료된 async future를 다시 poll하면 실패하는 경로도 지난다.
- `inspect_tests::drive_tests::closed_stream_names_the_missing_ping_event`: 필요한 사건 없이 종료된 스트림은 사건 이름을 포함한 실패다.

이 세 시험은 메모리 안의 사건과 직접 poll을 사용한다. 자식 프로세스나 무기한 `block_on` 대기가 없다. 실제 peer를 쓰는 두 기존 시험은 기존 `bounded::supervise("inspect-tests")` 아래에서 돈다.

### 이전 drive 복원 실험

PowerShell에서 직접 실행한 명령:

```text
cargo test --locked -j 4 --no-fail-fast -p hbs_hilbench --lib ping -- --test-threads=1
```

`git show d9a11143013e6e683b0fd412a148f39586260e1b:crates/hbs_hilbench/src/inspect_tests.rs`에서 원래 `drive`의 `futures::pin_mut!(future)`부터 함수 끝까지 가져와 새 공통 함수 `drive_until`의 본문을 교체했다. 새 시험 스트림을 받을 수 있는 함수 시그니처와 호출부는 유지하고, 사용하지 않게 된 `required_ping` 인자에는 `let _ = required_ping;`만 넣었다. 실행 알고리즘은 원래의 응답 우선 poll·Ready 즉시 반환이다. 응답 우선 재현 도우미와 원래 단정은 바꾸지 않았다.

결과 원문 발췌:

```text
OLD_DRIVE_EXIT=101
OLD_DRIVE_SECONDS=2.0535481
test inspect_tests::drive_tests::closed_stream_names_the_missing_ping_event - should panic ... FAILED
test inspect_tests::drive_tests::ready_response_waits_for_matching_ping_across_pending ... FAILED
test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response ... FAILED
test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping ... FAILED

waiting for test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response (all peer replies/events and cleanup), limit=30s, elapsed=90.951ms: Ok(Ok(Exit { code: Some(101) }))
assertion failed: events.iter().any(|e|
        matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))

waiting for test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping (all peer replies/events and cleanup), limit=30s, elapsed=93.1237ms: Ok(Ok(Exit { code: Some(101) }))
assertion failed: events.iter().any(|e|
        matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))

test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.34s
RESTORED_EXACT_BYTES=True
```

`finally`에서 저장한 수정본 바이트를 복원하고 전체 바이트 동일성을 확인했다. 임시 본문은 커밋하지 않았다.

### 사건이 오지 않는 변이

`response_before_ping`의 스트림 poll 첫 지점에 `if response_ready.get() { return Poll::Pending; }`만 임시 주입했다. 실제 응답까지 정상 구동하고 그 뒤 사건만 영구 보류하므로 제품의 응답 부재와 구별된다. 검사 시험 하나를 정확한 이름으로 선택했다.

```text
cargo test --locked -j 4 --no-fail-fast -p hbs_hilbench --lib prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response -- --exact inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response
```

결과 원문 발췌:

```text
MISSING_EVENT_EXIT=101
MISSING_EVENT_SECONDS=31.9247587
waiting for test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response (all peer replies/events and cleanup), limit=30s, elapsed=30.0268035s: Err("deadline exceeded")
drive: response ready; waiting for Some("server-ping reply write completion"); observed=[]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 24 filtered out; finished in 30.10s
RESTORED_EXACT_BYTES=True
```

이 변이도 `finally`에서 원래 바이트로 복원했다. 시험 이름 하나를 정리한 뒤 최종 gate를 실행했다. 실행 기록은 자기 worktree의 `target/t060/`에만 두었다. 의도한 실패 폴더는 진단용으로 남겼다.

### 같은 drive를 쓰는 단정 조사

| 위치 | 조사 결과와 처리 |
|---|---|
| inspect의 `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response` | 반환 사건에서 성공한 서버 요청 답을 찾는 원래 경합. 응답과 해당 ping 사건을 함께 기다리고 응답 우선 재현 적용. 초기화 ping도 먼저 수집. |
| job의 `shared_session_prepares_once_interleaves_features_and_drives_ping` | start의 같은 경합. 앞선 inspect의 뒤늦은 ping이 start 단정을 대신 채울 가능성도 있으므로 prepare·inspect·start·get·cancel의 ping을 요청별로 수집. start에 응답 우선 재현 적용. |
| inspect의 나머지 drive 호출, `Fixture::prepare/finish/Drop` | 반환 응답 또는 종료 결과만 사용한다. 사건 목록의 존재 단정 없음. 응답 전용 drive 유지. |
| job의 나머지 drive 호출 | 응답·기능 가용성·복구 결과를 단정한다. 사건 목록 단정 없음. 별도 `request_seen` 등은 이미 사건 자체를 기다린다. 변경 없음. |
| `summary_tests.rs`의 drive 호출 전부 | 응답의 outcome/원문/호출 횟수만 사용한다. 반환 사건 목록 단정 없음. 파일 변경 없음. |

### 폴더와 프로세스

새 메모리 시험은 파일을 만들지 않고, 두 peer 회귀 시험은 기존 감독의 배타적 케이스 폴더를 사용한다. 폴더 생성·삭제 구현은 변경하지 않았다. 최종 gate 전후 `target/inspect-tests`의 직접 하위 케이스 디렉터리 이름 목록은 858개로 같았고 추가·삭제는 0개였다. 의도한 변이의 실패 폴더도 그 목록에 포함해 보존했다. 기존 파일 내용까지 해시 대조한 검증은 하지 않았다.

```text
CASE_DIRECTORY_CHANGES=0
CASE_DIRECTORIES_BEFORE=858
CASE_DIRECTORIES_AFTER=858
REMAINING_PROCESSES=0
```

프로세스 확인은 `Win32_Process`를 자기 worktree의 target 실행 파일 경로로 제한했다. 창 목록·화면·창 상태는 읽지 않았다. 회수는 기존 감독이 자신의 OwnedTree로 수행했다.

## 설계 결정과 이유

1. 접점 10의 `Receipt`는 해당 쓰기의 완료/실패이고, `McpEvents`는 서버 요청에 답한 뒤 원문과 쓰기 결과를 전달한다. 문서의 공개 표면·MCP 사용 순서·사건 설명에 이 사건을 다른 요청의 응답보다 먼저 전달한다는 보장은 없다. 따라서 제품 코드는 변경하지 않았다.
2. 사건을 먼저 한 번 비우는 방식으로는 아직 준비되지 않은 사건을 보장할 수 없다. 응답 값과 필요한 사건의 관측 여부를 따로 보관해 둘 다 준비될 때 끝낸다. 스트림을 무조건 끝까지 기다리지 않으므로 살아 있는 세션에서도 완료된다.
3. 필요한 사건은 메서드 `ping`과 ID `server-ping`으로 식별한다. 쓰기 실패도 완료 사건으로 보존하고, 기존 성공 단정이 그대로 판단한다. 실제 회귀에서는 원래 사건을 지연시킬 뿐 합성한 `Ok(())`로 바꾸지 않는다.
4. 응답 전용 호출과 ping 사건이 필요한 호출은 같은 구동 본문을 사용한다. 폐기한 구동 구현을 별도로 남기지 않았다. 기존 응답 전용 호출부에는 불필요한 사건 대기를 추가하지 않았다.
5. 시험 상한은 기존 감독에 둔다. 이벤트 지연 도우미에는 시계·sleep·환경 변수·폴링 주기가 없다. 진단은 `writeln!`의 오류를 무시해 진단 쓰기 자체가 panic을 만들지 않게 했다.

## gate 출력

명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T060-test-drive-race\brief.md
```

마지막 요약부 원문(실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-3de0d143ee314d479de3972631ea92ab.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 도구에서 별도로 기록한 종료/시간:

```text
GATE_EXIT=0
GATE_SECONDS=89.6392518
TOTAL_PASSED=504
```

## 접점

공개 접점 변경·제안 없음. 시험 도우미는 `#[cfg(test)]` 아래 기존 시험 모듈 안에만 있다. 제품/상대 트랙용 새 fixture 없음.

## 지시서와 다른 점, 남은 것

- 지시된 기준 커밋에서 새 작업 브랜치를 만들었다. T056 보고서 r1·r2와 리뷰 r1을 읽었으며 T056 변경을 이 브랜치에 따로 병합하지 않았다. 시험 감독은 지정된 기준 커밋의 상태 그대로다.
- 필독으로 적힌 `D:\hbstudio-wt\coord\tasks\T049-gpui-root\review-r1.md`는 존재하지 않았다. coord 아래 T049 관련 경로도 확인했으나 해당 리뷰 원문을 찾지 못했다. T060 지시서에 인용된 관찰과 실제로 존재하는 T056 리뷰의 관찰 1을 확인하고 두 원래 실패를 직접 재현했다. 없는 T049 리뷰를 읽었다고 주장하지 않는다.
- 실제 hilbench·장비·실제 AI 에이전트·데스크톱 입력을 사용한 확인은 없다. 이 작업에는 필요하지 않다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 외부 코드를 가져오지 않았다. 기존 허용 의존성 `futures`와 표준 라이브러리만 사용했다. 이전 구현 변이는 이 저장소 기준 커밋의 시험 본문을 임시 복원한 것이다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 실제 hilbench의 동작을 새로 주장하지 않는다. 기존 접점의 사건/응답 소비를 사용하는 시험만 변경했다.

## 매니저에게 요청

T049 리뷰 경로를 확인해 달라. 구현·검증을 막는 사항은 없으며 범위 확대나 의존성 승인은 요청하지 않는다.

## 사용자 지시

> [dev-a] T060 r1: D:\hbstudio-wt\coord\tasks\T060-test-drive-race\brief.md를 읽고 수행

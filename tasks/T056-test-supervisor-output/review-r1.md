# T056 r1 리뷰
- task: T056-test-supervisor-output | round: 1 | reviewed_commit: 5c2e538b366cfaa26a4e7832d52070828e6b0abb
- main_at_review: d9a11143013e6e683b0fd412a148f39586260e1b | merge_tree: 54c6c1e2be0f6d06196a09cd70597812a7e88b35
- gate_on_merge: PASS(2회차. 1회차는 이 작업이 바꾸지 않은 시험 하나에서 FAIL, 관찰 1) | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`). 지시서에는 reviewer-hbstudio-2로 적혀 있으나 매니저가 옮겼다.

## 수행한 검증

### 시험 병합과 gate

- main d9a1114에 detached로 서서 5c2e538을 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 54c6c1e2be0f6d06196a09cd70597812a7e88b35다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(백업·복원 권한이 꺼진 맥락).
  - 1회차(12:18:47~12:19:40): FAIL. `hbs_hilbench`의 `job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping`이 작업자 안에서 단정에 실패했다(`job_tests.rs:112`). 이 작업이 건드리지 않은 시험이다. 원인은 관찰 1에 적었다.
  - 2회차(12:21:40~12:23:16, 같은 트리): PASS. 시험 결과 줄 506개가 모두 ok, 합계 506 passed, FAILED 0이다.
- 판정 직전에도 main은 d9a1114 그대로였다.
- 바뀐 경로는 셋이고, 모두 `crates/hbs_rpc/tests/support/` 아래다(`bounded.rs`, `bounded_tests.rs`, 새 `worker_output.rs`). 제품 소스, 매니페스트, lock은 바뀌지 않았다.
- 두 번째 맥락에서도 돌렸다. 이 작업은 파일을 만들고 읽는 코드를 더했기 때문이다.
  - 맥락: Git Bash → `powershell.exe -NoProfile`. 이 맥락에서 `whoami /priv`는 SeBackupPrivilege·SeRestorePrivilege가 "사용"이다.
  - 명령: `cargo test --locked -j 4 --no-fail-fast -p hbs_rpc --test transport`
  - 결과: 30 passed. PowerShell 직접 실행과 같다.

### 구현을 읽기 전에 문서에서 센 기대(TS-5)

지시서, 조사 노트, `quality-rules.md`의 TS-6·TS-11·TS-12에서 아래를 먼저 적었다.
- **재현.** 감독이 늦게 읽는 동안 작업자가 사건 16개를 넘게 쓰면, 고치기 전 감독에서는 작업자가 101로 끝나고 문구가 남지 않는다. 고친 뒤에는 작업자 안의 결과가 그대로 나온다. 부하와 sleep에 기대지 않는다.
- **진단 출력.** 받는 쪽이 닫혀도 작업자의 `block_on`과, 그것을 부르는 fixture `Drop`(`hbs_hilbench/src/inspect_tests.rs:195-202`)이 panic하지 않는다.
- **전송 종료 이유.** 감독의 실패 기록에 종료 이유(QueueFull)가 남는다.
- **TS-11.** 상한은 시작 10초, 케이스 30초, 회수 10초다. 시험이 하나도 돌지 않으면 통과하지 않는다. 자기가 띄운 프로세스를 남기지 않는다.
- **TS-12.** 새 폴더는 배타적으로 만들고, 성공하면 지우고, 실패하면 남긴다. 남의 폴더는 열지도 덮지도 지우지도 않는다.

### 질문 1: 재현 시험이 고치기 전 감독에서 실패하고 고친 뒤 통과하는가

- **고치기 전 감독.** `bounded.rs`를 기준 커밋의 바이트로 되돌리고, 새 시험이 컴파일되도록 `block_on_with_diagnostics` 정의 하나만 덧붙였다. `block_on`은 이 정의를 쓰지 않는다. 그 상태로 `slow_supervisor_preserves_success_and_failure_after_output_burst`를 두 가지로 돌렸다.
  - **(가) 주입 없이 그대로:** 43ms 만에 실패했다(1회 실행). 기록은 `waiting for test support::bounded_tests::output_burst_worker … Ok(Ok(Exit { code: Some(101) }))`와 `successful noisy worker must pass`다.
  - **(나) 보고서처럼 기다리는 동안 사건을 읽지 않게 바꿈:** 48ms에 같은 꼴로 실패했다.
  - 보고서는 (나)만 적었다. 이 PC에서는 기준 커밋의 감독 그대로도 실패한다.
- **고친 감독.** gate 두 번 모두에서 통과했다. 두 번째 맥락에서도 통과했다.
- **결정성.** 시험은 sleep을 쓰지 않는다. 새 감독은 작업자가 끝날 때까지 사건을 읽지 않으므로(`bounded.rs:204`), "늦게 읽음"이 상시 조건이다.

### 질문 2: TS-11(상한)·TS-12(폴더)가 약해지지 않는가

- **상수.** `CASE_LIMIT` 30초, `REAP_LIMIT` 10초, 시작의 `until(REAP_LIMIT, rpc::connect(..))`는 바뀌지 않았다.
- **케이스 상한.** 이제 중계 프로세스의 종료(`connection.wait()`)에 걸린다. 무응답 탐침으로 확인했다.
  - 탐침: `output_burst_worker`에서 `supervise` 직후에 `bounded::block_on(std::future::pending::<()>())`를 넣었다.
  - 30.04초에 `Err("deadline exceeded")`로 실패했다.
  - 기록에 `transport end: Some(StdoutClosed)`와, 작업자의 stderr 꼬리에서 읽은 `waiting at crates\hbs_rpc\tests\support\bounded_tests.rs:138:5 for ()`가 남았다.
  - 끝난 뒤 review worktree `target` 아래의 실행 파일인 프로세스는 0개였다. `Win32_Process`를 실행 파일 경로 조건(WQL)으로만 조회했다.
- **시험 0개 거절과 이름 확인.** 그대로다.
  - `enter_worker`는 실제 작업자에서만 `worker-entered`를 `create_new`로 쓴다.
  - 중계는 `enter_worker`보다 먼저 `relay()`로 들어가고, 돌아오지 않는다(`-> !`, `bounded.rs:106`).
  - `zero_selected_tests_fail_and_keep_the_failed_case_directory`가 통과한다.
- **폴더.** 출력 꼬리 두 파일은 케이스 폴더 안에 `File::create_new`로 만든다. 케이스 폴더는 감독이 배타적으로 만든 것이다. 성공하면 기존 코드대로 폴더째 지운다(재현 시험의 `assert!(!directory.exists())`). 실패하면 남는다.
- **크기.** 꼬리는 스트림마다 8바이트 헤더와 최대 64KiB다(시험이 65,544바이트를 단정). 출력량에 비례해 커지지 않는다.
- **판단.** 약해지지 않았다.

### 질문 3: 진단 쓰기 실패와 Drop 경로가 panic이 되지 않는가

- **코드는 그렇다.**
  - 작업자 안의 `block_on`은 `block_on_with_diagnostics(future, std::io::stderr().lock())`를 부른다(`bounded.rs:263`).
  - 그 함수는 쓰기 결과를 버리고(`let _ = writeln!`, `:275`), 잠금을 놓은 뒤(`:281`) future를 돌린다.
  - `Fixture::drop`(`inspect_tests.rs:200`)은 `block_on`을 부르므로 같은 경로를 탄다.
  - 1회차 gate의 실패 기록이 실제 예다. 단정 panic의 되감기 중에 `Fixture::drop`의 `waiting at crates\hbs_hilbench\src\inspect_tests.rs:200:17`이 기록되고, 중단 없이 101로 끝났다.
- **시험은 도우미 함수만 본다.** 결함 F1이다. 작업자가 실제로 부르는 `block_on`을 기준 커밋의 `eprintln!`으로 되돌려도 모든 시험이 통과한다.
- **중계 자신의 쓰기.** 쓰기 실패를 무시한다(`let _ = writeln!`). 중계의 `expect`가 터지면 0이 아닌 종료로 감독에 드러난다.

### 질문 4: 감독을 쓰는 패키지의 기존 시험이 기대를 바꾸지 않았는가

- `bounded_tests.rs`의 변경은 import와 새 시험 다섯의 추가뿐이다. 기존 시험 세 개의 본문은 그대로다.
- 다른 시험 파일은 하나도 바뀌지 않았다. diff의 경로가 셋뿐이다.
- 공통 감독을 쓰는 곳:
  - `hbs_rpc`(`tests/mcp.rs`, `tests/support/mod.rs`)
  - `hbs_hilbench`(`src/inspect_tests.rs:6`)
  - `hbs_agent`(`tests/acp_support/mod.rs:3`, `src/acp/tests.rs:6`)
- 대역 `hbs_hilbench_double`의 시험은 이 감독을 쓰지 않는다. std `Command`의 파이프로 대역을 직접 띄운다(`tests/cli.rs:89-91`, `tests/job.rs:56-58`, `tests/mcp.rs:60-62`). 보고서의 정정이 맞다(지시서의 문제 1).
- 세 패키지의 시험은 gate 2회차에서 모두 통과했다.

### 질문 5: 중계 프로세스가 자기 트리 안에서만 돌고 끝나는가

- **띄우는 방식.** 중계는 감독이 `rpc::connect`의 `Termination::OwnedTree`로 띄운다. 작업자는 중계가 std `Command`로 띄운다. 플래그는 `CREATE_NO_WINDOW`뿐이고, 셸과 새 환경 변수는 없다.
- **Job 소속.** `hbs_rpc`의 Job 제한은 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` 하나다(`src/windows.rs:85`). breakaway를 허락하는 제한이 없으므로 작업자는 Job을 벗어나지 않는다.
- **트리.** 무응답 탐침 중에 관측한 부모 사슬은 감독 시험 프로세스 → 중계(명령줄에 `T056-output-relay`) → 작업자(명령줄에 `T040-bounded-test-worker`)다. 세 프로세스는 같은 시험 실행 파일이다.
- **끝남.** 정상 경로에서는 작업자가 끝나야 중계도 끝난다(`child.wait()` 뒤 `process::exit`). 무응답 경로에서는 감독이 Job으로 둘 다 끝냈고, 남은 것은 0개였다.
- **작업 폴더.** 중계의 작업 폴더는 케이스 폴더이고, 작업자는 그것을 물려받는다. 꼬리 파일은 그 폴더에 대한 상대 경로다.

### 질문 6: fixture Drop을 고치지 않고 감독 쪽에서 막은 것이 고리를 끊는가

조사 노트 사슬의 두 고리가 끊긴다.

- **고리 1·3(전송이 끝나 파이프가 닫힘).** 작업자의 출력은 더 이상 제품 RPC 큐를 거치지 않는다. 중계의 두 스레드가 작업자가 끝날 때까지 계속 비운다. 꼬리 파일 쓰기가 실패해도 비우기는 멈추지 않는다(`worker_output.rs:52-56`).
  - 변이 M3: 꼬리가 찬 뒤 비우기를 멈추게 하면 재현 시험이 잡는다.
  - RPC 큐에 들어가는 것은 중계 자신의 libtest 앞부분 몇 줄뿐이다.
- **고리 4(진단 출력의 실패가 panic).** 위 질문 3의 도우미가 막는다. 다만 그 연결은 시험되지 않는다(F1).
- **남는 것.** 감독 아래의 작업자에서 `block_on`을 거치지 않고 콘솔에 직접 쓰는 곳은 고리 1의 방어에만 기댄다. 예: `hbs_agent/tests/acp_support/mod.rs:104,122`의 `eprintln!`. 지금 설계에서는 작업자가 살아 있는 동안 받는 쪽이 닫히지 않는다. 이 작업의 범위에서 문제는 아니다.

### 변이와 탐침

- 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast`로 돌렸다. 감독 시험은 `-p hbs_rpc --test transport support::bounded_tests`, 경쟁 탐침은 `-p hbs_hilbench --lib <시험>`이다.
- PowerShell에서 직접 돌렸고, 끝날 때마다 원래 바이트로 되돌렸다.
- 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록(`target\zz-t056-*.log`)은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| M1 | `block_on`(`bounded.rs:263`)을 기준 커밋의 `eprintln!` 세 줄로 되돌림 | **살아남음**(7개 모두 통과). F1 |
| M3 | 중계의 `drain`이 꼬리가 64KiB에 이르면 비우기를 멈춤 | 잡힘(2개): `slow_supervisor_…`, `output_burst_worker` |
| M4 | 중계가 작업자 종료 코드 대신 0으로 끝남 | 잡힘(2개): `slow_supervisor_…`, `transport_end_reason_…` |
| M6 | 감독이 꼬리 두 개를 실패 기록에 넣지 않음 | 잡힘(2개): 같은 둘 |
| M8 | 꼬리 읽기가 감긴 위치를 무시함(항상 0부터) | 살아남음. 관찰 2 |
| M9 | 도우미가 stderr 잠금을 future가 끝날 때까지 쥠 | 살아남음. 관찰 3 |
| 탐침 | 무응답(위 질문 2) | 30.04초에 실패, 남은 프로세스 0 |

개발자가 보고한 변이(쓰기 오류를 `expect`로, 종료 이유를 `None`으로)는 다시 돌리지 않았다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 늦은 감독과 다량 출력에도 실제 결과 | 확인됨 | 재현 시험의 성공·실패 두 갈래. 실패 갈래는 원래 단정 문구, 101, 양쪽 끝 표식, `burst-output-ok`가 `[1]` |
| 2 고치기 전 감독에서 실패 | 확인됨 | 질문 1의 (가)와 (나) |
| 3 닫힌 출력과 Drop | 일부만 확인됨 | 도우미는 닫힌 실제 파이프, future의 값과 panic, 정상 Drop과 되감기 중 Drop까지 시험된다. 작업자의 `block_on` 경로는 시험되지 않는다(F1) |
| 4 전송 종료 이유 | 확인됨 | `transport_end_reason_survives_a_full_event_batch`. 중계의 제어 출력 32줄로 실제 QueueFull을 만든다. M4·M6에서도 실패한다 |
| 5 기존 시험과 상한·폴더 규칙 | 확인됨 | 질문 2·4 |
| 6 제품 소스·매니페스트·lock 불변, gate | 확인됨 | 경로 셋. gate 2회차 PASS(1회차 FAIL은 관찰 1) |

## 결함

### F1 [주요] 작업자가 실제로 쓰는 진단 경로(`block_on`)가 수용 기준 3의 시험에 들어가지 않는다

- **위치.** `crates/hbs_rpc/tests/support/bounded.rs:261-266`(`block_on`). 시험은 `crates/hbs_rpc/tests/support/bounded_tests.rs:199`의 `closed_diagnostics_preserve_values_panics_and_fixture_drop`이다.
- **어긴 요구.** 수용 기준 3, 목표 2, TS-1. 심각도는 "동작을 잡지 못하는 시험"이다(6절, T030 r2와 같은 기준).
- **실패 방식.**
  - 입력: `bounded.rs:263`의 `return block_on_with_diagnostics(future, std::io::stderr().lock());`를 기준 커밋 d9a1114의 내용으로 바꾼다. 곧 `eprintln!("waiting at {} for {}", std::panic::Location::caller(), std::any::type_name::<T>());`를 쓰고 `futures::executor::block_on(future)`로 넘어가게 한다.
  - 관찰: `cargo test --locked -j 4 --no-fail-fast -p hbs_rpc --test transport support::bounded_tests`의 7개가 모두 통과한다. 다른 패키지의 시험에는 작업자의 받는 쪽을 닫는 것이 없다(코드를 읽은 범위).
  - 그 상태의 동작: 작업자의 stderr 받는 쪽이 닫히면 `block_on`이 panic한다. 되감기 중의 `Fixture::drop`(`hbs_hilbench/src/inspect_tests.rs:200`)에서는 이중 panic이 난다. 닫힌 파이프에 대한 `eprintln!`의 panic은 조사 노트 5절의 실험으로 확인된 것이다. 이것이 조사 노트 사슬의 고리 4다.
  - 기대: 작업자가 실제로 부르는 진단 경로가 닫힌 받는 쪽에서 panic하게 바뀌면 시험이 실패한다. 지금 시험은 `block_on_with_diagnostics`를 시험 스레드에서 직접 부른다. 그래서 그 함수만 지키고, `block_on`이 그 함수를 쓰는지는 보지 않는다.
- **참고(심각도 판단의 재료).** 지금 설계에서는 중계가 작업자가 끝날 때까지 출력을 비운다. 그래서 작업자가 살아 있는 동안 받는 쪽이 닫히는 일은 드물다. 이 방어는 그 뒤에 서는 두 번째 방어다. 수용 기준 3은 바로 그 경우를 시험하라고 요구한다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

1. **감독을 쓰는 패키지의 목록.** 지시서의 문제 절은 같은 감독을 쓰는 시험이 `hbs_rpc`, `hbs_hilbench`, 대역(`hbs_hilbench_double`)에 있다고 적었다. 실제로 공통 감독을 쓰는 것은 `hbs_rpc`, `hbs_hilbench`, `hbs_agent`다. 대역의 시험은 std 파이프로 대역을 직접 띄운다. 개발자가 보고서에서 바로잡았고, gate가 네 패키지를 모두 돌렸으므로 이번 판정에는 영향이 없다.

## 관찰(결함 아님)

1. **gate 1회차의 실패는 `hbs_hilbench` 시험 쪽의 기존 경쟁이다.** 이 작업이 바꾸지 않은 코드에 있다.
   - **사실**
     - `job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping`이 `job_tests.rs:112`의 `events.iter().any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))`에서 실패했다.
     - 남은 케이스 폴더(review worktree의 `target\inspect-tests\case-57788-10-1794885576567685600`)의 peer 기록 `received.jsonl`을 보면, peer는 시작 호출(`rpc:4`) 뒤의 ping 답 `{"id":"server-ping","result":{}}`를 받았다. 클라이언트는 답을 썼는데, 그 drive가 모은 사건에는 그 답의 사건이 없었다.
   - **구조**
     - `inspect_tests.rs:120-139`의 `drive`는 사건보다 future를 먼저 폴링한다.
     - ping 답의 사건(`McpEvent::ServerRequest`)은 쓰기 스레드가 receipt를 풀어야 나온다(`hbs_rpc/src/mcp/mod.rs:366` 이하, `src/rpc.rs`의 `Writer::push`).
     - 그래서 receipt가 풀리고 peer의 응답이 도착한 뒤에야 작업자 스레드가 깨면, future가 먼저 Ready가 되어 그 사건을 모으지 못한다. 참고로 `hbs_agent`의 `drive`(`tests/acp_support/mod.rs:103-120`)는 사건을 먼저 비운다.
   - **탐침**
     - `drive`의 폴링마다 200ms 지연을 시작 drive에만 걸었다(출력 타입 이름에 `StartRecord`가 든 경우). 같은 단정이 결정적으로 실패했다(1회).
     - 모든 drive에 지연을 걸면 통과했다. 앞의 inspect drive에서 놓친 ping 사건이 시작 drive로 넘어와 단정을 채우기 때문으로 보인다.
   - **이 작업과의 관계**
     - 새 감독 덕분에 작업자 안의 실제 단정 문구가 기록에 남았다. 이것이 이 작업의 목표 1이다.
     - 오늘 앞서 "문구 없는 101"로 보였던 `job_tests` 실패 가운데 일부가 이 경쟁이었을 수 있다. 확인하지는 않았다.
     - 후속으로 다룰지는 매니저가 정한다. 그 케이스 폴더는 지우지 않았다.
2. **꼬리의 순서는 시험되지 않는다**(M8). 꼬리 읽기가 감긴 위치를 무시해도 시험이 통과한다. 끝 표식이 있는지만 보기 때문이다. 진단이 뒤섞인 순서로 보일 수 있으나, 시험의 결과에는 영향이 없다.
3. **"stderr 잠금을 future 전에 놓는다"(보고서의 설계 결정 5와 변경 요약)는 시험되지 않는다**(M9). 잠금을 쥔 채로 두면, 작업자 안의 다른 스레드가 그동안 stderr에 쓸 때 기다리게 된다. 지금 시험에서 이것이 드러나는 경로는 찾지 못했다.

## 확인하지 못한 것과 이유

- 이중 panic의 중단 경로(`abort`)와 Windows 오류 보고: 일부러 일으키지 않았다(지시서의 제약).
- 중계의 파이프 읽기가 `Interrupted` 밖의 오류로 끝나는 경우: 만들 수 없었다.
- 관찰 1의 경쟁이 오늘 다른 시각의 실패와 같은 것인지: 그 기록을 다시 보지 않았다.
- 실제 hilbench, 장비, 실제 에이전트가 필요한 것: 없다. 이 작업은 시험 지원 코드만 바꾼다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 54c6c1e2, `-ChangeBase d9a11143013e6e683b0fd412a148f39586260e1b`다.

1회차(12:18:47~12:19:40, FAIL). 실패 부분만 옮긴다:

```text
test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping ... FAILED
---- job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping stdout ----
thread 'job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping' (69860) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
waiting for test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping (all peer replies/events and cleanup), limit=30s, elapsed=843.8811ms: Ok(Ok(Exit { code: Some(101) }))
transport end: Some(StdoutClosed)
worker-stderr.tail:
waiting at crates\hbs_hilbench\src\job_tests.rs:111:30 for (hbs_hilbench::job::JobResponse<hbs_hilbench::job::StartRecord, hbs_hilbench::job::StartOutcome>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
thread 'job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping' (36440) panicked at crates\hbs_hilbench\src\job_tests.rs:112:5:
assertion failed: events.iter().any(|e|
        matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))
waiting at crates\hbs_hilbench\src\inspect_tests.rs:200:17 for (core::result::Result<hbs_rpc::process::Exit, hbs_rpc::error::Error>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.53s
error: test failed, to rerun pass `-p hbs_hilbench --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

2회차(12:21:40~12:23:16, PASS). 시험 줄은 줄였다(시험 결과 줄 506개 모두 ok, 합계 506 passed, FAILED 0):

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

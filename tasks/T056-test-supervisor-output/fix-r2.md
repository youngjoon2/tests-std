# T056 r2 수정 전달
- task: T056-test-supervisor-output | round: 2 | based_on: review-r1.md
- rebase: 필요 없음. 브랜치 `task/T056-test-supervisor-output`의 r1 커밋(5c2e538b366cfaa26a4e7832d52070828e6b0abb)에 이어서 커밋한다.

리뷰는 재현 시험, 상한과 폴더 규칙, 기존 시험의 기대, 두 실행 맥락, 중계 프로세스의 범위를 모두 확인했다. 결함은 하나다.

## 반드시 고칠 결함

리뷰 파일(`D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\review-r1.md`)의 문장을 그대로 옮긴다.

> ### F1 [주요] 작업자가 실제로 쓰는 진단 경로(`block_on`)가 수용 기준 3의 시험에 들어가지 않는다
>
> - **위치.** `crates/hbs_rpc/tests/support/bounded.rs:261-266`(`block_on`). 시험은 `crates/hbs_rpc/tests/support/bounded_tests.rs:199`의 `closed_diagnostics_preserve_values_panics_and_fixture_drop`이다.
> - **어긴 요구.** 수용 기준 3, 목표 2, TS-1. 심각도는 "동작을 잡지 못하는 시험"이다(6절, T030 r2와 같은 기준).
> - **실패 방식.**
>   - 입력: `bounded.rs:263`의 `return block_on_with_diagnostics(future, std::io::stderr().lock());`를 기준 커밋 d9a1114의 내용으로 바꾼다. 곧 `eprintln!("waiting at {} for {}", std::panic::Location::caller(), std::any::type_name::<T>());`를 쓰고 `futures::executor::block_on(future)`로 넘어가게 한다.
>   - 관찰: `cargo test --locked -j 4 --no-fail-fast -p hbs_rpc --test transport support::bounded_tests`의 7개가 모두 통과한다. 다른 패키지의 시험에는 작업자의 받는 쪽을 닫는 것이 없다(코드를 읽은 범위).
>   - 그 상태의 동작: 작업자의 stderr 받는 쪽이 닫히면 `block_on`이 panic한다. 되감기 중의 `Fixture::drop`(`hbs_hilbench/src/inspect_tests.rs:200`)에서는 이중 panic이 난다. 닫힌 파이프에 대한 `eprintln!`의 panic은 조사 노트 5절의 실험으로 확인된 것이다. 이것이 조사 노트 사슬의 고리 4다.
>   - 기대: 작업자가 실제로 부르는 진단 경로가 닫힌 받는 쪽에서 panic하게 바뀌면 시험이 실패한다. 지금 시험은 `block_on_with_diagnostics`를 시험 스레드에서 직접 부른다. 그래서 그 함수만 지키고, `block_on`이 그 함수를 쓰는지는 보지 않는다.
> - **참고(심각도 판단의 재료).** 지금 설계에서는 중계가 작업자가 끝날 때까지 출력을 비운다. 그래서 작업자가 살아 있는 동안 받는 쪽이 닫히는 일은 드물다. 이 방어는 그 뒤에 서는 두 번째 방어다. 수용 기준 3은 바로 그 경우를 시험하라고 요구한다.

## 기각하거나 보류한 것과 이유

- 기각한 결함은 없다.
- 관찰 1(gate 1회차의 실패)은 이 작업과 원인이 다르다. 후속 작업 T060이 다룬다(같은 `drive`의 경쟁을 reviewer-hbstudio-2도 T049 리뷰 중에 찾았다). 이 회차에서 고치지 않는다.

> 1. **gate 1회차의 실패는 `hbs_hilbench` 시험 쪽의 기존 경쟁이다.** 이 작업이 바꾸지 않은 코드에 있다.
>    - **사실**
>      - `job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping`이 `job_tests.rs:112`의 `events.iter().any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))`에서 실패했다.
>      - 남은 케이스 폴더(review worktree의 `target\inspect-tests\case-57788-10-1794885576567685600`)의 peer 기록 `received.jsonl`을 보면, peer는 시작 호출(`rpc:4`) 뒤의 ping 답 `{"id":"server-ping","result":{}}`를 받았다. 클라이언트는 답을 썼는데, 그 drive가 모은 사건에는 그 답의 사건이 없었다.
>    - **구조**
>      - `inspect_tests.rs:120-139`의 `drive`는 사건보다 future를 먼저 폴링한다.
>      - ping 답의 사건(`McpEvent::ServerRequest`)은 쓰기 스레드가 receipt를 풀어야 나온다(`hbs_rpc/src/mcp/mod.rs:366` 이하, `src/rpc.rs`의 `Writer::push`).
>      - 그래서 receipt가 풀리고 peer의 응답이 도착한 뒤에야 작업자 스레드가 깨면, future가 먼저 Ready가 되어 그 사건을 모으지 못한다. 참고로 `hbs_agent`의 `drive`(`tests/acp_support/mod.rs:103-120`)는 사건을 먼저 비운다.
>    - **탐침**
>      - `drive`의 폴링마다 200ms 지연을 시작 drive에만 걸었다(출력 타입 이름에 `StartRecord`가 든 경우). 같은 단정이 결정적으로 실패했다(1회).
>      - 모든 drive에 지연을 걸면 통과했다. 앞의 inspect drive에서 놓친 ping 사건이 시작 drive로 넘어와 단정을 채우기 때문으로 보인다.
>    - **이 작업과의 관계**
>      - 새 감독 덕분에 작업자 안의 실제 단정 문구가 기록에 남았다. 이것이 이 작업의 목표 1이다.
>      - 오늘 앞서 "문구 없는 101"로 보였던 `job_tests` 실패 가운데 일부가 이 경쟁이었을 수 있다. 확인하지는 않았다.
>      - 후속으로 다룰지는 매니저가 정한다. 그 케이스 폴더는 지우지 않았다.

- 관찰 2·3은 이번에 요구하지 않는다. 시험의 결과에 영향이 없다고 리뷰가 적었다. 시험을 더하는 것은 네 판단이다.

> 2. **꼬리의 순서는 시험되지 않는다**(M8). 꼬리 읽기가 감긴 위치를 무시해도 시험이 통과한다. 끝 표식이 있는지만 보기 때문이다. 진단이 뒤섞인 순서로 보일 수 있으나, 시험의 결과에는 영향이 없다.
> 3. **"stderr 잠금을 future 전에 놓는다"(보고서의 설계 결정 5와 변경 요약)는 시험되지 않는다**(M9). 잠금을 쥔 채로 두면, 작업자 안의 다른 스레드가 그동안 stderr에 쓸 때 기다리게 된다. 지금 시험에서 이것이 드러나는 경로는 찾지 못했다.

- 지시서의 문제 1(감독을 쓰는 패키지는 대역이 아니라 `hbs_agent`)은 보고서에서 이미 바로잡았다. 이번 회차에 `crates/hbs_agent/tests/**`를 고쳐야 하면 멈추고 보고한다(지시서의 수정 가능 경로에 없다).

## 범위

- 위 결함만. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서와 같다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\report-r2.md (형식은 r1과 같다)
- 리뷰의 변이 M1(작업자가 실제로 쓰는 `block_on`을 기준 커밋의 진단 출력으로 되돌림)에서 실패하는 시험이 있음을 보이고, 그 결과를 보고서에 적는다. 임시 변경은 커밋하지 않고 원래 바이트로 되돌린다.
- gate 출력은 통과한 시험 수가 보이는 부분까지 붙인다.
- 창의 마지막 줄: `REPORT T056 r2 <커밋> gate=PASS|FAIL`
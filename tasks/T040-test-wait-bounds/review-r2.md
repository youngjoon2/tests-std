# T040 r2 리뷰
- task: T040-test-wait-bounds | round: 2 | reviewed_commit: df2a185971d22e1af96ae7d33653e53d2d6b2c0f
- main_at_review: 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd | merge_tree: e4942c5a451c6341ab69bb252671ae491359cd4d | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: r1 커밋 89dff0c 뒤의 커밋 하나(df2a185). 수정 전달은 `fix-r2.md`(F1, F2와 이번 회차의 수용 기준 넷)다.

hilbench와 관계없는 작업이다. 시험의 구동만 다룬다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 9.9 GiB였다.
   - `switch --detach 960a456`, `merge --no-ff --no-edit df2a185`. 충돌은 없다. 시험 병합 커밋은 `aa72ca2`, 트리는 `e4942c5a`다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase 960a456…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`가 나왔다.
   - 실행 맥락은 PowerShell 직접 실행이다(High 무결성, 백업·복원 권한 Disabled).
   - 결과: PASS, exit 0. 통과한 시험은 441개다. 시간은 09:06:29~09:08:23(114초)다.
   - 세 모듈의 감독 시험이 든 실행 파일의 시간(gate 안): `hbs_agent` lib 0.38초와 `acp` 5.53초, `hbs_hilbench` lib 3.26초, `hbs_rpc` lib 0.82초와 `mcp` 4.48초와 `transport` 4.72초(새 시험 둘 포함, 25개).
   - 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개였다.
2. **바뀐 경로**: r2 커밋 혼자 바꾼 것은 셋이다: `crates/hbs_rpc/tests/support/bounded.rs`, 새 파일 `bounded_tests.rs`, `support/mod.rs`(그 모듈을 등록하는 한 줄). 전체 변경 11개 경로가 모두 수정 가능 경로 안이다. 제품 소스, 매니페스트, lock은 바뀌지 않았다.
3. **기존 폴더의 사진**
   - 시작 전에 다섯 묶음(`rpc-tests`, `mcp-tests`, `mcp-stdin-tests`, `inspect-tests`, `acp-tests`) 아래의 모든 폴더와 파일을 적었다. 파일은 SHA-256과 함께 적었고, 모두 6,037개다.
   - 그 가운데 `rpc-tests`의 예전 방식 폴더(`case-<pid>-<번호>`)가 1,355개다. r1 리뷰 때의 1,241개보다 늘었다. 그 사이 T040이 없는 main의 gate가 돌았기 때문이다.
4. **바뀐 감독 코드**(`bounded.rs`)
   - 폴더 이름: `case-<pid>-<프로세스 안 번호>-<생성 시각 ns>`다(`case_directory`).
   - 예약(`reserve_directory`)
     - `create_dir`가 성공해야만 그 폴더를 자기 것으로 본다. "이미 있음"(`AlreadyExists`)이면 같은 자리에서 `-1`, `-2` …를 차례로 잡는다.
     - 이미 있는 항목은 열지도, 읽지도, 바꾸지도, 지우지도 않는다.
     - 그 밖의 IO 오류는 경로와 원인이 든 panic이다.
     - 이미 있는 이름은 유한하므로 고리는 끝난다. 번호가 넘치면(`u64`) `expect`로 끝난다.
   - 진입 기록(`enter_worker`)
     - 자식은 감독 대상 시험에 들어가자마자 자기 폴더(cwd)에 `worker-entered`를 `File::create_new`로 만들고, 시험 스레드의 이름을 쓴다.
     - 두 번째 진입은 배타적 생성이 막는다.
   - 부모(`run_case`)
     - 순서는 그대로다: 트리 회수, 종료 코드 0 확인.
     - 그다음 진입 기록이 그 이름과 바이트로 같은지 본다. 셋이 모두 맞아야 폴더를 지운다.
5. **진입 기록을 속이는 다른 길**(물은 것 3)
   - 자식이 다른 시험을 돌리면 그 시험의 스레드 이름이 적히므로 이름이 맞지 않는다. 자식은 `--exact`로 시험 하나만 고른다. 두 감독 시험이 한 자식에 들어가면 둘째의 배타적 생성이 실패한다.
   - 남는 길은 하나다. 진입 기록은 "들어갔다"만 보고, 본문이 끝까지 통과했다는 것은 종료 코드 0으로 본다. 그래서 감독 시험의 본문이 단정을 마치기 전에 `std::process::exit(0)`으로 끝나면 빈 통과가 된다.
   - 세 모듈의 시험 파일에서 `process::exit`를 모두 찾았다. 모두 상대 진입점(`support/peer.rs`, `mcp_support/peer.rs`, `inspect_tests.rs`의 `peer_entry`, `mcp/tests.rs`의 `stdin_peer`, `acp/tests.rs`의 `request_limit_peer`, `acp_support/peer.rs`)에만 있다. 이것들은 본문이 따로 띄우는 상대 프로세스에서 돈다. 감독 시험의 본문에서는 닿지 않는다(관찰 1).
6. **새 시험 둘**(물은 것 5)
   - `occupied_case_names_survive_concurrent_supervised_cases`
     - 자기 전용 루트를 감독과 같은 함수로 만든다.
     - 그 안에 감독이 고를 이름과 같은 폴더 셋(`case-42-0`, `case-42-0-12345`, `case-42-0-12345-1`)과 파일 하나(`case-42-0-12345-2`)를 먼저 둔다. 폴더 안에는 BOM·CRLF·NUL·비 UTF-8 바이트 파일을 둔다.
     - 두 스레드가 barrier 뒤에 같은 이름을 동시에 예약하게 한다.
     - 각자 새 폴더에서 실제 `malformed_input_is_visible_and_connection_continues`를 감독 경로(`run_case`)로 돌린다.
     - 끝에 이름 집합과 바이트가 그대로인지 본다.
     - 고정 이름을 쓰므로 결정적이다.
   - `zero_selected_tests_fail_and_keep_the_failed_case_directory`: 어떤 시험과도 맞지 않는 이름으로 `run_case`를 돌리면, 부모가 `code: Some(0)`이 든 "did not run exactly once" 메시지로 panic하고 폴더가 남는지 본다.
   - 둘 다 변이에서 실패한다(F1a, F1b, F2a).
7. **변이와 되풀이 실행**: 아래 "변이" 절. 한 번에 cargo 하나. 상한 600초. 넘으면 자기가 띄운 cargo의 트리만 PID로 끝낸다(넘은 것은 없었다).
8. **기존 항목이 그대로인가**(물은 것 2)
   - 되풀이 실행, 변이 실행, 아래 9의 실행을 모두 마친 뒤 다시 적었다. 3의 6,037개는 하나도 사라지거나 바뀌지 않았다(경로와 해시 대조).
   - 제 변이 실행이 실패한 시험의 폴더로 더한 것은 폴더 33개(항목 78개)였다. 리뷰가 끝난 뒤 그것만 지웠다. 지운 뒤의 목록은 3과 같다.
9. **실행 맥락 둘(WU-10)**
   - 바뀐 시험 코드는 폴더와 파일을 만들고 지운다. 그래서 백업 권한이 켜진 맥락에서도 세 모듈의 시험을 한 번 더 돌렸다.
   - 그 맥락은 Git Bash를 거쳐 띄운 PowerShell이다. `whoami /priv`에서 SeBackupPrivilege와 SeRestorePrivilege가 "사용"이었다.
   - 결과는 PowerShell 직접 실행과 같다: 모두 통과(새 시험 둘 포함), exit 0. 실행 뒤 목록은 3과 같다. 남은 프로세스는 0개다.

## 변이

대상 시험은 각 행의 명령이다(`cargo test -j 4 --locked` 뒤). 모든 변이는 커밋하지 않았고, 각 실행 뒤 원래 파일로 되돌렸다.

| # | 바꾼 것 | 명령 | 결과 |
|---|---|---|---|
| 되풀이 | 없음. 기존 폴더를 그대로 둔 트리에서 `transport-*.exe --exact malformed_input_is_visible_and_connection_continues --test-threads=1`을 200번 | (실행 파일 직접) | **200번 모두 통과**(122.9초). r1 리뷰에서는 같은 명령이 46번째에 `AlreadyExists`로 실패했다 |
| A1 | `transport.rs`의 `assert_eq!(output.exit.code, Some(4))`를 `Some(5)`로 | `-p hbs_rpc --test transport <그 이름>` | 실패. 부모의 메시지에 자식의 `left: Some(4)`가 있다 |
| S1A1 | A1에 더해, 감독이 자식에게 넘기는 `--exact`의 이름을 어떤 시험과도 맞지 않는 글자로 | `--no-fail-fast -p hbs_rpc --test transport` | **23개 실패**(감독 시험 22개와 충돌 시험). 메시지: `supervised test … did not run exactly once with the expected name: entry=Err(Os { code: 2, kind: NotFound, … }), exit=Ok(Ok(Exit { code: Some(0) }))`. 통과한 둘은 상대 진입점과 "시험 0개" 시험이다(둘 다 통과가 맞다) |
| F1a | `reserve_directory`가 `AlreadyExists`에서 다음 이름을 잡지 않고 panic(r1의 동작) | `… occupied_case_names_survive_concurrent_supervised_cases` | 실패(`collision … (os error 183)`) |
| F1b | `AlreadyExists`면 이미 있는 폴더를 그대로 자기 것으로 씀 | 같다 | 실패(`bounded_tests.rs` 30행. 두 예약이 같은 폴더) |
| F2a | 부모의 진입 기록 확인을 끔 | `… zero_selected_tests_fail_and_keep_the_failed_case_directory` | 실패(`exit 0 with zero selected tests must fail the supervisor`) |
| H1 | `hbs_rpc` MCP 시험 상대가 `initialize`에 답하지 않음 | `-p hbs_rpc --test mcp accepted_revisions_order_raw_fields_and_tools` | 실패, 30.02초 `deadline exceeded` |
| H2 | `hbs_hilbench` 시험 상대가 `initialize`에 답하지 않음 | `-p hbs_hilbench --lib prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response` | 실패, 30.02초 `deadline exceeded` |
| Q1 | `execute` 고정 거절을 끔 | `-p hbs_agent --test acp` | 3개 실패, 13개 통과(65.80초). 30.01초 `deadline exceeded`. 직렬 잠금 뒤의 시험들이 결과를 냈다 |
| Q10 | 진행 중 역방향 요청 수의 검사만 지움 | `-p hbs_agent --lib sixteen_inflight` | 실패(`acp/tests.rs` 72행) |

모든 변이 뒤에 이 worktree 아래 실행 파일인 프로세스는 0개였다.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r1 F1 [주요] 감독 폴더 이름이 예전 폴더와 겹치면 정상 실행이 `AlreadyExists`로 실패 | 해결 | 되풀이 200번 통과(기존 1,355개를 그대로 둔 트리). 결정적 충돌 시험이 gate에서 돌고 F1a·F1b에서 실패한다. 기존 항목 6,037개가 이름과 해시로 그대로다 |
| r1 F2 [경미] 부모가 자식의 종료 코드만 봄 | 해결 | S1A1에서 감독 시험 22개가 실패한다. "시험 0개" 시험이 gate에서 돌고 F2a에서 실패한다 |

## 수정 전달의 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 같은 꼴의 폴더가 있어도 통과, 그 폴더는 그대로, 결정적 시험이 gate에서 | 충족 | "수행한 검증" 6, F1a·F1b |
| 2 리뷰의 재현을 다시 함 | 충족 | 보고서는 100번, 이 리뷰는 200번. 둘 다 실패 0 |
| 3 자식이 시험을 하나도 돌리지 않으면 부모가 실패, S1A1 | 충족 | S1A1, F2a |
| 4 r1에서 충족된 것 그대로 | 충족 | 무응답 변이(H1, H2, Q1)의 30초 실패와 메시지, Q10, 남는 프로세스 0개, 직렬 잠금, 성공 뒤 폴더 없음(목록 대조), 제품 소스·매니페스트·lock의 diff 없음, gate PASS. 지시서의 수용 기준 1~3과 5~7의 판정은 r1 리뷰 그대로다 |

## 매니저가 물은 것

1. **F1이 풀렸는가**: 풀렸다. 같은 꼴의 폴더가 이미 있어도 통과하고, 그것을 보이는 시험은 고정 이름을 써서 결정적이다. 되풀이 재현은 예전 폴더가 쌓인 이 worktree 그대로에서 200번 모두 통과했다.
2. **기존 폴더와 파일이 그대로인가, 고리가 끝나는가**: 그대로다(목록과 해시 대조). 예약은 이미 있는 항목을 열지도, 덮지도, 지우지도 않는다. 고리는 이미 있는 이름의 수만큼만 돈다. 다른 오류는 바로 panic이다.
3. **F2가 풀렸는가, 속이는 길이 남는가**: 풀렸다(S1A1에서 실패). 다른 시험을 돌리면 이름이 달라 실패한다. 남는 길은 감독 시험의 본문이 끝나기 전에 `process::exit(0)`으로 나가는 경우뿐이다. 지금은 그런 호출이 상대 진입점에만 있어 닿지 않는다(관찰 1).
4. **r1에서 충족된 것**: 그대로다(위의 기준 4).
5. **새 시험 둘**: 둘 다 깨뜨리면 실패하는 시험이다(F1a, F1b, F2a).

## 결함

없음.

## 관찰(결함 아님)

1. **진입 기록이 보지 않는 것**
   - 부모는 "그 시험에 들어갔다"(진입 기록)와 "자식이 0으로 끝났다"(종료 코드)를 따로 본다. 그래서 감독 시험의 본문이 단정을 마치기 전에 `std::process::exit(0)`으로 끝나는 코드가 생기면 빈 통과가 된다.
   - 지금 세 모듈에서 `process::exit`는 상대 진입점에만 있다("수행한 검증" 5). 새 감독 시험을 더할 때 본문에서 `process::exit`를 부르지 않는다는 것은 리뷰가 볼 자리다.
2. **보고서 머리의 Instruction-Rev**: 보고서는 9로 적었다. 매니저의 모듈 지도 커밋(960a456, `AGENTS.md` Rev 10)이 09:04에 들어갔고 보고서는 그 무렵에 쓰였다. 내용에는 영향이 없다.
3. **실패한 시험의 폴더는 계속 쌓인다**: 지시서대로 남기고, 이름 충돌은 이제 예약이 피한다. 이 리뷰의 변이 실행이 남긴 33개는 지웠다. 다른 worktree에 쌓인 것은 그대로다(수정 전달이 범위 밖으로 둠).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 여러 세션이 함께 빌드하는 부하에서의 시간. 상한의 여유는 r1 리뷰의 측정(가장 오래 걸리는 시험 1.51초)으로만 판단했다.
- 시계가 뒤로 가는 경우. 이름의 생성 시각은 유일성의 근거가 아니고 예약이 충돌을 피하므로 결과는 같다고 보지만, 시계를 바꿔 돌려 보지는 않았다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md -ChangeBase 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd`이고, 시간은 09:06:29~09:08:23(114초)다. 시험 줄은 줄였다(모두 ok).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 HEAD
> git merge-base --is-ancestor 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md; change-base=960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
[gate] START tests
…
     Running tests\transport.rs (target\debug\deps\transport-be3ccb8b68035493.exe)
running 25 tests
test support::bounded_tests::zero_selected_tests_fail_and_keep_the_failed_case_directory ... ok
test support::bounded_tests::occupied_case_names_survive_concurrent_supervised_cases ... ok
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.72s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 1 test
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-a3408ff2cdb64c9cb169799f40183cf6.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

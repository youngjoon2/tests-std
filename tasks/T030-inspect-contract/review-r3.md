# T030 r3 리뷰
- task: T030-inspect-contract | round: 3 | reviewed_commit: 0710ec407fbb85f2146c6460a76cf134ca0a19d9
- main_at_review: af776ea664cc019e93911972f463fe207d20e284 | merge_tree: f68219a1bebf32e88e8682dc84e1042309513777 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: r2 커밋 74ca1fc 뒤의 커밋 하나(0710ec4). 수정 전달은 `fix-r3.md`(F1 하나)다.
- main은 리뷰 중에 5c9ebb9로 움직였다(af776ea 위의 문서 커밋 하나. `docs\architecture\interfaces.md`만). 시험 병합과 gate는 이미 af776ea 위에서 했으므로 매니저의 안내대로 그 위에서 판정한다.

대역 상대 계약 시험이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 10.7 GiB였다.
   - `switch --detach af776ea`, `merge --no-ff --no-edit 0710ec4`. 충돌은 없다. 시험 병합 커밋은 `43ab5b1`, 트리는 `f68219a1`이다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase af776ea…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`가 나왔다.
   - 실행 맥락은 PowerShell 직접 실행이다(High 무결성, 백업·복원 권한 Disabled).
   - 결과: PASS, exit 0. 통과한 시험은 434개다(T033의 `hbs_agent` 시험 포함). 시간은 08:45:58~08:47:48(110초)이다.
   - 대역 패키지의 시험 시간: `cli` 21.44초, `contract` 8.88초, `inspect_contract` 6.26초, `mcp` 4.64초, `main` 0초. 합은 41.22초다.
   - 끝난 뒤 실행 파일이 이 worktree 아래인 프로세스는 0개, 이 작업의 시험 폴더(`target\검사 계약 시험 …`)도 0개였다.
2. **r3 커밋 혼자 바꾼 것**(`diff 74ca1fc 0710ec4`): 대역의 `README.md`, `src/mcp.rs`, `tests/inspect_contract.rs`, `tests/mcp.rs` 넷이다. 시험 병합 기준으로 바뀐 경로는 7개이고 모두 수정 가능 경로 안이다. `Cargo.toml`과 `Cargo.lock`은 r2 그대로다.
3. **바뀐 것의 내용**
   - 대역(`src/mcp.rs`): `mcp-no-tools`에서만 `tools/list` 응답 뒤에 `notifications/placeholder-ready-boundary` 알림과 ID가 `placeholder-ready-ping`인 서버 `ping`을 보낸다. 그 ID의 빈 결과를 받으면 `notifications/placeholder-ready-confirmed`를 보낸다. 보류한 ping이 검사 호출의 것인지 이 확인의 것인지는 새 구분(`PingTarget`)으로 가른다. 목록과 검사 응답의 fixture(`src/mcp_responses.rs`)는 바뀌지 않았다. 기존 `mcp-ping`의 동작도 같다.
   - README: 시나리오 표의 `mcp-no-tools` 줄과 "대역 자신의 오류와 종료" 절 끝의 한 문단. 세 메시지의 순서를 "대역 자신의 계약이며 실제 hilbench 동작이 아니다"로 적었다.
   - 계약 시험: 준비를 구동하는 함수가 경계 알림을 소비하면, 준비 future가 돌아올 때까지 사건을 더 poll하지 않는다(`drive_to_boundary`). 준비와 검사 거절 뒤에 확인 알림이 올 때까지 사건을 읽는다(`confirm_ready_input`). 확인 알림이 오기 전에 사건이 끝나면 거짓이다. 그 결과를 닫기와 회수 뒤에 단정한다. 준비 중에 서버 요청이 처리되지 않았다는 것도 단정한다. 준비 직후 `end_reason()`을 한 번 읽던 `ended_before_close`는 지웠다.
   - 대역 자신의 시험(`tests/mcp.rs`): `mcp-no-tools`에서 경계 → ping → (클라이언트 ping 20의 응답) → ping 답 → 확인 알림의 순서를 줄 단위로 읽는다. `response`는 다음 줄의 ID를 단정하므로, 확인 알림이 ping 답보다 먼저 나오면 실패한다.
4. **순서 논리가 성립하는가**(물은 것 2)
   - 접점 10의 읽기 스레드는 응답을 기다리는 요청 future에 바로 넘기고, 알림과 서버 요청은 사건 큐에 넣는다. 대역은 목록 응답 → 경계 → ping 순서로 쓰므로, 시험이 경계 알림을 보는 시점에는 목록 응답이 이미 준비 future에 넘어가 있다.
   - 준비는 목록 뒤의 도구 확인이 동기라서, 그다음 poll에서 돌아온다.
   - 서버 ping에 대한 답은 `McpEvents`를 poll할 때만 만들어져 쓰인다(T030 r2 리뷰 "수행한 검증" 5와 같은 근거). 경계 뒤로는 사건을 poll하지 않으므로, 그 답은 준비가 돌아온 뒤에만 나간다.
   - 그래서 I8(준비 안에서 stdin을 닫음)에서는 그 답을 쓸 수 없고, 대역은 확인 알림 없이 EOF에서 끝나며, 시험은 늘 실패한다. 변이가 없으면 stdin이 열려 있으므로 확인 알림이 반드시 온다. 시간이나 읽는 순간에 따라 갈리는 자리는 찾지 못했다.
   - 공개 Debug 글자로 알림을 찾는다(`is_notification`). 그 꼴이 바뀌어 확인 알림을 못 찾으면 변이 없는 `mcp-no-tools` 행이 실패하므로 헛통과로 숨지 않는다. 경계 알림을 못 찾는 경우는 둘째 단정(준비 중 서버 요청 없음)이 지킨다.
5. **변이와 되풀이 실행**: 아래 "변이" 절. 한 번에 cargo 하나. 각 실행 뒤 원래 파일로 되돌렸다.
6. **실행 맥락(WU-10)**: r3는 파일을 열고 쓰고 지우는 코드를 바꾸지 않았다(대역의 stdout 메시지와 시험의 사건 구동만 바꿨다). 시험의 폴더 만들기와 지우기는 r2와 같고, r2 리뷰에서 백업 권한이 켜진 맥락에서도 같은 결과를 확인했다. 이번에는 다시 돌리지 않았다.

## 변이

| # | 바꾼 것 | 대상 시험 | 결과 |
|---|---|---|---|
| N1~N5 | 없음(되풀이) | `inspect_contract` | 다섯 번 모두 통과(libtest 5.27~9.01초) |
| I8 ×3 | 해석기 `session.rs`의 준비 성공 갈래에서, 네 기능이 모두 사용 불가면 `self.client.close_stdin()`(준비 상태는 둠). r2 리뷰의 I8과 같다 | `inspect_contract` | 세 번 모두 실패. 실패한 행은 `mcp-no-tools` 하나다. 메시지: `mcp-no-tools: double must receive the post-prepare ping reply before explicit close`(`inspect_contract.rs` 823행), `contract failures: ["mcp-no-tools"]` |
| I9 | 같은 자리에서, 검사 도구가 있으나 schema 문제(`Shape`, `ArgumentAbsent`, `UnsupportedRequired`)일 때만 `close_stdin()` | `inspect_contract` | **통과**(관찰 1) |
| I9 | 같다 | `hbs_hilbench` lib(해석기 자신의 시험) | **통과**(관찰 1) |
| DA | 대역이 readiness ping을 보낸 직후, 답을 받기 전에 확인 알림을 보냄 | 대역 `mcp` | 실패(`mcp.rs` 130행, 다음 줄이 응답 20이 아님) |
| DA+I8 | 위 둘을 함께 | `inspect_contract` | 통과(관찰 2) |

- 모든 실행 뒤 이 worktree 아래 프로세스는 0개, 이 작업의 시험 폴더는 0개였다.
- 끝난 뒤 worktree는 깨끗하다.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r2 F1 [주요] 도구 없음 시나리오의 "닫은 뒤 끝남" 확인이 회귀를 잡지 못함 | 해결 | I8 세 번 모두 `mcp-no-tools`에서 실패. "수행한 검증" 4의 순서 논리. r2의 탐침 P1에서 본 것(닫기 전에 사건 스트림이 `Ended(StdoutClosed)`로 끝남)이 그대로 이 시험의 실패 조건이다: 확인 알림 없이 사건이 끝나면 거짓이다 |

## 수용 기준과 수정 전달 대조

| 항목 | 판정 | 근거 |
|---|---|---|
| 수정 전달 r3 결정 1(확인할 동작 그대로) | 충족 | 준비 뒤에도 stdin이 열려 있고 대역은 명시적 닫기 뒤에 끝난다는 것을, 대역이 준비 뒤의 답을 실제로 받았다는 확인으로 본다 |
| 결정 2(I8에서 실패, 적어도 `mcp-no-tools`) | 충족 | 위 변이 |
| 결정 3(결정적) | 충족 | sleep, 타이머, 생존 관찰, 재시도가 없다. 순서는 메시지의 차례와 poll의 차례로만 정해진다("수행한 검증" 4). 되풀이 다섯 번과 I8 세 번이 같았다 |
| 결정 4(대역 쪽 변경) | 충족 | 새 메시지 셋이 README에 대역 자신의 계약으로 적혀 있고 hilbench의 동작이라고 주장하지 않는다. 목록과 검사 응답은 그대로다. 대역 자신의 시험이 같은 순서를 고정한다(DA). 새 시나리오나 프로세스는 없다 |
| 결정 5(해석기는 고치지 않음) | 충족 | `crates/hbs_hilbench`의 diff 없음 |
| 지시서 수용 기준 1~14 | 충족 유지 | r2 리뷰의 대조 그대로다. r3는 `assert_outcome`, `assert_inspection`, `assert_ready`, `assert_unavailable`, 시나리오 목록을 바꾸지 않았다. gate에서 30행이 모두 통과했다 |

## 매니저가 물은 것

1. **F1이 풀렸는가**: 풀렸다. I8을 다시 걸면 세 번 모두 `mcp-no-tools`가 실패한다. r2의 탐침 P1에서 본 것과도 맞는다.
2. **결정적인가**: 그렇다. 근거는 "수행한 검증" 4. I8에서 통과하는 순서도, 변이 없이 실패하는 순서도 찾지 못했다. 되풀이해도 같았다(N1~N5, I8 ×3).
3. **대역 쪽 변경**: 결정 4의 대조와 같다. 다른 시나리오의 출력은 바뀌지 않았다(대역의 바뀐 갈래는 `mcp-no-tools`의 목록 뒤뿐이다).
4. **나머지 세 행**: 수정 전달이 요구한 범위("적어도 `mcp-no-tools`")는 충족한다. 다만 같은 회귀가 그 세 행에서만 나는 길이 있고, 지금은 어느 시험도 잡지 않는다(관찰 1).
5. **다른 시나리오의 기대와 단정**: 그대로다. r3 diff는 사건 구동, 확인, `mcp-no-tools`의 새 단정, `ended_before_close` 삭제뿐이다. 지운 단정은 r2 F1이 "증거가 되지 못한다"고 적은 그 단정이다.
6. **남는 것과 시간**
   - 남은 프로세스와 폴더: gate와 모든 변이 뒤에 0개.
   - 시험 시간: 계약 시험 6.26초(gate), 대역 패키지 합 41.22초.
   - 프로세스 수: 계약 시험이 띄우는 프로세스는 r2와 같은 31개다. 새 메시지는 기존 `mcp-no-tools` 세션 안에서 오간다.

## 결함

없음.

## 관찰(결함 아님)

1. **도구는 있으나 schema 문제인 세 행의 stdin 유지는 어느 시험도 잡지 않는다**(물은 것 4)
   - 변이 I9: 해석기가 검사 도구의 schema 문제(`Shape`, `ArgumentAbsent`, `UnsupportedRequired`)일 때만 준비 도중 stdin을 닫는다. 준비 상태는 둔다.
   - 계약 시험은 통과한다. `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties` 세 행은 준비 성공, 검사 거절, 목록 보존, 닫은 뒤 exit 0만 단정한다. 대역은 EOF에서 0으로 끝나므로 이 회귀와 구별되지 않는다.
   - 해석기 자신의 시험(`hbs_hilbench` lib, T036)도 통과한다.
   - 수정 전달 결정 2가 요구한 것은 `mcp-no-tools`이므로 이 작업의 결함으로 세지 않았다. 접점 7 문서 10.1의 "개별 도구의 부재·schema 문제는 준비 전체 실패가 아니다"와 "다른 기능과 stdin은 유지한다"(9.2)를 지키는 시험이 schema 문제 쪽에는 없다는 사실이다. 어느 작업에서 다룰지는 매니저가 정할 일이다.
2. **계약 시험은 대역이 순서를 지킨다고 믿는다**: DA와 I8을 함께 걸면 계약 시험이 통과한다. 대역이 확인 알림을 일찍 내는 회귀는 대역 자신의 시험이 잡는다(DA). 두 시험이 함께 돌 때 보장이 선다. 설계로 받아들일 만하다.
3. **시험 쪽 대기 상한**: r2 관찰 1 그대로다(수정 전달 r3가 뒤 작업으로 보류했다). 새 확인 함수(`confirm_ready_input`)도 상한 없이 사건을 기다린다. 대역이 살아 있으면서 확인 알림을 보내지 않으면 끝나지 않는다. 다만 I8처럼 stdin이 닫힌 경우에는 대역이 EOF로 끝나므로 시험은 실패로 끝난다(이 리뷰에서 매달린 실행은 없었다).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부다(r2 리뷰와 같다). 새 메시지 셋은 대역의 계약이고 hilbench의 동작이 아니다.
- 실행 기능(시작, 조회, 취소)의 계약 시험. T037 뒤의 범위다.
- 백업 권한이 켜진 맥락의 r3 실행("수행한 검증" 6의 이유).

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase af776ea664cc019e93911972f463fe207d20e284`이고, 시간은 08:45:58~08:47:48(110초)이다. 시험 줄은 줄였다(모두 ok).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 7c0d3174a01c0e3790f025b2b6bba32e83ea7b2b HEAD
> git merge-base --is-ancestor af776ea664cc019e93911972f463fe207d20e284 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md; change-base=af776ea664cc019e93911972f463fe207d20e284
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
[gate] START tests
…
     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-3706089b6afc623a.exe)

running 2 tests
test invalid_executables_are_rejected_before_any_mcp_process_launch ... ok
test every_mcp_scenario_obeys_the_independent_inspection_contract ... ok

…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-d4149cb967524f46a3e46f7f8f98133c.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

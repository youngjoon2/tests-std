# T060 r1 리뷰
- task: T060-test-drive-race | round: 1 | reviewed_commit: fc67f6b8a3562833475f5d90a096abb64fe26e23
- main_at_review: b94f03ad3cd3631ef4287bd880d1be98f61db251 | merge_tree: 47a3acbefea5857b6111c040798ee797f5f311cb | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 d9a1114 위의 커밋 하나(fc67f6b). 지시서는 매니저가 썼다. 나는 이 경합을 T049 리뷰에서 처음 보고했을 뿐 지시서 초안을 쓰지 않았다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 12.6 GiB였다.
   - `switch --detach b94f03a`(T056 병합 뒤의 main), `merge --no-ff --no-edit fc67f6b`. 충돌은 없다. 시험 병합 커밋은 `4f6b9c9`, 트리는 `47a3acbe`다.
   - main의 gate 사본으로 돌렸다(`-ChangeBase b94f03a…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`이 `hbstudio env OK`(1.98.1, msvc)를 냈다.
   - 결과: PASS, exit 0, 통과한 시험 509개, 12:54:59~12:56:41(102초). 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개다.
2. **바뀐 경로**: 3개(+203 −12). `crates/hbs_hilbench/src/` 아래 `inspect_tests.rs`, `job_tests.rs`, 새 `drive_tests.rs`(`inspect_tests.rs` 안에서 `#[path]`로 들어간다)다. 제품 소스, `lib.rs`, 매니페스트, lock, 시험 감독(`hbs_rpc/tests/support`)은 바뀌지 않았다.

## 물은 것에 대한 확인

1. **재현이 결정적이다.**
   - `drive_tests::response_before_ping`은 진짜 `McpEvents`를 감싼다.
     - ping 답의 사건이 응답보다 먼저 오면 그 원문과 쓰기 결과를 그대로 붙잡는다.
     - 응답 future가 끝난 것을 본 뒤에 내보낸다.
     - 응답이 준비된 뒤에는 한 번의 `Pending`/wake 경계를 반드시 거친다(`release_scheduled`).
   - 응답을 감싼 future가 "사건이 응답보다 먼저 전해지지 않았음"을 단정한다(`ping event delivered before response`). 그래서 이 도우미를 쓰는 실행은 매번 응답이 먼저인 순서다.
   - 시각, sleep, 부하, 제품 hook이 없다. 성공 사건을 지어내지 않는다.
   - **고치기 전 drive에서 실패한다.** 변이 OLD: `drive_until`이 응답이 준비되면 사건과 관계없이 바로 끝나게 했다(옛 `drive`의 알고리즘).
     - 두 peer 시험이 각각 5번 중 5번 원래 단정(`events.iter().any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))`)에서 실패했다.
     - 메모리 시험 셋 가운데 둘(`ready_response_waits_for_matching_ping_across_pending`, `closed_stream_names_the_missing_ping_event`)도 실패했다.
   - 고친 코드로 두 peer 시험을 각각 20번 돌렸고 모두 통과했다. 메모리 시험 셋도 통과했다.
2. **두 시험의 단정은 약해지지 않았다.**
   - 원래의 `ServerRequest { reply: Ok(()) }` 단정은 그대로다.
   - 기다리는 사건은 메서드 `ping`과 id `server-ping`으로 찾는다. 쓰기 결과는 보지 않으므로 실패한 쓰기도 그대로 들어가고, 원래 단정이 판정한다.
   - 변이 IDANY(id를 보지 않고 아무 ping이나 받음): `ready_response_waits_for_matching_ping_across_pending`이 실패한다. 다른 ping으로 기다림이 끝나지 않는 것을 시험이 잡는다.
   - job 시험은 prepare·inspect·get·cancel에서도 그 호출의 ping을 기다린다(`drive_ping`). 앞 호출의 늦은 ping이 start의 단정을 대신 채우는 길을 막아 더 엄격해졌다.
   - 응답 값과 원문, 요청 기록, 호출 수의 단정은 바뀌지 않았다.
3. **사건이 끝내 오지 않으면 상한 안에서 원인이 보이는 실패다.**
   - 변이 HOLD: 응답이 준비된 뒤 도우미가 사건을 영원히 내보내지 않게 했다.
     - 30.4초에 실패했다. 감독의 `limit=30s … Err("deadline exceeded")`와 `drive: response ready; waiting for Some("server-ping reply write completion"); observed=[]`가 남았다.
     - 남은 프로세스는 0개였다. 보고서의 30.03초와 맞는다.
   - 스트림이 사건 없이 끝나면 그 자리에서 사건 이름이 든 panic이다(`closed_stream_names_the_missing_ping_event`).
   - 진단 출력은 `writeln!`의 오류를 버려 그 자체가 panic이 되지 않는다(T056의 교훈과 같다).
4. **같은 drive를 쓰는 다른 단정을 빠짐없이 봤다.**
   - `hbs_hilbench`의 세 시험 파일에서 `drive`의 결과 가운데 사건 목록(`.1`)을 쓰는 곳은 두 시험(inspect 382·408행, job 113·117행)뿐이다(검색). 나머지 호출은 모두 응답만 쓴다(`.0`).
   - 보고서의 조사 표와 같다.
   - 접점 10 문서에는 서버 요청 답의 쓰기 완료 사건과 다른 요청의 응답 사이의 순서를 약속하는 문장이 없다(`Receipt`는 그 쓰기의 완료나 실패, `McpEvents`의 `ServerRequest`는 답한 뒤의 원문과 쓰기 결과). 제품을 고치지 않은 결정 1과 맞는다.

## 변이 시험

시험 실행 파일(`cargo test -p hbs_hilbench --lib --no-run -j 4`로 만든 것)을 직접 불렀다. 시각은 12:57:14~12:58:21이고, 매번 `git checkout`으로 원본을 되돌렸다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| BASE | 없음 | 메모리 시험 3 통과. 두 peer 시험 각 20번 모두 통과 |
| OLD | 응답이 준비되면 바로 끝냄(옛 drive) | 두 peer 시험 각 5번 중 5번 실패. 메모리 시험 둘 실패 |
| IDANY | 기다리는 ping을 id 없이 찾음 | 메모리 시험 하나 실패 |
| HOLD | 응답 뒤 사건을 내보내지 않음 | inspect 시험이 30.4초에 상한 실패, 진단 남음 |

## 결함

없음.

## 관찰

1. **두 peer 시험은 이제 늘 "응답이 먼저"인 순서로만 돈다.**
   - 사건이 먼저 오는 자연스러운 순서는 메모리 시험 `earlier_ping_is_retained_until_response_ready`가 덮는다.
   - 실제 상대와의 자연 순서를 따로 보는 시험은 없다. 같은 단정이 두 순서에서 다 통과해야 하므로 지금은 문제가 없다.
2. **다른 패키지의 비슷한 drive**(이 작업의 범위 밖. 실행으로 확인하지 않았다)
   - 대역의 계약 시험 `crates/hbs_hilbench_double/tests/inspect_contract.rs`의 `drive_to_boundary`도 응답 future가 준비되면 바로 끝난다. `mcp-ping` 시나리오에서 모은 기록의 ping 사건 수를 단정한다(`pings.len() == 1`, 867행 무렵).
   - `hbs_agent`의 `tests/acp_support/mod.rs`의 `drive`는 반대로 사건을 먼저 비우고 응답을 본다. 비운 뒤 응답을 보기 전에 온 사건은 그 호출에서 빠질 수 있다.
   - 같은 꼴의 드문 실패가 보이면 먼저 이 둘을 볼 자리다.
3. 보고서의 "T049 리뷰 파일이 없다"는 그 시각의 사실이다. 그 파일은 12:5x에 생겼고, 관찰 5에 이 경합의 재현 조건과 관측을 적었다.
4. gate의 시험 수 509개는 개발자의 504개(기준 d9a1114)와 다르다. 기준의 차이(T056 병합)다.

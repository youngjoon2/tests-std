# T048 r1 리뷰
- task: T048-run-contract | round: 1 | reviewed_commit: bb15c20aa4ecaccf8ad1b9b9791debb4d0aa817a
- main_at_review: f5645e4c112eaed20d948c6a9ed6fb603d5ff5b5 | merge_tree: 14a0c8c5ba2846d17c725dcadc38b9086a0bc630 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 29ed732 위의 커밋 하나(bb15c20). 지시서는 reviewer-hbstudio-1의 메모를 매니저가 옮긴 것이다.

대역의 계약이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 13.1 GiB였다.
   - `switch --detach f5645e4`, `merge --no-ff --no-edit bb15c20`. 충돌은 없다. 시험 병합 커밋은 `87e1ef2`, 트리는 `14a0c8c5`다.
   - main의 gate 사본(T049의 것, blob a06ad12)으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0. Paths 16개 승인, 통과한 시험 539개, 13:35:42~13:37:50(128초), 최소 여유 commit 11.5 GiB
   - 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개다.
2. **바뀐 경로**: 16개(+1446 −147). 대역의 `src/` 셋, `tests/` 넷, `tests/support/` 넷, `README.md`, 해석기의 `session.rs`·`summary_tests.rs`, 접점 7 문서다. 매니페스트와 lock은 바뀌지 않았다.

## 물은 것과 지시서의 요구

1. **개발 전용 규칙 6**
   - 대역의 `src/`는 해석기를 쓰지 않는다. 바뀐 것은 다음이고 응답은 모두 손으로 쓴 원문이다.
     - 목록에 없는 실행 도구의 `-32602 "Unknown tool"`(`mcp.rs`, `mcp_responses.rs::advertises_job`)
     - 새 시나리오 열과 `error` terminal(`job.rs`)
     - schema 세 행의 목록 뒤 경계와 ping
   - gate의 개발 전용 검사가 통과했다. 대역의 일반 의존은 `serde_json` 하나다(보고서의 `cargo tree` 원문).
   - `tests/run_contract.rs`는 해석기의 공개 표면과 시험 지원 모듈만 쓴다. 대역의 내부나 해석기의 fixture를 쓰지 않는다. 기대값은 README와 가정 행의 글자를 그대로 적었다(FX-3, TS-5).
2. **새 감독**(`tests/support/bounded.rs`, `job_object.rs`. `hbs_rpc`에 의존하지 않음)
   - 작업자를 새 Job에 넣은 뒤에야 stdin 장벽을 연다. 그래서 작업자가 띄우는 대역도 모두 그 Job에 든다.
     - Job은 kill-on-close(0x2000)이고 completion port가 붙어 있다.
     - FFI의 구조체 배치(`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, 정보 종류 9와 7)는 Windows의 정의와 맞는다.
   - 작업자의 stdout과 stderr는 파일로 바로 간다(T056의 교훈). 진단 쓰기의 실패는 결과를 바꾸지 않는다(시험 있음).
   - 상한
     - 작업자 전체 60초, Job 회수 10초다.
     - 성공과 실패 모두 자기 Job을 회수한다.
     - 진입 기록 `entered`가 없으면 exit 0이어도 실패다(0개 시험 방지).
   - 실패하면 케이스 폴더를 남기고, 성공하면 지운다.
3. **TS-12**
   - 네 시험 모두 `directory::new`로 `target\` 아래에 새 이름을 배타적으로 만든다. 이름이 겹치면 다음 접미사로 넘어가고 기존 폴더를 열지 않는다. 안쪽 폴더는 자기 폴더 안에서만 만든다.
   - 충돌 시험(`collision_preserves_previous_contents_and_success_removes_own_directory`)이 네 실행 파일에 모두 든다.
   - 네 fixture의 `Drop`은 `std::thread::panicking()`이면 지우지 않는다. 되감기 중의 이중 panic이 없다(T051 F1과 다르다).
4. **사건 순서**(T060): 보고서의 설명대로, 사건을 단정하는 곳은 닫기 뒤 스트림을 끝까지 모은 다음이다. 응답과 ping 답 사이의 도착 순서에 기대지 않는다(코드를 읽어 확인).
5. **결정 8**
   - `SessionReady.summary_contracts`(= `Feature::Summary.contracts()`)를 더했다. 준비 결과만으로 요약 사용 불가의 근거(HC-223·224 포함)를 얻는다.
   - `ready.contracts`와 다른 네 기능은 그대로다.
   - 접점 7 문서 11.1·11.5절에 적었다. T041 r1 F1이 풀렸다.

## 변이 시험

`cargo test -p hbs_hilbench_double -p hbs_hilbench -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(13:38:23~13:45:23). 매번 `git checkout`으로 되돌렸고, 매번 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| D1 | 대역이 목록에 없는 실행 도구도 실행(T037 F1로 되돌림) | 잡힘: `unadvertised_execution_tools_are_unknown_tools` 등 |
| D2 | `job-terminal-error`의 상태를 `failed`로 | 잡힘: `every_run_scenario_obeys_the_independent_contract` |
| D3 | `job-start-tool-error-success`의 `isError`를 거짓으로 | 잡힘: 같은 시험 |
| I1 | `summary_contracts`를 공용 목록으로 | 잡힘: 해석기의 `summary_schema_defects…`와 실행 계약 |
| I2 | 해석기가 모르는 상태를 terminal로 | 잡힘: 해석기 시험 셋과 실행 계약 |
| I9 | 검사 schema 세 경우에만 준비 안에서 stdin을 닫음 | 잡힘: 해석기의 stdin 시험 셋과 `every_mcp_scenario_obeys_the_independent_inspection_contract` |
| S1 | 대역이 정상 시작에 답하지 않음 | 잡힘: 실행 계약이 60.02초에 상한 실패(exit 99, 마지막 대기 `run_contract.rs:478`의 `StartOutcome`). 직접 job 시험들은 줄마다의 10초 상한으로 실패 |

## 결함

없음.

## 관찰

1. **감독은 성공한 시험 뒤에도 Job을 회수한다.** 그래서 시험이 대역을 남겨 두는 회귀가 있어도 그 시험은 통과한다. 지시서의 "띄운 대역은 남지 않는다"는 회수로 지켜지지만, 남겼다는 사실을 잡지는 않는다. 해석기는 `Cooperative`로 닫고 종료를 기다리므로 지금은 문제가 없다.
2. 검사 schema 세 행(`mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)은 이제 목록 뒤에 경계와 ping을 보낸다. 대역의 동작이 바뀐 것이고 README에 적혀 있다.
3. 수용 기준 7의 "결과 불명 뒤 다시 보내지 않음"은 같은 세션의 다음 조작이 busy를 받지 않는 것으로 본다(대역이 받은 것을 기록하지 않음). 지시서가 허용한 방식이다.
4. 시험 수 539개는 개발자의 522개(기준 29ed732)와 기준이 달라서 다르다.

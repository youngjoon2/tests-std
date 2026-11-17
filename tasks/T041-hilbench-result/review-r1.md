# T041 r1 리뷰
- task: T041-hilbench-result | round: 1 | reviewed_commit: f17b407fd1819ff9469a577b9e7ea4b22dd66d20
- main_at_review: e03d6a80b7154cdd617806c5e2c11f97115391e5 | merge_tree: 69ccae617fb3d5e9135edba2db2f08a343f12087 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 cda7561 위의 커밋 하나(f17b407). 지시서는 reviewer-hbstudio-1의 초안이다.

결과 요약은 가정 행(HC-215·216·223·224)대로의 해석이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 12.1 GiB였다.
   - `switch --detach e03d6a8`, `merge --no-ff --no-edit f17b407`. 충돌은 없다. 시험 병합 커밋은 `e67bbcf`, 트리는 `69ccae61`이다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase e03d6a8…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`(1.98.1, msvc)가 나왔다.
   - 결과: PASS, exit 0. 통과한 시험은 478개(실패 0, ignored 0)다. 보고서의 gate 출력에는 이 수가 없다. 시간은 09:52:47~09:55:13(146초)다.
   - `hbs_hilbench` lib 시험은 22개(새 peer 시험 6개 포함), 새 `tests/summary_decode.rs`는 8개다. 보고서의 수와 같다.
   - 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개였다.
2. **바뀐 경로**: 15개(+1376 −4). `crates/hbs_hilbench/` 아래 14개와 `docs/interfaces/hbs_hilbench.md`다. 매니페스트, lock, 가정 대장은 바뀌지 않았다. 의존도 그대로다(`hbs_rpc`, `hbs_catalog`, `serde_json`, 시험용 `futures`).
3. **구현을 읽기 전에 문서에서 정한 기대**
   - 근거: HC-216·223·224, 문서 04 §3 L41~42와 §5 L74, 문서 05 §4~§7, 지시서의 결정 A~E와 수용 기준.
   - 도구 확인: `hilbench_result_summary` 하나, properties에 `job_id`, required에 모르는 키가 없을 것(HC-216). 그 밖이면 요약만 사용 불가다.
   - 요청: terminal(passed, failed, error, cancelled)로 관측된 job에만 `{"job_id": 원문}` 하나를 한 번 보낸다(HC-223, 결정 C). queued, running, cancelling, 모르는 상태는 보내지 않는다.
   - 해석: 여섯 키 모두 선택이다. 없으면 제공 안 됨, null이나 타입 오류면 요약 전체가 형태 오류다(HC-224, 결정 D). 실행 TC 수는 `test_cases`가 배열일 때 그 길이뿐이다.
   - 이유: 빈 TC, TC 수 없음, 판정 없음, 보고 미완과 그 없음, 파일 없음과 모름, 경고, job 상태가 passed가 아님, 그리고 늘 드는 여섯 종류의 획득 불가다(결정 A·E).
   - 구현은 이 기대와 모두 맞는다.

## 물은 것에 대한 확인

1. **요약 요청은 terminal 조회에만, 한 번만 나간다.**
   - `Session::result_summary(&JobSnapshot)`의 순서는 기능 확인(`job_tool`), 그다음 `status.is_terminal()`이다. terminal이 아니면 `JobNotTerminal`로 보내기 전에 끝난다. 그 뒤 `wire::feature_call`을 한 번 부른다.
   - 큐에 넣기가 실패하면 그 오류를 그대로 future의 결과로 돌린다. 다시 보내는 길, 조회를 더 보내는 길, 다른 도구로 가는 길이 코드에 없다.
   - `is_terminal`은 Passed, Failed, Error, Cancelled뿐이고 Unknown은 들지 않는다.
   - 시험이 확인한다:
     - active 셋과 모르는 상태 하나에서 송신 0
     - terminal 넷에서 각 한 번(전체 tools/call 4)
     - 받은 쪽 기록의 인자 바이트 비교
     - 실패 아홉 갈래(응답 없음, JSON-RPC 거절, 형태 오류, MCP 형태 오류, isError, not_found, unknown_job, 모르는 code, `data:{}`)에서 각 송신 1
   - 변이 M02(terminal 확인 끄기), M03(Unknown을 terminal로), M04(같은 요청을 한 번 더)가 모두 잡혔다.
2. **종합 판정이 없고, 없는 값이 채워지지 않는다.**
   - 공개 결과(`ResultSummary`, `SummaryFacts`, `SummaryRun`, `SummaryFile`)에 통과나 실패의 값이 없다. `run.passed`는 `Option<bool>` 원래 값이다.
   - `executed_tc_count()`는 `test_cases.map(len)`이라 부재는 None, 빈 배열만 Some(0)이다. 부재는 `ExecutedTcCountNotProvided`, 빈 배열은 `NoExecutedTestCases`로 갈린다.
   - `Default`나 `unwrap_or`로 채우는 자리가 없다(검색).
   - 변이 M05(빈 TC 이유 빼기), M06(부재를 0으로), M16(판정 부재를 true로 채우기), M10(reporting_complete의 null·타입 오류를 부재로)이 모두 잡혔다.
3. **획득 불가 여섯 종류는 늘 드러난다.**
   - `ResultSummary::new`가 `files`와 무관하게 여섯 값(`NoRetrievalToolAssumed`)을 `unavailable`에 두고, 같은 값을 `limitations` 끝에 더한다.
   - `UnavailableContent::contracts()`는 요약 근거 목록이고 HC-216이 든다.
   - 파일 이름은 `ContentKind`와 맞추지 않는다(`files`는 이름을 키로 하는 원문 맵).
   - 시험은 `exists` 참과 거짓 모두에서 여섯 값과 HC-216을 확인한다. 변이 M12(limitations에서 빼기)가 잡혔다.
4. **수용 기준 15(stdin)**
   - 변이 M01: 준비가 끝난 직후, 검사 도구가 `Shape`·`ArgumentAbsent`·`UnsupportedRequired`인 세 경우에만 `close_stdin()`을 부르게 했다.
   - `hbs_hilbench`에서는 새 시험 셋(`inspect_*_keeps_stdin_open_after_prepare`)만 실패했다. 기존 시험은 모두 통과했다.
   - 같은 변이에서 대역 패키지(`hbs_hilbench_double`)의 시험 30개는 모두 통과했다. 지시서의 전제("지금은 … 대역의 계약 시험도 그 변경을 잡지 못한다")가 맞고, 새 시험 셋이 이 변경을 잡는 유일한 시험이다.
   - 되돌리기는 `git checkout -- crates/hbs_hilbench/src`로 했다. 매 실행의 cargo 기록에 `Compiling hbs_hilbench`가 있어 다시 컴파일된 것을 확인했다(아래 변이 표의 "컴파일" 칸).
5. **공용 근거 목록을 되돌린 설계 판단**
   - 기존 시험은 바뀌지 않았다. `inspect_tests.rs`, `job_tests.rs`, 대역 패키지에 diff가 없다.
   - 대역의 `tests/inspect_contract.rs`가 `ready.contracts`와 연결·준비 오류의 근거를 정확한 목록(`SESSION_DOCUMENTED`, `SESSION_ASSUMED`)과 같은지 본다. 그래서 공용 목록을 넓히면 이 지시서의 경로 밖 시험이 실패한다. 보고서의 설명과 같다.
   - 요약 결과의 모든 갈래(`SummaryOutcome::contracts()`), `JobResponse.contracts`, `Feature::Summary.contracts()`, 획득 불가 값, `result_summary` 호출의 `Unavailable`에는 HC-215·216·223·224와 HC-091·112·113·120·121이 든다. 상태는 모두 미검증이다. 변이 M08(HC-223 빼기)이 넷의 시험에서 잡혔다.
   - 빠진 자리가 하나 있다. 준비 결과에 실린 요약의 사용 불가다(F1).
6. **연동 문자열과 fixture**
   - `hilbench_result_summary`와 SUMMARY의 키 일곱(`run`, `test_cases`, `command_results`, `reporting_complete`, `warnings`, `files`, `exists`)은 `src/wire.rs`에만 있다. `passed`는 job 상태와 같은 상수를 쓴다.
   - `summary.rs`, `session.rs`, `job.rs`의 시험 아닌 코드에 그 문자열이 없다(검색).
   - 대역 패키지에 `hbs_hilbench/fixtures`나 `summary-*.json`을 읽는 곳이 없다. 대역의 `job-summary-*`는 자기 시나리오 이름이다. `hbs_hilbench`는 대역에 의존하지 않는다(매니페스트).
7. **새 peer 시험의 상한과 폴더(TS-11, TS-12)**
   - 새 peer 시험 여섯은 모두 첫 줄에서 `bounded::supervise("inspect-tests")`를 부른다(T040의 감독).
     - 감독은 `--exact <이름>`으로 자기 하나를 띄우고, 케이스 상한은 30초, 회수 상한은 10초다.
     - 들어온 이름을 기록해 0개 시험의 통과를 막는다.
   - 케이스 폴더는 `target\inspect-tests` 아래에 새로 만든 이름이다(`create_dir`, 충돌이면 다른 이름). peer 폴더는 그 안에 생기고, 성공하면 케이스 폴더째 지운다. 실패한 케이스만 남는다.
   - 해석 시험 8개는 프로세스를 띄우지 않는다. 새 시험 파일에 sleep이나 Duration이 없다.
8. **설명 문서와 가정 대장**
   - 4절의 경로 표기: `$`, 점과 escape를 푼 키, `[index]`, text 안 envelope의 새 `$`, carrier `$.result.content[0].text`, 도구 목록 `$[0]…`가 코드의 `object`·`array`·`tool_envelope`·`feature_tool`이 만드는 글자와 같다. 겹친 키의 경로가 객체를 가리키는 것도 같다.
   - 10절 머리는 "결과 요약은 11절"로 범위를 고쳤다.
   - 11절의 표면, 순서, 갈래, 키 읽기 표, 이유의 순서(TC 수, 판정, 보고, 파일 이름순, 경고, job 상태, 자료 종류)가 코드와 같다. "호출자가 가정하면 안 되는 것" 여섯이 다 있다.
   - 가정 대장은 diff가 없다. 행 상태를 바꾸지 않았다.
   - 맞지 않는 것은 11.5절의 한 문장이다(F1).

## 변이 시험

`hbs_hilbench`만 대상으로 한 번에 하나씩 `cargo test -j 4 --locked --no-fail-fast -p hbs_hilbench`를 돌렸다. 09:59:07~10:02:29에 18번, 10:03:30~10:04:18에 6번, 10:05:07~10:05:50에 M01을 대역 패키지(`-p hbs_hilbench_double`)로 한 번이다. 매번 실행 전에 `git checkout`으로 원본을 되돌렸다. 매 실행 뒤 남은 프로세스는 0개였다. 원본(BASE)은 여섯 번 모두 통과했다.

| 변이 | 바꾼 것 | 결과 | 실패한 시험 |
|---|---|---|---|
| M01 | 준비 직후 검사 schema 문제 셋에서만 stdin 닫기 | 잡힘 | 새 stdin 시험 셋. 대역 패키지 30개는 통과 |
| M02 | terminal 확인 끄기 | 잡힘 | `summary_requires_terminal…` |
| M03 | Unknown을 terminal로 | 잡힘 | `summary_requires_terminal…`과 기존 job 시험 둘 |
| M04 | 같은 요약 요청을 한 번 더 보내기 | 잡힘 | `summary_requires_terminal…`, `summary_failures…never_retry` |
| M05 | 빈 TC에서 `NoExecutedTestCases` 빼기 | 잡힘 | `every_missing_or_incomplete_fact…` |
| M06 | `test_cases` 부재를 수 0으로 | 잡힘 | 해석 시험 둘과 peer 시험 하나 |
| M07 | `exists` 부재를 있음으로 | 잡힘 | `every_missing_or_incomplete_fact…` |
| M08 | 요약 근거에서 HC-223 빼기 | 잡힘 | peer 시험 셋과 속성 시험 |
| M09 | `unknown_job`을 그 밖의 거절로 | 잡힘 | 해석 시험과 peer 시험 각 하나 |
| M10 | `reporting_complete`의 null·타입 오류를 부재로 | 잡힘 | `every_known_type_and_null_error…` |
| M11 | job 상태가 passed가 아닌 이유 빼기 | 잡힘 | `summary_facts_preserve…` |
| M12 | 획득 불가를 limitations에서 빼기 | 잡힘 | 해석 시험 셋 |
| M13 | 빈 `warnings`도 경고 있음으로 | 잡힘 | `summary_facts_preserve…` |
| M14 | 요약 도구를 `job_id` property 없이 허용 | 잡힘 | `summary_schema_defects…` |
| M15 | isError 안의 not_found를 NotFound로 | 잡힘 | `summary_rejections_carriers…` |
| M16 | `run.passed` 부재를 true로 채우기 | 잡힘 | `every_missing_or_incomplete_fact…` |

모든 실행의 cargo 기록에 `Compiling hbs_hilbench`가 한 번씩 있다(원본을 바로 다시 돌린 두 번은 0이고 그대로 통과).

## 결함

### F1 경미: 준비 결과에 실린 요약의 사용 불가에 그 판정의 근거 행이 없다

- **자리**
  - `crates/hbs_hilbench/src/session.rs`의 `prepare_inner`: `SessionReady.summary`에 `feature_tool(&list, Feature::Summary)`의 결과를 싣는다. 함께 실리는 근거는 `contracts: wire::session_contracts()`다.
  - `crates/hbs_hilbench/src/wire.rs`의 `session_contracts`: `inspect_contracts`와 `job_contracts`의 합이다. HC-223·224와 HC-091·112·113·120·121이 없다.
  - `docs/interfaces/hbs_hilbench.md` 11.5절: "준비의 도구 확인은 그 목록의 HC-216에 해당하고, SUMMARY 내용의 HC-223·224 등은 요약 기능별 근거에 붙인다."
- **결함**
  - 요약 도구의 `ArgumentAbsent("job_id")`와 `UnsupportedRequired` 판정은 "인자가 `job_id` 하나"라는 HC-223의 가정에 기댄다.
  - 그런데 그 판정이 처음 드러나는 준비 결과의 근거 목록에는 HC-223이 없다. 요약의 다른 근거 행도 없다.
  - 수용 기준 11("결과 요약의 모든 갈래와 사용 불가가 근거 목록을 가진다. HC-215·HC-216·HC-223·HC-224 … 이 든다")은 `result_summary`를 부른 뒤의 `Unavailable`에서만 맞는다.
  - 11.5절은 준비의 확인이 HC-216에 해당한다고 적어 이 빠짐을 설명으로 굳힌다. 11.1절의 `SessionReady.summary` 줄과 11.5절 어디에도 그 사용 불가의 근거를 `Feature::Summary.contracts()`에서 얻으라는 말이 없다.
- **실패 방식**
  - 도구 목록에 `hilbench_result_summary`가 있으나 properties에 `job_id`가 없다.
  - `prepare()`는 `ready.summary = Err(ArgumentAbsent("job_id"))`, `ready.contracts`는 위의 공용 목록을 준다.
  - 준비 결과로 "결과 요약 사용 불가(인자 job_id 없음)"를 그리는 호출자는 그 근거로 HC-223이 없는 목록을 보인다. 그 판정이 기댄 가정이 틀렸을 때 화면에서 짚을 행이 없다.
- **확인**
  - 코드를 읽어 확인했다(`session_contracts`의 구성과 `job_contracts`의 행 목록).
  - 대역의 `tests/inspect_contract.rs`가 `ready.contracts`를 정확한 목록과 비교한다(물은 것 5). 그래서 공용 목록을 이 지시서의 경로 안에서 바꿀 수 없다는 사정은 사실이다.

## 관찰

1. **한 번 나온 일시 실패**
   - 첫 M02 실행(09:59:36 무렵)에서, 변이와 관계없는 시험 둘이 함께 실패했다. 기대한 실패는 `summary_requires_terminal…` 하나였다.
     - 기존 `inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates`: 워커 exit 101, 2.9초
     - 새 `summary_tests::summary_schema_defects_disable_only_summary_and_preserve_all_other_calls`: 워커 exit 3221226505(0xC0000409), 5.0초
     - 둘 다 상한(30초)에 걸린 것이 아니다. 워커의 panic 문구가 기록에 없다. 같은 실행의 기대한 실패는 워커의 panic 문구가 기록에 남았다.
   - 남은 케이스 폴더를 보면 두 워커가 같은 시각(09:59:39.5~40.1) 무렵 fixture 도중에 멈췄다. 요약 시험은 다섯째 fixture의 기록이 다른 넷보다 짧다(763바이트, 다른 넷은 1022).
   - 다시 일어나지 않았다. 같은 M02를 두 번 더, 원본을 네 번 더 돌렸고, gate와 앞뒤 원본 두 번도 통과했다. 그 시각에 이 PC에서 다른 세션의 cargo와 회귀 스크립트가 돌고 있었다. 원인은 정하지 못했다.
   - 폴더는 review worktree의 `target\inspect-tests\case-61492-5-1794877176731948200`, `target\inspect-tests\case-61492-19-1794877177967537900`에 남겨 두었다.
2. **job 상태가 passed이고 `run.passed`가 거짓인 경우**
   - limitations에는 획득 불가 여섯만 든다. 둘이 어긋난다는 것은 `observed_job.status`와 `facts.reported_passed()`를 함께 볼 때만 드러난다.
   - 지시서 수용 기준 7의 목록대로이고, 11.4절도 "거짓인 run.passed는 제공된 사실"이라고 적는다. 모델 계층(R5)이 limitations만 읽어서는 이 어긋남을 볼 수 없다.
3. **"이유가 늘 있다"는 해석기의 출력에 대한 성질이다.** `ResultSummary`와 `SummaryFacts`의 칸이 모두 공개라 호출자는 빈 limitations나 다른 unavailable로 값을 만들 수 있다. 11.5절의 "빈 목록을 판정으로 쓰지 않는다"가 그 경우에도 같은 뜻이다.
4. 보고서의 gate 출력은 끝부분만 있어 시험 수가 보이지 않는다(위 1의 478개).

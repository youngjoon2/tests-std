# S2-N11 보고
- rev: 14 | package: S2-N11 | status: done
- branch: pkg/S2-N11 | commit: 00d4d2246e4e14dfb3a0884054efc6579c022b15 | gate: PASS

보고 파일 쓰기가 막혔다. 하네스가 이 에이전트의 보고 파일 쓰기를 거절했다("Subagents should return findings as text"). 그래서 `D:\hbstudio-wt\coord\packages\S2-N11\report.md`는 만들지 못했고, 그 파일에 들어갈 내용 전부를 아래에 적는다. 지시의 "파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다"에 따른 것이다.

## 변경 요약

### 본문

**커밋**
- `00d4d2246e4e14dfb3a0884054efc6579c022b15`: `S2-N11: 물결 3b, hbs_record (기록 부분 B의 접기, 판정과 종료 코드, 범위의 깊이)`. 부모는 base `1220610735b6286f0bab67338a9d940ef8da14bc`이다.
- 바뀐 경로 13개는 모두 `scope.txt`의 `path` 줄 안이다. gate의 Paths 단계가 허가했다.
- fixture와 기준 파일(`src/fixtures/**`, `fixtures/`)은 고치지 않았다. 작업 트리는 깨끗하다.

**한 일**

1. **`crates/hbs_record/src/fold.rs`를 다시 썼다.**
   - 열린 범위는 목록 하나로 쥔다: 테스트나 파일 범위 하나와, 그 안에 열린 `step`, `call`, 회차. fold는 되돌지 않는다.
   - 줄은 경로가 앞부분인 가장 안쪽의 열린 범위에 선다(6.5절 규칙 7).
   - 범위마다 판정 후보를 모은다(`Weighing`): 가장 무거운 후보(같은 무게면 그 후보를 준 줄의 번호가 앞선 것), 첫 미평가, 첫 건너뜀. 범위를 떠날 때 셋 다 부모로 간다.
   - 흐름 `port_lost`와 `file_setup_failed`는 오류이고, `skipped`는 건너뜀(이유)이다.
   - 엔진의 해제는 `engine_released`를 세우고, `done`이 아니면 정리 실패다(교환이 아니다).
   - `files`, `attachments`(`done`인 `attach`만)를 채운다. 떠나지 않은 범위는 오류다.
   - 깊이: 64겹째는 받고, 65겹째를 여는 `enter`는 `TooDeep`이다.
   - `FoldError::NotInThisStage`와 골격(`of_a_later_form`, `Refusal::Later`)을 없앴다.
   - `exit_code`의 규칙 4는 이제 "돈 테스트가 없다"(테스트가 없거나 모두 `Skipped`)다.
2. **`crates/hbs_cli/src/text.rs`**: `FoldError::NotInThisStage` 갈래 줄을 지우고, 그 위 주석의 "두 오류"를 "오류"로 고쳤다. 단위 시험 `the_fold_errors_of_contract_29c_name_their_line`에서는 그 갈래의 사례만 지웠다. 다른 갈래(S2-N12의 것)는 건드리지 않았다.
3. **시험**
   - 새 `tests/part_b/mod.rs`: 규칙 1~7의 표 사례 18개와, 옮긴 머리 멤버 시험 하나.
   - 새 `tests/part_b/properties.rs`: 속성 시험 둘.
     - 겹친 범위의 본문이 평평한 모형대로 접힌다.
     - 부분 B의 아무 줄이나 panic 없이 같은 답으로 접히고, 오류는 처음부터 본 첫 문제다.
   - 골격 시험 모듈 `tests/later_forms/`는 지웠다.
   - `tests/stage_two_runs/`에 둘을 더했다: `every_stage_two_record_folds_to_its_result_and_exit`, `every_cut_of_every_stage_two_record_is_incomplete_and_4`.
   - `tests/record_answers/`: 골격 시험을 본문 시험 `the_identity_read_and_a_refused_read_fold_as_reads_of_their_test`로 바꿨다.
   - 넘김 셋은 아래 "넘어온 것"에 있다.
   - `tests/properties/`의 `error_place`와 `check_error`에서 없앤 변형의 갈래를 지웠다. 컴파일이 요구한 맞춤이고 기대는 그대로다.
4. **문서**
   - `hbs_record.md`:
     - 상태 줄, 2절의 표면과 `FoldError` 글.
     - 6.1절의 차례와 표, 6.2절, 6.3절 규칙 5.
     - 6.4절을 "S2-N11이 접는다"로 바꿨다.
     - 6.5절의 머리와 규칙 1·6, 7절의 4행과 끝 글, 8절의 8, 9절, 10절의 행.
     - 12절에 S2-N11 문단을 더했다.
     - 14절의 29·30·39행을 고치고 새 41~53행을 더했다.
     - 15절, 16.5절의 읽기 10, 16.6절, 18.2절, 18.4절, 19.3절의 8, 19.4절의 1.
   - `hbs_cli.md` 8.4절에서는 `Fold(NotInThisStage { n })` 행만 지웠다.

**넘어온 것을 닫은 것**

1. **건너뜀 규칙**(결정 23절의 11)
   - 1단계 시험 `tests/exit/mod.rs`의 `no_test_is_3_and_the_weightless_words_are_0`에서 `Skipped` 행 둘의 기대만 0을 3(`NothingRan`)으로 바꿨다.
   - 근거: 부록 C 3.3.4 규칙 6, `hbs_record.md` 6.5절 규칙 6("판정이 `Skipped`인 테스트는 돌지 않았다. 돈 테스트가 없으면 3").
   - 미평가 행 둘과 판정 없음 행은 0 그대로다: 그 테스트는 돌았다.
2. **C14와 결정 40절의 5**: 무게 있는 후보가 없는 범위는 첫 미평가, 없으면 첫 건너뜀, 없으면 판정 없음이다. 1단계 시험 둘의 기대만 바꿨다.
   - `tests/verdicts/`의 `weightless_lines_give_no_verdict_and_no_check`: `NoVerdict`에서 `NotEvaluated(EarlierFailure)`로. `checks` 0과 나머지 사례는 그대로다.
   - `tests/properties/`의 `a_well_formed_record_folds_by_the_rules_of_its_lines`: 판정 모형 `expected`가 본문의 첫 미평가, 첫 건너뜀, 판정 없음의 차례를 준다.
   - 근거: `hbs_record.md` 6.3절과 19.3절의 8, 결정 39절의 7, 40절의 5. 기준 기록의 결과는 두 답에서 같다.
3. **골격을 없애는 자리**(결정 34절의 12): 위 한 일의 2와 4.
4. **결정 31절의 10**: 14절 39행을 `as: "unit"`(값의 글은 단위 기호)로 맞췄다. 같은 사실을 적은 4.5절 글머리, 10절 행, 16.5절 글머리도 맞췄다. 쓰고 읽는 본문은 S2-N12라고 적었다.
5. **`read_refused`와 `LineThrough`의 접기**(19.3절의 1, 2, 10)
   - 가드가 사전 조건 읽기를 거부한 동작은 다른 거부처럼 오류다. 거부된 읽기 자체도 `done`이 아닌 읽기다.
   - `event` 줄은 워터마크가 어느 꼴이든(`through`, `through_raw`, 없음) 어디든 서고 무게가 없다.

**계획과 달라진 곳과 이유**

1. **계약이 정하지 않은 자리**는 읽기로 골라 `hbs_record.md` 14절 41~53에 적었다(결정 17절). 새 판정 낱말이나 종료 코드는 없다. 결과를 정하는 읽기는 둘이다.
   - 45행: 같은 무게는 그 후보를 준 줄의 번호로 견준다. 자식이 떠난 때로 견주면 같은 기록의 판정이 범위의 겹침에 따라 달라진다.
   - 46행: 떠나지 않은 `step`, `call`, 회차는 테스트처럼 오류다.
2. **형식이 맞지 않는 `enter`와 `leave`는 `Misplaced`로 답한다**(42, 43, 49행).
   - 해당하는 것: 이유 없는 `skipped`, 제목 없는 테스트, 회차가 있는 테스트, 제목이나 회차가 있는 파일 범위, 열린 범위가 없을 때의 엔진 해제.
   - 이유: `FoldError`는 닫힌 열거라(C-5) 변형을 더하지 않았다. 또 결과가 지닐 수 없는 멤버를 소리 없이 빠뜨리고 접지 않으려는 것이다.
3. **`tests/later_forms/`를 `tests/part_b/`로 바꿨다.** 그것은 1단계 시험이 아니라 행 d3의 골격 시험이다.

## 수용 기준별 근거

1. **부록 C 3.3.6의 기록 부분**
   - `stage_two_runs::every_stage_two_record_folds_to_its_result_and_exit`: 일곱 기록마다 `fold(&events_<id>()) == Ok(result_<id>())`이고, 종료 코드가 `exit_<id>()`다(0, 0, 0, 1, 2, 1, 0).
   - `demo_fan_limit`: `stage_two_records::the_demo_fan_limit_record_is_three_lines_that_fold_to_a_refused_run`.
   - 꼬리 앞의 모든 자르기: `every_cut_of_every_stage_two_record_is_incomplete_and_4`.
   - 줄 꼴마다의 사례는 `tests/part_b/`에 있다:
     - 범위 셋의 겹침과 그룹 파일의 줄.
     - 같은 무게의 차례, 미평가·건너뜀·판정 없음의 차례.
     - 무게 없는 줄: `let`, 맞은 `wait until`, `resource` 아홉 꼴, `event` 셋, `subscribe`, `mark`.
     - 새 모드 다섯(`hold`, `through`, `notes`와 함께), 새 읽기 원인 넷과 읽기 인자.
     - 흐름 셋, `done`이 아닌 구독과 표시, 엔진 해제 세 꼴.
     - 파일 범위, 준비와 정리 안의 범위, 첨부, 끝나지 않은 범위.
     - `a_peer_faults`의 해제.
   - 제자리가 아닌 줄: `a_line_without_a_place_is_misplaced`의 `Misplaced` 사례 26개와, 어디든 서는 줄.
2. **범위의 깊이**: `part_b::the_scope_depth_bound_is_taken_and_one_past_it_is_too_deep`.
   - 64겹은 접히고 결과에서도 겹친다. 65겹째의 `enter`는 그 번호의 `TooDeep`이다.
   - 파일 범위를 바깥으로 해도 같다.
   - 같은 자리에서 자리가 틀린 `enter`는 `Misplaced`다: 자리를 먼저 본다.
3. **건너뜀 규칙과 그 넘김**: `exit::no_test_is_3_and_the_weightless_words_are_0`, `part_b::a_run_whose_tests_were_all_skipped_ran_nothing`, `part_b::the_flows_of_part_b_give_the_verdicts_of_rule_3`.
4. **`NotInThisStage` 없음, 하류, gate**
   - 크레이트의 `src/*.rs`와 `tests`에 `NotInThisStage`가 없다. `src/fixtures/results_b.rs`의 범위 밖 주석 한 줄만 남았다(요청 4).
   - 핵심 gate가 `hbs_record`, `hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_cli`로 통과했다.

**시험이 잡는 변이**
- `fold.rs`에 변이 열여섯을 하나씩 넣었다. 저마다 하나 이상의 시험이 실패하는 것을 보고 되돌렸다. 도구와 백업은 `D:\hbstudio-wt\n2\target\s2n11\`에 있고, 되돌린 뒤 `cmp`로 같음을 봤다.
- 처음에 하나가 살아남았다: 한 파일의 뒤 범위의 `setup_failed`를 합치지 않는 변이다. 그것을 잡는 사례(차례가 뒤바뀐 파일 범위)를 더한 뒤 잡혔다.
- 변이 목록은 `hbs_record.md` 12절에 있다.

## 설계 결정과 이유

1. **되돌지 않는 fold.** 열린 범위는 `Open { outer, inner }`로 쥐고, 자식의 결과는 떠날 때 부모에 붙는다. 그래서 깊이 상한은 결과의 drop과 비교에서만 되돎을 정한다(ER-5).
2. **후보의 꼴.** 범위의 판정은 부분 나무 전체의 후보를 한 번에 본 것과 같다. 속성 시험이 그 평평한 모형과 견준다.
3. **문맥.** 범위는 열릴 때 테스트 안의 문맥(본문, 준비, 정리)을 지닌다.
   - 본문의 범위만 후보를 테스트에 넘긴다.
   - 준비와 정리의 줄은 그 순간 테스트에 준비 실패나 정리 실패를 준다(1단계 규칙 그대로).
   - 파일 범위의 줄은 그 파일의 깃발을 세운다.
4. **자리.** `Open::place` 한 함수가 경로 앞부분과 파일을 본다. `call`만 파일을 견주지 않는다: 그 안의 줄은 그룹 파일에 있다(`hbs_plan.md` 3.2절).
5. **W-1.** 1단계 기록과 1단계 시험의 입력은 넘김 셋의 기대 말고는 같은 결과로 접힌다. 테스트를 여는 `enter`의 경로는 1단계처럼 보지 않는다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N11\scope.txt base=1220610735b6286f0bab67338a9d940ef8da14bc; 13 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 13 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 309 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 594 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1409 files outside legacy/ (1407 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 124 time(s)
[gate] Selection: owners of changed files [hbs_cli, hbs_record]; crate entries [hbs_engine, hbs_wire, hbs_run_store, hbs_cli]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 871 file(s) from 27 dep-info file(s); none under legacy/, every .rs file scanned; 427 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- tests 단계의 `test result:` 줄 16개를 합치면 통과 544, 실패 0, 무시 0이다. 이 셈은 로그에서 낸 것이고 gate 원문이 아니다.
- 그중 `hbs_record`는 127개다.
- 전체 로그: `D:\hbstudio-wt\n2\target\s2n11\gate1.log`.

## 계약과 다른 점, 남은 것

- 계약과 다르게 답한 곳은 없다. 계약이 정하지 않은 자리는 14절의 41~53이다.
- 남은 것: `FileResult`의 한계(요청 2), 파일 범위 해제의 자리(요청 3), 범위 밖이라 고치지 못한 낡은 글 둘(요청 4, 5).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **읽기 41~53을 확인해 달라.** 특히 이 셋이다.
   - 45: 같은 무게는 그 후보를 준 줄의 번호로 견준다.
   - 46: 떠나지 않은 범위는 오류이고, 어느 범위의 `file_setup_failed`도 오류다.
   - 42, 43, 49: 형식이 맞지 않는 `enter`·`leave`와 열린 범위 없는 해제는 `Misplaced`다.
2. **`FileResult`의 한계**(14절의 48). 파일 `setup`·`teardown`의 판정 줄과 그 안의 `call`(그룹의 `step`, 반복)은 `FileResult`(깃발 넷)에 자리가 없어 결과에 남지 않는다. 기록에는 있다. 결과에 둘지 정해 달라. 둔다면 계약 29c의 표면이 바뀐다.
3. **엔진 해제의 자리**(14절의 49). S2-N14 지시에 넣어 달라.
   - (a) fold는 파일 범위의 해제를 그 파일 `teardown` 범위 안, 그 `leave` 앞에서만 받는다(16.5절 읽기 8). `teardown`이 없는 파일의 해제 자리는 어느 문서도 정하지 않았다. 지금은 열린 범위 밖의 해제를 `Misplaced`로 답한다.
   - (b) 두 문서가 어긋난다. `hbs_record.md` 4.2절은 해제 `resource`에 단계가 없다고 하고, `hbs_engine.md` 16.10절 H2는 "단계는 그 범위의 것"이라 한다. fold는 둘 다 받지만 글을 하나로 맞춰 달라.
4. **범위 밖의 낡은 주석.** `crates/hbs_record/src/fixtures/results_b.rs` 1~5행의 모듈 주석이 "until then `fold` answers these records with `NotInThisStage` (6.4)"라고 적는다. `src/fixtures/`는 이 꾸러미의 범위가 아니다. 단계 끝 손질이나 다음 계약 꾸러미가 지워 달라.
5. **`hbs_cli.md` 8.4절 끝의 글머리.** 그 글머리가 `Fold(NotInThisStage)`를 든다. 지시대로 행만 지우고 글머리는 두었다. S2-N12, S2-N13, S2-N14도 같은 글머리에 닿으므로 마지막 꾸러미나 단계 끝 손질이 맞추면 된다.
6. **시험 이름.** 1단계 시험 `weightless_lines_give_no_verdict_and_no_check`는 이제 미평가 판정을 기대한다. 지시대로 기대만 바꾸고 이름은 두었다. 고칠지 정해 달라.
7. **값 64.** 바꾸지 않았다(가장 깊은 계획이 18겹, 14절의 38). 컴파일 때 단언 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`는 S2-N14의 것이다.

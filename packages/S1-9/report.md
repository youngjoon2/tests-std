# S1-9 보고
- rev: 14 | package: S1-9 | status: done
- branch: pkg/S1-9 | commit: 8ca8deda68aa61e8c6aa2d5be42ebfcb3e1013e0 | gate: PASS

(report.md를 쓰려 했으나 도구가 막았다. brief의 "보고" 절대로 같은 내용을 여기 싣는다. 주도 세션이 D:\hbstudio-wt\coord\packages\S1-9\report.md에 옮겨 주기 바란다.)

## 변경 요약

- `crates/hbs_record/src/fold.rs`: `fold`의 본문을 채웠다. `FoldError::NotInThisStage` 갈래는 없앴고, 공개 표면의 나머지는 그대로다. 본문은 줄을 처음부터 한 번 훑으며 접는다. `Folder`가 실행 전체에 딸린 것(거부, 고장, 끝 상태, 꼬리)을 모은다. 열린 테스트 하나(`OpenTest`)는 그 테스트의 가장 무거운 판정, `checks`, 두 표지, 판정 줄을 모은다.
- `crates/hbs_record/src/lib.rs`: 모듈 문서에서 골격 문장을 뺐다.
- 시험(`crates/hbs_record/tests/`)
  - `skeleton/`을 지웠다. 그 안에 있던 "이 단계에 없음" 시험은 동작의 시험으로 바꿨다. 기록 판 시험(`the_record_version_is_1`)은 `fold/`로 옮겼다.
  - `fold/`: 기록 전체를 다룬다. 시나리오 기록 아홉과 끊긴 기록, 모든 기록을 자리마다 끊은 것, 6.1절의 오류 갈래마다 사례 하나, 첫 문제가 답이라는 것.
  - `verdicts/`: 6.3절의 판정 규칙과 6.2절의 결과 부분을 손으로 지은 작은 기록으로 시험한다.
  - `properties/`: proptest 시험 셋(`failure_persistence: None`, 1024 사례).
  - `support/record.rs`: 작은 기록을 손으로 짓는 도우미다. 줄 하나에 값을 넣을 뿐이고 fold의 규칙은 적용하지 않는다.
  - `results/mod.rs`, `support/mod.rs`, `hbs_record.rs`의 문서 문장을 고쳤다.

## 수용 기준별 근거

1. 계약 문서 12절 "구현 꾸러미가 닫는 것"
   - 시나리오마다 `fold(&events_<id>()) == Ok(result_<id>())`이고 `exit_code == exit_<id>()`: `fold::every_scenario_record_folds_to_its_result_and_exit`.
   - 끊긴 기록은 미완이고 4로 접힌다: `fold::the_record_cut_before_its_tail_is_incomplete_and_4`(결과가 `result_truncated()`와 같다).
     - 더해 `fold::every_cut_of_every_record_is_incomplete_and_4`가 아홉 기록을 모든 자리에서 끊는다. 열린 채 끊긴 테스트는 `Error`다.
   - 원천이 섞인 기록은 `MixedSource`다: `fold::a_line_of_another_source_is_mixed_source`. `pass`의 모든 줄을 하나씩 바꿔 보고, 머리 줄 자신도 포함한다.
   - 6.1절의 오류마다 사례:
     - `NoHeader`: `no_line_or_a_first_line_that_is_no_header_is_no_header`
     - `UnknownRecordVersion`: `a_header_of_another_record_version_is_refused`
     - `OutOfOrder`: `a_line_without_the_number_of_its_place_is_out_of_order`(빈틈, 맞바꿈, 같은 번호 두 번, 머리, 마지막 줄)
     - `AfterTail`: `a_line_after_the_tail_is_after_tail`
     - `Misplaced`(6.1절이 든 경우마다): `a_second_header_is_misplaced`, `an_enter_while_a_test_is_open_is_misplaced`, `a_leave_without_its_open_test_is_misplaced`, `a_line_with_a_step_outside_the_open_test_is_misplaced`, `a_read_without_a_step_is_only_the_confirm_read`
     - 순서와 기록이 아닌 것: `the_first_problem_from_the_start_is_the_answer`, `the_variant_lines_are_no_record`(`variants.lines`는 기록이 아니다. n 9에서 `Misplaced`다)
   - `tests/skeleton/`은 위의 동작 시험으로 바꿨다.
   - `src/fixtures/`, `fixtures/`, `docs/interfaces/`는 고치지 않았다. 틀려 보이는 기준은 없었다. 손으로 쓴 결과 fixture 아홉과 끊긴 기록이 모두 fold의 결과와 같다.
   - 속성 시험(셋 다 `ProptestConfig { failure_persistence: None, cases: 1024, .. }`):
     - `properties::any_lines_fold_without_a_panic_to_what_they_hold`: 아무 줄의 열을 넣는다. panic이 없고, 두 번 같은 답이고, 결과의 모든 것이 줄에서 온다. 오류는 첫 문제다: 그 앞의 줄은 모두 접힌다.
     - `properties::a_well_formed_record_folds_by_the_rules_of_its_lines`: setup·본문·teardown에 모든 종류의 줄을 섞은 기록이다. 판정, `checks`, 표지, 판정 줄이 6.3절대로다.
     - `properties::the_teardown_lines_change_nothing_but_the_cleanup`
2. `crates/hbs_record`에 `NotInThisStage`가 없다(grep으로 확인). gate의 scans 단계가 센 165개는 다른 크레이트의 것이다. 골격 시험은 지웠고 그 자리를 위의 동작 시험이 채운다.
3. 핵심 gate가 PASS다(아래). 선택은 `owners of changed files [hbs_record]; crate entries [hbs_engine, hbs_wire]`이고 세 크레이트의 시험이 모두 돌았다.
4. 판정의 무게와 종료 코드(계획 3.7절, OD-14, OD-34, OD-35)
   - 가장 무거운 것이 판정이고, 무게가 같으면 먼저 온 것이다: `verdicts::the_body_takes_its_heaviest_verdict_line`, `verdicts::on_equal_weight_the_earlier_line_stays`.
   - `done`으로 끝나지 않은 본문의 동작(거부 네 종류 포함)과 읽기(원인 셋 × 결과 다섯)는 `Error`다: `every_body_action_that_did_not_end_done_is_an_error`, `every_body_read_that_did_not_end_done_is_an_error`.
   - setup이 잘못되면 준비 실패이고 판정은 `Error`다. OD-35대로 setup의 `pass` 판정 줄은 검사가 아니고 테스트를 통과로 만들지 않는다: `a_setup_exchange_that_did_not_end_done_fails_the_setup`, `a_setup_verdict_line_that_is_not_pass_fails_the_setup`, `a_failed_setup_outweighs_a_failed_body`.
   - teardown이 잘못되면 `cleanup_failed`만 세운다. 판정과 종료 코드는 바뀌지 않는다(OD-14): `a_teardown_that_went_wrong_marks_the_cleanup_and_nothing_else`, `a_passed_teardown_line_is_no_check_and_no_pass`, 속성 시험 `the_teardown_lines_change_nothing_but_the_cleanup`.
   - 포트를 잃었거나 떠나지 않은 테스트는 `Error`다. 다른 흐름은 판정을 정하지 않는다: `a_test_left_because_the_port_was_lost_is_an_error`, `a_test_never_left_is_an_error`, `the_other_flows_decide_nothing`.
   - 판정 없음은 통과가 아니다(ADR 0024 C):
     - `a_test_without_a_judging_line_has_no_verdict_and_is_no_pass`: 판정은 `NoVerdict`이고 `Pass`가 아니며 종료 코드는 0이다.
     - `weightless_lines_give_no_verdict_and_no_check`: `not_evaluated`, `skipped` 둘, `no_verdict`는 무게도 없고 검사로 세지도 않는다.
   - 종료 코드의 순서는 기존 `exit/` 시험과 시나리오를 접은 결과가 확인한다. OD-34에 따라 `peer_faults`의 끝 상태 `failed`와 `sim_lost`의 `unknown`은 2다.
   - `SkipReason::FeatureMissing`의 낱말 `필요한 기능 없음`:
     - 이 크레이트에는 사용자에게 보이는 낱말이 없다(`hbs_record.md` 2절: `Display` 구현 없음).
     - 그 낱말은 계약 21의 것이다(`hbs_cli.md` 311줄). `crates/hbs_cli/tests/scenarios/mod.rs`가 이미 그 글자를 쓴다.
     - 여기서는 `Skipped(FeatureMissing)`이 무게 없는 판정으로 접힌다(위 시험).
5. 거부 항목과 포트를 잃은 이유
   - `LimitRefusal`과 `rule()`은 골격에 있던 그대로다. 기존 `spelling::every_limit_refusal_tells_its_rule`과 `spelling::every_limit_rule_is_in_the_hand_written_records`가 확인한다.
   - fold는 거부 항목을 읽지 않는다. 어떤 거부든 동작이 `done`이 아니므로 본문에서는 `Error`, setup에서는 준비 실패다. 거부 네 종류 모두 시험했다.
   - 포트를 잃은 이유의 낱말은 호스트(계약 21)가 `detail.kind`에 쓰는 것이고, fold는 자세한 것을 읽지 않는다. `sim_lost`(`stdout_closed`)가 손으로 쓴 결과대로 접힌다. 이 크레이트에는 그 낱말의 철자가 없다.

## 설계 결정과 이유

계약 문서가 글자로 정하지 않은 자리를 이렇게 읽었다. 문서에 없는 동작을 새로 만든 것은 없다.

1. **한 줄에 문제가 둘 이상일 때의 순서.** 6.1절은 "처음부터 보아 첫 문제"라고만 한다.
   - 한 줄 안에서는 그 표의 순서로 본다: 번호(`OutOfOrder`), 원천(`MixedSource`), 꼬리 뒤(`AfterTail`), 자리(`Misplaced`).
   - 첫 줄은 그보다 먼저 머리인지(`NoHeader`)와 판(`UnknownRecordVersion`)을 본다. 판을 먼저 보는 것은 모르는 판의 다른 멤버를 믿을 수 없어서다.
   - `the_first_problem_from_the_start_is_the_answer`가 이 순서를 고정한다.
2. **테스트의 줄로 받는 단계.** 단계가 있는 줄(`action`, 단계 있는 `read`, `wait`, `verdict`)은 두 조건을 모두 채울 때만 그 테스트의 줄이다.
   - `in`이 열린 테스트의 `enter` 단계와 같다.
   - 경로가 그 테스트의 경로이거나(본문), 그 뒤에 `setup` 하나나 `teardown` 하나가 붙은 것이다.
   - 그 밖은 `Misplaced`다: 다른 파일, 다른 테스트, `[file]`, `[file, test:1, setup, setup]`, `[file, test:1, teardown, setup]` 같은 경로.
   - 이유: 4.1절이 1단계의 경로 마디를 넷으로 닫았고("본문의 줄에는 셋째 마디가 없다"), 6.3절 규칙 1의 문맥은 그 셋을 가른다. 경로 어디에든 `setup`이 있으면 setup이라고 느슨하게 읽으면, 1단계 기록에 자리가 없는 줄까지 결과로 접게 된다.
3. **규칙 2~4를 합치는 법.** 규칙 2~4가 각각 판정 후보를 준다.
   - 규칙 2: 본문 판정 줄의 무게.
   - 규칙 2와 3: `done`이 아닌 본문·setup의 교환과 `pass`가 아닌 setup 판정 줄은 `Error`다.
   - 규칙 4: 포트를 잃었거나 떠나지 않았으면 `Error`다.
   - 그 가운데 가장 무거운 것이 판정이고, 무게가 같으면 기록에서 먼저 온 것이다. 설계 6.7절의 "부모는 자식 가운데 가장 무거운 것"과 규칙 5의 "1~4가 아무것도 주지 않으면"을 따른 읽기다.
   - 그래서 본문에 규칙 3·4가 주는 `Error`보다 무거운 `aborted` 판정 줄이 있으면 판정은 `Aborted`다.
   - 기준 기록에서는 이 때문에 달라지는 것이 없다. 엔진은 준비 실패 뒤 본문을 돌지 않고(결정 29), 포트를 잃은 뒤에는 판정 줄을 쓰지 않는다(5.1절).
   - 속성 시험의 기대값이 이 읽기를 따른다. 확인이 필요하다(아래 요청 1).
4. **`leave`의 짝.** 6.1절대로 단계가 열린 테스트의 `enter` 단계와 같아야 한다. `scope`는 견주지 않는다. 1단계의 `ScopeKind`는 `Test` 하나뿐이고 문서도 단계만 말한다.
5. **실행 전체의 줄은 어디에나 자리가 있다.** `refused`, `fault`, `safe_plan`, `safe`, 확인 읽기, `end_state`는 6.1절의 `Misplaced` 목록에 없다. 그래서 머리 뒤라면 어디에 와도 받는다(열린 테스트 안에서도). 테스트의 판정에는 영향이 없고, 실행 전체에 딸린 몫(거부, 고장, 끝 상태)으로만 간다(`the_lines_of_the_run_decide_no_test`).
6. **끝까지 열린 테스트.** 줄이 끝날 때 열려 있는 테스트는 꼬리가 있든 없든 떠나지 않은 테스트다(규칙 4). `tests`의 끝에 `Error`로 들어간다.
7. **`checks`를 세는 법.** `u32`에 `saturating_add`로 센다. 메모리에 담기는 기록으로는 닿지 않는 끝이다. 어떤 입력에도 panic하지 않으려고 이렇게 했다(8절 보장 6).
8. **시험이 변이를 잡는지 확인했다.** 판정 규칙과 자리 규칙에 변이 열넷을 하나씩 넣어 돌렸고, 모두 시험이 하나 이상 실패했다. 변이를 넣은 소스는 되돌렸고 커밋에는 없다.

   | 넣은 변이 | 잡은 시험 |
   |---|---|
   | 무게가 같으면 나중 것이 이김 | `verdicts::on_equal_weight_the_earlier_line_stays` |
   | 준비 실패가 `Error`를 주지 않음 | `verdicts::a_failed_setup_outweighs_a_failed_body` |
   | 정리 실패가 판정을 바꿈 | `verdicts::a_teardown_that_went_wrong_marks_the_cleanup_and_nothing_else` |
   | 포트 잃음을 무시함 | `verdicts::a_test_left_because_the_port_was_lost_is_an_error` |
   | 경로를 느슨하게 받음 | `fold::a_line_with_a_step_outside_the_open_test_is_misplaced` |
   | 꼬리 뒤를 원천보다 먼저 봄 | `fold::the_first_problem_from_the_start_is_the_answer` |
   | 무게 없는 줄까지 검사로 셈 | `verdicts::checks_count_the_weighted_verdict_lines_of_the_body_only` |
   | 떠나지 않은 테스트를 `Error`로 보지 않음 | `verdicts::a_test_never_left_is_an_error` |
   | 단계 있는 확인 읽기를 받음 | `fold::a_read_without_a_step_is_only_the_confirm_read` |
   | `leave`의 단계를 보지 않음 | `fold::a_leave_without_its_open_test_is_misplaced` |
   | setup의 `pass` 줄을 실패로 봄 | `verdicts::a_setup_verdict_line_that_is_not_pass_fails_the_setup` |
   | teardown의 판정 줄을 무시함 | `verdicts::a_teardown_that_went_wrong_marks_the_cleanup_and_nothing_else` |
   | 파일 다이제스트를 보지 않음 | `fold::a_line_with_a_step_outside_the_open_test_is_misplaced` |
   | 둘째 머리를 받음 | `fold::a_second_header_is_misplaced` |

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-9\scope.txt base=20f441927fa40aaaa88ba30309cb19fff5aef36a; 10 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 10 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 153 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 595 files outside legacy/ (595 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 165 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files [hbs_record]; crate entries [hbs_engine, hbs_wire]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 265 file(s) from 16 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋하기 전의 작업 트리에서 돌았다. 커밋은 그 트리 그대로이고, gate 뒤에 고친 것은 없다. `hbs_record` 시험 69개가 통과했다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- 계약과 다른 동작은 없다. 위 결정 1~7은 문서가 정하지 않은 자리를 읽은 방식이다.
- `docs/interfaces/hbs_record.md`에 골격 시절의 문장이 남아 있다. 범위 밖이라 고치지 않았다.
  - 머리의 "상태" 문장(9줄)
  - 2절 코드 블록의 `NotInThisStage }  // 끝 갈래는 골격에만 있다`
  - 2절의 골격 표와 그 아래 첫 항목
  - 10절 표의 첫 행(`fold`의 본문)
- 그 밖에 남은 것은 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 결정 3을 확인해 주기 바란다. 규칙 2~4를 가장 무거운 것으로 합치므로 본문의 `aborted` 판정 줄은 준비 실패나 포트 잃음의 `Error`보다 무겁다. 6.3절의 규칙 3("판정은 `Error`다")과 규칙 4("`Error`다")를 무게와 관계없이 덮어쓰는 뜻으로 읽어야 한다면, `fold.rs`의 `OpenTest::close`와 `setup_went_wrong` 두 곳과 속성 시험의 기대값만 바꾸면 된다.
2. 결정 1(한 줄 안의 검사 순서)과 결정 2(1단계 경로만 테스트의 줄로 받는다)를 확인해 주기 바란다.
3. `hbs_record.md`에 남은 골격 문장(위 "계약과 다른 점, 남은 것")을 계약 문서에서 고쳐 주기 바란다.
4. 이 보고를 `D:\hbstudio-wt\coord\packages\S1-9\report.md`에 옮겨 주기 바란다. 이 에이전트의 파일 쓰기가 막혔다.

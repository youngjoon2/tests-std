# LOAD 부하에서 흔들리는 hbs_cli 시험 셋 (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/LOAD`. base는 `scope.txt`의 `base`다. `D:\hbstudio-wt\coord\packages\ONB\common.md`의 「지켜야 할 것」을 따른다.
- **본보기.** 앞 꾸러미 TOK(`D:\hbstudio-wt\coord\packages\TOK\report.md`)가 같은 꼴의 문제를 원인부터 찾아 고쳤다. 그 방식을 따른다.

## 문제
다른 worktree가 빌드·시험하는 동안 gate의 `tests` 단계에서 아래 셋이 자주 떨어진다. 다시 돌리면 통과한다.

1. **`control::an_unread_control_pipe_cannot_block_the_run_safety_worker`**(`crates\hbs_cli\tests\control\mod.rs`)
   - 실패 모습: 엔진이 받는 큐(16)를 넘겨 `output_failed` 대신 `protocol_fault`로 끝난다. 또는 감독기의 기한(`crates\hbs_testkit\src\supervisor.rs:370`)에 걸린다.
   - 열린 줄 J103 N3이고, 오늘 main의 전체 gate를 떨어뜨렸다.
2. **`bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device`**
   - 실패 모습: 감독기 기한, 또는 자식 프로세스의 stdout이 다음 줄 앞에 끝남.
3. **`bench_run::interactive::debug_faults::pending_manual_read_refuses_four_resume_operations_without_closing_the_debug_session`**
   - 실패 모습: 감독기 기한(`supervisor.rs:370`), `debug_faults.rs:228`.

## 목표
1. **원인을 시험마다 가른다.** 갈래는 셋이다:
   - 시험이 시간에 기대는가(고정 기한, 순서 가정)
   - 제품(엔진, 제어 통로)이 부하에서 틀리게 도는가
   - 감독기(`hbs_testkit`)의 기한이 부하에 맞지 않는가

   근거(재현 방법, 관찰)를 보고에 적는다.
2. **고친다.** 제품이 틀렸으면 제품을 고친다. 그때 엔진 끝 코드 표(J73·J75·J76)와 계약은 바꾸지 않는다. 바꿔야 하면 멈추고 보고한다. 시험이 틀렸으면 시험을 고친다.
   - 고친 시험은 부하와 상관없이 결정적이다. 사건으로 촉발하고 sleep을 쓰지 않는다(`AGENTS.md` 12절).
   - 시험이 보던 성질은 약하게 하지 않는다.
   - 감독기의 기한을 늘리기만 하는 고침은 원인이 그것일 때만 한다. 그때는 그 까닭을 적는다.
3. **확인.** 셋 모두를 다른 빌드가 도는 부하 아래에서 여러 번(예: 20번) 돌려 모두 통과하는 것을 보고에 적는다. 그리고 핵심 gate PASS.

## 보고
- `AGENTS.md` 8절 형식이고, 보고 본문은 마지막 메시지로 낸다.
- 마지막 줄은 `REPORT LOAD <커밋> gate=PASS|FAIL`이다.
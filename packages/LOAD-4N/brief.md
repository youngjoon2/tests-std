# LOAD-4N hbs_cli의 흔들리는 시험 둘 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/LOAD-4N`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC의 부하 규칙(J122)을 따른다.
- **본보기.** LOAD, LOAD-2(`packages\LOAD\report.md`, `packages\LOAD-2\report.md`).
- **문제.** 아래 둘이 gate에서 떨어진다.
  1. `hbs_cli` 단위 시험 `bench::layers::tests::a_bench_is_read_as_its_two_layers_and_layered`(J148). 줄의 표시 언어가 기대와 다르다(영어/한국어). 같은 프로세스의 다른 시험과 언어 상태를 다투는 것으로 보인다.
  2. `hbs_cli` 단위 시험 `engine_control::serve_tests::an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`. stdout의 답 수가 기대와 다르다. 여러 gate에서 부하 때 떨어졌다.
- **목표.**
  - 원인을 가른다: 시험의 가정인가, 제품인가, 공유 상태인가.
  - 결정적으로 고친다. sleep을 쓰지 않고, 시험이 보던 성질은 약하게 하지 않는다.
  - 제품이 원인이면 제품을 고치되 계약은 바꾸지 않는다. 계약을 바꿔야 하면 멈추고 보고한다.
- **확인.** 부하 아래(Idle 우선순위, burner 8 이하, 10분 이하)에서 여러 번 돌려 근거를 적는다. 핵심 gate PASS.
- **보고.** 마지막 줄은 `REPORT LOAD-4N <커밋> gate=PASS|FAIL`.
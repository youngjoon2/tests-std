# LOAD-3 부하에서 떨어지는 hbstudio 시험 넷 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/LOAD-3`. base는 `scope.txt`의 `base`다. `D:\hbstudio-wt\coord\packages\ONB\common.md`의 「지켜야 할 것」을 따른다. GUI는 띄우지 않는다.
- **본보기.** LOAD(`D:\hbstudio-wt\coord\packages\LOAD\report.md`)다. 그 보고의 「코디네이터 질문」에 원인 추정이 있다.

## 문제
무거운 부하에서 감독기 보고(`supervisor.rs:370`)와 함께 떨어진다.
- `fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end`
  - `fx_simmon/mod.rs:469`의 `RunsEvent::ControlError`
  - 추정: 엔진의 실시간 3 s 임대와, gpui 시험 시계로 보내는 앱의 심장박동이 맞지 않는다(J78·J82).
- `run::stage_five::deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes`
  - `stage_five.rs:368`: 엔진의 끝 코드가 0이 아니었다.
- `run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion`
  - vendor gpui `TestScheduler`의 15 s 하드 기한(`test_scheduler.rs:507`)에 걸렸다.
- `run::stage_five::losing_control_at_a_breakpoint_preserves_the_recorded_cause`
  - 판단 못 함.
- `run::stage_five::breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame`
  - 주도 세션의 전체 gate에서 떨어졌다.

## 목표
1. **원인을 시험마다 가른다.** 갈래: 시험의 시간 가정, 앱이나 엔진, gpui 시험 스케줄러. 근거를 적는다.
2. **고친다.**
   - 앱의 심장박동이 gpui 시험 시계에 묶여 실시간 임대를 놓치면, 시험이 실제 시간으로 심장박동을 보내게 하는 길을 찾는다. 예: 시험 도우미, 실시간 타이머의 주입.
   - 제품을 고치면 계약과 끝 코드 표는 바꾸지 않는다. 바꿔야 하면 멈추고 보고한다.
   - vendor 코드는 고치지 않는다(`vendor/`는 손으로 고치지 않는다). 하드 기한에 걸리는 시험은 그 기한 안에 끝나게 시험을 다시 짠다.
   - 고친 시험은 결정적이고, sleep을 쓰지 않는다. 시험이 보던 성질은 약하게 하지 않는다.
3. **확인.** 부하 아래에서 여러 번 돌려 모두 통과하는 것을 적는다. 핵심 gate PASS.

## 보고
- `AGENTS.md` 8절 형식이고, 보고 본문은 마지막 메시지로 낸다.
- 마지막 줄은 `REPORT LOAD-3 <커밋> gate=PASS|FAIL`이다.
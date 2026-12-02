# LOAD-2 데모 팩 200 ms 계열의 hbs_cli 시험 (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/LOAD-2`. base는 `scope.txt`의 `base`다. `D:\hbstudio-wt\coord\packages\ONB\common.md`의 「지켜야 할 것」을 따른다.
- **본보기.** 앞 꾸러미 LOAD(`D:\hbstudio-wt\coord\packages\LOAD\report.md`)다. 그 꾸러미가 남긴 도구를 쓴다: `Case::patient_driver`(30 s), 손 다이제스트 `PATIENT_REGISTRY`, `run_request_with`, `Client::read_beside`.

## 문제
LOAD 보고의 「같은 원인으로 남은 시험」이다. 무거운 부하에서 데모 팩의 `reply_timeout` 200 ms나 시간 가정 때문에 떨어진다. 이것은 J75-3이 보류했던 일이다.
- `bench_run::interactive::manual::direct_manual_scope_pins_…`(`Unknown`)
- `safety::explicit_safety_during_end_readback_revokes_once`, `safety::explicit_safety_while_idle_revokes_once`(`SafeUnconfirmed`)
- `streams::uncredited_monitor_batches_…`(30 또는 19, 기대 32)
- `a_wrong_safety_readback_refuses_to_close_…`
- `bench_run::required_target_is_checked_before_open_…`
- `safety::heartbeat_loss_after_an_unconfirmed_energized_run_…`(60 s 한도)
- `pack_commands::shipped_templates_…`(적합성 기한 계열)

## 목표
1. **원인을 시험마다 가른다.** 갈래는 셋이다: 시간 가정, 제품, 감독기. LOAD처럼 근거(재현, 관찰)를 적는다.
2. **고친다.**
   - 시험이 원인이면 시험을 고친다. 200 ms 드라이버에 묶여 있으면 `patient_driver`로 옮기는 것도 된다. 다만 그 시험이 보려던 성질(예: 200 ms 기한 자체)이 무엇인지 먼저 확인한다.
   - 제품이 원인이면 제품을 고친다. 그때 계약과 끝 코드 표는 바꾸지 않는다. 바꿔야 하면 멈추고 보고한다.
   - 고친 시험은 부하와 상관없이 결정적이다. sleep을 쓰지 않는다. 시험이 보던 성질은 약하게 하지 않는다.
3. **확인.** 부하 아래에서 여러 번 돌려 모두 통과하는 것을 적는다(LOAD의 방법). 핵심 gate PASS.

## 보고
- `AGENTS.md` 8절 형식이고, 보고 본문은 마지막 메시지로 낸다.
- 마지막 줄은 `REPORT LOAD-2 <커밋> gate=PASS|FAIL`이다.
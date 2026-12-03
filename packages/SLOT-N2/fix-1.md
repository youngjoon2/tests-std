# SLOT-N2 회차 2 (판정 J189)

- reviewed_commit: fa8b66c9 (네 보고 `report-1.md`)

## 판정
1. **`cases.timeline`의 일곱 사례: 엔진이 맞고 손 fixture가 틀렸다.** ADR 0067 결정 7, O9, `hbs_engine.md` 「실패 뒤」와 같은 파일의 `fail_stop` 사례대로, `on fail` 줄이 없는(`stop`) 테스트에서 슬롯 줄이 실패하면 슬롯 끝에서 `stopped_on_fail`로 멈춘다. 주도 세션이 계약 fixture의 고침을 허락한다(계약 변경): 일곱 사례(`overrun`, `ordered_in_order`, `ordered_swapped`, `ordered_one`, `ordered_between`, `ordered_more`, `end_read`)의 기대 줄을 계약대로 손으로 다시 쓴다(시험 대상 코드가 낸 것을 붙여 넣지 않는다. 계약 글에서 줄마다 짓는다). 사례가 보려던 것(넘김, 순서 기대의 다섯 경우, 끝 읽기)이 멈춤에 가려지면, 그 사례에 `on fail continue`를 넣는 쪽으로 고쳐 그 성질을 계속 보게 한다. 시험의 「첫 `slot` 줄까지만 견주고 뒤는 바꿔 봄」(`STOPPED_ON_A_FAILURE`) 우회는 없애고 열두 사례를 손 줄과 그대로 견준다. 고친 까닭을 fixture 머리 주석과 `hbs_engine.md`에 적는다.
2. **`v6.lines` n=7/8 짝:** 서로 무관한 예시로 읽은 것을 받는다.
3. **계약 표면의 바뀜**(`StepSlot::step` 추가, `SlotError` 제거, `version6` 상수 둘 제거)은 별도 검토가 본다.
4. **gate.** fa8b66c9의 분리된 gate 결과를 확인하고, 위를 고친 커밋으로 핵심 gate를 다시 돌려 PASS를 확인한 뒤에 보고한다. gate를 분리된 프로세스로 띄워 결과 없이 보고하지 않는다.

## 절차
같은 worktree와 가지(`D:\hbstudio-wt\g2`, `pkg/SLOT-N2`)에 커밋을 더한다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g2`이다.** 보고를 「회차 2」로 새로 쓰고 「변경 요약」 맨 앞에 판정마다 한 일을 적는다. 마지막 줄은 `REPORT SLOT-N2 <커밋> gate=PASS|FAIL`.

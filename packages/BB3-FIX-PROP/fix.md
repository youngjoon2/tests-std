# BB3-FIX-PROP 수정 회차 1 (주도 세션, 판정 J110)
- reviewed_commit: da63d1f4f75e344a02289e1e63913b50740b182b

1회차를 받아들인다(빠졌던 종류는 일곱이었다). 요청 1을 받아들인다.

## 할 것
- **N1.** `docs/interfaces/hbs_plan.md`에서 크레이트에 없는 `PlanKind::NotSupportedYet` / `not-supported-yet`을 사실대로 고친다(2절 글머리, 4.12절 표, 13.3절). 이력 글이면 지우지 말고 「뒤에 없어짐(S47-X, S5-N4)」으로 적는다.
- **N2.** `docs/architecture/code-map/pure.md`의 `hbs_plan` `kind.rs` 행: `PlanKind::ALL`과 `kinds!` 선언. 범위에 그 파일을 더했다.
- 이어받기 안내의 닫힘 줄은 주도 세션이 병합 뒤 적는다(이 꾸러미는 고치지 않는다).

같은 worktree와 가지에 커밋을 더하고, 핵심 gate를 다시 통과시키고, 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1, N2). 마지막 줄은 `REPORT BB3-FIX-PROP <커밋> gate=PASS|FAIL`.

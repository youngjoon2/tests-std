# SLOT-N1 슬롯·순서 기대·끝 읽기의 문법과 계획 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/SLOT-N1`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g2`이다.**
- **계약.** SLOT-C가 병합한 계약이다: ADR 0067, 설계 6장(6.1, 6.2, 6.4, 6.5, 6.6, 6.7, 6.10), `docs\interfaces\hbs_script.md` 32절, `hbs_plan.md`·`hbs_catalog.md`의 「SLOT-C」 절, `scenario-csv.md`는 읽기만, 손 fixture `fixtures\s13\slot\`(syntax, plan, project). SLOT-C 보고(`packages\SLOT-C\report.md`)의 「SLOT-N1 수용 기준 초안」. 설계 원천은 `packages\DRAFT\DRAFT-REV2.md`와 판정 J164·J174.
- **이 꾸러미가 하는 일.** `hbs_script`(머리 `slot`, `then`, 낱말 `at end`, 구조 진단, 표준 표기, 편집), `hbs_plan`(step의 슬롯 노드, 순서 기대와 끝 읽기의 꼴, 결합 진단, 시간선 투영, 계획 글, 완성), `hbs_catalog`(`Keyword::Slot`·`Then`, `KEYWORD_ENTRIES`), `hbs_workspace`의 작성 목록 짝. 엔진의 실행(SLOT-N2)과 CSV 변환(SLOT-N3)과 화면 그림(SLOT-G)은 하지 않는다. 엔진이 아직 슬롯을 돌리지 못하는 동안 슬롯이 든 계획을 실행하려 하면 무엇이 보이는지 계약이 정한 대로 한다(정하지 않았으면 멈추고 보고).
- **수용 기준.**
  1. `syntax/slot.hbt`가 무손실로 왕복하고 `format`의 바이트가 같다. 노드는 계약의 이름대로이고 범위가 있다.
  2. `syntax/refused.hbt`의 해석 진단이 `refused.diag`와 정확히 같다.
  3. `syntax/plan-refused.hbt`의 결합 진단이 `plan-refused.diag`와 정확히 같다(계약의 DUT와 std 레지스트리로 묶음). `slot.hbt`의 `id=256`은 `then-other-source`가 아니다(`0x100`과 같은 열쇠).
  4. 계획의 시간선이 `plan/slot.timeline`과 같다.
  5. `Keyword`가 33개이고 `KEYWORD_ENTRIES`가 계약 표와 같다. `hbs_catalog` 키워드 근거 시험의 빼기를 지운다. 완성이 step의 첫 줄 자리에서 `slot`을, 창의 사건 `expect` 아래에서 `then`을 낸다.
  6. `== 1 at at end`의 앞 `at`은 단위로 읽힌다.
  7. 골격 시험(`slot_stage`, `the_key_rule_is_a_skeleton`)을 새 동작으로 바꾸고 `step_slot`의 `NotInThisStage`를 없앤다(엔진의 것은 SLOT-N2가 없앤다).
  8. 편집 국소성과 무손실 왕복의 속성 시험이 새 줄을 포함한다.
  9. 기존 시험이 그대로 통과한다. 계약 문서, 기능 사양서, 코드 지도. 핵심 gate PASS.
- **추측 금지.** 계약에 없는 이름과 규칙을 짓지 않는다. 계약과 fixture가 어긋나면 멈추고 보고한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT SLOT-N1 <커밋> gate=PASS|FAIL`.

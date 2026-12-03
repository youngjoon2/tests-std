# SLOT-G 슬롯 시간·순서 기대·끝 읽기의 화면 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/SLOT-G`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.**
- **계약과 원천.** ADR 0067, 설계 6.10(카드, 다이어그램)과 10장, `ux.md` 3절의 슬롯 낱말과 화면 꼴, `hbs_view_steps.md`·`hbs_view_diagram.md`·`hbs_view_results.md`·`hbs_view_run.md`의 SLOT 절, SLOT-C 보고의 「SLOT-G 수용 기준 초안」(`packages\SLOT-C\report.md`), 판정 J164(넘김은 경고: 패널에 보임), J188, J192의 10. SLOT-N1·N2·N3가 main에 있다.
- **이 꾸러미가 하는 일.**
  1. 작성 목록과 완성이 `slot`(step의 첫 줄 자리)과 `then`(창·슬롯 아래 사건 `expect` 아래), `at end`를 제자리에서 낸다(SLOT-N1이 한 몫이 있으면 확인만).
  2. 카드, 다이어그램, 단계 보기: 슬롯의 명목 구간(길이 칩, step 전체에 걸친 레인)과 실측을 따로 그린다. 넘긴 슬롯에 「슬롯 시간 넘김 · 양 · 늦은 것」(고정 낱말). 순서 기대는 번호 붙은 줄(`k번째 사건`), 끝 읽기는 레인 끝의 표식. 격자를 잇는 표식.
  3. 결과 화면과 실행 패널: 테스트 행이 넘김 경고를 보이고 판정은 그대로다. 판정 줄이 없는 슬롯(동작만)의 넘김도 보인다(`TestResult::slot_overruns`, `FileResult::slot_overruns`). 순서 기대의 자리와 끝 읽기의 늦음을 보인다.
  4. SLOT-N3의 미룬 기준 6: `fixtures\s13\slot\csv\d_same_slot.hbt`를 `gw`로 시뮬레이션 실행하면 `통과: 1`, `gw_late`에서는 C 줄이 실패다(프로세스 시험, 사건 촉발).
  5. 계약 fixture 고침(J188): `fixtures\s13\slot\csv\reverse.refusals`의 `within_full.hbt:7`을 계약 글대로 `:8`로 고치고 그 시험의 우회를 없앤다. `hbs_plan/src/fixtures/csv.rs`의 `TEXT_CSV_ACTION_EVENT_HBT`(얼린 s7)를 restated 기대로 옮길지 정하고 한다.
- **수용 기준.** 위 1~5마다 자동 시험(뷰는 스냅샷·프레임 시험, 두 언어, 상태 낱말은 ux 3절의 고정 어휘만). 기존 시험 통과. 계약 문서, 설명서(슬롯 절의 화면), 기능 사양서, 코드 지도. 핵심 gate PASS. 눈으로 볼 것(배치, 레인, 칩의 모양)은 「소유자 확인 필요」로 보고한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT SLOT-G <커밋> gate=PASS|FAIL`. gate는 끝날 때까지 기다린 뒤 결과를 보고 보고한다.

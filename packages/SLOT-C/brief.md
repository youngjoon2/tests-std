# SLOT-C 슬롯 기준 시간과 순서 기대의 계약 변경 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/SLOT-C`. N 차선이다: gpui 크레이트(`hbs_workspace` 등)는 고치지 않는다.

- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경·ADR·계약·보고 규칙을 따른다. 이 PC는 공용이다(J122).
- **설계의 원천.** `packages\DRAFT\DRAFT-REV2.md` 전체와 판정 J164(`packages\IMP\plan.md`). J164가 초안을 바꾼 곳이 둘이다.
  - **슬롯 넘김은 경고다(소유자 답 Q-1).** 초안의 「판정 불가(슬롯 시간 넘김)」 대신: 넘긴 slot은 경고(고정 낱말 「슬롯 시간 넘김」 / Slot time overrun, 넘긴 양과 늦은 것)이고, 기록·패널·로그·내보내기에 남는다. 넘김만으로 판정과 끝 코드를 바꾸지 않는다. 그 slot의 판정 줄에는 넘김이 붙어 보인다. 증거의 판정 규칙(창 전체 관측 등)은 6.5절 그대로다. 초안 1.4절의 표와 「없음」의 판정을 판정 불가로 돌리는 문단은 이 규칙으로 다시 쓴다.
  - 주도 세션 판정: 키워드 `slot`, 블록 자리 `within … full` 한 줄 step은 CSV 꼴에서 뺀다, R-05 설계안 A(서로 다른 열쇠)는 SLOT-N3, 대응표 판 4에 `observe = "absent"`(판 3은 REV-CSV1의 `[roles]`), 거꾸로 변환은 `on fail continue`를 예외 없이 요구, 잇닿은 slot은 앞 slot의 명목 끝(격자), Q-3의 가정 A1~A8은 기본안대로 번호를 붙여 계약에 적는다.
- **이 꾸러미가 하는 일(계약 변경).**
  - **ADR 0067.** 슬롯 기준 시간, 순서 기대(13장의 `then` 제외를 같은 열쇠에 한해 연다), 끝 읽기, 슬롯 넘김의 경고, CSV 변환의 「정확」에 격자와 실패 뒤 흐름을 더함. ADR 0019·0038·0056과 13장의 해당 줄을 고친다는 것. `docs\adr\README.md` 색인.
  - **설계.** 6장(6.2 키워드 33과 낱말 `at end`, 6.4 문법, 6.5 기준 표·격자·넘김, 6.6 표, 6.7 slot 안의 실패 뒤, 6.10), 7장(시간: slot의 명목과 실측, 넘김의 경고), 13장(`then` 제외 좁힘, 시간 위험의 짧은 slot), 설계 목차의 결정 줄.
  - **계약 문서.** `hbs_script.md`, `hbs_plan.md`, `hbs_engine.md`, `hbs_record.md`(판 6), `hbs_catalog.md`(키워드, 대응표 판 4 `absent`), `scenario-csv.md`(4.1·4.2 표, 가정 A1~A8), `ux.md` 3절(새 고정 낱말), 전송에 실행 사건 필드가 더해지면 `hbs_wire.md`와 `tools\policy\wire-fields.txt`. 바뀌는 크레이트 계약마다 「SLOT-C」 절.
  - **골격.** 공개 표면(문법 노드, 계획 노드, 기록 사건, 낱말)을 컴파일되는 타입으로 두고, 본문이 필요한 자리는 `NotInThisStage` 하나를 돌려준다(SLOT-N 꾸러미가 없앤다). `hbs_catalog`의 `Keyword` 열거에는 이 꾸러미에서 변형을 더하지 않는다(`hbs_workspace`의 짝이 gpui 크레이트라서 N 차선에서 맞출 수 없다). 키워드 `slot`, `then`과 낱말 `at end`는 계약 문서와 `hbs_script`의 골격에만 두고, `Keyword` 변형과 작성 목록의 짝은 SLOT-N1(G 차선)이 더한다고 계약에 적는다.
  - **손 fixture(판 필드 있음).** 구문(무손실 왕복용), 계획 시간선, 엔진 시간선(격자, 넘김 경고, 순서 기대의 다섯 경우, 끝 읽기), 판 6 기준 기록, CSV 짝(`d_same_slot`, `g_action_window`, 같은 열쇠 둘, `level-end`, `absent`).
- **먼저 확인할 사실(초안의 「추정」).** 전송이 실행 사건 필드를 따로 이름 짓는가, 판정 불가 줄과 경고가 `on fail stop`에서 step을 끊는가, 일시 정지가 창에 주는 판정을 slot이 쓸 수 있는가, 내보내기(JUnit, CSV)가 새 낱말을 싣는가. 초안과 다르면 더 나은 길을 택하고 보고한다.
- **수용 기준.**
  1. 계약 문서의 예가 모두 손 fixture로 있고 판 필드가 있다.
  2. 골격이 컴파일되고 기존 시험이 그대로 통과한다(새 문법은 아직 `NotInThisStage`로 거부되어도 된다. 그 사실을 계약에 적는다).
  3. 판 1~5의 기준 기록이 그대로 읽힌다.
  4. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 「리드에게 요청」에 SLOT-N1·N2·N3·G 각각의 수용 기준 초안(초안 6절을 J164로 고친 것)을 적는다. 마지막 줄은 `REPORT SLOT-C <커밋> gate=PASS|FAIL`.

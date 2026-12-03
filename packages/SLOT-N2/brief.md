# SLOT-N2 슬롯 시간·순서 기대·끝 읽기의 실행과 기록 판 6 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/SLOT-N2`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g2`이다.**
- **계약.** SLOT-C가 병합한 계약(ADR 0067, 설계 6.5·6.7·7장, `hbs_engine.md`·`hbs_record.md`(판 6, 내보내기 판 3, 줄 단위 판 2)·`hbs_wire.md`·`hbs_cli.md`의 「SLOT-C」 절, `ux.md` 3절의 「슬롯 시간의 낱말」), 손 fixture `fixtures\s13\slot\`(engine, record6, export, project). SLOT-N1이 넣은 계획 노드와 그 거부(`not-in-this-stage`, 엔진 `fit`의 `UnexpectedInput`). 판정 J164(넘김은 경고: 판정과 끝 코드를 바꾸지 않고, 그 슬롯의 판정 줄에 표지가 붙고, 기록·패널·로그·내보내기에 남는다), J174, J177, J178. SLOT-C 보고의 「SLOT-N2 수용 기준 초안」(`packages\SLOT-C\report.md`).
- **이 꾸러미가 하는 일.** 엔진(슬롯의 기준점과 격자, 앞선 준비, 명목 끝까지 유지, 끝 읽기, 넘김 경고, 순서 기대의 자리 대기, 슬롯 안의 실패 뒤 흐름, 슬롯 안 일시 정지), 기록 판 6과 접기, 전송, 내보내기, 실행 글(`hbs_cli`), `StatusWord`와 `ux.md` 3절 표, 그리고 SLOT-N1이 넣은 「이 단계에 없음」 거부 둘을 없애 슬롯이 든 계획이 실제로 돈다. 시간 논리는 순수 핵에서 주입한 시계로 시험한다(sleep 없음). 가드는 그대로다: 모든 장비 호출이 지금 길로 간다.
- **수용 기준.**
  1. `engine/cases.timeline`의 사례 열둘이 주입한 시계로 기대 줄과 같다(격자: 깨움을 매번 ε 늦게 줘도 명목 시작이 S, S+W1, S+W1+W2. 응답이 E 뒤면 넘김 경고와 표지, 판정은 증거 규칙대로. 끝 읽기가 「한 번이라도 참」이 아님. 순서 기대의 다섯 경우. 시작 가장자리에 걸침. `on fail continue`에서 실패 뒤 동작이 기록에 있음).
  2. 기록 판이 6이고 판 1~6을 읽는다. 판 1~5 기준 기록이 그대로 읽힌다(`record6/record-version.cases`). `v6.lines`의 모든 줄이 바이트로 왕복하고, 판 1~5 기록에 판 6 멤버가 있으면 `Misplaced`다.
  3. 내보내기 판 3과 줄 단위 판 2의 머리가 `export/headers.txt`와 같고, 넘긴 슬롯의 경고 칸과 속성이 선다.
  4. 넘김만 있는 통과 실행은 끝 코드 0이다(J164).
  5. 슬롯 안의 일시 정지는 계약의 판정(`paused_in_window`, `after_pause` 기준점)이 된다.
  6. ux 낱말이 3절 표와 `StatusWord`로 옮겨지고, 그것을 빠짐없이 짝짓는 크레이트가 맞춰진다.
  7. 「이 단계에 없음」 거부가 남지 않고(`not-in-this-stage` 계획 종류와 엔진 `fit`의 거부), 슬롯이 든 `fixtures\s13\slot` 계획이 시뮬레이션으로 끝까지 돈다(프로세스 시험 하나 이상, 사건 촉발).
  8. `hbstudio/tests/fx_ask2`가 판 6에서 맞다. 기존 시험이 통과한다. 계약 문서, 기능 사양서, 설명서(슬롯 절), 코드 지도. 핵심 gate PASS.
- **별도 검토.** 엔진과 기록은 안전·프로토콜 크레이트다: Fable 검토를 받는다. 볼 곳을 보고의 「리드에게 요청」에 적는다.
- **추측 금지.** 계약과 손 fixture가 어긋나면 멈추고 보고한다. 가정 A1~A8은 계약대로 한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT SLOT-N2 <커밋> gate=PASS|FAIL`.

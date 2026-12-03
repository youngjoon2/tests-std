# SLOT-N2 별도 검토 (Fable 5.2, g2)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). SLOT-N2는 엔진의 슬롯 시간·순서 기대·끝 읽기 실행, 기록 판 6, 전송, 내보내기 판 3·줄 단위 판 2, 실행 글, `StatusWord`다. 엔진과 기록은 안전·프로토콜 크레이트라 별도 검토다(ADR 0026).
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/SLOT-N2`, 커밋 `eecd83686fa6f2c116046afecca220c9dd0cd0af`. 꾸러미의 변경은 `git -C D:\hbstudio-wt\g2 diff 8b624e56c977329fa659922742ff2c83bbe28615 350b58e099181b785a767f0d16edf701598061b0`(회차 1 fa8b66c9와 회차 2)이고, `833fee3d`는 main 합침, 그 뒤 `eecd8368`은 문서 커밋 하나다. 합친 main의 변경은 검토 대상이 아니다.
- **읽을 것.** `packages\SLOT-N2\brief.md`, `fix.md`, `report-1.md`(「별도 Fable 검토의 요점」), `report.md`, ADR 0067, 설계 6.5·6.7·7장, `hbs_engine.md`·`hbs_record.md`·`hbs_wire.md`의 SLOT 절, 판정 J164·J174·J177·J189(`packages\IMP\plan.md`), `fixtures\s13\slot\`.
- **볼 것.**
  1. 가드: 슬롯 아래의 모든 장비 호출이 지금 길(가드, `CheckedCall`)로 가는가. 앞선 준비(`subscribe`·`mark`)와 명목 끝까지의 유지가 안전 계획·정지·일시 정지·실행의 끝과 어떻게 겹치는가. 정지 요청이 슬롯 유지 때문에 늦어지는 길이 있는가.
  2. 정직성: 넘김은 경고이고 판정·끝 코드를 바꾸지 않되 숨지 않는가(J164). 「없음」에 기대는 판정이 창 전체 관측 없이 통과·실패가 되는 길, 잡아 둔 사건 4096 상한을 넘었을 때 판정 불가가 되는가, 시작 가장자리·관측 공백·약한 근거.
  3. 격자와 기준점: 명목 시작의 계산, 넘김 뒤·끝 읽기 뒤·일시 정지 뒤의 다시 기준 잡기, 사슬 끊김.
  4. 순서 기대의 자리 대기(가정 A2)와 같은 열쇠 `never`의 독립.
  5. 기록 판 6과 접기: 판 1~5 기록이 그대로 읽히는가, 판 6 멤버의 `Misplaced`, `mark` 자리 규칙의 완화가 다른 판의 기록을 잘못 받아들이는 길.
  6. 손 fixture 고침(J189)이 계약 글에서 왔는가(시험 대상 코드가 낸 줄을 붙인 흔적이 있는가).
  7. 새 시험마다 잡는 변이 하나.
- **할 수 없는 것.** 고치지 않는다. cargo는 꼭 필요할 때만 그 worktree의 `.\tools\cargo.ps1`로(매 호출 `Set-Location D:\hbstudio-wt\g2`와 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW SLOT-N2 eecd83686fa6f2c116046afecca220c9dd0cd0af verdict=<판정>`이다.

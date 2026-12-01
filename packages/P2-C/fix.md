# P2-C 수정 회차 2 (주도 세션)
- reviewed_commit: 09aed7ab10167edec8a0b406519d372f3ed86f57

main에 CSVD, TOK, ONB-2가 들어왔다. 셋 다 이 가지와 같은 문서(`ux.md` 3절과 `StatusWord`, `hbs_schema.md`, 설계 6·13장, ADR 색인, 용어집 같은 것)를 고쳤다.

## 할 것
- **N4.** main `67c119a1940486839ecce38ce2f520693e91eb5a`을 이 가지에 합치고 충돌을 푼다. 아래가 모두 남아야 한다:
  - `StatusWord`·`ux.md`·`hbs_schema.md`의 낱말: CSVD 넷, ONB-2 하나, 이 가지 다섯. 같은 차례여야 한다.
  - ADR 색인의 0056(CSVD)과 0057~0059
  - 설계 6장의 `unconverted`(CSVD)와 이 가지의 계산·묶음 글
  - `AGENTS.md`는 판 23. 이 가지의 5절 변경과 main의 6·7절이 함께 남는다.
- `scope.txt`의 base를 그 커밋으로 옮겼다. 새 셸에서 `.\ops\env.ps1`부터 실행한다.
- 핵심 gate와 자체 시험을 다시 통과시킨다. 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N4). 마지막 줄은 `REPORT P2-C <커밋> gate=PASS|FAIL`.

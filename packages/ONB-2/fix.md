# ONB-2 수정 회차 2 (주도 세션)
- reviewed_commit: 4b16db2f66a500938916267443e4d6cb585682c4

main 사본 핵심 gate는 PASS였다. 병합에서 충돌이 났다: main에 먼저 든 CSVD(StatusWord 넷)와 이 가지(`NoDebuggerPack`)가 `docs/interfaces/hbs_schema.md`의 같은 자리를 고쳤다. 주도 세션은 충돌을 손으로 풀지 않는다.

## 할 것
- **N3.** main `4a06dde4d083a55f5ec9320d07b2a465f125d634`(CSVD와 TOK가 든 main)을 이 가지에 합치고 충돌을 푼다. 두 꾸러미의 낱말이 모두 남고 `StatusWord`·`ux.md`·`hbs_schema.md`가 같은 차례다. `scope.txt`의 base를 그 커밋으로 옮겼다.
- 핵심 gate를 다시 통과시키고, 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N3). 마지막 줄은 `REPORT ONB-2 <커밋> gate=PASS|FAIL`.

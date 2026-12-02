# KEY-C 수정 회차 3 (주도 세션)
- reviewed_commit: ccd6627b8bf77f36568123de4a06e32c5a7c62e2

- **N1.** main `41d2bc09c49615170b248d92ccecb1f786b1dbd9`(PKX, CALC-N1, LB-N 병합)을 이 가지에 합친다. 충돌이 날 곳: `docs/adr/README.md`(0060과 0064·0065), `docs/interfaces/hbs_files.md`(41절, 팩 zip 설치, 42절 행 패치). 그 밖에 `ux.md` 3절과 `hbs_schema`의 `StatusWord`, 용어집, 기능 사양서, 코드 지도가 겹칠 수 있다. 두 쪽을 모두 남긴다. `StatusWord`와 `ux.md` 3절 두 표는 main의 낱말 뒤에 이 가지의 낱말을 같은 차례로 둔다. `scope.txt`의 base를 옮겼다.
- 핵심 gate를 다시 통과시킨다. 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1). 마지막 줄은 `REPORT KEY-C <커밋> gate=PASS|FAIL`.

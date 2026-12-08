# P3-C2 main 합치기 (주도 세션, 2026-12-06)

- 까닭: 수정 회차 1의 끝 fea645f3을 main 3145b770f8ddc23c4b2de24f02904ca314f71ad7 에 병합하면 `docs/interfaces/hbs_cli.md`가 충돌한다(UXR-L1이 같은 문서에 「UXR-L1」 절과 바뀐 글을 넣었다). 주도 세션은 충돌을 손으로 풀지 않는다.
- 할 일: worktree `D:\hbstudio-wt\n5`의 가지 `pkg/P3-C2`에 main `3145b770f8ddc23c4b2de24f02904ca314f71ad7`을 합친다(`git merge --no-ff 3145b770f8ddc23c4b2de24f02904ca314f71ad7`). 충돌은 두 쪽의 뜻을 모두 살려 푼다: UXR-L1의 글(두 언어의 짝, 원문 표지, 금지 이형)과 P3-C2의 계약 글. 다른 충돌이 있으면 같은 원칙이다. 합친 뒤 핵심 gate를 다시 통과시킨다(범위 파일의 base는 주도 세션이 이 main으로 옮겨 두었다).
- 새로 고치는 것은 없다. 합치기가 요구하는 것만 한다. 커밋 메시지는 `P3-C2: merge main <짧은 해시>`.
- 보고: `D:\hbstudio-wt\n5\target\p3c2\merge.md`(쓰지 못하면 마지막 메시지)에 충돌 파일과 푼 방법, gate 출력의 마지막 요약. 마지막 줄 `REPORT P3-C2 <커밋> gate=PASS|FAIL`.

## 판정 (주도 세션)

- 합치기 cb0b670a 받아들임. P3-N1의 시험 둘(`crates/hbs_plan/tests/session_plan/`, `crates/hbs_script/tests/session_forms/`)이 J207 앞의 fixture 결함을 허용하던 것은 J207이 예상한 일이다(P3-N2에 넘길 예정이던 「시험 예외 줄 삭제」). 이 꾸러미의 범위에 두 경로를 더했다. 시험의 기대값만 고친 fixture에 맞추고(허용 줄과 그 주석을 지우고, 줄 번호와 노드 id를 고침), 제품 코드는 고치지 않는다. 핵심 gate PASS 뒤 보고.

- 끝 8c04b3cc: 두 시험의 기대값만 고침(제품 코드 없음), main 사본 핵심 gate PASS. 수정 회차 1(211a4cdb, fea645f3)은 주도 세션이 보고의 항목별 답(F1~F9, 계약 10~14)을 읽음. 병합한다.

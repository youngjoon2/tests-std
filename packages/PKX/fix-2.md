# PKX 수정 회차 2 (주도 세션)
- reviewed_commit: ea05367330b257e4f445f4bd99238366b80a2025

main에 ONB-2, CSVD, TOK, LOAD, P2-C가 들어왔다.

## 할 것
- **N4.** main `6fb47d9a6fdcfc4454df962cdbc1702c5eefe1b0`을 이 가지에 합치고 충돌을 푼다.
  - 이 가지의 `StatusWord` 셋(`DigestMatches`, `DigestMismatch`, `UnavailableNoExpectedDigest`)을 `ux.md` 3절 두 표와 `hbs_schema.md`에서 main의 낱말 뒤에 같은 차례로 둔다. main의 낱말: CSVD 넷, P2-C 다섯, ONB-2 하나.
  - ADR 색인(0056~0060), 설계 4·10장, 정책 이름 목록, `tools/README.md`, `runtime.md`에서 두 쪽이 모두 남는다.
  - `scope.txt`의 base를 그 커밋으로 옮겼다. 새 셸에서 `.\ops\env.ps1`부터 실행한다.
- 핵심 gate와 자체 시험을 다시 통과시킨다. TOK가 들었으니 자체 시험도 PASS여야 한다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N4). 보안 검토가 볼 곳을 다시 적는다. 마지막 줄은 `REPORT PKX <커밋> gate=PASS|FAIL`.

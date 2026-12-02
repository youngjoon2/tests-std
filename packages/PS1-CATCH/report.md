# PS1-CATCH 보고
- rev: 24 | package: PS1-CATCH | status: done
- branch: pkg/PS1-CATCH | commit: 7cb77a94bea2b80a792d612328014b1f504ac96e | gate: PASS, 자체 시험 PASS(616)

> 주도 세션이 옮김(요약).

- **gate 규칙.** `format` 단계가 `tools/`·`ops/`의 `.ps1`을 PowerShell 파서로 읽는다. catch 절이 셋 이상인 try를 거부한다(파일:줄:절 수). 해석되지 않는 스크립트도 실패다.
- **위반은 0개다.** try 122개 가운데 셋 이상인 것은 없다.
- **자체 시험.** 사례 16개를 더했다. TOK의 옛 사례는 `catch-clauses-this-repository`로 옮겼다. 변이 여섯을 확인했다.
- **재현.** 이 PC의 5.1에서 절 셋인 try는 2000번 중 982번 틀렸다. 절 둘은 0번이었다.
- **문서.** `tools/README.md`, `quality-rules.md` LN-8.
- **요청.** `handover.md`에서 J117을 닫아 달라. 규칙을 트리 전체의 `.ps1`로 넓힐지 정해 달라.

REPORT PS1-CATCH 7cb77a94bea2b80a792d612328014b1f504ac96e gate=PASS

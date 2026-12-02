# PS1-CATCH PowerShell 스크립트의 catch 절 규칙 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/PS1-CATCH`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다.
- **배경(J117).** Windows PowerShell 5.1의 결함이다. 한 함수를 32번 넘게 부르면 컴파일된 꼴로 바뀌는데, 그 뒤로는 catch 절이 셋 이상인 try가 틀린 절을 고른다. TOK 꾸러미가 빌드 자리 코드에서 실제로 겪었다(`packages\TOK\report.md`).
- **할 일.**
  1. **규칙을 gate에 둔다.** 저장소의 모든 `tools\**\*.ps1`, `ops\**\*.ps1`에서 catch 절이 셋 이상인 try를 거부한다. 형식 단계나 맞는 단계를 고르고 까닭을 적는다.
     - 규칙은 PowerShell 구문 트리(AST)로 센다. 글자 맞추기로 세지 않는다.
     - 실패 줄에는 파일, 줄, 절의 수가 나온다.
  2. **지금 있는 위반을 고친다.** catch 하나에 `-is` 검사로 가른다(TOK의 고침과 같은 꼴). 동작은 바꾸지 않는다.
  3. **자체 시험.** `tools\test-gate.ps1`에 규칙의 사례(셋은 거부, 둘은 받음, 중첩 try)를 더한다.
  4. **문서.** `tools/README.md`와 `docs/architecture/quality-rules.md`에 규칙을 적는다.
- **수용 기준.** 핵심 gate와 자체 시험이 PASS다. 위반이 0개다.
- **보고.** 마지막 줄은 `REPORT PS1-CATCH <커밋> gate=PASS|FAIL`.
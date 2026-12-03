# P3-C2 별도 검토 (Fable 5.2, n5)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). P3-C2는 3단계의 계약 변경이다: 묶음 E(세션 메서드), 안전 계획의 세션 항목, 기록 판 7, `basis`, 아티팩트, 비밀의 표지와 가림, 표 인자, 팩 프로세스 시작 기한. 프로토콜과 장비 안전 계약이라 별도 검토다(DRAFT-3 시험 전략, ADR 0026).
- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/P3-C2`, 커밋 `d3039a4df45faeeb0d95cf7ab41b796990b6e0ef`. 변경은 `git -C D:\hbstudio-wt\n5 diff 997706f644449cf6579fe6b72973a424e160c86d...d3039a4df45faeeb0d95cf7ab41b796990b6e0ef`다.
- **읽을 것.** `packages\P3-C2\brief.md`, `scope.txt`, `report.md`(「리드에게 요청」 2의 볼 곳), ADR 0061·0062(P3-C1 몫과 이 꾸러미가 더한 절), `packages\DRAFT\DRAFT-3.md` A~D, 판정 J113·J199·J202·J205(`packages\IMP\plan.md`), `quality-rules.md` 7장(가드).
- **볼 것.**
  1. 안전: 세션 시작 전에 그 세션이 든 안전 계획의 저장이 확인되는가. 안전 차례(세션 먼저, `stopped_by`, 채널)와 모든 종료 경로(EOF, 끊김, safe-only 재시작 뒤, 엔진 종료)에서 세션이 멈추거나 `unknown`으로 남고 멈췄다고 하지 않는가. 모르는 id의 처리.
  2. 정직성: 근거 없는·뒤집힌·잃은 집계가 판정 불가가 되는가. 세션의 실패가 경고일 뿐 판정을 바꾸지 않는다는 것이 정직성 규칙과 맞는가.
  3. 비밀: 값이 기록·일지·제어 통로·시뮬레이터 어디에도 가지 않는가. 가림 규칙(바이트, 16진 둘, 긴 값부터)의 빈틈. L-SECRET-DERIVED.
  4. 아티팩트: 경로 규칙(재분석 지점, 장치 이름, 실행 폴더 밖), 결과 차례, 한도(16 GiB, 드라이브 여유)와 그 근거.
  5. 전송: 멤버 차례, 앞 묶음 몸에 붙는 멤버의 호환, 판 7과 판 1~6 읽기, `session_id`를 호스트가 짓는 결정.
  6. 손 fixture가 손으로 쓴 것이고 계약 문장과 맞는가. 새 시험마다 잡는 변이 하나.
- **할 수 없는 것.** 고치지 않는다. cargo는 꼭 필요할 때만 그 worktree에서(매 호출 `Set-Location D:\hbstudio-wt\n5`와 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW P3-C2 d3039a4df45faeeb0d95cf7ab41b796990b6e0ef verdict=<판정>`이다.

# P3-C2 3단계 계약 2: 묶음 E, basis, 아티팩트, 기록 판 7, 엔진의 세션 몫 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/P3-C2`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경·ADR·계약·보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`이다.**
- **설계의 원천.** `packages\DRAFT\DRAFT-3.md`의 A~D(전송·기록·호스트 몫)와 「꾸러미 나눔 안」의 P3-C2 줄, P3-C1이 병합한 계약(ADR 0061·0062, `hbs_catalog.md`·`hbs_plan.md`·`hbs_sim.md`의 「P3-C1」 절, 손 fixture `fixtures\s15\session\`), P3-C1 보고(`packages\P3-C1\report.md`)의 「P3-C2 수용 기준 초안」, 판정 J113·J199·J202.
- **이 꾸러미가 하는 일(계약 변경).** P3-C1 보고의 P3-C2 초안 전부: 묶음 E(`device.session_start/update/read/stop`, `device.session_event`, `device.safe_plan`의 `session_id`)와 그 손 대화록, `basis`의 바이트와 판정 규칙, `artifact_dir`·`artifacts`와 결과 낱말 여섯, **기록 판 7**(판 1~6은 그대로 읽힘), 표 파일의 `PlanInput`·입력 다이제스트, 코드 명령 매니페스트의 `artifacts`·`secret`, 팩 프로세스 시작 기한 상수(J199), `hbs_engine.md`의 가드·시작 전 안전 계획 저장·해제 차례·`unknown`·집계 판정 불가(ADR 0061 결정 6·8). ADR 0061·0062에 전송·기록·호스트의 결정을 더한다(보호 경로). `tools/policy/wire-fields.txt`(새 전송 필드). 골격(`NotInThisStage`).
- **수용 기준.** 계약 문서의 예가 손 fixture(대화록, 판 7 손 기록, 가림 사례)로 있고 판 필드가 있다. 골격이 컴파일되고 기존 시험이 통과한다. 핵심 gate PASS.
- **별도 검토.** 프로토콜·안전 계약이다: Fable 검토를 받는다(DRAFT-3 시험 전략). 볼 곳을 보고에 적는다.
- **보고.** `AGENTS.md` 8절 형식. 「리드에게 요청」에 P3-N2·N3·N4·N6의 수용 기준 초안을 지금 사실로 고쳐 적는다. 마지막 줄은 `REPORT P3-C2 <커밋> gate=PASS|FAIL`. gate는 끝날 때까지 기다린 뒤 보고한다.

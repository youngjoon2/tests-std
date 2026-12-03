# P3-N1 3단계 구현 1: 세션·집계·아티팩트·비밀의 선언과 언어 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/P3-N1`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.**
- **계약.** P3-C1이 병합한 계약: ADR 0061·0062, 설계 2·3·4·5·6·13장의 P3-C1 몫, `hbs_schema.md`·`hbs_catalog.md`·`hbs_script.md` 33절·`hbs_plan.md`·`hbs_sim.md`의 「P3-C1」 절, 손 fixture `fixtures\s15\session\`. P3-C1 보고의 「P3-N1 수용 기준 초안」과 「리드에게 요청」 1(범위). 판정 J202.
- **이 꾸러미가 하는 일.** `hbs_schema`(`ValueType::Secret`), `hbs_catalog`(세션·집계·아티팩트·비밀 선언의 복호와 검사, `Keyword::Update`와 `KEYWORD_ENTRIES`), `hbs_script`(`update`, `$secret.<이름>`), `hbs_plan`(결합, 결합 진단 열하나, 계획 글·투영·사전 점검·완성, 표 파일), `hbs_workspace`의 작성 목록 짝, 그리고 새 갈래를 빠짐없이 받아야 하는 크레이트(`hbs_view_monitor`, `hbs_bench`, `hbs_record`, `hbs_cli`, `hbs_engine`, `hbs_knowledge_mcp`, `hbs_wire` 등)의 match. 엔진·전송·기록·호스트의 실행은 하지 않는다: 세션, 갱신, 핸들 읽기, 집계, 비밀, 표 인자의 줄에는 계약대로 `not-in-this-stage` 단계 거부를 내고, 엔진에도 이중 방어를 둔다(SLOT-N1 전례). 조용히 빠진 채 도는 길이 없어야 한다.
- **수용 기준.** P3-C1 보고의 P3-N1 초안 전부(사례마다의 지적, 진단 표의 바이트, 말뭉치의 무손실 왕복과 표준 꼴, 속성 시험, 키워드 34와 25절 표, 표 파일 셋, 단계 거부, `keywords` 시험의 빼기 삭제). 기존 시험 통과. 계약 문서, 기능 사양서(「계약은 있고 구현은 아직」 절), 코드 지도. 핵심 gate PASS.
- **추측 금지.** 계약과 fixture가 어긋나면 멈추고 보고한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT P3-N1 <커밋> gate=PASS|FAIL`. gate는 끝날 때까지 기다린 뒤 보고한다.

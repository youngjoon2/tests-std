# REV-DBG-C 디버거 팩의 장비 없는 기준 적합성 상대: 계약 변경 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/REV-DBG-C`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n4`이다.**
- **설계의 원천.** `packages\DRAFT\DRAFT-REV.md` 7절(R-10)과 판정 J161(소유자 답 Q4: TRACE32는 상대 없이 관찰만 유지). 리뷰 요청 R-10(`packages\REV\plan.md`).
- **문제.** `hbs pack test`는 `test_peer`를 선언하지 않은 실행 드라이버를 거부한다. 두 디버거 템플릿(`templates\rsp_debugger`, `templates\t32_debugger`)에는 없다. 그래서 품질 규칙 HB-27로 벤치에서 `debugger@1`의 `connect`·`halt`·`go`·`step`(stimulate)이 무장되지 않는다. 사실 확인부터 한다: 엔진이 HB-27을 강제하는 자리.
- **이 꾸러미가 하는 일(계약 변경, 구현은 REV-DBG-N).**
  - **ADR 0068.** RSP 디버거 팩의 가상 타깃 적합성 상대, TRACE32는 상대 없이 관찰만(그 까닭과 거부 글), 이름 붙은 한계 L-CONF-RSP-PEER, L-CONF-RSP-RESET. `docs\adr\README.md` 색인.
  - **계약 문서.** `conformance.md`(RSP 가상 타깃 상대: 받는 패킷의 닫힌 목록, 목록 밖은 빈 답과 일지, 상한, 독립 쌍둥이와의 견줌, 필수 집합 Base·`declarations`·SafetyEof를 어떻게 덮는가), `hbs_bench.md`(`test_peer`의 `framing.kind = "rsp"`와 `[driver.test_peer.target]` 초기 상태 표, 적합성 전용 `settings`), `hbs_driver_gdb.md`(적합성 세션에서 터널 바이트 통로로 여는 것, 제품 경로 TCP는 그대로), `hbs_driver_t32.md`(관찰만 유지, `pack test`의 거부 글), `hbs_link.md`, `hbs_cli.md`(`pack test`의 투영과 글).
  - **골격.** 공개 표면(프레이밍 종류, 타깃 표 타입)을 컴파일되는 타입으로 두고 본문 자리는 `NotInThisStage`.
  - **손 fixture.** `conformance\debugger@1.vectors`에 RSP 손 바이트 줄(프레임, 합계, ack, 탈출, 정지 답 몇 개. 각 줄에 공개 규격 문서의 절)과 거부 사례. 틀린 드라이버를 잡는 재생 대화록(합계가 틀린 패킷, ACK만으로 정지 확인, EOF에서 정지 지령 빠짐, 잘린 답 뒤 자동 재전송). 시험용 타깃 배치 예(`conformance-target.toml` 꼴). 모두 지은 값이고 그렇게 표시한다.
- **금지.** GDB와 서버 소스를 열지 않는다(GPL, LC-2). RSP는 공개 규격 문서로만 쓴다. 루프백 TCP를 `pack test`에 열지 않는다. 실장비 검증 수준을 올리지 않는다.
- **수용 기준.**
  1. 계약 문서의 예가 손 fixture로 있고 판 필드가 있다.
  2. 골격이 컴파일되고 기존 시험이 그대로 통과한다(새 프레이밍은 아직 `NotInThisStage`로 거부되어도 된다. 그 사실을 계약에 적는다).
  3. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 「리드에게 요청」에 REV-DBG-N의 수용 기준 초안(초안 7절 기준)과 별도 검토가 볼 곳을 적는다. 마지막 줄은 `REPORT REV-DBG-C <커밋> gate=PASS|FAIL`.

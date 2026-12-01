# BB3-FIX-TAIL 수정 회차 3 (주도 세션, 판정 J107)
- reviewed_commit: a34e48caebbd56357e67332741ba65ed011a5d46

수정 회차 2의 보고(`report-3.md`)를 받아들인다. 이 회차가 이 꾸러미의 마지막이다.

## 할 것
- **N5(요청 2, 받아들임).** `hbs_view_settings`의 `unreadable_text_in`(`설정 파일을 읽지 못함: {message}`)이 J85 규칙을 따른다: `hbs_workspace::document_words::io_text_in`을 쓰거나 같은 규칙으로 짓는다(계층 규칙 안에서). 두 언어 시험, 계약 `hbs_view_settings.md`, 바뀐 글이 있는 문서. 범위에 `crates/hbs_view_settings/**`, `docs/interfaces/hbs_view_settings.md`를 더했다.
- **N6(요청 1, 지금은 고치지 않음).** 통로의 글(`hbs_control_mcp`의 `ChannelError::Io(String)`, `ChannelEnd::Io`, `hbs_assist`의 통로 글)은 운영체제 코드를 이미 잃은 자리이고 `ux.md` 3의 `통로가 닫힘` 행이 원문으로 정했다. 이어받기 안내 `docs/process/handover.md` 3.4의 BB3 표에 열린 줄로 적는다(J85와의 관계, 코드를 잃는 자리). 같은 표에 이 꾸러미가 닫은 것(J101 주석과 시험 이름, J85의 `assess_new`·`io_text_in`·`hbs_assist`·설정 창, `No record selected`)을 닫힘으로 적는다. 범위에 `protected docs/process/handover.md`를 더했다.

같은 worktree와 가지에 커밋을 더하고, 핵심 gate를 다시 통과시키고, 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N5, N6). 마지막 줄은 `REPORT BB3-FIX-TAIL <커밋> gate=PASS|FAIL`.

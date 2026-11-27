# AIC-M 조작 서버와 파이프 (AI 조작 통로, 물결 2, N)

## 문제

소유자 요구(2026-11-27): AI 에이전트가 앱의 주요 동작을 사람의 명령과 같은 길로 조작한다. 계약 59(`docs/interfaces/hbs_control_mcp.md`)는 에이전트가 띄우는 stdio MCP 서버 `hbs_control_mcp.exe`와, 서버가 앱에 닿는 대화마다의 이름 있는 파이프를 정했다. 크레이트는 골격(`NotInThisStage`)이고, 코덱(`hbs_wire::operate`)은 AIC-W가 넣었다.

## 목표

`hbs_control_mcp`의 본문(서버와 앱 쪽 끝 `host::Channel`)을 쓴다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-M」 절이다.

## 판단 (주도 세션)

1. 서버는 메시지를 옮길 뿐 판단하지 않는다. 가용성, 승인, 수행은 앱(조립과 `hbs_assist`)이 한다. 서버가 짓는 답은 계약이 정한 것(`channel_closed`, 악수의 오류, 취소된 요청에 답하지 않음)뿐이다.
2. 파이프는 이 사용자만 연다(보안 서술자), 원격 클라이언트를 거부하고, 인스턴스가 하나다. 표(ticket)의 비밀이 맞지 않으면 아무 요청도 받지 않고 닫는다. 이것은 별도 검토(ADR 0026: 프로토콜과 보안)가 본다.
3. `windows` 크레이트의 기능을 더하는 것을 받았다(판정 파일 「AIC-C」의 요청 5). 기능은 plan.md가 적은 것 안에서 필요한 만큼만이다. 새 크레이트는 들이지 않는다.
4. 프로세스 띄우기와 네트워크는 없다(`AGENTS.md` 5절의 8, api 규칙 `control-mcp`). 시험이 서버 실행 파일을 띄울 때는 testkit의 한도 있는 감독기로 한다.
5. 시험은 손 기준 `fixtures/s10/control/*.operate`를 바이트로 본다. 서버가 뱉은 바이트로 기준을 고치지 않는다. 어긋나 보이면 고치지 말고 보고한다.
6. MCP 요청 id가 JSON으로 256바이트를 넘는 `tools/call`은 앱에 보내기 전에 거부한다(계약 59의 6.5·6.6절, `hbs_wire::operate::check_mcp_id`, 판정 파일 「AIC-W」의 요청 4). 그 거부를 보는 시험을 둔다.
7. 인사 뒤 읽지 못한 줄과 계약에 없는 메시지는 계약 59의 6.3·6.4절대로 다룬다. 계약에 없는 오류 답이 필요하면 짓지 말고 보고한다(판정 「AIC-W」의 W5).

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md` 전부(특히 5·6·9·10·11·12절)
- `docs/interfaces/hbs_wire.md`의 「AI 조작」 절, `docs/interfaces/hbs_rpc.md`의 JSON-RPC 줄 읽기
- `docs/architecture/dependencies.md`의 `windows` 행
- `fixtures/README.md`의 「AI 조작의 폴더」
- `tools/README.md`의 `reach`와 api 규칙 `control-mcp`
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「겹침의 차례」, 「AIC-M」
- `D:\hbstudio-wt\coord\packages\AIC-W\report.md`(코덱의 표면)

## 범위

`scope.txt`의 경로다. 같은 물결의 AIC-V(G 차선, 카드 뷰)와 겹치지 않는다.

## 수용 기준

plan.md 「AIC-M」의 수용 기준 1~7이다. 덧붙여:

8. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
9. `docs/interfaces/hbs_control_mcp.md`에서 이 꾸러미가 쓴 자리의 「시험」 줄과 상태 줄을 맞춘다.
10. 시험은 실제 AI 에이전트, 바깥 네트워크, `%LOCALAPPDATA%\hbstudio`를 쓰지 않는다. 파이프 이름은 시험마다 새로 짓는다.

## 추측 금지

- MCP의 판(개정)과 악수의 멤버는 계약 59의 6.5절과 손 기준에서만 읽는다.
- 파이프의 시간 한도나 재시도를 짓지 않는다. 계약에 없으면 보고한다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-M\report.md`

# AIC-C 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다. 계획은 같은 폴더의 plan.md다.)
- rev: 17 | package: AIC-C | status: done
- branch: pkg/AIC-C | commit: 93130547f740820a09b794dfa895a4c61c1e31fc | gate: PASS

## 변경 요약

커밋 하나, 62개 파일(+2785, −37).

- **결정 기록.** `docs/adr/0045-ai-agent-operates-the-app.md`(새로)와 색인 행(`docs/adr/README.md`).
  - 맥락: 소유자의 요구와 세 답(말 그대로).
  - A: 판단 1~9.
  - B: 판단을 읽은 것 셋. 10은 "설정"을 모양 설정 넷으로 읽음, 11은 실행 전 확인을 사람만으로 읽음, 12는 무장이 세션에 한 번.
  - C 13~20: 계약이 정한 것(서버, 파이프와 표, 턴 묶음, 승인 단위, 설정 키, 기록 멤버, 언어, 미검증).
  - 근거, 결과, 대체하는 기록. 대체하는 것은 ADR 0021과 0022의 3에 있는 "어떤 도구도 엔진에 닿지 않는다"다.
- **설계.**
  - 9장: 조작 절(같은 길, 등급, 사람만, 승인과 설정 11, 무장, 차례, 보이기, 통로, 돌려주는 사실). 마지막 줄을 "장비 링크와 무장 토큰에 닿는 도구는 없다. 조작은 같은 길 하나로만 엔진에 닿는다"로 바꿨다.
  - 13장: 제외에서 "에이전트가 시작하는 실행"을 지웠다. 위험 하나와 첫 걸음에 두지 않은 것 한 줄을 더했다.
  - 10장: AI 조작 카드 행, 설정 행의 설정 11, 상태 낱말 줄.
  - 11장: 크레이트 표에 `hbs_control_mcp`, 의존 규칙 8.
  - 7장: AI가 시작한 벤치 실행도 무장은 사람, 실행 전 확인, 기록 머리의 `started_by`.
  - README: 9장 칸과 결정 단락.
- **규칙과 명세.**
  - `quality-rules.md` 2장: 설정 11 행(번호 칸은 `11(계약 59)`, 아래 「계약과 다른 점」 1)과 키 `agent_operations_without_approval`, "아홉"을 "열"로, HB-19.
  - `ux.md` 3절: 「AI 조작의 낱말」 표(축 하나, 고정 문구 둘), 아이콘 행. 8절의 [요구] 둘, 8.1의 행 넷과 MCP 서버 문장, 11절(설정 11 항목, 파일의 키, 항목 수).
  - `requirements.md`: AST-7 고침, AST-10~AST-17, ENG-14와 3장의 제외 고침, ACC-7.8~ACC-7.14와 대응 행, "AIC" 단계의 읽기.
  - `glossary.md`: 낱말 일곱과 AI 조작 축 다섯 행.
  - `interfaces.md`: 3.7절과 계약 59 행.
  - `dependencies.md`: `serde_json`과 `futures`를 쓰는 곳에 `hbs_control_mcp`, `windows` 규칙에 파이프의 쓰임.
- **계약 59.**
  - 새 문서 `docs/interfaces/hbs_control_mcp.md`.
    - 동작 표 서른셋: 조회 10, 바꿈 13, 실행 4, 벤치 3, 안전 쪽 3. 칸은 같은 길, 인자, 결과, 쓸 수 없는 이유다.
    - 사람만(3.6), 주도 세션 판단 필요(3.7), 승인과 설정 11(4), 차례·턴·취소·끝(5).
    - 통로(6): 띄우기, 표, 파이프, 메시지, MCP, 오류 코드.
    - 사실의 꼴과 언어(7), 기록의 시작한 쪽(8), 기준 대화록(9), 골격(10), 보장(11), 미검증(12), 물음(13).
  - 각 크레이트 문서에 「AI 조작」 절을 더했다:
    - `hbs_agent`, `hbs_assist`(표면, 차례, 카드 제목 서른셋), `hbs_knowledge_mcp`, `hbs_shell`
    - `hbstudio`(「AI 조작의 조립」), `hbs_station`, `hbs_engine_client`, `hbs_runs`
    - `hbs_record`(「시작한 쪽」), `hbs_wire`, `hbs_view_conversation`, `hbs_view_settings`, `hbs_view_results`, `hbs_workspace`
- **골격.**
  - 새 크레이트 `hbs_control_mcp`(IO, 라이브러리와 실행 파일): `parse_server_args`, `load_ticket`, `serve`, `host::Channel`(`open`, `next_event`, `reply`, `close`), 사건과 오류 타입.
  - `hbs_wire::operate`: 상수, `Grade`, `OPERATIONS`(진짜), `Operation`과 인자 타입, `Words`, `Approval`, `Refusal`, `Outcome`, `Ticket`, `Hello`, `RequestId`, `ChannelMessage`, `OperateError`, 코덱 일곱(골격).
  - `hbs_record::started_by`: `StartedBy`, `StartedByRecord`, `AgentName`, `AgentApproval`(철자는 진짜).
  - `hbs_agent`: `OPERATE_SERVER_NAME`, `OpenControl`, `ControlFailure`, `OpenFailure::Control`, `Conversation::open_with_control`(골격).
  - `hbs_assist::operate`: 카드·상태·답·통로·스냅샷·사건·오류 타입, `Assist::operations`(진짜)와 메서드 다섯(골격), `EventEmitter<OperateEvent>`.
  - `peer.rs`: 새 `OpenFailure` 갈래의 글만 더했다.
  - 본문이 필요한 자리는 `NotInThisStage`다.
- **크레이트 들이기.**
  - 뿌리 `Cargo.toml`, `Cargo.lock`.
  - `tools/policy/layers.json`: io 집합, 크레이트 행, `hbs_assist`의 의존, `reach` 규칙 하나, `api` 규칙 `control-mcp`(프로세스 띄우기와 `std::net` 금지), `testBins`의 `hbstudio`.
  - `tools/policy/wire-fields.txt`: 쉰 이름(동작 서른셋, 통로 메서드 셋, 멤버와 철자 열넷).
  - `crates/hbs_assist/Cargo.toml`.
  - `clippy.toml`은 두지 않았다. IO 크레이트이고 `@spawn`이 아니며, 둘째 `clippy.toml`은 gate가 거부한다.
- **손 기준 `fixtures/s10/control/`(열하나).**
  - `ticket.json`
  - `look.operate`, `allowed-simulation.operate`, `refused.operate`, `unavailable.operate`, `bench-arming.operate`, `without-approval.operate`, `turn-cancel.operate`, `ticket-refused.operate`. 꼴은 `hbs-operate 1`이다: `a>`·`a<`는 MCP, `p>`·`p<`는 파이프, `!`는 앱의 사건이다.
  - `agent-start.transcript`(`hbs-transcript 1 control`)
  - `agent-started.run.jsonl`: `fixtures/s9/operator/answered.run.jsonl`의 머리에 `started_by` 하나를 손으로 더했다.
- **시험.** `crates/hbs_control_mcp/tests/control_mcp.rs`에 다섯(손 기준의 꼴), `hbs_wire` 소스 안에 하나(표와 갈래), `hbs_record` 소스 안에 하나(철자).
- **BB-FG 별도 검토 F1의 글 고침.**
  - `hbs_station.md` 「기록부의 읽기」, `hbs_view_bench.md` 「한 읽기」, `hbstudio.md` 「읽기」의 윗 항목이 이제 「읽기의 차례」와 같은 규칙을 말한다: 배경 읽기는 `note_ledger_read`, `note_ledger`는 곧바로 끝나는 읽기뿐.
  - `hbs_workspace.md`의 예제 시험 수: 검토는 넷이라 했지만 `src/example.rs`에는 지금 다섯이 있어 다섯과 그 이름을 적었다.
  - F1의 셋째(`hbs_view_review.md`)는 BB-DOC의 파일이라 건드리지 않았다.

## 수용 기준별 근거

1. **ADR 0045.** 요구와 세 답은 맥락에 말 그대로, 판단 1~9는 결정 A에 있다. 색인 행이 있다.
2. **설계와 판단이 맞음.**
   - 9장의 옛 마지막 줄을 바꾸고 13장의 제외를 지웠다.
   - 범위 안의 docs에서 "하드웨어로 가는", "무장 토큰에 닿지", "에이전트가 시작하는 실행", "지식 통로뿐"을 찾아 모두 고쳤다.
   - 범위 밖에 남은 것은 「계약과 다른 점」 4다.
3. **계약 문서가 정하는 것.** 모두 `hbs_control_mcp.md`가 원문이다.
   - 동작 표: 3절.
   - 승인과 설정 11: 4절, `quality-rules.md` 2장, `hbs_workspace.md`·`hbs_view_settings.md`의 절.
   - 통로: 6.1~6.6절과 5절.
   - 기록의 시작한 쪽: 8절, 그리고 record, wire, runs, view_results 문서.
   - 사실의 꼴과 언어: 7절.
4. **기준 대화록.**
   - 일곱 경우: 조회 `look`, 승인된 시뮬레이션 실행 `allowed-simulation`, 거부 `refused`, 「쓸 수 없음(이유)」 `unavailable`, 사람의 무장 `bench-arming`, 설정 11 `without-approval`, 턴 취소 `turn-cancel`.
   - 더해서 인증 거부 `ticket-refused`, 엔진 대화록, 기록이 있다.
   - 꼴을 보는 시험 다섯이 잡는 것:
     - 답의 id가 열린 요청에 맞지 않음.
     - 도구 목록이 `OPERATIONS`의 이름·설명·차례와 다르거나 스키마가 닫히지 않음.
     - MCP 결과의 글이 앱의 `result` 바이트와 다르거나 `isError`가 틀림(결과 열을 센다).
     - 표의 꼴이 틀리거나, 틀린 비밀이 `ticket-refused` 밖에 있음.
     - 기록의 본문이 원천 기록에서 벗어나거나, 머리와 시작이 다른 값을 말함.
5. **골격과 `layers.json`.** gate가 "51 workspace crate(s) checked against the policy"라고 쓰고 clippy와 시험이 통과한다.
6. **plan.md.** 꾸러미 일곱, 물결 넷이다. 같은 물결의 범위는 겹치지 않고, 다른 물결의 겹침은 표로 적었다. 꾸러미마다 수용 기준이 있다.
7. **핵심 gate PASS.** 아래 출력.

## 설계 결정과 이유

1. **이름 있는 파이프.** 이 사용자만의 접근 목록, 원격 거부, 인스턴스 하나다. 루프백 TCP를 고르지 않은 까닭: 같은 PC의 다른 사용자에게 열리고 `std::net`은 `hbs_transport` 밖에서 금지다. `control-mcp` 규칙은 `OpenOptions`를 막지 않는다. 서버가 파이프에 붙어야 하기 때문이다.
2. **표는 파일이고 인자는 `--ticket <경로>` 하나.** 지식 서버의 `--snapshot`과 같은 꼴이다. 인자에 비밀을 실으면 프로세스 목록에 보이고, 환경 변수 읽기는 금지다.
   - 표는 `hbs_agent`가 쓴다.
   - 파이프는 `hbs_control_mcp::host`가 만들고 `hbs_assist`가 지닌다. `hbstudio`는 exe 층이라 IO 크레이트에 의존할 수 없다.
3. **서버는 얇다.** 에이전트도 표를 읽고 파이프에 붙을 수 있으므로 경계는 앱이다. 서버는 이름과 인자의 꼴만 본다.
4. **진행 중인 턴에만, 한 번에 하나.**
   - 턴 취소는 아직 수행하지 않은 조작을 거부한다: 허용 기다림, 무장 확인 기다림, 실행 전 확인 기다림.
   - 철회는 허용 기다림만 끝낸다.
5. **가용성 먼저, 수행 바로 전에 다시.** 조립은 `Check`에서 가용성을 먼저 보고, 쓸 수 없는 조작에는 승인을 묻지 않는다. 팔레트처럼 수행 바로 전에 한 번 더 본다.
6. **`started_by`는 AI의 시작에만.** 사람의 시작에 `person`을 싣는 안은 버렸다. 앱의 시작 줄을 견주는 앞 손 대화록 열여덟 개의 바이트가 바뀐다. 앱과 엔진은 같은 판이므로 멤버가 없으면 AI 조작이 시작하지 않은 실행이다. 화면은 그때 사람이나 명령줄로 짓지 않는다.
7. **기록 판은 오르지 않는다.** 선택 멤버를 더하는 자라는 규칙이다(FX-CLI5 전례).
8. **언어.** 서버의 고정 글은 영어이고, 화면의 글은 두 언어의 짝 그대로 돌려준다.
9. **등급을 지어내지 않았다.** 판단에 없는 동작은 3.7절에 도구 없이 두었다. 사람의 줄의 답은 설계 7장이 이미 정했으므로 사람만이다.
10. **골격이 범위 밖을 깨지 않게 했다.** 범위 밖 크레이트가 구조체 식으로 짓는 타입에는 필드를 더하지 않았다: `Header`, `control::Start`, `RunChoices`, `Open`, `SettingKey`, `ConversationPlaces`. 새 타입, 함수, 모듈만 더했다.
11. **사건 타입을 따로 뒀다.** `AssistEvent`를 넓히지 않고 `EventEmitter<OperateEvent>`를 더했다.
12. **도구 설명의 꼴.** 모든 설명이 등급별 맺음말 두 문장 가운데 하나로 끝나고, 시험이 그것을 본다.

## gate 출력

```
[gate] Paths: 62 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 816 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3196 files (3184 text, 12 binary and not read, 0 unreadable); 14 banned terms; 195 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 35 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] Compiled sources: 2558 file(s) from 81 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 601 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **설정 11의 번호 칸.** 표의 행은 `| 11(계약 59) |`이다.
   - 범위 밖의 `hbs_workspace` `tests/surface/contract27/settings.rs`가 번호 행이 1~10이고 `SETTING_KEYS`(아홉)와 같다고 본다.
   - 꾸러미 S가 키를 더하면서 `11`로 고친다. 표 아래 문장이 그렇게 적는다.
2. **ux 3절의 낱말 자리.** 새 낱말은 두 고정 어휘 표가 아니라 그 뒤의 「AI 조작의 낱말」 표에 있다.
   - `hbs_schema` `tests/language`가 두 표를 `StatusWord::ALL`과 차례대로 견주고, `hbs_schema/src`는 범위 밖이다.
   - 꾸러미 V가 `StatusWord`에 더하면서 위 표로 옮긴다.
3. **골격에 없는 필드.** 다음은 계약 글로만 있다: `Header::started_by`, `Start::requested_by`, `StartRequest`, `RunChoices::started_by`, `SettingKey::AgentOperationsWithoutApproval`, `ConversationPlaces`의 조작 서버 자리. 꾸러미 R, S, P가 더한다.
4. **범위 밖에 남은 옛 문장.**
   - `docs/design/16-stages-3-to-7.md` 83, 1480, 1515, 1545, 1626행: "하드웨어로 가는 길 없음", "넘기는 MCP 서버는 지식 통로뿐", "에이전트가 시작하는 실행 제외".
   - `docs/spec/zed-reference.md` 30, 514, 735, 751행: "넘기는 MCP 서버는 지식 통로뿐".
   - ADR 0021과 0022는 고치지 않았다. 0045가 그 문장을 대체한다고 적었다.
5. **`NotInThisStage` 서른다섯은 모두 이 꾸러미의 골격이다.** base에는 0이었다.
   - `hbs_wire/src/operate.rs` 10
   - `hbs_control_mcp` 15(ticket 6, host 5, server 3, lib 1)
   - `hbs_assist` 8(lib 5, operate 2, peer 1)
   - `hbs_agent` 2
6. **포맷.** 토큰 스크립트로 `cargo fmt --all`을 한 번 돌렸다. 이 꾸러미가 쓴 `.rs` 넷의 줄 바꿈만 바뀌었다. Edit/Write만 쓰라는 덧붙인 사실과 어긋나는 점이라 적어 둔다.
7. **미검증.** 실제 에이전트를 띄우지 않았다(계약 59의 12절):
   - 세 에이전트가 둘째 MCP 서버를 띄우는지.
   - 도구 호출 전에 자기 권한 요청을 보내는지.
   - 도구 호출을 취소하는지.
   - 긴 도구 호출에 시간 한도를 두는지.

## 의존성과 lock 변경

- `hbs_control_mcp`의 의존: `hbs_rpc`, `hbs_wire`, `serde_json`, `futures`(모두 허용 목록 안), dev 의존 `hbs_record`. `hbs_assist`에 `hbs_control_mcp`를 더했다.
- `Cargo.lock`: 새 패키지 하나와 `hbs_assist`의 의존 한 줄뿐이다. 외부 패키지는 늘지 않았다.
- `windows` 기능은 아직 쓰지 않는다. 꾸러미 M이 Win32_System_Pipes, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_Foundation, Win32_System_Threading을 요청할 것이다.

## 리드에게 요청

1. **무장의 횟수(B의 12).** 지금 계약은 O2대로 세션에 한 번이다. 이미 무장된 세션에서는 카드나 설정 11이 그 실행의 승인이다. 권장: 지금대로.
2. **3.7절 동작의 등급.** 권장:
   - 사람만: 에이전트 경로와 설정 11의 바꿈, 무장 유지, 정지 유지, 새 프로젝트, 기록 삭제.
   - 벤치 등급: 벤치 탐색, 연결 닫기.
3. **B의 10과 11의 읽기를 확인해 달라.** 10은 "설정"을 모양 설정 넷으로, 11은 실행 전 확인을 사람만으로 읽은 것이다.
4. **두 번 묻기(미검증).** 에이전트가 도구 호출 전에 권한 요청을 보내면 권한 카드와 조작 카드가 둘 다 뜬다. 설정 11은 앞의 것을 끄지 못한다.
5. **`windows` 기능 요청.** 꾸러미 M의 몫이다(`dependencies.md` 2장의 절차).
6. **`wire-keys.txt`.** 흔한 이름(`card`, `facts`, `secret`, `pipe` 등)은 병합 뒤 주도 세션 몫이다. 뚜렷한 이름만 `wire-fields.txt`에 더했다.
7. **물결 3의 G 차선 둘.** R과 A가 둘 다 G 차선이다. R이 `hbs_runs`, `hbs_station` 시험, `hbs_view_run`의 구조체 식을 고쳐야 해서다. 함께 돌리지 않으면 R 다음 A.
8. **범위 밖 옛 문장의 처리.** 「계약과 다른 점」 4의 16장과 `zed-reference.md`.
9. **계약 번호 59.** 등록부의 3.7절로 새로 두었다.

REPORT AIC-C 93130547f740820a09b794dfa895a4c61c1e31fc gate=PASS

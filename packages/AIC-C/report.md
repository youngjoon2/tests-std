# AIC-C 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-C | status: done
- branch: pkg/AIC-C | commit: 26c8805de6021bfe177120dceb055e5f8f051e94 | gate: PASS

## 변경 요약

수정 회차 1. 앞 커밋 93130547 위에 커밋 하나(26c8805d)를 더했다. 판정과 결함마다 한 일(모두 고침, 이의 없음):

- **J1 (AI 벤치 실행마다 사람의 확인): 고침.**
  - ADR 0045 B의 12를 주도 세션의 판정으로 다시 썼다. 사람이 시작하는 실행은 O2 그대로다.
  - 계약 59를 맞췄다: 3.4절의 `start_bench_run`(`arming`: `armed_by_person` | `confirmed_by_person`), 4.2절, 4.3절(무장 / 벤치 실행 확인 / 실행 전 확인 / 마법사), 11절의 보장, 13절의 1.
  - 설계를 맞췄다: 7장의 무장 줄, 9장의 「무장」, 13장의 위험, README.
  - ux를 맞췄다: 3절의 `벤치 실행 확인 기다림`과 `벤치 실행 확인 취소`, 8절의 [요구], 8.1절의 새 행 「벤치 실행 확인」, 11절의 설정 11 설명.
  - 요구를 맞췄다: AST-12, AST-13, ACC-7.11, ACC-7.12. 용어 「벤치 실행 확인」을 더했다.
  - 크레이트 문서를 맞췄다: `hbs_station.md`, `hbstudio.md`, `hbs_shell.md`, `hbs_assist.md`. `hbs_view_bench.md`에는 새 절 「AI 조작: 벤치 실행 확인」을 더했다.
  - 골격: `CardState::AwaitingBenchRun`, `CardWait::BenchRun`, `Assist::card_resumes`를 더했다.
  - `wire-fields.txt`에서 `already_armed`를 빼고 `confirmed_by_person`을 더했다.
  - 손 기준:
    - `bench-arming.operate`: 무장되지 않은 벤치. 사람의 취소는 `수행하지 못함(무장 확인 취소)`, 다음 카드는 무장 뒤 시작한다.
    - 새 `bench-armed.operate`: 무장된 세션, 설정 11 켜짐. [시작]이면 `confirmed_by_person`, [취소]면 `수행하지 못함(벤치 실행 확인 취소)`다.
  - 계획 P의 기준 3을 맞췄다.
- **J2 (3.7절의 등급): 고침.**
  - 3.7절(판단 필요)을 없애고 각 동작을 자리에 넣었다:
    - 3.6절 사람만: 에이전트 경로와 설정 11의 바꿈, 무장 유지, 정지 유지, 기록 삭제, 마법사의 3·4단계와 [만들기].
    - 3.4절 벤치 등급: `bench_discover`, `bench_close`.
    - 3.2절: `new_project`(바꿈 등급의 마법사 열기). 카드는 `마법사 기다림`이고, 사람이 만들면 `수행함`(`project`, `profile`), 닫으면 `수행하지 못함(마법사를 닫음)`이다.
  - 표는 35개다(J4의 (d)로 `install_pack`을 빼고 셋을 더함).
  - 코드: `TOOL_COUNT`=35, `OPERATIONS`, `Operation`(`NewProject`, `BenchDiscover`, `BenchClose`. `InstallPack`과 `InstallPlace`는 지움), `CardState::AwaitingWizard`, `CardWait::Wizard`.
  - 손 기준: `look.operate`의 `tools/list`를 고쳤고 `new-project.operate`를 새로 썼다.
  - 문서: ADR D의 21, 설계 8장(정지 유지는 사람만)·9장·13장·README, ux 8.1절 「새 프로젝트 마법사」, AST-11·AST-12·ACC-7.16, `hbs_assist.md`의 제목 표.
  - `wire-fields.txt`: `new_project`, `bench_discover`, `bench_close`를 더하고 `install_pack`을 뺐다.
- **J3 (B의 10·11과 ADR의 상태): 고침.**
  - ADR의 상태 칸과 B의 제목을 "주도 세션이 확인했다"로 고쳤다. B의 10·11은 확인된 판단으로 다시 썼다.
  - 이 회차의 판정은 새 절 D(21~24)에 적었다. C의 번호는 그대로다(다른 문서가 인용한다).
  - 계약 13절은 「판정으로 닫은 물음」이고 남은 물음이 없다. 계약 1절과 ADR 색인의 행도 맞췄다.
- **J4 / F1 (사람이 수락했거나 쓴 내용으로만 실행): 고침.**
  - 계약에 새 4.4절을 두고 11절에 보장을 적었다.
  - (a) 경로를 받는 조작 열여섯이 대화 폴더들의 뿌리(`ConversationPlaces::conversations`) 안을 가리키면 거부한다. 견주는 값은 OS가 푼 최종 경로다. 이유 글은 `대화 폴더 안의 경로 {path}`와 `경로를 확인하지 못함 {path}: {시스템의 글}`이다.
  - (b) `import_test`는 쓰지 않고 `Assist::propose_new_file(NewFileProposal)`로 검토의 새 파일 제안을 낸다(`review: proposed`). 수락하면 새로 쓰고 덮지 않는다.
  - (c) `open_folder`는 최근 폴더만 받는다. 그 밖은 `최근 폴더가 아님 {path}`다.
  - (d) `install_pack`은 사람만이고 도구를 지웠다.
  - 같은 꼴의 다른 길(보고에 든다):
    - 프로젝트 경로는 프로젝트 안이다. 절대 경로와 `..`는 `프로젝트 밖의 경로 {path}`다.
    - 실행의 `file`은 저장된 프로젝트 파일이다.
    - `open_example`은 제품 바이트를 새 폴더에만 쓴다.
    - `new_project`의 파일은 사람이 쓴다. `new_test`는 앱의 틀이다.
    - `choose_dut`, `choose_bench`는 이름만 받는다.
    - 내보내기에도 (a)가 걸리고 덮지 않는다.
  - 에이전트가 ACP 권한 밖에 쓰는지는 미검증으로 적었다: 4.4절의 끝, 12절, 설계 13장의 위험, ADR의 결과.
  - 손 기준: `unavailable.operate`(대화 폴더 경로, 최근 폴더가 아님, `install_pack`의 `unknown_tool`), 새 `import-proposal.operate`.
  - 문서: ADR D의 22, 설계 9장 「내용」, ux 3절의 문구와 8절의 [요구], AST-18, ACC-7.15, HB-19, `hbs_assist.md`, `hbstudio.md`, `hbs_agent.md`, `hbs_workspace.md`.
- **J5 (늘 허용 목록): 고침.**
  - 골격: `OperateSnapshot::allowed`(허용한 차례), `Assist::revoke_allowed`, `OperateError::NotAllowed`.
  - ux 3절에 문구 `AI 조작 · 늘 허용(이 대화) · {제목}`과 [거두기]를 더했다. ux 8.1절에 행 「늘 허용 목록」을 더하고 ACP "항상"을 끈 이유와 맞췄다.
  - `hbs_view_conversation.md`, `hbs_assist.md`, 계약 4.1절, ADR D의 23을 맞췄다. 새 손 기준 `kind-allowed.operate`.
- **J6 (덮지 않는 내보내기): 고침.**
  - 계약 3.2절: 대상이 있으면 `could_not_perform`(`대상이 이미 있음 {path}`)이고 `replace` 인자는 없다.
  - 도구 설명에 "an existing file is never replaced"를 넣었다.
  - ADR D의 24, ux 3절, AST-18, ACC-7.15, `hbstudio.md`를 맞췄다.
- **J7 (가용성 판단의 자리): 고침.**
  - `plan.md`에 「가용성 판단의 자리」 표를 넣었다: 동작 35개마다 사람의 명령, 지금의 크레이트와 표면, 나눔, 꾸러미.
  - 나눔과 path:
    - `hbs_view_settings::prepare::parse_text` → S
    - `hbs_view_results::ResultsView::action_reason`(내보내기) → R
    - `hbs_view_run::RunPanel`(시작·정지)과 조립의 닫힘들 → P
    - 새 표면 `hbs_view_dut`, `hbs_view_bench` → P
    - `hbs_view_review` → A
  - `hbs_view_results.md`(「내보내기 판단의 나눔」)와 `hbstudio.md`(「같은 함수」)를 맞췄다.
- **F2 (카드 상태의 일관성): 고침.**
  - 축을 둘로 나눴다:
    - 상태("AI 조작"): `가용성 확인 중`(`Checking`의 낱말) / 허용 기다림 / 수행 중 / 무장 확인 기다림 / 벤치 실행 확인 기다림 / 실행 전 확인 기다림 / 마법사 기다림 / 수행함 / 수행하지 못함 / 거부됨 / 철회됨, 그리고 가용성의 쓸 수 없음.
    - 승인("AI 조작 승인"): 허용됨 / 늘 허용(이 대화) / 승인 없이 진행.
  - `CardState`의 갈래 하나에 상태 낱말 하나이고, 승인은 갈래가 지닌 `Approval`이다.
  - 손 기준의 줄은 `! card <n> <상태>[ · <승인>]`이고 지나는 상태를 모두 적는다.
  - 새 시험 `every_card_line_reads_one_way_and_says_what_the_app_answers`를 더했다.
  - ux 3절, 설계 10장, 용어, `hbs_assist.md`의 「상태의 낱말」, 계약 4.1·9절을 맞췄다.
- **F3: 고침.**
  - 계약 9절의 원천 기록을 `answered.run.jsonl`로 고쳤다.
  - `unavailable.operate`의 서술: 카드가 있고 이유는 `다른 실행이 진행 중임`이다.
  - 3.3절과 5절의 이유 예를 `다른 실행이 진행 중임`으로 고쳤다.
- **F4 (손 기준에 없는 갈래): 고침. 손 기준을 더했다.**
  - `channel_closed`: `channel-closed.operate`. 대화 닫힘의 `conversation_closed`도 담았다.
  - `notifications/cancelled`와 `operate.withdraw`의 차례, `withdrawn`: `withdrawn.operate`. 수행 중인 카드는 끝까지 가고 늦은 답은 버린다.
  - `could_not_perform`: `bench-arming`, `bench-armed`, `new-project`.
  - `-32020`: `ticket-unavailable.operate`. 그 뒤 요청의 `-32010 initialize_incomplete`도 담았다.
  - `-32031`: `protocol-unsupported.operate`. `-32032`: `hello-required.operate`.
  - 다섯 번째 `by`인 `busy`: `busy.operate`. 이제 다섯 `by`가 모두 손 기준에 있다.
  - 꼴 시험을 고쳤다:
    - 취소된 MCP 요청은 답이 없어야 하고, 답이 있으면 실패한다.
    - 철회는 열린 파이프 요청을 가리켜야 한다.
    - 서버가 지은 `channel_closed`는 그 바이트와 두 언어의 이유로 본다.
    - 인사가 없는 파일은 정확히 둘이다.
  - ACC-7.8~7.10과 계획 W의 1, M의 1~4가 파일 이름을 든다.
- **F5 (범위 나눔): 고침.**
  - (a) 지금 정했다: `OperateSnapshot`의 공개 필드 전부(`dropped` 더함), `CardState`, `CardWait`, `OperateEvent`(`Ended`). 계획에 「앞 물결이 기대는 표면」 표를 두었고, `hbs_assist.md`에는 A가 필드를 더하지 않는다고 적었다.
  - (b) `hbs_control_mcp.md`를 A와 P의 path에 넣었다.
  - (c) `hbs_view_results.md`의 맡는 꾸러미를 R로 고쳤다.
  - (d) 구조체 식으로 짓는 실제 자리를 문서마다 적었다: `hbs_record.md`(`Header`), `hbs_wire.md`(`control::Start`), `hbs_runs.md`(`RunChoices`, `StartRequest`), 계약 10절. R의 내용과 path도 그 자리를 든다.
  - 판정 7(R 다음 A)과 판정 5(M의 범위에 `crates/hbs_control_mcp/Cargo.toml`과 `Cargo.lock`, `dependencies.md`)를 반영했다. 판정 4(권한 카드와 조작 카드가 둘 다 뜸)는 소유자 확인에 두었다.
- **F6 (남은 옛 글): 고침.**
  - 설계 16장의 83·1480·1515·1545·1626행: 6단계의 글로 두고 7단계 뒤 ADR 0045의 바뀜을 덧붙였다.
  - `zed-reference.md`의 30·121·514·735·751행. 같은 표 750행의 설정 범위도 고쳤다.
  - `AGENTS.md` 5절: IO 행에 `control_mcp`, 의존 규칙 8, `Instruction-Rev` 18.
  - `overview.md`: IO 목록, DR-8, 경로의 덧말, 규칙 수.
  - `tools/README.md`: `reach` 설명, api 규칙 **control-mcp**, 정책 결정 8(모델 의존의 `hbs_control_mcp`)과 15.
  - `fixtures/README.md`: 새 절 「AI 조작의 폴더」의 `s10/control`.
- **F7: 고침.** 시험에 두 함수를 두었다:
  - `by_hand`: 갈래마다 팔이 있는 `match`이고 catch-all이 없다.
  - `one_of_each`: 서른다섯 갈래의 값 하나씩.
  - 행 번호의 집합이 0..35와 같고, 갈래마다 이름과 등급이 손으로 쓴 것과 같다. 그래서 어느 두 팔을 바꿔도 잡는다.

그 밖에 이 회차에서 바꾼 것: 계약 6.2절에 표의 바이트(한 줄과 LF), 6.3절에 첫 메시지의 거부 차례(`-32032`, `-32030`, `-32031`. 셋 다 파이프를 닫는다), 6.5절에 악수 실패 뒤의 `-32010`을 적었다. `host.rs`의 `ChannelEnd::Protocol` 설명도 맞췄다.

## 수용 기준별 근거

1. 판정과 결함마다 고친 자리: 위 「변경 요약」의 J1~J7, F1~F7.
2. 바뀐 판단이 같은 말인 곳:
   - ADR 0045: B의 12, D의 21~24, A의 덧말, 결과.
   - 설계: 7·8·9·10·13·16장과 README.
   - 계약: `hbs_control_mcp.md`의 3·4·5·6·9·10·11·13절과 각 크레이트 문서.
   - ux: 3절, 8절, 8.1절, 11절.
   - 요구: AST-11~13·18, ACC-7.8~7.16, 3장.
   - 손 기준 열여덟과 `fixtures/README.md`, 계획 `plan.md`.
   - 꼴 시험(`tests/control_mcp.rs` 여섯)이 손 기준끼리, 그리고 손 기준과 `OPERATIONS`가 같은 말인지 본다:
     - 카드 줄과 답
     - 도구 목록과 표
     - 도구 결과와 앱의 답
     - 취소와 철회의 차례
3. 핵심 gate PASS(아래 원문).

## 설계 결정과 이유

1. **카드는 두 축이다.** 상태와 승인을 나눴다. `허용됨`은 "수행 중이고 사람이 이 카드에서 허용했다"라서 한 축의 낱말이면 F2의 어긋남이 생긴다. `CardState`가 이미 `Performing(Approval)`처럼 승인을 지니므로, 골격의 갈래와 낱말이 하나씩 맞는다.
2. **벤치 실행 확인은 새 창이다.** 이미 무장된 세션에서 무장을 풀고 다시 무장하는 안은 O2의 무장 기록과 유휴 한계를 바꾼다. 실행 하나를 확인하는 창(셸 대화 상자 층 55.5, 보기는 `hbs_view_bench`)으로 같은 사람의 문을 얻는다. 기록에는 싣지 않고 결과의 `arming`과 카드에만 남긴다(기록 판을 건드리지 않는다).
3. **`OperateEvent::Ended`를 더했다.** 턴 취소나 대화의 끝이 조립이 잡은 카드를 끝낼 때 조립이 그것을 알아야 한다. 그래야 실행을 시작하지 않고, 그 카드만의 창을 닫는다. 사람의 창(무장 대화상자, 마법사)은 남긴다.
4. **`card_resumes`를 더했다.** 사람이 창에 답한 뒤 카드가 다시 `수행 중`이 되는 차례(손 기준)를 표면으로 정했다.
5. **새 파일의 제안은 모델 표면 하나다.** `propose_new_file(NewFileProposal)`. 검토의 행과 화면은 A가 정한다. 공개 구조체의 필드를 더해도 뒤 물결의 범위 밖 시험이 깨지지 않는 자리다.
6. **철자 상수를 진짜로 더했다.** `OutcomeKind`와 `METHOD_HELLO`·`METHOD_REQUEST`·`METHOD_WITHDRAW`. 시험이 `wire-fields.txt`의 이름을 글자로 쓸 수 없기 때문이다. 코덱(W)도 이것을 쓴다.
7. **손 기준의 손님 셋.** `busy`, `protocol-unsupported`, `hello-required`의 손님은 이 판의 서버가 아니다. 앱 쪽 끝(M의 host와 A)만 이 파일로 시험한다. 계약 9절 표의 "보는 쪽" 칸에 적었다.
8. **시스템의 글은 `*`로 가렸다.** `ticket-unavailable`의 `data.detail`이다. 시스템의 글은 OS 언어에 따라 다르기 때문이다.
9. **대화 폴더의 범위는 뿌리 아래 모두다.** 그 대화 하나가 아니라 `ConversationPlaces::conversations` 아래 모두로 했다. 강제 종료 뒤 남은 `session-*`도 에이전트가 쓴 사본이다.
10. **손 기준의 시험 목록은 리터럴 경로다.** `include_str!`을 열여덟 번 썼다. `concat!` 매크로로 쓰면 gate가 이 크레이트를 unresolved reader로 늘 고른다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_agent, hbs_assist, hbs_control_mcp, hbs_record, hbs_wire]; crate entries [hbstudio]; readers of changed files [hbs_control_mcp (fixtures/s10/control/agent-start.transcript, fixtures/s10/control/agent-started.run.jsonl, fixtures/s10/control/allowed-simulation.operate, fixtures/s10/control/bench-armed.operate, fixtures/s10/control/bench-arming.operate, fixtures/s10/control/busy.operate, fixtures/s10/control/channel-closed.operate, fixtures/s10/control/hello-required.operate, fixtures/s10/control/import-proposal.operate, fixtures/s10/control/kind-allowed.operate, fixtures/s10/control/look.operate, fixtures/s10/control/new-project.operate, fixtures/s10/control/protocol-unsupported.operate, fixtures/s10/control/refused.operate, fixtures/s10/control/ticket-refused.operate, fixtures/s10/control/ticket-unavailable.operate, fixtures/s10/control/ticket.json, fixtures/s10/control/turn-cancel.operate, fixtures/s10/control/unavailable.operate, fixtures/s10/control/withdrawn.operate, fixtures/s10/control/without-approval.operate), hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md, docs/spec/zed-reference.md), hbs_ui (docs/spec/ux.md, docs/spec/zed-reference.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/interfaces/hbs_view_settings.md, docs/spec/ux.md, docs/spec/zed-reference.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/architecture/quality-rules.md, docs/spec/ux.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 64 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2568 file(s) from 81 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 611 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 작업 트리에서 돌았고, 통과한 그대로 26c8805d로 커밋했다. 그 뒤에 고친 것은 없다.

## 계약과 다른 점, 남은 것

1. **골격 표면이 fix.md의 글보다 몇 개 넓다.** `OutcomeKind`, `METHOD_*`, `NewFileProposal`, `propose_new_file`, `card_resumes`, `OperateEvent::Ended`, `OperateError::NotAllowed`를 더했다. J1·J4(b)·J5·F2·F5(a)를 골격으로 닫으려면 필요했다(설계 결정 1~6).
2. **범위 밖의 크레이트 문서에는 절이 없다.** `hbs_view_dut.md`(마법사를 칸과 함께 여는 표면), `hbs_view_review.md`(새 파일 제안의 행), `hbs_view_run.md`(시작·정지 판단의 나눔)의 절은 그 일을 맡은 구현 꾸러미(P, A, P)가 쓴다. 계약 59, `hbs_assist.md`, `hbstudio.md`가 의무를 적었다.
3. **ux 3절의 「AI 조작의 낱말」은 아직 별도 블록이다.** 두 표로 옮기는 것은 V다(`hbs_schema`의 낱말 시험 때문). 앞 회차와 같다.
4. **이 판의 서버가 쓰지 않는 손 기준이 셋이다.** `busy`, `protocol-unsupported`, `hello-required`는 앱 쪽만 시험한다.
5. **설계 8장은 한 줄을 더했다.** 정지 유지는 사람만이다(D의 21). 그 밖에는 고칠 옛 글이 없었다.
6. **`docs/process/`는 범위 밖이다.** `AGENTS.md`를 Rev 18로 올린 것에 맞춰 바꿀 글은 찾지 못했다.

## 의존성과 lock 변경

없음(이 회차는 매니페스트와 `Cargo.lock`을 바꾸지 않았다).

## 리드에게 요청

1. **R의 범위에 fixture 모듈 두 폴더를 넣어 주시라.** `crates/hbs_record/src/fixtures/**`와 `crates/hbs_runs/src/fixtures/**`다. 새 선택 필드를 더하면 그 구조체 식이 깨진다. `fixtures/README.md` 규칙 3은 구현 꾸러미에게 이 폴더를 읽기 전용으로 둔다. R이 새 필드를 `None`으로 더하는 것만 허락하는 예외를 받거나, 그 두 폴더만 고치는 계약 변경을 R 앞에 두어 주시라(`plan.md`의 R 「리드의 결정이 필요한 것」).
2. **`wire-keys.txt`에 둘 흔한 이름(판정 AIC-C의 요청 6).** 이 회차에 새로 나온 전송 이름은 `review`, `proposed`, `found`, `driver`, `transport`, `project`, `profile`, `requestId`다. `wire-fields.txt`에는 넣지 않았다. 병합 뒤 판정에 따라 정해 주시라.
3. **A는 BB-DOC 병합 뒤에 시작하게 해 주시라.** `hbs_view_review.md`는 지금 BB-DOC가 고치고 있고 A의 path에 든다.
4. **`report.md`는 옮겨 주시라.** 조율 폴더의 `report.md` 쓰기는 도구가 거부했다. 이 보고 본문을 옮기면 된다.
5. **`plan.md`는 이미 고쳤다.** 조율 폴더 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 그 자리다. 아래에 같은 본문을 붙였다.

REPORT AIC-C 26c8805de6021bfe177120dceb055e5f8f051e94 gate=PASS

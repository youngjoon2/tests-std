# AIC-C 검토
- reviewed_commit: 93130547f740820a09b794dfa895a4c61c1e31fc | base: 5b7056196e6b959869b6dd5a47e35a54fabcc512 | verdict: 수정 필요

## 수행한 검증

- `AGENTS.md`(Instruction-Rev 17), `brief.md`, `scope.txt`, `report.md`, `plan.md`를 끝까지 읽었다.
- `D:\hbstudio-wt\g2`에서 `git diff 5b70561...9313054`(62개 파일)를 끝까지 읽었다: ADR 0045와 색인, 설계 7·9·10·11·13장과 README, `quality-rules.md`·`interfaces.md`·`dependencies.md`, `ux.md`·`requirements.md`·`glossary.md`, 계약 문서 열여섯(`hbs_control_mcp.md` 전체 포함), `hbs_wire/src/operate.rs`, `hbs_control_mcp` 전부(매니페스트, 소스 다섯, 시험), `hbs_record/src/started_by.rs`, `hbs_agent`, `hbs_assist`, 뿌리 `Cargo.toml`·`Cargo.lock`, `layers.json`, `wire-fields.txt`, `fixtures/s10/control/`의 열하나.
- 범위: 바뀐 62개 경로가 모두 `scope.txt`의 `path` 줄이나 `protected` 줄에 맞는다. base 뒤 main의 BB-DOC 두 커밋은 `hbs_view_review.md`와 `docs/manual/README.md`만 바꿔 이 꾸러미와 겹치지 않는다.
- 지금 코드와 대조:
  - 실행 패널의 이유 글(`hbs_view_run/src/launch.rs:329`, `panel.rs:263`)
  - `Header`·`control::Start`·`RunChoices`·`StartRequest`를 구조체 식으로 짓는 자리
  - `ConversationPlaces`, `Shell::run_command`, `BenchAction::unavailable`, `ResultsView::action_reason`, `Runs::export_record`(기본으로 덮지 않음)
  - `hbs_workspace/src/example.rs`의 시험 다섯
  - `layers.json`의 전역 규칙 `spawn`(CreateProcess 식별자), `ffi`(extern 금지), `device`(`windows::Win32::Networking`, `std::net`)가 `hbs_control_mcp`에도 걸림. 그래서 `control-mcp` 규칙의 `ffi: allow`에는 구멍이 없다
- 남은 옛 문장: `docs/` 전체와 `AGENTS.md`를 훑었다.
- private 값: 사용자 경로, IP, COM 이름이 없다. 비밀과 파이프 이름은 가짜 무늬다.
- 새 시험 일곱마다 그것이 잡는 변이를 확인했다(F7 말고는 시험 글이 든 변이를 잡는다).
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조

1. 충족. 맥락에 요구와 세 답이 말 그대로 있고, A에 판단 1~9, 색인에 행이 있다.
2. 대체로 충족. 9·10·13장과 README는 판단과 맞는다.
   - 범위 밖의 16장과 `zed-reference.md`에 옛 문장이 남았다(보고 4. 다만 121행이 빠졌다, F6).
   - 판단 2의 "프로젝트의 만들기"를 3.7로 뺐다. 판단 2 안의 다른 항목(허용 목록 밖 키)과 충돌한다는 이유를 적고 리드에게 물었다.
3. 충족하되 F1(보장의 구멍), F2, F3이 있다.
4. 충족. 일곱 경우가 모두 있고 `ticket-refused`가 더 있다. 다만 F4.
5. 보고의 gate 출력으로는 충족이다(직접 돌리지 않았다). `layers.json`에 io 집합, 크레이트 행, `reach` 규칙, `api` 규칙 `control-mcp`, `testBins`가 있다.
6. 대체로 충족. 같은 물결의 path가 겹치지 않음을 직접 대조했다(W/S, M/V, R/A). 다만 F5.
7. 보고의 gate 출력은 PASS다. 직접 돌리지 않았다.

## 결함

F1 [주요] `docs/interfaces/hbs_control_mcp.md`. 해당 자리:
   - 3.2절의 `import_test`(`source`: "절대 또는 프로젝트 경로")와 `open_folder`(`path`: 아무 절대 폴더)
   - 3절 「경로」
   - 11절의 보장

   어긴 요구:
   - 소유자 답 3: "파일 변경은 … 변경 검토에서 사람이 수락해야 반영된다. AI는 수락된 파일로만 실행을 시킨다"
   - 판단 2: "파일 내용을 바꾸는 것은 지금처럼 제안과 변경 검토로 간다"

   실패 방식: 에이전트는 자기 작업 디렉터리(대화 폴더의 편집 사본 `edits`)에 파일을 쓴다.
   - (a) 거기에 쓴 테스트 CSV로 `import_test {source: <그 CSV의 절대 경로>, target: "tests/new.hbt"}`를 부른다. 그 내용은 변경 검토 없이 프로젝트의 새 `.hbt`가 되고, 이어 `start_simulation`이나 `start_bench_run`으로 그 파일을 돌린다.
     - 저장된 파일이라 `저장 안 된 편집` 거부에 걸리지 않는다.
     - 수락한 제안이 아니라 실행 전 확인(AST-9)도 뜨지 않는다.
   - (b) `open_folder {path: <대화의 편집 사본 폴더, 또는 에이전트가 지은 DUT 프로필·벤치 파일이 든 폴더>}`로 검토하지 않은 사본을 프로젝트로 열고 돌린다.
   - 설정 11이 켜져 있으면 카드도 기다리지 않는다.
   - B의 12대로 이미 무장된 벤치 세션에서는 (a)의 벤치 실행에 사람의 누름이 하나도 없다. 테스트 파일은 무장 지문에 들지 않는다(설계 7장).
   - 카드가 기다릴 때도 카드는 인자(경로)만 보인다. 내용의 검토가 아니다.

   기대: AI가 시작하는 실행은 사람이 수락했거나 사람이 쓴 내용의 파일로만 돈다는 것이 계약의 보장이다. 그 밖의 길은 계약이 막거나 "주도 세션 판단 필요"로 남긴다. 지금은 계약 본문, 13장의 위험, 「리드에게 남긴 물음」 어디에도 이 길이 없다.

F2 [경미] `crates/hbs_assist/src/operate.rs`의 `CardState`(`hbs_assist.md`의 같은 표면)와 손 기준의 `! card` 줄, `ux.md` 3절 「AI 조작」 축. 계약의 일관성.
   실패 방식:
   - 손 기준은 한 카드가 두 상태를 차례로 지난다고 적는다: `허용됨` 다음 `수행 중`(`allowed-simulation`, `bench-arming`), `승인 없이 진행` 다음 `수행 중`(`without-approval`). ux 3절도 이것들을 카드 하나의 상태 낱말로 둔다.
   - 골격의 `CardState`에는 둘을 가를 갈래가 없다. `answer_card(Allow)`는 곧바로 `Performing(Asked)`이다.
   - 그래서 계획 A의 기준 3("`! card` 줄의 상태 차례가 나온다")과 V의 기준 1("상태마다 … 허용됨, 늘 허용, 승인 없이 진행 … 수행 중")을 병합 뒤 고정되는 골격으로 맞출 수 없다.
   - `Checking`은 "no word yet"이다. 그런데 4.1절은 받은 조작마다 카드가 그 축의 낱말을 보인다고 적는다. 그 사이의 스냅샷에 있는 카드를 뷰가 어떤 낱말로 그릴지 정해지지 않았다.

   기대: 골격의 상태와 손 기준의 `! card` 차례가 한 가지로 읽힌다.

F3 [경미] `docs/interfaces/hbs_control_mcp.md` 9절 표와 3.3절. 원문 문서와 손 기준이 어긋난다.
   실패 방식:
   - (a) 9절은 `agent-started.run.jsonl`이 `fixtures/s9/operator/operator.run.jsonl`에 멤버를 더한 것이라 적는다. 실제 파일, 시험(`tests/control_mcp.rs`의 `ANSWERED`), `hbs_record.md`, `hbs_wire.md`, 보고는 모두 `answered.run.jsonl`이다.
   - (b) 9절은 `unavailable.operate`를 "카드 없이 … `쓸 수 없음(실행 중)`"이라 적는다. 손 기준에는 카드(`! card 1 쓸 수 없음(다른 실행이 진행 중임)`)가 있다(4.1절: 쓸 수 없는 조작도 카드로 남는다). 이유도 실행 패널의 지금 글인 `다른 실행이 진행 중임`이다(`hbs_view_run/src/launch.rs:329`).
   - 3.3절이 `start_simulation`의 이유로 든 예 `실행 중`도 그 명령의 이유 글이 아니라 실행 상태 낱말이다.
   - 원문 문서를 따라 시험을 쓰면 손 기준과 다른 파일과 글을 보게 된다.

   기대: 원문과 손 기준이 같은 파일과 같은 글을 말한다.

F4 [경미] `docs/spec/requirements.md`의 ACC-7.8, `plan.md`의 AIC-M 기준 3·4와 AIC-W 기준 1, `fixtures/s10/control/`. 어긴 요구: 프로토콜의 규범은 손으로 쓴 기준 대화록이다(brief 「계약과 접점」).
   실패 방식:
   - ACC-7.8은 조작 서버가 "`*.operate`의 줄과 바이트로 같은 줄"을 쓰는 경우로 "통로가 닫힌 뒤"를 든다. 그런데 어느 손 기준에도 `channel_closed` 결과가 없다.
   - 같은 식으로 손 기준에 없는 줄:
     - `operate.withdraw`와 `notifications/cancelled`의 차례(계획 M 기준 4)
     - 결과 갈래 `could_not_perform`(계획 P 기준 3의 `무장 확인 취소`)과 `withdrawn`
     - `-32020 ticket_unavailable`, `-32031 protocol_unsupported`, `-32032 hello_required`
   - 계획 W 기준 1도 대상을 "기준에 있는 셋"으로 줄였다.
   - 그 갈래들의 바이트는 산문 표에서 지어 낸 기대나 시험을 쓰는 쪽이 만든 기대로만 시험된다.

   기대: 수용 항목이 손 기준으로 본다고 적은 경우는 손 기준에 있다.

F5 [경미] `plan.md`와 그 계획이 가리키는 계약 글. 범위 나눔.
   실패 방식:
   - (a) A가 V의 시험을 깨뜨린다.
     - `hbs_assist.md`는 카드 한도로 빠진 수를 "구현 꾸러미 A가 `ConversationSnapshot::dropped_rows`와 같은 꼴로 더한다"고 적는다. 공개 구조체 `OperateSnapshot`에 필드를 더한다는 뜻이다.
     - 물결 2의 V는 "모델 스냅샷을 손으로 지어 준다(필드가 공개다)".
     - 물결 3의 A가 필드를 더하면 V의 `crates/hbs_view_conversation/tests/**`에 있는 구조체 식이 깨진다. 그 경로는 A의 범위 밖이다. 보고의 설계 결정 10이 피한 바로 그 꼴이다.
   - (b) 「겹침의 차례」는 A(3)가 `hbs_control_mcp.md`의 읽기 절만 고친다고 적는다. 그런데 A의 path에 그 파일이 없다.
   - (c) `hbs_view_results.md`의 새 절은 "본문은 계획의 꾸러미 V가 쓴다"고 적지만, 계획은 그 크레이트를 R에게 준다.
   - (d) `hbs_record.md`는 `Header`를 구조체 식으로 짓는 크레이트로 `hbs_engine`·`hbs_files`·`hbs_run_store`를 들고 "꾸러미 R의 범위가 그 크레이트들을 든다"고 적는다. R의 path에는 그 셋이 없다. 지금 그 셋에는 구조체 식이 없어 실제로 깨지지는 않는다(`hbs_engine/tests/stage_three/fx_eng4.rs`는 필드를 고쳐 쓴다).

   기대: 계약 글이 일을 맡긴 꾸러미와 그 꾸러미의 path가 같고, 뒤 물결이 앞 물결의 범위 밖 시험을 깨지 않는다.

F6 [경미] 보고의 「계약과 다른 점, 남은 것」 4와 「리드에게 요청」 8. 남은 옛 글의 목록이 빠졌다.
   실패 방식: 이 결정으로 틀리게 된 범위 밖 글 가운데 보고가 들지 않은 것이 있다.
   - `AGENTS.md` 5절: IO 행에 `control_mcp`가 없고 의존 규칙이 7까지다. 구현 꾸러미의 에이전트가 읽는 역할 문서다.
   - `docs/architecture/overview.md`: 34행의 IO 크레이트 목록, DR 규칙 표(DR-7 뿐)
   - `tools/README.md`: reach·api 규칙 설명(265, 335, 923~940행 근처. knowledge만 있다)
   - `fixtures/README.md`: 새 폴더 `s10/control`의 절이 없다
   - `docs/spec/zed-reference.md` 121행: "에이전트에 넘기는 MCP 서버는 그것뿐이다"

   기대: 보고가 주도 세션이 고칠 범위 밖 글을 모두 든다.

F7 [경미] `crates/hbs_wire/src/operate.rs`의 `every_row_is_one_operation_and_names_are_unique`. 시험의 질.
   실패 방식:
   - 시험 글은 "a variant mapped to another row"를 잡는다고 적는다. 그런데 갈래에서 행으로 가는 대응(`Operation::index`)은 여섯 갈래만 본다.
   - 나머지 스물일곱 갈래 가운데 두 팔을 바꾸는 변이(예: `ListTests => 2`, `GetDiagnostics => 1`)는 통과한다.
   - 이름 중복과 설명의 맺음말 변이는 잡는다.

   기대: 시험이 이름 붙인 변이를 잡거나, 잡지 못하는 것은 시험 글에서 뺀다.

## 계약의 문제

1. 무장의 횟수(ADR 0045 B의 12)는 소유자의 말 "무장 확인 창은 매번 사람이 직접 누른다"를 읽은 것이고, 안전에 걸린다.
   - 계약은 O2대로 세션에 한 번으로 읽었다. 그래서 이미 무장된 세션에 설정 11이 켜지면 사람의 누름이 없는 벤치 실행이 된다. 13장의 위험이 그렇게 적는다.
   - "매번"은 "AI가 시작하는 벤치 실행마다"로도 읽힌다. 그렇게 읽으면 판단 2의 "어떤 설정으로도 건너뛰지 않는다"와 달리, 이 경우 설정 11이 남은 마지막 사람의 단계를 없앤다.
   - 보고가 이미 물었다. 다만 소유자의 말을 읽는 문제라 주도 세션이 소유자에게 물을 일로 보인다(CLAUDE.md "문서에 없는 일은 주도 세션이 소유자에게 묻는다").
   - F1과 겹치면, 검토하지 않은 내용의 벤치 실행까지 사람 손이 하나도 닿지 않는다.
2. ADR 0045의 상태는 "승인"이다. 그런데 B(10~12)는 "주도 세션이 확인한다"이고, 계약 13절에 물음 넷이 남아 있다. 병합 때 주도 세션이 상태와 B를 정해야 한다.
3. 계획 P의 "같은 함수": 가용성 판단 가운데 일부는 뷰의 선택에 묶인 뷰 메서드다.
   - 예: `export_record`의 이유인 "결과 보기의 `action_reason`"는 `hbs_view_results/src/view/actions.rs:55`의 `ResultsView` 메서드이고, 고른 기록에 대한 판단이다.
   - 인자로 `id`를 받는 조작에 그 판단을 쓰려면 그 뷰를 나눠야 한다. 그 크레이트는 P의 path 밖(R의 것)이다.
   - P가 둘째 판단을 짓거나 막힐 수 있다. 동작 서른셋마다 그 판단이 어느 크레이트에 있는지는 확인하지 못했다.
4. "이 대화에서 늘 허용": ux 8.1은 ACP의 "항상" 선택지를 끈 이유를 "기억된 것을 Studio가 보거나 되돌릴 수 없다"로 적는다. 이것은 앱 쪽에 기억되지만, 대화 중에 사람이 그 목록을 보거나 거둘 길이 계약에 없다. 카드의 `늘 허용(이 대화)`만 있다. 판단 3의 범위라 결함으로 두지 않는다.
5. `export_record`와 `export_test`의 대상이 이미 있을 때:
   - 사람의 길은 OS 저장 창의 덮어쓰기 확인과 `Runs::export_record`의 `replace` 묻기를 지난다.
   - 조작에는 `replace`가 없고, 그때의 결과가 `could_not_perform`인지 `unavailable`인지 정해지지 않았다.
   - 모델이 기본으로 덮지 않으므로(`ExportFailure::Exists`) 데이터 손실은 아니다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다(지시). 컴파일, clippy, 시험, gate 통과는 보고에 붙은 gate 출력에만 기댄다.
- 실제 에이전트(Claude, Codex, Copilot)에서 확인할 것들: 둘째 MCP 서버를 띄우는지, 권한 요청, 취소, 시간 한도(계약 12절의 미검증).
- 이름 있는 파이프의 보안 서술자, 원격 거부, 첫 인스턴스의 Win32 동작(구현 꾸러미 M의 일).
- 에이전트가 지은 폴더로 `install_pack`을 부를 때 허용되지 않은 팩의 선언(그룹 명령 같은 것)이 시뮬레이션 실행에 쓰이는지. F1과 같은 꼴인지 판단하지 못했다.
- 카드와 설정 11 항목의 모양은 소유자 확인이 필요하다.

REVIEW AIC-C 93130547f740820a09b794dfa895a4c61c1e31fc verdict=수정 필요

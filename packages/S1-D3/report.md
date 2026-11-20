# S1-D3 보고
- rev: 14 | package: S1-D3 | status: done
- branch: pkg/S1-D3 | commit: 54fae2ac6470f7c1e0fc59bd99bc72c9c3245218 | gate: PASS

## 변경 요약

### 단계 끝 문서

- 커밋은 `54fae2ac6470f7c1e0fc59bd99bc72c9c3245218`(`S1-D3: 단계 끝 문서 꾸러미 (...)`)이고 base는 `92bb6c4`다. 문서 17개에서 255줄을 더하고 205줄을 지웠다. 코드, 시험, fixture, 도구, 정책은 바뀌지 않았다. worktree는 깨끗하다.
- 두 단위(A 실행 쪽 계약, B 화면 쪽과 절차)가 글을 썼다. 행을 닫는 에이전트는 그 글을 검사하고, 핵심 gate를 돌리고, 커밋했다. gate는 첫 실행에서 PASS였고, 행을 닫으며 고친 글은 없다.

#### 단위 A: 실행 쪽 계약 (`docs/interfaces/` 아래 문서 열 개)

고친 파일은 `hbs_engine.md`, `hbs_run_store.md`, `hbs_sim.md`, `hbs_wire.md`, `hbs_record.md`, `hbs_cli.md`, `hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_text.md`다.

`hbs_schema.md`, `hbs_script.md`, `hbs_plan.md`, `hbs_rpc.md`, `hbs_testkit.md`는 고칠 것이 없었다. 골격 글이 없었고, 확인 문구는 없거나 이미 확인됨으로 적혀 있었다.

1. `hbs_engine.md` (고칠 것 1)
   - 골격 글을 지웠다.
     - 머리의 "골격은"을 "코드는"으로 바꿨다.
     - 상태 줄을 "구현되었다(S1-11, ACC-1.5)"로 바꿨다.
     - 2절의 `NotInThisStage`, 골격 표, 글머리 넷을 지우고 "가드 모듈이 `CheckedCall`을 짓는다"는 한 줄만 남겼다.
     - 10절 표의 첫 행과 11절의 "골격에 다 있다"를 지웠다.
     - 13절을 "닫은 것"으로 바꿨다.
     - 14절의 `skeleton` 설명은 "`fitting`으로 바뀌었다"로 고쳤다.
     - 1절과 15절 앞의 확인 문구가 결정 9절 53과 15절을 가리키게 했다.
   - S1-11 보고의 "계약과 다른 점" 1~10과 `fix.md`의 결정을 넣었다.

     | 절 | 내용 | 근거 |
     |---|---|---|
     | 3절 4번 | `requires_fresh`는 레벨 읽기다 | fit.rs:291-294, 시험 fitting/mod.rs:195 |
     | 3절 뒤 | 계획이 묶지 않은 역할 | fit.rs:85-90 |
     | 3절 뒤 | 1단계에 없는 노드 갈래(F5 보류) | fit.rs:110-113 |
     | 4.2절 | `u64::MAX`에서 포화한다 | run.rs:429, 812, 873, 1199 |
     | 5.1절 | 테스트 없는 계획의 `Started`도 역할 규칙을 지난다 | run.rs:538-547, 시험 inputs/mod.rs:282 |
     | 5.2절 | `Done`의 값은 줄에 쓰지 않는다 | run.rs:378-404 |
     | 5.3절 | 판단 차례 | judge.rs:283-300, 156-191 |
     | 5.3절 | `always`의 맞는 표본이 끝에 걸침과 그 차례(F7) | judge.rs:318, 334-343, 시험 windows/mod.rs:284 |
     | 5.3절 | 어긴 표본이 끝에 걸침(F1) | judge.rs:315, 시험 windows/mod.rs:260 |
     | 5.3절 | 정수와 참거짓의 비교(F6) | judge.rs:98-129, 시험 compare/mod.rs:106, 201 |
     | 5.4절 | gap | judge.rs:358-369, 시험 windows/mod.rs:128 |
     | 5.5절 | 문맥마다 멈추는 때 | run.rs:1127-1140, 1145-1170, 시험 context/mod.rs:196, 311 |
     | 6.1절 | `requires_fresh`가 여럿일 때 | guard.rs:243-279, 295-371 |
     | 6.1절 | `min`과 `min_origin` | guard.rs:422-432 |
   - 15절에 행 19~29를 더했다.
2. `hbs_run_store.md` (고칠 것 2)
   - 골격 글을 지웠다: 머리, 상태 줄, 2절의 표·갈래·글머리, 11절의 첫 행, 12절이다. 10절은 "닫은 것"으로 다시 썼다.
   - 결정 15절의 세 가지를 넣었다.
     - 입력 파일 실패는 `Write`다(3, 4, 7절). store.rs:108-128, 시험 inputs/mod.rs:145.
     - 빈 실행 폴더가 남는다(3, 9절). store.rs:57-68.
     - LF 앞의 CR은 줄의 일부다(6절). read.rs:30-40.
   - 13절에 행 10~12를 더했다.
3. `hbs_sim.md` (고칠 것 3)
   - 정착 상한(S1-10b)
     - 상태 줄을 고쳤다.
     - 6.2절 4번에 상한, `Unsettled`, 4^n의 이유를 적었다. 근거는 run.rs:65-118이다.
     - 8절의 `Unsettled` 행을 고쳤다.
     - 10절에 "1024는 크레이트 상수이고 계약이 아니다"를 넣었다.
     - 14절과 16절의 행 18을 고쳤다. 시험은 settling/mod.rs:226-310이다.
   - 17절부터의 골격 글을 지웠다: 머리, 상태, 24절의 골격 줄, 27절 표의 첫 행이다. 결정 70의 글머리는 과거형으로 바꿨다. 26절은 "닫은 것 (S1-14, S1-14b)"으로 다시 썼다.
   - 받는 큐의 한도를 20절과 25절에 넣었다. 근거는 hbs_rpc lib.rs:41, simhost serve.rs:55-60이다.
   - S1-14b의 세 문장을 22, 24, 25절에 넣었다. 근거는 simhost text.rs:28-68, 73, 86과 serve.rs:138이다.
   - 나머지 읽기를 넣었다.
     - 26절: `serve_stdio`의 실패는 시험으로 일으킬 수 없다.
     - 21.1절과 22절: 쌍둥이의 `detail`은 계약이 아니다. session.rs:380.
     - 20절: 상대의 응답은 `Normal`이다. serve.rs:28-41.
     - 24절: 깨끗한 끝에는 stderr가 비어 있다.
     - 21절: 역할은 한 번 연다. session.rs:95, 193.
   - 27절에 H13~H19를 더했다.
4. `hbs_wire.md`와 `hbs_record.md` (고칠 것 4, 결정 14절)
   - `hbs_wire.md`
     - 4절: 장비 쪽은 `Decimal::parse`의 문법으로 읽고, 기록은 표준 글을 갖는다. device.rs:529, 551-556, line_write.rs:392.
     - 8절 "값.": 표준 글이 아니면 `WrongType`이고, `1.50`은 표준 글이다. line_read.rs:495-501.
     - 13절: 사례와 S1-12b의 시험 넷을 적었다.
     - 16절: 행 23을 더하고 행 4를 고쳤다.
   - `hbs_record.md` 4.1절: 읽는 쪽 문장을 넣었다.
5. `hbs_cli.md` (고칠 것 5)
   - 골격 글을 지웠다.
     - 머리, 상태 줄, 두 열거의 `NotInThisStage`, 2절의 골격 표와 글머리, 2.1절 제목
     - 8.6절 전체와 15절의 첫 행
     - 18절 행 1의 갈래 이름
   - 16절은 "닫은 것"으로 다시 썼다. 17절의 시험 목록에서 `skeleton`을 지우고 S1-15의 시험을 적었다.
   - 첫 보고의 읽기 1~8을 넣었다.

     | 읽기 | 절 | 근거 |
     |---|---|---|
     | `<이름>` 행과 줄바꿈 detail | 8.2절 | text.rs:85 |
     | F4 줄 | 6.6절, 8.5절 | text.rs:325, session.rs:142-158 |
     | 안전화의 차례 | 6.1절 | session.rs:216-247 |
     | `at`/`clock` 없음 | 6.6절 | session.rs:72-78 |
     | 빈 `manifest_sha256` | 11.2절 | reply.rs:96-101 |
     | `create_run` 실패 | 6.1절, 8.3절 | run.rs:73-79 |
     | `PathForm` | 8.2절 | text.rs:66-99 |
   - 수정 회차의 읽기 1~2와 `fix.md` 결정 1(답이 없는 요청 뒤에는 요청을 보내지 않는다)을 5절, 6.1절, 6.6절, 13절 14에 넣었다. 근거는 link.rs:88, 144, 320-325와 session.rs:162-176, 216-230이고, 시험은 scenarios/peer.rs:800이다.
   - F4 행을 8.5절에 넣었다.
   - TOML 범위가 문자 경계가 아닐 때를 8.2절에 넣었다. load.rs:158-177.
   - 18절 12를 확인됨으로 바꿨다. link.rs:112.
   - 18절에 행 18~29를 더했다.
6. 결정 18절, N 차선 (고칠 것 6의 앞부분)
   - `hbs_bench.md`(1절 끝, 14절), `hbs_catalog.md`(1절 끝, 15절), `hbs_files.md`(13절을 가리키는 줄)의 "주도 세션의 확인이 필요하다"를 결정 18절을 가리키는 글로 바꿨다.
   - `hbs_text.md` 4.3절 8번을 코드대로 고치고 예를 더했다. 9절에 그 시험(edit/mod.rs:280-284)과 속성 시험이 빼는 경우(edit/mod.rs:402)를 적었다.
7. `hbs_files.md` 11절의 `runs.txt` (고칠 것 7의 끝)
   - S1-15가 닫았다고 고치고 상태 줄도 고쳤다. 근거는 hbs_cli tests/scenarios/real.rs:120-152, 235와 peer.rs:112다.
   - 같은 사실을 말하는 `hbs_record.md` 12절의 문장도 고쳤다.

#### 단위 B: 화면 쪽과 절차 (파일 일곱 개)

고친 파일은 `hbs_shell.md`, `hbs_ui.md`, `hbs_workspace.md`, `docs/architecture/interfaces.md`, `docs/spec/requirements.md`, `docs/process/lead.md`, `docs/design/12-migration.md`다. 마지막 둘은 protected이고 scope.txt에 있다.

1. G 차선 문서 (고칠 것 6의 뒷부분, 결정 18절)

   | 결정 | 고친 곳 | 근거 |
   |---|---|---|
   | S1-G2 "남은 것" 3 | `hbs_shell.md` 46.7의 8번, 46.11에 한 줄, 46.15에 단락 | shell_tabs.rs:532-560, 145-165, hbs_ui modal.rs:158-183 |
   | S1-G2 설계 결정 1 | `hbs_shell.md` 46.3 "띠의 항목", 46.14에 한 줄 | shell.rs:211-225, 301-303, shell_tabs.rs:267-296, 322-327, tabs.rs:137-141, 249-262 |
   | S1-G2 설계 결정 2 | `hbs_shell.md` 46.3 "활성 이력" | shell.rs:178-181, shell_tabs.rs:322-327, 365-386, 451-471, 시험 tests/tabs/mod.rs:498-547 |
   | S1-G1a CRLF | `hbs_ui.md` 46.7의 `continues` | editor/rules.rs:18-20, 116-133, editor/mod.rs:661-670, 1180-1189, 1203-1212, 사례 cases.rs:1287-1305, 1357-1380 |
   | S1-G1a 캐럿 | `hbs_ui.md` 46.12 기록 표의 `caret`과 `focused`, 46.23의 4번 | element.rs:356-375, 677-681, 705-707, 740, text_input.rs:729, 770, 784 |
   | S1-G3 설계 결정 2 | `hbs_workspace.md` 3.1절 7번의 하위 항목, 10절 10행 | disk.rs:27-51, 시험 tests/documents/open.rs:145 |

2. S1-D2가 남긴 것 (고칠 것 7)
   - `interfaces.md`: 70행과 88행의 미래형을 과거형으로 바꿨다. 69행도 고쳤다.
   - `hbs_shell.md`: `저장 중`에 백틱을 붙였다. 46.3, 46.7, 46.10, 46.13의 네 곳이다.
   - `hbs_ui.md`: 199행 "U1b의 몫"을 T058, T068, T110, 46.10으로 바꿨다. 395행도 고쳤다.
   - `requirements.md` 1.14절에 UI-13을 넣었다. 상태 표시줄의 `저장 안 됨`/`저장 중` 항목이고 단계는 S2다. 근거는 `ux.md` 1, 3, 10절, ADR 0025 GD-19와 B의 7, ADR 0027이다.
3. ADR 0026에 맞춤 (고칠 것 8)
   - `lead.md`
     - 머리
     - 3절 4번(63행의 미래형)과 5번(단계 전체 검토)
     - 4절 fixture 줄
     - 7절 표
     - 8절
     - 9절: "두 번째 `수정 필요`"를 "수정 회차 뒤에도 받아들인 결함이 남으면"으로 바꿨다.
     - 10절의 병합 조건
   - 설계 12장 "일하는 방식"
     - "꾸러미마다"를 지웠다.
     - 새 항목 "별도 검토는 위험한 크레이트에만 붙는다"를 넣었다. 크레이트 목록은 ADR 0026 결정 1을 그대로 옮겼다.
     - "계약이 먼저다"에 손 기준 문장(결정 3)을 더했다.

#### 행을 닫으며 한 일

- `git status --porcelain`으로 범위를 봤다. 바뀐 경로 17개가 모두 두 단위의 경로 안이고, 밖의 변경은 없다.
- 두 단위의 diff를 읽었다. 인용한 것을 코드에서 찾았다.
  - `MAX_CHANGING_ROUNDS` = 1024: hbs_sim/src/run.rs:85
  - `EVENTS_AT_ONCE` = `4 * EVENT_CAPACITY`: hbs_cli/src/link.rs:62
  - `EVENT_CAPACITY` = 16: hbs_rpc/src/lib.rs:41
  - `쓸 수 없음(이 단계에 없음)`: hbs_cli/src/main.rs:42
  - `hbs_text`의 시험: edit/mod.rs:280-284, 402
- 바꾼 17개 문서를 스크립트로 검사했다(상대 링크, CR, BOM, 줄 끝 공백, 끝 줄바꿈). 어긋남은 0이다.
- B가 인용한 절 머리가 있는 것을 확인했다.
- 수용 2의 grep을 `docs/interfaces/` 전부에 돌렸다.
- 핵심 gate는 첫 실행에서 PASS였다. 고친 것 없이 그대로 커밋했다.

#### 계획과 달라진 곳과 이유

단위 A
1. 목록 밖에서 고친 곳이 둘 있다.
   - `hbs_record.md` 5.2절 "표본 하나는 gap 0": 받아들인 S1-11 읽기 1과 맞지 않아 엔진 문서와 같은 말로 고쳤다.
   - `hbs_wire.md` 16절 행 4 "엔진의 골격"
2. 목록 밖이지만 코드와 결정에 있는 것을 적었다.
   - `hbs_cli.md` 6.4절: `EVENTS_AT_ONCE`, 그리고 끝에서 남는 사건을 누적 계수에 맡기는 것(결정 19절)
   - `hbs_engine.md` 3절: F5 보류의 노드 갈래
3. 결정과 글자가 어긋나 코드를 따른 곳이 셋 있다.
   - 결정 18절은 S1-1 읽기를 "a patch that writes the same bytes is not an edited line"으로 요약한다. 인용한 시험과 코드는 반대다: 바이트를 바꾸는 호출 안에서는 그 패치도 줄을 건드린다(A, 새 id, C). 결정이 "코드가 하는 대로"라고 했으므로 코드대로 썼다. 행을 닫으며 edit/mod.rs:281-283을 읽어 확인했다.
   - `fix.md`의 "2: 한 줄 꼴"은 두 가지로 읽힌다. 코드는 detail을 그대로 써서 두 줄보다 길 수 있으므로 그대로 적었다.
   - `fix.md` 결정 1의 "OwnedTree"는 적지 않았다. 코드는 `Cooperative`로 띄운다(link.rs:113).
4. 적지 않은 것이 셋 있다.
   - 결정 14절 2의 "(the transcript keeps the reply bytes)": 1단계 실행 폴더에는 대화록을 저장하지 않는다.
   - `fix.md` 결정 5: brief 목록에 없고, `hbs_record.md` 10절에 이미 있다.
   - S1-5와 S1-6의 읽기: 결정 18절은 확인만 했다.

단위 B
1. 지시가 꼽지 않은 줄 셋을 같은 이유로 고쳤다.
   - `interfaces.md` 69행: 같은 미래형이다.
   - `hbs_ui.md` 395행: 같은 "U1b"다.
   - `hbs_shell.md` 366행: 따옴표로 쓴 `저장 중`이다.
2. `lead.md` 9절과 10절은 63행 근처 밖이지만, ADR 0026과 맞지 않는 곳이라 고쳤다.
3. `hbs_shell.md` 46.14의 소유자 확인 목록에 패널 탭의 두 자리를 더했다. `ux.md` 12절과 맞추려는 것이다.
4. S1-G1a 결정의 내용은 coord 커밋 `8f2180d`의 첫 회차 `report.md`에서 가져왔다.

행을 닫는 에이전트: 달라진 곳이 없다.

#### 주도 세션에 넘길 요청

1. 결정 18절의 S1-1 요약 문구가 시험·코드와 반대다. 문서는 코드대로 썼다. 결정 파일의 문구를 고칠지 정해 달라.
2. S1-15 `fix.md`의 "2: 한 줄 꼴"의 뜻을 확인해 달라. 지금 문서와 코드는 줄바꿈을 그대로 쓴다(`hbs_cli.md` 8.2절, 18절 19). 한 줄로 바꿔야 한다면 코드 꾸러미가 필요하다.
3. S1-15 `fix.md` 결정 1의 "OwnedTree"는 코드(`Cooperative`, link.rs:113)와 다르다. 결정 파일을 고칠지 정해 달라.
4. S1-5와 S1-6의 읽기(S1-6 a~h, S1-5 1~15)를 문서에 적을지 정해 달라.
5. 병합할 때 주의할 것이 있다.
   - base `92bb6c4`는 S1-F2(main의 `2d193b0`, `d65d898`) 앞이다. S1-F2는 문서를 건드리지 않아 충돌은 없다.
   - 그러나 `hbs_cli.md` 16절의 "상대가 나간 바로 뒤에 호스트가 쓰면 `sim_lost`도 첫 끝 이유가 `pipe_write_failed`일 수 있다. 그 시나리오를 결정적으로 만드는 것은 단계 끝의 후속이다(결정 19절)"는 결정 20절 뒤에는 낡은 글이다.
   - 결정 20절이 말한 `hbs_cli.md` 17절의 한 줄과 함께 다음 문서 정리에서 고쳐야 한다. 이 base에는 그 코드가 없어 고치지 않았다.
6. 범위 밖이지만 ADR 0026과 맞지 않는 곳이 둘 있다.
   - `docs/design/11-modules.md` 50행: "꾸러미마다 검토 에이전트가 확인한다"
   - `docs/process/workflow.md` 23행: 같은 파일의 227행과 함께 읽으면 수정 회차 뒤의 병합 조건이 모호하다.
7. `requirements.md` 4장의 S2 물결 2 줄에 상태 표시줄의 ACC를 더할지 정해 달라. 고치지 않았다.
8. 근거가 코드뿐인 동작이 있다. 이것을 고정하는 시험을 다음에 그 크레이트를 고치는 꾸러미에 둘지 정해 달라.
   - A: `u64` 포화, `requires_fresh`가 여럿일 때의 차례, `min`만 가진 묶음, LF 앞의 CR, 빈 실행 폴더, `serve_stdio`의 실패, `Reaped::Failed`의 기록
   - B: 포커스 없이 캐럿을 기록함, CRLF 지우기의 묶음, 떠 있는 확인의 제목, 패널 탭의 두 자리, 자란 파일의 `bytes`
9. `interfaces.md` 3.1과 3.2의 상태 칸("동결", "골격 병합")은 범위 밖이라 그대로 두었다.

## 수용 기준별 근거

1. 고칠 것 1~8의 대응
   - 단위 A 1~7: 고칠 것 1~5, 6의 앞부분, 7의 `runs.txt`
   - 단위 B 1~3: 고칠 것 6의 뒷부분, 7의 나머지, 8
   - 고치지 않은 것과 이유
     - schema, script, plan, rpc, testkit: 고칠 글이 없었다.
     - G 문서 셋: 열린 확인 문구가 없었다.
     - S1-5와 S1-6의 읽기: 요청 4에 넘겼다.
2. 커밋 뒤 `docs/interfaces/*.md` 전부에 돌린 grep이다.
   - `NotInThisStage|not-in-this-stage`: 0건
   - `확인이 필요`: `hbs_ui.md` 81, 209, 679행의 화면 "사용자 확인이 필요하다"뿐이다. "주도 세션의 확인"은 0건이다.
   - `골격`: `hbs_sim.md` 732행 한 건. 결정 70의 과거 기록이다.
   - `skeleton`: cli 588, 594, engine 443, 449, run_store 140, sim 692. 모두 "계약 때의 `tests/skeleton/`이 바뀌었다"는 과거 기록이다.
   - `이 단계에 없음`: 상태 줄의 "갈래는 없다", `hbs_rpc.md` 223, 과거 기록(sim 488, wire 307), `hbs_cli.md` 352의 실제 사용자 글(main.rs:42)뿐이다.
   - gate scans: `NotInThisStage found 0 time(s)`
3. 17개 문서의 상대 링크는 스크립트 검사에서 어긋남이 0이다. 절 인용은 두 단위가 확인했고, 행을 닫으며 B의 절 머리를 다시 확인했다.
4. 항목마다 코드나 시험의 위치를 위에 적었다. 시험 없이 코드만 근거인 동작은 요청 8에 모았다.
5. 핵심 gate는 PASS다. `ux.md`와 `zed-reference.md`는 고치지 않았다. gate는 풀 수 없는 읽기가 있는 `hbs_wire`를 골라 시험했다.

## 설계 결정과 이유
- 행을 닫으며 단위의 글을 고치지 않았다. gate가 통과했고 검사에서 어긋남이 없었다.
- 결정과 글자가 어긋나는 곳(요청 1~3)은 결정을 바꿔야 풀리는 일이라 그대로 넘겼다.
- S1-F2 뒤에 낡는 한 문장(요청 5)은 이 base에 그 코드가 없어 고치지 않았다(수용 4).

## gate 출력
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-D3\scope.txt base=92bb6c4ec9019d2bc099529540625c085152e9cf; 17 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 17 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 195 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 140 include_str!/include_bytes! call(s) in 9 crate(s); 1 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_wire: crates/hbs_wire/tests/support/mod.rs:30: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 690 files outside legacy/ (690 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_wire]
[gate] Note: unresolved readers [hbs_wire] selected: 17 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 197 file(s) from 9 dep-info file(s); none under legacy/, every .rs file scanned; 77 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_wire])
[gate] START tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 풀 수 없는 읽기 하나는 base의 것이다. main에서는 S1-F2가 없앴다(결정 20절).

## 계약과 다른 점, 남은 것
- 위의 "계획과 달라진 곳과 이유"와 요청 1~9를 본다.
- 결정 16절의 낡은 코드 주석 셋은 다음에 그 크레이트를 고치는 꾸러미의 몫이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
위의 "주도 세션에 넘길 요청" 1~9.


## 단위 보고: B 화면 쪽과 절차

# 단위 보고: B 화면 쪽과 절차 (S1-D3, worktree D:\hbstudio-wt\n1, 가지 pkg/S1-D3)

커밋하지 않았다. index, 가지, worktree를 바꾸는 git 명령은 쓰지 않았다. cargo와 gate는 돌리지 않았다. 내 경로의 일곱 파일만 고쳤다. 같은 worktree에서 다른 에이전트가 고친 `docs/interfaces/hbs_engine.md`는 건드리지 않았다.

## 고친 파일
- D:\hbstudio-wt\n1\docs\interfaces\hbs_shell.md
- D:\hbstudio-wt\n1\docs\interfaces\hbs_ui.md
- D:\hbstudio-wt\n1\docs\interfaces\hbs_workspace.md
- D:\hbstudio-wt\n1\docs\architecture\interfaces.md
- D:\hbstudio-wt\n1\docs\spec\requirements.md
- D:\hbstudio-wt\n1\docs\process\lead.md (protected, scope.txt에 있음)
- D:\hbstudio-wt\n1\docs\design\12-migration.md (protected, scope.txt에 있음)

일곱 파일 모두 LF이고 BOM이 없다. 글을 고쳤을 뿐 새 파일은 없다.

## 항목별로 고친 곳과 근거 (수용 기준 1)

인용은 이렇게 구분했다. "꾸러미 S1-C 결정 18절"은 `packages\S1-C\decisions.md`를 가리킨다. G 문서 안의 "결정 n절"은 지금처럼 S1-CG의 결정 파일을 가리킨다.

### 6. G 차선 문서 (꾸러미 S1-C 결정 18절의 마지막 줄)

**S1-G2 "남은 것" 3: 떠 있는 닫기 확인은 뜰 때의 제목을 지킨다**
- `hbs_shell.md` 46.7에 새 8번을 더했다. 확인이 떠 있는 동안 `set_tab_title`이 제목을 바꿔도 확인의 글은 그대로다. 키트 `Modal`에는 내용을 바꾸는 메서드가 없다.
- 46.11의 "가정하면 안 되는 것"에 한 줄, 46.15에 새 단락 "S1-G2의 구현에서 확인된 것"을 더했다.
- 근거 (테스트가 아니라 코드):
  - `crates/hbs_shell/src/shell_tabs.rs:532-560`: 확인의 `ModalSpec`을 뜰 때 한 번 만든다.
  - `shell_tabs.rs:145-165`: `set_tab_title`이 층을 건드리지 않는다.
  - `crates/hbs_ui/src/modal.rs:158-183`: 공개 메서드는 `new`, `spec`, `frame`뿐이다.

**S1-G2 설계 결정 1: 가운데 띠는 처음부터 `set_items`로 채운다**
- `hbs_shell.md` 46.3에 새 항목 "띠의 항목"을 넣었다.
  - 가운데 띠는 첫 프레임 전부터 `TabBar::set_items`로 채운다. 등록 패널만 있어도 그렇다.
  - 그래서 패널 탭에도 표시 자리 둘이 잡힌다.
  - 다른 영역의 띠는 계약 4 그대로다.
  - 그 결과 패널 탭의 겉모양이 계약 4와 다를 수 있고, 이것은 소유자 화면 확인표 항목이다.
- 46.14의 "눈으로 볼 것"에도 한 줄을 더했다. `ux.md` 845행에 같은 확인 항목이 있다.
- 근거 (코드):
  - `crates/hbs_shell/src/shell.rs:211-225`: 다른 영역은 이름으로 `TabBar::new`, 가운데는 빈 막대로 만든다.
  - `shell.rs:301-303`: `Shell::new` 안에서 `start_center_strip`을 부른다.
  - `shell_tabs.rs:267-296, 322-327`
  - `crates/hbs_ui/src/tabs.rs:137-141, 249-262`

**S1-G2 설계 결정 2: 중복 없는 활성 이력**
- `hbs_shell.md` 46.3에 새 항목 "활성 이력"을 넣었다.
  - 이력은 문서 탭과 등록 패널을 담는다. 시작할 때 활성인 패널부터 시작한다.
  - 다시 활성이 된 항목은 끝으로 옮긴다. 그래서 중복이 없고 끝이 가장 최근이다.
  - 닫힌 탭은 이력에서 빠진다. 활성 탭이 닫히면 이력의 끝이 활성이 된다.
  - 이력은 활성으로 할 때와 탭을 닫을 때만 고치고, render에서 셈하지 않는다.
- 근거:
  - 코드: `shell.rs:178-181`(필드 주석), `shell_tabs.rs:322-327, 365-386, 451-471`
  - 시험: `crates/hbs_shell/tests/tabs/mod.rs:498-547`(`a_closed_active_tab_gives_way_to_the_one_active_before_and_focus_follows`)

**S1-G1a의 CRLF 결정**
- `hbs_ui.md` 46.7의 `continues`에 세 문장을 더했다.
  - "스칼라 하나"는 글자 그대로 센다.
  - `DeleteBackward`나 `DeleteForward`가 줄의 경계에서 CRLF를 지우면 스칼라 둘이다. 그래서 앞의 묶음을 잇지 않고, 뒤의 지우기가 이을 묶음도 열지 않는다.
  - LF 하나나 홀로 있는 CR을 지우면 스칼라 하나다.
- 근거:
  - 코드: `crates/hbs_ui/src/editor/rules.rs:18-20, 116-133`(`one_scalar`는 글자가 하나일 때만), `editor/mod.rs:661-670, 1180-1189, 1203-1212`
  - 사례: `src/fixtures/cases.rs:1287-1303`(CRLF를 하나로 지움), 1305(홀로 있는 CR은 스칼라 하나), 1357-1380(한 방향 지우기의 묶음)

**S1-G1a의 캐럿 결정**
- `hbs_ui.md` 46.12 기록 표를 고쳤다.
  - `caret` 줄의 "그린 캐럿"을 "그 프레임의 캐럿"으로 바꿨다.
  - 캐럿과 선택은 키트의 입력처럼 포커스가 없어도 기록하고, 칠하는 것은 포커스가 있을 때뿐이라고 적었다.
  - `focused` 줄에 "참인 프레임에서만 칠한다"를 더했다.
- 46.23의 "S1-G1a의 요청과 답"에 4번을 더했다.
- 근거 (코드):
  - `editor/element.rs:356-375`: 포커스와 상관없이 기록한다.
  - `element.rs:677-681, 705-707`: 포커스가 있을 때만 칠한다.
  - `element.rs:740`: `frame.focused`
  - 키트 입력도 같은 방식이다: `crates/hbs_ui/src/text_input.rs:729, 770, 784`

**S1-G3 설계 결정 2: 크기를 본 뒤에 자란 파일과 그때의 `bytes`**
- `hbs_workspace.md` 3.1절 7번에 하위 항목 하나를 더했다.
  - 읽기는 한도보다 한 바이트 더까지만 한다.
  - 그래서 크기를 본 뒤에 자란 파일도 `TooLarge`이고 통째로 읽히지 않는다.
  - 그때 `bytes`는 읽은 뒤에 본 크기와 읽은 바이트 수 가운데 큰 값이다.
- 10절 10행에 한 문장을 더했다.
- 근거:
  - 코드: `crates/hbs_workspace/src/disk.rs:27-51`
  - 크기를 먼저 보는 것의 시험: `tests/documents/open.rs:145`
  - 자라는 갈래는 시험이 없다.

**같은 결정 18절의 "주도 세션의 확인이 필요하다"**
- 세 G 문서에서 grep한 결과가 0건이다. 바꿀 것이 없었다.

### 7. S1-D2가 범위 밖이라 남긴 것 (`hbs_files.md` 11절 제외)

**`interfaces.md`**
- 3.2절 70행을 과거형 "더했다(참고서 8~11절)"로 바꿨다.
- 3.3절 88행을 "더했다(3.2절)"로 바꿨다.
- 69행도 "`std` 팩의 자리는 계약 17이 정했다(`hbs_catalog.md` 8절)"로 고쳤다. 아래 "계획과 달라진 곳" 1에 이유를 적었다.

**`hbs_shell.md`의 `저장 중`**
- 고정 어휘이므로 네 곳 모두 백틱을 붙였다.
  - 46.3: 따옴표를 백틱으로 바꿨다.
  - 46.7: `InProgress`, `hbs_workspace.md` 3.7절 8번을 가리키는 말을 붙였다.
  - 46.10과 46.13: 백틱만 붙였다.

**`hbs_ui.md` 199행 "U1b의 몫"**
- 피벗 전의 이름을 지우고, 글자 입력과 IME를 더한 절을 적었다: T058, T068, T110, 계약 46(46.10).
- 같은 이름을 쓰던 395행도 "표의 첫 줄(텍스트 편집·IME)"로 고쳤다.

**`requirements.md` 1.14절**
- 새 줄 UI-13을 넣었다. 상태 표시줄에 활성 문서의 `저장 안 됨`과 `저장 중`을 보이는 항목이 있다는 요구다.
  - UI-2의 예외를 받치는 항목이고, 2단계의 조립에 들어간다.
  - 자리는 그 조립 계약이 정한다.
  - 설계 칸은 10장과 12장, 단계 칸은 S2다.
- 근거: `ux.md` 1절 49행, 3절, 10절 795행, ADR 0025의 GD-19와 B의 7, ADR 0027

### 8. `lead.md`와 설계 12장을 ADR 0026에 맞춤

**`lead.md`**
- 머리: ADR 0026이 ADR 0017의 별도 검토와 재검토를 좁혔다고 적었다.
- 3절 4번: 63행의 미래형을 "썼다(참고서 8~11절)"로 바꿨다.
- 3절 5번: 단계 전체를 보는 검토 하나를 더했다.
- 4절 fixture 줄: 계약의 손 기준은 단계의 시나리오만이고, 한 크레이트 안의 사례는 그 구현 꾸러미가 시험으로 쓴다고 적었다.
- 7절 표: 검토 에이전트는 별도 검토가 붙는 꾸러미와 단계 전체 검토에만 띄운다고 고쳤다.
- 8절: "검토 파일을 직접 읽는다"를 별도 검토가 붙는 꾸러미로 한정했다.
- 9절: "두 번째 `수정 필요`"는 재검토가 없으면 생길 수 없다. 그래서 "수정 회차 뒤에도 결함이 남으면(주도 세션이 차이를 읽어 찾는다)"로 바꿨다.
- 10절 첫 문장: 판정 `PASS`는 별도 검토가 붙는 꾸러미의 것이라고 적었다. 수정 회차의 커밋은 차이를 읽고 핵심 gate를 다시 돌린 것이어야 한다(9절과 같다). 그 밖은 핵심 gate와 인수 점검으로 병합한다.

**설계 12장 "일하는 방식"**
- 검토 에이전트 문장에서 "꾸러미마다"를 지웠다.
- 새 항목 "별도 검토는 위험한 크레이트에만 붙는다"를 넣었다.
  - 크레이트 목록과 안전 관문 시험은 ADR 0026 결정 1을 옮겼다.
  - 수정 회차 한 번, 재검토 없음, 단계 전체 검토 하나를 함께 적었다.
- "계약이 먼저다"에 손 기준은 단계 시나리오만이라는 문장(ADR 0026 결정 3)을 더했다.

## 계획과 달라진 곳과 이유
1. 지시가 꼽지 않은 줄 셋을 같은 이유로 고쳤다.
   - `interfaces.md` 69행: 70행과 같은 종류의 미래형이고, 이미 한 일이다(`hbs_catalog.md` 8절).
   - `hbs_ui.md` 395행: 199행과 같은 "U1b"다.
   - `hbs_shell.md` 366행: `저장 중`을 따옴표로 쓰고 있었다.
2. `lead.md` 9절과 10절은 63행 근처 밖이다. 그러나 "ADR 0026과 다른 곳"이라 고쳤다.
   - 9절의 "두 번째 수정 필요"와 10절의 "판정이 PASS인 커밋만"은 재검토 없음, 그리고 검토 없는 꾸러미와 맞지 않았다.
3. `hbs_shell.md` 46.14의 소유자 확인 목록에 패널 탭의 두 자리를 더했다. `ux.md` 12절의 확인표와 맞추려는 것이다.
4. 결정 18절은 S1-G1a의 결정을 "CRLF와 캐럿 결정"이라고만 부른다. 내용은 S1-G1a 첫 회차 보고에서 가져왔다(coord 커밋 `8f2180d`의 `packages/S1-G1a/report.md` "설계 결정과 이유"). 지금의 `report.md`는 수정 회차 보고로 덮여 있다.

## 돌린 명령과 결과
- 읽기 git만 썼다: `git status`, `git diff`, `git log`, `git show 74e2f43`, `git show 8f2180d:packages/S1-G1a/report.md`
- 링크, CR, BOM 검사: 스크래치패드의 `links.py`를 `python -I`로 일곱 파일에 돌렸다. 결과는 "checked 7 files; missing 0"이고 CR과 BOM은 없다.
- 이름 훑기: `names.py`로 `tools/policy/names.json`의 낱말 56개를 `git diff -U0 -- docs`가 더한 줄에 돌렸다. 0건이다. 다른 에이전트의 `hbs_engine.md` 줄도 함께 훑었다.
- 절 인용은 머리글을 grep해서 하나씩 확인했다. 모두 있다.
  - `hbs_ui.md` 46.10, 46.12, 46.19, 46.20
  - `hbs_shell.md` 46.3, 46.7의 8
  - `hbs_workspace.md` 3.1절 7번, 3.7절 8번
  - `ux.md` 1, 3, 10, 12절
  - `zed-reference.md` 8~11절
  - `hbs_catalog.md` 8절
  - `lead.md` 1절 3번, 3절, 9절
  - ADR 0025, 0026, 0027의 파일
- 수용 기준 2 grep: `NotInThisStage|not-in-this-stage|이 단계에 없음|골격|skeleton`을 `hbs_ui.md`, `hbs_shell.md`, `hbs_workspace.md`에 돌렸다. 0건(exit 1)이다.
  - `interfaces.md`에 남은 "골격"은 1장의 정의, 2장의 상태 이름, 상태 칸의 "골격 병합"뿐이다.

## 확인하지 못한 것
- 핵심 gate는 돌리지 않았다. 행을 닫는 에이전트의 몫이다.
- 다섯 동작은 근거가 코드뿐이고 그것을 고정하는 시험이 없다.
  - 포커스 없이 `frame.caret`을 기록함
  - CRLF 지우기가 묶음에 들지 않음
  - 떠 있는 확인이 제목을 지킴
  - 패널 탭의 두 자리
  - 자란 파일의 `bytes`
- 화면의 모양(패널 탭의 두 자리 등)은 소유자 확인이 필요하다. 이미 `ux.md` 12절에 있다.

## 주도 세션에 요청할 것
1. 범위 밖이지만 ADR 0026과 다른 곳이 둘 있다.
   - `docs/design/11-modules.md` 50행: "꾸러미마다 검토 에이전트가 확인한다"
   - `docs/process/workflow.md` 23행: "그 꾸러미는 검토의 PASS 없이 main에 들어가지 않고". 227행의 "수정 회차 뒤에는 재검토가 없다"와 함께 읽으면 수정 회차 뒤의 병합 조건이 모호하다. `lead.md` 10절은 이번에 정리했다.
2. `requirements.md` 4장 대응 표의 S2 물결 2 줄은 "셸 쪽과 조립(파일 찾기 포함)"이다. ADR 0027 뒤의 설계 12장은 상태 표시줄 항목도 적는다. 이름표만 다르고, 수용 항목(ACC)을 더할지는 주도 세션이 정한다. 나는 고치지 않았다.
3. 위 "확인하지 못한 것"의 다섯 동작을 고정하는 시험을 다음에 그 크레이트를 고치는 꾸러미에 둘지 정해 달라.
4. `interfaces.md` 3.1과 3.2의 상태 칸("동결", "골격 병합")은 brief대로 범위 밖이라 그대로 두었다.

UNIT B 화면 쪽과 절차 status=done


## 단위 보고: A 실행 쪽 계약

# 단위 보고: A 실행 쪽 계약 (S1-D3, worktree D:\hbstudio-wt\n1)

## 고친 파일
`D:\hbstudio-wt\n1\docs\interfaces\` 아래 열 개다. 커밋하지 않았고 index도 건드리지 않았다.
- hbs_engine.md, hbs_run_store.md, hbs_sim.md, hbs_wire.md, hbs_record.md, hbs_cli.md
- hbs_bench.md, hbs_files.md, hbs_catalog.md, hbs_text.md

hbs_schema.md, hbs_script.md, hbs_plan.md, hbs_rpc.md, hbs_testkit.md는 고칠 것이 없었다. 골격 글이 없고, "확인이 필요하다"는 줄도 없거나 이미 확인됨으로 적혀 있다.

## 항목별로 한 일과 근거 (수용 1, 4)

### 1. hbs_engine.md
- **골격 글을 지웠다.**
  - 머리의 "골격은"을 "코드는"으로 바꿨다. 상태 줄은 "구현되었다(S1-11, ACC-1.5)"로 바꿨다.
  - 2절: `EngineError::NotInThisStage`와 골격 표, 그 글머리 넷을 지웠다. 그 자리에 "가드 모듈이 `CheckedCall`을 짓는다"는 한 줄을 남겼다.
  - 10절 표의 첫 행을 지웠다.
  - 11절의 "골격에 다 있다"를 지웠다.
  - 13절을 "닫은 것"으로 바꿨다. 시험 모듈 이름은 S1-11 보고에서 가져왔다.
  - 14절의 `skeleton` 설명을 "`fitting`으로 바뀌었다"로 바꿨다.
  - 1절과 15절 앞의 "확인이 필요하다"를 결정 9절 53과 15절을 가리키는 글로 바꿨다.
- **S1-11의 "계약과 다른 점" 1~10과 fix.md의 결정을 넣었다.**
  - 3절 4번: `requires_fresh`는 레벨 읽기여야 한다. 근거 fit.rs:291-294, 시험 fitting/mod.rs:195.
  - 3절 4번 뒤 글머리: 계획이 묶지 않은 역할을 부르는 노드는 fit.rs:85-90. 1단계에 없는 노드 갈래(F5 보류)는 fit.rs:110-113.
  - 4.2절: `u64::MAX`에서 포화한다. run.rs:429, 812, 873, 1199. 시험은 없고 코드만 근거다.
  - 5.1절: 테스트가 없는 계획의 `Started`도 4.4절의 역할 규칙을 지난다. run.rs:538-547, 시험 inputs/mod.rs:282.
  - 5.2절: `Done`의 값은 동작 줄에 쓰지 않는다. run.rs:378-404.
  - 5.3절 판단 차례: judge.rs:283-300(창), 156-191(창 밖).
  - 5.3절 `always`의 맞는 표본이 끝에 걸침과 그 차례(F7): judge.rs:318, 334-343. 시험 windows/mod.rs:284.
  - 5.3절 어긴 표본이 끝에 걸침(F1): judge.rs:315. 시험 windows/mod.rs:260.
  - 5.3절 정수와 참거짓 비교(F6): judge.rs:98-129. 시험 compare/mod.rs:106, 201.
  - 5.4절 gap: judge.rs:358-369. 시험 windows/mod.rs:128(gap = late).
  - 5.5절 문맥마다 멈추는 때: run.rs:1127-1140, 1145-1170. 시험 context/mod.rs:196, 311.
  - 6.1절 `requires_fresh` 여럿: guard.rs:243-279, 295-371.
  - 6.1절 `min`과 `min_origin`: guard.rs:422-432. 근거로 hbs_bench.md 3절을 인용했다.
- **15절에 행 19~29를 더했다.** 출처는 S1-11 보고, 검토의 계약 문제 1~4, F1·F2·F5·F6·F7이다.

### 2. hbs_run_store.md
- **골격 글을 지웠다.** 머리, 상태 줄, 2절의 표·갈래·글머리, 11절의 첫 행, 12절이다. 10절은 "닫은 것"으로 다시 썼다. 시험 이름은 S1-13 보고에서 가져왔다.
- **결정 15절의 세 가지를 넣었다.**
  - 입력 파일 실패는 `Write`다(3, 4, 7절). store.rs:108-128, 시험 inputs/mod.rs:145.
  - 빈 실행 폴더가 남는다(3, 9절). store.rs:57-68. 시험은 없다.
  - LF 앞의 CR은 줄의 일부다(6절). read.rs:30-40. 시험은 없다.
- 13절에 행 10~12를 더했다. 1·13절의 확인 문구는 결정 9절 53과 15절을 가리킨다.

### 3. hbs_sim.md
- **정착 상한.**
  - 상태 줄을 "S1-10b가 넣었다"로 바꿨다.
  - 6.2절 4번에 상한, `Unsettled`, 4^n의 이유를 적었다. run.rs:65-118.
  - 8절의 `Unsettled` 행을 고쳤다.
  - 10절에 "값 1024는 크레이트 상수이고 계약이 아니다"를 넣었다.
  - 14절과 16절의 18을 고쳤다. 시험은 settling/mod.rs:226-310이다.
- **17절부터의 골격 글을 지웠다.** 머리, 상태, 24절의 골격 줄, 27절 표의 첫 행, 결정 70의 글머리(과거형으로)다. 26절은 "닫은 것 (S1-14, S1-14b)"으로 다시 썼다.
- **받는 큐의 한도**를 20절과 25절에 넣었다. 근거 hbs_rpc/src/lib.rs:41, simhost serve.rs:55-60.
- **S1-14b의 세 문장**을 22, 24, 25절에 넣었다. 근거 simhost text.rs:28-68, 73, 86과 serve.rs:138. 시험은 session·start·ends의 S1-14b 시험 셋이다.
- **나머지 읽기.**
  - 26절에 `serve_stdio`의 실패는 시험으로 일으킬 수 없다고 적었다.
  - 21.1절과 22절에 쌍둥이 `detail`은 계약이 아니라고 적었다. session.rs:380.
  - 20절에 상대의 응답은 `Normal`이라고 적었다. serve.rs:28-41, 시험 ends `a_notification_and_a_response_…`.
  - 깨끗한 끝에는 stderr에 아무것도 없다(24절).
  - 역할은 한 번 연다(21절 표, H13). session.rs:95, 193.
- 27절에 H13~H19를 더했다. 17절과 27절의 확인 문구는 결정 9절 53, 15절, 17절을 가리킨다.

### 4. hbs_wire.md와 hbs_record.md (S1-12b, 결정 14절)
- **hbs_wire.md**
  - 4절: 장비 쪽은 `Decimal::parse`의 문법으로 읽고, 기록은 표준 글을 갖는다. device.rs:529, 551-556, line_write.rs:392.
  - 8절 "값.": 표준 글이 아니면 `WrongType`이고, `1.50`은 표준 글이다. line_read.rs:495-501.
  - 13절: 사례를 더했고, S1-12b의 시험 넷을 적었다(lines/mod.rs:322, generated/mod.rs:810, values/mod.rs:278, 370).
  - 16절: 행 23을 더했고 행 4의 "엔진의 골격"을 고쳤다.
- **hbs_record.md**
  - 4.1절에 읽는 쪽 문장을 넣었다.

### 5. hbs_cli.md
- **골격 글을 지웠다.**
  - 머리, 상태 줄, 두 열거의 `NotInThisStage`, 2절의 골격 표와 글머리, 2.1절 제목의 "S1-15가 쓴다"를 지웠다.
  - 8.6절 전체와 15절의 첫 행을 지웠다. 18절 행 1의 계획 인용에서는 갈래 이름을 뺐다.
  - 16절은 "닫은 것"으로 다시 썼다.
  - 17절의 시험 목록에서 `skeleton`을 지웠다. 그 자리에 S1-15가 더한 통합 시험 모듈과 src 단위 시험을 적었다.
- **첫 보고의 읽기 1~8.**
  - 8.2절의 `<이름>` 행(1)과 줄바꿈 detail(2): text.rs:85.
  - 6.6절과 8.5절의 F4 줄(3): text.rs:325, session.rs:142-158.
  - 6.1절 안전화의 차례와 응답을 판단하지 않음(4): session.rs:216-247.
  - 6.6절의 `at`/`clock` 없음(5): session.rs:72-78.
  - 11.2절의 빈 `manifest_sha256`(6): reply.rs:96-101.
  - 6.1절과 8.3절의 `create_run` 실패(7): run.rs:73-79.
  - 8.2절의 `PathForm`(8): text.rs:66-99.
- **수정 회차의 읽기 1~2와 fix.md 결정 1.** 답이 없는 요청 뒤에는 요청이 없다. 5절, 6.1절, 6.6절, 13절 14에 넣었다. 근거 link.rs:88, 144, 320-325, session.rs:162-176, 216-230. 시험 scenarios/peer.rs:800.
- **F4 행**을 8.5절에 넣었다.
- **TOML 범위가 문자 경계가 아닐 때**(결정 3)를 8.2절에 넣었다. load.rs:158-177.
- **18절 12**를 확인됨으로 바꿨다. link.rs:112.
- 18절에 행 18~29를 더했다.

### 6. 결정 18절 (N 차선 문서)
- hbs_bench.md(1절 끝, 14절), hbs_catalog.md(1절 끝, 15절), hbs_files.md(1절 끝): "확인이 필요하다"를 결정 18절을 가리키는 글로 바꿨다.
- hbs_text.md 4.3절 8번을 코드대로 고치고 예를 더했다. 9절에 그 시험을 적었다.
  - 근거: buffer.rs:317 이하(같은 글로 바꾸는 패치도 건너뛰지 않는다).
  - 시험: edit/mod.rs:280-284, 341-348, 402.

### 7. hbs_files.md 11절 (`runs.txt`)
- S1-15가 닫았다고 고쳤다. 상태 줄도 함께 고쳤다.
- 근거: hbs_cli tests/scenarios/real.rs:120-152, 235. 재생 상대 일곱도 assert_scenario를 거친다(peer.rs:112).
- 같은 사실을 말하는 hbs_record.md 12절의 문장도 고쳤다.

## 계획과 달라진 곳과 이유
1. **목록 밖에서 고친 곳.**
   - hbs_record.md 5.2절의 "표본 하나는 gap 0"을 고쳤다. 받아들인 S1-11 읽기 1과 맞지 않았고, 엔진 문서와 같은 말을 해야 한다.
   - hbs_wire.md 16절 행 4의 "엔진의 골격"을 고쳤다.
2. **목록 밖이지만 코드와 결정에 있는 것을 적었다.**
   - hbs_cli 6.4절: F1의 `EVENTS_AT_ONCE`와, 끝에서 남는 사건을 누적 계수에 맡기는 것. 결정 19절이 받아들였다.
   - hbs_engine 3절: F5 보류의 노드 갈래.
3. **결정과 글자가 어긋나 코드를 따른 곳.**
   - 결정 18절은 S1-1 읽기를 "a patch that writes the same bytes is not an edited line"이라고 요약한다. 그런데 인용한 시험과 코드는 반대로 동작한다. 바이트를 바꾸는 호출 안에서는 그 패치도 줄을 건드린다(A, 새 id, C). 결정이 "코드가 하는 대로"라고 했으므로 코드대로 썼다.
   - fix.md의 "2: 여러 줄 TOML 오류 글의 한 줄 꼴"은 두 가지로 읽힌다. 코드는 detail을 그대로 써서 두 줄보다 길어질 수 있으므로 그대로 적었다.
   - fix.md 결정 1의 "시뮬레이터는 OwnedTree이므로"는 적지 않았다. 코드는 `Cooperative`로 띄운다(link.rs:113).
4. **적지 않은 것.**
   - 결정 14절 2의 "(the transcript keeps the reply bytes)": 1단계 실행 폴더에는 대화록을 저장하지 않는다.
   - fix.md 결정 5(정수와 참거짓의 `Done` 값): brief 목록에 없고, hbs_record 10절에 이미 계약 24로 있다.
   - S1-5와 S1-6의 읽기: 결정 18절은 확인만 하고 "적는다"고 하지 않는다. brief에도 없다.

## 돌린 명령과 결과
- 읽기만 했다: git status·diff·log·show(coord의 S1-15 첫 보고 9d170b1), grep, sed. cargo와 gate는 돌리지 않았다(규칙대로).
- 바꾼 열 문서의 상대 링크와 "`hbs_*.md` N절" 인용을 스크립트로 확인했다. 어긋남이 없다.
- 수용 2의 grep을 내 경로 15개 문서에 돌렸다.
  - `NotInThisStage`: 0건.
  - "확인이 필요": 0건.
  - "골격": hbs_sim.md:732 한 건. 결정 70을 과거형으로 적은 기록이다.
  - "이 단계에 없음": 상태 줄의 "갈래는 없다", 과거 기록, hbs_cli 8.1절의 실제 사용자 글 `쓸 수 없음(이 단계에 없음)`뿐이다.

## 확인하지 못한 것
- 핵심 gate. 행을 닫는 에이전트의 몫이다.
- 시험 없이 코드로만 근거를 댄 동작:
  - `u64` 포화
  - `requires_fresh`가 여럿일 때의 차례
  - `min`만 가진 묶음
  - LF 앞의 CR
  - `run.jsonl`을 만들지 못해 남는 빈 실행 폴더
  - `serve_stdio`의 실패
  - `Reaped::Failed`의 기록
- 같은 worktree에서 다른 에이전트가 고친 문서(hbs_shell, hbs_ui, hbs_workspace, interfaces.md 등)는 보지 않았다.

## 주도 세션에 요청할 것
1. 결정 18절의 S1-1 요약 문구가 시험·코드와 반대다. 문서는 코드대로 썼다. 맞는지 확인해 달라.
2. fix.md "2: 한 줄 꼴"의 뜻을 확인해 달라. 지금 문서와 코드는 여러 줄을 그대로 쓴다. 한 줄로 바꿔야 한다면 코드 꾸러미가 필요하다.
3. fix.md 결정 1의 "OwnedTree"는 코드(`Cooperative`)와 다르다. 결정 파일을 고칠지 정해 달라.
4. S1-5와 S1-6의 읽기(S1-6 a~h, S1-5 1~15)를 문서에 적을지 정해 달라.
5. 결정 19절의 `sim_lost` 끝 이유 경합은 후속 꾸러미의 일로 남았다. hbs_cli.md 16절에 그렇다고 적었다.

UNIT A 실행 쪽 계약 status=done

# AIC-F 보고 (수정 회차 1)
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-F | status: blocked
- branch: pkg/AIC-F | commit: b9b9b768c4c21e3e9d7013e47d9d955a2ff9db86 | gate: PASS
- 앞 보고: `report-r1.md`(커밋 164a8f6e77672724dfc99575aecee1c64f597c20). 이 회차의 커밋은 aa45b237(본문)과 b9b9b768(시험의 clippy 고침) 둘이다.

## 변경 요약

### fix.md의 번호마다 한 일

- **G1 `get_record`. 일부만 함(막힘).**
  - 계약과 사실 타입은 판정대로 바꿨다. `RecordTest::evidence: Vec<Words>`(결과 보기의 증거 행 글, 두 언어의 짝)로 했고 `Evidence` 타입을 지웠다. 계약 59의 3.1절 `get_record` 칸도 그렇게 적었다.
  - 조립은 짓지 못한다. 증거 행의 글은 `hbs_view_results`의 비공개 `words::evidence`(와 그 아래 `value`, `origin`, `clock`, `span_text`, `nanos_text`)가 짓는다. 그 크레이트는 이 회차의 `scope.txt`에 없다.
  - 공개하든 나누든 그 뷰를 고쳐야 한다. `hbs_runs`에 같은 글을 새로 지으면 중복 구현이다.
  - 그래서 `get_record`는 아직 `이 판에서 지을 수 없는 사실: tests[].id, tests[].evidence`다.
  - 테스트 id 읽기(`hbs_record`의 `test_ids`)의 공개도 하지 않았다. 쓸 곳이 없는 표면이 되기 때문이다. 증거가 풀리면 같이 한다.
- **G2 `list_profiles`. 고침.**
  - `hbs_workspace`가 `pub use hbs_files::{ProfileChain, read_profile_chain, read_profile_chain_in}`를 다시 내보낸다.
  - 조립은 DUT 고르기의 파일(스캔의 `DutProfile`, 스캔 차례)마다 배경에서 사슬을 읽는다. `extends`는 사슬의 부모 파일 이름(가까운 것부터)이다.
  - 읽지 못하면 `unreadable`이다. `reason`은 각 언어로 읽은 `ChainError::message_in`이라, 한도의 세부도 그 언어의 글이다.
- **G3 `list_benches`. 고침.**
  - `hbs_workspace::saved_bench_devices(bench) -> Result<Vec<(Name, TypeName)>, LocalizedText>`를 더했다. 벤치 패널 검사의 저장 바이트 읽기(같은 한도)와 분석의 `decode_bench`를 쓰고, 장비 이름과 드라이버 id를 파일 차례로 준다.
  - `DeviceFact`의 `device_type`(멤버 `type`)을 지웠다.
- **G4 `list_packs`. 일부만 함(막힘).**
  - `levels`와 `CapabilityLevel`을 사실 타입과 계약에서 뺐다. 도구 설명도 `Look: the packs with their places and states.`로 고쳤다. 손 기준 `look.operate`의 `tools/list` 답도 손으로 같게 고쳤다.
  - 조립은 짓지 못한다. 남은 멤버의 화면 글은 `hbs_view_packs`의 비공개 함수가 짓는다(상태 낱말은 `state()`, 문제는 `problems::label`). 그 크레이트는 범위에 없다.
  - 그래서 `list_packs`는 `이 판에서 지을 수 없는 사실: packs[].state, problems`다.
- **G5 `bench_preflight`. 고침.**
  - `hbs_view_bench`에 `observed_rows(lang, &BenchObservation) -> Vec<ObservedRow>`를 더했다. `ObservedRow { kind, subject, label, detail, icon }`, `ObservedRowKind::{Connection, Device, Channel}`이다.
  - 트리가 그리는 `Rows::prepare`와 같은 행이다. 내부에서 행마다 갈래와 가리키는 이름을 함께 적을 뿐이고, 그리기는 바뀌지 않는다.
  - 조립은 패널의 [사전 점검]을 누르고 기다린다. 기다리는 것은 검사가 도는 동안과 `pending`, 그리고 누르기 전의 사전 점검과 다른 새 답이다.
  - 그 관찰의 두 언어 행 가운데 아이콘이 `Warning`·`Error`인 행이 문제다. `kind`는 행의 갈래, `subject`는 이름(통로는 `장비 · 끝점 · 통로`), `text`는 행의 세부 글이다.
  - 실패는 스테이션의 결함 글로, 알림으로 끝난 검사는 그 알림의 글로 끝난다.
- **G6 `set_breakpoint`. 고침.**
  - `Facts::SetBreakpoint`의 `state`를 `stops_at: Fact<Option<NonZeroU32>>`로 바꿨다.
  - 조립은 F9의 모델 일을 한다(`Documents::toggle_breakpoint`를 그 줄의 행에. 지금 상태가 `on`과 같으면 바꾸지 않음). 그다음 중단점 목록과 같은 답(`Documents::shown_breakpoints`)으로 짓는다.
  - `Here`는 그 줄, `Moved`는 옮겨진 줄, 지움은 `null`이다.
  - 판정이 정하지 않은 둘은 7절을 따랐다. 걸 수 없는 줄(계획 밖, 정리 줄 같은 것)과 위치 잃음은 `{"unavailable": 목록의 낱말}`이다. 엔진의 확인을 기다림은 `{"unknown": "중단점 확인 대기[ · 이유]"}`다.
- **G7. 받음.** 코드 변경은 없다(앞 회차 그대로).
- **G8. 고침.**
  - `set_breakpoint`와 `replay_plan`의 가용성을 경로 검사 뒤에 판단한다(`argument_state`). 문맥은 그 파일의 열린 문서의 탭과 그 탭의 하위 보기를 활성으로 친 것이다(`document_context`).
  - 판단은 F9(`shell.debug.breakpoint`)와 디버그 키 계속(`shell.debug.continue`)의 명령 판단 그대로다(`register::availability`, `command_availability_in`).
  - 앞의 「분석이 있음」 판단은 지웠다. `replay_plan`의 열린 뒤 거부는 지금처럼 그 알림의 글이다.
- 문서: `hbs_control_mcp.md`(상태 줄, 3.1의 `get_record`·`list_packs`·`list_profiles`·`list_benches`, 3.3의 `set_breakpoint`·`replay_plan`, 3.4의 `bench_preflight`, 9절의 시험), `hbs_wire.md`, `hbs_workspace.md`, `hbs_view_bench.md`(새 절), `hbstudio.md`.

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 `not_given`이 없어짐 | 미충족 | `get_record`, `list_packs` 둘이 남았다(`assembly_operate_look.rs`). 범위 밖 뷰의 글 때문이다(G1, G4) |
| 2 G1~G6 조작마다 앱 시험 | 일부(G2, G3, G5, G6) | `aic_f::pickers::the_pickers_files_are_read_as_the_engine_reads_them`(G2, G3), `aic_f::bench::a_preflights_problems_are_the_panels_warned_rows`(G5), `aic_f::breakpoints::a_breakpoint_stops_where_the_list_says`(G6). G1·G4는 조립이 짓지 않아 시험이 없다. 사실 타입은 `hbs_wire` 시험이 본다 |
| 3 G8의 사례 | 충족 | `aic_f::breakpoints::breakpoints_and_replays_are_judged_as_their_keys`: 단계 보기의 welcome 탭에서 `set_breakpoint`와 F9가 같은 이유이고, 디버그가 아닌 실행이 도는 동안 `replay_plan`과 디버그 키 계속이 같은 이유다 |
| 4 계약·사실 타입·손 기준이 같은 말 | 충족 | 계약 59의 3절, `hbs_wire::operate::facts`, `look.operate`의 도구 설명(`list_packs`) |
| 5 핵심 gate, 변이 | 충족 | 아래 |

### 새 시험과 각 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `aic_f::pickers::the_pickers_files_are_read_as_the_engine_reads_them` | 부모를 빼거나 차례가 다름, 사슬을 읽지 못한 프로필을 부모 없음으로 실음, 읽기의 것이 아닌 이유, 지어낸 장비 타입, 주소를 실음 |
| `aic_f::bench::a_preflights_problems_are_the_panels_warned_rows` | 엔진의 답 전에 끝나는 카드, 패널이 경고하지 않는 행을 문제로 실음, 패널의 것이 아닌 글, 다른 답의 문제 |
| `aic_f::breakpoints::a_breakpoint_stops_where_the_list_says` | F9의 모델 일을 거치지 않은 중단점, 목록과 다른 `stops_at`, 두 번째 `on`이 지움, 지움을 줄로 답함 |
| `aic_f::breakpoints::breakpoints_and_replays_are_judged_as_their_keys` | 명령의 탭 문맥 없이 판단한 조작(다른 이유) |
| `hbs_view_bench` `rows::tests::the_observed_rows_are_the_trees_rows_with_their_kind_and_subject` | 트리의 행을 빠뜨림, 다른 행의 갈래나 이름, 트리와 다른 글이나 아이콘 |
| `hbs_wire` `facts::the_facts_of_every_operation_are_the_columns_members_in_order`(고침) | `stops_at` 셋(줄, `null`, `{"unknown"}`)의 꼴, 증거의 짝 글, `levels`·`type`이 남음 |

앞 회차의 시험 17개는 그대로 지난다(`aic_f` 21개 모두 통과).

## 설계 결정과 이유

- **G5의 행.** 패널 트리의 행을 짓는 그 함수(`Rows::prepare`)를 공개 함수가 부르게 했다. 같은 행에서 고르기 위해서다. 행의 갈래와 이름은 짓는 자리에서 함께 적는다. 행 id의 글을 풀지 않는다(id의 꼴은 계약이 아니다).
  - 패널 행에는 증거 행이 없다(증거는 연결 검토에만 있다). 그래서 `kind`는 판정의 `evidence`가 아니라 `connection`, `device`, `channel`이다. 지금의 패널에서는 장비 행이 늘 `Info`라, 문제가 되는 것은 통로 행뿐이다.
- **G5의 새 답.** 누르기 전에 스테이션이 지닌 사전 점검(`Arc`)과 다른 답만 받는다. 앞 사전 점검을 이번 결과로 말하지 않기 위해서다.
- **G6의 `unavailable`·`unknown`.** 판정은 줄과 `null`만 정했다. 그런데 걸 수 없는 줄과 확인 대기는 「지움」도 「그 줄」도 아니다. 그래서 목록이 보이는 그 낱말로 7절의 꼴(`{"unavailable"}`, `{"unknown"}`)을 썼다. 확인을 요청한다.
- **G8의 자리.** F9와 디버그 키의 판단은 탭의 것이라 파일의 문서가 필요하다. 그래서 4.4의 경로를 본 뒤(`argument_state`) 그 문서의 탭 문맥으로 명령의 판단 함수를 부른다. 탭이 없으면(문서가 열려 있지 않음) 명령이 그 상태에서 보이는 이유다.
- **G2의 이유 글.** 사슬 읽기는 한도의 세부를 그 읽기의 언어로 짓는다. 그래서 짝의 각 언어는 그 언어로 읽은 글이다(실패한 파일만 다시 읽는다).

## gate 출력

```
[gate] Paths: 45 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 841 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3286 files (3274 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files [hbs_assist, hbs_runs, hbs_view_bench, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_control_mcp, hbs_assist, hbstudio]; readers of changed files [hbs_assist (fixtures/s10/control/look.operate), hbs_control_mcp (fixtures/s10/control/look.operate), hbs_view_conversation (fixtures/s10/control/look.operate), hbs_wire (fixtures/s10/control/look.operate), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2266 file(s) from 62 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 660 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 b9b9b768의 트리로 돌았다(작업 트리 깨끗함).

## 계약과 다른 점, 남은 것

- **G1·G4는 계약과 사실 타입만 바뀌었다.** 조립은 범위 밖 뷰의 글이 없어 짓지 못한다. 위 「fix.md의 번호마다 한 일」과 같다.
- **`bench_preflight`의 `kind`.** 판정의 `evidence`는 패널에 행이 없어 나오지 않는다. 패널 행의 갈래 그대로 `connection`·`device`·`channel`이다.
- **`stops_at`의 `unavailable`·`unknown`.** 위 설계 결정. 판정이 정하지 않은 자리다.
- **새 낱말은 없다.** 문서 꾸러미에 넘길 것은 앞 보고와 같다.

## 의존성과 lock 변경

없음. `hbs_workspace`는 이미 `hbs_files`, `hbs_bench`에 의존한다.

## 리드에게 요청

1. **범위 둘.** G1과 G4를 판정대로 지으려면 뷰의 글을 공개해야 한다.
   - G1: `crates/hbs_view_results/src/**`의 `words::evidence`와 그 아래 함수들. 공개하거나, 같은 글을 짓는 공개 함수로 나눈다.
   - G4: `crates/hbs_view_packs/src/**`의 `state()`와 `problems::label`.
   - 그 계약 문서도 함께다.
   - 범위에 더해 줄지, 다른 판정을 줄지 정해 달라. G1의 테스트 id(`hbs_record`의 `test_ids` 공개)는 증거와 함께 한다.
2. **`stops_at`의 두 꼴.** 걸 수 없는 줄의 `{"unavailable": 낱말}`과 확인 대기의 `{"unknown": "중단점 확인 대기"}`를 받을지.
3. **`bench_preflight`의 `kind`.** 패널 행의 갈래(`connection`, `device`, `channel`)를 받을지. 판정의 `evidence`는 패널에 행이 없다.

REPORT AIC-F b9b9b768c4c21e3e9d7013e47d9d955a2ff9db86 gate=FAIL

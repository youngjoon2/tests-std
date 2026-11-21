# S2-RF-N 보고
- rev: 14 | package: S2-RF-N | status: done
- branch: pkg/S2-RF-N | commit: e6c5525ebe266c47cd95f8c47ee001a312054bf5 | gate: PASS

## 변경 요약

### r3 구조와 시험

- 커밋: `e6c5525ebe266c47cd95f8c47ee001a312054bf5`(핵심 gate PASS)
- 이 행의 몫: `brief.md` 목표의 arch-1(계약의 문제 14), arch-8, tests-4, tests-5, private-1

**arch-1(계약의 문제 14): 원문 항목을 나누는 `hbs_wire` 표면**
- `hbs_wire::device`에 호스트 쪽 표면 셋을 더했다:
  - `event_from_wire(params) -> Result<ReceivedEvent, WireError>`
  - `ReceivedEvent { subscription, seq, items: Vec<ReceivedItem>, through, unknown_fields }`
  - `ReceivedItem { item: EventItem, text: RawJson, unknown_fields: Vec<String> }`
- 규칙과 오류는 `Event`의 `Body::decode`와 같다. 항목마다 두 가지를 더 준다:
  - 받은 메시지에 선 그대로의 글. 원소 앞뒤의 공백만 빼고, 안의 공백과 이스케이프는 받은 그대로다.
  - 그 항목 안의 모르는 멤버.
- 모르는 멤버가 어느 쪽 것인지는 경로의 글이 아니라 읽기가 그 멤버를 찾은 자리로 가른다.
  - 구현은 `src/json.rs`의 `Fields::apart`와 `Fields::adopt`, 그리고 `src/bodies.rs`의 `read_event`다.
  - 두 읽기가 `read_event` 하나를 쓴다. `Event::decode`의 답은 그대로다.
- `hbs_cli/src/intake.rs`는 이제 이 함수로 읽는다. 다음이 없어져 그 파일에 전송 필드 이름이 없다:
  - 상수 `ITEMS`
  - `raw_items`, `elements`
  - `hbs_rpc::object_fields`의 쓰임
- 시험: 새 모듈 `hbs_wire/tests/received_events/`의 넷. intake의 배열 나누기 시험은 여기로 옮겼다.
- 문서:
  - `hbs_wire.md`: 머리, 2절 표면(`S2-RF-N` 표시), 10절의 13, 새 23절
  - `hbs_cli.md`: 21.3절의 1·4·5, 21.9절의 2와 시험 목록, 새 21.12절

**arch-8: `kind.rs` `message()`의 `WindowNotAttached` 갈래**
- 이름 없는 둘째 글을 지웠다. 표에 종류가 더해지면 글을 받도록 match는 완전한 꼴로 남겼다.
- 그 갈래는 `unreachable!`이고, 까닭을 코드에 적었다:
  - 그 종류의 글은 윗줄을 이름 짓고 `window_not_attached`가 짓는다.
  - 해석기는 그 종류를 `Finding::NotAttached`로만 만든다. 그래서 그 갈래는 깨진 내부 불변식이다(ER-5).
- 시험: 단위 시험 `window_not_attached_has_no_sentence_without_the_line_above`(`should_panic`). 표 시험은 그 종류를 `window_not_attached`로 짓는다.

**tests-4: tolerance 속성의 약한 단언**
- `the_rules`를 더했다. `hbs_schema.md` 4.7절의 규칙을 그 차례(t를 구하는 1~3, 0보다 작음 4, 두 끝 5)로 밟고, 처음 서지 않는 규칙의 거절을 준다.
- `the_ends_are_ordered_around_the_centre_in_its_unit`:
  - `Err(_) => {}`는 그 거절이 규칙의 거절과 같을 때만 받는다.
  - 결과가 있으면 규칙도 결과가 있어야 한다.
- `the_distance_to_each_end_is_the_tolerance`: 이른 `return Ok(())` 대신 거절을 규칙과 견준다.
- 규칙이 4.7절 표의 행 열에 맞는지는 고정 시험 `the_rules_of_the_contract_give_the_refusals_of_its_table`이 본다.

**tests-5: 걸린 시간에 기대지 않는 중단 길 시험(TS-14)**
- `tests/streams/aborted`와 `tests/streams/lost`의 1.5 s `sim_reply` 프로세스 시험 둘을 지웠다.
- 그 갈래는 단위 시험 `session::aborted::an_outstanding_exchange_that_is_not_answered_stops_the_safing`이 본다:
  - 재생 상대가 인사하고 `main`, `ign`을 연 뒤 `uart`의 열기를 붙잡는다.
  - 앞의 걸음은 닿지 않는 30 s 한도 아래에서 돈다.
  - 붙잡힌 교환만 0 한도 아래에서 기다린다. 0 한도는 볼 때 이미 지나 있다. 한도는 시험 전용 `#[cfg(test)] Link::limit_replies`로 바꾼다.
  - 그래서 그 멈춤만 한도에 닿고, 어느 걸음도 실제 시간을 기다리지 않는다.
  - 기대: 일지에 `device.safe`가 없고, `err`에 멈춤 줄, 저장한 안전 계획의 차례(`ign`, `main`)로 `알 수 없음`, 마지막에 저장 오류가 있다.
- 지운 `lost` 멈춤 시험만 잡던 변이는 이제 사건이 잡는다(받은 메시지가 남긴 걸린 교환을 중단 길에 넘기지 않음).
  - `lost`의 답이 오는 시험에서 상대가 빈 구독 메시지 뒤에 `u1`의 첫 메시지를 보내고, 그 credit을 받은 뒤에야 `rpc:16`에 답한다.

**private-1**
- `hbs_files/tests/places`에서 실제 known folder를 보는 단언은 모두 고정 메시지이고 값을 찍지 않는다. `assert_ne!`와 `assert_eq!`를 없애고 검사는 `assert_form` 하나에 모았다.
- 새 시험 `a_failed_check_of_the_app_folders_prints_no_path`:
  - 검사마다 그것을 깨는 지어낸 폴더(`C:\EXAMPLE0001\...`)로 돌린다.
  - `catch_unwind`로 받은 글이 그 고정 글뿐이고 경로를 담지 않는지 본다.

**계획과 달라진 곳과 이유**
- tests-5: 한도를 넉넉히 늘리는 대신 단위 시험과 사건 시험으로 바꿨다.
  - `sim_reply` 하나가 띄우기와 모든 교환에 함께 걸린다. 그래서 프로세스 시험에서는 그 멈춤만 한도에 닿게 할 수 없다.
  - 넉넉한 한도는 기다림만 늘린다.
  - 1단계 멈춤 시험(`tests/scenarios/peer.rs`)은 그대로다.
- arch-8: 완전한 match라 갈래를 지울 수 없어 `unreachable!`로 두었다(지시가 허용한 "까닭이 코드에 보이게").
  - 타입으로 막으려면 해석기 전체에 갈래 28개의 다른 열거를 들여야 한다.
- arch-1은 계약 29b를 넓히는 가장 작은 계약 변경이다(함수 하나, 구조체 둘, `hbs_wire.md` 23절).
  - 공개 열거는 넓히지 않았다.
  - 새 기록·전송 키, `tools\policy` 변경, 기준 파일 변경은 없다.
- 동작이 바뀐 곳은 하나다(arch-1).
  - 행 r2의 판은 `items` 곁에 `items.0.x`라는 이름의 멤버가 있는 메시지를 항목의 모르는 멤버로 보고, 그 워터마크를 믿었다.
  - 지금은 메시지 수준의 모르는 멤버다(`hbs_cli.md` 21.12절의 1).

## 수용 기준별 근거

1. 목표마다 그 동작이 깨지면 실패하는 시험. 넣어 본 변이는 모두 잡혔고 되돌렸다. 되돌린 파일은 mtime을 새로 해 다시 빌드했다.

| 목표 | 넣은 변이 | 잡은 시험 |
|---|---|---|
| arch-1 | 모르는 멤버를 경로 머리로 가름 | `received_events::an_unknown_member_is_an_item_s_or_the_message_s_by_where_it_stands`(메시지의 `items.1.note`가 둘째 항목의 것이 됨) |
| arch-1 | 항목의 글로 배열 전체를 줌 | `received_events`의 시험 셋 |
| arch-8 | `message()`에 둘째 글을 되살림 | `kind::tests::window_not_attached_has_no_sentence_without_the_line_above` |
| tests-4 | `bounds`가 scale 7인 허용 오차에 거짓 `Overflow` | 고친 두 속성(옛 판은 절대 허용 오차의 그 거절을 통과시켰다). 20000 사례로 한 번 통과 |
| tests-5 | `Drive::stop`이 걸린 교환을 버림 | `streams::lost::the_outstanding_answer_…`(일지에 credit보다 먼저 `device.safe`) |
| tests-5 | 멈춤 뒤에도 안전화를 이어 감 | `session::aborted::an_outstanding_exchange_…` |
| tests-5 | 멈춤 줄을 쓰지 않음 | 같은 시험 |
| tests-5 | 끝 상태를 연 차례로 말함 | 같은 시험 |
| private-1 | `assert_ne!`로 되돌림 | `places::a_failed_check_of_the_app_folders_prints_no_path` |

2. 핵심 gate PASS(아래).

## 설계 결정과 이유
- 항목과 그 글을 한 원소(`ReceivedItem`)에 두었다. 나란한 두 목록이면 길이가 어긋날 수 있다. 그래서 받기의 "글 수가 항목 수와 다르면 알아듣지 못함" 갈래가 없어졌다.
- 항목의 모르는 멤버 경로는 `params`에서의 경로다(`Received::unknown_fields`의 관례).
- `Event`는 `adopt`로 항목의 모르는 멤버를 다시 본문의 것으로 받는다. 그래서 그 답(글의 차례)이 그대로다.
- tests-4의 규칙 함수는 비율에서 계약 글대로 "중심의 크기 × 비율"을 쓴다. 범위 안의 수에서는 구현과 오류가 같다.
- 0 한도의 줄은 `0 ms 안에 답이 없다`다.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
위 두 줄 앞의 요약부 원문:
```
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_schema, hbs_script, hbs_wire]; crate entries [hbs_simhost, hbs_run_store, hbs_sim, hbs_catalog, hbs_bench]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1687 file(s) from 44 dep-info file(s); none under legacy/, every .rs file scanned; 481 compile-time read(s) of files outside their crate, each named in its source
```

## 계약과 다른 점, 남은 것
- `hbs_wire.md` 23절과 `hbs_cli.md` 21.12절은 이 행의 읽기다. 주도 세션의 확인을 받는다.
- 걸린 교환이 한도를 넘는 갈래를 `run`으로 보는 2단계 프로세스 시험은 이제 없다.
  - 그 코드(`Host::abort`의 `Answer::Elapsed`)는 단위 시험이 본다.
  - `run`의 한도 길은 1단계 멈춤 시험이 본다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. `hbs_wire`의 새 표면(`hbs_wire.md` 23절)을 계약 29b의 넓힘으로 받아들일지 정해 달라. 그리고 S2-END inventory 4절에서 계약의 문제 14를 닫아 달라.
2. `hbs_script` `message()`에 `unreachable!` 갈래가 남는다. 해석기가 그 종류를 다른 길로 만들면 편집기의 분석이 panic한다. 그런 길은 지금 없고, 생기면 말뭉치 시험이 잡는다. 이대로 받아들일지 확인해 달라.
3. tests-5를 시험 전용 `Link::limit_replies`를 쓰는 단위 시험으로 닫은 것을 확인해 달라. TS-14가 허용하는 넉넉한 기한의 2단계 프로세스 멈춤 시험을 하나 두기를 원하면 정해 달라. 그 시험은 제품 한도 10 s를 기다리게 된다.

---

바뀐 파일(worktree `D:\hbstudio-wt\n2`):
- `crates\hbs_wire\src\json.rs`, `bodies.rs`, `device.rs`
- `crates\hbs_wire\tests\hbs_wire.rs`, `crates\hbs_wire\tests\received_events\mod.rs`
- `crates\hbs_cli\src\intake.rs`, `link.rs`, `session.rs`
- `crates\hbs_cli\tests\streams\aborted.rs`, `lost.rs`
- `crates\hbs_script\src\kind.rs`
- `crates\hbs_schema\tests\tolerance\mod.rs`
- `crates\hbs_files\tests\places\mod.rs`
- `docs\interfaces\hbs_wire.md`, `docs\interfaces\hbs_cli.md`

gate 로그 전체: `D:\hbstudio-wt\n2\target\mut\gate-r3.log`

## 덧붙임: 행 r1의 보고(원문, 주도 세션이 붙임)

S2-RF-N 행 r1(안전) 완료. 커밋 da0a7846f57fcf6bc90b389a7ec86d2f6e3624e7(pkg/S2-RF-N, base d1965d5 위). 그 커밋에서 핵심 gate PASS. 작업 트리 깨끗함.

report.md는 쓰지 못했다. D:\hbstudio-wt\coord\packages\S2-RF-N\report.md 쓰기를 하네스가 막았다("Subagents should return findings as text"). 지시대로 같은 내용을 아래에 넣는다. 주도 세션이 그 파일에 옮기면 된다.

=== report.md 내용 시작 ===
# S2-RF-N 보고
- rev: 14 | package: S2-RF-N | status: done
- branch: pkg/S2-RF-N | commit: da0a7846f57fcf6bc90b389a7ec86d2f6e3624e7 | gate: PASS

## 변경 요약

### r1 안전

- 커밋: `da0a7846f57fcf6bc90b389a7ec86d2f6e3624e7`(base `d1965d5` 위의 첫 커밋). 그 커밋에서 핵심 gate PASS.
- 한 일
  - **safety-1(구간 없는 이미지).**
    - 가드(`hbs_engine/src/guard.rs` `regions`): `Present` 사실에 구간이 0개면 `image_unavailable`, 원인 `no_segments`로 거부한다. 사실을 찾은 뒤, 구간을 돌기 전, 신원 읽기 전이다.
    - 영역이 없는 역할에서도 같다. 주소와 구간은 `outside_region`, 빈 이미지는 `no_segments`다.
    - 사전 점검(`hbs_plan/src/preflight.rs` `image_fact`): 구간 0개는 `ImageNoSegments`(`image-no-segments`)다. `all`의 공허한 참으로 지나가지 않는다.
    - 기록 철자: `ImageCause::NoSegments` = `no_segments`(`hbs_record/src/event.rs`). 철자 표 시험, `hbs_wire` 기준 꼴 한 행, 생성기에 넣었다.
    - 문서: `hbs_engine.md` 16.11의 5와 거부의 기록, `hbs_plan.md` 6.2·6.3, `hbs_record.md` 2절과 철자 표.
  - **safety-2(빈 신원 조건, 해제 중 불일치).**
    - (a) 신원을 읽는 호출의 규칙을 `hbs_plan::needs_identity` 하나로 두었다. 동작이 그 역할에 `destructive`이거나, 안전 동작이 아닌 쌍의 동작이면서 그 역할의 안전 동작(범위 끝의 해제가 가드로 부르는 것)이 `destructive`인 경우다.
      - 엔진의 맞춤(조건의 묶음), `roles_to_open`(신원 조건의 역할 열기), 사전 점검이 이 함수를 같이 쓴다.
      - 그래서 줄에 `destructive`가 없고 해제만 `destructive`인 계획도 조건을 묶고 그 역할을 연다.
    - (b) `guard::identity`가 선언한 조건의 수를 받는다. 선언이 없거나, 묶인 수가 다르거나, 읽은 수가 다르면 `Identity::Unbound`이고 확인이 아니다.
      - 빈 목록의 `zip`을 확인으로 읽던 fail-open을 막았다.
      - 엔진은 그것을 그 동작의 역할의 `ContextMismatch`로 답하고 아무것도 보내지 않는다. (a) 뒤로는 실행이 이 갈래에 닿지 않는다.
    - (c) `walk.rs` `release_step`이 `Released { On, Over, Mismatch }`를 돌려준다. 해제 앞의 신원 불일치는 줄의 불일치처럼 실행을 멈춘다(고장 줄, 열린 범위 `stopped_on_error`, 끝 안전화). 확인 불가는 그대로 정리 실패이고 다음 해제가 이어진다.
    - 문서: `hbs_engine.md` 16.9, 16.11의 7, 새 16.34.
  - **e2e-1(`[identify]` 조건의 사전 점검).**
    - 묶는 규칙을 `hbs_plan::identity_check` 하나로 옮겼다(새 파일 `hbs_plan/src/identity.rs`). 엔진의 `fit::bind_identity`는 그 함수를 부르고, 시험을 `value::resolve_test`로 엔진의 꼴로 옮기기만 한다. 엔진 쪽 두 번째 구현은 지웠다.
    - 사전 점검은 신원을 읽는 호출이 있을 때 조건마다 그 함수로 묶는다. 묶이지 않으면 `IdentifyUnbound`(`identify-unbound`)다.
      - `subject`는 `identify.check[<n>]`(1부터)이고 원천은 없다.
      - 두 대상 모두에 서고, 대상의 거절 뒤, 이미지의 거절 앞에 온다.
    - `hbs_plan::identity_refusals(계획, 레지스트리, 프로필)`이 같은 거절을 계획 하나에 준다.
    - `hbs check`와 `hbs plan`은 적재 뒤 그 줄(`hbs: [사전 점검] identify-unbound: identify.check[1]`)을 쓰고 `Findings`로 센다. `hbs plan`은 계획 글도 그대로 쓴다.
    - `hbs run`은 사전 점검에서 종료 2와 `refused` 줄로 멈추고 시뮬레이터를 띄우지 않는다.
    - 문서: `hbs_plan.md` 2절 표면, 6.2, 6.3, 새 6.4, `hbs_engine.md` 16.11의 "조건의 묶음", `hbs_cli.md` 8.4, 20.5의 2와 4, 20.6의 3, 20.7의 11.
  - **e2e-4(엔진이 부르는 멤버만).**
    - 사전 점검이 요구하는 쌍둥이 항목에서 `confirmed_by`를 뺐다.
    - `[identify]`의 읽기는 신원을 읽는 호출이 있고 조건이 묶일 때만 요구한다.
    - 해제가 안전 동작 앞에 읽는 그 동작의 `requires_fresh`(줄이 보유를 잡는 역할의 것)를 더했다. 엔진이 실제로 부르는 멤버이므로 "한 규칙"을 맞추려고 넣었다. std 팩에는 그런 안전 동작이 없어 지금은 닿지 않는다.
    - `hbs_plan.md` 6.2와 `hbs_engine.md` 16.29 표의 "그 밖" 행이 같은 규칙을 말한다.
  - **safety-3(중단 길의 credit 거절).**
    - `hbs_cli/src/session.rs`의 `aborted` 모듈에 `a_credit_refused_on_the_abort_path_sends_nothing_more`를 더했다.
    - 짜임: 재생 상대가 인사와 `main`, `ign`의 열기 뒤 끝난다. 시험은 연결의 끝 신호(사건)를 기다린 뒤 credit을 지닌 `Stop`으로 `Host::abort`를 부른다.
    - 단언:
      - 일지는 인사와 열기 둘뿐이다(안전화·닫기·`shutdown` 없음).
      - `err`는 끝내기 줄 한 번, 저장한 안전 계획의 차례로 연 채널마다 `알 수 없음`, 그다음 실패의 두 줄이다.
    - `hbs_cli.md` 21.3 중단 길의 4에 그 시험과 남은 갈래를 적었다.
- 시험과 변이. 시험 대상 코드를 하나씩 고쳐 돌리고 되돌렸다. 변이 도구와 기록은 worktree의 `target\r1tools\`에 있다.

  | 변이 | 잡은 시험 |
  |---|---|
  | M1 가드의 구간 0개 거부를 지움 | `hbs_engine` `stage_two::guard::an_image_without_a_segment_is_refused_whatever_the_regions` |
  | M2 사전 점검의 구간 0개 갈래를 지움(`all`만 남김) | `hbs_plan` `preflight::an_image_without_a_segment_does_not_pass_the_region_check` |
  | M3 `needs_identity`가 해제를 보지 않음 | `stage_two::guard::a_destructive_release_reads_the_identity_first`, `an_identity_mismatch_before_a_release_stops_the_run` |
  | M4 `guard::identity`의 수 점검을 지움 | 단위 시험 `guard::tests::an_identity_over_conditions_not_bound_or_not_read_is_not_verified` |
  | M5 해제의 `Progress::Mismatch`를 버림 | `an_identity_mismatch_before_a_release_stops_the_run` |
  | M6 `preflight`가 신원 거절을 부르지 않음 | `preflight::every_identify_condition_binds_when_a_call_needs_the_identity`, `hbs_cli` `headers::refusals::an_identify_condition_that_does_not_bind_refuses_the_run_before_the_simulator` |
  | M7 `check`가 신원 거절을 쓰지 않음 | `hbs_cli` `check::calls::an_identify_condition_that_does_not_bind_is_shown_and_counted` |
  | M8 `confirmed_by`를 다시 요구 | `preflight::preflight_needs_the_entries_of_what_the_engine_calls_and_no_other` |
  | M9 신원 읽기를 호출과 상관없이 요구 | 같은 시험 |
  | M10 해제의 `requires_fresh`를 보지 않음 | 같은 시험 |
  | M11 중단 길의 credit 거절 뒤 `going = false`를 지움 | `session::aborted::a_credit_refused_on_the_abort_path_sends_nothing_more` |
  | M12 묶음이 읽기의 등급을 보지 않음(`main.trip == ocp`가 묶임) | `every_identify_condition_binds_when_a_call_needs_the_identity` |
  | M13 묶음이 선언되지 않은 매개변수를 다른 매개변수로 받음 | 같은 시험 |
  | M14 조건의 자리를 0부터 셈 | 같은 시험 |

  그 밖의 새 시험:
  - `hbs_engine` `stage_two::guard::the_engine_binds_the_identity_by_the_rule_preflight_holds`: 묶이지 않는 조건 셋과 묶이는 조건 하나에서 `identity_refusals`와 `Engine::new`가 같은 답을 낸다. 엔진이 다른 규칙으로 묶는 변이를 잡는다.
  - 철자 표 시험: `hbs_plan` `selection::every_preflight_kind_has_its_spelling`, `hbs_record` `record_answers::the_tables_row_j0_added_are_closed`, `hbs_cli` `load_text::tests::the_refusals_of_preflight_have_the_words_of_20_9`.
  - `hbs_wire` `record_answers`의 기준 꼴 한 행(`no_segments`)과 생성기의 원인 목록.
- 계획과 달라진 곳과 이유
  - **safety-1의 거절 낱말.** 기존 낱말로는 정직하게 적을 수 없어 새 철자 둘(`no_segments`, `image-no-segments`)을 더했다.
    - `outside_region`은 항목 없이 쓰지 않는다(`hbs_wire`의 `Unencodable`).
    - `unreadable`과 `image-unreadable`은 읽은 파일을 읽지 못했다고 말하게 된다.
    - `hbs_files::image_segments`는 그대로 두었다. 구간 0개는 그 파일의 사실이다.
  - **safety-2의 fail-closed 갈래(`Identity::Unbound`).** 맞춤을 넓힌 뒤로 실행이 닿지 않으므로 단위 시험으로만 본다. 닿으면 내부 결함(`ContextMismatch`, 종료 4)이다. 확인 불가의 원인 낱말 가운데 "묶이지 않음"에 맞는 것이 없어서 새 낱말은 만들지 않았다.
  - **e2e-1의 `check`·`plan`.** 지은 계획에 `identity_refusals`만 묻는다. 쌍둥이와 이미지의 사전 점검은 대상과 이미지 사실이 있어야 하므로 `run`의 것이다. 거절 줄은 20.9의 사전 점검 꼴 그대로이고 종료는 `Findings`(1)다. 다른 문서가 "20.5절의 4"를 인용하므로 항목 번호를 바꾸지 않고 2와 4에 글을 더했다.
  - **e2e-1에서 묶음을 계획기로 옮기며 달라진 것.**
    - 값은 계획기의 글자 값 규칙(`value::literal`)으로 묶인다. 그래서 글 필드에 `'…'`도 받는다.
    - 같은 매개변수를 두 번 쓴 조건은 묶이지 않는다. 앞에는 둘 다 넣어 전송에서 `Unencodable`이 될 자리였다.
    - `s2_flash`의 조건과 그 기록 줄은 그대로다.
  - **safety-3의 남은 갈래.** 중단 길 4 가운데 사건으로 닿는 것은 중단 길이 시작할 때의 credit 거절뿐이다.
    - 걸린 교환을 기다리는 동안의 credit 거절(`Host::settled`의 `Answer::Lost`): 연결이 끝난 때에는 그 교환의 끝과 같은 줄을 낸다. 그 변이는 같은 동작이라 살아남는다.
    - 살아 있는 연결에서 `Flow` 차선이 찬 경우와 `unanswered`의 센 줄(검토의 변이 (2)(3)): 사건으로 만들 수 없어 시험을 더하지 않았다(계약의 문제 11, 3단계 안전 관문 목록).
- 주도 세션에 넘길 요청
  1. 새 철자 셋의 수락: 기록 `ImageCause::NoSegments` = `no_segments`, 사전 점검 `ImageNoSegments` = `image-no-segments`, `IdentifyUnbound` = `identify-unbound`.
     - `subject` `identify.check[<n>]`는 `hbs_bench`가 프로필의 자리를 적는 `element_of`와 같은 꼴이다.
     - 새 기록·전송 키는 없다(값의 철자만). `tools\policy`는 고치지 않았다.
  2. 공개 열거.
     - `PreflightKind`는 `#[non_exhaustive]`다.
     - `hbs_record::ImageCause`는 `#[non_exhaustive]`가 아닌데 갈래 하나를 더했다. 저장소 안에서 그것을 남김없이 가르는 곳은 `hbs_record`의 철자 표뿐이고, G 크레이트는 둘 다 쓰지 않는다(grep). 전체 gate가 G 크레이트를 본다.
  3. `hbs_plan`의 새 공개 표면(`IdentityCheck`, `identity_check`, `needs_identity`, `identity_refusals`)과 `hbs_engine.md` 16.34, `hbs_plan.md` 6.4의 읽기 확인.

## 수용 기준별 근거
- 행 r1의 목표마다 그 동작이 깨지면 실패하는 시험이 있다(위 표). 변이 열넷이 모두 잡혔다. safety-1, safety-2, e2e-1은 시험과 변이가 다 있다.
- 핵심 gate PASS(아래).

## 설계 결정과 이유
- 위 "계획과 달라진 곳과 이유"와 `hbs_engine.md` 16.34의 표.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_plan, hbs_record, hbs_wire]; crate entries [hbs_simhost, hbs_run_store, hbs_sim, hbs_catalog, hbs_bench]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1372 file(s) from 38 dep-info file(s); none under legacy/, every .rs file scanned; 479 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 행 r1에서 남은 것: 위의 safety-3 남은 갈래.
- 그 밖의 목표(honesty-1, e2e-8, e2e-9, e2e-5, 계약의 문제 2·3·4·6, arch-1, arch-8, tests-4, tests-5, private-1)는 다음 행의 몫이다.

## 의존성과 lock 변경
- 없음.

## 리드에게 요청
- 위 "주도 세션에 넘길 요청" 1~3.
=== report.md 내용 끝 ===

바뀐 파일(모두 D:\hbstudio-wt\n2 아래):
- 새 파일: crates\hbs_plan\src\identity.rs
- hbs_plan 소스: lib.rs, preflight.rs
- hbs_engine 소스: guard.rs, fit.rs, walk.rs, engine.rs, value.rs
- hbs_record 소스: event.rs
- hbs_cli 소스: check.rs, session.rs, load_text.rs
- 시험: hbs_plan(preflight, selection), hbs_engine(stage_two\guard.rs), hbs_cli(check\calls.rs, headers\refusals.rs), hbs_record(record_answers), hbs_wire(record_answers, generated\stage_two.rs)
- 문서: docs\interfaces의 hbs_engine.md, hbs_plan.md, hbs_cli.md, hbs_record.md

## 덧붙임: 행 r2의 보고(원문, 주도 세션이 붙임)

Writing report.md in the coord folder was blocked (the harness refused the subagent's file write), so the content for D:\hbstudio-wt\coord\packages\S2-RF-N\report.md is below. The lead should save it there.

# S2-RF-N 보고
- rev: 14 | package: S2-RF-N | status: done (행 r2. 계약의 문제 6만 범위 밖이라 하지 않았다: 리드에게 요청 1)
- branch: pkg/S2-RF-N | commit: 268010b71b2b1c7e1b667c454567e2b41d8926ba | gate: PASS

## 변경 요약

### r2 정직성과 끝에서 끝

- **커밋.** `268010b71b2b1c7e1b667c454567e2b41d8926ba`. 부모는 행 r1의 `da0a7846f57fcf6bc90b389a7ec86d2f6e3624e7`이다.
  - 행 r1의 보고 글은 report.md에 없었다. 행 r1은 커밋과 그 메시지만 읽었다.
  - 커밋 메시지는 지시받은 글 그대로라 "링크한 팩 폴더"를 적고 있다. 그러나 그 항목(계약의 문제 6)은 하지 않았다(요청 1).

#### 한 일

**e2e-8(계약의 문제 20): 설계 14장의 실행**
- 실제 `hbs.exe`와 `hbs-sim.exe`로 `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs\`를 돌리면 종료 4였다. 메시지는 `기록이 아니다: 자리가 없는 줄(n 6)`이었다.
- 원인은 엔진 결함이다(`crates/hbs_engine/src/walk.rs`의 `first_step`).
  - 엔진은 파일 범위(`file_setup`, `file_teardown`)의 `enter`와 `leave`에 그 부분의 첫 노드의 단계를 그대로 주었다.
  - `boot.hbt`의 파일 `setup`은 `call power_up`으로 시작한다. 그래서 단계의 경로가 `file/setup/call:8`이었다.
  - 그러면 이어지는 `call`의 `enter`가 파일 범위의 경로 바로 안에 서지 않는다(`hbs_record.md` 14절의 42행). fold가 그 기록을 받지 않았다.
- 계약은 바꾸지 않았다. `hbs_record.md` 16.5절의 읽기 2가 이미 그 경로를 `file`, `setup` / `file`, `teardown`으로 적고 있다.
- 고친 것: `first_step`이 그 부분의 첫 줄과 그 부분의 경로로 단계를 짓는다. 파일 범위의 `enter`와 `leave`, 그 부분에 서는 해제 줄, `leave_all`이 모두 이것을 쓴다.
- 기준 기록은 그대로다. 기준 기록의 파일 `setup`은 모두 동작으로 시작한다.
- 고친 뒤 설계 14장의 실행은 종료 0이고 두 테스트가 통과한다.
- 시험
  - `crates/hbs_engine/tests/stage_two/scopes.rs`의 `a_file_part_that_begins_with_a_call_stands_at_the_path_of_the_part`: `setup`과 `teardown`이 모두 `call`로 시작하는 파일.
  - `crates/hbs_engine/tests/stage_two/scenarios.rs`의 `ex_boot_of_design_14_folds_and_both_tests_pass`: `runnable_ex_boot_ecu_a`를 쌍둥이 위에서 돌린다. 기록이 fold되고, 두 테스트가 통과하고, 끝 상태가 확인됨이고, 종료 코드가 Clean이고, `load`가 불렸다.
  - `crates/hbs_cli/tests/streams/example.rs`의 `the_boot_test_of_design_14_runs_with_exit_code_0`
    - 설계의 명령줄을 그대로 쓴다: 프로젝트 폴더에서 상대 경로, 실제 시뮬레이터.
    - 종료 0, 결과 줄 셋. `hbs:` 줄은 사용자 자리 줄 하나뿐이다.
    - 다시 읽은 기록을 타입으로 본다: 모든 줄이 `Source::Simulated`, 모든 시각이 `ClockName::Virtual`, `probe.load`가 `Issued(Done)`, fold가 Clean.

**honesty-1(계약의 문제 1): 파일 범위의 준비·정리 실패**
- `src/output.rs`의 결과 줄이 이제 `RunResult::files`와 `TestResult::file_setup_failed`를 읽는다.
  - 파일 `setup`이 실패해 돌지 않은 테스트의 줄은 `<판정>, 파일 준비 실패: <제목>`이다.
  - 준비나 정리가 잘못된 파일 범위마다 줄 하나가 온다: `[<단계>] 파일 <경로>: <낱말>`. 테스트 줄 뒤, 끝 상태 줄 앞이다. 낱말은 `파일 준비 실패`, `정리 실패`이고 그 차례다.
  - `<경로>`는 머리의 `test` 입력 가운데 그 다이제스트를 가진 첫 항목이다.
- 판정과 종료 코드는 그대로다.
- 문서: `hbs_cli.md` 6.2절, 7.1절(행 2a), 20.20절.
- 시험
  - `output::tests`의 둘: 낱말의 자리, 파일 줄의 경로 규칙과 차례, 같은 다이제스트의 프로필, 머리에 없는 다이제스트, 해제만 있는 범위.
  - `streams::example::a_file_scope_that_went_wrong_is_on_the_result_lines`(실제 시뮬레이터, 기대 줄은 손으로 썼다)
    - 파일 `teardown`의 `expect`가 실패하는 실행: 종료 0, 파일 줄에 `정리 실패`.
    - 파일 `setup`이 실패하는 실행: 종료 2, 테스트마다 `오류, 파일 준비 실패`, 파일 줄에 `파일 준비 실패`.
  - `tests/scenarios`의 `lines_of`도 같은 낱말을 따른다. 파일 범위가 잘못된 결과를 받으면 기대 줄을 손으로 쓰라는 메시지로 멈춘다.

**계약의 문제 4: 아무것도 고르지 않은 선택**
- 선택(`--test`, `--tag`)이 테스트가 있는 계획의 어느 테스트도 고르지 않으면, 시뮬레이터를 띄우기 전에 stderr에 한 줄을 쓴다: `hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다`.
- 거절이 아니다. 종료 3은 그대로다.
- 문서: `hbs_cli.md` 8.5절, 20.7절의 9.
- 시험: `text::tests`, `streams::example::a_selection_that_chooses_no_test_says_so`(실제 시뮬레이터, `--test "Boot banner"`).

**계약의 문제 3: 진단의 수의 낱말**
- `(오류 진단 <n>개, 위에 적었다)`를 `(문제 진단 <n>개, 위에 적었다)`로 바꾸었다. 낱말 하나만 바꾸었다.
- 자리: 8.2절의 `Decode`, 19.8절의 `fmt`.
- 그 글을 보던 시험(`text`, `loader_cases`, `tests/fmt/files`, `tests/load`)도 같이 바꾸었다.

**계약의 문제 2(N 쪽): 모르는 갈래의 글**
- 7.3절의 모르는 데이터: ` (이 버전이 모르는 값 <Debug>)`.
- 20.9절의 모르는 레지스트리 문제(`RegistryProblem`, `UnitProblem`): `hbs: 레지스트리 문제: 이 버전이 모르는 값 <Debug>`.
- 둘 다 `ux.md` 3절의 한 꼴이다.
- 모르는 갈래는 만들 수 없다. 그래서 아는 값으로 꼴을 보는 단위 시험 둘을 두었다(`diagnostic`, `load_text`).

**e2e-9: `run_input_digest`와 낡은 문서**
- `hbs_files::run_input_digest`를 없앴다. 제품 소비자가 없었고, 이 크레이트의 시험만 불렀다.
- 그것을 보던 시험
  - `tests/digests/`의 1단계 사례 다섯은 지우지 않았다. `run_inputs_digest`의 1단계 입력(프로필 파일 하나, `import`·`procedure`·`listed_dut` 없음)으로 옮겼고, 손 계산 값이 그대로 맞는다.
  - 근거: 29.3절에 따라 1단계 입력의 글은 1단계 글과 바이트로 같다. 없앤 함수가 지키던 것은 이 성질 하나다.
  - `tests/registry_digests/`의 1단계 시험은 두 함수를 견주던 단언을 빼고 값 단언만 남겼다.
- 문서를 맞추었다: `hbs_files.md` 2절, 6절, 11절, 29절 머리, 29.3절, 29.6절의 5, 29.7절의 6, 그리고 `hbs_cli.md` 20.19절의 13.
- `hbs_engine.md` 16.29절 표의 C7 문장 둘(그룹, 정격)을 지금의 동작으로 고쳤다. S2-N16b부터 제품 길의 열기(`reply::opened`)가 그룹과 정격을 준다.

**e2e-5(N 쪽 문서)**
- `hbs_cli.md` 20.4절의 "TOML 복호기에 주는 이름"과 20.17절의 4에 한계를 적었다: "2단계 명령줄은 벤치 파일을 복호하지 않는다".

**그 밖의 문서**
- `hbs_engine.md` 16.25절의 11에 파일 범위 단계의 경로를 적었다.

**넣어 본 변이(모두 잡혔다)**
- 엔진의 `first_step`을 첫 노드의 단계로 되돌림: 엔진 시험 둘과 boot 프로세스 시험이 실패했다(명령줄은 종료 4).
- 파일 범위의 줄을 버림: `a_file_scope_that_went_wrong…`이 실패했다.
- 파일 준비 실패의 낱말을 버림: `a_file_scope_that_went_wrong…`이 실패했다.
- 선택 줄을 쓰지 않음: `a_selection_that_chooses_no_test…`가 실패했다.

#### 계획과 달라진 곳과 이유
- **e2e-8에 엔진 수정이 들었다.** 설계가 말한 종료 0이 나지 않았고, 원인은 범위 안(`hbs_engine/src`)의 구현 결함이었다. 계약은 이미 맞는 경로를 적고 있어 계약을 다시 정할 일이 아니었다.
- **e2e-8 시험의 기록 검사를 바꾸었다.**
  - 처음에는 기록 줄의 JSON 키 글을 찾았는데, gate의 scans가 `hbs_wire` 밖의 전송 키라 거절했다(설계 11장 규칙 5).
  - 지금은 다시 읽은 기록을 타입으로 본다: `Event::source`, 머리의 `target`과 `clock`.
  - 줄마다의 시계는 값의 `Debug` 글에 든 `clock: X`와 `clock: Some(X)`를 본다. 그 꼴이 실제로 읽히는지는 virtual 시계를 센 수가 10을 넘는다는 단언으로 확인한다.
- **계약의 문제 6은 하지 않았다.** 범위 밖이다(요청 1).

#### 주도 세션에 넘길 요청
아래 "리드에게 요청" 1~4.

## 수용 기준별 근거
- **기준 1(목표마다 깨지면 실패하는 시험).**
  - e2e-8: 엔진 시험 둘과 프로세스 시험 하나.
  - honesty-1: 단위 시험 둘과 프로세스 시험 하나.
  - 계약의 문제 4: 단위 시험과 프로세스 시험.
  - 계약의 문제 2·3: 글의 단위 시험.
  - e2e-9와 e2e-5는 문서와 코드 지움이다. e2e-9의 옮긴 시험이 남은 함수를 본다.
- **기준 2(핵심 gate).** 아래 "gate 출력".

## 설계 결정과 이유
- **파일 범위의 줄의 꼴.** 끝 상태의 줄처럼 "대상, 쌍점, 낱말"이다.
  - 테스트의 줄(`<판정>: <제목>`)과 섞이지 않는다.
  - 정리 실패는 파일의 것이라, 같은 파일의 테스트들에 나누어 붙이지 않는다.
  - 파일 범위의 `setup_failed`도 이 줄에 든다. 파일 `setup` 안에서 포트를 잃으면 그 파일의 테스트가 기록에 없을 수 있기 때문이다.
- **경로를 찾지 못한 파일 줄.** 이 판이 쓰지 않은 기록이면 다이제스트 글을 쓴다. 기록이 그 파일을 부르는 이름이고, 이름을 지어내지 않는다.
- **선택 줄.** 선택의 값은 싣지 않는다. 머리의 `selection`이 쓴 그대로 싣고 있다.
- **모르는 레지스트리 문제의 줄.** 앞에 `레지스트리 문제: `를 둔다. 무엇의 값인지 말하지 않으면 그 줄이 무엇인지 알 수 없다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_wire]; crate entries [hbs_simhost, hbs_run_store, hbs_sim, hbs_catalog, hbs_bench]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1427 file(s) from 40 dep-info file(s); none under legacy/, every .rs file scanned; 479 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
(전체 로그: D:\hbstudio-wt\n2\target\r2gate2.log. 첫 gate 실행 D:\hbstudio-wt\n2\target\r2gate1.log는 위의 전송 키 scans로 FAIL이었고, 고친 뒤 다시 돌렸다.)

## 계약과 다른 점, 남은 것
- 계약의 문제 6(링크한 팩 폴더를 레지스트리 문제 줄로 남기기)은 남았다(요청 1).
- `hbs_cli.md` 20.20절의 읽기 1~9는 주도 세션의 확인을 기다린다.
- 새 기록·전송 키와 새 공개 열거 갈래는 없다. 공개 표면의 변경은 `hbs_files::run_input_digest`를 없앤 것 하나다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **계약의 문제 6은 범위를 넓혀야 한다.**
   - 링크한 팩 폴더를 문제 줄로 남기려면, 적재기가 그것을 옮길 갈래가 `hbs_catalog::PlaceProblem`에 있어야 한다. 지금은 없다(이 열거는 `#[non_exhaustive]`도 아니다).
   - 있는 갈래(`Unreadable`, `ManifestMissing`)로 실으면 거짓 글이다. 읽지 못한 것이 아니라 읽지 않은 것이기 때문이다.
   - 이 꾸러미의 범위에는 `crates/hbs_catalog/src`와 `hbs_catalog.md`가 없다. scope의 `crate hbs_catalog` 줄은 시험만 돌린다.
   - 필요한 것
     - `PlaceProblem`의 새 갈래(예: `Linked { place, folder }`)와 `hbs_catalog.md` 23절의 글.
     - `hbs_files`의 `DiscoveryProblem` 갈래와 그 사상(`hbs_files.md` 19절, 31절의 읽기 3).
     - `hbs_cli.md` 20.9절의 줄.
   - G 크레이트에 `PlaceProblem`을 match하는 곳은 grep으로 찾지 못했다.
   - 범위를 넓히거나 다른 꾸러미로 보내 주기 바란다.
2. **20.20절 읽기의 확인과 새 글의 수락**(brief: 새 글은 주도 세션이 수락할 때 본다).
   - 파일 줄의 꼴 `[<단계>] 파일 <경로>: <낱말>`.
   - 선택 줄 `hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다`.
   - 진단의 수의 `문제 진단`.
   - 모르는 값의 꼴과 레지스트리 문제의 머리 `레지스트리 문제: `.
3. **e2e-8의 엔진 수정**(`hbs_engine.md` 16.25절의 11에 적음).
   - 안전에는 닿지 않는다. 다만 엔진이 쓰는 기록의 꼴이 바뀐다: 파일 `setup`이나 `teardown`이 `call`로 시작하는 파일만이다. 기준 기록은 그대로다.
   - L-10 확인표의 설계 14장 행에 `streams::example::the_boot_test_of_design_14_runs_with_exit_code_0`를 묶을 수 있다(계약의 문제 20).
4. `hbs_engine.md` 16.28절의 요청 3에 "C7 동안 제품 길의 열기는 그룹을 비우므로"가 남아 있다. 이미 답한 질문의 옛 글이라 그대로 두었다.

**고친 파일**(모두 D:\hbstudio-wt\n2 아래):
- `crates/hbs_engine/src/walk.rs`
- `crates/hbs_engine/tests/stage_two/scopes.rs`, `scenarios.rs`
- `crates/hbs_cli/src/output.rs`, `run.rs`, `text.rs`, `diagnostic.rs`, `load_text.rs`, `loader_cases.rs`
- `crates/hbs_cli/tests/streams/example.rs`(새 파일), `streams/mod.rs`, `scenarios/mod.rs`, `fmt/files.rs`, `load/mod.rs`
- `crates/hbs_files/src/digests.rs`, `lib.rs`
- `crates/hbs_files/tests/digests/mod.rs`, `registry_digests/mod.rs`
- `docs/interfaces/hbs_cli.md`, `hbs_engine.md`, `hbs_files.md`

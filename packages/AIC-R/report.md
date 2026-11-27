# AIC-R 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-R | status: done
- branch: pkg/AIC-R | commit: b8f2ddd2a3731801c31d02c56aefcbc4e7f42db5 | gate: PASS

## 변경 요약

- **hbs_record.** `Header::started_by: Option<StartedByRecord>`를 더했다(`src/event.rs`).
  - 접기는 `RecordFold::new`(`src/streaming.rs`)에서 본다. 판 1~3의 머리에 멤버가 있으면 값과 상관없이 `FoldError::Misplaced { n: 0 }`이다(상수 `STARTED_BY_SINCE = 4`).
  - `RECORD_VERSION`은 4 그대로다. `started_by.rs`의 모듈 설명을 고쳤다.
- **hbs_wire.**
  - `control::Start::requested_by: Option<Known<StartedBy>>`를 더했다. 시작 몸의 맨 끝(`real_time` 뒤)이고, 디버그 시작의 안쪽 `start`도 같은 몸이다.
  - `control`이 `StartedBy`, `AgentName`, `AgentApproval`을 다시 내보낸다(`PersonReply`와 같은 꼴).
  - 머리의 `started_by`를 읽고 쓴다. 쓰는 자리는 `bench` 뒤, 줄의 `source` 앞이다.
  - 두 멤버는 한 읽기(`src/line_read/started_by.rs`)와 한 쓰기(`src/line_write/started_by.rs`)를 쓴다.
  - 모르는 `by`·`agent`·`approval`은 멤버의 JSON 글 그대로(`Unrecognized`)다. 받은 글은 다시 읽어 같은 `Unrecognized`일 때만 쓴다.
- **hbs_engine_client.** 코드 변경은 없다. `StartRequest`가 wire의 `Start`라서 필드가 함께 왔다. 문서만 고쳤다.
- **hbs_cli.**
  - 엔진 모드의 시작마다 실행 다리가 `requested_by`를 지닌다(`RunBridge::with_started_by`, `src/engine_control.rs`).
  - 머리를 짓는 자리(`src/run.rs`, 시뮬레이션과 벤치 실행이 같은 곳)에서 디버그 플래그를 적는 것과 같이 다리가 머리에 적는다(`RunBridge::mark_started_by`).
  - 명령줄 `hbs run`과 수동 세션(`src/bench/manual.rs`)의 머리는 `started_by: None`이다.
- **hbs_runs.**
  - `RunChoices::started_by: Option<StartedBy>`를 더했다(기본 `None`). `start_with`의 `message`가 시작에 싣는다.
  - `RunsSnapshot::last_choices`에는 싣지 않는다(「마지막 실행 다시」는 사람의 단추).
  - `RunView::started_by()`, `RunResults::started_by()`, `RunEntry::started_by()`는 메서드다.
- **hbs_view_results.**
  - 결과 보기의 머리 문맥 행들(DUT 프로필, 테스트 파일, 선택, 플래그, 팩) 끝에 `시작 · AI 에이전트 · <이름> · <승인>` 행을 더했다(두 언어, `StatusWord`의 낱말). 아이콘은 Info이고, `승인 없이 진행`이면 Warning이다.
  - 이력 행은 세부의 끝에 같은 글이 붙는다.
  - 모르는 철자는 `시작 · 이 버전이 모르는 값 <원문>`이다.
  - 내보내기 판단을 `ResultsView::export_reason(record: Option<&RunResults>) -> Option<UiPhrase>`로 나눴다. `action_reason`의 세 내보내기 갈래가 고른 기록으로 그것을 부른다.
- **구조체 식.** 새 필드를 짓는 자리를 모두 고쳤다.
  - `Header`: `hbs_cli`의 `src/run.rs`, `src/bench/manual.rs`, `src/output.rs`(시험). `hbs_record`의 `src/fixtures/*`(아래 표), `tests/builders/mod.rs`.
  - `Start`: `hbs_cli`의 `src/engine_control.rs`(시험), `tests/fx_start`, `tests/fx_pause`, `tests/fx_simcmd`(둘), `tests/bench_run/interactive.rs`, `tests/bench_run/interactive/safety.rs`. `hbs_wire`의 `tests/control/mod.rs`. `hbs_station`의 `tests/session/mod.rs`.
  - `RunChoices`: `hbs_runs`의 `src/control.rs`(시험), `hbs_view_run`의 `src/launch.rs`(`started_by: None`: 실행 패널의 시작과 다시는 사람의 것).
- **문서.** `hbs_record.md`, `hbs_wire.md`, `hbs_engine_client.md`, `hbs_cli.md`(새 절 「엔진 제어의 시작한 쪽」), `hbs_runs.md`, `hbs_view_results.md`의 「AI 조작」 자리에 구현과 시험을 적었다.

### 판단 2: fixture 모듈에서 고친 자리 (수용 기준 9)

`crates/hbs_record/src/fixtures/`에서 고친 자리다. 모두 `Header` 구조체 식의 `bench: None,` 바로 다음에 `started_by: None,` 한 줄을 더했다. `git diff`는 7줄 더함, 0줄 지움이다. 값, 차례, 다른 필드, 다른 바이트는 그대로다.

| 파일:줄 | 함수 |
|---|---|
| `build.rs:149` | `header` |
| `builders.rs:60` | `header` |
| `records_b.rs:228` | `example_header` |
| `records_b.rs:279` | `demo_header` |
| `stage2.rs:106` | `events_demo_fan_limit` |
| `stage2.rs:320` | `variant_header` |
| `variants.rs:37` | `header` |

`crates/hbs_runs/src/fixtures/`는 고치지 않았다. 세 보기 타입에 필드가 아니라 메서드를 더해서 고칠 구조체 식이 없었다.

## 수용 기준별 근거

1. **엔진이 쓴 머리.** `hbs_cli` `tests/fx_ask2/started_by.rs`의 `the_engine_writes_who_the_start_says_started_the_run_into_its_header`가 본다.
   - 실제 `hbs.exe engine`과 `hbs-sim.exe`로 돈다. 시작은 `agent-start.transcript`의 시작(`monitor`와 `requested_by`)을 손 테스트 `answered.hbt`에 고정한 것이다.
   - 그 기록이 `agent-started.run.jsonl`과 같다. 머리는 `mask_header` 뒤 바이트로, 나머지 줄은 바이트로 견준다.
   - 멤버를 뺀 같은 시작의 기록은 `answered.run.jsonl`과 같다. 머리에 멤버가 없다.
2. **손 기록의 접기.** `hbs_wire` `tests/started_by/`가 본다.
   - `the_agent_started_record_says_who_started_it_and_folds_as_its_source`: 읽기, 바이트 왕복, 가림이 손 머리 그대로, 원천과 같은 머리(멤버 뺌)·줄, 같은 접기와 종료 코드.
   - `only_a_header_of_version_4_says_who_started_the_run`: 판 1~3이면 `Misplaced { n: 0 }`, 같은 머리에 멤버가 없으면 머리를 지남, 아홉 값의 철자.
   - `a_started_by_this_version_does_not_read_is_its_text_and_a_wrong_one_is_refused`: 모르는 철자는 원문(`Unrecognized`)이고 접힌다.
   - `hbs_record` `tests/fold/mod.rs`의 `only_a_header_of_version_4_says_who_started_the_run`이 타입 값으로 같은 것을 본다.
3. **모델의 시작 줄.**
   - `Some(Agent)`: `hbs_runs` `tests/runs/started_by.rs`가 `agent-start.transcript`의 재생 상대로 본다. 모델(모니터 구독)이 보낸 줄(가린 일지)이 대화록의 `>` 줄과 같다.
   - `None`: 3·4·5·9단계 손 대화록과 견주는 기존 시험이 그대로 통과한다(`hbs_runs` `src/control.rs`, `tests/runs/{person,live,replay,second_stop,fx_ask3}.rs`, `hbs_view_run`, `hbs_station`, `hbstudio`. gate의 tests 단계).
   - 몸의 바이트는 `hbs_wire` `tests/control/requested_by.rs`가 본다.
4. **명령줄 `hbs run`.** 머리에 `started_by: None`이고 쓰는 쪽은 `None`이면 멤버를 쓰지 않는다. `hbs run`의 기록을 기준 기록과 바이트로 견주는 시험(`tests/fx_ask1`의 `assert_record`, `tests/scenarios` 따위)이 그대로 통과한다. `hbs_wire` `started_by::a_header_without_the_member_keeps_its_bytes`도 본다.
5. **결과 보기와 이력.** `hbs_view_results` `tests/results/started_by.rs`가 본다.
   - `the_record_of_a_run_an_ai_operation_started_says_so_and_its_source_says_nothing`(두 언어, 실행 폴더에서 엶): 행의 글, 팩 행 바로 뒤의 자리, Info. 원천 기록에는 행이 없다. 그 밖의 행이 같다. 이력 세부의 끝이 ` · <그 글>`이고, 원천 이력 세부는 그것을 뺀 것과 같다.
   - `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`: 아홉 조합의 글과 아이콘(Warning은 승인 없이 진행만), 모르는 철자.
   - 내보내기 바이트는 `hbs_runs` `tests/results/started_by.rs`가 본다. JUnit, CSV, 줄 단위 CSV 셋 모두 멤버 있는 기록과 원천 기록에서 같고 둘 다 성공한다.
6. **나눈 판단.** `hbs_view_results` `the_export_judgment_given_a_record_says_what_the_buttons_say`가 본다.
   - 기록이 없을 때와 고른 기록이 있을 때 세 단추의 이유와 `export_reason`이 같다.
   - 아무것도 고르지 않은 보기에 기록을 주면 그 기록의 이유(`None`)다. 끝나지 않은 기록도 `None`이다(단추도 그렇다).
   - 내보내는 동안(경로 창)은 세 단추와 준 기록 모두 `기록을 내보내는 중`이고, 기록 없음은 여전히 `고른 기록 없음`이다. 창을 닫으면 풀린다.
   - `기록 미완`은 이유로 짓지 않았다. 아래 「계약과 다른 점」의 1이다.
7. **핵심 gate PASS.** 아래 출력이다.
8. **새 시험마다 잡을 변이.**
   - `hbs_record` `fold::only_a_header_of_version_4_says_who_started_the_run`: 판 1~3 머리의 멤버를 받는 접기, 판 4의 멤버를 거부하는 접기, 멤버로 결과나 종료 코드가 바뀌는 접기.
   - `hbs_wire` `control::requested_by::the_start_of_an_ai_operation_says_who_started_it_as_the_hand_bytes`: 멤버를 빠뜨리거나 `real_time` 앞에 쓰는 쓰기, 다른 에이전트·승인의 철자, 사람의 시작에 빈 멤버나 `null`을 쓰는 것.
   - `control::requested_by::a_debug_start_says_who_started_it_inside_its_start`: 디버그 시작의 안쪽에서 멤버를 잃는 것.
   - `control::requested_by::a_requested_by_this_version_does_not_read_is_kept_and_a_wrong_one_refused`: 모르는 에이전트를 아는 값으로 읽거나 버리는 것, `{}`를 아무도 아님으로 받는 것, 아는 값을 원문으로 쓰는 것, 앞에 흰 칸이 붙은 글을 쓰는 것.
   - `hbs_wire` `started_by::the_agent_started_record_says_who_started_it_and_folds_as_its_source`: 멤버를 잃거나 다른 자리에 쓰거나 가리는 것, 멤버 때문에 접기가 달라지는 것.
   - `started_by::only_a_header_of_version_4_says_who_started_the_run`: 판 1~3의 멤버를 받는 접기, 다른 까닭으로 머리에서 멈추는 접기, 철자를 바꿔 쓰는 것.
   - `started_by::a_started_by_this_version_does_not_read_is_its_text_and_a_wrong_one_is_refused`: 모르는 값을 버리거나 아는 값으로 읽는 것, 꼴이 틀린 멤버를 받는 것, 아는 값의 원문을 쓰는 것.
   - `started_by::a_header_without_the_member_keeps_its_bytes`: 아무도 아닌 머리에 멤버를 쓰는 쓰기.
   - `hbs_cli` `run_bridge::started_by_tests::the_header_says_who_started_the_run_as_the_start_said_it`: 엔진이 값을 바꾸거나 확인하는 것, 모르는 글을 버리는 것, 멤버 없는 시작에 누군가를 적는 것.
   - `hbs_cli` `fx_ask2::started_by::the_engine_writes_who_the_start_says_started_the_run_into_its_header`: 시작에서 머리로 가는 길에 멤버를 잃는 것, 다른 자리나 꼴로 쓰는 것, 말하지 않은 시작에 멤버를 쓰는 것.
   - `hbs_runs` `runs::started_by::the_start_of_an_ai_operation_is_the_hand_transcripts_and_says_who_started_it`: 시작 줄에서 멤버를 빠뜨리거나 다른 자리에 쓰는 것, 실행 보기가 그 값을 잃는 것, `last_choices`(「마지막 실행 다시」)가 그것을 물려받는 것.
   - `hbs_runs` `results::started_by::the_results_and_the_history_say_who_started_a_run_from_its_header`: 결과나 이력으로 가는 길에 멤버를 잃는 것, 멤버 없는 기록에 값을 주는 것, 내보내기가 멤버를 싣거나 그것으로 달라지는 것, 읽지 못한 머리를 "아무도 아님"(`Some(None)`)으로 보이는 것.
   - `hbs_view_results` `results::started_by::the_record_of_a_run_an_ai_operation_started_says_so_and_its_source_says_nothing`: 행이 없거나 다른 자리·글·아이콘인 것, 멤버 없는 기록에 행을 짓는 것(사람·명령줄), 이력 행이 그것을 잃는 것.
   - `results::started_by::each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`: 승인을 다른 낱말이나 철자로 쓰는 것, 이름 대신 철자를 쓰는 것, Warning을 잃거나 모두에 붙이는 것, 모르는 멤버를 버리는 것.
   - `results::started_by::the_export_judgment_given_a_record_says_what_the_buttons_say`: 단추와 다른 둘째 판단, 고른 기록에 묶인 판단(준 기록을 무시), 끝나지 않은 기록에 이유를 짓는 것.
9. **fixture 모듈.** 위 「판단 2」의 표다.

## 설계 결정과 이유

- **`RunView`·`RunEntry`·`RunResults`의 `started_by`는 필드가 아니라 메서드다.** 값은 선택(`choices`)과 기록 머리(`header`)에 이미 있다. 필드로 두면 같은 값이 두 곳에 있고 어긋날 수 있다. 메서드이면 구조체 식을 고칠 자리(`hbs_runs` fixture, `hbs_view_results` 시험)도 생기지 않는다.
  - `RunEntry::started_by() -> Option<Option<&StartedByRecord>>`의 바깥 `None`은 머리를 읽지 못한 항목(모름)이고, `Some(None)`은 머리를 읽었고 멤버가 없는 것이다. 계약 59 3.1절의 `list_records`가 모름과 `null`을 가르므로 그대로 둘을 가렸다.
- **`last_choices`에서 시작한 쪽을 뺐다.** 「마지막 실행 다시」는 사람의 단추다(`hbs_runs.md`). 지금의 다시(`hbs_view_run`의 `launch.rs`)는 `RunChoices`를 새로 짓는다. 그래도 `last_choices`를 그대로 쓰는 뒤의 길이 물려받지 않도록 모델이 보장했다.
- **한 읽기와 한 쓰기.** 시작의 `requested_by`와 머리의 `started_by`는 같은 꼴이라 `line_read/started_by.rs`와 `line_write/started_by.rs` 한 쌍을 함께 쓴다.
  - `by`가 `agent`가 아니거나 `agent`·`approval`이 모르는 철자면 멤버 전체 글을 지니고, 그 안의 멤버는 모르는 멤버로 알리지 않는다.
  - 원문을 쓸 때는 같은 읽기로 다시 읽어 같은 값인지 본다. 그래서 아는 값의 원문, 꼴이 틀린 글, 앞뒤 흰 칸이 붙은 글은 쓰지 않는다.
- **엔진은 다리로 적는다.** 머리를 짓는 함수는 하나(`run.rs`)이고, 엔진 모드의 시작만 그 값을 지닌 다리를 가진다. 그래서 디버그 플래그(`mark_debug`)와 같은 자리에서 적는다. 벤치 실행도 같은 길이다.
  - `RunRequest`나 `RunExpectations`에 필드를 더하지 않았다. 구조체 식이 범위 곳곳에 있고, 적재와 상관없는 값이다.
- **결과 행의 자리.** "머리 행들 뒤"를 머리 문맥 행(`words::run_context`)의 끝으로 읽었다. 같은 머리에서 오는 행이라 같은 함수에 두었다. 그래서 「실패만 보기」에서는 다른 문맥 행처럼 숨는다.
- **모르는 철자의 행.** 머리 낱말 `시작`/`Started`는 `StatusWord::StartedByAnAiAgent`에서 ` · ` 앞을 잘라 얻는다. `hbs_schema::language::unavailable`이 `(` 앞을 자르는 것과 같은 방식이고, 새 낱말을 짓지 않는다. 아이콘은 계약의 "Info 아이콘으로 보인다"를 따라 Info다.
- **`export_reason`은 보기의 메서드다.** `기록을 내보내는 중`은 보기의 상태라서 기록만 받는 자유 함수로는 단추와 같은 이유를 줄 수 없다. 기록은 `Option<&RunResults>`로 받는다(없으면 `고른 기록 없음`).
- **엔진 시험에서 모니터 배치는 건너뛴다.** `agent-start.transcript`의 시작이 모니터를 구독하므로, 시험은 `run.monitor`를 확인 없이 건너뛴다. 확인이 없어도 실행과 기록은 그대로 간다(`hbs_cli.md` FX-SIMMON).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_runs, hbs_station, hbs_view_results, hbs_view_run, hbs_wire]; crate entries [hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2672 file(s) from 68 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 816 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌렸고, 커밋은 그 내용 그대로다(그 뒤 고친 것 없음).
- 첫 회는 layers 단계에서 FAIL이었다. `src/run_bridge.rs`의 단위 시험이 `hbs_record::fixtures`를 썼기 때문이다. 손 기록 `fixtures/s1/runs/pass.run.jsonl`의 머리를 읽는 것으로 바꿔 통과했다.

## 계약과 다른 점, 남은 것

1. **`기록 미완`은 내보내기 이유가 아니다.** `plan.md` AIC-R 수용 기준 6과 `hbs_view_results.md` 「내보내기 판단의 나눔」은 이유로 "고른 기록 없음, 기록 미완"을 든다. 그러나 지금 단추는 끝나지 않은 기록을 거부하지 않고 내보내며, 그 사실을 알림에 붙인다(BB-FG, 같은 문서 FX-RES 절).
   - 판단 4("단추와 같은 이유")를 따라 단추의 이유 그대로 나눴다: `고른 기록 없음`, `기록을 내보내는 중`.
   - 계약의 그 문장은 고치지 않았고, 바로 아래 구현 줄에 실제 이유를 적었다.
2. **실행 패널의 행은 하지 않았다.** ux 3절의 `시작 · AI 에이전트` 행은 "결과 보기, 이력, 실행 패널"을 적는다. 계획의 R은 결과 보기와 이력뿐이고 `hbs_view_run`은 `launch.rs`만 범위다. 실행 패널은 `RunView::started_by()`로 그릴 수 있다.
3. **이력 행의 아이콘.** 계약은 그 행을 "Info 아이콘으로" 보인다고 한다. 이력 행은 아이콘이 하나(기록의 상태)라서, 시작한 쪽은 세부의 끝에 글로만 붙였다.
4. **다른 명령줄 출력.** `hbs show` 같은 명령줄과 `hbs run`의 결과 줄은 시작한 쪽을 보이지 않는다. 계약에 없어서 바꾸지 않았다(추측 금지). 내보내기 바이트는 그대로다.
5. **계약이 든 자리 가운데 고칠 것이 없던 곳.**
   - `hbs_record` `src/fixtures/stage3.rs`: 앞 머리를 고쳐 쓴다.
   - `hbs_wire` `tests/generated/`: `..`로 나머지를 채운다.
   - `hbs_cli` `tests/fx_start/mod.rs`의 머리: 읽을 뿐이다.
   - 계약에 없던 자리 `hbs_cli` `src/bench/manual.rs`(수동 세션의 머리)는 고쳤다.
6. **속성 시험의 생성기는 그대로다.** `hbs_wire` `tests/generated`의 무작위 머리는 `started_by`를 만들지 않는다. 생성기는 멤버 차례대로 값을 뽑으므로, 새 뽑기를 넣으면 뒤 줄들의 값이 바뀐다. 그래서 손 사례(아홉 값, 모르는 값, 꼴이 틀린 값)로 왕복을 봤다.
7. **디버그 시작의 모델 길.** `start_debug`가 같은 `message`로 안쪽 시작을 지으므로 멤버가 실린다. 모델 수준의 재생 시험은 일반 시작만이고, 디버그 시작은 wire 몸의 시험(`a_debug_start_says_who_started_it_inside_its_start`)이 본다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 고치지 않았다.

## 리드에게 요청

- **R1.** `hbs_view_results.md` 「AI 조작」의 「내보내기 판단의 나눔」과 `plan.md` AIC-R 수용 기준 6의 "기록 미완"을 실제 이유(`고른 기록 없음`, `기록을 내보내는 중`)로 고쳐 주기를 바란다(위 1). AIC-P가 그 이유를 짓지 않도록 하기 위해서다.
- **R2.** `docs/interfaces/hbs_control_mcp.md` 10절의 `hbs_record::started_by` 항목이 아직 "머리의 멤버(`Header::started_by`)는 구현 꾸러미 R이 더한다: 지금 더하면 …"이라 적는다. 이 꾸러미 범위 밖이다. 고칠 꾸러미를 정해 주기를 바란다.
- **R3.** AIC-P 꾸러미에 알릴 것이다.
  - 시작한 쪽은 `RunView::started_by()`, `RunEntry::started_by()`(`Option<Option<_>>`, 바깥 `None`은 모름), `RunResults::started_by()` 메서드다.
  - 조작의 시작은 `RunChoices { started_by: Some(StartedBy::Agent { .. }), .. }`로 `start_with`에 준다.
  - 내보내기의 가용성은 `ResultsView::export_reason(Some(&record))`다.
- **R4.** 실행 패널의 시작한 쪽 행(ux 3절)을 할 꾸러미를 정해 주기를 바란다(위 2).

REPORT AIC-R b8f2ddd2a3731801c31d02c56aefcbc4e7f42db5 gate=PASS

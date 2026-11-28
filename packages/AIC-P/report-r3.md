# AIC-P 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-P | status: blocked
- branch: pkg/AIC-P | commit: 1da10416e8e04308086f128a44a777096d1aa649 | gate: PASS

## 변경 요약

### 판정 번호마다 한 일

- **Q1. 하지 않았다(판정대로).**
  - 지을 수 없는 사실 열하나는 그대로 `수행하지 못함(이 판에서 지을 수 없는 사실: {멤버})`이다. 아래 표에 둔다.
  - `hbstudio.md`에 "AIC-F가 닫는다"를 적었다.
- **Q2. 고쳤다.**
  - `crates/hbs_runs/src/lib.rs`에 `pub use hbs_record::started_by::StartedByRecord;`만 더했다.
  - `get_run`의 `started_by`는 이렇게 정한다. 기록을 읽었으면 기록의 값이고, 없으면 `RunView::started_by()`를 `StartedByRecord::Read`로 감싼 것이다. 그래서 `run.started_by` 갈래의 지을 수 없는 사실이 없어졌다.
  - `hbs_assist.md`와 `hbstudio.md`의 그 문장을 고쳤다.
  - `hbs_runs.md`(범위 밖)에 넣을 한 줄은 문서 꾸러미에 넘긴다: "`StartedByRecord`를 다시 내보낸다(계약 59의 8, AIC-P)."
- **Q3. 이 꾸러미가 썼다.**
  - 벤치 세션의 손 재생 대본을 `crates/hbstudio/tests/aic_p/`에 두었다: `bench-arming.script`, `bench-armed.script`, `discover.script`.
  - 전례(`fixtures/s4/control/approval-dialog.peer`, `resident-start.transcript`, `agent-start.transcript`)의 꼴과 손 값(다이제스트 `a…`/`b…`/`c…`, 세션 17, 지문 `a…`)으로 썼다.
  - 엔진이 받은 줄은 64자리 hex를 양쪽에서 가려 대본의 `>` 줄과 견준다.
- **Q4. 시험을 더했다.** 아래 「수용 기준별 근거」.
- **Q5. 판정대로 지금처럼 뺀다.** 「남은 것」에 적었다.
- **Q6. 판정대로 결함이 아니다.** 시험의 악수가 MCP의 차례를 지킨다(회차 2에서 이미 고침).

### 그 밖에 바뀐 것

- `tests/aic_p/mod.rs`
  - `operated_with`: 프로젝트에 더할 파일과 팩 신뢰 저장소(`trust.json`)를 받는다.
  - `click`을 함께 쓰도록 옮겼다. `lines.txt`에 손 줄을 더했다.
- 새 파일: `tests/aic_p/bench.rs`, `tests/aic_p/same.rs`.
- 시험을 더한 파일: `runs.rs`, `wizard.rs`, `paths.rs`, `look.rs`.
- 계약 59의 9절: AIC-P 시험 목록에 회차 3의 시험과 대본을 적었다.
- 제품 코드 변경: `assembly_operate_look.rs`의 `started_by`뿐이다.

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 핵심 gate | 충족 | 아래 |
| 2 Q2 | 충족 | `runs::an_allowed_run_starts_on_the_panels_path_and_says_who_started_it`: AI가 시작한 실행의 `get_run` 답에 손 바이트 조각(`lines.txt`의 `f-started-by`)이 있다. 재생 엔진은 기록을 쓰지 않으므로 `RunView`의 길이다. |
| 3 Q4.1 | 충족 | `bench::an_unarmed_bench_run_waits_for_the_persons_arming`, `bench::an_armed_bench_run_waits_for_the_persons_confirmation`(아래) |
| 3 Q4.2 | 일부 | `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`: 카드가 `실행 전 확인 기다림`이고 사람의 답 없이 시작이 없다. [확인하고 실행]을 누른 뒤의 시작은 시험하지 못했다(「남은 것」). |
| 3 Q4.3 | 충족 | `runs::a_persons_start_meanwhile_makes_the_allowed_start_unavailable`, `bench`의 턴 취소 |
| 3 Q4.4 | 충족 | `wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform`(사람의 [만들기]와 기준 답), `same::a_discovery_answers_only_how_many_it_found` |
| 3 Q4.5 | 일부 | 같은 이유: `same::the_operations_give_their_commands_reasons`, `paths`의 실행 중 고름. 같은 화면: `same::the_operations_change_the_screen_as_the_commands_do`. 동작마다 한 사례는 남았다(「남은 것」). |
| 3 Q4.6 | 충족 | `look::an_invalid_setting_11_is_in_the_status_bar_and_is_off`, `look::the_state_is_what_the_screen_shows`의 그려진 카드 |
| 4 변이 | 충족 | 아래 표 |
| 5 끝 줄 | 아니다 | 위와 「남은 것」 |

### Q4.1과 Q4.3의 벤치 시험이 보는 것

- **무장되지 않은 벤치**(`bench::an_unarmed_bench_run_waits_for_the_persons_arming`):
  1. [허용] 뒤에 무장 대화상자(`hbstudio.bench.approval`)가 뜬다.
  2. 대화상자의 [취소]는 `수행하지 못함(무장 확인 취소)`이고, 기준 답과 같으며, 무장도 시작도 가지 않는다.
  3. 다음 카드에서 사람의 [무장] 전에는 엔진이 받은 줄이 둘(초기화, 연결)뿐이다.
  4. 무장 뒤에 시작한다(`requested_by` asked). 답은 기준(`armed_by_person`)과 같고, 엔진이 받은 요청 전부가 대본과 같다.
- **무장된 벤치**(`bench::an_armed_bench_run_waits_for_the_persons_confirmation`, 설정 11 켬):
  1. 벤치 실행 확인(`hbstudio.bench.run-confirm`)이 뜨고, 행 다섯이 `벤치 · desk1 · 무장됨`부터 `에이전트 · Claude · 조작 1`까지 맞다.
  2. [시작] 전에는 시작이 없다. [시작] 뒤의 답은 기준(`without_approval`, `confirmed_by_person`)과 같다.
  3. 다음 카드의 [취소]는 `벤치 실행 확인 취소`이고 창이 닫힌다.
  4. 셋째 카드는 확인을 기다리는 동안 턴이 취소된다. 거부(턴 취소)되고, 창이 닫히고, 시작은 하나뿐이다.
- **사람의 같은 때 시작**(`runs::a_persons_start_meanwhile_makes_the_allowed_start_unavailable`):
  1. 카드가 허용을 기다리는 동안 사람이 실행 설정의 [실행]으로 시작한다.
  2. 사람의 [허용] 뒤 다시 묻기가 `쓸 수 없음(다른 실행이 진행 중임)`이고, 두 번째 시작은 없다.

### 새 시험과 각 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `bench::an_unarmed_bench_run_waits_for_the_persons_arming` | 허용이나 무장 전의 시작, 사람 없이 보낸 무장, 취소를 무장으로 받음, 시작한 쪽이 없는 시작 |
| `bench::an_armed_bench_run_waits_for_the_persons_confirmation` | 설정 11이나 무장을 확인으로 받음, [시작] 전의 시작, 취소를 시작으로 받음, 카드가 끝난 뒤에도 열린 확인 창, 다른 벤치·프로필·파일·에이전트를 적은 행 |
| `runs::a_persons_start_meanwhile_makes_the_allowed_start_unavailable` | 허용 전에만 본 판단, 사람의 실행 위에 둘째 실행을 시작함 |
| `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval` | 설정 11을 전원 넣는 줄의 확인으로 받음, 사람의 답 전의 시작 |
| `runs`의 `get_run` 단언 | 기록 없는 AI 실행의 `started_by`가 빠지거나 다른 값 |
| `wizard`의 [만들기] | 만들기 뒤 수행함이 아닌 답, 다른 `project`·`profile` |
| `same::the_operations_give_their_commands_reasons`, `paths`의 고름 | 조작만의 판단(다른 이유, 또는 명령이 꺼졌는데 쓸 수 있음) |
| `same::the_operations_change_the_screen_as_the_commands_do` | 수행함이라 답하고 화면을 그대로 두거나 다른 곳을 바꿈 |
| `same::a_discovery_answers_only_how_many_it_found` | 주소나 시리얼을 실은 답, 다른 탐색의 수 |
| `look::an_invalid_setting_11_is_in_the_status_bar_and_is_off` | 잘못된 값을 켬으로 받음, 상태 표시줄에 없는 문제 |
| `look`의 그려진 카드 | 모델이 끝낸 카드를 그리지 않거나 다른 낱말·아이콘으로 그림 |

## 설계 결정과 이유

- **사람의 누름을 흉내 내는 방식.**
  - 무장 대화상자: `ApprovalDialog::answer(0|1)`과 `ApprovalClosed`를 부른다. 버튼의 `choose`가 하는 그대로다. 키 입력은 초점이 대화상자에 오지 않아 닿지 않았다.
  - 벤치 실행 확인: `BenchRunConfirmation::answer`.
  - 마법사: 그려진 버튼의 클릭.
  - 사람의 실행: `Shell::run_command`와 실행 설정의 `confirm`. 팔레트와 F5가 가는 길이다.
- **데모 팩.** 탐색에 쓸 `demo.fan_ascii` 드라이버는 `fixtures/s3/demo`의 파일과 그 `trust.json`을 시험의 신뢰 저장소에 두어 연다(fx_wiz의 전례).
- **같은 이유의 시험.** `debug_control`의 continue는 같은 상태가 아니어서 표에서 뺐다. 활성 테스트 탭이 있으면 F5 키는 새 계획 재생(`replay_plan`의 일)을 시작한다. 조작은 진행 중인 실행이나 패널의 재생에만 닿는다(계약 85행).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1829 file(s) from 57 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 513 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

### AIC-F의 몫 (Q1, Q5)

- 다음 조작은 `수행하지 못함(이 판에서 지을 수 없는 사실: {멤버})`로 끝난다(괄호 안이 없는 멤버):
  - `list_tests`(`files[].tests[].line`), `list_profiles`(`extends`), `list_benches`(`devices`), `list_packs`(`levels`)
  - `get_diagnostics`, `get_plan`, `get_record`
  - `export_record`(기록의 결과. 대상 검사까지만 하고, `ResultsView::export_reason`도 기록 값이 없어 쓰지 못한다)
  - `bench_preflight`(`problems`), `set_breakpoint`(`state`), `replay_plan`(`freshness`)
- `get_state`의 `documents`는 프로젝트 밖 경로의 탭을 뺀다. 그 수를 싣는 것은 AIC-F다.
- `get_run`의 `verdicts[].verdict`는 `spelling: None`이다.

### Q4의 근거 있는 예외

- **withdrawn의 둘째 카드(수행 중 철회).** 앱이 저장을 먼저 끝내 차례를 정할 수 없다. 모델의 `operate::tests`가 본다.

### 이 회차에 남긴 것 (근거 있는 예외가 아니다)

- **Q4.2, [확인하고 실행] 뒤의 시작.**
  - 실행 패널을 앞으로 가져와도 창 없는 그리기에서 검토 면의 버튼(`approve-reviewed-run-label`)을 찾지 못했다.
  - 시험은 기다림, 답 없이는 시작 없음, 턴 취소로 끝냄까지만 본다.
- **Q4.5, 동작마다 한 사례.**
  - 같은 이유를 본 동작: `stop_run`, `pause_run`, `bench_close`, `choose_dut`, `choose_target`, `start_simulation`(패널의 이유), `start_bench_run`.
  - 같은 화면을 본 동작: `open_document`, `choose_dut`, `open_folder`, `list_records`, `get_run`.
  - `bench_connect`와 `bench_preflight`는 처음 상태에서 조작과 명령이 둘 다 켜져 있다. 같은 함수 `BenchAction::unavailable`이 판단하므로 이유를 견주지 않았다.
  - 사례가 없는 동작: `list_tests`, `get_diagnostics`, `get_plan`, `list_packs`, `list_profiles`, `list_benches`, `new_project`, `open_example`, `new_test`, `import_test`, `export_test`, `debug_control`, `set_breakpoint`, `replay_plan`, `bench_discover`(이유), `make_safe`.
  - `save_document`는 kind-allowed에서 수행함만 보고, 화면(더러움이 풀림)은 보지 않았다.
- **P3, P4, 그 밖.**
  - 연결점(junction) 자체는 시험하지 않았다. 링크만 시험한다.
  - `LineTooLong` 조립 시험이 없다.
  - `pause_run`/`debug_control`의 수행 흐름을 앱에서 돌리지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **Q4.5와 Q4.2의 남은 것.** 다음 회차에서 채울지, 이 판에서 받을지 판정해 달라.
2. **`hbs_runs.md`의 한 줄**(Q2)을 문서 꾸러미에 넘겨 달라.
3. **새 이유 낱말**을 문서 꾸러미의 `ux.md`로 넘겨 달라. 회차 2 보고의 목록에 `명령 없음`이 더해진다.

REPORT AIC-P 1da10416e8e04308086f128a44a777096d1aa649 gate=FAIL

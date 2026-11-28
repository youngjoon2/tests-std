# AIC-P 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-P | status: blocked
- branch: pkg/AIC-P | commit: 7d6f13ece46d77d8f2351b025aaa616e7f332673 | gate: PASS

## 변경 요약

### 결함 번호마다 한 일

- **F1. 고침.**
  - 원인: `Launch::confirm`이 `review_for_rerun`을 늘 `false`로 되돌렸다.
  - 고침: `self.operation.is_some()`일 때 그 값을 유지한다(`hbs_view_run/src/launch.rs`). 사람의 확인은 지금처럼 `false`라 동작이 바뀌지 않는다.
  - 결과: 조작의 실행 전 확인이 패널에 그려지고 `RevealReview`로 앞으로 나온다.
  - 시험: `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`. Escape는 `수행하지 못함(실행 전 확인 취소)`이고 시작이 없다. 다음 카드에서 Tab과 Enter([확인하고 실행])를 누르면 시작한다.
  - 재현: 고치기 전에는 검토 면이 그려지지 않았다(`approve-reviewed-run-label` 없음).
- **F2. 고침(일부는 시험 없음).**
  - `get_run`의 `halt`는 `RunView::debug`에서 짓는다. `Paused`·`AtBreakpoint`·`AtFailure`는 그 낱말과 줄이다. 줄이 없거나 모르는 상태는 `이 판에서 지을 수 없는 사실: run.halt.line` / `run.halt.state`다.
  - `list_records`의 `exit_code`·`complete`는 `EntryState::Recorded`에서, `unreadable`은 `EntryState::Unreadable`의 이유(두 언어)에서 짓는다.
  - 시험: `same::a_recorded_run_is_listed_with_its_exit_and_completeness`. 설치한 엔진과 시뮬레이터로 실제 기록을 만들고, `"exit_code":0,"complete":true`를 손 조각으로 본다.
  - `halt`와 `unreadable`의 시험은 없다(「남은 것」).
- **F3. 고침(안전).**
  - `OperationStart`에 `bench`(그 동작의 대상)를 더했다.
  - `Launch::advance`는 실행 바로 전에 정한 대상이 그것과 다르면 시작하지 않는다. 이때 새 `OperationStep::Unavailable(대상 · 벤치 실행 | 대상 · 시뮬레이션 실행)`을 내고, 조립은 카드를 `쓸 수 없음`으로 끝낸다. 디버그 시작의 늦은 길은 대상이 바뀌면 이미 실패로 끝난다.
  - 시험: `bench::a_simulation_operation_never_starts_on_the_bench`.
    1. `start_simulation` 카드가 실행 전 확인을 기다린다.
    2. 그동안 사람이 벤치를 연결해 무장하고 대상을 벤치로 바꾼다.
    3. 사람의 [확인하고 실행] 뒤 카드는 `쓸 수 없음(대상 · 벤치 실행)`이다. 엔진이 받은 줄은 초기화·연결·무장뿐이고 시작이 없다.
  - 재현: 대상 검사를 끄고 돌리면 이 시험이 실패한다(확인함).
- **F4. 고침.**
  - `start_state`가 무장되지 않은 벤치에 사람의 [무장] 판단(`BenchAction::Arm`, `bench_reason`)을 본다. 승인 전과 수행 바로 전에 본다.
  - 시험: `bench::an_arming_the_persons_button_refuses_opens_no_dialog`. 낡은 관찰의 벤치에서 카드가 승인을 묻지 않고 `쓸 수 없음`이며, 무장 대화상자가 열리지 않는다.
- **F5. 고침(시험 없음).**
  - `new_test`: `create_document`가 곧바른 거부의 낱말을 돌려준다. 사람의 길은 알림 그대로고, 조작은 그 낱말로 끝난다.
  - `bench_connect`, `bench_close`, `bench_discover`: 요청을 보낸 바로 뒤와 스테이션의 사건마다 끝을 판정한다(`operate_station`). 끝은 다음 가운데 하나다.
    - 연결됨 / 닫힘 / 찾음
    - 스테이션의 실패(`bench.error`)
    - 엔진의 실패(세션 시작 실패 포함)
    - 연결 검토의 취소
    - 사람의 길이 곧바로 거부함(`연결 안 됨`)
    - 닫히지 않은 닫기(`벤치를 닫지 않음`)
  - 닫기는 사람의 창(남은 통로의 프롬프트)이 열려 있으면 기다린다.
- **F6. 고침.**
  - `argument_state`가 승인 전에 본다.
    - 프로젝트에 없는 이름: `file_choice`. `choose_file_for`와 같은 함수다.
    - 설정 값: `setting_change`. `set_setting_for`와 같은 함수다.
    - 대상, 연결, 프로필, 태그: `start_state`.
  - 수행 때의 겹친 검사는 지웠다.
  - 시험: `same::unavailable_arguments_end_before_any_approval`. 설정 11이 꺼진 채 카드가 `허용 기다림`을 거치지 않고 `쓸 수 없음`이다.
- **F7. 고침.**
  - 사람이 [무장]을 보낸 뒤 무장되지 않으면, 이유는 스테이션의 실패나 벤치의 상태 낱말이다. `무장 확인 취소`는 사람의 취소에만 쓴다.
  - 시험: `bench::an_arming_that_fails_is_not_told_as_a_cancel`. 엔진이 무장에 `disarmed`로 답하는 손 대본 `bench-arm-refused.script`를 쓴다.
- **F8. 고침.** `tests/aic_p/bench.rs`의 NUL 바이트를 "`0`"으로 바꿨다(PowerShell의 `` `0 `` 이스케이프가 원인이었다).
- **F9. 고침.**
  - `hbs_control_mcp.md` 10절의 `StartedByRecord`.
  - `hbs_view_bench.md`의 시험 줄.
  - `hbs_view_run.md`의 「조작의 시작」(F1, F3).
- **F10. 고침.**
  - `{시스템의 글}`은 `io::Error`의 OS 글이다.
  - 대화 폴더 뿌리를 풀지 못하면 받은 인자의 경로로 말한다(뿌리의 절대 경로를 싣지 않는다).
  - 이 자리는 `surface::one_language`의 시스템 글 목록(`SYSTEM_TEXT_ASSEMBLY`)에 이유와 함께 올렸다.
  - 시험: `operate::paths::tests::a_failure_names_the_argument_and_the_systems_text`.
- **F11. 고침.**
  - 벤치 실행 확인의 고름을 `BenchRunSelection::{Test, Tag}`로 바꿨다. 행은 그 창의 언어(`테스트 …`/`태그 …`)로 짓는다.
  - 사실 짓기의 다른 오류는 두 언어 구절에 코덱의 글을 붙인다(`사실을 쓰지 못함: …`).
  - 시험: `hbs_view_bench`의 `the_confirmation_shows_the_run_and_gives_only_the_persons_presses`(한국어 행 `테스트 Power on`).
- **F12. 고침.** `.hbt`가 아닌 `source`의 `export_test`는 승인 전에 `쓸 수 없음(이 탭에 해당 보기가 없음)`이다. 명령의 `no_such_view`와 같은 글이다. 같은 시험(F6)이 본다.
- **F13. 고침(시험 없음).**
  - 답 없이 돌아가던 갈래가 모두 답한다.
    - 갈래 밖: `다른 갈래의 처리에 닿은 조작`
    - 경로 없음: 같은 낱말
    - 이름 글 없음: `이 판에서 지을 수 없는 사실: name`
    - 실행 패널 없음: `실행 패널 없음`
  - 상황과 맞지 않던 낱말도 바꿨다. `state_facts`의 턴 0은 `지을 수 없는 사실: turn`, `stop_available`의 패널 없음은 `실행 패널 없음`이다.

### 판정마다 한 일

- **C1. 고침.**
  - UNC(`\\server\share`, `\\?\UNC\`)와 장치 경로(`\\.\`, 로컬 드라이브가 아닌 `\\?\`)는 최종 경로를 풀기 전에 거부한다: `원격 경로를 받지 않음 {path}`.
  - 계약 59의 4.4 (a)에 적었다.
  - 시험: `operate::paths::tests::remote_and_device_paths_are_refused_without_resolving`(문서용 주소, 붙지 않음).
- **C2.** AIC-F 몫이다.
- **C3. 고침(시험 없음).**
  - 연결 검토가 열린 동안 카드는 `수행 중`이다. 연결되면 `수행함`, 취소면 `수행하지 못함(연결 검토 취소)`, 실패면 그 이유다.
  - 검토의 답 뒤에 조립이 끝을 본다.
  - 계약 59의 4.3에 적었다.
- **C4. 고침.**
  - 실행 입력(DUT 프로필, 벤치 파일, `.sim.toml`)에 저장 안 된 편집이 있으면 승인 전에 `쓸 수 없음(저장 안 된 편집 {path})`이다. `{path}`는 프로젝트 경로이고, 프로젝트 밖이면 파일 이름이다. 사람 대신 저장하지 않는다.
  - 계약 59의 4.4에 적었다.
  - 시험: F6의 같은 시험(DUT 편집 뒤 시작이 쓸 수 없고 파일의 바이트가 그대로).

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 핵심 gate | 충족 | 아래 |
| 2 결함마다 재현 시험 | 일부 | F1, F2(b), F3, F4, F6, F7, F10, F11(a), F12, C1, C4는 있다. F5, F13, C3, F2(a)·`unreadable`, F11(b)는 없다(「남은 것」). |
| 3 F1·F3은 사건으로 촉발, F3은 엔진이 받은 줄로 봄 | 충족 | 두 시험 모두 사람의 키·스테이션 요청·대상 바꿈의 사건으로 돈다. sleep이 없다. F3은 엔진 일지로 시작 없음을 본다. |
| 4 「지을 수 없는 사실」 표 | 충족 | 아래 표. F2로 `run.halt.line`, `run.halt.state`(조건부)가 더해졌다. |

### 새 시험과 각 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `bench::a_simulation_operation_never_starts_on_the_bench` | 시뮬레이션 조작이 확인 없는 벤치 실행이 됨 |
| `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`(고침) | 아무 데도 그려지지 않는 실행 전 확인, 답 전의 시작, 취소를 시작으로 받음 |
| `bench::an_arming_the_persons_button_refuses_opens_no_dialog` | 사람의 [무장]이 열지 않을 무장 대화상자를 엶 |
| `bench::an_arming_that_fails_is_not_told_as_a_cancel` | 무장 실패를 사람의 취소라 말함 |
| `same::unavailable_arguments_end_before_any_approval` | 승인 뒤에야 쓸 수 없다고 말함, 사람 대신 실행 입력을 저장함 |
| `same::a_recorded_run_is_listed_with_its_exit_and_completeness` | 기록된 실행의 `exit_code`·`complete`를 `null`로 둠 |
| `paths::tests::remote_and_device_paths_are_refused_without_resolving` | 원격 경로를 풂(호스트에 붙음), 로컬 경로를 거부함 |
| `paths::tests::a_failure_names_the_argument_and_the_systems_text` | Rust 이름을 시스템의 글로 씀, 뿌리의 절대 경로가 답에 실림 |
| `hbs_view_bench`의 행 시험(고침) | 한국어 창에 영어 `test`/`tag` |

## 설계 결정과 이유

- **F3의 자리.** 대상의 검사는 `Launch`의 시작 바로 전, 대상을 정하는 자리에 둔다. 조작이 수행 때 한 번 보는 것으로는 Launch의 기다림(문서 열기, 중단점, 실행 전 확인) 동안의 바꿈을 막지 못하기 때문이다.
- **같은 판단을 두 번 보기.** 승인 전의 판단(`argument_state`)과 수행 바로 전의 판단은 같은 함수다. `Perform` 사건이 `begin_check`을 다시 돌린다.
- **사람의 답을 흉내 내는 방식.** 실행 전 확인은 사람의 키(Escape, Tab, Enter)로 답한다. 클릭은 창 없는 그리기에서 단추가 반응하지 않았다.

## gate 출력

```
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1829 file(s) from 57 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 513 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

### 지을 수 없는 사실 (AIC-F의 몫)

| 조작 | 지을 수 없는 사실 |
|---|---|
| `list_tests` | `files[].tests[].line` |
| `list_profiles` | `extends` |
| `list_benches` | `devices` |
| `list_packs` | `levels` |
| `get_diagnostics` | `diagnostics` |
| `get_plan` | `plan` |
| `get_record` | `record` |
| `export_record` | `record results` |
| `bench_preflight` | `problems` |
| `set_breakpoint` | `state` |
| `replay_plan` | `freshness` |
| `get_run` | `run.halt.line`, `run.halt.state`(새로 더함. 멈춤에 줄이 없거나 모르는 상태일 때만) |

- `get_state`는 프로젝트 밖 탭을 뺀다(Q5).
- 판정 철자는 C2로 AIC-F 몫이다.

### 이 회차에 시험을 두지 못한 것

| 항목 | 이유 |
|---|---|
| F5(a) `new_test`의 곧바른 거부 | `Documents::create_with`가 곧바로 거부하는 것은 절대 경로가 아닐 때뿐이다. 4.4가 늘 절대 경로를 주므로 조작으로는 닿지 않는다. 코드는 그래도 답하게 했다. |
| F5의 `bench_connect`·`bench_close`·`bench_discover`의 실패 끝 | 재생 엔진으로 연결 검토·닫기 프롬프트·세션 실패를 꾸미는 시험을 이 회차에 쓰지 못했다. |
| C3 | 연결 검토의 취소. 위와 같은 이유다. |
| F13 | 갈래 밖 분기는 지금 닿는 입력이 없다. |
| F2(a) `halt`, F2 `unreadable` | 멈춘 디버그 실행과 읽지 못한 기록 폴더를 앱 시험에서 만들지 못했다. |
| F11(b) | 코덱의 그 밖 오류는 지금 닿는 입력이 없다. |

### 바뀐 사람의 길

- 사람의 길이 바뀐 곳은 `create_document`의 반환형뿐이다(거부를 돌려준다). 사람의 호출은 지금처럼 알림만 보인다.

### 새 낱말(문서 꾸러미의 `ux.md`로)

- `원격 경로를 받지 않음 {path}`
- `연결 검토 취소`
- `벤치를 닫지 않음`
- `실행 패널 없음`
- `다른 갈래의 처리에 닿은 조작`
- `사실을 쓰지 못함: {글}`
- `대상 · 벤치 실행`, `대상 · 시뮬레이션 실행`: 이유로도 쓴다
- `테스트 {name}`, `태그 {name}`: 벤치 실행 확인의 행

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **시험이 없는 결함.** 「이 회차에 시험을 두지 못한 것」을 이 판에서 받을지, 시험을 더할 회차를 둘지 판정해 달라.
2. **`hbs_runs.md`의 한 줄.** 회차 3에서 넘긴 `StartedByRecord`의 다시 내보내기를 문서 꾸러미로 넘겨 달라.

REPORT AIC-P 7d6f13ece46d77d8f2351b025aaa616e7f332673 gate=FAIL

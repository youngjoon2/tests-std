# FX-STOP 보고
- rev: 16 | package: FX-STOP | status: done
- branch: pkg/FX-STOP | commit: a1489640e4cb1c1dc0c76ac934a0732c3f0b9b6d | gate: PASS

수정 회차 1(`fix.md`, reviewed_commit 5920b442)의 보고다. 앞 회차의 커밋 5920b442f289d971006b0afdaa0908054cf98a4a는 다시 쓰지 않았고, 그 위에 커밋 하나(a1489640)를 더했다.

## 변경 요약

**F1 [주요] `docs/interfaces/hbs_cli.md`의 병합 충돌: 고침.**
- FX-STOP 절을 파일 끝에서 7장의 끝으로 옮겼다. 자리는 7.4절 뒤, 「8. 메시지 표」 앞이고 이름은 `### 7.5 FR 수정 FX-STOP (판정 96, D-1, GEN-X-08·GEN-R-18의 몫, FR-GAP-7의 콘솔 몫, FR-FNB-13)`이다. 이 절이 다루는 7.1·7.2절 곁이다.
- 본문 다섯 문단(결과 줄, 종료 코드, 기록 머리의 경로, 제어 상실의 원인, safe order 거부의 안내)과 시험 문단은 바이트 그대로다. 7.1·7.2·22.5절 표의 FX-STOP 행도 그대로다.
- 절 머리에 한 문단을 더했다. 이 절이 결과 줄 밖의 것도 모은다는 것, FX-STOP 앞에 쓴 절(6.2, 6.3, 7.1, 20.8, 22.5, 뒤의 「FR 수정 FX-CLI」 절)과 다르면 이 절이 맞다는 것, 그 FX-CLI 절의 「제어 줄의 결함(FR-FNB-13)」이 남긴 것을 이 절의 「제어 상실의 원인」이 닫았다는 것이다.
  - 이유: 절이 파일 끝에 있을 때는 FX-CLI 절보다 뒤라서 나중 글로 읽혔다. 자리를 앞으로 옮기면, 「앞 절과 다르면 이 절이 맞다」고 적은 FX-CLI 절의 「`ControlLoss`에 갈래가 더 필요하다. 바꾸지 않았다」가 이 절을 뒤집는 것처럼 읽힌다. FX-CLI 절은 고치지 않았다. 그 문단은 main의 FX-CLI2 삽입 바로 위에 있어, 고치면 충돌이 다시 날 수 있다.
- 다른 문서가 이 절을 부르는 말은 「`hbs_cli.md` FX-STOP 절」이다(`hbs_engine.md` 1433행, `hbs_record.md` 1182행). 절 이름에 FX-STOP이 남아 있어 고치지 않았다.
- 확인한 것:
  - 이 커밋 뒤 `hbs_cli.md`의 마지막 40줄은 base d644c1ef와 바이트가 같다. main의 FX-CLI2 절은 바로 그 자리에 붙는다.
  - 조율 worktree를 건드리지 않고 스크래치 폴더에서 `git merge-file`로 세 갈래 병합을 해 봤다(base d644c1ef, 이 가지, main f3d0fae3). 새 커밋은 충돌 0개로 합쳐진다. 합친 글의 절 차례는 7.5 FX-STOP, …, 「FR 수정 FX-CLI」, 「FR 수정 FX-CLI2」다. 같은 방법으로 앞 커밋 5920b442를 합치면 충돌이 하나 난다.
  - base 뒤 main과 이 가지가 함께 바꾼 파일은 둘뿐이다. 하나는 `hbs_cli.md`이고, 다른 하나인 `crates/hbs_cli/tests/hbs_cli.rs`(main은 `mod fx_cli2;`, 이 가지는 `mod fx_stop;`)도 `git merge-file`로 충돌 없이 합쳐진다.
- 이 회차에 바꾼 파일은 `docs/interfaces/hbs_cli.md` 하나다. 코드, 시험, fixture는 그대로다.

아래 표와 절은 앞 회차(커밋 5920b442)의 내용 그대로다. `hbs_cli.md`의 절 자리와 gate 출력만 새로 적었다.

| 지적 | 한 일 | 시험(잡는 변이: 고치기 전 코드에서 실패하는 것) |
|---|---|---|
| FR-FNA-2 (D-1) | 고침. 기록 판 2에 두 줄을 더했다. 사람의 정지 줄 `stop`과 돌지 않은 선택 테스트의 줄 `not_run`이다. 엔진은 받아들인 첫·두 번째 Stop(실행 정지, 디버그 Stop, Ctrl+C)마다 `stop` {kind, step?, at, clock}을 쓴다. 정지로 걷기가 끝나면 아직 들어가지 않은 선택 테스트마다 `not_run` {step, title, reason `stopped`}을 쓴다. 접기는 이렇게 한다: 끊긴 테스트는 `중단`이고 정지의 종류가 `TestResult::stopped`에 남는다. 돌지 않은 테스트는 `RunResult::not_run`에, 정지는 `RunResult::stops`에 둔다. 정지가 있는 기록은 종료 코드 2다. 정지가 파일 준비를 끊으면 그 파일의 테스트는 파일 준비 실패가 아니라 돌지 않은 테스트다 | `hbs_record`의 `stop::*` 일곱:<br>- `a_first_stop_in_the_body_aborts_the_test_with_its_kind_and_leaves_the_next_one_unrun`<br>- `a_stop_in_the_setup_aborts_the_test_and_fails_no_setup`<br>- `a_first_stop_in_the_teardown_cuts_nothing_and_a_second_one_fails_the_cleanup`<br>- `a_second_stop_in_the_body_is_the_reason_of_the_aborted_test`<br>- `a_stop_in_a_file_setup_aborts_its_root_and_fails_no_file_setup`<br>- `a_stop_without_a_position_changes_no_test_and_folds_exit_2`<br>- `a_stop_at_a_call_not_entered_yet_stands_in_its_open_scope`<br>`hbs_engine`: `stage_three::fx_stop::*` 넷, `debug::a_debug_stop_at_a_breakpoint_is_the_stop_line_of_any_run`.<br>`hbs_cli`: `run::stop::a_first_stop_of_hbs_run_is_shown_folded_and_exported`, `run::stop::a_second_stop_of_hbs_run_is_shown_folded_and_exported`, `fx_stop::a_second_run_stop_of_the_engine_mode_records_both_stops_and_folds_aborted`, `fx_stop::a_debug_stop_of_the_real_simulator_records_the_stop_and_the_unrun_test_and_exports_them`.<br>변이: 옛 코드는 stop 줄도 not_run 줄도 쓰지 않았다. 그래서 끊긴 테스트는 미평가나 통과, 종료 코드는 0이었고, 둘째 테스트는 결과와 보고에서 사라졌다. 각 시험의 stop·not_run 단언, 종료 코드, 손 기준 보고가 이것을 잡는다 |
| FR-FNA-3 | 고침. `hbs_record.md` 6.5절 규칙 8을 정지에 넓혔다. 정지가 준비나 본문을 끊은 열린 범위에서는, 들어가지 않은 범위 아래의 `not_evaluated` 줄을 앞선 실패가 없어도 받는다. 준비 문맥의 그 줄은 준비 실패를 세우지 않는다. 정지의 위치가 아직 들어가지 않은 `step`이나 `call`을 열려던 노드면, 그 정지는 가장 가까운 열린 범위에 선다(디버그 중단점이 그룹 호출 앞에 멈춘 경우). 같은 자리 규칙을 `control_lost`의 위치에도 쓴다 | `hbs_record`: `stop::a_first_stop_in_the_body_…`(들어가지 않은 step의 줄), `a_stop_in_the_setup_…`, `a_stop_in_a_file_setup_…`, `a_stop_at_a_call_not_entered_yet_…`.<br>`hbs_engine`: `fx_stop::a_first_stop_records_itself_cleans_up_and_leaves_the_next_test_unrun`(엔진이 쓴 들어가지 않은 step의 줄이 접힌다), `debug::a_debug_stop_…`.<br>변이: 옛 접기는 이 기록들을 `Misplaced`로 거부했다. 엔진 디버그 시험의 첫 실행에서 `Misplaced { n: 4 }`로 확인했다 |
| FR-FNB-13 (FX-CLI 요청 2) | 고침. `ControlLoss::ProtocolFault`(철자 `protocol_fault`)를 더했다. 입력이 열린 채 엔진 제어가 받을 수 없는 줄이 오면 이 원인으로 기록한다(JSON 아님, UTF-8 아님, 줄 길이 넘침, 묻지 않은 응답 등). 쓰기 실패는 `output_failed`, 입력의 끝(EOF, 읽기 실패, 끝에서 잘린 마지막 줄)은 `eof` 그대로다(`engine_control.rs`의 `control_loss`). 판 1 기록에서는 이 철자에 자리가 없다 | `hbs_cli`: `fx_stop::a_wrong_control_line_is_recorded_as_a_protocol_fault`(묻지 않은 응답 한 줄 뒤 기록의 원인과 진단 줄).<br>`hbs_wire`: `stop_lines::*`.<br>`hbs_record`: `stop::the_lines_of_a_stop_have_no_place_out_of_their_version_or_turn`, `stop::the_tables_of_a_stop_are_closed`.<br>변이: 옛 코드는 `eof`로 기록했다 |
| GEN-X-08 (콘솔 몫, FX-ENG1 요청 3) | 고침. `hbs run` 결과 줄의 첫 줄이 실행의 DUT 프로필이다: `[<단계>] DUT 프로필: <이름>`, 실행 하나에 한 번 | `output::tests::a_stopped_run_shows_its_profile_…`, 그리고 stdout을 견주는 기존 시험 전부(`scenarios`, `streams`, `results`, `headers::refusals`가 프로필 줄을 기대하게 고쳤다).<br>변이: 프로필 줄이 없으면 이 시험들이 실패한다 |
| FR-GAP-7 (콘솔 몫) | 고침. 노드 오류마다 `[<단계>] 노드 오류: <위치> (<phase>: <원인>[ · <글>])` 줄을 낸다(`RunResult::node_errors`) | `output::tests::a_stopped_run_shows_its_profile_its_cut_and_unrun_tests_its_stops_and_node_errors`.<br>변이: 옛 결과 줄에는 노드 오류가 없다 |
| GEN-R-18 (기록 몫, FX-ENG1 요청 4) | 고침. 기록 머리의 `inputs[].path`는 프로젝트 뿌리(A2) 아래면 뿌리에 대한 상대 경로이고 가름표는 `/`다. 뿌리 밖이거나 프로젝트가 없으면 받은 글 그대로다(`run_inputs::header_path`, `run::project_root`) | `run_inputs::tests::a_header_path_is_from_the_project_root_or_as_received`.<br>다음 기존 시험의 기대를 판단대로 바꿨다: `headers::the_type_files_are_the_files_of_the_pack_folders_the_registry_was_built_from`, `run_digests::the_common_collector_matches_the_hand_hashed_import_run`, `streams::example::a_file_scope_that_went_wrong_is_on_the_result_lines`.<br>변이: 옛 코드는 받은 절대 경로나 `tests\x.hbt`를 그대로 썼다 |
| FX-ENG1 요청 2 (FR-FNA-28의 남은 몫) | 고침. `safe_order_incomplete`의 `subject`를 영어 기록 글로 바꿨다. `safe_order_interleaved`의 `subject`에서는 할 일의 문장을 뺐다. 사전 점검 줄은 subject 뒤에 ` · `와 할 일을 콘솔 언어로 붙인다(`load_text::refusal_spelling_in`) | `load_text::tests::a_safe_order_refusal_says_what_to_do_in_the_console_language`(두 언어), `streams::safe_order::partial_safe_order_is_a_recorded_preflight_refusal_before_the_first_plan`(기록과 stderr), `hbs_engine`의 `stage_three::control::incomplete_order_depends_on_the_opened_routing`.<br>변이: 옛 글은 한국어 고정이고 안내가 없다 |

이의는 없다.

**판 2와 판 1.**
- `RECORD_VERSION`은 2다. 접기는 판 1과 판 2를 모두 읽는다. 시험은 `hbs_record`의 `fold::the_record_version_is_2_and_version_1_is_still_read`와, 판 1 기준 기록을 접는 기존 시험 전부다.
- 저장소의 기준 기록(판 1)은 바이트를 바꾸지 않았다.
- 판 1 기준과 새로 쓴 기록을 견주는 `hbs_cli` 시험은 `support::reissued_header`를 거친다. 이 도우미는 머리의 `record` 한 멤버만 손 기준(`fixtures/s7/stop/record-version.cases`)대로 바꿔 견준다.

**수용 기준 1, 실행 종류별 시험.**

| 실행 | 시뮬레이션 | 재생 상대 |
|---|---|---|
| 첫 정지만 | `hbs_engine` `fx_stop::a_first_stop_…`(쌍둥이), `a_stop_in_the_setup_…`, `a_stop_in_the_file_setup_…` | `hbs_cli` `run::stop::a_first_stop_of_hbs_run_is_shown_folded_and_exported`(`hbs run` 콘솔, 종료 코드, JUnit·CSV 손 기준) |
| 두 번째 정지까지 | `hbs_engine` `fx_stop::a_second_stop_…`(쌍둥이) | `hbs_cli` `run::stop::a_second_stop_…`(첫 정지와 같은 넷), `fx_stop::a_second_run_stop_of_the_engine_mode_…`(엔진 모드) |
| 디버그 Stop | `hbs_cli` `fx_stop::a_debug_stop_of_the_real_simulator_…`(실제 `hbs-sim.exe`, 엔진 모드, `hbs export`의 JUnit·CSV 손 기준), `hbs_engine` `debug::a_debug_stop_…` | 아래 "남은 것" |

## 수용 기준별 근거

- **공통 4절 1.** 위 표다. 시험은 모두 핵심 gate의 선택에서 돈다: 소유 크레이트 hbs_record, hbs_wire, hbs_engine, hbs_cli와 범위의 크레이트 항목.
- **공통 4절 2.** 판단 D-1이 걸린 계약 문서를 바꿨다.
  - `hbs_record.md`: "기록 판 2" 절을 새로 쓰고, 2절 표면, 6.1절 판, 7절 2행, 20.2 철자, 내보내기 판 2 절을 고쳤다.
  - `hbs_wire.md`: FX-STOP 절.
  - `hbs_engine.md`: 17.11, 17.12, FX-ENG1 절의 D-1 항목, FX-STOP 절.
  - `hbs_cli.md`: 7.1 표, 7.2 표, 22.5 표, 7.5절(FX-STOP 절. 수정 회차 1에서 파일 끝에서 옮겼다).
  - `docs/spec/scenario-and-export.md`: 확인 표.
- **공통 4절 4.** 핵심 gate PASS(아래).
- **지시 1.** 각 실행에서 기록이 접힌다(`complete`, fold 성공). 끊긴 테스트는 `중단`과 이유, 돌지 않은 선택 테스트는 `미평가(정지)`, 종료 코드는 2다. JUnit·CSV·`hbs run` 콘솔이 같은 사실을 보인다.
  - 재생 상대의 두 실행은 콘솔과 보고를 한 시험에서 본다.
  - 실제 시뮬레이터의 디버그 Stop은 기록, `run.finished`, `hbs export`로 본다.
- **지시 2.** 판 1 기록을 지금처럼 접는 시험이 그대로 돈다. `hbs_record`의 `fold::every_scenario_record_folds_to_its_result_and_exit`, `stage_two_runs`, `incremental` 등이고, 손 기준은 모두 판 1이다.
- **지시 3.** `fx_stop::a_wrong_control_line_is_recorded_as_a_protocol_fault`.

## 설계 결정과 이유

- **줄의 꼴.** `stop`은 {`kind`, `step`?, `at`, `clock`}, `not_run`은 {`step`, `title`, `reason`}이다. 돌지 않은 테스트는 `enter`·`leave` 쌍이 아니라 별도 줄이다. 이유는 둘이다.
  - 들어가지 않은 테스트를 들어간 것처럼 적지 않는다.
  - `TestResult::verdict`가 `미평가(정지)`를 지니려면 `hbs_schema::NotEvaluatedReason`에 갈래가 있어야 하는데, 그 크레이트는 범위 밖이다.
  그래서 결과도 `RunResult::not_run`이라는 별도 목록이고, 이유는 `hbs_record::NotRunReason`(`stopped`)이다.
- **정지의 위치와 끊음.** 접기는 정지 줄의 위치로 무엇이 끊겼는지 정한다(`control_lost`와 같은 규칙).
  - 준비·본문이면 `Aborted`다.
  - 정리 중의 첫 정지는 아무것도 끊지 않는다. 정리는 이어진다.
  - 정리 중의 두 번째 정지는 정리 실패(`second_stop`)다.
  - 엔진은 해제 중, watch를 닫는 중, 걷기 밖에서는 위치를 쓰지 않는다. 그때 정지는 아무 테스트도 끊지 않는다.
  - 테스트의 이유는 그 테스트의 준비·본문에 온 마지막 정지다. 두 정지가 다 본문에 오면 `second_stop`이다.
- **종료 코드.** 정지가 있으면 2다. 정리 중이나 끝 안전화 중의 정지라 끊긴 테스트가 없어도 그렇다. 실행이 사람의 정지로 끝났기 때문이고, `RunEnd::Interrupted`와 같은 판단이다.
- **판.** 머리를 쓸 때는 정지가 있을지 모르므로 모든 기록이 판 2다. 판 1의 줄은 바이트가 그대로여서 기준 기록을 다시 쓰지 않았다. 견줄 때 `record` 한 멤버만 손 기준대로 바꾼다(`fixtures/s4/frozen-product/header.cases`와 같은 꼴). 판 2 전용 줄은 판 1 기록에서 `Misplaced`다.
- **내보내기 판.** 지시 4대로 새 열 없이 판 2의 열에 싣는다: 끊긴 테스트의 `reason`, 돌지 않은 테스트의 행, `[run]`의 이유.
- **건너뛰는 테스트.** `duts`·`needs`로 건너뛰는 테스트는 정지 뒤에도 건너뜀이다. 정지가 그 테스트가 돌지 않은 이유가 아니기 때문이다.
- **엔진 안의 사유.** 걷기의 `Stop::Person`은 끊은 부분을 오류와 같은 줄로 쓴다(`earlier_error` 미평가, `stopped_on_error`). 다만 파일 준비를 끊었을 때 그 파일을 실패로 보지 않는다.
- **결과 줄의 차례.** 프로필, 무장 거부, 모델 없음, 테스트(와 계획 위치 줄), 돌지 않은 테스트, 파일 범위, 정리 실패, 노드 오류, 정지, 끝 상태, 폴더 순이다. 결과를 먼저, 원인을 뒤에 둔다.
- **머리 경로.** 뿌리는 A2와 같은 `find_project`로 `run.rs`에서 다시 찾는다. 적재기 `loader.rs`는 FX-CLI2 범위라 뿌리를 넘기지 않기 때문이다. 경로는 구성 요소 그대로 견준다. 뿌리와 다른 대소문자로 적은 경로는 받은 글로 남는다.
- **제어 상실의 원인.** 제어 통로의 사건마다 한 함수(`control_loss`)가 원인을 정한다. 끝에서 잘린 마지막 줄(`UnterminatedLine`)과 읽기 실패는 입력의 끝이라 `eof`로 두었다.

**화면 라벨**(상태 낱말이 아니다. 영어/한국어):
- `DUT profile` / `DUT 프로필`
- `Stop` / `정지`, `Second stop` / `두 번째 정지`: 정지 줄의 이름이고, `중단(…)`·`미평가(…)`의 이유다
- `No position` / `위치 없음`
- `Node error` / `노드 오류`
- 사전 점검의 안내:
  - `Write every role the run opens in safe_order, the roles of each device together` / `이 실행이 여는 역할을 모두 safe_order에 적는다. 한 장비의 역할은 붙여 적는다`
  - `Write the roles of each device together in safe_order, the roles it leaves out included` / `safe_order에 장비마다 그 장비의 역할을 붙여 적는다. 빠진 역할도 함께 적는다`

상태 낱말은 ux 3절의 것만 썼다(`중단`/`Aborted`, `미평가`/`Not evaluated`). 새 상태 낱말은 짓지 않았다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1808 file(s) from 41 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 663 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택: 바뀐 파일의 소유 크레이트 [hbs_cli, hbs_engine, hbs_record, hbs_wire], 범위의 크레이트 항목 [hbs_cli, hbs_simhost, hbs_engine_client], 바뀐 fixture를 읽는 크레이트 [hbs_cli].
- 위 출력은 수정 회차 1의 실행이다. 작업 트리는 커밋 a1489640과 같았고, 그 상태로 커밋했다. 전체 로그는 `D:\hbstudio-wt\n1\target\gate-fxstop-fix1.log`다. 앞 회차의 로그는 `D:\hbstudio-wt\n1\target\gate-fxstop-3.log`다.
- 앞 회차에 G 차선 소비자 `hbs_runs`, `hbs_view_results`를 `cargo check --all-features --tests`로 컴파일했고 통과했다. 이 회차는 코드를 바꾸지 않아 다시 돌리지 않았다.

## 계약과 다른 점, 남은 것

- **끊긴 테스트 안의 판정 줄 이유.** 정지가 끊은 판정 줄의 미평가 이유는 `earlier_error`(앞의 오류) 그대로다. 오류가 없었으므로 이 이유는 정직하지 않다. `stopped`로 쓰려면 `hbs_schema::NotEvaluatedReason`에 갈래가 필요한데, 그 크레이트는 범위 밖이다(요청 1). 테스트의 판정과 이유, 돌지 않은 테스트의 이유는 새 기록 줄과 결과 필드가 진다.
- **영어 결과 줄.** 새 결과 줄의 영어 글은 코드에 짝(`console_format!`, `label`)으로만 있다.
  - 단위 시험은 프로세스 하나의 언어(한국어)로 돈다.
  - 정지한 `hbs run`을 프로세스로 띄워 `--lang en`으로 보려면 콘솔 사건을 합성해야 해서 그런 시험은 두지 않았다.
  - 프로필 줄은 한국어 프로세스 시험이 본다.
- **실제 시뮬레이터의 첫·두 번째 정지(디버그가 아닌 실행).**
  - 가상 시간이라 실행 중간에 정지를 넣을 사건이 없다.
  - 그래서 엔진의 쌍둥이(`hbs_engine` 시험의 시뮬레이터 모델)와 재생 상대로 시험했다. 실제 `hbs-sim.exe`는 디버그 Stop(중단점이라는 사건)으로 시험했다.
  - 재생 상대의 디버그 Stop은 두지 않았다. 디버그 시작에는 입력 다이제스트를 손으로 적어야 하는데, 그런 기준이 있는 실행(`suite`)이 실제 시뮬레이터용이다.
- **화면.** `hbs_runs`, `hbs_view_results`는 고치지 않았다(FX-UI2c의 몫).
  - 컴파일은 깨지지 않는다. `EventBody`는 `#[non_exhaustive]`이고, 새 결과 필드를 구조체 식으로 짓는 곳은 `hbs_cli`의 `output.rs` 시험뿐이었다.
  - 지금 결과 화면은 끊긴 테스트를 이유 없이 `중단`으로 보이고, 돌지 않은 테스트와 정지 줄은 보이지 않는다.
- **fixture.** 기존 기준 파일은 바꾸지 않았고, `fixtures/README.md`에 `s7/stop` 절을 더했다. 새 손 기준은 `fixtures/s7/stop/`에 있다:
  - `two.hbt`
  - `first-stop.csv`, `first-stop.xml`
  - `second-stop.csv`, `second-stop.xml`
  - `debug-stop.csv`, `debug-stop.xml`
  - `record-version.cases`
- **바꾼 기존 시험의 기대.** 모두 판단대로다.
  - 결과 줄의 프로필 줄: `tests/support`의 `result_lines`, `profile_line`; `scenarios`, `streams`, `results`, `headers::refusals`
  - 머리의 상대 경로: `headers`, `run_digests`, `streams::example`
  - safe order 글: `streams::safe_order`, `hbs_engine` `stage_three::control`
  - 기록 판: `hbs_record`의 `fold`, `properties`, `stage_three`; `hbs_wire`의 `pin`
  - `hbs_record` fixtures의 판: `REFERENCE_RECORD`
- **시험 운전기.** `hbs_engine`의 `tests/stage_three/fx_eng1.rs`에서 `Drive`와 `control`을 `pub(super)`로 열었다. `fx_stop.rs`가 같은 운전기를 쓴다.
- **소유자 확인 필요.** 없음.

## 의존성과 lock 변경

없음.

보호 경로는 범위가 허용한 `tools/policy/wire-fields.txt`에만 손댔다. 줄 종류 `not_run`을 더했다. `wire-keys.txt`는 그대로다: 새 멤버 이름은 모두 이미 있는 일반 이름이다.

## 리드에게 요청

1. **`hbs_schema::NotEvaluatedReason::Stopped`.** 정지가 끊은 판정 줄과 돌지 않은 테스트의 이유를 판정 쪽에서 `미평가(정지)`로 지니려면, 범위 밖인 `hbs_schema`의 `NotEvaluatedReason`에 `stopped`가 있어야 한다.
   - 그 갈래가 생기면 엔진이 끊은 줄을 `not_evaluated`(`stopped`)로 쓸 수 있다. 기록 판 2의 철자 표를 넓히는 작은 계약 변경이다.
   - 열거가 `#[non_exhaustive]`라 다른 크레이트의 컴파일은 깨지지 않는다.
2. **"안전 상태로"와 제어 상실.** 다음 실행은 지금도 남은 선택 테스트를 기록에 남기지 않는다:
   - `SessionControl::Safety`로 끝난 실행(화면의 "안전 상태로", 콘솔 창 닫기)
   - 제어 상실이나 포트 상실로 끝난 실행
   판단 D-1은 사람의 Stop만 정했다. 같은 `not_run` 줄에 이유를 더할지 판단을 바란다.
3. **FX-UI2c.** 결과 화면이 다음을 보이게 한다: `TestResult::stopped`(중단의 이유), `RunResult::not_run`(미평가(정지) 행), `RunResult::stops`, `RunResult::node_errors`.
4. **`engine_control.rs`의 `protocol_message`.** FX-CLI 요청 4의 이 글(제어 통로 세부, 한국어 고정)이 남았다. FX-CLI2 지시는 `engine_control.rs`를 뺐고, 이 지시에도 없었다.
5. **gate의 시험 실행 파일.** FX-ENG1·FX-CLI의 요청과 같다. 새 worktree에서는 `hbs_cli`의 `gate::crash`와 t32 시험에 필요한 `hbs-adapter-rig.exe`, `hbs-driver-t32.exe`를 먼저 지어야 했다(`.\tools\cargo.ps1 build --locked --all-features -p hbs_driver_t32 -p hbs_adapter --bins`).

REPORT FX-STOP a1489640e4cb1c1dc0c76ac934a0732c3f0b9b6d gate=PASS

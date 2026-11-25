# FX-ENG1 보고
- rev: 16 | package: FX-ENG1 | status: done
- branch: pkg/FX-ENG1 | commit: 42c9591e8ca14859973673959bad49e78d874d34 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

| 지적 | 한 일 | 시험 |
|---|---|---|
| FR-FNA-1 [차단] | 고침. 정리 중 `ControlLost`가 일시 정지와 걸린 정지 요청을 풀고 `Pause(resumed)`를 쓴다. 걸린 대기와 교환은 그대로 두고, 남은 정리와 끝 안전화를 잇는다(`session_run.rs`, `control.rs`의 `end_pause`) | `stage_three::fx_eng1::a_control_loss_while_paused_in_a_teardown_finishes_the_cleanup_and_the_safing`(시뮬레이션과 연습 세션) |
| FR-FNA-8 | 고침. 사전 조건·신원 읽기의 답 뒤에 `Admitted::next`가 무장 변경으로 거부하면, 엔진 오류(`ContextMismatch`) 대신 거부된 동작 줄(`effect_refused`)을 쓰고 그 부분의 규칙대로 잇는다(`walk.rs`의 `action_step`). `Undeclared`만 전처럼 오류다 | `stage_three::fx_eng1::a_control_loss_during_a_teardown_precondition_read_refuses_the_action_and_goes_on` |
| FR-FNA-2 | 범위 밖이라 요청. 요청 1 | 없음 |
| FR-FNA-3 | 범위 밖이라 요청. 원인이 FNA-2와 같다. 요청 1 | 없음 |
| FR-FNA-6 | 고침(`ladder.rs`).<br>(a) 재시작 회차의 확인 읽기는 읽은 그대로 끝 상태가 된다. `failed`는 `failed`다.<br>(b) 답은 왔지만 확인할 수 없는 확인 읽기(약한 출처, 필드 없음, 모름 낱말)는 사다리를 오르지 않는다. 표대로 `commanded`나 `unknown`이고, `commanded`면 통전 기록부를 지령됨에서 지운다.<br>(c) 재시작 회차에서 한 장비의 안전 요청이 실패해도 다음 장비는 안전 요청과 확인 읽기를 받는다. 실패한 장비만 T2 뒤 `unknown`이다. 앞 회차에서 끝 상태를 얻은 역할은 다시 읽지 않는다 | `a_confirm_read_on_a_weak_origin_ends_commanded_without_the_ladder`, `a_failed_confirm_read_climbs_the_ladder_once_and_stays_failed`, `a_failed_safe_request_on_the_restarted_round_does_not_block_the_next_device` |
| FR-FNA-7 | 고침. 안전 위치가 있는 역할이 위치 동작과 다른 `released_by` 해제를 끝 안전화에 지녔거나, 실행 중 그 해제가 `done`이었다고 하자. 그러면 끝 상태는 위치의 확인과 해제 몫(안전 답의 지령) 가운데 약한 쪽이다(`judge::weaker`, `run.rs`의 `end_states`와 `released_unread`). 위치가 확인되어도 `commanded`다 | `a_release_the_confirm_read_does_not_read_ends_commanded` |
| FR-FNA-24 | 고침. 일시 정지 중에 `serve`가 현재 노드의 줄(창, `wait until`)을 표본하지 않고 `watch`만 읽는다(`walk.rs`) | `a_paused_wait_until_does_not_read_while_the_watch_does` |
| FR-FNA-26 | 고침. 0으로 선언한 EOF 종료 기한과 latency 한도는 빠진 선언처럼 예산 알 수 없음이고, 무장은 `safety_bound_unknown`으로 거부된다(`session.rs`의 `worst`) | `stage_three::arming::malformed_session_routes_and_unknown_safety_budgets_cannot_arm`의 `eof_zero`, `latency_zero` 사례 |
| FR-FNA-27 (D-9) | 고침. 한 장비의 두 역할 사이에 다른 장비의 역할이 끼면 접속점과 상관없이 `safe_order_interleaved`로 거부한다. 서로 다른 두 장비 사이에 다른 접속점의 역할이 끼는 것은 허용한다(`safe_order.rs`). 손 기준 `safe-order.cases`는 판 2다 | `stage_three::control::safe_order_rejects_a_device_split_by_a_role_of_another_device`, `hand_safe_order_reference_agrees_with_the_public_validator` |
| FR-FNA-28 엔진 몫 | 일부 고침, 일부 요청. `safe_order_interleaved`의 `subject`와 무인 허가 `pack_not_allowed`의 자세한 것은 기록 글이다. 엔진의 다른 자세한 것처럼 영어로 썼다. `safe_order_incomplete`는 요청 2 | `stage_three::arming::a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it`, 위 safe order 시험 |
| FR-VER-13 | 고침. 내보내기 판 2.<br>- 실패·판정 불가·오류 테스트에 결정한 줄을 싣는다: `evidence_line`, 입력 사본의 그 줄(`expected`), 기록된 `observed`와 `origin`.<br>- 시뮬레이션에 `dut_model`(`none` 또는 모델 다이제스트)을 싣는다.<br>- `LineResult::evidence`를 더했다 | `hbs_record` `export::a_failed_test_exports_its_line_value_and_origin_in_both_formats`, `export::the_dut_profile_and_a_missing_model_are_in_both_formats` |
| GEN-X-08 | 내보내기 몫은 고침. 기록 머리의 DUT 프로필 이름과 다이제스트(`dut`, `dut_digest`)를 JUnit 속성과 CSV 열로 싣는다. `hbs run` 결과 줄 몫은 요청 3 | `export::the_dut_profile_and_a_missing_model_are_in_both_formats` |
| GEN-R-18 | 고침. `id`가 없는 테스트의 classname과 `file`은 경로를 쓴 꼴에 기대지 않는다: 가름표는 `/`, `.` 마디는 빼고, `..`는 앞 마디를 지운다. 절대 경로는 싣지 않고 입력 다이제스트로 이름 붙인다. 기록 쪽 몫은 요청 4 | `export::a_file_path_is_exported_the_same_however_written_and_never_as_an_absolute_path` |

**변이 확인.**
- `crates/hbs_engine/src`의 바뀐 아홉 파일만 기준 커밋 그대로 되돌리고 시험을 돌렸다.
- 새 엔진 시험 일곱, 바뀐 safe order 시험 둘, 0 기한 사례, `pack_not_allowed` 글 시험이 모두 실패했다.
  - FNA-8: `ContextMismatch { role: "main" }`
  - FNA-1: 실행이 끝나지 않는다.
  - FNA-6 (a): `failed` 대신 끝 상태가 없다.
  - FNA-7: `[Confirmed]`
  - FNA-24: 정지 중에 `wait until`을 읽는다.
- 확인한 뒤 새 코드로 되돌려 놓았다.
- 내보내기 시험은 판 1 코드에서는 되돌려 돌리지 않았고 코드로만 판단했다. 판 1에는 `evidence_line`, `dut`, `dut_model`이 없고 경로 글을 그대로 내보내므로 이 시험들이 실패한다.

## 수용 기준별 근거

- 공통 4절의 1: 지적마다 고쳤거나(시험이 있다) 요청했다. 위 표.
- 공통 4절의 2: D-9는 `hbs_engine.md` 17.9절과 손 기준 판 2로 바뀌었다. D-1은 고치지 않았다(요청 1).
- 공통 4절의 4: 핵심 gate PASS(아래).
- 지시 1(FNA-1, FNA-8): 정리 중 제어 상실 뒤에도 남은 정리가 끝난다(`main.off`가 불리고 `done`). 그 뒤 끝 안전화를 거쳐 `Finished(Interrupted)`로 간다. 시뮬레이션(쌍둥이 포트)과 연습 세션 둘 다 시험한다. `hbs_cli`의 재생 상대 대본 시험은 범위 밖이라 더하지 않았다.
- 지시 2(FNA-2, FNA-3, D-1): 충족하지 못했다. 요청 1.

## 설계 결정과 이유

- **FNA-1.** 정지를 풀 때 걸린 `Wait`는 지우지 않는다. 지우면 호스트가 이미 받은 대기의 답이 "no wait is outstanding"으로 거부된다(첫 시도에서 `fault_positions` 시험이 이것을 잡았다). `resumed` 줄은 정지가 실제로 걸려 있었을 때만 쓴다.
- **FNA-6.**
  - 첫 회차에서 사다리를 오르는 것은 `failed`와 답이 오지 않은 읽기뿐이다.
  - 답은 왔지만 확인할 수 없는 값은 재시작해도 더 읽을 수 없다. 그래서 그 장비의 최선으로 본다(설계 7장).
  - 재시작 회차는 사다리의 마지막이므로 그 회차의 읽기가 끝 상태가 된다.
  - 실패한 장비는 17.9절 표의 wait_t2를 그대로 지키되, 같은 접속점의 다른 장비를 다 처리한 뒤에 기다린다(`Lane::failed_until`).
- **FNA-7.** 해제 몫은 5.7절 표의 "쓸 수 없음" 행으로 정한다. 강도 차례는 실패 > 알 수 없음 > 지령됨 > 확인됨이다.
- **FNA-26.** 세션 열기는 거부하지 않는다. 대신 무장을 `safety_bound_unknown`으로 거부한다. 빠진 선언과 같은 길이다.
- **FNA-28.** `subject`와 `Detail.text`는 기록 데이터라서 화면 언어를 따라 바뀌면 안 된다(설계 7장). 화면 언어로 옮기는 것은 철자(`kind`)를 보여 주는 쪽의 몫이다.
- **FR-VER-13.**
  - 결정한 줄은 판정이 테스트의 판정과 같은 첫 판정 줄이다. 판정 줄이 없는 오류에는 근거를 지어내지 않는다.
  - 값의 글은 기록 철자를 따른다.
  - 필드를 `RunResult`가 아니라 `LineResult`에 더했다. `RunResult`는 `hbs_runs`와 `hbs_cli` 시험이 구조체 식으로 짓기 때문이다.
  - 근거는 실패·판정 불가·오류 줄에만 둔다.
- **GEN-X-08.** 머리의 `dut`(이름, 잎 프로필의 다이제스트)를 그대로 싣는다.
- **GEN-R-18.** `export`의 인자로는 프로젝트 뿌리를 알 수 없다. 그래서 상대 경로는 꼴만 맞추고, 절대 경로는 싣지 않고 다이제스트로 바꾼다. 뿌리를 짐작해서 경로를 잘라 내지 않는다.
- 새 화면 라벨과 사람용 글은 없다. 새로 더한 속성·열 이름(`dut`, `dut_digest`, `dut_model`, `evidence_line`, `expected`, `observed`, `origin`)과 값 `none`은 기계 철자다.

## gate 출력

```
[gate] Note: unresolved readers [hbs_bench] selected: 14 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1637 file(s) from 38 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 593 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

선택(Selection): owners [hbs_cli, hbs_engine, hbs_record], crate entries [hbs_cli, hbs_run_store, hbs_simhost], 그리고 바뀐 fixture를 읽는 크레이트. 전체 로그는 `D:\hbstudio-wt\n1\target\gate4.log`.

## 계약과 다른 점, 남은 것

- D-1(FNA-2, FNA-3)과 지시의 수용 기준 2가 남았다. 요청 1.
- `hbs_engine.md`: 17.2, 17.3, 17.9절의 행을 고치고, 끝에 "FX-ENG1" 절을 더했다. 17.11절과 17.12절은 D-1 계약 변경 때 바꿀 문장이라 그대로 두었다.
- `hbs_record.md`: 2절에 `LineResult`/`LineEvidence`를 더하고, "내보내기 판 2" 절을 새로 썼다. 판 2 절은 FR-VER-13, GEN-X-08, GEN-R-18을 담는다.
- 그 밖의 문서: `docs/spec/scenario-and-export.md`의 확인 표에 두 행을 더했다. `safety-gate.md`의 G1 표 아래에 새 시험 목록을 적었다.
- 바꾼 기존 fixture:
  - `fixtures/s3/adapter/safe-order.cases`: 판 1→2. 한 사례의 기대가 D-9로 바뀌었고 사례 하나를 더했다.
  - `fixtures/s7/export/`의 `bench-end`, `bench`, `no-verdict`, `run-edge`의 xml과 csv: 손으로 판 2로 고쳤다.
  - `fixtures/README.md`의 adapter 표.
  - `hbs_record`의 손 결과 fixture(`results.rs`, `results_b.rs`): 기준 기록의 실패·판정 불가 줄 다섯의 값과 출처를 기록에서 손으로 옮겼다.
- `RECORD_VERSION`은 1 그대로다.
- 소유자 확인 필요: 없음.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **D-1(FNA-2, FNA-3)에는 `hbs_wire`가 범위에 있어야 한다.**
   - 정직하게 쓰려면 새 줄 종류가 필요하다(예: `stop` {종류 `stop`/`second_stop`, `step`?, `at`, `clock`}). 선택했지만 돌지 않은 테스트의 사실도 기록해야 한다.
   - 기존 꼴로는 정직하게 쓸 수 없다.
     - `control_lost`의 이유로 넣으면 사람의 정지가 "제어 상실"로 보인다.
     - `leave.flow`의 새 철자로는 정리 중 정지와 돌지 않은 테스트를 말하지 못한다. 게다가 `leave.reason`은 `hbs_wire`가 `skipped`에만 받는다.
     - "돌지 않음"은 `hbs_schema::Verdict`에도, ux 3절 고정 어휘에도 없다.
   - 필요한 변경:
     - `crates/hbs_wire/src/line_write*.rs`와 `line_read*.rs`, 그리고 `hbs_wire` 시험. `tests/pin`이 `RECORD_VERSION == 1`을 고정한다. 판을 2로 올리면 fold가 판 1도 함께 받아야 한다.
     - "돌지 않음"을 둘 자리에 대한 판단. 새 상태 낱말로 둘 수도 있고, 결과의 별도 목록으로 둘 수도 있다. 다만 `RunResult`에 필드를 더하면 `hbs_runs`와 `hbs_cli` 시험이 깨진다.
   - `hbs_wire`는 같은 물결의 FX-CLI 범위와 겹친다. 물결 2나 별도 계약 변경 꾸러미를 권한다. `hbs run` 콘솔의 정지 표시(`output.rs`)는 그 줄이 생긴 뒤에야 할 수 있다.
2. **FNA-28의 `safe_order_incomplete`.** `crates/hbs_cli/tests/streams/safe_order.rs` 226행이 한국어 `subject`를 기록과 stderr 양쪽에서 바이트까지 고정한다. 이 시험과 함께 영어 기록 글로 바꾸고, `hbs_cli/src/load_text.rs`의 `refusal_spelling_in`이 철자에 맞춰 두 언어 안내를 붙이게 해야 한다(FX-CLI 범위).
3. **GEN-X-08의 `hbs run` 결과 줄은 고치지 않았다.**
   - `output::lines`의 줄을 더하거나 바꾸면 범위 밖의 시험이 깨진다: `crates/hbs_cli/tests/results/mod.rs`의 `a_profile_without_a_model_says_so_first`(96~103행이 stdout 전체를 고정)와 `tests/scenarios/mod.rs`.
   - 또 `run.rs` 923행은 `header.inputs`만 넘기고 프로필 이름을 넘기지 않는다. 서명을 바꾸려면 `run.rs`를 고쳐야 한다.
   - 그 시험과 `run.rs`를 함께 고치는 꾸러미가 필요하다.
4. **GEN-R-18의 기록 쪽.** 머리의 `inputs[].path`는 받은 글 그대로 저장된다. 내보내기는 이제 절대 경로를 싣지 않고 다이제스트를 쓴다. 그래도 CI 이력이 파일을 편집할 때마다 끊기지 않으려면, 기록을 쓰는 쪽(`hbs_cli`, `hbs_runs`)이 프로젝트 상대 경로를 기록해야 한다.
5. **gate의 시험 실행 파일.**
   - 첫 gate가 `hbs_cli` 시험 둘에서 실패했다. `hbs-driver-t32.exe`와 `hbs-adapter-rig.exe`가 새 worktree의 `target\debug`에 없었다.
   - `tools/policy/layers.json`의 `testBins.map`에서 `hbs_cli` 몫은 `hbs_simhost`, `hbs_testkit`, `hbs_driver_std`뿐이다.
   - 정책은 고치지 않았다. `.\tools\cargo.ps1 build --locked --all-features -p hbs_driver_t32 -p hbs_adapter --bins`로 두 파일을 지은 뒤 gate를 다시 돌렸다.
   - 목록에 두 크레이트를 더할지 판단을 바란다.
6. **공개 표면.** `hbs_record::LineResult`에 `evidence` 필드를 더했다. 구조체 식으로 짓는 곳에는 `evidence: None`이 필요하다. 지금 트리에서는 `hbs_record`와 `hbs_cli/src/output.rs`뿐이고, 둘 다 고쳤다.

REPORT FX-ENG1 42c9591e8ca14859973673959bad49e78d874d34 gate=PASS

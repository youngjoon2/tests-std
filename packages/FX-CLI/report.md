# FX-CLI 보고
- rev: 16 | package: FX-CLI | status: done
- branch: pkg/FX-CLI | commit: 9adcd2aa9ffd368e5a20f86d8d983834ffbb15b0 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일(고침은 시험, 이의는 근거, 요청은 "리드에게 요청"):

| 지적 | 한 일 | 시험 |
|---|---|---|
| FR-ALL-02 (차단, D-18) | 고침. `save_file`의 `Unchanged`·`Seen`은 비교 전에 대상 이름을 핸들로 붙잡는다(읽기·DELETE 권한, 공유는 읽기만, 링크는 링크 자체). 교체할 때까지 놓지 않는다. 교체는 붙잡은 이름을 옆(`.hbs-save-<pid>-<n>.old`)으로 옮겨 지움 표지를 단 뒤, 내려 쓴 임시 파일을 덮어쓰기 없이 게시한다. 비교할 때 없던 대상이 그 사이 생기면 그 파일이 남고 답은 그 판의 `ChangedOnDisk`다. 붙잡지 못할 때의 걸음 구분은 지금 그대로다(읽을 수 있으면 `Replace`, 없으면 `Compare`) | `hbs_files` `save::tests::a_save_between_another_saves_comparison_and_replacement_is_refused_not_lost`, `save::tests::other_writers_cannot_change_the_held_target_before_the_replacement`, `save::tests::a_file_created_after_a_compared_absence_stays_and_is_a_change_on_disk` |
| FR-FNB-1 | 고침. 주 동작을 쓴 뒤 `*OPC?` 단계에서 나온 `not_sent`·`rejected`를 `outcome_unknown`으로 바꾼다(세부 `main action sent; OPC confirmation failed: …`) | `hbs_driver_std` `runtime::an_opc_step_that_fails_after_the_main_write_keeps_the_sent_action_unknown` |
| FR-FNB-2 (D-10) | 고침. [연결 닫기]가 `SafeCommanded`(확인할 수 없는 장비의 지령됨)에서도 끝난다. 그 장비에는 정상 닫기를 보내지 않는다. EOF 계획이 돌고 어댑터가 끝난 뒤 잠금을 놓고 응답한다 | `bench_run::interactive::safety::an_unconfirmable_close_ends_at_commanded_after_the_adapter_eof_plan`(판정 77 동작을 박아 둔 옛 시험을 판단대로 바꿈) |
| FR-FNB-3 | 고침(응답에 싣기까지). 제어 오류 답에 선택 멤버 `data.reason {en, ko}`를 더했다(묶음 C의 더하기). 다음 거부에 호스트 설명을 두 언어로 싣는다: 팩 요청 거부, 철자 없는 PC 저장소 호스트 거부, 그 밖의 `bench_request_refused`. `CliError::Pack.detail`은 `LocalizedText`다. `ClientError::detail_in`이 그 언어의 이유를 덧붙인다. 화면 표시는 FX-UI2(b)의 몫 | `hbs_wire` `control` 몸 대조(이유 있는 손 바이트), `bench::reason_tests::a_refusal_without_a_spelling_carries_the_hosts_reason_in_both_languages`, `hbs_engine_client` `messages::a_remote_refusal_shows_the_hosts_reason_in_the_language_asked_for` |
| FR-FNB-4 | 고침. `Install::with_machine_root(root)`를 더했다. `hbs.exe`와 엔진이 제품 뿌리를 준다. 시뮬레이션 실행(과 check·plan)이 사용자·프로젝트 팩의 신뢰 기록을 읽는다 | `bench_run::a_simulation_run_records_the_trusted_state_of_its_packs` |
| FR-VER-1, FR-FNB-25 (D-12) | 저장소 몫은 고침, 화면 몫은 요청. `list_run_folders`는 이름 꼴이 틀린 폴더를 그 항목 하나의 `Unreadable`로 내고 나머지 실행을 남긴다. `list_runs`는 그 첫 문제로 실패하는 엄격한 나열로 남겼다(지금 `hbs_runs`가 쓴다). 결과 패널의 채택은 범위 밖 | `stage_three::a_misnamed_folder_is_one_unreadable_item_and_the_other_runs_stay_listed` |
| FR-VER-2, FR-ALL-08 | 고침. 정적 검사 거부 줄이 `hbs: static check refused the plan …` / `hbs: 정적 검사가 계획을 거부했다…`다 | `fx_cli::a_statically_refused_run_names_the_static_check_with_one_diagnostic`(기록의 거절 단계 `static_check`도 확인) |
| FR-ALL-18, FR-VER-5, FR-FNB-15 (D-17) | 고침(지시가 든 자리). 한도 글은 `hbs_files`의 `_in` 읽기로 콘솔 언어를 쓰고, 언어 없는 `Display`는 영어다. `WireError` `Display`는 영어. `hbs_link`의 `Why::reason`·`level_text`·적합성 노트가 콘솔 언어다(`level_text_in`). 함께 고친 글: 팩 명령(`management`, `trust`, `command`, `testing`, `command_test`), `--image`, `--require`, 팩 명령 도달, 고아 정리, 장비 프로세스, 연결 사건, 열기 효과 없음, 실행 팩 설치(라이브러리이므로 영어) | `fx_cli::an_input_over_its_limit_is_said_in_the_chosen_language`, `fx_cli::a_required_verification_is_refused_with_the_fact_in_the_chosen_language`, `fx_cli::an_undeclared_image_override_is_said_in_the_chosen_language`, `fx_cli::a_pack_enable_without_the_pack_id_says_nothing_was_recorded`, `fx_cli::a_pack_manifest_that_is_not_toml_is_said_with_its_place`, `input_limits::*`(`_in` 읽기의 두 언어), `surface::only_the_two_stage_three_levels_and_verdict_words_are_exposed`(두 언어 짝) |
| FR-FNB-6 (글만) | 고침. 같은 포트 거부가 「4단계에서 지원한다」 대신 「이 판은 포트 하나에 장비 하나만 연다」를 두 언어로 말한다 | 코드 줄(`bench/mod.rs` `distinct_ports`). 프로세스 시험은 없음(남은 것) |
| FR-GAP-6, FR-FNB-24 (글만) | 고침. 「3단계에는 실장비 검증 증거가 없음」 대신 사실을 말한다(이 판이 기록하는 수준은 선언됨·자기 시뮬레이션과 일치뿐). 기록 `subject`는 `--require verified`다 | `fx_cli::a_required_verification_is_refused_with_the_fact_in_the_chosen_language` |
| FR-FNB-7, FR-VER-12 (D-11) | 저장소·내보내기는 고침, 화면 몫은 요청. `fold_run_to_torn`은 온전한 줄까지 미완으로 접고 찢긴 줄의 번호·바이트를 준다. `hbs export`는 미완으로 내보내고(종료 0) stderr에 찢긴 줄을 말한다 | `stage_three::a_torn_last_line_folds_the_whole_lines_as_an_incomplete_run`, `export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`(손 기준 `fixtures/s7/export/torn-tail.csv`) |
| FR-FNB-9 | 고침. `bench_reason_in` 표에 이 판의 철자 19개를 더했다 | `messages::every_host_spelling_of_this_version_has_a_word` |
| FR-FNB-10 | 고침. 같은 엔진(PID·생성 표식)이 기록한 어댑터가 하나 이상이고 모두 끝났으면 그 잠금을 다시 얻는다. 어댑터 기록이 없는 잠금은 지금처럼 바쁨이다 | `storage::the_same_engine_takes_back_its_lock_once_the_recorded_adapters_are_gone` |
| FR-FNB-11 | 고침. PC 저장소에 없는 허가는 잠금·열기 전에 `permit-missing` 사전 점검 거부다. 기록 머리에 허가를 적지 않는다 | `bench_run::an_unknown_permit_is_refused_before_any_open_and_is_not_recorded` |
| FR-FNB-12 | 고침(`run_console`, `run_bench_console`). 알림 설치가 실패하면 22.3의 `Control` 줄을 쓰고 실행하지 않는다. 해제가 실패하면 그 줄을 쓰고 접은 코드를 지킨다 | `console::tests::flow::a_console_owner_that_cannot_install_says_why_and_runs_nothing` |
| FR-FNB-13 | 요청. 기록에 원인 이름을 남기려면 `hbs_record::ControlLoss` 갈래가 필요하다(범위 밖). 진단 줄은 지금처럼 원인을 보인다 | 없음 |
| FR-FNB-14 | 고침(`start_refusal`). 벤치 시작 거부가 원인별이다: 열린 벤치가 없으면 `no_open_bench`, 서비스의 `busy`·`io`는 세부 없음 | `engine_control::start_refusals::each_refusal_of_a_bench_start_names_its_own_cause` |
| FR-FNB-16, FR-VER-6 | 고침. 아래 자리의 Debug 꼴을 사람의 글로 바꿨다. 팩 명령: 매니페스트 TOML은 `<줄>:<칸>: invalid TOML: …`, 진단, 나열 파일, 레지스트리 문제는 `hbs check`의 줄, 실행 선언, 정리 실패. 그 밖: `probe`·`safe` 오류, 잠금 정리·해제, 링크 허용·띄우기, 엔진 시작 실패 세부, 콘솔 알림 해제 | `fx_cli::a_pack_manifest_that_is_not_toml_is_said_with_its_place`, `fx_cli::a_pack_enable_without_the_pack_id_says_nothing_was_recorded`(실행 선언) |
| FR-FNB-17, 18 | 고침. 쓴 뒤의 `E NN`과 NAK는 `outcome: rejected`이고 받은 바이트는 로그에 남는다. 쓰기 전 취소는 `not_sent`다. 오류 답은 `E`와 16진 둘뿐이다 | `session::tests::only_e_and_two_hex_digits_is_an_error_reply`, `session::tests::a_cancel_before_the_write_sends_nothing_and_is_unsent`, `native::refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes`(결과 꼴과 로그로 좁힘) |
| FR-FNB-20 | 고침. 적합성 연결이 제품의 `session::lane`을 쓴다(cancel·credit은 flow) | `lanes::each_host_method_goes_on_the_lane_of_its_class` |
| FR-FNB-21 | 고침. id 불일치와 줄 전 EOF가 stderr 한 줄(두 언어)을 쓰고 종료 1이다 | `fx_cli::a_pack_enable_without_the_pack_id_says_nothing_was_recorded` |
| FR-FNB-22, FR-VER-11 | 고침. `run`의 사용법 줄이 전체 꼴이다. `--arm`과 `--simulated`는 어느 차례든 `Conflict`다. `hbs help`·`hbs --help`가 명령 목록과 사용법 줄을 보이고 0이다 | `fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language`, `fx_cli::a_permit_with_a_simulated_run_is_a_conflict_with_the_whole_usage_line`, `stage_options::*`, `binary::*` |
| FR-FNB-23, FR-VER-7 | 고침. `hbs export · <폴더> · <원인>`에서 `hbs:`는 한 번이고 경로는 호출자가 준 철자다(`\\?\` 없음) | `export::an_export_failure_names_the_record_as_given_after_one_program_name` |
| FR-FNB-28 | 고침. `issue_permit(permit, now_utc)`가 발급 때 만료된 허가를 지운다 | `storage::concurrency::issuing_a_permit_removes_the_expired_grants_and_keeps_the_valid_ones` |
| FR-VER-3 | 고침. 258자 넘는 실행 폴더는 만들기 전에 길이와 한도를 말하고 거부한다 | `fx_cli::a_run_folder_too_long_for_the_simulator_is_refused_before_it_is_made` |
| FR-VER-4 (기록 몫) | 고침. 역할을 열기 전의 시작 실패는 링크를 먼저 끝낸다. 결함 `detail`에 글이 없으면 시뮬레이터 stderr의 마지막 1024바이트를 `detail.text`에 싣는다 | `fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault` |
| FR-VER-9 | 고침. 영어 단수·복수(`1 diagnostic`, `1 error`). 줄 가운데는 소문자 `invalid TOML`·`invalid UTF-8` | `fx_cli::a_statically_refused_run_names_the_static_check_with_one_diagnostic`, `text.rs` 단위 시험 |
| FR-VER-14 | 고침. 테스트 없는 `hbs check`가 `[Static check] No tests checked` / `[정적 검사] 검사한 테스트 없음`을 쓴다 | `fx_cli::a_check_without_tests_says_that_no_test_was_checked` |

이의는 없다.

**변이(고치기 전 코드에서 실패하는 것).** 시험마다 문서 주석 끝의 "Before the fix …"가 그 변이다.
- 동시 저장: 안쪽 저장이 성공하고 바깥 교체가 그 바이트를 덮었다.
- OPC: 답이 `not_sent`였다(직접 되돌려 실패를 확인함).
- 닫기: `closed: false`였다.
- 내보내기: 종료 2로 아무것도 내지 않았다.
- 언어 시험: `--lang` 없음·`en`에서 한국어가 나왔다.
- `--help`: 알 수 없는 인자와 종료 2였다.

## 수용 기준별 근거

- **공통 규칙 4절 1.** 위 표. 시험은 모두 핵심 gate의 선택에서 돈다: `hbs_cli`, `hbs_driver_gdb`, `hbs_driver_std`, `hbs_engine_client`, `hbs_files`, `hbs_link`, `hbs_machine_store`, `hbs_run_store`, `hbs_wire`, `hbs_simhost`, `hbs_bench`.
- **4절 2.** 계약 문서를 판단대로 고쳤다.
  - D-10: `hbs_cli.md` "유휴 벤치의 미확인 닫기"
  - D-11: `hbs_run_store.md` 15.2(251행)와 새 절
  - D-12: `hbs_run_store.md` 15.3(257행)과 새 절
  - D-17: `conformance.md` 17행과 `hbs_cli.md` 22.6
  - D-18: `hbs_files.md` 36절(비교·교체 문단, 한계 문단)과 새 절
  - 그 밖에 `hbs_cli`·`hbs_wire`·`hbs_engine_client`·`hbs_machine_store`·`hbs_link`·`hbs_driver_std`·`hbs_driver_gdb`의 "FR 수정 FX-CLI" 절
- **4절 4.** gate PASS(아래).
- **지시가 더한 기준**(고친 글마다 실제 `hbs.exe`로 `--lang` 없음·`en`·`ko`를 대조): `tests/fx_cli` 12개, `tests/export`의 찢긴 기록과 오류 글. 프로세스로 닿지 않는 글은 "남은 것"에 적었다.

## 설계 결정과 이유

- **동시 저장의 방법.** 이름을 붙잡은 채로는 Windows의 덮어쓰기 이름 바꾸기를 할 수 없다. 대상 핸들이 지움을 공유해야 하는데, 그러면 다른 작성자도 이름을 바꿔 덮을 수 있다. 그래서 붙잡은 핸들로 옛 파일을 옆으로 옮기고 지움 표지를 단 뒤, 새 파일을 덮어쓰기 없이 게시한다.
  - 이름이 비어 있는 순간에 생긴 남의 파일은 덮지 않고 `ChangedOnDisk`가 된다.
  - 읽기 전용 파일은 지움 표지가 거부된다. 되돌린 뒤 `Replace` 걸음이다.
  - 붙잡지 못한 경우의 걸음 구분은 지금대로 뒀다. 그래서 `hbs_workspace`의 시험과 화면 글이 바뀌지 않는다.
- **D-11, D-12의 표면.** `hbs_runs`(FX-UI2 범위)가 `list_runs`와 `fold_run_with`를 쓰고, 그 시험이 지금 동작(찢긴 기록의 `MissingLf`)을 본다. 그래서 새 함수(`list_run_folders`, `fold_run_to_torn`)를 더하고 옛 함수는 그 위의 엄격한 읽기로 남겼다(중복 구현 없음).
- **한도 글의 언어.** `InputError`에 갈래를 더하면 `hbs_workspace`·`hbs_simhost`의 빠짐없는 match가 깨진다. 그래서 언어를 받는 `_in` 읽기를 더했다. 언어 없는 읽기와 `Display`는 제품 기본 언어(영어)다. 명령줄은 `crate::reading`을 거쳐 늘 `_in`을 쓴다.
- **두 언어 이유의 자리.** 엔진은 앱의 언어를 모른다. 그래서 오류 답에 두 언어를 함께 싣고(`data.reason`) 받는 쪽이 고른다. 타입은 `Option<Box<ErrorReason>>`이다(`ClientError` 크기, clippy `result_large_err`).
- **기록의 값은 언어와 상관없다.** `--require verified`의 `subject`는 선택 이름만 싣는다. 코드 명령 연결 실패의 `subject`는 영어 까닭을 싣는다. 고른 언어는 콘솔 줄에만 쓴다.
- **같은 엔진의 잠금.** 어댑터가 끝났는지 나중에 지켜보다 잠금을 푸는 폴링은 두지 않았다.
  - 다시 연결할 때, 같은 엔진이 기록한 어댑터가 모두 끝났으면 그 잠금을 자기 것으로 본다.
  - 어댑터 기록이 없는 잠금은 세션이 끝났음을 보일 수 없어 제외했다.
- **실행 폴더 한도 258.** `SetCurrentDirectory`의 `MAX_PATH - 2`(끝 문자와 붙는 역슬래시)다. 검토의 관찰(257자 통과, 261자 실패)과 맞는다.
- **시뮬레이터의 원인.** 역할을 열기 전(`close = false`)에만 링크를 먼저 끝내, stderr를 모두 받은 뒤 결함을 쓴다. 결함 줄은 그대로 `sim_not_exited`보다 앞이다. 역할을 연 뒤의 실패는 안전 순서 때문에 지금 순서를 지켰다.

**화면 라벨**(상태 낱말 아님, 영어/한국어):
- `[Static check] No tests checked` / `[정적 검사] 검사한 테스트 없음`
- `Unavailable (…)` / `쓸 수 없음(…)`의 이유 낱말:
  - another bench connection / 다른 벤치 연결
  - inputs changed / 입력이 바뀜
  - digest mismatch / 다이제스트 불일치
  - reconnect required / 다시 연결 필요
  - wiring missing / 배선 없음
  - wired twice / 중복 배선
  - wired device missing / 배선한 장비 없음
  - invalid request / 잘못된 요청
  - not UTF-8 / UTF-8이 아님
  - request refused / 요청 거부
  - engine refused / 엔진 거부
  - PC store busy / PC 저장소 사용 중
  - PC store format / PC 저장소 형식
  - PC store failed / PC 저장소 실패
  - device link failed / 장비 연결 실패
  - driver exit unknown / 드라이버 종료 모름
  - driver still running / 드라이버 실행 중
- ` · Reason · ` / ` · 이유 · `
- `Form only` / `형식만 본다`
- `Commands: …` / `명령: …`
- 팩·명령·링크의 오류 문장 각각(코드의 `human_text!`·`console_format!` 짝)

상태 낱말은 ux 3절의 것만 썼다: `Connected`/`연결됨`, `Making safe`/`안전화 중`, `Declared`/`선언됨`, `Matches own simulation`/`자기 시뮬레이션과 일치`, `Confirmed`/`확인됨`, `Safe (confirmed)`/`안전(확인됨)`, `Not provided`/`제공 안 됨`. 새 상태 낱말은 짓지 않았다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1923 file(s) from 55 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 689 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **계약 변경(공통 규칙 2절의 5).** 묶음 C에 `data.reason`을 더했다. 선택 멤버라 이유 없는 답의 바이트는 그대로이고, 판 필드는 올리지 않았다(묶음 C의 더하기). 기록 형식은 바꾸지 않았다: 결함 `detail.text`, 거절 `subject`, 사전 점검 거절 `permit-missing`은 모두 값이다.
- **화면 몫.**
  - D-11(찢긴 기록의 미완 표시)과 D-12(이력의 읽지 못한 항목)는 `hbs_runs`가 새 함수를 써야 화면에 닿는다.
  - FR-FNB-3의 이유는 `ClientError::detail_in`에 붙으므로 「팩 작업 실패 · {상세}」에 보일 것이다(소유자 확인 필요).
- **한국어 전용 글이 남은 곳**(지시 밖의 내부 경로). 대부분 엔진 진단과 제어 세부에 가는 벤치 세션 안의 글이다.
  - `hbs_cli`의 `bench/interactive.rs`(약 31), `bench/manual.rs`(약 21), `bench/manual_scope.rs`(약 20)
  - `bench/observation.rs`, `bench/selection.rs`, `bench/service.rs`, `bench/drive/live.rs`, `bench/drive/commands.rs`
  - `machine.rs`의 적합성 키·기록부 글(일부는 Debug 꼴 포함)
  - `engine_control.rs`의 `protocol_message`(제어 통로 세부가 한국어 고정)
- **언어를 고를 수 없는 글.** 언어를 받지 않는 라이브러리 호출자(앱)는 한도 글을 영어로 받는다. 실행 팩 설치 글은 영어 고정이다.
- **프로세스 시험이 없는 고친 글.**
  - 같은 포트 거부(FR-FNB-6): 장비 둘의 벤치가 필요하다.
  - 고아 정리·장비 프로세스 종료·연결 사건의 글: 실제 어댑터 수명이 필요하다.
  - 콘솔 알림 해제 실패: OS 실패 없이 일으킬 수 없다.
- **새 기계 의존.** 실제 `hbs.exe`의 시뮬레이션 실행이 이 PC의 `%LOCALAPPDATA%\hbstudio\station` 신뢰 기록을 읽는다(읽기만). 프로세스 시험은 그 기록에 시험 프로젝트 팩의 항목이 없다고 가정한다.
- **gate 환경.** `hbs_cli` 시험 `gate::crash::*`는 `hbs-adapter-rig.exe`가 필요하다. `layers.json`의 `testBins.map.hbs_cli`에 `hbs_adapter`가 없어 핵심 gate가 짓지 않는다. 이 worktree에서는 `cargo build -p hbs_adapter --bins`를 먼저 하고 통과했다.
- **FR-VER-13.** 판정은 이것을 FX-CLI 몫에 넣었지만 지시의 표에는 없다. `hbs_record` 내보내기 판의 일이라 범위 밖이고 손대지 않았다.

## 의존성과 lock 변경

- `Cargo.toml`과 `Cargo.lock`은 그대로다.
- 보호 경로는 범위가 허용한 `tools/policy/wire-keys.txt`에 `en`, `ko`를 더했다.
- 새 fixture는 `fixtures/s7/export/torn-tail.csv` 하나다(손으로 쓴 CRLF 바이트). 기존 fixture는 바꾸지 않았다.

## 리드에게 요청

1. **`hbs_runs`(물결 2의 FX-UI2b 등).** 결과 이력은 `hbs_run_store::list_run_folders`로, 기록 열기는 `fold_run_to_torn`으로 옮겨 D-11·D-12를 화면에서 끝낸다.
   - 옮긴 뒤 `list_runs`·`fold_run_with`의 엄격한 읽기가 쓰이지 않으면 지운다.
   - `hbs_runs`의 시험 `missing_lf_reports_the_real_tail_bytes_and_line_number_without_expanding_the_message`는 그때 미완 표시로 바뀐다.
2. **FR-FNB-13.** `hbs_record::ControlLoss`에 잘못된 제어 줄의 갈래와 철자(예: `protocol_fault`)를 더하는 계약 변경. 그 뒤 `engine_control.rs`의 두 `ControlLoss::Eof` 대체를 그 갈래로 바꾼다.
3. **gate 정책.** `tools/policy/layers.json`의 `testBins.map.hbs_cli`에 `hbs_adapter`를 더한다(`gate::crash` 시험의 `hbs-adapter-rig.exe`).
4. **남은 한국어 전용 글.** 위 "한국어 전용 글이 남은 곳"을 한 꾸러미로 옮긴다(벤치 세션 안의 글, `protocol_message`).
5. **선택.** `hbs_files::InputError`에 한도 갈래를 더하는 교차 꾸러미(`hbs_workspace`, `hbs_simhost`, `hbs_view_source` 시험과 함께). 그러면 `_in` 읽기 없이 모든 호스트가 자기 언어로 보인다.

REPORT FX-CLI 9adcd2aa9ffd368e5a20f86d8d983834ffbb15b0 gate=PASS

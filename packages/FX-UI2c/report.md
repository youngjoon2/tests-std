# FX-UI2c 보고
- rev: 16 | package: FX-UI2c | status: done
- branch: pkg/FX-UI2c | commit: 90559c0b711bcbafc3cd08dcd64a2418929c8539 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일. 고침에는 시험 이름과, 고치기 전 코드에서 그 시험이 실패하는 까닭(변이)을 적었다.

- **FR-VER-1, FR-FNB-25 (판단 D-12)의 화면 몫: 고침.**
  - `hbs_runs`의 이력 읽기가 `hbs_run_store::list_run_folders`를 쓴다.
    - 이름 꼴이 틀린 폴더는 그 항목 하나다: `started_utc = None`, `EntryState::Unreadable(ResultsError::Read { path: 폴더, detail: 저장소의 이유 })`.
    - 나머지 실행은 목록에 남는다. 차례는 실행들 다음에 그런 폴더들이다.
  - 결과 패널은 그 항목을 한 행으로 그린다: `기록 · 쓸 수 없음(<폴더>: 실행 기록 이름 오류 · old)`.
  - 지우기(`select_removal`)도 `list_run_folders`로 다시 찾는다.
    - 그래서 이름 꼴이 틀린 폴더 곁의 실행도 지워진다.
    - 그 폴더 자체는 지우지 않는다: `쓸 수 없음(실행 기록으로 나열되지 않은 폴더)`.
  - 시험
    - `hbs_runs` `results::a_misnamed_folder_is_one_unreadable_entry_and_the_other_runs_stay_listed_and_deletable`
    - `hbs_view_results` `results::fx_ui2c::a_misnamed_folder_is_one_row_with_its_reason_and_the_runs_stay_in_the_history`
  - 고치기 전
    - 이력이 `HistoryState::Failed`(`InvalidName`)였다. 그래서 첫 시험은 "history of … failed"로, 둘째 시험은 행 수 1로 실패한다.
    - 실행 하나를 지우는 것도 `list_runs`가 같은 `InvalidName`으로 실패했다.
- **FR-FNB-7, FR-VER-12 (판단 D-11)의 화면 몫: 고침.**
  - 기록 열기(`open_record`)와 이력 행의 접기가 `fold_run_to_torn`을 쓴다.
    - 찢긴 마지막 줄은 접기를 끝낼 뿐이다.
    - 결과는 온전한 줄까지이고 `complete = false`(기록 미완)다.
  - `RunResults::torn_line()`이 그 줄의 `TornRecordLine { path, number, raw }`를 준다. `Debug`는 바이트 수만 적는다.
  - 결과 패널은 `기록 미완` 다음에 `찢긴 마지막 줄 · <경로> · <n>행 · <바이트 수>바이트 · <바이트>`를 그린다. 바이트는 앞 96바이트까지이고, UTF-8이 아니면 16진이다.
  - 시험
    - `hbs_runs` `results::a_torn_last_line_opens_as_an_incomplete_record_with_its_whole_lines_and_the_torn_line`
    - `hbs_view_results` `results::fx_ui2c::a_record_with_a_torn_last_line_shows_its_whole_lines_as_incomplete_and_the_torn_line`
    - `hbs_view_results` `results::fx_ui2c::a_long_torn_line_is_counted_and_shown_by_its_start`
  - 고치기 전
    - 열기가 `ResultsError::MissingLf`였다. 그래서 `open`이 그 오류로 panic한다.
    - 화면에는 `쓸 수 없음(… · 15행 · 끝 LF 없음 …)`만 있었다. `기록 미완`, 결과 행, 찢긴 줄 행이 없다.
  - 바꾼 시험: `hbs_runs`의 `missing_lf_reports_the_real_tail_bytes_and_line_number_without_expanding_the_message`.
    - 이 시험은 판단 D-11과 반대 동작을 박아 두었다. 위 첫 시험으로 바꿨다(FX-CLI 요청 1이 예고한 일).
    - 바뀐 시험도 그대로 본다: 바이트 수만 적는 `Debug`, 온전한 긴 줄의 `LineTooLong`, 첫 줄이 찢긴 기록의 `MissingLf`.
- **FR-FNB-3의 화면 몫: 확인함. 이미 보인다. 지키는 시험을 남겼다.**
  - 팩 관리자의 `팩 작업 실패 · {상세}`와 벤치 패널의 결함 줄은 `ClientError::detail_in(화면 언어)`를 그대로 쓴다.
  - FX-CLI가 그 끝에 ` · 이유 · <이유>`를 붙였다. 화면 코드는 바꾸지 않았다.
  - 시험 `hbstudio` `fx_ui2c::a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language`. 재생 상대 엔진이 `data.reason {en, ko}`를 실은 거부를 돌려준다.
    - 한국어 창: 팩 관리자 글이 ` · 이유 · EXAMPLE pack: 사용자 팩 자리 없음`으로 끝나고, 영어 이유는 없다.
    - 영어 창: 끝이 ` · Reason · EXAMPLE pack: no user pack location`이고, 한국어 이유는 없다.
    - 벤치 연결 거부: 벤치 패널의 상세가 ` · 이유 · EXAMPLE 벤치: PC 저장소가 요청을 거부함`으로 끝난다.
  - 변이: `detail_in`이 `data.reason`을 버리면(FX-CLI 전) 글이 `… · 엔진 세부 원문 · bench_request_refused`로 끝나 실패한다.
  - 시험 진입점으로 읽기 둘을 더했다: `hbs_view_packs::fixtures::message(panel)`, `BenchPanel::detail()`.
- **FR-FNB-29: 고침.** `packages/FX-UI2b/report.md`의 요청 1대로 했다.
  - 재생 상대(`hbs_testkit`)에 머리 지시 `! capture <이름> <앞> <뒤>`를 더했다(계약 47의 17절).
    - 받은 줄에서 `<앞>`과 `<뒤>` 사이의 바이트를 받는다.
    - 그 뒤 응답 줄의 `<이름>` 자리에 그 바이트를 그대로 쓴다.
    - 받기 전에 쓰려 하면 그 요청의 응답을 하나도 쓰지 않고 `EXIT_CAPTURE`(93)로 끝난다.
    - 일지는 그대로다.
  - `hbs_agent`의 정책
    - 종류가 `edit`, `delete`, `move`인데 위치가 없거나 빈 목록이면 `Denial::NoLocation`으로 자동 거절한다.
    - `hbs_assist`의 기록 행은 `권한 거절(사본 폴더 안의 위치 없음)`이다.
  - fixture의 편집 권한 요청에 사본 안 `locations`를 넣었다.
    - 대본 `supervised-turn.script`, `permission-lifecycle.script`, `review.script`: `! capture @EDIT_DIR@ "cwd":" "`로 `session/new`의 `cwd`를 받는다.
    - 복호기만 쓰는 `permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`: 문서용 경로 `C:\EXAMPLE\copies\…`를 넣었다.
  - `crates/hbstudio/tests/fx_ui2/profile_review.rs`와 `stage6`은 바뀐 `review.script`로 그대로 돈다. 시험 코드는 바꿀 것이 없었다.
  - 시험
    - `hbs_agent` `acp::tests::a_file_change_without_a_location_in_the_copy_is_refused`
    - `hbs_testkit` `cases::directives::capture_writes_the_received_bytes_into_later_replies_and_refuses_an_early_name`
    - `hbs_testkit`의 문법 오류 다섯 사례: `each_extended_grammar_error_names_its_line_before_reading_or_gripping`
    - `hbs_testkit`의 철자 표: `the_stage_3_directive_spellings_are_the_contract_s`
    - 사본 안 위치의 편집 권한이 선택을 기다리는 것
      - `hbs_agent` `session::scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once`
      - `hbstudio` `stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`
      - `hbstudio` `stage6::codex_confirmation_matches_the_actual_child_arguments_and_environment`
      - `hbstudio` `fx_ui2::profile_review::an_accepted_profile_change_lists_the_tests_raised_lines_before_the_next_run`
  - 고치기 전
    - 위치 없는 `edit`의 판정이 `None`이라 첫 시험이 실패한다. 「한 번 허용」이 켜진 채였다.
    - 지시가 없으면 대본이 `! capture` 줄에서 설정 실패(90)다.
- **FR-UXB-16의 둘째 몫(권한 카드의 자리): 고침.**
  - `ConversationRow::tool_call()`: 도구 호출 보고 행과 권한 요청 행은 그 `toolCallId`를 갖고, 다른 행은 `None`이다.
  - 대화 패널은 대기 중인 카드를 기록 안에 그린다.
    - 자리는 그 도구를 알리는 마지막 행 바로 뒤다. 보통은 그 요청 행이다.
    - 카드의 줄과 선택지가 기록의 행이고, 선택지는 그 행의 단추다.
    - 결정되면 카드가 빠지고 요청 행은 남는다.
  - 단추가 들도록 기록의 행 높이를 키트의 `row_height`로 했다. 전에는 UI 글꼴의 1.6배였다.
  - 시험
    - `hbs_view_conversation` `tests::a_permission_card_is_drawn_in_the_history_at_its_tools_place`
    - `hbs_assist` `session::tests::the_rows_of_a_tool_call_and_its_permission_request_name_that_call`(손 갱신 `fixtures/s6/acp/titled-tool-call.json`)
  - 고치기 전: 카드는 기록 목록 밑에 따로 그린 묶음이었다.
    - 기록 행에 카드가 없다("the card is not a row of the history").
    - 카드의 `종류 · edit`이 기록 영역 밖, 나중 행보다 아래에 그려진다.
  - 바꾼 시험: `tests::a_permission_card_shows_the_tool_title_kind_and_targets`. 카드가 가상화된 기록 행이 되었으므로 두 카드를 기록의 끝과 처음(Home)에서 읽는다. 확인하는 글은 그대로다.
- **FR-UXB-17의 셋째 몫(변경 요약 막대): 고침.**
  - `ReviewSnapshot::summary()`가 센다: 제안이 있는 파일 수, 비교한 조각이 지우고 넣는 줄 수, 비교하지 못한 파일 수. 비교하지 못한 파일의 줄은 세지 않는다.
  - 대화 패널은 검토가 바뀔 때 배경에서 센다. 입력란 바로 위에 막대를 그린다.
    - 글: `변경 제안 · 파일 n개 · 줄 −a +b`
    - 비교하지 못한 파일이 있으면 ` · 비교하지 못한 파일 k개(줄 수 세지 않음)`가 붙는다.
    - 단추: [변경 검토 열기]
  - 컨트롤 줄의 [변경 검토]와 그 `쓸 수 없음(변경 제안 없음)`은 없앴다. 같은 일을 하는 단추를 둘 두지 않으려는 것이다.
  - 시험
    - `hbs_assist` `proposal::tests::the_change_summary_counts_files_and_compared_lines_and_keeps_the_uncompared_apart`
    - `hbs_view_conversation` `tests::the_change_summary_bar_counts_the_proposal_and_opens_its_review`
  - 고치기 전: 막대가 없어 그 글이 그려지지 않는다. `ReviewSummary`도 없었다.

이의는 없다.

**엄격한 읽기의 남은 쓰임(지시 1).** 지우지 않았다. `hbs_run_store`는 FX-STOP 범위다.
- `list_runs`: 제품 코드에는 쓰는 곳이 없다. `hbs_run_store`의 자기 시험만 쓴다: `tests/cleanup/mod.rs`, `tests/stage_three/mod.rs`, `tests/surface/mod.rs`.
- `fold_run_with`: 같은 크레이트의 `fold_run`이 그 위에 있다. `fold_run`은 `hbs_cli`(`run.rs`, `engine_control.rs`)와 여러 시험이 쓴다.
- `hbs_runs`는 둘 다 더 쓰지 않는다.

**새로 지은 화면 라벨**(영어 / 한국어). 새 상태 낱말은 없다. 쓴 상태 낱말은 ux 3절의 `기록 미완`, `쓸 수 없음(이유)`, `알 수 없음`이다.
- `Torn last line · {path} · line {n} · {count} bytes · {bytes}` / `찢긴 마지막 줄 · {path} · {n}행 · {count}바이트 · {bytes}`
- `first {k} bytes · {bytes}` / `처음 {k}바이트 · {bytes}`
- `Record · {reason}` / `기록 · {reason}`(실행 아닌 폴더의 이력 행)
- `Folder not listed as a run record` / `실행 기록으로 나열되지 않은 폴더`
- `Permission refused (no location in the copy folder)` / `권한 거절(사본 폴더 안의 위치 없음)`
- `Proposed changes · {files}` / `변경 제안 · {files}`
  - `1 file` / `파일 1개`
  - `{n} files` / `파일 {n}개`
- ` · Lines −{removed} +{added}` / ` · 줄 −{removed} +{added}`
- ` · 1 file not compared (lines not counted)` / ` · 비교하지 못한 파일 1개(줄 수 세지 않음)`
- ` · {k} files not compared (lines not counted)` / ` · 비교하지 못한 파일 {k}개(줄 수 세지 않음)`
- `Open change review` / `변경 검토 열기`(ux 8.1의 낱말)
- 없앤 라벨: `Review changes` / `변경 검토`, `no proposed changes` / `변경 제안 없음`

**계약 문서.** 다음 문서에 FX-UI2c 절을 더했다.
- `hbs_runs.md`, `hbs_view_results.md`, `hbs_agent.md`, `hbs_assist.md`
- `hbs_view_conversation.md`, `hbs_view_packs.md`, `hbs_view_bench.md`
- `hbs_testkit.md`: 17절, 그리고 2절의 표면

## 수용 기준별 근거
1. **공통 규칙 4절 1.** 지적마다의 처리, 시험, 변이는 위 목록에 있다.
   - FR-FNB-3은 이미 맞게 동작해 지키는 시험을 남겼다. 나머지는 모두 고쳤다.
   - 범위 밖이라 요청한 지적은 없다.
2. **4절 2.** D-11·D-12의 저장소 계약(`hbs_run_store.md`)은 FX-CLI가 고쳤다. 이 꾸러미는 그 판단을 화면에 쓰는 쪽의 계약(`hbs_runs.md`, `hbs_view_results.md`)을 판단대로 적었다.
3. **4절 3.** 모두 창 없는 시험이다.
   - gpui 시험 창에 그린 글: `text:`·상태 선택자, `TextFrame`, 그린 위치
   - 모델 사건
   - 재생 상대 프로세스
   - 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.
4. **4절 4.** 핵심 gate PASS(아래).
5. **지시의 수용 기준 1.** `hbs_view_results` `a_misnamed_folder_is_one_row_with_its_reason_and_the_runs_stay_in_the_history`: 두 실행 행과 `old` 폴더의 이유 행 하나가 보인다.
6. **지시의 수용 기준 2.** `hbs_view_results` `a_record_with_a_torn_last_line_shows_its_whole_lines_as_incomplete_and_the_torn_line`. 다음이 보인다.
   - `기록 미완`
   - 온전한 줄의 판정 행 `시뮬레이션 실행 · 통과 · 줄 9`
   - `찢긴 마지막 줄 · … · 15행 · …`

## 설계 결정과 이유
- **실행 아닌 폴더는 `started_utc: None`인 `RunEntry`다.**
  - `HistoryState`나 `EntryState`에 갈래를 더하지 않고 시작을 `Option`으로 했다.
  - 그 폴더에는 시작이 없다(이름이 실행 꼴이 아니다). `Unreadable`이 이미 그 이유를 싣는 자리다.
  - 공개 표면을 바꿨다. 쓰는 곳은 `hbs_runs`와 `hbs_view_results`뿐이고, 둘 다 이 범위다.
- **실행 아닌 폴더는 지우지 않는다.** Studio는 실행 기록임을 보일 수 있는 것만 지운다. 저장소의 `select_run`도 실행 이름을 요구한다.
- **찢긴 줄은 앞 96바이트까지 보인다.**
  - 그 줄은 4 MiB까지 될 수 있다.
  - 행에는 번호, 바이트 수, 앞부분만 싣는다. 원문 전체는 `TornRecordLine::raw`에 그대로 있다.
- **`! capture`는 바이트만 다룬다.** 상대는 JSON을 모른다(계약 47).
  - 사본 폴더 이름에는 시각이 들어 있어 대본을 쓸 때는 모른다. 그래서 받은 줄의 바이트를 그대로 옮긴다.
  - JSON 이스케이프도 그대로 옮기므로 응답의 경로가 맞는다.
  - 받지 않은 값을 빈 값으로 쓰지 않는다. 그 요청의 응답을 통째로 쓰지 않고 고유 코드로 끝난다.
  - 일지에는 아무것도 더하지 않는다. 시험들이 일지를 받은 줄로만 견주기 때문이다.
- **위치 없음의 판정 차례.**
  - 차례는 실행·모르는 종류, 사본 밖 위치, 위치 없음이다.
  - 빈 목록도 위치가 없는 것이다.
  - 파일을 바꾸지 않는 종류에는 위치를 요구하지 않는다.
- **카드의 자리는 그 도구를 알리는 마지막 행 뒤다.**
  - 기록은 사건마다 행을 더한다. 그래서 그 도구의 가장 최근 보고 곁이 "그 도구 카드 자리"다. 보통은 요청 행 자신이다.
  - 그 도구의 행이 기록 한도로 빠졌으면 기록 끝에 둔다. 카드를 숨기지 않는다.
  - 행 높이가 하나인 가상 목록을 지키려고 선택지를 행으로 펴고, 행 높이를 단추 높이(키트 `row_height`)로 했다.
- **요약 막대의 수는 배경에서 센다.**
  - `changes`는 문서 크기에 비례한다. 그래서 그리기 밖에서 센다. 다 셀 때까지 막대는 없다.
  - 비교하지 못한 파일은 0줄로 세지 않고 따로 적는다. 비교한 파일이 없으면 줄 수를 쓰지 않는다.
- **`review.script`의 편집 권한 위치는 둘이다**(`example.hbt`, `ecu_a.dut.toml`). 그 대본을 두 시험이 함께 쓰고, 각자 다른 사본을 고친다.
  - `stage6`: 테스트 사본
  - `profile_review`: 프로필 사본
  - 그 요청이 두 파일을 다 싣는다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1565 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 412 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- `docs/interfaces/hbs_run_store.md` 299행이 이제 낡았다: "결과 패널의 이력과 기록 열기(`hbs_runs`)가 … 쓰는 일은 그 크레이트의 몫이라 이 꾸러미가 바꾸지 않았다". 범위 밖이라 고치지 않았다(리드에게 요청 2).
- 이력 행은 찢긴 줄을 따로 말하지 않는다. 지금처럼 `기록 미완 · 종료 코드 n`이다. 찢긴 줄은 연 기록에 보인다.
- 소유자 확인 필요
  - 기록의 행 높이를 키트 행 높이로 키워, 320 px 영역에 보이는 행이 줄었다.
  - 기록 안 카드의 들여쓰기(24 px)와 선택지 단추의 줄 맞춤. 카드에 테두리나 배경은 따로 두지 않았다.
  - 입력란 위 요약 막대의 배치와 글
  - 찢긴 줄 행의 길이(96바이트의 앞부분)

## 의존성과 lock 변경
- `Cargo.toml`과 `Cargo.lock`은 그대로다.
- 바꾼 루트 fixture는 지시가 적은 것이다.
  - `fixtures/s6/acp/supervised-turn.script`, `permission-lifecycle.script`
  - `fixtures/s6/acp/permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`
  - `fixtures/s6/scenario/review.script`
- 새 fixture
  - `fixtures/s6/acp/titled-tool-call.json`(손 도구 호출 갱신)
  - `crates/hbstudio/tests/fx_ui2c/refusals.peer`(재생 상대 대본)

## 리드에게 요청
1. **FX-STOP(또는 다음 `hbs_run_store` 꾸러미).** `list_runs`는 이제 제품 코드에서 쓰지 않는다. 자기 시험만 쓴다. 지우려면 그 시험도 `list_run_folders`로 옮겨야 한다. `fold_run_with`는 `fold_run`의 바탕이라 남는다.
2. **`hbs_run_store.md`의 "소비자" 줄.** 위 "남은 것"의 낡은 문장을 "결과 패널의 이력과 기록 열기(`hbs_runs`)도 쓴다(FX-UI2c)"로 고치는 일.
3. **문서 꾸러미.** 설명서의 해당 흐름을 고치는 일.
   - 결과 이력의 실행 아닌 폴더
   - 찢긴 기록의 미완 표시
   - 기록 안의 권한 카드
   - 입력란 위 변경 요약 막대와 [변경 검토 열기]. 컨트롤 줄의 [변경 검토]는 없어졌다.
   - 위치 없는 편집 권한의 자동 거절

REPORT FX-UI2c 90559c0b711bcbafc3cd08dcd64a2418929c8539 gate=PASS

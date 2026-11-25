# FX-UI2b 보고
- rev: 16 | package: FX-UI2b | status: done
- branch: pkg/FX-UI2b | commit: b8f7d9dee9c655bb086e62dbd8b7a2e6399165b9 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일. 고침에는 시험 이름과, 고치기 전 코드에서 그 시험이 실패하는 까닭을 적었다. 요청은 범위 밖이라 고치지 않은 것이다.

- **FR-UXB-10의 뷰 몫 (경미) 고침.** 상태 낱말을 아이콘과 함께 그린다. 아이콘은 새 `hbs_station::Severity`(`phase_severity`, `channel_severity`, `BenchSnapshot::status_severity`)가 정한다. 낱말은 여전히 완전한 신호다.
  - 벤치 패널의 상태 줄·유휴 카운트다운·상세·통전 기록부 줄은 키트의 상태 라벨이다.
    - 시험 `hbs_view_bench` `tests::the_panel_state_lines_have_the_icon_of_their_state`.
    - 고치기 전: 글만 그려 `status:` 선택자가 없다.
  - 채널 행의 아이콘은 그 끝 상태의 것이다(확인됨 Success, 실패 Error, 그 밖 Warning).
    - 시험 `rows::tests::a_channel_row_has_the_icon_of_its_end_state`.
    - 고치기 전: 모든 채널 행이 `Link`다.
  - 모니터 수동 폼의 벤치 상태.
    - 시험 `hbs_view_monitor` `form::tests::the_form_bench_state_has_the_icon_of_its_state`.
    - 고치기 전: 글만 그린다.
  - 디버그 띠의 `벤치 일시 정지 중 · 장비 전원 공급 중`과 일시 정지 한계 카운트다운(`일시 정지 한계 도달 · 엔진 관찰 대기` 포함)은 Warning 라벨이다.
    - 시험 `hbs_view_run` `run::fx_ui2b::the_debug_toolbar_names_the_file_reads_its_time_and_marks_its_states`.
    - 고치기 전: 글만 그린다.
  - 팩 목록 행과 상세 줄의 팩 상태, `코드 없음`, 검증 수준, 해시 범위 밖, `샌드박스 없음`, 충돌.
    - 시험 `hbs_view_packs` `manager::tests::a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`.
    - 고치기 전: 목록과 상세가 글만 그린다.
  - 대화 패널의 `에이전트 세션 닫힘`(Info), `여는 중`·`닫는 중`(Refresh), 패널의 `쓸 수 없음(이유)`(Warning).
    - 시험 `hbs_view_conversation` `tests::the_session_state_words_have_an_icon`.
    - 고치기 전: `TextFrame::label`이 글만 그린다.
  - 심각도의 짝은 `hbs_station` `words::tests::a_state_is_a_success_only_when_confirmed_and_an_error_when_safety_is_not`가 지킨다.
  - 상태 표시줄은 지시대로 FX-UI1b의 몫이라 고치지 않았다. 무인 실행 허가 줄은 상태 라벨이 아니라서 글로 두었다.
- **FR-UXB-11 (경미) 고침.** 판정 이유는 `hbs run`의 결과 줄과 같은 화면 언어의 낱말이다. 영어 꼴은 괄호 앞에 빈칸이 있다(`Indeterminate (Paused within window)`).
  - 시험 `hbs_view_results` `words::tests::a_verdict_reason_is_in_the_screen_language_and_english_keeps_its_space`.
  - 고치기 전: `판정 불가(paused_in_window)`, `Indeterminate(paused_in_window)`.
  - 옛 동작을 박아 둔 `results::many_results_are_virtual_and_unjudged_reasons_survive`의 기대를 바꿨다. `건너뜀(not_applicable)`은 `건너뜀(해당 없음)`으로, `판정 불가(no_sample)`는 `판정 불가(표본 없음)`으로.
- **FR-UXB-16 (경미) 고침.** `PermissionCard`에 에이전트가 알린 `title`, `kind`, `locations`를 싣는다.
  - 카드는 제목(없으면 호출 id), `종류 · …`, 위치마다 `대상 · …`, `도구 호출 · …`을 보인다. 알리지 않은 값은 `에이전트가 알리지 않음`이다.
  - 시험 `hbs_assist` `session::tests::a_permission_card_keeps_the_tool_title_kind_and_locations`, `hbs_view_conversation` `tests::a_permission_card_shows_the_tool_title_kind_and_targets`.
  - 고치기 전: 카드에 호출 id(`tool`)만 있어 그 줄들이 그려지지 않는다.
  - 카드를 기록 안의 도구 카드 자리에 두는 일은 하지 않았다("남은 것").
- **FR-UXB-17, FR-ALL-24 (경미) 고침.** `ReviewSnapshot::changes(row)`가 조각의 줄 비교(`RowChanges`, `DiffLine`)를 준다. 검토 패널은 그것을 배경에서 만든다.
  - 목록 행은 `<파일> · 줄 <바꾸는 줄> → <제안하는 줄>`이다.
  - 상세는 `- <번호>: <글>`과 `+ <번호>: <글>`을 deleted·created 색으로 그린다.
  - 시험 `hbs_view_review` `tests::fragments_of_one_file_are_told_apart_and_compared_line_by_line`.
  - 고치기 전: 같은 파일의 두 행이 모두 `example.hbt`이고, 상세는 `변경 전`·`제안` 두 덩어리다.
  - 입력란 위의 변경 요약 막대는 하지 않았다("남은 것").
- **FR-UXB-22 (경미) 고침.** 탐색 단서의 빈 제조사·모델·시리얼·위치는 `알 수 없음`이다.
  - 시험 `hbs_view_bench` `setup::wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`. `제조사 알 수 없음 · 모델 알 수 없음 · 시리얼 EXAMPLE0001 · 위치 알 수 없음`을 확인하는 줄을 더했다.
  - 고치기 전: `제조사 없음 · 모델 없음 …`.
- **FR-UXB-23, FR-ALL-21 (경미) 고침.**
  - 꺼진 단추마다 자기 이유를 곁에 보인다.
    - 시험 `manager::tests::each_button_that_is_off_says_its_own_reason`.
    - 고치기 전: 폴더만 적은 상태에서는 [폴더 검사]의 이유(없음) 하나만 골라, [이 판 설치] 등이 꺼진 이유가 화면에 없다.
  - 목록에서 고른 팩의 상세(레지스트리가 읽은 것)가 곧바로 나온다.
    - 시험 `manager::tests::a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`.
    - 고치기 전: 경로 칸만 채워지고 상세 목록은 비어 있다.
  - 확인 글은 `샌드박스 없음`을 상태 바로 밑에 둔다. 해시 범위 파일은 `CONFIRM_FILES_MAX`(8)개까지, 글 전체는 `CONFIRM_LINES_MAX`(32)줄까지 싣고 나머지는 센다.
    - 시험 `manager::tests::the_confirmation_of_a_pack_of_many_files_is_bounded_and_says_no_sandbox_first`.
    - 고치기 전: 파일 40개가 모두 들어가고 `샌드박스 없음`이 맨 끝이다.
    - 키트 대화상자의 높이 한도는 `hbs_ui`(FX-UI1b)의 몫이라, 글 쪽을 줄였다.
- **FR-UXB-26 (경미) 고침.**
  - 실행 중 프레임과 디버그 띠의 위치에 파일 이름을 붙였다(`실행 중 · step · step · example.hbt · 줄 8`). 영어 회차는 `iteration 37 / 1000`으로 고쳤다.
    - 시험 `run::fx_ui2b::a_running_frame_names_its_file_and_reads_its_round_with_the_loop_total`, `run::fx_ui2b::the_debug_toolbar_names_the_file_reads_its_time_and_marks_its_states`.
    - 고치기 전: `… · 줄 8 · 37 iterations`, `실행 중 위치 · 줄 11`.
  - 시각은 새 `hbs_runs::time_text`로 그 값이 닿는 가장 큰 단위에 정확히 쓴다(`관찰 시각 · 1.5 s · 엔진 시계`, `기록 · 창 0.2..1 s · 가상`).
    - 시험 `hbs_runs` `time_text::tests::a_count_reads_in_its_largest_unit_and_keeps_every_nanosecond`, `hbs_view_results` `words::tests::recorded_times_read_in_one_unit_and_a_line_names_its_file`.
    - 고치기 전: `1500000000 ns`.
    - 결과 보기의 손 기대(`record::presentation::tree_rows_name_stimulus_verification_and_the_clock_of_each_recorded_interval`)를 새 글로 바꿨다.
  - 결과 행과 원인 행의 세부는 `<파일> · 줄 <n> · <연결>`이다.
    - 시험 `results::fx_ui2b::enter_on_a_cause_row_asks_for_its_line_and_every_row_names_its_file`.
    - 고치기 전: `3 · 문서가 열려 있지 않음`.
    - `results::open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity`의 기대를 `한글.hbt · 줄 3 · 문서가 열려 있지 않음`으로 바꿨다.
  - `run::fx_ui2::a_finished_debug_run_shows_no_running_position_and_its_own_end_words`와 `run::run_panel_keeps_the_simulation_source_frames_and_separate_stop_states`가 찾는 프레임 줄도 새 꼴(파일 포함)로 바꿨다. 부정 단언이 헛되지 않게 하려는 것이다.
- **FR-UXB-27 (경미) 고침.** [저장하고 실행] 곁에 `저장할 문서 · selected.hbt, example.dut.toml`을 보인다(`RunSettingsFrame::saves`, `save_list`).
  - 시험 `run::fx_ui2b::save_and_run_names_the_documents_it_saves`.
  - 고치기 전: 목록이 없다.
- **FR-UXB-28 (경미) 고침.** 작업공간의 DUT나 대상이 마지막 실행과 다르면 [마지막 실행 다시]와 그 키는 `쓸 수 없음(DUT 프로필 또는 대상이 마지막 실행과 다름 · 마지막 실행 · example.dut.toml · 시뮬레이션 실행)`이다. 작업공간의 선택은 바꾸지 않는다.
  - 시험 `run::fx_ui2b::rerun_with_another_dut_or_target_says_so_and_changes_nothing`.
  - 고치기 전: 단추가 시작과 같은 상태로 켜지고, 시뮬레이션 실행을 다시 돌리면 DUT와 대상이 알림 없이 마지막 실행의 것으로 돌아간다.
- **FR-UXB-32 (경미) 고침.** 가린 사본의 칩은 `가린 사본`이고 `가린 필드 · <키>, …`를 보인다. 고르기 목록도 같은 낱말이다(`가린 사본 · 가린 필드 · …`).
  - 키는 `profile_attachment::hidden_fields`와 `bench_attachment::hidden_fields`가 원본에서 읽는다. 조립(`assembly_assist.rs`)이 첨부 후보를 짓는 배경 작업에서 부른다.
  - 시험
    - `hbs_assist`: `profile_attachment::tests::a_profile_copy_names_every_key_it_leaves_out`, `bench_attachment::tests::a_bench_copy_names_every_key_it_leaves_out`.
    - `hbs_view_conversation`: `tests::a_redacted_chip_names_its_hidden_fields`.
    - `hbstudio`: `stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`. 조립이 내놓은 DUT 칩의 가린 필드를 확인하는 줄을 더했다.
  - 고치기 전: 칩은 `보호된 필드 생략`, 목록은 `보호 필드 가림`이고, 어떤 필드인지는 없다.
- **FR-GAP-20의 (3) (경미) 고침.** 반복 안의 실행 중 프레임은 회차마다 전체를 붙인다(`37회 / 1000회`).
  - 전체는 실행한 바이트의 계획이 적은 횟수다. 실행이 정하는 횟수는 `모름(실행이 정하는 횟수)`, 계획을 모르면 `모름(이 실행의 계획 없음)`이다.
  - 패널은 계획을 갖지 않는다(`hbs_plan`에 의존하지 않고, `Cargo.toml`은 보호 경로다). 그래서 조립(`assembly_run.rs`)이 `LoopRounds`를 준다.
  - 시험 `run::fx_ui2b::a_running_frame_names_its_file_and_reads_its_round_with_the_loop_total`, `hbstudio` `fx_ui2b::a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes`.
  - 고치기 전: `· 2 iterations`이고 전체가 없다.
- **FR-GAP-7의 남은 몫 고침.** 노드 오류와 가드 거부 행(`ShownRecord::causes`)도 결과 행과 같은 줄 비교로 연결 상태를 얻는다. Enter는 `request_line`으로 그 줄을 연다(`ResultsView::go_to_cause`).
  - 시험 `results::fx_ui2b::enter_on_a_cause_row_asks_for_its_line_and_every_row_names_its_file`.
  - 고치기 전: 원인 행에 결과 번호가 없어 Enter가 아무것도 요청하지 않는다("Enter on the cause row asked for no line").
- **FR-FNB-29 (경미) 요청.** 고치지 않았다. 범위 밖 변경이 꼭 필요하다(리드에게 요청 1).
  - 정책(위치 없는 `edit`·`delete`·`move` 권한의 자동 거절)을 켜면, 위치 없는 편집 권한의 카드를 기다리는 `hbstudio`의 `tests/fx_ui2/profile_review.rs`가 실패한다. FX-UI2의 시험이고 이 꾸러미 범위 밖이다.
  - 그 시험과 `stage6`은 `review.script`를 바이트 그대로 재생 상대의 각본으로 쓴다. 재생 상대(`hbs-peer`)는 각본의 `<` 줄을 그대로 보내고 자리 표시를 바꾸지 않는다.
  - 사본 폴더는 대화를 열 때 시각이 든 이름(`session-<시각>-<번호>\edits`)으로 생긴다. 그래서 각본을 쓰는 때에는 그 경로를 `<` 줄에 넣을 수 없다. `review.script`의 편집 권한에 "사본 안 locations"를 넣을 길이 이 범위에 없다.
  - `hbs_agent`의 시험은 cwd를 미리 알아 각본을 바꿔 쓸 수 있다. 그래서 `fixtures/s6/acp/`의 각본에는 넣을 수 있다. 하지만 정책을 켜지 못하면 그 fixture 변경만으로는 지적이 고쳐지지 않으므로 하지 않았다.
- **`stage6`의 시험 순서 (기존 시험의 손질).** `stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`(Copilot)의 마지막 개별 확인 앞에 `h.settle()`을 더했다.
  - 이 시험은 [모두 수락] 바로 뒤, 그 편집의 분석이 끝나기 전에 다음 조각을 확인했다. 조립은 분석이 바뀐 검토를 `Review inputs changed`로 거절하도록 설계되어 있다.
  - 검토 패널이 줄 비교를 배경에서 만들면서 작업의 차례가 바뀌었다. 그래서 그 거절이 늘 나고, 시험이 검토 교체를 기다리다 멈췄다(검증: 검토 패널만 기준 커밋으로 되돌리면 통과하고, 거절 알림을 찍어 원인을 확인했다).
  - 사람의 차례(분석 뒤에 확인)를 따르게 했다. 조립의 동작은 바꾸지 않았다.

새로 지은 화면 라벨. 영어 / 한국어로 적는다. 새 상태 낱말은 없다(쓴 상태 낱말은 ux 3절의 `알 수 없음`, `모름`, `쓸 수 없음`이다).

- 실행
  - `Running · {kind} · {title} · {file} · Line {n}` / `실행 중 · {kind} · {title} · {file} · 줄 {n}`(파일을 더했다)
  - ` · iteration {k} / {total}` / ` · {k}회 / {total}회`(전에는 ` · {k} iterations` / ` · {k}회`)
  - ` · iteration {k} / Unknown duration or count (count given by the run)` / ` · {k}회 / 모름(실행이 정하는 횟수)`
  - ` · iteration {k} / Unknown duration or count (no plan of this run)` / ` · {k}회 / 모름(이 실행의 계획 없음)`
  - `{file} · Line {n}` / `{file} · 줄 {n}`, `File unknown` / `파일 알 수 없음`
  - `{state} · Execution position · {file} · Line {n}` / `{state} · 실행 중 위치 · {file} · 줄 {n}`
  - `Observation time · {time} · {clock} clock` / `관찰 시각 · {time} · {clock} 시계`(시각의 글만 바뀌었다)
  - `Documents to save · {names}` / `저장할 문서 · {names}`
  - `DUT profile or target differs from the last run · Last run · {file} · {stage}` / `DUT 프로필 또는 대상이 마지막 실행과 다름 · 마지막 실행 · {file} · {stage}`
- 결과
  - `{word} ({reason})` / `{word}({reason})`
  - 이유 낱말은 `hbs_cli.md` 7.2의 것을 그대로 썼다.
    - `Paused within window` / `창 안에서 일시 정지`, `No samples` / `표본 없음`, `Straddled boundary` / `가장자리에 걸침`
    - `Observation gap` / `관측 공백`, `Insufficient samples` / `표본 부족`, `Weak evidence` / `약한 근거`
    - `Previous failure` / `앞의 실패`, `Previous error` / `앞의 오류`
    - `Not applicable` / `해당 없음`, `Required feature missing` / `필요한 기능 없음`
  - `File unknown` / `파일 알 수 없음`, `{file} · Line {n}` / `{file} · 줄 {n}`
  - 시각: `{a}..{b} {unit}`, `{n} {unit}`(단위 `s`, `ms`, `us`, `ns`. 두 언어가 같다)
- 팩 관리자
  - `Pack location · {place}` / `팩 자리 · {place}`
  - `Declarations not contributed (conflict or pin)` / `선언을 주지 않음(충돌 또는 고정)`
  - `Driver · {id} · Implements {types} · Transport {transports}` / `드라이버 · {id} · 구현 {types} · 통신 수단 {transports}`
  - `Type · {type}` / `타입 · {type}`
  - `Inspect folder for the run lines, interpreter and files` / `실행 줄·인터프리터·파일은 폴더 검사로 봄`
  - `Included in digest · {n} more files (in the detail list)` / `해시 범위 · 외 {n}개 파일(상세 목록에 있음)`
  - `{n} more lines (in the detail list)` / `외 {n}줄(상세 목록에 있음)`
- 대화
  - `Kind · {kind}` / `종류 · {kind}`, `Target · {path}` / `대상 · {path}`, `Tool call · {id}` / `도구 호출 · {id}`
  - `Not reported by the agent` / `에이전트가 알리지 않음`
  - `Redacted copy` / `가린 사본`(전에는 `Projected fields` / `가림 사본의 필드`)
  - `Hidden fields · {keys}` / `가린 필드 · {keys}`, 빈 목록은 `None` / `없음`. 전에는 칩이 `Protected fields omitted` / `보호된 필드 생략`, 목록이 `보호 필드 가림`이었다.
  - `Redacted copy · {hidden}` / `가린 사본 · {hidden}`(고르기 목록)
- 검토
  - `Lines {a} → {b}` / `줄 {a} → {b}`, `Lines {n} added` / `줄 {n} 추가`, `Lines {n} removed` / `줄 {n} 삭제`, `No changed line` / `바뀐 줄 없음`
  - `- {n}: {text}`, `+ {n}: {text}`(두 언어가 같다)

고른 아이콘. 키트의 아이콘 스물에서 골랐다. ux 3절 "라벨의 아이콘" 표에 적는 일은 리드에게 요청 2다.

- 벤치 패널·모니터의 상태 줄: `Severity`대로 Info, Success(`안전(확인됨)`), Warning, Error(`안전 미확인`, 결함).
- 채널 행: 확인됨 Success, 실패 Error, 그 밖 Warning. 장비 행에 매이지 않은 채널은 적어도 Warning.
- 유휴 카운트다운 Warning.
- 통전 기록부 줄: 찾는 중 Search, 쓸 수 없음 Warning, 남은 채널 있음 Warning, 없음 Info.
- 디버그 띠: 벤치 전원 공급 중과 일시 정지 한계의 카운트다운 Warning.
- 팩: 허용된 상태(`제품 자리(확인됨)`, `명시 허용`), `코드 없음`, 검증 수준은 Info. 그 밖의 상태, `샌드박스 없음`, 해시 범위 밖, 충돌, 레지스트리 문제는 Warning.
- 대화: 세션 닫힘 Info, 여는 중·닫는 중 Refresh, 쓸 수 없음 Warning.

계약 문서
- 다음 열 문서에 FX-UI2b 절을 더했다: `hbs_runs.md`, `hbs_station.md`, `hbs_assist.md`, `hbs_view_run.md`, `hbs_view_results.md`, `hbs_view_bench.md`, `hbs_view_monitor.md`, `hbs_view_packs.md`, `hbs_view_conversation.md`, `hbs_view_review.md`.
- `hbs_view_run.md`의 새 절이 앞 절의 "마지막 실행 다시는 RunsSnapshot의 마지막 선택으로…"에 FR-UXB-28의 조건을 더한다.
- `hbs_agent.md`는 바꾸지 않았다(FR-FNB-29를 하지 않았다).

루트 fixture
- 새 파일 하나 `fixtures/s6/acp/titled-permission.json`을 더했다. 제목·종류와 위치 둘이 든 손 권한 요청이다.
- 기존 fixture는 바꾸지 않았다.

## 수용 기준별 근거
1. 지적마다의 처리는 위 목록에 있다.
   - FR-UXB-10(뷰 몫), 11, 16, 17·FR-ALL-24, 22, 23·FR-ALL-21, 26, 27, 28, 32, FR-GAP-20의 (3), FR-GAP-7의 남은 몫은 고쳤다. 시험 이름과 고치기 전의 실패를 적었다.
   - FR-FNB-29는 범위 밖이 꼭 필요해 요청했다.
2. 판정 96의 4절 판단이 걸린 지적은 이 꾸러미에 없다. 동작을 바꾼 화면은 해당 계약 문서에 절을 더했다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 확인은 기준에 넣지 않았다.
   - 화면은 창 없는 gpui 시험에서 그린 글(`text:`)과 상태 선택자(`status:<아이콘>:<글>`)로 확인했다.
   - 조립의 연결은 `hbstudio`의 앱 하네스로 확인했다.
4. 핵심 gate는 PASS다.

## 설계 결정과 이유
- **심각도는 모델이 정하고 아이콘은 뷰가 고른다.** 벤치 패널과 모니터가 같은 판단을 쓴다. 뷰끼리는 의존할 수 없다. 그래서 `hbs_station`에 `Severity`와 짝 함수를 두었다. 낱말과 뜻이 한 곳에 묶인다.
- **패널의 상태 줄은 키트의 `StatusLabel`이다.** 팩 목록·상세와 대화는 그리는 글을 기록하는 기존 방식을 지켜야 했다(`TextFrame`, 가상 목록의 행). 그래서 아이콘과 글을 직접 그리고, 키트와 같은 `status:` 선택자를 붙였다.
- **반복 회차의 전체는 조립이 준다.** `hbs_view_run`은 `hbs_plan`에 의존하지 않는다(`Cargo.toml`은 보호 경로). 그래서 `LoopRounds` 함수를 패널에 주입했다(`RunPanel::set_loop_rounds`, 조립은 `register_run_events`에서 단다).
  - 조립은 실행한 테스트 파일의 열린 문서의 분석 계획을 쓴다. 그 계획의 첫 파일 다이제스트가 요청의 다이제스트와 같을 때만 답한다(다른 바이트의 계획으로 짓지 않는다).
  - 엔진이 경로에 넣는 `iter:<k>`는 빼고 견준다. 답의 길이가 프레임의 회차 수와 다르면 답이 없는 것으로 본다.
- **시각은 반올림하지 않는다.** 가장 큰 단위에 정확한 소수로 쓴다. 읽기 쉽고 값을 잃지 않는다. 구간은 늦은 끝의 단위 하나로 쓴다.
- **원인 행은 결과 행과 따로 둔다(`ShownRecord::causes`).** 판정이 없는 행에 판정을 지어 결과 행으로 넣지 않으려는 것이다. 줄 비교와 Enter는 같은 경로(`RowRef`)를 쓴다.
- **고른 팩의 상세는 레지스트리에서 곧바로 짓는다.** 고르기만으로 엔진 세션을 띄우지 않으려는 것이다. 엔진만 읽는 것(실행 줄, 인터프리터, 해시 파일)은 [폴더 검사]로 보라고 적는다.
- **확인 글은 줄 수로 한도를 둔다.** 키트 대화상자(FX-UI1b)를 고치지 않고 단추를 손 닿는 곳에 둔다. 빠진 줄은 세어서 말하고, 전부가 패널의 상세 목록에 있다.
- **마지막 실행 다시는 다른 DUT·대상에서 거절한다.** 묻는 창을 새로 짓지 않고 단추를 이유와 함께 끈다. 그 이유가 마지막 실행의 DUT와 단계를 말하므로, 사람이 상태 표시줄에서 고른다(원칙 7).
- **줄 비교는 검토 모델이 짓고 뷰가 배경에서 부른다.** 문서 크기에 비례하는 일이라 그리기 밖에서 한다. `ReviewRow`에 칸을 더하지 않았다. 범위 밖 시험(`tests/fx_ui2/mod.rs`)이 그 구조체를 리터럴로 짓기 때문이다.
- **가린 필드는 키 이름으로 적는다.** 사본이 싣지 않은 키를 원본의 TOML에서 파일 차례로 센다. 고정된 설명서 표에 기대지 않는다.

## gate 출력
```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_assist, hbs_runs, hbs_station, hbs_view_bench, hbs_view_conversation, hbs_view_monitor, hbs_view_packs, hbs_view_results, hbs_view_review, hbs_view_run, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_assist (fixtures/s6/acp/titled-permission.json), hbs_view_conversation (fixtures/s6/acp/titled-permission.json)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 11 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1543 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 407 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- FR-FNB-29: 정책과 fixture는 그대로다(요청 1).
- FR-UXB-16의 둘째 몫: 권한 카드는 여전히 기록 아래에 쌓인다. 기록 안의 도구 카드 자리에 두는 일은 지시의 한 줄에 없어 하지 않았다.
- FR-UXB-17의 셋째 몫: 입력란 위의 변경 요약 막대(ux 8.1 [출발점])는 지시의 한 줄에 없어 하지 않았다.
- FR-UXB-13(행의 글 복사): 판정 96 3절은 FX-UI2b에 넣었지만 지시의 지적 표에는 없다. 하지 않았다.
- 원인 행에서 원문 줄로 가는 길(FR-GAP-7)은 결과 패널에서만 열었다. `hbs run` 콘솔의 노드 오류는 FX-CLI2의 몫이다.
- 소유자 확인 필요
  - 벤치 패널·팩 목록 행·대화 패널에서 아이콘의 크기와 줄 맞춤.
  - 검토 상세의 deleted·created 색과 줄의 들여쓰기.
  - 권한 카드의 줄 배치. 긴 대상 경로의 줄바꿈.
  - [저장하고 실행] 곁의 저장 목록이 길 때.
  - 칩의 가린 필드 목록이 길 때(`ecu_a.dut.toml`은 열 개 남짓이다).

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **FR-FNB-29.** 위치 없는 `edit`·`delete`·`move` 권한의 자동 거절을 켜려면 앱 수준 시험 둘이 바뀌어야 한다. `crates/hbstudio/tests/fx_ui2/profile_review.rs`(범위 밖)와 `stage6`이다.
   - 둘은 `fixtures/s6/scenario/review.script`의 위치 없는 편집 권한 카드를 기다린다.
   - 그 각본에 "사본 안 locations"를 넣으려면 재생 상대가 응답 줄에 실행 때의 사본 경로를 넣어야 한다. 사본 폴더 이름에 시각이 들어 있어 각본을 쓰는 때에는 모른다. 예를 들어 재생 상대(`hbs_testkit`, 범위 밖)가 `session/new`의 `cwd`를 응답 줄의 자리 표시에 바꿔 넣는 지시어가 있으면 된다.
   - 또는 두 시험의 권한 종류를 위치가 필요 없는 것으로 바꾸는 판단이 필요하다.
   - 그 뒤 할 일(FX-UI2 보고의 요청 1과 같다):
     - `hbs_agent/src/acp/policy.rs`의 `Denial::NoLocation`
     - `hbs_assist` 표시 한 줄
     - `fixtures/s6/acp/`의 `supervised-turn.script`, `permission-lifecycle.script`, `permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`과 `review.script`의 편집 권한 요청에 `locations`를 넣는 일
2. **ux 3절 "라벨의 아이콘" 표.** 이 꾸러미가 고른 아이콘(위 "고른 아이콘")을 적는 일. `docs/spec/ux.md`는 범위 밖이다.
3. **설명서와 `hbstudio.md`.** 조립의 새 몫을 적는 일.
   - `LoopRounds`(실행한 바이트의 계획에서 반복 횟수)
   - 첨부 후보의 가린 필드
   - 설명서의 해당 흐름(실행 위치의 파일과 회차, [저장하고 실행]의 목록, [마지막 실행 다시]의 거절, 결과의 원인 행에서 줄로, 팩 관리자의 단추 이유와 상세, 검토의 줄 비교, 권한 카드)
4. **FR-UXB-16의 둘째 몫(카드의 자리), FR-UXB-17의 요약 막대, FR-UXB-13.** 판정 96이 FX-UI2b에 넣었으나 지시의 한 줄에 없다. 다음 꾸러미에 넣을지 판단을 바란다.
5. **`stage6`의 `h.settle()` 하나.** 조립의 "분석이 바뀐 검토는 거절"과 시험의 차례가 맞지 않던 것을 시험 쪽에서 고쳤다. 사람이 분석 전에 확인하면 `Review inputs changed`를 받고 다시 해야 한다. 이 동작을 그대로 둘지 판단을 바란다(지금도 설계대로다).

REPORT FX-UI2b b8f7d9dee9c655bb086e62dbd8b7a2e6399165b9 gate=PASS

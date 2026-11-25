# FX-UI2 보고
- rev: 16 | package: FX-UI2 | status: done
- branch: pkg/FX-UI2 | commit: 0145946e9693d2e88fd903c3f04624bcbda12d0a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일. 고침은 시험 이름과 고치기 전 코드에서 실패하는 것을 적었다. 요청은 범위 밖이라 고치지 않은 것이다.

- **FR-ALL-04 (차단) 고침.** DUT 프로필만 바꾼 제안의 오름은 계획 비교가 그 오름을 붙인 동작의 줄(테스트 파일)로 다음 실행 확인에 들어간다.
  - 수락 처리에서 두 거름을 없앴다. 받아들인 파일의 다이제스트와 같은 자리만 남기던 것, 바뀐 줄에 걸친 자리만 남기던 것이다.
  - 이름을 댈 수 없는 파일(바뀌지 않은 가져온 그룹)의 오름은 받아들인 문서의 바뀐 줄이 대신한다. 그래서 계획이 올랐는데 줄 목록이 비는 일은 없다.
  - `ReviewedLine`에 그 줄이 든 파일(`file: RunInputFile`)을 더했다.
  - 시험 `hbstudio` `fx_ui2::profile_review::an_accepted_profile_change_lists_the_tests_raised_lines_before_the_next_run`
    - 각본 에이전트가 DUT 사본의 `features`에 `deep_sleep`을 더한다. 그러면 건너뛰던 테스트의 `main.on`이 돈다.
    - 개별 확인으로 수락하면, 다음 실행의 `run_review`가 테스트 7행 `    main.on`을 Energize로 나열한다.
    - 고치기 전: 줄이 없어 `run_review`가 `None`이고 "the next run skipped the review"로 실패한다.
  - 단위 시험
    - `hbstudio`: `reviewed_line_tests::a_profile_change_lists_the_test_line_and_stands_for_an_unnamed_file_with_its_own_lines`, `every_raised_line_is_listed_once_in_its_own_file_on_the_saved_revision`. 둘째 시험은 앞 시험이 박아 둔 "바뀐 줄만" 규칙을 이 판단대로 바꾼 것이다.
    - `hbs_runs`: `a_profile_change_is_reviewed_with_the_test_line_and_changes_when_that_test_does`.
- **FR-ALL-05 (차단) 고침.** 수락한 줄의 기록을 앱 로컬 폴더의 `reviewed-run-inputs.txt`에 둔다. `Runs::keep_reviews_in`이고, 조립이 창을 등록할 때 부른다.
  - 시작할 때 백그라운드에서 읽고, 바뀔 때마다 옆에 써서 옮긴다.
  - 읽는 중이거나 읽지 못한 기록은 빈 것으로 치지 않는다. 그동안 모든 실행이 그 이유를 단 확인을 거친다(fail closed).
  - 쓰기 실패는 `RunsEvent::ReviewRecordFailed`로 알린다.
  - 시험 `hbs_runs`
    - `reviewed_input::accepted_lines_outlive_the_session_that_accepted_them`. 고치기 전: 둘째 모델의 `run_review`가 `None`.
    - `an_unreadable_record_is_reviewed_and_an_unwritten_one_is_announced`.
    - 단위 `an_unknown_earlier_record_is_reviewed_once_and_then_spent`, `the_record_keeps_every_field_and_refuses_what_this_version_did_not_write`.
  - 시험 `hbstudio` `fx_ui2::lines_accepted_before_a_restart_are_reviewed_before_the_first_run_after_it`. 앱 둘로 돌린다. 고치기 전: 기록 파일이 없고, 둘째 앱의 첫 실행에 확인이 없다.
- **FR-ALL-01의 화면 몫 (차단) 고침.**
  - 실행 설정의 「테스트 · X」와 「커서 위치의 테스트 · X」는 그 테스트의 이름(첫 `id`, 없으면 제목)을 보낸다.
  - 그 이름이 같은 파일의 다른 테스트의 제목이나 `id`이기도 하면 선택지를 `쓸 수 없음(다른 테스트도 고르는 이름 · <이름>)`으로 끈다. 첫 일치를 고르지 않는다.
  - 시험 `hbs_view_run` `run::fx_ui2::a_test_choice_names_exactly_that_test_and_a_name_two_tests_answer_to_is_refused`. 테스트는 제목 Banner·id first와 제목 Other·id Banner 둘이다. 고치기 전: Banner의 범위가 `Test("Banner")`이고 Other도 켜져 있다.
- **FR-ALL-10 (주요) 고침.** 끝난 실행은 마지막 디버그 보고의 프레임을 `실행 중`으로 그리지 않는다.
  - 시험 `run::fx_ui2::a_finished_debug_run_shows_no_running_position_and_its_own_end_words`. 고치기 전: `실행 중 · 테스트 · Power · 줄 3` 등이 그려진다.
- **FR-ALL-11, FR-UXB-7 (주요) 고침.** 실행이 없으면 첫 줄은 다음 실행의 대상이다.
  - `대상 · 시뮬레이션 실행` 또는 `대상 · 벤치 실행`이다. 설정 창과 같은 글이다. 대상을 고르지 않았으면 `대상을 고르지 않음`이다.
  - 시험 `run::fx_ui2::without_a_run_the_panel_names_the_next_target_and_no_stage_word`.
  - 시험 `surface::panel_and_settings_share_the_supplied_models_and_no_run_shows_no_stage_word`. 앞 시험이 박아 둔 `시뮬레이션 실행`을 바꿨다.
  - 고치기 전: 대상과 상관없이 `시뮬레이션 실행`이다.
- **FR-ALL-13 (주요) 고침.** 실행 전 확인의 줄 목록에 줄 커서를 두었다.
  - 포커스가 확인 화면 안(두 단추)에 있으면 위·아래, Page Up·Page Down(4줄), Home·End가 커서를 옮기고 그 줄로 스크롤한다.
  - 커서 줄에 `>` 표시가 붙고 `<k> / <n>줄 · …`이 보인다.
  - 시험 `run::fx_ui2::a_rerun_confirmation_asks_to_be_revealed_and_its_lines_are_read_to_the_end_by_keys`. 30줄을 두고 End를 누르면 30번째 줄이 그려지고 1번째가 사라진다. 고치기 전: 키가 목록에 닿지 않아 30번째 줄이 그려지지 않는다.
- **FR-ALL-14, FR-GAP-8, FR-UXB-3 (주요) 고침.** 대화 기록의 행을 메시지에서 메시지의 줄로 바꿨다.
  - 메시지마다 머리 행이 하나, 본문 줄마다 행이 하나다. 72자보다 긴 줄은 다음 행으로 이어진다.
  - 행 높이가 같은 가상 목록이다.
  - 기록 영역이 포커스를 받고, 위·아래, Page Up·Page Down(10행), Home·End로 움직인다.
  - 끝에 있으면 새 행을 따라간다. 사람이 위로 올려 읽는 중이면 그 자리에 둔다.
  - 시험 `hbs_view_conversation` `tests::a_long_answer_is_read_to_its_last_line_and_the_history_follows_the_newest_row`. 고치기 전: 한 메시지가 64 px 한 행이라 60번째 줄과 긴 줄의 끝이 그려지지 않고, 새 행을 따라가지 않는다.
  - 키트(`hbs_ui`)는 고치지 않았다.
- **FR-UXB-4 (주요) 고침.** 다시 실행의 확인 화면이 그려질 때 패널이 `RevealReview`를 내고, 조립이 실행 패널을 앞으로 낸다.
  - 시험 `run::fx_ui2::a_rerun_confirmation_asks_to_be_revealed_…`: 사건이 한 번 온다.
  - 시험 `hbstudio` `fx_ui2::the_run_panel_comes_forward_when_it_shows_a_rerun_confirmation`: 결과 패널이 앞에 있을 때 실행 패널이 앞으로 나온다.
  - 고치기 전: 사건도 구독도 없어 결과 패널이 앞에 남는다.
- **FR-UXB-5 (주요) 일부 고침, 나머지는 요청 4.**
  - 상태 표시줄 단추, Ctrl+Shift+F12, 벤치 패널 단추가 요청을 보낼 수 없으면 알림이 이유와 할 일을 보인다: `안전 상태로 · 쓸 수 없음(<이유>) · 요청을 보내지 않음: 장비를 직접 확인하세요`. 이유는 벤치 패널과 같은 `safety_request_unavailable_in`에서 온다.
  - 시험 `hbstudio` `fx_ui2::make_safe_that_cannot_be_sent_says_why_and_what_to_do`. 고치기 전: 알림이 없다.
  - 상태 표시줄 단추가 늘 켜진 모양인 것은 `hbs_shell`이 그린다(범위 밖).
- **FR-UXB-6 (주요) 일부 고침, 나머지는 요청 5.**
  - 수락하지 않은 제안 조각이 남아 있으면 새 요청을 보내지 않는다. 대화에 `검토하지 않은 제안이 남음` 행을 단다. 그 행은 조각 수, 새 요청이 그 제안을 버린다는 것, 같은 요청을 한 번 더 보내면 버리고 보낸다는 것을 말한다.
  - 같은 검토 위에서 같은 글을 다시 보내면 간다.
  - 시험 `hbstudio` `fx_ui2::a_new_request_over_unreviewed_proposals_is_told_first_and_goes_when_sent_again`. 고치기 전: 첫 보내기에 검토가 비워진다.
  - 다음 요청이 앞 턴의 사본 위에서 일하는 것은 하지 않았다. 검토가 "문서 없음(제안)"으로 적은 몫이다.
- **FR-UXB-8 (주요) 고침.**
  - 만료 입력
    - 허가의 만료는 `만료 · 지금부터 시간 수`로 적는다. 1부터 `PERMIT_HOURS_MAX`(24×366)까지의 정수 시간이다.
    - 적은 때의 UTC 시각을 `만료 시각 · YYYY-MM-DD HH:MM:SS UTC · UTC 초 n`으로 보이고, 보인 그 값을 보낸다.
    - 범위 밖의 값, 소수, 0, 음수는 거절한다. 확인할 때 그 시각이 이미 지났으면 다시 적게 한다.
  - 테스트 묶음
    - 조립이 지금 테스트의 실행 입력 다이제스트를 `offer_test_bundle`로 준다.
    - `지금 테스트의 입력으로 채우기 · <경로>` 단추가 칸을 채운다. 다이제스트가 없으면 이유를 보인다.
  - 시험 `hbs_view_bench`
    - `approval::tests::permit_requires_an_expiry_…`(바꿈): "4102444800"을 시간으로 보고 거절하고, 24시간이면 `NOW + 86400`을 보낸다.
    - `keyboard_reaches_…`(바꿈): 48시간을 친다.
    - 새 시험: `utc_text_is_the_civil_date_of_the_seconds`, `the_current_tests_bundle_is_offered_and_fills_the_field_or_says_why_not`.
    - 고치기 전: UTC 초를 그대로 받고, 시각을 보이지 않고, 테스트 묶음 제안이 없다.
  - 시험 `hbstudio` `run::resident::approval_dialogs_…`의 입력도 시간으로 바꿨다. 대화록 비교에서는 먼저 만료가 "그 시각 + 하루"인지 확인한 뒤, 시계로 정해진 그 숫자만 손 대화록의 값으로 바꿔 비교한다.
- **FR-UXB-9 (주요) 고침.**
  - 연 기록에 DUT 프로필, 테스트 파일, 선택, 플래그, 팩마다의 상태 줄을 보인다. 허용되지 않은 채 쓰인 팩은 Warning 아이콘이다.
  - 이력 행의 세부에 DUT, 파일 이름, 선택, 플래그, 허용되지 않은 팩을 보인다. 값은 `RunEntry::header`에서 온다.
  - 시험 `hbs_view_results`: `results::fx_ui2::an_opened_record_shows_its_dut_files_selection_flags_and_pack_states`, `history_rows_name_the_dut_files_and_selection_of_each_run`.
  - 시험 `hbs_runs`: `results::a_missing_record_folder_is_an_empty_history_and_rows_keep_their_header`.
  - 고치기 전: 그 줄들과 세부가 없다.
  - `results::open_compare_follow_…`은 첫 결과 행까지 내려가는 행 수에 문맥 줄을 더했다.
- **FR-GAP-1 (주요) 고침.**
  - Station이 허가 요청의 답 관찰에 실린 `permit` 이름을 `BenchSnapshot::permits`(`IssuedPermit`)에 남긴다.
  - 벤치 패널이 그 허가를 `무인 실행 허가 · <id> · 만료 <UTC> · <묶음> · 명령줄: hbs run … --arm <id>`로 그린다.
  - 시험 `approval::tests::permit_requires_…`: Station이 id·세대·만료·묶음을 남긴다.
  - 시험 `tests::an_issued_permit_shows_its_id_expiry_and_the_command_line_that_takes_it`.
  - 고치기 전: 그 필드를 읽는 곳이 없다.
- **FR-GAP-7 (주요) 고침. 그 줄로 가는 길은 남았다.**
  - 기록의 노드 오류와 가드가 거부한 동작을 `RunResults::problems()`로 모은다.
  - 결과에 `노드 오류 · 줄 n · …` 행과 `가드 거부 · 줄 n · <역할>.<동사> · <규칙과 값>…` 행을 그린다. 규칙은 `정격 하한 미만`, `최대 초과` 같은 글이다.
  - 시험 `hbs_runs` `results::a_refused_call_of_the_record_keeps_its_line_and_rules`. 손 기록 `foreign_setpoint`를 쓴다.
  - 시험 `hbs_view_results` `results::fx_ui2::node_errors_and_refused_calls_show_their_line_and_cause`.
  - 고치기 전: 원인 행이 없다.
  - 그 행에서 Enter로 원문 줄로 가는 길은 만들지 않았다. 원문 줄로 가기가 결과 행의 줄 비교에 묶여 있어서다.
- **FR-GAP-12 (경미) 고침.**
  - 조립이 시작할 때 통전 기록부를 읽는다. 남은 채널이 있으면 `통전 가능성 남음 · 벤치/장비/끝점/채널/역할 · 벤치를 연결해 안전 상태로 보내거나 장비를 직접 확인하세요`로 알린다. 읽지 못하면 그 이유를 알린다.
  - 시험 `hbstudio` `fx_ui2::channels_left_energized_by_an_earlier_session_are_named_at_start`. 고치기 전: 벤치 패널을 열어야만 보인다.
  - 연결 없이 안전 상태로 보내는 화면 경로(`hbs safe`)는 만들지 않았다.
- **FR-ALL-23, FR-UXB-15 (경미) 고침.**
  - 실행 모델이 `RunView::stop_pending`(보낸 정지의 답을 기다리는 중)을 낸다.
  - 그동안 정지는 `쓸 수 없음(엔진 응답 대기)`이다. 시작 답을 기다리는 동안은 `쓸 수 없음(시작 중)`이다.
  - 키와 명령의 정지도 단추와 같은 이유로 거절한다.
  - 시험 `run::fx_ui2::stop_is_off_with_its_reason_while_a_stop_awaits_its_reply_and_while_starting`.
  - `hbs_runs` `runs::second_stop`의 두 시험에 확인을 더했다: 기다리는 동안 참이고, 답이 온 뒤 거짓이다.
  - 고치기 전: 기다리는 동안 정지가 켜져 있고, 시작 중의 이유가 `정지할 실행 없음`이다.
- **FR-UXB-14 (경미) 고침.** 끝난 실행의 디버그 띠 위치 줄은 실행 상태 줄과 같은 끝 낱말을 쓴다.
  - 시험 `run::fx_ui2::a_finished_debug_run_…`. 고치기 전: `끝남`.
- **FR-FNB-8 (경미) 고침.** 기록 부모 폴더가 없으면 이력은 빈 `Ready`다.
  - 시험 `hbs_runs` `results::a_missing_record_folder_is_an_empty_history_…`.
  - 시험 `hbstudio` `fx_ui2::a_project_that_never_ran_has_an_empty_history`.
  - 고치기 전: `Failed`.
- **FR-FNB-19 (경미) 고침.**
  - 한 턴의 사본 이름이 대소문자를 접어 겹치면, 뒤의 것에 부모 폴더 이름을 앞에 붙인다(`beta__pack.toml`). 그래도 겹치면 번호를 더 붙인다.
  - 시험 `hbstudio` 단위 `copy_name_tests::documents_with_one_file_name_get_distinct_copy_names`. 고치기 전: 이름이 같아 사본 준비가 `DuplicateName`으로 실패한다.
  - 사본 폴더는 평평한 채다.
- **FR-FNB-29 (경미) 요청 1.**
  - 위치 없는 편집·삭제·이동 권한을 거절하는 정책을 `hbs_agent`에 만들어 확인했다.
  - 그런데 루트 `fixtures/s6/acp/`의 손 대화록과 `fixtures/s6/scenario/review.script`가 위치 없는 `edit` 권한을 허용 대상으로 박아 두었다. 그 상태로는 `hbs_agent`와 `hbstudio`의 시험이 깨진다.
  - 루트 `fixtures/`는 이 꾸러미의 범위 밖이라 정책 변경을 되돌렸다.
- **보드의 후속 후보 (경미) 고침.**
  - 팩 관리자가 허용 기록 문제를 값으로 쥔다. 화면 언어가 바뀌면 그 줄이 아직 보이는 동안 곧바로 새 언어로 다시 짓는다. 뒤에 온 다른 알림은 덮지 않는다.
  - 시험 `hbs_view_packs` `manager::tests::the_unreadable_trust_record_line_follows_the_language_at_once`.
  - `surface::one_language`의 감지 표가 찾는 원래 줄은 제자리에 그대로 두었다.

새로 지은 화면 라벨. 영어 / 한국어로 적는다. 새 상태 낱말은 없다.

- 실행
  - `Name also selects another test · {name}` / `다른 테스트도 고르는 이름 · {name}`
  - `Target not selected` / `대상을 고르지 않음`
  - `Line {k} of {n} · Up, Down, Page Up, Page Down, Home, End` / `{k} / {n}줄 · 위, 아래, Page Up, Page Down, Home, End`
- 수락 기록
  - `Reading the record of accepted changes · {path}` / `수락한 변경 기록을 읽는 중 · {path}`
  - `Record of accepted changes unreadable · {path} · {reason}` / `수락한 변경 기록을 읽지 못함 · {path} · {reason}`
  - `Record of accepted changes not saved · {path} · {cause} · the next session may not show these lines` / `수락한 변경 기록을 저장하지 못함 · {path} · {cause} · 다음 세션에서 이 줄들을 보이지 못할 수 있음`
  - `Not a record of accepted changes of this version` / `이 버전의 수락한 변경 기록이 아님`
  - `Line {n} unreadable` / `{n}행을 읽지 못함`
  - `An accepted input without lines` / `줄이 없는 수락한 입력`
  - `Invalid UTF-8 at byte {n}` / `{n}바이트에서 잘못된 UTF-8`
  - `Larger than {n} bytes` / `{n}바이트보다 큼`
  - `Path is not Unicode · {path}` / `유니코드가 아닌 경로 · {path}`
- 결과
  - `DUT profile · {name} · {path}` / `DUT 프로필 · {name} · {path}`
  - `Test file · {path}` / `테스트 파일 · {path}`
  - `Selection · Every test` / `선택 · 모든 테스트`
  - `Selection · Test {…} · Tag {…}` / `선택 · 테스트 {…} · 태그 {…}`
  - `Flags · None` / `플래그 · 없음`
  - `Flags · {…}` / `플래그 · {…}`
  - `Debug run` / `디버그 실행`
  - `Pack in development` / `개발 중인 팩`
  - `Pack · {id} {version} · {state}` / `팩 · {id} {version} · {state}`
  - `Pack place · {place} · Not read` / `팩 자리 · {place} · 읽지 않음`
  - `Pack {id} · {state}` / `팩 {id} · {state}`
  - `Node error · Line {n} · …` / `노드 오류 · 줄 {n} · …`
  - ` · value {v}` / ` · 값 {v}`
  - `Guard refused · Line {n} · …` / `가드 거부 · 줄 {n} · …`
  - `Above maximum` / `최대 초과`
  - `Negative value` / `음수 값`
  - `Not comparable with the limit` / `한계와 견줄 수 없음`
  - `No limit bound` / `한계가 묶이지 않음`
  - `Precondition unverified` / `사전 조건 확인 불가`
  - `Effect not allowed on this target` / `이 대상에서 허용되지 않는 효과`
  - `Group not offered by the endpoint` / `끝점이 알리지 않은 그룹`
  - 팩 상태, `정격 하한 미만`, `수동 개입`은 ux 3절의 고정 문구다.
- 벤치
  - `Unattended permit · {id} · Expires {utc} · {bundle} · Command line: hbs run … --arm {id}` / `무인 실행 허가 · {id} · 만료 {utc} · {bundle} · 명령줄: hbs run … --arm {id}`
  - `No test bundle` / `테스트 묶음 없음`
  - `Test bundle sha256:{hex}` / `테스트 묶음 sha256:{hex}`
  - `Expiry · Hours from now` / `만료 · 지금부터 시간 수`
  - `Expires · {utc} · UTC seconds {n}` / `만료 시각 · {utc} · UTC 초 {n}`
  - `Expires · Unset` / `만료 시각 · 설정 안 함`
  - `Expiry · Unavailable (a whole number of hours from 1 to 8784)` / `만료 · 쓸 수 없음(1부터 8784까지의 정수 시간)`
  - `Expiry hours required` / `만료까지의 시간 필요`
  - `Expiry {utc} has passed · Type the hours again` / `만료 시각 {utc}이 지남 · 시간을 다시 적을 것`
  - `Use the current test's inputs · {path}` / `지금 테스트의 입력으로 채우기 · {path}`
  - `Current test's inputs · Unavailable ({reason})` / `지금 테스트의 입력 · 쓸 수 없음({reason})`
- 조립 알림
  - `Make safe · Unavailable ({reason})` / `안전 상태로 · 쓸 수 없음({reason})`
  - ` · The request was not sent: check the devices directly` / ` · 요청을 보내지 않음: 장비를 직접 확인하세요`
  - `May still be energized · {names} · Connect the bench and make it safe, or check the devices directly` / `통전 가능성 남음 · {names} · 벤치를 연결해 안전 상태로 보내거나 장비를 직접 확인하세요`
  - `Unreviewed proposals remain` / `검토하지 않은 제안이 남음`. 본문은 `{n} proposed parts are not accepted yet. …` / `아직 수락하지 않은 제안 조각 {n}개가 있습니다. …`

계약 문서
- 다음 일곱 문서에 FX-UI2 절을 더했다: `hbs_runs.md`, `hbs_station.md`, `hbs_view_run.md`, `hbs_view_results.md`, `hbs_view_bench.md`, `hbs_view_conversation.md`, `hbs_view_packs.md`.
- `hbs_runs.md`의 "단일 테스트 선택에는 그 제목"과 `hbs_view_conversation.md`의 "이력 행은 64 px"는 판단대로 고쳤다.

## 수용 기준별 근거
1. 지적마다의 처리는 위 목록에 있다.
   - 고친 지적에는 시험 이름과 고치기 전의 실패를 적었다.
   - FR-FNB-29는 범위 밖이라 요청했다.
   - FR-UXB-5·6과 FR-GAP-7은 일부만 고쳤다. 남은 몫은 아래 "남은 것"과 요청에 적었다.
2. 판단 D-16의 화면 몫: 실행 설정의 한 테스트 선택과 커서 위치의 테스트는 정확히 그 테스트 하나를 가리킨다. `hbs_view_run.md`와 `hbs_runs.md`를 그대로 고쳤다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 확인은 기준에 넣지 않았다.
   - 화면은 창 없는 gpui 시험에서 그린 글(`text:` 선택자), 포커스, 프레임으로 확인했다.
   - 엔진과 에이전트가 필요한 흐름은 재생 상대(`hbs-peer` 각본)와 실제 Station 세션으로 확인했다.
4. 핵심 gate는 PASS다.

## 설계 결정과 이유
- **수락 기록은 앱 로컬 폴더의 판 있는 텍스트 파일이다.**
  - 프로젝트 폴더에 두지 않은 이유: 프로젝트 폴더는 버전 관리로 나갈 수 있다.
  - UI 상태 파일에 넣지 않은 이유: FX-UI1의 범위다.
  - 형식을 손으로 정한 이유: `hbs_runs`는 `hbs_files`에 의존하지 못한다(층 정책, 보호된 `Cargo.toml`). 왕복과 거부는 시험한다.
  - 설정이 아니라 안전 상태다(요청 6).
- **모르는 앞 기록은 이유를 단 확인으로 막는다.** 그 확인을 받아 시작한 실행이 모름을 지운다. 깨진 파일은 확인 전까지 그대로 둔다.
- **확인할 줄은 계획이 오름을 붙인 자리다.** AST-9의 "그 줄들"을 계획의 줄로 읽었다. 바뀐 줄만 남기면 바인딩만 바뀐 경우에 확인이 빠진다.
- **화면이 하나만 맞는 이름을 고른다.** 전송 형식과 계획은 다른 꾸러미의 몫이라 그대로 두었다. 대신 화면이 엔진의 고르기 규칙(제목 또는 `id`)을 따라, 한 테스트에만 맞는 이름만 보낸다.
- **실행이 없을 때 첫 줄은 설정 창과 같은 `대상 · …` 글이다.** 단계 낱말을 홀로 쓰지 않는다.
- **정지 대기에는 `엔진 응답 대기`를 썼다.** ux 3절 벤치 요청 축의 고정 낱말이고 뜻이 같다(요청 7).
- **대화 기록은 줄 단위 행이다.**
  - 72자는 코드 상수다.
  - 끝을 따라갈지는 gpui의 `is_scrolled_to_end`로 정한다.
  - gpui의 시험 기능인 `logical_scroll_top_index`는 쓰지 않았다. 대신 스크롤 값에서 맨 위 행을 센다.
- **실행 전 확인의 키는 확인 화면 전체에 단다.** 프롬프트는 `Rc`로 바꿨다(clippy).
- **허가 만료는 시간 수로 받고, 보인 그 값을 보낸다.** 시계는 대화상자에 주입해 시험에서 고정한다.
- **남은 통전 알림은 조립이 시작할 때 직접 읽는다.** 벤치 패널은 탭을 열 때에야 만들어질 수 있어서다.
- **새 요청의 확인은 "같은 검토 위에서 같은 글을 한 번 더 보내기"로 받는다.**

## gate 출력
```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_runs, hbs_station, hbs_view_bench, hbs_view_conversation, hbs_view_packs, hbs_view_results, hbs_view_run, hbstudio]; crate entries [hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1493 file(s) from 58 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 398 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- FR-GAP-7
  - 원인 행에서 원문 줄로 가는 길이 없다.
  - `hbs run` 콘솔에 노드 오류를 내는 것은 명령줄의 몫이다.
- FR-UXB-15: 시작 답이 오지 않은 실행을 멈출 길이 없다. 그 시점에는 엔진의 실행 id가 없다.
- FR-GAP-12: 연결 없이 안전 상태로 보내는 화면 경로가 없다.
- FR-FNB-19: 사본 폴더가 평평하다. 폴더 구조와 상대 import는 에이전트에게 보이지 않는다.
- FR-GAP-1: 허가를 나열하는 명령줄은 명령줄의 몫이다.
- `docs/interfaces/hbstudio.md`(범위 밖)에 조립의 몫을 적지 못했다(요청 2).
- 소유자 확인 필요
  - 좁은 대화 패널에서 72자 행이 잘리는지.
  - 대화 기록 영역의 고정 높이 320 px.
  - 실행 전 확인의 `>` 표시.
  - 벤치 패널에 허가 줄이 놓이는 자리.
  - 허가 양식의 시각 줄.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **FR-FNB-29.** 다음 루트 fixture의 편집 권한 요청에 사본 안의 `locations`가 있어야 한다.
   - `fixtures/s6/acp/`의 `supervised-turn.script`, `permission-lifecycle.script`, `permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`
   - `fixtures/s6/scenario/review.script`

   그 fixture 변경과 함께 `hbs_agent/src/acp/policy.rs`의 거절을 맡을 꾸러미가 필요하다. 이 꾸러미에서 만들어 확인한 뒤 되돌린 내용: 새 `Denial::NoLocation`, `hbs_assist`의 표시 한 줄.
2. `docs/interfaces/hbstudio.md`에 조립의 몫을 적는 일. 적을 것:
   - 수락 기록 파일의 자리
   - `RevealReview`
   - 안전 상태로, 남은 통전, 남은 제안의 알림
   - 사본 이름
   - 테스트 묶음 제안
3. 설명서 `docs/manual/README.md`의 "지금 판의 한계"와 해당 흐름을 고치는 일. 이 꾸러미로 바뀐 것:
   - 대화 기록을 끝까지 읽을 수 있음
   - 새 요청과 남은 제안
   - 허가의 만료 입력과 id
   - 실행 전 확인이 앞으로 나옴
   - 정지 단추의 이유
   - 결과의 문맥과 원인 줄
   - 시작할 때의 남은 통전 알림
   - 안전 상태로를 보낼 수 없을 때의 알림
4. FR-UXB-5의 나머지: 상태 표시줄의 [안전 상태로] 단추가 늘 켜진 모양이다. `hbs_shell`이 그리며 FX-UI1의 범위다.
5. FR-UXB-6의 나머지: 다음 요청이 앞 턴의 사본 위에서 일하는 것. 검토가 "문서 없음(제안)"으로 적은 몫이라 소유자에게 물을 일이다.
6. 수락 기록 파일(`reviewed-run-inputs.txt`)을 PC 단위의 새 안전 상태로 두어도 되는지 확인. 설정이 아니고, ST-1·ST-2의 표에 없는 파일이다.
7. 정지 응답 대기에 벤치 요청 축의 `엔진 응답 대기`를 썼다. 이 낱말을 실행 상태 축에도 둘지 판단.

REPORT FX-UI2 0145946e9693d2e88fd903c3f04624bcbda12d0a gate=PASS

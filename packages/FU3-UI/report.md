# FU3-UI 보고
- rev: 21 | package: FU3-UI | status: done
- branch: pkg/FU3-UI | commit: 90f307f1a4c60b14a04b2067ceeae2dff2b3b2f2 | gate: PASS

## 변경 요약

항목마다 고침 또는 이의, 근거, 확인한 시험이나 그림이다. 「앞」은 고친 값만 이 꾸러미 앞(base `b93b2d44`)의 값으로 되돌리고(시험의 선택자는 그대로) 같은 시험을 돌린 결과다. 기록은 `D:\hbstudio-wt\g2\target\fu3\before-mutation.log`와 `before-kit.log`에 있다. 그림은 `D:\hbstudio-wt\g2\target\uix\shots\`(갤러리 `index.html`)이고 커밋하지 않았다.

### U1 견본과의 경미한 차이

| # | 차이 | 판정 | 견본 6판의 근거 | 한 일 | 시험(앞의 실패) · 그림 |
|---|---|---|---|---|---|
| U1-1 | 트리의 펼침표가 본문 색이고 크다. 행 아이콘이 14 px | 고침 | `.row .chev{color:var(--muted-k)}`, `.row .ico{width:calc(var(--ui)*.85)}` | 키트 트리: 펼침표 `icon.muted`, 펼침표와 행 아이콘을 0.85 rem(`UiMetrics::row_icon_size`)으로 1 rem 칸 가운데에. 칸은 그대로라 이름의 자리가 바뀌지 않는다. 탐색 폴더 보기의 뿌리 행도 같게 | `hbs_ui` `tree::presentation_tests::row_glyphs_are_the_mocks_size_in_their_slot`(앞: UI 12에서 12×12, 기대 10.2), `hbs_view_explorer` `explorer::states::the_root_row_of_the_folder_view_draws_the_tree_rows_glyphs`(앞: 14×14) · 색은 그림 `uc03-project`, `uc03-folders`, `uc09-bench` |
| U1-2 | 구역 제목과 (i) 사이가 좁다 | 고침 | `.lsec{gap:6px}`, `.lsec .info .ico{width:calc(var(--ui)*.8)}` | 키트 트리의 구역 머리: (i) 0.8 rem, 머리 글에서 6 DIP(`section_info_size`, `section_info_gap`) | `tree::presentation_tests::the_section_mark_stands_apart_from_its_heading`(앞: 표지 8.5 px, 간격은 행 간격 3.5) · `uc03-project` |
| U1-3 | 벤치 패널과 Command 패널의 안쪽 여백 | 고침 | 벤치 `benchPanel()`의 `padding:10px 12px;gap:10px`, 키 칸 `84px`, 장치 목록은 그 밖(`border-top`만). Command `.help{padding:12px 14px}` | 벤치: 위 몫은 10/12와 사이 10, 키 칸 84, 장치 목록과 그 위 선은 패널 끝까지. Command: 위아래 12, 좌우 14 | `hbs_view_bench` `tests::the_bench_panel_keeps_the_mocks_padding_and_its_device_list_runs_to_the_edges`(앞: 구역 x 7, y 7), `hbs_view_command` `form::state::the_panel_keeps_the_mocks_padding`(앞: 배지 x 7, y 7) · `uc09-bench`, `uc03-project` |
| U1-4 | DUT 폼의 긴 키가 잘린다 | 고침 | 견본에 DUT 폼이 없다. `.sect-r`의 키 칸 `130px`를 아래 한도로 둔다 | 키 칸은 130 DIP 이상이고 가장 긴 키만큼(행의 45% 안). 그 폭은 행을 짓는 배경 일에서 UI 글꼴로 잰다(`Comparison::widest_key`). 언어나 글꼴 크기가 바뀌면 다시 잰다 | `hbs_view_dut` `layout_tests::a_long_profile_key_is_drawn_whole_and_short_keys_keep_the_mocks_column`(앞: 칸 130, 글 271.95) · `uc09-dut-form`(`role.probe.flash_regions`가 온전하다) |
| U1-5 | 환영 화면의 왼쪽과 오른쪽 빈 상태 글의 꼴이 다르다 | 이의 | 견본 6판은 폴더를 연 화면만 그린다(`leftDock`, `rightDock`). 폴더를 열지 않은 상태의 모양이 없다 | 고치지 않았다. 오른쪽 `No selection`은 명령 패널의 상태 배지이고 `ux.md` 3절의 상태 라벨이다(「라벨의 아이콘」 표 「단계와 명령의 편집」 행: 선택 없음 `Info`. 상태 라벨은 아이콘 + 문구). 왼쪽 `No folder open`은 탐색의 폴더 상태 줄이고 `ux.md` 2.1.3절이 글만 정한다(아이콘 표에 없다). 같은 꼴로 하려면 배지의 아이콘을 빼거나(3절 위반) 탐색 줄의 아이콘을 지어야 한다(추측 금지). U1-3 뒤 두 글의 높이 차이는 줄었다 | 그림 `uc01-welcome` |
| U1-6 | 검토의 조각 머리가 본문 크기다. 비교 줄이 색 글자다 | 고침 | `reviewPane()`: 조각 머리 `padding:4px 12px 4px 30px`의 `<span class="muted">line 24</span>`. `.diffl{padding:1px 12px}`와 `.diffl.del`·`.diffl.add`의 줄 바탕(글은 본문 색, 띠는 가운데 폭 끝까지). 머리 `.toolbar`의 아래 선. 설계 10장: 줄 위치는 보조 크기 | 조각 머리: 보조 크기, 흐린 색, 30 DIP 들임. 비교 줄: 본문 색 글, 바탕 `deleted.background`·`created.background`, 띠가 상세 폭 끝까지. 머리 줄 아래 `border.variant` 선 | `hbs_view_review` `tests::the_fragment_head_is_secondary_and_its_lines_run_across_the_detail`(앞: 줄 목록이 양옆 12 안쪽) · 색은 `uc11-review` 네 그림 |
| U1-7 | 팩 관리자 Drivers·Types 행이 10 px 왼쪽 | 고침 | `.sect-r{padding:4px 10px}`: 구역 행의 글은 10 px 안에서 시작 | 키 없는 상세 줄(드라이버, 타입, 안내)을 구역 행의 키 칸(10 DIP 안)에 둔다 | `hbs_view_packs` `manager::tests::the_title_and_the_key_less_detail_lines_keep_the_mocks_columns`(앞: 제목 x 0에서 실패, 상세 줄도 되돌렸다) · `uc12-packs` |
| U1-8 | 툴바의 `Packs`가 테에 붙는다 | 고침 | `packsPane()`의 `.toolbar{padding:0 8px 0 12px}`와 보통 굵기의 `<span>Packs</span>` | 머리 줄 왼쪽 12, 오른쪽 8 DIP. 제목은 보통 굵기 | 위와 같은 시험 · `uc12-packs` |
| U1-9 | 모니터의 `Manual`이 표 글보다 3~4 px 왼쪽 | 고침 | `bottomDock()` 모니터: 수동 줄 `padding:8px 10px`와 `.btable td{padding:4px 10px}`가 같은 열 | 표 아래의 줄을 표의 글 열(머리 10 DIP + 칸 안쪽 0.25 rem)에서 시작 | `hbs_view_monitor` `form::tests::the_manual_row_starts_at_the_tables_text_column`(앞: 10 대 13.5) · `uc10-monitor` |
| U1-10 | 4단계 확대에서 결과 행의 DUT 이름이 먼저 잘린다 | 이의(일부 나아짐) | 견본에 확대 화면이 없다. `ux.md` 9절 「상태와 이름·경로를 함께 놓을 때는 상태 아이콘과 고정 낱말을 온전히 보이고 긴 이름·경로의 전체 글을 툴팁에 둔다」, 3절 [요구] 이력 행의 차례 `17:40 UTC · Simulation · ecu_a` | 차례를 바꾸거나 고정 낱말(`Simulation`)을 먼저 줄이지 않는다. U1-12로 행 앞의 빈 칸이 없어져 영어 +4의 첫 행 `00:00 UTC · Simulation · board_a`는 온전하고, 칩이 넓은 셋째 행만 `board…`다. 한국어 +4는 셋 다 온전하다. 전체 글은 행 툴팁에 있다 | `uc08-results-en-dark-zoom+4`, `uc08-results-ko-light-zoom+4` |
| U1-11 | 여러 프로필 실행의 DUT 행 키 칸이 Run 구역과 다르다 | 고침 | `bottomDock()` 실행: Run과 DUT profiles의 `sect-r`가 같은 `grid-template-columns:96px 1fr` | 여러 프로필의 행도 Run 구역의 키 칸(58 DIP)을 쓴다 | `hbs_view_run` `run::fx_start::the_profile_rows_of_a_series_share_the_run_sections_key_column`(앞: 키 109 대 58) |
| U1-12 | 결과 이력 행 앞의 빈 펼침 칸(UIX G7②) | 고침 | `bottomDock()` 결과: 이력 행 `padding-left:10px`, 펼침표 없음 | 키트 `TreeSource::reserve_chevron_space`(기본 `true`)를 더하고 이력 원천이 `false`를 준다. 펼칠 수 있는 행과 걸린 행은 칸을 둔다 | `hbs_ui` `tree::presentation_tests::a_flat_list_without_chevron_slots_starts_its_labels_at_the_padding`, `hbs_view_results` `view::history_selection::a_history_row_starts_at_its_padding`(앞: 글 x 25.5, 기대 1 + 7) · `uc08-results` |
| U1-13 | 권한 카드: 글 줄과 단추 줄 사이가 좁다 | 고침 | `.permcard{padding:8px 10px;gap:8px}` | 카드 여백 위아래 8, 좌우 10. 제목·대상·단추 사이 8 DIP | `hbs_view_conversation` `tests::a_permission_cards_lines_and_buttons_keep_the_mocks_spacing`(앞: 제목이 카드 위 테에서 8, 기대 테 1 + 여백 8 = 9) · `uc11-conversation`, `uc11-review` |
| U1-14 | 확대 장면: 한국어와 One Light의 +4가 없다 | 고침 | — | 장면 도구의 행렬 `Scene::zooms(theme)`: 확대 장면 열일곱의 +4를 두 언어·두 테마로. −2는 두 언어 One Dark 그대로 | 예제 시험 `capture_matrix_has_96_default_and_72_zoomed_files` · 168장(보통 96, +4 68, −2 4)을 찍었고 갤러리에 있다 |

### U2 낡은 결과의 구분과 꺼진 단추의 이유

- **문제 패널: 고치지 않음(이미 구분된다), 시험을 더함.** 코드(`crates/hbs_view_problems/src/rows.rs`)는 낡은 층의 요약 행에 ` · 낡음`을 붙이고, 발견이 없는 낡은 층은 `Refresh` 아이콘이다. 낡은 발견 행은 메시지 끝에 ` · 낡음`이다. 현재 층은 낱말과 아이콘을 둘 다 생략한다(`ux.md` 3절 「문제 패널의 현재 층은 신선도 낱말과 아이콘을 둘 다 생략한다」). `현재`와 `낡음`은 툴팁의 전문(`{층}: 문제 n, … · {현재|낡음}`)에 있다. 시험 `hbs_view_problems` `problems::fu3::rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness`: 텍스트 층과 레지스트리 층의 발견 하나씩, 세 층이 모두 돈 분석을 현재의 `Now`로 내면 어느 행에도 신선도 낱말과 `Refresh`가 없다. 입력 세대가 오른 `Now`로 내면 텍스트 층과 그 발견은 그대로이고, 레지스트리 층, 그 발견, 벤치 층이 ` · 낡음`이며 벤치 층(발견 없음)은 `Refresh`다. 두 언어. 설명서와 화면 가운데 맞는 쪽은 화면이다(「문서에 고칠 것」 1).
- **팩 관리자: 이의(지금이 `ux.md` 3절대로다), 시험을 더함.** 꺼진 허용과 허용 해제는 저마다 자기 이유를 단추에(꺼진 이유, 툴팁) 지니고, 곁의 줄에도 보인다. 두 이유가 다르면 줄이 둘이다. 보드 ⑤가 본 한 줄은 두 단추의 이유가 같을 때다(그림의 `Unavailable (inspect the selected folder first)`). `ux.md` 3절 「팩 관리와 벤치의 안전 상태 단추에는 꺼진 이유를 곁에도 적으며, 같은 이유는 한 번 표시한다」와 `hbs_view_packs.md` 「같은 작업 쌍에서 동일한 거부 사유는 한 줄로 보인다」대로다. 견본 6판은 꺼진 [Allow]의 이유를 툴팁(`title`)에만 둔다. 시험 `manager::tests::each_off_permission_button_says_its_own_reason`: 같은 이유일 때 두 단추가 각자 그 이유를 지니고 줄이 있다. 검사한 뒤 id를 적지 않았고 허용 기록이 없으면 두 이유(`표시한 팩 id 입력 필요`, `선택한 폴더의 허용 기록 없음`)가 각자의 단추와 각자의 줄에 있다. 설명서의 글은 다르다(「문서에 고칠 것」 2).

### U3 장면 도구의 결정성

- **고침.** 원인: 디버그 멈춤이 캐럿을 옮기고 편집기에 그 줄로 스크롤을 청한다. 편집기는 그릴 때 스크롤한다(키트 편집기 `prepare`의 `reveal.take()`). 장면 도구는 멈춤을 기다린 뒤 곧 장면의 드러내기(`uc03-project`는 17줄)를 청했다. 그 사이에 창 자신의 프레임이 왔으면 멈춤의 스크롤(25줄과 여백, 첫 가시 줄 7)이 먼저 들고, 오지 않았으면 장면의 드러내기가 그것을 대신해 스크롤이 없었다(첫 가시 줄 1).
- 고친 곳: `crates/hbstudio/examples/uix/main.rs`. 멈춤을 기다린 뒤 창을 한 번 그린다. 그래서 멈춤의 스크롤이 늘 먼저 들고, 장면의 17줄은 이미 보여 더 스크롤하지 않는다. 디버그 멈춤이 있는 모든 장면에 같다.
- 확인: `uc03-project`의 네 그림을 두 번 따로 찍었다(전체 행렬의 촬영, 그 뒤 `-Scene uc03-project -Zoom 0`). SHA-256이 같다. BB2-FIX-UI에서 1과 7로 갈렸던 `uc03-project-en-light`는 두 번 다 첫 가시 줄이 7이다.

| 그림 | 첫 촬영 | 둘째 촬영 |
|---|---|---|
| `uc03-project-en-dark.png` | `10c677d514e64459abe4a139de54e4daef4e467cb01b64fda432e9413eccbc9f` | 같음 |
| `uc03-project-en-light.png` | `daad4d5c39b718fc51d114019c81c767b70d680b2c7842a8c43fb759f9389f4b` | 같음 |
| `uc03-project-ko-dark.png` | `94cf861914039d187caa4244f0e227c086c60fbbf93fc9b944251479300b6b3b` | 같음 |
| `uc03-project-ko-light.png` | `8ae517b00a2e202e125b94cd580ba618247466b9a17a3e176865d5a0517c2058` | 같음 |

### U4 부하에 민감한 시험

모두 감독기(`hbs_testkit::supervise`) 아래에서 돈다. 기다리는 것은 사건이고, 시험 자신의 시계로 끊는 기다림은 없다. 막히면 감독기가 사례 한도에서 끊는다.

| 시험 | 기다리는 것 |
|---|---|
| `hbs_runs` `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`(사례 90 s, 그대로) | 실행 사건 `run.person_asked`(물음), 상대의 일지에 든 `yes` 답의 줄(받은 줄, `wait_for_journal_line`), 심장박동의 답, 제어 오류 `person_answer_refused`(거부), 실행의 끝, 끝내기의 EOF와 종료 코드. 바꾼 것: 일지 줄 기다림의 한도 10 s를 사례 한도의 두 배(`PAST_THE_CASE`)로 했다. 앞에는 바쁠 때 이 10 s가 먼저 끝날 수 있었다. 이제 줄이 끝내 오지 않으면 감독기가 끊는다. 심장박동이 답을 앞지르던 차례 어긋남(보드 ②)은 UIX fix-4(`2b559804`)가 더한 이 일지 줄 기다림이 막는다: 심장박동은 상대가 답의 줄을 받은 뒤에만 나간다(제어 클라이언트는 심장박동을 스스로 보내지 않는다) |
| `hbs_assist` `a_look_operation_goes_from_the_pipe_to_its_card_and_back`(사례 60 s) | 인사의 답 줄(통로의 스레드가 쓴다), 모델의 `Open`(AssistEvent), 카드 수(AssistEvent), 답의 줄(모델의 일이 넘긴 뒤 `run_until_parked`, 통로의 스레드가 쓴다) |
| `hbs_assist` `a_refused_first_message_ends_the_models_channel`(사례 60 s) | 거부의 줄(통로의 스레드), 파이프의 끝(EOF), 모델 통로의 `Ended(이유)`(AssistEvent). 세 참조 |
| `hbs_assist` `a_second_request_while_one_waits_is_busy_on_the_pipe`(사례 60 s) | 인사의 답 줄, 카드 1과 2(AssistEvent), `busy` 답의 줄, [거부] 답의 줄 |
| `hbs_assist` `a_long_answer_the_server_does_not_read_ends_with_the_close`(사례 60 s, 감독기만 더함) | 긴 답의 첫 바이트와 닫은 뒤의 끝(EOF). 둘 다 따로 된 스레드에서 읽고 기다린다(닫기의 차례가 그동안 돈다) |

- 파이프 읽기는 시험 스레드에서 막히는 읽기 그대로다. 그 바이트는 통로의 스레드가 쓰거나(인사, 거부), 모델의 일이 이미 넘긴 것(그 앞의 `run_until_parked`)이라 그동안 앞쪽 일이 돌 필요가 없다. 기다림에 시계가 없고, 끝나지 않으면 감독기가 끊는다(링크 시험 `answers_taken_are_written_without_the_tasks_next_turn`과 같은 꼴). 따로 된 스레드에서 읽고 기다리면 gpui 시험 스케줄러가 멈춘 채 15 s를 넘을 때 스스로 끝내는 한도(gpui `scheduler`의 `TestScheduler::park`)에 걸리므로 막히는 읽기를 남겼다. 닫기의 차례가 필요한 긴 답의 시험만 그 꼴이다.
- 남은 것: 모델의 상태를 기다리는 `condition`과 실행 사건의 `events.next()`는 gpui 시험 스케줄러를 멈추고, 그 스케줄러에는 위의 15 s 한도가 있다. 시험의 시계가 아니라 gpui의 것이다. 그 사건은 같은 프로세스 안 스레드의 것이거나 재생 상대의 줄이다.

### U5 작은 글과 거두기

- `crates/hbs_view_settings/src/text.rs`의 `fault_text_in` 문서 주석: 갈래 여섯(`UnknownLanguage`, `UnknownDepth` 포함)의 글을 모두 적었다.
- `docs/interfaces/hbstudio.md` 머리의 파일 시스템 묻기: `open_folder`는 `Path::is_dir`, 실행할 파일은 경로 검사가 연 핸들의 `HeldPath::is_file`(`Checked::require_run_file`)로 고쳐 적고 바로잡음을 달았다.
- `read_profile_chain_in` 거둠: `hbs_files`에서 없애고 `hbs_files`·`hbs_workspace`의 다시 내보내기에서 뺐다. 부르던 곳은 조립의 시험 `tests/aic_f/pickers.rs` 하나였고 이제 `read_profile_chain`을 부른다(조립의 `list_profiles`는 이미 그것을 불렀다). `tests/input_limits`의 「언어마다 같은 답」 확인도 함께 없앴다. `hbs_files.md`, `hbs_workspace.md`에 「뒤에 바뀜」을 달았다. 그 이름을 부르는 코드는 없다(`git grep read_profile_chain_in`은 문서의 이력 글뿐이다).

## 수용 기준별 근거

1. U1의 차이 열넷마다 고침 또는 이의와 근거가 위 표에 있다. 치수 고침의 시험 열셋(키트 셋, 뷰 열)은 고친 값을 앞의 값으로 되돌리면 모두 값의 단정에서 실패하고(`before-mutation.log`, `before-kit.log`) 고친 뒤 통과한다. 색과 모양은 장면 그림이다(펼침표의 흐린 색 `uc03-*`, 비교 줄의 바탕 `uc11-review-*`).
2. 확대 장면 열일곱의 +4를 두 언어·두 테마로 찍었다: 168장(`Captured 168 PNGs in 464.2 s`, `target\fu3\capture-all.log`), 갤러리 `target\uix\shots\index.html`. 모니터 부속 그림 8장.
3. 낡은 결과의 시험 `rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness`, 꺼진 동작마다의 이유 시험 `each_off_permission_button_says_its_own_reason`.
4. `uc03-project` 두 촬영의 SHA-256이 같다(U3 표, `target\fu3\uc03-first.sha256`, `uc03-second.sha256`).
5. U4의 다섯 시험이 감독기 아래에서 사건으로 끝난다(U4 표).
6. U5의 셋이 끝났고 `read_profile_chain_in`을 부르는 곳이 없다.
7. 핵심 gate PASS(기본 설정, 시험 환경을 바꾸지 않음. 아래).

## 설계 결정과 이유

- **표지는 줄이고 칸은 두었다.** 트리의 펼침표와 행 아이콘을 견본의 0.85 rem으로 그리되 1 rem 칸 가운데에 둔다. 견본의 칸(펼침 0.8 rem, 아이콘 0.85 rem, 사이 5 px)을 그대로 옮기면 모든 트리의 이름이 2~4 DIP 왼쪽으로 간다. 이름의 자리는 UIX 대조에서 견본과 맞다고 본 것이라(`compare-B4.md` B2-N1) 바꾸지 않았다.
- **펼침 칸의 선택은 원천의 답이다.** 트리 전체의 설정이 아니라 `TreeSource`의 행마다의 답이다. 기존 원천은 바꾸지 않고(기본 `true`), 펼칠 수 있는 행은 답과 상관없이 칸을 둔다.
- **DUT 키 칸은 잰다.** 견본에 DUT 폼이 없어 견본의 키 칸 130 DIP를 아래 한도로 두고, 가장 긴 키를 행을 짓는 배경 일에서 잰다(render 안에서 재지 않는다. CSV 표의 `min_width_rem`과 같은 길). 45% 상한은 그대로라 좁은 창에서는 지금처럼 줄이고 툴팁이 있다.
- **비교 줄의 바탕은 토큰이다.** 견본의 밝은 테마 값(`#fbdfd9`, `#dfeadb`)은 `deleted.background`, `created.background`와 같다. 어두운 테마의 견본 값(14%)은 One 테마의 토큰이 아니라 토큰(10%)을 썼다(`ux.md` 9절: 뷰는 색을 토큰에서만).
- **모니터의 열.** 수동 줄만이 아니라 표 아래의 줄 모두를 표의 글 열에 맞췄다(견본은 한 열).
- **U4의 읽기.** 막히는 읽기를 남기고 감독기를 씌웠다(U4의 까닭). 일지 기다림의 한도는 사례 한도 밖에 두어 시계가 결정하지 않게 했다.

## gate 출력

`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\FU3-UI\scope.txt`를 기본 설정으로 커밋한 트리 그대로 돌렸다. 시험 결과 줄의 합계는 통과 2,404, 실패 0, 무시 0이다. 전체 기록은 `D:\hbstudio-wt\g2\target\fu3\gate-core.log`다. 장면 행렬의 예제 시험(gate가 돌리지 않는 예제 대상)은 따로 `cargo test -p hbstudio --all-features --example uix_scenes`로 통과했다.

```text
[gate] Selection: owners of changed files [hbs_assist, hbs_files, hbs_runs, hbs_ui, hbs_view_bench, hbs_view_command, hbs_view_conversation, hbs_view_dut, hbs_view_explorer, hbs_view_monitor, hbs_view_packs, hbs_view_problems, hbs_view_results, hbs_view_review, hbs_view_run, hbs_view_settings, hbs_workspace, hbstudio]; crate entries []; readers of changed files [hbs_view_explorer (docs/interfaces/hbs_view_explorer.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md), hbs_workspace (docs/interfaces/hbs_ui.md), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2584 file(s) from 79 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 587 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 범위 안의 계약을 맞췄다: `hbs_ui.md`, `hbs_view_explorer.md`, `hbs_view_bench.md`, `hbs_view_command.md`, `hbs_view_dut.md`, `hbs_view_review.md`, `hbs_view_packs.md`, `hbs_view_monitor.md`, `hbs_view_run.md`, `hbs_view_results.md`, `hbs_view_conversation.md`, `hbs_view_problems.md`(각 「꾸러미 FU3-UI」 절), `hbstudio.md`(촬영 행렬 168장과 결정성, 파일 시스템 묻기), `hbs_files.md`, `hbs_workspace.md`.
- 이의로 남긴 것: U1-5(환영의 빈 상태 글), U1-10(확대에서 DUT 이름이 먼저 줄어듦), U2 팩 관리자의 한 줄. 근거는 위에 있다.
- 남은 것: U4의 `condition`과 `events.next()`는 gpui 시험 스케줄러의 15 s 한도가 있는 멈춤이다(U4).
- 눈으로 보는 확인(소유자 몫): 펼침표의 흐린 색, 비교 줄의 바탕색, 권한 카드의 간격은 그림으로만 봤다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 바꾸지 않았다. `hbs_assist`의 dev 의존 `hbs_testkit`은 이미 있었다.

## 문서에 고칠 것

1. `docs/manual/README.md` 「문제」 절의 행 글 표: 화면이 맞다(`ux.md` 3절). 고칠 사실:
   - 층 요약 행의 글은 `{층} · {발견 수}`(벤치 층은 `{층} · {프로필 파일} · {수}`)이고, 낡으면 뒤에 ` · 낡음`이다. 현재이면 신선도 낱말과 아이콘이 없다. `{층}: 문제 {n}, 경고 {n}, 풀리지 않음 {n}, 힌트 {n} · {현재|낡음}`은 그 행의 툴팁이다. 발견이 없는 낡은 층은 새로 고침 아이콘이다. 「{층}: 찾는 중」, 「{층}: 쓸 수 없음({이유})」(낡으면 ` · 낡음`)은 그대로 행의 글이다.
   - 발견 행은 심각도 아이콘, 앞의 흐린 칸 `{줄}:{칸}`, 글 `{메시지}`(목록 프로필의 값이면 ` · DUT 프로필 {이름}`, 낡으면 ` · 낡음`)이다. `{심각도} · {층} · {종류} · {줄}:{칸} · {메시지} · {현재|낡음}`은 툴팁이다.
2. `docs/manual/README.md` 「팩 관리자」의 「입력 칸과 단추」, 「꺼진 단추마다 그 아래에 자기 이유가 「쓸 수 없음({이유})」로 보입니다」: 꺼진 단추마다 자기 이유를 단추의 툴팁에 지니고 곁의 줄에도 보인다. 허용과 허용 해제의 이유가 같으면 그 줄은 하나다(`ux.md` 3절).
3. `docs/process/handover.md` 3.4절 「후속 정리(FU)가 남긴 것」의 세 줄이 닫힌다: 「`hbs_assist`의 다른 막히는 읽기 시험(FU-GA 남은 것 3)」(네 시험이 감독기 아래), 「`fault_text_in` 주석의 이유 하나(FU-GA 남은 것 4)」, 「`read_profile_chain_in` 거두기(FU-LIM 요청 2)」(함수를 없앴다. 그 줄이 적은 `assembly_operate_look.rs`는 이미 부르지 않았다).
4. `docs/architecture/code-map/app.md` 1437행(`uix_scenes`): 촬영 행렬은 168장이다(보통 96, +4 68 = 확대 장면 열일곱 × 두 언어 × 두 테마, −2 4). `-Zoom 4,-2`는 확대·축소 72장을 고른다. 디버그 멈춤이 있는 장면은 멈춤 뒤 한 번 그려 다시 찍어도 같은 그림이다.
5. `docs/interfaces/hbs_cli.md` 2364행(이 꾸러미 범위 밖의 계약): 이력 글 「`hbs_cli`는 `read_profile_chain_in`을 부르지 않는다」 뒤에 그 함수가 없어졌다는 「뒤에 바뀜(꾸러미 FU3-UI)」을 단다.
6. 설명서의 사진과 그 설명(트리의 펼침표·아이콘, 벤치와 명령 패널의 여백, 검토의 비교 줄 색)은 다시 찍을 때 이 판의 그림을 따른다.

## 리드에게 요청

없음. 범위 밖 문서의 고칠 것은 「문서에 고칠 것」에 있다.

REPORT FU3-UI 90f307f1a4c60b14a04b2067ceeae2dff2b3b2f2 gate=PASS

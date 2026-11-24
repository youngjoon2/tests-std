# S47-X 검토 (5단계, 렌즈 D 화면과 모델)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-5.md`, `plan-5.md`, `report-5.md`, `report-4.md`의 둘째 수정 회차 절과 리드 요청, `fix-4b.md`, `verify-4.md`, 판정 64, 73~79절, 설계 16장 5절과 8장, `docs/spec/requirements.md`의 DEB-1~5와 ACC-5.x, `docs/spec/ux.md` 3·7·7.1절(벤치 요청 낱말 행은 main 0e79792 판으로 대조했다), 이 범위에서 바뀐 계약 문서(`hbs_ui.md`, `hbs_runs.md`, `hbs_station.md`, `hbs_shell.md`, `hbs_view_run.md`, `hbs_view_monitor.md`, `hbs_view_packs.md`, `hbs_view_results.md`, `hbs_view_bench.md`, `hbs_workspace.md`, `hbstudio.md`), `hbs_debug.md` 25행.
- diff를 끝까지 읽은 것(`git diff 68246e70...33a9282b`): `hbs_runs`, `hbs_station`, `hbs_ui`, `hbs_view_run`, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_source`, `hbs_view_bench`, `hbs_shell`, `hbs_workspace`, `hbstudio`의 소스와 시험. 기록 걷기와 기록 삭제 화면이 들어 있어 `hbs_view_results`도 읽었고, 둘째 수정 회차의 D-F16 몫 때문에 `hbs_view_dut`와 `hbs_view_settings`의 바뀐 곳도 읽었다. S4-RF2 커밋(ea2a1797, f1d8923d, 33642a96)의 이 렌즈 몫은 f0f2c3d7부터 따로 대조했다.
- 코드로 따라간 경로: F9 → `Documents::toggle_breakpoint` → `SourceView::refresh_debug_gutter` → `DocumentEditor::set_debug_gutter`, 실행 설정 확인 → `Launch::advance`의 중단점 해석 → `Runs::start_debug`, 엔진 관찰 → `Runs` → `RunPanel`의 프레임·카운트다운, `Documents::set_live_step` → gutter의 실행 위치, 결과 패널의 기록 걷기, 이력 선택 삭제의 모달과 응답 경로, 모니터의 띠·수동 폼, 팩 관리자의 확인 모달과 응답 경로, 디버거 키의 셸 → 조립 → 패널 분배, 창 닫기의 둘째 확인.
- 검사: 범위 밖 경로(뿌리 `Cargo.toml`, `Cargo.lock`만, 둘 다 보호 줄에 있다), private 값(사용자 경로·이름 없음, fixture는 `C:/example`, `EXAMPLE`, 루프백), 화면으로 가는 `{:?}`와 불리언, `unwrap`·`expect`·`let _ =`, render 안의 일, 가상화, 타이머.
- cargo, gate, GUI는 돌리지 않았다. 통과 여부는 `report-5.md`의 gate 줄에 기댄다.

## 수용 기준 대조

| 기준 | 판단 | 근거 |
|---|---|---|
| ACC-5.1 중단점에서 멈춘 프레임 | 부분 | `breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame`이 실제 엔진·시뮬레이터로 시험 파일 줄의 F9, 정지, 테스트 프레임과 가상 시계를 단언한다. 원문 gutter의 실행 위치와 해석된 중단점은 제품 경로에서 단언하지 않는다(F5). 가져온 그룹 파일의 중단점은 실행에 실리지 않는다(F2) |
| ACC-5.1 그룹 안으로 Step In | 충족 | 같은 시험이 F11 뒤 그룹 프레임, `commands/power.hbt` 탭과 캐럿의 줄을 단언한다. `real_debug_breaks_before_the_group_steps_inside_...`가 엔진 쪽을 본다 |
| ACC-5.1 일시 정지 카운트다운 | 미충족 | 순수 함수 `remaining`만 시험한다. 패널이 카운트다운을 세우고 다시 그리는 경로에는 시험이 없다(F3). 벤치 일시 정지의 전원 표시가 없다(F4) |
| ACC-5.1 정지 뒤 끝 상태 프레임 | 충족 | 같은 시험이 기록의 끝 점, 채널 끝 상태의 차례와 원천, 결과 패널의 F11 걷기를 단언한다. 미완 기록에는 끝 점이 없다(`original_results_and_file_scopes_survive_reopening`) |
| ACC-5.6 자동 몫: gutter 모양 | 부분 | 키트 시험이 네 모양과 두 열을 단언한다. 위치 잃음 모양이 다른 뜻에도 쓰인다(F1) |
| ACC-5.6 자동 몫: 모니터 띠 | 부분 | `missing_batch_breaks_the_strip_and_cross_clock_age_stays_unknown`, `strip_paints_only_neighbors_and_keeps_an_isolated_measurement`가 결측·시계·나이를 단언한다. 원천에 검증 수준이 없다(F9) |
| ACC-5.6 자동 몫: 수동 폼의 옛 단추 | 충족 | `typed_verb_uses_the_current_revision_and_an_old_button_cannot_send`가 판이 바뀐 뒤 옛 요청을 보내지 않고 새 판만 보내는 것을 장벽 상대로 단언한다 |
| ACC-5.6 자동 몫: 팩 허용 확인 | 부분 | 틀린 id와 낡은 확인 id의 거부는 단언한다. 보낸 요청을 관찰할 수 없는 시험이고 조립의 확인 모달에는 시험이 없다(F11) |
| ACC-5.6 자동 몫: 기록 삭제의 둘째 선택과 기본 취소 | 충족 | `deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes`(첫 초점과 Escape가 취소, 취소는 바이트 보존, 둘째 선택만 삭제, 이웃과 공유 입력 바이트 보존), `removal_requires_the_current_history_confirmation_and_keeps_the_neighbor` |
| ACC-5.6 자동 몫: 디버거 키가 초점의 패널에 닿음 | 부분 | F9(원문), F11(실행과 결과 패널), Shift-F5만 조립에서 눌린다. F5, F6, F10, Shift-F11의 분배는 시험이 없다(F6) |
| 렌즈: 카운트다운이 엔진 답 없이 안전 완료로 바뀌지 않음 | 코드는 충족, 시험은 부분 | 프레임의 상태는 엔진 관찰에서만 온다. 시험은 0초 문구만 본다(F3) |
| 렌즈: 계층, 가상화, 유휴 폴링 | 충족 | 새 뷰는 ui·모델·순수 크레이트에만 의존한다. 모니터와 팩 목록은 `VirtualList`다. 카운트다운 타이머는 멈춤 동안만 돈다. 모니터에 타이머가 없다 |
| 렌즈: 스냅샷 비용 | 충족 | 모니터 이력은 배치 128개의 `Arc` 묶음, 디버그 관찰과 걷기 점은 `Arc` 공유다 |

## 결함

### fix-4b의 화면 몫 상태

| 번호 | 상태 | 근거 |
|---|---|---|
| D-N1 (차단) | 해결 | `BenchSnapshot::start_generation`과 연결 번호가 바뀔 때의 `retain_unconfirmed`가 확인되지 않은 관찰을 남긴다. `a_new_engine_and_a_confirmed_new_bench_still_require_review_of_the_previous_channels`(새 엔진, 새 연결, 확인된 새 벤치 뒤에도 둘째 물음과 앞 채널), `changing_connections_in_one_engine_preserves_every_unconfirmed_close_without_extending_authority` |
| D-N2 | 해결 | 읽지 않은 되읽기는 `관찰 알 수 없음`, 되읽지 못하는 드라이버만 `설정값을 확인할 수 없음`이다(`an_unread_value_a_missing_request_and_an_unreadable_driver_remain_distinct`) |
| D-N3 | 해결 | 요청이 없으면 `요청` 칸을 그리지 않는다 |
| D-N4 | 해결 | 둘째 물음의 채널 줄이 채널 끝 상태 낱말을 쓰고, 엔진을 잃은 뒤의 `확인됨`에 `낡음`이 붙는다 |
| D-N5 | 해결 | `사람의 승인 필요` 등이 사라졌다 |
| D-N6 | 해결 | `hbs_shell.md` 끝에 둘째 물음 글이 있다 |
| D-N7 | 해결 | `안전 상태로` 단추 글을 refresh에서 준비한다 |
| D-N8 | 해결 | `approval_dialogs_close_the_assembled_overlay_and_send_only_the_confirmed_request` |
| D-N9 | 해결 | 제어를 잃으면 `안전 상태로 · 쓸 수 없음(열린 엔진 세션 없음)`이고 시험이 꺼짐을 단언한다 |
| D-F1, D-F2 | 해결 | 불리언 사실이 축마다 낱말로 그려지고 `소프트웨어 한계뿐` 표시를 시험이 단언한다 |
| D-F6 | 부분 | 근거 출처 낱말 여덟(`벤치 파일`, `드라이버 선언`, `파일`, `기록` 등)은 고정 어휘에 없고 리드 요청에도 없다. `기록`(위치 축 낱말)이 호스트 기록이라는 출처의 뜻으로 쓰인다(`hbs_view_bench/src/evidence.rs:89`). 시계 변이는 이제 단언한다 |
| D-F13 | 해결 | `요청됨 · 엔진 응답 대기` |
| D-F14 | 부분 | 벤치 유휴 카운트다운은 `엔진 시각 기준`으로 바뀌었다. 같은 회차가 만료 문구를 `엔진 응답 대기`로 바꿨는데 ux는 이 낱말을 사용자가 보낸 안전·닫기 요청의 대기에만 정의한다. 5단계 디버그 카운트다운은 이 결함이 지적한 문구를 다시 쓴다(F8) |
| D-F16 | 부분 | `bench_setup`, DUT 편집, 벤치 편집기의 Debug 꼴과 `값 없음`은 사라졌다. 4단계 화면인 환영 쪽 알림에 `{e:?}`가 남았다(`hbstudio/src/assembly_welcome.rs:88, 110`, F7) |

F1 [주요] `hbs_view_source/src/gutter.rs:87-141`. `hbs_ui.md` 5단계 절(○는 위치 잃음), ux 3절(다른 뜻에 이 낱말을 쓰지 않는다, 쓸 수 없음은 언제나 이유와 함께), `hbs_debug.md` 25행(걸 수 없는 줄의 이유를 5단계 디버그 화면 계약이 ux 3절에 더한다).
   실패 방식: 해석 결과가 `Here`·`Moved`가 아닌 모든 중단점(분석 전·저장 전의 `Pending`, `NotInPlan`인 주석·빈 줄·선언 줄, `NotSelected`, `Watch`, `EmptyBlock`, 정리 줄의 `Cleanup`)이 위치 잃음의 모양 ○로 그려진다. 줄이 남아 있는 경우에는 `위치 잃음 · N` 메모도 이유 글도 없다. 예: 저장된 테스트 파일의 주석 줄이나 teardown 안 줄에 F9를 누르면 ○만 보이고 왜 걸리지 않는지 화면 어디에도 없다. `gutter_and_caret_share_document_breakpoints_without_dirtying_the_saved_input`는 막 건 중단점이 `Pending`인 상태를 굳히는데, 이때도 ○로 그려진다. 기대: ○는 다시 붙이지 못한 중단점에만 쓰이고, 걸 수 없거나 아직 해석하지 않은 중단점은 그 사정이 고정 어휘와 이유로 보인다. ux 3절에 이유 낱말이 없다(계약의 문제 1).

F2 [주요] `hbs_view_run/src/launch.rs:311-365`(시작 문서 하나의 중단점만 해석), `hbs_workspace/src/breakpoints.rs:125-129`(`DebugDocument { file: 0 }`), `hbs_view_run/src/debug_controls.rs:197`(`breakpoints`는 언제나 `None`). DEB-1("중단점은 어느 줄에나 걸리고"), AGENTS 2절 1·6.
   실패 방식: (가) `commands/power.hbt`의 그룹 안 줄에 F9를 걸고 그 그룹을 부르는 테스트 파일에서 디버그 실행을 하면 엔진에 그 중단점이 가지 않아 그 줄에서 멈추지 않는다. 같은 중단점으로 끝난 기록을 걸으면 결과 패널은 그 줄에서 멈춘다(`hbs_view_results/src/view/playback.rs`의 `marks`는 열린 모든 문서를 본다). 같은 중단점이 실행 중 위치와 기록 위치에서 다르게 동작한다. (나) 정지 중에 새 줄에 F9를 누르면 gutter는 다시 해석해 ●를 그리지만, 그 집합은 엔진에 보내지 않는다(replace-breakpoints를 보내는 길이 없다). Continue 뒤 엔진은 그 줄을 지나간다. 기대: 화면이 그린 중단점과 엔진이 가진 중단점이 같거나, 다르면 화면이 그 사정을 보인다. `report-5.md` 시험표는 S5-G6 시험이 "다른 파일의 중단점을 무시하는 변이"를 잡는다고 적었지만 그 시험은 다른 파일에 중단점을 걸지 않는다.

F3 [주요] `hbs_view_run/src/debug_controls.rs:41-55, 134-166`, `panel.rs:194-224`, `hbs_runs/src/fixtures/mod.rs`의 `paused_debug`(`debug_received: None`), `hbs_view_run/tests/run/mod.rs:572`. ACC-5.1 "일시 정지 카운트다운", UC-5.3의 확인 방법("카운트다운 화면은 창 없는 gpui 시험"), AGENTS 12절.
   실패 방식: 패널의 카운트다운 길(`hold_interval`, `RunView::debug_received`, `refresh_clock`의 타이머, `remaining` 갱신)이 어떤 시험에서도 돌지 않는다. 유일한 패널 시험은 픽스처에 수신 시각이 없어 `remaining`이 `None`인 것을 단언한다. `hold_interval`이 언제나 `None`을 내거나, 타이머가 다시 그리지 않거나, 남은 시간이 엔진 기한이 아닌 다른 값에서 계산되어도 모든 시험이 지난다. `zero_local_time_still_waits_for_an_engine_observation`은 순수 문구 함수만 보므로, 0초가 된 패널이 상태 낱말이나 단추를 바꾸는 변이도 잡지 못한다. 기대: 벤치 일시 정지 관찰에서 남은 시간이 보이고, 주입한 시각으로 줄어들고, 0에서 엔진 관찰을 기다리는 것을 패널 시험이 단언한다(벤치 유휴 카운트다운의 `idle_countdown_uses_the_reported_clock_sample_and_never_declares_a_safe_state`가 같은 일을 한다).

F4 [주요] `hbs_view_run/src/debug_controls.rs:76-133, 200-253`. ux 7절 [요구]("일시 정지 중에는 벤치에 전원이 들어가 있다는 것과 일시 정지 한계의 카운트다운이 보인다"), 설계 8장("벤치는 전원이 들어간 채이고 패널이 그렇게 말한다"), 설계 16장 5.2절.
   실패 방식: 벤치 실행이 중단점이나 실패에서 멈추면 패널은 `일시 정지 · 중단점 · 실행 중 위치 · 줄 N`, 관찰 시각, 남은 시간만 보인다. 벤치에 전원이 들어가 있다는 글은 실행 패널, 벤치 패널, 상태 표시줄 어디에도 없다(`hbs_view_run`, `hbs_view_bench`, `hbstudio`에 해당 글이 없다). 기대: 벤치 일시 정지 동안 그 사실이 보인다.

F5 [주요] `hbs_view_source/src/gutter.rs:46-170`, `hbs_workspace/src/documents.rs`의 `set_live_step`, `hbs_view_run/src/launch.rs:603-612`. ACC-5.1, 렌즈 항목 "원문의 중단점과 실행 위치(색 말고도 모양)", AGENTS 12절(시험은 동작이 깨지면 실패해야 한다).
   실패 방식: 제품 경로에서 원문 gutter의 실행 위치 ▶와 해석된 중단점 ●를 단언하는 시험이 없다. 키트 시험은 `set_debug_gutter`에 손으로 값을 넣고, 원문 뷰 시험은 `Pending` 한 줄만 보며, S5-G6 시나리오는 캐럿의 줄만 본다. `refresh_debug_gutter`가 실행 위치를 언제나 `None`으로 넘기거나, `live_source_row`가 다른 파일의 같은 줄 번호에 위치를 주거나, 해석된 `Here`를 ○로 그려도 모든 시험이 지난다. 기대: 실제 정지 관찰 뒤 그 입력 바이트의 문서에만 ▶가 그 줄에 그려지고, 해석된 중단점이 ●인 것을 프레임으로 단언한다.

F6 [주요] `hbstudio/src/assembly_stage5.rs:23-36`(키 번호로 고른 조작 표), `hbs_shell/src/shell.rs`의 여섯 `on_action`, `hbs_shell/src/tests.rs:150`. ux 7.1절(키의 뜻), 렌즈 항목 "디버거 키(F5·F6·F9·F10·F11·Shift-F11)가 초점의 패널에 닿음", AGENTS 9절(새 시험마다 잡을 변이).
   실패 방식: 조립에서 눌리는 디버거 키는 F9, F11, Shift-F5뿐이다. F10과 Shift-F11의 동작을 맞바꾸거나 F5를 Pause에 묶거나 F6을 아무 명령에도 묶지 않아도 모든 시험이 지난다. `reserved_debug_keys_dispatch_only_their_declared_operations`는 이름과 달리 아무것도 분배하지 않고 상수 표를 손 fixture 글과 견줄 뿐이라 이 변이를 잡지 못한다. 기대: 여섯 키 각각이 초점의 패널(실행 디버그 또는 결과 패널의 기록 걷기)에 그 키의 조작으로 닿는 것을 시험이 단언한다.

F7 [주요] 화면에 Rust `Debug` 꼴이 나온다. 판정 78절 4("불리언과 Rust `Debug` 꼴은 화면에 나오지 않는다"), 렌즈 항목.
   - 5단계 새 곳: `hbstudio/src/assembly_stage5.rs:147`(F9 실패 알림. `BreakpointError`에 Display가 있는데 `{e:?}`라 `NoLine`, `Stale`, `Resolution(..)`가 보인다), `hbs_workspace/src/breakpoints.rs:39`(Display 안의 `{error:?}`), `hbs_view_monitor/src/form.rs:36, 189`(매개변수 제목이 `ValueType`의 Debug, 예: `speed · Quantity(..)`, `Enum([..])`), `form.rs:234`, `form/direct.rs:170-171`, `series.rs:210`, `hbs_view_packs/src/lib.rs:202, 213, 253`(레지스트리 문제 행이 `레지스트리 · <Debug>`), `manager.rs:215, 365`(argv를 Debug 배열로), `manager.rs:333`(`팩 작업 실패 · <ClientError Debug>`), `hbs_view_results/src/words.rs:169`(`거부 · <RefusalError Debug>`), `view/playback.rs:40, 88`(`반복 [1, 2]`), `hbs_runs/src/removal.rs:38`(이력 행의 크기 칸과 삭제 실패 알림에 `StoreError`의 Debug).
   - 4단계 화면에 남은 곳: `hbstudio/src/assembly_welcome.rs:88, 110`.
   실패 방식: 예를 들어 줄이 없는 자리에서 F9를 누르면 알림이 `NoLine`이고, 기록 머리가 깨진 실행을 이력에서 고르면 크기 칸이 `크기 알 수 없음(기록 확인 오류 · Fold { error: .. })`로 보인다. 기대: 화면 글은 고정 어휘와 원인 글이고 타입 이름과 Debug 구조가 없다.

F8 [주요] 5단계 새 화면이 고정 어휘 밖의 상태 낱말을 짓거나 같은 뜻에 다른 낱말, 다른 뜻에 고정 낱말을 쓴다. 리드 요청에 제안 낱말이 없다. AGENTS 2절 끝, ux 3절("같은 뜻에 다른 낱말을 쓰지 않고, 다른 뜻에 이 낱말을 쓰지 않는다"), 판정 64 K21("이 밖의 새 낱말은 짓지 않고 보고한다"), 판정 77절 7.
   - 수동 호출의 끝: 모니터는 `완료`·`가드 거부`·`장비 거부`·`어댑터 거부`·`보내지 않음`을 지어 쓴다(`hbs_view_monitor/src/form.rs`의 `f.last`). 결과 패널은 같은 기록 줄 결과를 기계 철자 그대로(`done`, `device_rejected`, `hbs_view_results/src/words.rs:166-167`), 요청을 `요청`으로 보인다. 무장 근거는 같은 철자 표를 `응답 확인`, `쓸 수 없음(장비 거부)`로 옮긴다(`hbs_view_bench/src/evidence.rs:134-141`). 같은 철자에 화면 셋이 다른 글을 쓴다.
   - 디버그 카운트다운: `일시 정지 한계까지 약 N초 · 엔진 시각 표본과 화면 경과 시간`, 만료 `일시 정지 한계 도달 · 엔진 관찰 대기`(`debug_controls.rs:134-146`). 앞의 문구는 D-F14가 고정 시계 이름이 아니라고 지적한 바로 그 글이고, 같은 만료를 벤치 유휴 카운트다운은 `엔진 응답 대기`로 쓴다. 둘 다 ux의 정의(`엔진 응답 대기`는 사용자가 보낸 안전·닫기 요청의 대기)와 다르다.
   - 디버그 조작의 이유: 장비 축 낱말 `상태 알 수 없음`을 디버그 상태를 모를 때의 이유로, 벤치 축 낱말 `일시 정지`를 시뮬레이션 실행의 "이미 멈춤" 이유로 쓴다(`debug_controls.rs:56-69`). `정지 유지`(ux 7절, 설계 8장)를 `일시 정지 유지`로 쓴다.
   - 같은 조작의 다른 이름: 실행 패널의 `Step Over`·`Step In`·`Step Out`이 결과 패널의 기록 걷기에서는 `넘기기`·`들어가기`·`나오기`다(`hbs_view_results/src/view/playback.rs:9-15`). ux 7절은 끝난 기록도 같은 조작으로 걷는다고 적는다.
   - 기록 걷기의 빈 시각은 `시각 없음`, 모니터의 빈 구간은 `구간 없음`이다. ux 3절의 빈자리 낱말은 `알 수 없음` 등이다.
   실패 방식: 같은 장비 호출의 같은 결과가 모니터에서는 `장비 거부`, 결과 패널에서는 `device_rejected`로 보인다. 디버그 일시 정지의 만료와 유휴 무장의 만료가 다른 낱말이고, 어느 쪽도 사용자가 요청을 보내지 않았는데 요청 대기 낱말을 쓰거나 고정 어휘 밖이다. 기대: 상태 글은 ux 3절 고정 어휘로만 보이고, 필요한 새 낱말은 리드 요청에 올라간다.

F9 [주요] `hbs_view_monitor/src/series.rs:119-122`. ux 3절 원천 축("벤치 드라이버(검증 수준과 함께)", "원천 라벨은 생략하지 않는다"), AGENTS 2절 8.
   실패 방식: 벤치 연결의 모니터 행은 `측정 · 벤치 드라이버`로 끝나고 능력별 검증 수준이 없다. 관찰에는 장비별 `Verification` 근거가 있어 벤치 패널은 `벤치 드라이버 · 자기 시뮬레이션과 일치`처럼 보인다(`hbs_view_bench/src/evidence.rs:287`). 기대: 모니터가 보이는 벤치 드라이버 원천에도 그 역할 장비의 검증 수준이 함께 보인다. 시뮬레이션과 일치만 확인된 드라이버의 측정이 검증된 측정처럼 읽히지 않는다.

F10 [주요] `hbs_view_run/src/launch.rs:315-317`. AGENTS 2절(선언한 대로만 안다), UC-5.1의 결과(디버그 플래그가 실린 실행은 `--require`를 만족하지 못한다).
   실패 방식: 실행 설정에서 `디버그 실행 · 선택 안 됨`인 채로 확인해도, 문서에 중단점이 하나라도 있으면 `p.mode`가 `None`에서 `Some(false)`로 바뀌어 `run.debug_start`로 시작한다. 기록 머리에 `debug` 플래그가 실리고 그 실행은 `--require`를 만족하지 못한다. 화면은 끝까지 `선택 안 됨`을 보인다. 마지막 실행 다시도 이 값을 이어 쓴다. 기대: 화면의 선택과 시작한 실행의 종류가 같거나, 다르면 확인 전에 화면이 그 사실을 보인다. 이 규칙은 어느 계약에도 없다.

F11 [주요] `hbs_view_packs/src/manager/tests.rs`, `hbstudio/src/assembly_stage5.rs:203-226`, `assembly_tabs.rs:656-665`. AGENTS 12절(시험은 동작이 깨지면 실패해야 한다), 렌즈 항목 "팩 관리자의 허용 확인".
   실패 방식: `authorization_requires_the_reviewed_folder_exact_id_and_a_current_confirmation`은 `station`이 없는 패널로 돈다. `dispatch`는 `station`이 없으면 `busy`를 세우기 전에 돌아가므로 `assert!(!p.busy)` 셋은 무엇을 하든 참이다. `resolve_confirmation`이 거절(`approve == false`)이나 낡은 판에서도 요청을 보내도록 바뀌어도 이 시험은 지난다. 조립 쪽에서 확인 모달의 첫 선택과 Escape가 `취소`인 것, 응답이 `answer_prompt`로 가는 것, 승인한 확인만 엔진에 `pack.manage`로 가는 것은 어떤 시험도 보지 않는다. 기대: 취소·Escape·낡은 확인은 아무 요청도 보내지 않고 승인만 표시한 판과 해시의 요청 하나를 보내는 것을 보낸 요청으로 단언한다(이력 삭제 쪽 시험이 그렇게 한다).

F12 [경미] `hbs_station/src/monitor.rs:103-124`. ux 7절 [요구]("실행 중에는 이유와 함께 꺼진다").
   실패 방식: 벤치가 `실행 중`일 때 수동 읽기·동사 폼은 `쓸 수 없음(실행 위치 또는 벤치 상태가 바뀜)`을 보인다. 아무것도 바뀌지 않았고 실행 중이라 꺼진 것이다. 기대: 이유가 실행 중이라고 말한다.

F13 [경미] `hbs_view_run/src/launch.rs:326-331`과 호출부 358, 452, 476, 515의 `let _ = self.advance(..)`. AGENTS 9절(삼킨 오류).
   실패 방식: 중단점 해석 직전에 문서 스냅샷이나 분석 스냅샷이 없으면 `fail` 없이 `Err`를 돌려주고, 사건에서 부른 호출부는 그것을 버린다. 실행 준비가 `WorkStep::Analysis`로 남고 화면에 이유가 없다. 기대: 실행 준비가 실패하면 원인이 보인다.

F14 [경미] `report-5.md` 시험표의 변이 이름 둘. AGENTS 9절(새 시험마다 잡을 변이).
   실패 방식: `a_missing_sample_breaks_a_strip_and_every_gutter_state_has_a_distinct_shape`는 "공백을 가로질러 띠를 잇는" 변이를 잡는다고 적혔지만 표본 배열이 입력과 같은지만 보고 선분은 보지 않는다(그 변이는 `strip_paints_only_neighbors_and_keeps_an_isolated_measurement`가 잡는다). `zero_local_time_still_waits_for_an_engine_observation`은 "엔진 통지 없이 안전 완료 표시" 변이를 잡는다고 적혔지만 문구 함수만 본다(F3).

F15 [경미] `docs/spec/ux.md` 7.1절. AGENTS 10절(뒤 커밋은 거짓이 된 문장을 고친다).
   실패 방식: ux 7.1은 "예약 키에는 셸의 동작이 없다", "셋은 예약 키라서 셸의 동작이 없다"고 적는다. 이 범위의 셸은 F5·F6·F9·F10·F11과 예약 밖인 Shift-F11에 동작(`DebugContinue` 등)을 묶는다. 키의 뜻을 셸에 더하는 것은 그 단계의 계약 변경이라고 같은 절이 적지만 ux는 바뀌지 않았다(`hbs_shell.md`에만 적혔다).

F16 [경미] `hbs_runs/src/removal.rs:46-55`. 계획 5.8 #12·14("실행 중인 기록 … 삭제를 거부"), AGENTS 12절.
   실패 방식: 진행 중인 실행의 폴더를 모델이 거부하는 갈래(`진행 중인 실행 기록`)에 시험이 없다. 그 조건을 지워도 hbs_runs와 hbstudio 시험이 지난다. 저장소 쪽 거부가 따로 있는지는 렌즈 F의 몫이다.

F17 [경미] `hbs_view_packs/src/manager.rs:399-470`(`controls_view`), `hbs_view_monitor/src/form.rs`의 `controls`. AGENTS 11절(뷰는 render 안에서 계산하지 않는다), 판정 78절 D-N7과 같은 갈래.
   실패 방식: 팩 관리자는 그릴 때마다 `action()`을 여섯 번 다시 계산해(입력 칸 셋을 읽고 경로·보고·id를 견줌) 단추의 가용성과 이유를 만든다. 모니터 폼도 그릴 때마다 `쓸 수 없음(..)` 글을 짓는다. 기대: 가용성과 이유는 입력·관찰이 바뀔 때 준비된다.

F18 [경미] `report-5.md`의 "계약과 다른 점, 남은 것". 설계 16장 5.2절과 DEB-5(실시간 들여다보기: 역할 읽기의 출처·원천·나이, 잡고 있는 자원, 타깃 상태, 준비된 관측자).
   실패 방식: 모니터가 역할 읽기를 보이지만 잡고 있는 자원, 타깃 상태, 준비된 관측자를 보이는 화면은 없다. 보고는 이것을 남은 것이나 이름 붙은 한계로 적지 않았다.

## 계약의 문제

1. `hbs_debug.md` 25행은 걸 수 없는 중단점 이유의 화면 낱말을 "5단계 디버그 화면의 계약이 `ux.md` 3절에 더한다"고 미뤘다. 5단계는 ux를 고치지 않았다. 디버그 상태(중단점에서 멈춤, 실패에서 멈춤), 수동 호출의 끝(장비 거부 등), 근거 출처 낱말도 고정 어휘에 자리가 없다. 판정 77절 7의 절차대로 주도 세션이 낱말을 정해야 한다(F1, F8, D-F6).
2. `엔진 응답 대기`의 뜻(ux 3절 벤치 요청 행)은 사용자가 보낸 안전·닫기 요청의 대기다. 화면 시계로 남은 시간이 0이 된 뒤 엔진의 관찰을 기다리는 상태(벤치 유휴, 디버그 일시 정지)에 쓸 낱말이 없다(F8, D-F14).
3. `hbs_workspace`는 teardown 노드만 맞는 중단점을 `Cleanup`으로 실행에서 뺀다(`breakpoints.rs:163-178`). `hbs_debug.md`(176·177행)는 teardown 머리를 옮겨 걸 수 있는 줄로 적고, `hbs_workspace.md` 5단계 절에는 이 배제가 없다. 설계 8장은 "어느 줄에나"다. 정리 안에서 멈추지 않는다는 규칙이 맞다면 계약에 없다.
4. 실행 설정의 `디버그 실행` 선택과 문서 중단점의 관계(F10)를 정한 계약이 없다(`hbs_view_run.md` 5단계 절, `hbs_runs.md`).
5. 실행 중 중단점 바꾸기(replace-breakpoints)는 프로토콜에 있지만(`hbs_wire.md` 1285행) 화면이 그것을 쓰는지, 쓰지 않으면 화면이 무엇을 보이는지 화면 계약에 없다(F2).

## 확인하지 못한 것

- 시험과 gate를 돌리지 않았다. 통과는 보고의 gate 줄에 기댄다. S5-G6의 취소 단언이 배경 삭제 작업이 끝난 뒤에 도는지는 gpui 시험 실행기의 동작에 기댄다고 보고 코드로만 읽었다.
- 모양, 색, 배치, 한글 표시, 실제 키보드와 초점(F10이 Windows에서 메뉴로 가는지 포함), 설정 창의 키는 소유자 확인 필요다.
- 엔진이 Continue·Step 뒤에 `running` 관찰을 보내는지, 만료 뒤의 관찰 차례는 렌즈 A·C의 몫으로 두고 화면 쪽만 보았다.
- 이력 읽기가 실행마다 `select_run`으로 기록과 첨부를 쓰기 거부 공유 모드로 여는 것이 진행 중인 엔진 기록 쓰기와 겹칠 때의 동작은 렌즈 F의 몫이다(`hbs_runs/src/load.rs:231`, `hbs_run_store/src/cleanup/windows.rs:122-123, 195-203`).
- 모니터 값의 `이 버전이 모르는 값 · ..` 글은 `hbs_cli/src/bench/monitor.rs:192-199`가 전송 멤버에 지어 넣는다(판정 78절 4). 렌즈 C의 몫으로 두었다.

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요

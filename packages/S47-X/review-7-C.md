# S47-X 검토 (7단계, 렌즈 C 화면과 언어)
- reviewed_commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | base: d793800fff2bdeccba120ab2bcb9df92dc0ce0ef | verdict: 수정 필요

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`, `review-brief-7.md`, `brief.md`, `scope.txt`, `plan-7.md`, `report-7.md`, 판정 84·85·86(10~12)·87~90절, ADR 0037, main의 ADR 0038, main의 `requirements.md` UI-14~16·ACC-7.5~7.7, `ux.md` 1절·3절(두 표와 규칙)·7.1절, `docs/interfaces/scenario-csv.md`, `hbs_cli.md`의 "사람용 출력 언어"와 "기록 내보내기" 절.
- 범위 2(`d793800f...499ca9d4`)에서 끝까지 읽은 것: S7-G-UX90(daf8208b)의 셸·조립 명령·등록·메뉴·다이어그램·대화·작성 몫, S7-G-CSV의 화면 몫(`hbstudio/src/assembly_test_file.rs`, `assembly_tabs.rs`의 차이, `assembly_register.rs`의 availability, `hbs_view_source/src/test_format.rs`, `hbs_workspace/src/scenario_file.rs`, `documents.rs`의 읽기 전용 막음), `hbs_schema/src/language.rs`, `hbs_station/src/words.rs`·`bench.rs`·`lib.rs`, `hbs_runs/src/lib.rs`·`result.rs`, `hbs_view_run/src/panel.rs`·`launch.rs`, `hbs_view_results/src/view.rs`의 차이, `hbs_view_source/src/notice.rs`, `hbs_cli/src/main.rs`·`presentation.rs`·`export.rs`, 그리고 시험 `test_formats/mod.rs`, `start/settings.rs`의 언어 시험, `start/commands.rs`의 메뉴 시험, `shell_tests.rs`의 안전 단추 시험, `stage3/views.rs`, `stage4/mod.rs`의 벤치 상태 시험, `hbs_cli/tests/binary`·`export`·`control`의 언어 시험, `hbs_schema/tests/language`.
- 나머지 렌즈 크레이트(`hbs_view_bench`·`monitor`·`packs`·`dut`·`steps`·`command`·`diagram`·`problems`·`explorer`·`settings`, `hbs_cli/src/bench/*` 등)는 줄마다 읽지 않고 도구로 훑었다: 제품 소스에서 영어 짝 없이 쓴 한글 글자의 목록(손으로 하나씩 호출 경로를 따라가 화면에 닿는 것만 결함에 적음), `{…:?}` 꼴, `render` 본문 안에 더해진 줄(모음, 정렬, 해석, 변환), 새 타이머·폴링, 언어 바뀜을 받는 구독.
- 범위 1(`6d48d88d...38271668`)에서 이 렌즈에 걸치는 것은 `hbstudio/tests/measurements`의 화면 쪽뿐이라 형식 전환 측정 부분만 보았다. 이 렌즈의 결함은 없다.
- cargo와 gate는 돌리지 않았다. 아무 파일도 고치지 않았다.

## 수용 기준 대조

| 항목 | 판정 | 근거 |
|---|---|---|
| ACC-7.5 기본 영어 | 충족 | `Language::default()`가 English, 설정 없는 창의 첫 글을 `choosing_language_…`가 영어로 본다 |
| ACC-7.5 두 창·열린 대화·팔레트의 즉시 전환 | 부분 | 설정 창 범주 이름, 팔레트, 모달(`switching_an_open_modal_…`)은 시험이 있다. 상태 표시줄의 벤치 상태, 벤치 닫기 확인의 근거, 알림의 다수는 전환되지 않는다(F1, F2) |
| ACC-7.5 모든 화면의 글이 그 언어로 | 미충족 | F1, F2. 뷰 시험 틀 열 곳이 한국어로 고정되어 영어 화면을 거의 보지 않는다 |
| ACC-7.5 ux 3절 두 표의 영어와 화면 글 | 미충족 | F3. 두 표 시험은 `hbs_schema`의 목록만 보고 화면이 그린 글을 보지 않는다(판정 86.12) |
| 번역하지 않는 것, 기록·기계 출력에 언어 없음 | 부분 | 내보내기 바이트와 엔진 전송은 언어와 무관함을 시험이 본다. 엔진은 `--lang`을 무시하고 한국어로 말하며 그 글이 영어 화면에 나온다(F2, 계약의 문제 1) |
| 글을 보는 시험이 언어를 밝힘 | 충족 | 시험 틀과 `language = 'ko'`/`--lang ko`로 밝힌다 |
| 한 줄에 두 언어가 섞이지 않음 | 미충족 | F1, F2 |
| 화면에 Rust 내부 표기 없음 | 미충족 | F4. 판정 90.2가 든 일곱 자리는 고쳤다 |
| 판정 90.1 안전 단추 첫 자리 | 충족 | `shell.rs` 972~994행, `the_connected_safety_button_stays_before_the_scrolling_status_items`(400 폭, 스크롤 뒤 좌표 같음, 해제 뒤 없음) |
| 판정 90.2 | 부분 | 든 자리는 고쳤고 작성 경로는 창 없는 시험이 두 언어로 본다. 검토·사본·첨부는 도움 함수만 시험한다(F7). 다른 자리의 `{:?}`가 남았다(F4) |
| 판정 90.3 | 부분 | 메뉴 저장 거절은 고쳤고 시험이 있다. 같은 꼴의 혼용이 다른 자리에 남았다(F1, F2) |
| 판정 90.4 | 충족 | `timeline.rs`, `million_repeats_…`가 백틱 없음을 본다 |
| CSV 화면: 하위 보기 띠·토글·팔레트·키 | 충족 | 띠에 `.hbt`/`CSV`, Ctrl+Alt+V와 팔레트 명령, `formats_switch_…`가 전환을 본다. 키 표는 F6 |
| CSV 화면: 읽기 전용 | 충족 | `Documents`의 편집·되돌리기·저장 막음(`ReadOnlyCsv`), 변환 보기의 저장 거절, availability의 편집 명령 막음 |
| CSV 화면: 변환한 보기의 내용과 줄별 `변환할 수 없음(이유)` | 시험 없음 | F5 |
| CSV 화면: 경로 대화, 거부 이유 목록, 기존 파일 보존, 실행 0건 | 충족 | `formats_switch_…`. 거부 이유 글의 언어는 F2 |
| render 안의 일 | 결함 없음 | 변환은 `background_spawn`, render는 `defer`로 요청만 한다. 단계·결과의 언어 바뀜 재투영도 백그라운드 |
| 스냅샷 비용, 가상화, 유휴 폴링 | 결함 없음 | 새 타이머 없음, 변환 보기는 키트 트리(가상화), 알림의 두 언어 사본은 `SharedString` 둘 |
| 계층 | 결함 없음 | 렌즈 크레이트에 새 의존 없음(`hbs_runs`의 futures는 렌즈 D) |

## 결함

F1 [주요] `crates/hbstudio/src/assembly_bench.rs` 409행(`b.status()`), `crates/hbs_station/src/bench.rs` 173~176행·257~300행, `crates/hbstudio/src/assembly_bench.rs` 94·98·321·330행, `crates/hbs_shell/src/shell_window.rs` 176~178행. 어긴 요구: ACC-7.5, UI-14, ADR 0037 A.1, ux 1절 [요구](상태 표시줄의 벤치 상태).
   실패 방식: (1) 기본 영어로 벤치에 연결해 무장한 뒤 "안전 상태로"를 누르면 상태 표시줄의 안전 단추 바로 옆 항목과 설정 창의 벤치 상태가 `무장됨 · 안전 상태로 · 요청됨 · 엔진 응답 대기`로 그려진다. 조립이 언어를 받는 `status_in`이 아니라 한국어 고정의 `status()`를 쓰고, 언어를 바꿔도 다시 내지 않는다. 기대는 영어 화면에서 `Armed · Make safe · Requested · Awaiting engine response`이고 전환 즉시 바뀌는 것이다. (2) 영어 화면에서 연결이 끊겼거나 채널이 미확인인 벤치 창을 닫으면 확인 대화의 제목·질문·단추는 영어인데 근거 칸은 `마지막 벤치 관찰` / `엔진 3 · 벤치 9 · 안전 미확인 · 낡음` / `채널 · 알 수 없음`이다. 근거 글은 한국어로만 만들어 두 언어 칸에 같은 글로 들어간다. 기대는 근거도 화면 언어다. 이 둘을 영어로 보는 시험이 없다(`stage4/mod.rs`의 상태 시험은 `language = 'ko'`로 한국어만 본다).

F2 [주요] 아래 자리들과 시험 틀. 어긴 요구: ACC-7.5("모든 화면의 글"), UI-14, 판정 84.5(한 언어에만 있는 글을 기계로 확인하는 방법), 판정 90.3, `plan-6.md` 82행("한쪽 누락은 컴파일할 수 없고"), `hbs_cli.md` "사람용 출력 언어".
   실패 방식: 기본 영어에서 다음이 한국어이거나 한 줄에 두 언어로 그려진다. 기대는 화면 언어 하나다(사용자·팩·장비·OS의 원문은 그대로).
   - 실행 패널: 엔진 자리를 모르면 시작 단추가 `Start · Unavailable (엔진 자리를 모름)`(`hbs_view_run/src/panel.rs` 141~143행이 `EngineUnavailable`의 한국어 `Display`를 씀, `hbs_station/src/lib.rs` 115~125행). 팔레트의 실행 명령도 같다(`assembly_register.rs` 654행). 끝난 실행이 `Engine ended · 알 수 없음`, `Control error · 제어 통로가 준비되지 않음`(`hbs_engine_client/src/types.rs` 64~118·226~233행의 한국어 `detail`). 거부된 실행은 엔진이 쓴 한국어 `NotStarted.message`가 그대로 상태가 된다(`hbs_runs/src/lib.rs` 152행).
   - 결과 패널: 기록 없이 끝난 실행의 사유가 `outcome.message()`(한국어 고정)와 글자 `실행 기록 폴더가 없음`으로 만들어진다(`assembly_run.rs` 143~144행). 읽지 못한 이력 행이 `Record · … · 쓸 수 없음(… · 3행 · 끝 LF 없음 · 12바이트) · …`(`ResultsError`의 한국어 `Display`, `hbs_runs/src/result.rs` 24~45행).
   - 알림: 조립의 단일 언어 경로 `notice(level, String)` 69곳의 다수가 한국어 `Display`를 넘긴다. 예: 정지가 이미 요청된 실행에서 `Run: Stop`을 고르면 `쓸 수 없음(정지가 이미 요청됨)`(`hbs_view_run/src/panel.rs` 292행이 `RunError`의 `to_string()`). `ShellError`의 `Display`는 한국어로 남겨 두었고(`hbs_shell/src/command.rs` 255~259행) 새 CSV 코드도 그것을 알림에 쓴다(`assembly_test_file.rs` 54·83행). 이 경로로 만든 알림은 언어를 바꿔도 만든 때의 언어로 남는다(`notices.rs`의 `set_language`는 두 언어 사본이 있는 알림만 바꾼다).
   - 원문 뷰: 문서에 없는 줄에 F9를 누르면 `Breakpoint · Unavailable (줄 없음)`(7단계에 더한 영어 갈래 `hbs_view_source/src/notice.rs` 159행이 한국어 `BreakpointError`를 끼움). gutter의 중단점 메모가 `줄 12 · 중단점 확인 대기`(`gutter.rs` 150~157행, `hbs_workspace/src/breakpoints.rs` 62~75행): ux 3절 중단점 축의 고정 어휘인데 영어 낱말이 나오지 않는다.
   - 벤치 설정 편집기: 정수 칸에 글을 넣으면 `정수 필요`, 스키마가 없으면 `설정 스키마 없음`(`hbs_workspace/src/bench_document.rs`의 한국어 오류, `hbs_view_bench/src/editor.rs` 403행의 `edit_failure_text`).
   - DUT 보기: 저장본을 풀지 못하면 `Saved comparison unavailable (DUT TOML · …)`(`hbs_workspace/src/dut_document.rs` 25~68행).
   - 테스트 파일 가져오기: 입력 한도를 넘는 파일을 고르면 `Could not read the file · <경로> · 쓸 수 없음(입력 한도): 크기 …바이트, 한도 …바이트`(`scenario_file.rs` 36~40행이 `hbs_files/src/limits.rs` 108~122행의 한국어를 끼움). 내보내기의 `File limit · {e}`(23행)도 같다.
   - 반대로 한국어 화면에 영어 제품 글: CSV 변환 거부의 세부 `six columns`, `unterminated quote`, `needs {그룹}`, `8388608 bytes / 100000 lines`(`hbs_plan/src/scenario_csv/cells.rs` 62·137행, `values.rs` 33·43행, `mod.rs` 107·125행), 기술 파일 검사의 진단 `member is not declared by an implemented type` 같은 영어 글(`hbs_plan/src/descriptor/check.rs` 46~100행 등 `translation: None`인 생산자).
   - CLI: 기본 영어의 사람용 stderr에 한국어가 남는다. 예: `hbs_cli/src/engine_control.rs` 209~229행(`error_message`), `session.rs` 489·1046·1086행, `machine.rs` 239행(`세션 {}가 사용 중`, 고정 어휘 `In use by session X`), `run.rs` 180행. `hbs --lang en engine`은 `main.rs`가 언어를 한국어로 바꿔 `--lang`을 말없이 무시한다. 계약은 이 예외를 적지 않는다.
   - 시험: 뷰와 셸의 시험 틀 열 곳(`hbs_view_run`·`results`·`source`·`steps`·`diagram`·`problems`·`explorer`·`command`·`settings`, `hbs_shell`)이 언어를 한국어로 고정해 영어 화면을 대부분 보지 않는다. 화면 API가 단일 언어 글(`String`, `OneLine::new`, `ActionState::Unavailable(Arc<str>)`, `Display`)을 받아 한 언어에만 있는 글이 컴파일되고 이를 찾는 기계 검사가 없다. 그래서 위의 어느 것도 시험에 걸리지 않는다.

F3 [주요] `crates/hbs_runs/src/lib.rs` 145행, `crates/hbs_view_run/src/panel.rs` 130행, `crates/hbs_station/src/bench.rs` 204·208행, `crates/hbs_view_bench/src/lib.rs` 322행, `crates/hbstudio/src/assembly_commands.rs` 81~83행, `crates/hbs_station/src/words.rs`·`hbs_runs/src/lib.rs` 74행·`hbs_view_run/src/panel.rs` 183행·`hbs_view_bench/src/evidence.rs` 10행·`hbs_view_steps/src/rows.rs` 547행·`hbs_view_source/src/notice.rs` 176행·`hbs_engine_client/src/types.rs` 202행 외 스무 곳 남짓. 어긴 요구: ux 3절 [요구](고정 어휘, 한 뜻에 한 낱말을 두 언어 각각에), 판정 85.2·86.12(화면의 고정 어휘는 선언한 두 언어 쌍에서 오고 화면 코드에 글자로 다시 쓰지 않는다, 두 표 시험은 화면이 그린 글을 본다), ACC-7.5.
   실패 방식: 영어 화면에서 (1) 정상 종료한 실행의 상태가 `Ended`다. 실행 상태 축의 `끝남`은 `Finished`다. (2) 결과가 없는 끝은 영어 `Ended · Outcome unknown`, 한국어 `끝남 · 결과 알 수 없음`이다. 한국어 쪽은 고정 문구 `결과 불명`이 아니고 두 언어가 다른 낱말을 쓴다. (3) 벤치 상태의 요청 표시가 `Waiting for engine response`인데 같은 파일 169행과 ux 3절은 `엔진 응답 대기`를 `Awaiting engine response`로 쓴다. 벤치 패널의 `유휴 한계 도달 · 엔진 관찰 대기`는 `Waiting for engine observation`, 디버그 띠의 같은 한국어 낱말은 `Awaiting engine observation`이다. (4) 팔레트의 디버그 명령이 `Debug: Step over`/`Step in`/`Step out`이다. 고정 이름은 `Step Over`/`Step In`/`Step Out`이고 실행 패널 단추와 한국어 팔레트는 그 철자를 쓴다. (5) 모르는 값이 영어로 `Value unknown to this version · {철자}`이고 한국어는 `이 버전이 모르는 값 {철자}`다. ux 3절은 꼴이 하나(빈칸 하나, 쌍점·가운뎃점 없음)라고 정한다. 원인은 화면 코드가 고정 어휘를 `lang("…", "…")` 글자로 다시 쓰는 것이고(`hbs_station/src/words.rs`가 벤치·장비·채널 낱말 전부를 그렇게 쓴다), `each_word_in_both_ux_tables_has_its_declared_translation`은 `StatusWord` 목록만 표와 견주어 이 변이를 잡지 못한다.

F4 [주요] `crates/hbs_assist/src/display.rs` 343행, `crates/hbs_runs/src/load.rs` 257행, `crates/hbs_workspace/src/run_inputs.rs` 145·153·158·181행, `crates/hbs_workspace/src/bench_pins.rs` 13·15행, `crates/hbs_workspace/src/dut_document.rs` 25~68행. 어긴 요구: 판정 90.2(화면에 Rust 내부 표기를 보이지 않음), ux 3절(원문 값은 원문 값으로), 검토 초점의 "화면에 `{:?}`가 남지 않음".
   실패 방식: (1) 에이전트의 표준 출력이 닫히면 대화의 행이 `Connection closed` / `StdoutClosed`(열거 갈래 이름)다. (2) 실행 기록 폴더 목록을 읽지 못하면 결과 패널의 이력이 `Unavailable (<폴더>: Create { path: "…", detail: "…" })` 꼴의 `Debug` 글이다. (3) DUT 상속 파일을 찾지 못하면 실행 설정의 이유가 `<경로> · <오류 열거의 Debug>`다. (4) 벤치 파일을 읽지 못한 채 연결을 누르면 알림이 `<경로> · Read { path: "…", detail: "…" }`다. (5) DUT 보기의 저장본 비교 이유가 `DUT TOML · Syntax { … }`, `DUT 프로필 · [Diagnostic { … }]`다. 기대는 고정 어휘와 화면 언어의 설명, 필요한 원문 값이다. 판정 90.2가 든 일곱 자리는 고쳤지만 같은 꼴이 이 자리들에 남았고 시험이 없다.

F5 [주요] `crates/hbstudio/tests/test_formats/mod.rs`, `crates/hbs_view_source/src/test_format.rs`. 어긴 요구: ACC-7.7("토글 … 창 없는 시험"), ADR 0038 결정 2·4(변환한 쪽은 읽기 전용, 변환한 보기에서 줄마다 `변환할 수 없음(이유)`), AGENTS 12절(동작이 깨지면 실패하는 시험), 보고의 ACC-7.7 근거("양방향 보기").
   실패 방식: 시험은 토글 뒤 하위 보기의 id만 견주고 `TestFormatView`가 그린 줄을 한 번도 읽지 않는다. 그래서 변환 보기가 원문을 그대로 보이거나(`raw`를 늘 참으로), 비어 있거나, 거부 줄 대신 `Loading`에 머물거나, 영어 화면에 한국어 거부 이유를 그리거나, `Read-only` 표지를 빼도 모든 시험이 통과한다. 거부 줄의 두 언어 대조는 가져오기 알림에서만 한다. 기대는 CSV 원문 보기·변환한 `.hbt` 보기·`.hbt`의 변환 CSV 보기·거부 줄 보기의 실제 행을 손 기준과 두 언어로 견주는 시험이다.

F6 [경미] `crates/hbs_shell/src/keymap.rs` 135행, `docs/spec/ux.md` 7.1절, `crates/hbs_shell/tests/fixture/mod.rs` 118~140행. 어긴 요구: ux 7.1 [요구]("셸의 고정 키마다 이 표에 줄이 있어야 한다"), 판정 88.3(토글의 키는 계약에, 그 밖의 새 낱말과 화면 몫은 리드에게 요청).
   실패 방식: 셸이 Ctrl+Alt+V를 고정 키로 묶었는데 ux 7.1 표에 줄이 없고 보고의 요청에도 없다. 키 시험은 손 목록 `expected_keymap_stage4()`만 표와 견주어 새 키를 보지 못한다. 셸은 조립의 명령 id `hbstudio.test.switch-format`을 글자로 들고 있어(`shell.rs` 1199행) 조립 쪽 이름이 바뀌면 키만 조용히 `UnknownCommand`가 된다(지금은 `formats_switch_…`가 키를 눌러 잡는다).

F7 [경미] `crates/hbs_view_conversation/src/lib.rs` 605~626행, `crates/hbs_assist/src/peer.rs` 472·498행, `crates/hbs_workspace/src/document_words.rs` 217행. 어긴 요구: 판정 90.2("두 언어에서 이 경로의 글을 대조하는 시험이 없다"), AGENTS 12절.
   실패 방식: 검토 거절, 사본 회수, 첨부 거절의 새 시험은 글을 만드는 도움 함수만 부른다. `chips.rs` 74~75행이나 `assembly_assist_review.rs`가 다시 `format!("{e:?}")`로 알림을 만들어도 이 시험들은 통과한다. 작성 대기 경로(`a_pending_command_reissues_…`)만 실제 경로를 두 언어로 본다.

F8 [경미] `crates/hbs_plan/src/scenario_csv/mod.rs` 65~86행, `crates/hbs_view_source/src/test_format.rs` 19~41·100~111·112~145행. 어긴 요구: UI-16과 ux 3절의 꼴 `변환할 수 없음(이유)`, AGENTS 2절의 4(위치를 섞지 않음), 판정 88.3(새 낱말은 리드에게 두 언어로 요청).
   실패 방식: (1) 한국어 거부 줄이 `3 · 변환할 수 없음 (형식 오류: …) · …`로 괄호 앞에 빈칸이 있다(`쓸 수 없음(이유)`와 다른 꼴). (2) 변환 보기는 거부 목록, `Loading`/`읽는 중`, `Unavailable (registry not ready)`도 원문 줄처럼 번호 `1`, `2`…를 붙여 보인다. 그 번호는 어느 문서의 줄 번호도 아니다(거부 글 안의 줄 번호와 다르다). (3) 빈 문서의 빈 표지 `Empty document`/`빈 문서`는 만들 때 언어로 고정되어 전환되지 않는다. (4) 거부 이유 낱말(형식 오류, 매개변수 오류, 대응 충돌, 표현할 수 없는 구조, 관측 시각 불일치, 팩 선언 오류, 문서 한도)과 `Read-only`/`읽기 전용`은 보고의 "리드에게 요청"에 없다.

## 계약의 문제

1. 엔진이 쓴 사람용 글의 언어. `hbs_wire` `NotStarted.message`는 "Engine-authored Korean text"이고, `hbs.exe engine`은 `--lang`을 무시하고 한국어로 말한다(`main.rs`의 `worker_language`). 기록도 사람용 한국어 글을 값으로 싣는다(예: `bench/execute.rs`의 `PreflightRefusal.subject: reason.korean`). 스튜디오는 이 글을 그대로 그려 영어 화면에 한국어가 나온다(F2). ADR 0037 A.5("기록은 언어를 담지 않고, 같은 기록은 어느 언어로든 같은 뜻으로 보인다")와 A.1(`hbs.exe`가 사람에게 보이는 출력은 두 벌) 사이에서, 이 글이 "기록된 원문 값"(옮기지 않는 것)인지 "제품 글"(화면이 닫힌 철자에서 두 언어로 지을 것)인지 정해야 한다. `hbs_cli.md` "사람용 출력 언어"는 `engine`의 예외를 적지 않는다.
2. `scenario-csv.md`는 "CSV 원문 보기는 … 줄끝을 파일 그대로 보인다"고 적는데 원문 보기는 줄마다 끝의 CR을 지워 그려 CRLF 파일과 LF 파일이 같게 보인다. 줄끝을 보인다는 말이 무엇을 뜻하는지(표지, 상태 표시줄의 항목, 바이트 보존만) 계약이 정하지 않았다.
3. ux 3절 "모르는 값"의 꼴은 한국어 철자로만 적혀 있다. 영어 꼴(`Value unknown to this version {철자}`)을 같은 규칙으로 적어 두지 않아 F3의 (5)가 갈라졌다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않아 시험의 통과와 실제 그려진 픽셀은 확인하지 않았다. 글꼴, 초점, 한국어 IME, 실제 Windows 경로 대화, 좁은 창의 실제 모습은 소유자 확인 필요다.
- F1·F2의 목록은 도구로 찾은 것 가운데 호출 경로를 따라간 것만이다. 렌즈 크레이트의 차이 전부(약 3만 줄)를 줄마다 읽지는 않았다(`hbs_view_monitor`, `hbs_view_packs`, `hbs_view_bench`의 setup·approval, `hbs_cli/src/bench/*`는 훑기만 했다). 같은 꼴이 더 있을 수 있다.
- ACC-7.6의 키보드 작성 흐름은 렌즈 B·E가 보는 저장 바이트와 기록 대조 밖의 화면 몫(초점 이동, 쓸 수 없는 후보의 이유 글)을 깊게 보지 않았다.
- 성능 측정(R1~R5, 형식 전환)의 수치와 방법은 렌즈 E 몫이라 보지 않았다.

REVIEW S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 verdict=수정 필요

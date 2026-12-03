# SLOT-N2 검토
- reviewed_commit: eecd83686fa6f2c116046afecca220c9dd0cd0af | base: 8b624e56c977329fa659922742ff2c83bbe28615 (꾸러미 자체 변경 8b624e56..350b58e0. 833fee3d의 main 합침은 검토 밖, eecd8368은 문서 커밋) | verdict: 수정 필요

## 수행한 검증
- 읽은 것: `brief.md`, `review-brief.md`(다시 쓰인 뒤), `fix.md`, `report-1.md`, `report.md`, `scope.txt`, ADR 0067, `hbs_engine.md`·`hbs_record.md`의 SLOT 절, `plan.md`의 J164·J174·J177·J189, `fixtures\s13\slot\engine\*`, `record6\v6.lines`.
- diff `8b624e56..350b58e0`에서 끝까지 읽은 것:
  - 엔진: `walk/slots.rs` 전체, `walk.rs`·`stream.rs`·`slot.rs`·`fit.rs`·`judge.rs`의 diff와 그 주변(`serve`, `sampled`, `stop_now`, `run_stop`, `close_events`, `EventLine::item/open/at_end/found`, `control_boundary`).
  - 기록·전송: `fold.rs`, `event.rs`, `export.rs`, `lines.rs`, `version6.rs`, `line_read.rs`, `line_write.rs`.
  - 그 밖: `hbs_cli` `output.rs`·`run.rs`, `language.rs`, `ux.md`.
- 시험 코드는 `hbs_engine tests/slots`, `hbs_record tests/slots`를 읽었고, `hbs_wire tests/slot_lines`와 `hbs_cli tests/slot_run`은 시험 머리 주석만 읽었다.
- cargo는 돌리지 않았다. 아래 결함은 모두 코드를 읽어 찾은 것이고 실행으로 재현하지 않았다.
- gate: 350b58e0에 대해 구현 에이전트가 분리해 띄운 gate의 출력(`C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\0f60ca64-036c-4957-8a4c-4893d077fc71\scratchpad\gate4.txt`)을 확인했다. 결과는 `[gate] FAIL [tests]`, `GATE-EXIT 1`이다.
  - format, layers, scans, clippy까지는 지나갔다.
  - `hbs_cli`에서 508 통과, 1 실패다. 실패한 것은 `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`이고 감독기의 사례 한도 120초를 넘겼다.
  - 이 시험은 main의 LOAD-7이 쪼갠 그 부하 시험이라 이 diff와 무관해 보인다. 그래도 검토한 커밋의 PASS는 내가 확인하지 못했다.
- 범위: 바뀐 101개 경로가 모두 `scope.txt` 안이다. 보호 경로(`Cargo.toml`, `tools/` 등)는 바뀌지 않았다. private 값, 새 설정, 새 의존성은 없다.

## 수용 기준 대조
1. 충족. `every_case_of_the_hand_timeline`이 열두 사례를 그대로 견주고 `STOPPED_ON_A_FAILURE` 우회는 없다.
2. 충족. 판 6을 쓰고 1~6을 읽는다. 판 1~5에서 `slot` 줄, `expect_at_end`, `slot_overrun`, `ordinal`, `read_late`는 `Misplaced`다(`the_lines_of_version_6_stand_in_no_earlier_record`가 판마다 본다). `mark` 자리 완화는 `version >= 6`에서만 켜진다.
3. 충족. `an_overran_slot_is_a_warning_in_both_reports`.
4. 충족. 엔진 변형 시험, 접기, `exit_code`.
5. 부분 충족. 시뮬레이션에서 줄이 도는 동안의 일시 정지 하나만 본다. F3, F4 참조.
6. 충족. 표와 `StatusWord`를 함께 옮겼다.
7. 충족. 거부 둘을 없앴고 `slot_run` 프로세스 시험이 있다.
8. gate PASS를 확인하지 못했다(위).

## 결함
회차 2 `fix.md` 판정의 상태:
- 판정 1: 해결. 일곱 사례의 기대 줄이 결정 7과 맞고 우회가 없어졌다.
- 판정 2: 해당 없음(받아들여짐).
- 판정 3: 이의 없음. `StepSlot::step` 추가, `SlotError` 제거, 상수 둘 제거는 계약 문서에 적혔고 쓰는 곳이 맞다.
- 판정 4: 미해결. 350b58e0의 gate는 FAIL [tests]로 끝났고 보고는 결과 없이 나왔다.

F1 [주요] `crates/hbs_engine/src/walk/slots.rs` `finish` → `walk.rs` `stop_now`, `crates/hbs_record/src/fold.rs` `take`의 `slot_taken`. 접기 규칙 1(「`slot` 줄은 그 범위의 `leave` 바로 앞」)과 엔진이 줄을 쓰는 차례가 디버그 길에서 어긋난다.
   실패 방식: 「실패에서 일시 정지」(`pause_on_failure`)를 켠 디버그 실행에서 슬롯 아래 판정 줄이 실패하거나 오류다(stop/continue 모두). `finish`가 판정 줄과 `slot` 줄을 쓴 뒤 `stop_now`가 멈춤을 `debug_failure`에 잡아 두고 `leave` 없이 돌아온다. 그다음 `control_boundary`가 `pause` 줄을 쓴다. 실제 시계에서는 멈춘 동안 watch의 `read` 줄과 스트림 줄도 온다. 기록은 `slot` → `pause` … → `leave` 차례가 되고, 접기는 `slot` 다음 줄이 `leave`가 아니므로 `Misplaced`로 기록 전체를 거부한다. 기대: 그 실행의 기록이 판 6으로 접힌다. 이 길을 보는 시험이 없다(일시 정지 시험은 `configure_debug(.., false)`다). 결과를 읽지 못하게 되므로 차단으로 올릴지는 주도 세션이 판단할 일이다.

F2 [주요] `walk/slots.rs` `prepared` → `event_lines` → `walk.rs` `event_line`. 격자의 다음 슬롯의 사건 줄이 그 줄에 닿기 전의 값으로 풀린다(X3: 값은 줄에 닿을 때 푼다).
   실패 방식: 슬롯 A 아래에 사건 읽기의 `let v = …`가 있고 그 사건이 A의 줄이 끝난 뒤 유지 구간에 온다. 바로 다음 격자 슬롯 B의 사건 줄(맨 `expect`·`never`, 순서 기대, 필터 인자나 비교 값)이 `$v`를 읽는다. B의 줄은 A의 유지 앞(`prepared`)에서 만들어지며 그때 `$v`는 `Slot::Empty`라 `Unfilled::Errored`가 된다. B가 열릴 때 `open_event`가 그 줄을 다시 풀지 않고 `settled`로 오류 판정을 준다. 결과는 B의 끝에서 `Stop::Error`로 정리로 가는 것이다. 기대: B에 들어갈 때의 값으로 판정한다(같은 슬롯의 폴링 줄은 `open`에서 그때 푼다). `let`이 끝내 못 채웠으면 미평가(`earlier_failure`)다. 사슬의 처음(`start`) 슬롯에서는 같은 글이 정상으로 돈다.

F3 [경미] `crates/hbs_engine/src/slot.rs` `slot_overrun`, `walk/slots.rs` `ending`. ADR 0067 결정 4(「그 슬롯에서 일시 정지가 있어 E를 넘겼으면 넘겼다」)와 넘김 표의 차례 2.
   실패 방식: 실제 시계에서 줄이 E 앞에 끝난 슬롯이 유지 중에 일시 정지되고 E 뒤에 풀린다. `ended`는 `lines_done`과 `next_ready`만으로 정해져 넘김이 아니게 된다. `slot` 줄은 `held_to = 푼 순간`(E보다 수 초 늦을 수 있다)만 싣고 `overrun{paused}`가 없다. 이미 결정된 판정 줄에는 표지가 붙지 않고, 테스트의 경고·실행 글 2f·내보내기에도 나오지 않는다. 기대: `overrun` `paused`. 다음 슬롯의 `after_pause`와 결정 안 된 줄의 `paused_in_window`는 맞게 나온다. 표의 「끝난 순간」을 줄과 준비의 끝으로만 읽으면 지금 구현이 맞으므로 계약 문구의 판정이 필요하다.

F4 [경미] `walk.rs` `begin`의 `chain.take()`, `walk/slots.rs` `pause`. 슬롯 사이의 일시 정지.
   실패 방식: 실제 시계에서 A의 `leave` 뒤, B의 `enter` 앞에 멈춘다(step 끝 멈춤, B의 첫 줄 앞 중단점). A는 이미 `Over`라 `paused`가 서지 않는다. B는 `grid`로 S = A의 E에서 시작하고, 미리 준비된 B의 사건 줄은 `paused_in_window`를 받지 않는다. 관찰되는 것은 B의 `arrival` 넘김이거나, 일시 정지를 품은 [S, E]에서 평소대로 난 판정이다. 기대: 결정 3대로 일시 정지 뒤에는 실제 순간에서 다시 기준을 잡는다(`after_pause`).

F5 [경미] `crates/hbs_record/src/fold.rs` `slot`의 `if let (Some(overrun), Outer::Test(test))`.
   실패 방식: 파일 범위(`Outer::File`)의 step에 선 넘긴 슬롯의 `slot` 줄은 접기 결과 어디에도 실리지 않는다. `hbs run`의 2f 줄과 내보내기의 경고에서도 빠진다. 기록과 판정 줄의 표지는 남는다. 파일 setup·teardown에 `slot` step을 쓸 수 있는지는 확인하지 못했다. 쓸 수 없으면 결함이 아니다.

F6 [경미] 시험이 없는 길. 변이를 넣어도 잡을 시험이 없다.
   - 걷기에서의 `prepare`·`arrival`·`paused` 넘김(규칙 함수의 단위 시험뿐이다).
   - 정지나 실행의 끝으로 끊긴 슬롯(`cut`에 `reason`이 `None`인 길, E가 지난 뒤의 끊김).
   - `MAX_HELD_ITEMS`를 넘었을 때의 판정 불가.
   - 걷기에서 관측 공백(`broken`)이 순서 기대와 슬롯의 `never`에 주는 판정.
   - 넘긴 슬롯의 끝 읽기(`read_late > 0`과 표지).
   - 파일·setup 문맥의 슬롯 실패(`needs_pass`).

## 계약의 문제
- 시각을 찍지 않는 사건과 격자. `hbs_engine.md`와 ADR 0067은 「다음 슬롯의 장벽과 S 사이에 온 사건이 S를 품어 가장자리에 걸친다」고 적었다. 구현의 증거 구간은 `[장벽의 끝, 받은 순간]`이다(`EventLine::item`의 `_ => end`. 슬롯 줄은 `from_send`가 아니다). 그래서 S 앞에 받은 사건은 통째로 창 밖이라 세지 않고, S 뒤에 받은 사건은 전부 S를 품어 `edge_straddle`이다. 보고 시각이 증거가 아닌 벤치(16.4의 예외)에서는 사슬의 첫 슬롯을 뺀 모든 슬롯의 사건 기대가 판정 불가가 된다. CSV 변환은 기대를 전부 격자 슬롯으로 내므로 영향이 크다. 거짓 통과는 없으니 정직성 문제는 아니다. 계약 문장과 구현이 서로 반대이므로 무엇이 맞는지 판정이 필요하다.
- 슬롯 줄의 오류를 슬롯 끝까지 미룸. 보고서의 설계 결정이고 `hbs_engine.md` 「구현」 절에만 있다. 슬롯 아래 줄이 오류(가드가 거부한 읽기 포함)여도 step의 남은 동작 줄이 슬롯 끝까지 나간다. 설계 5.5의 「오류는 즉시 멈춘다」와 다르다. 「걷기 6」(판정 줄은 슬롯 끝에 쓴다)으로는 읽을 수 있으나, 안전 크레이트의 동작이니 계약 본문에서 명시로 받아야 한다.
- 접기 규칙 1의 「바로 앞」. F1의 뿌리다. 엔진의 줄 차례(멈춤을 잡아 두는 길)와 함께 정해야 한다.
- 판 6의 `mark` 자리. `Open::position`은 「열린 범위 아래의 아직 들어가지 않은 자손」이면 받는다. 「바로 다음 형제 슬롯 step의 줄」로 좁히지 않는다. `mark`는 판정을 싣지 않고 판 1~5는 그대로라 위험은 낮다. 문서의 문장(「형제 step의 줄」)보다 넓다는 것만 적는다.

## 확인하지 못한 것
- 핵심 gate PASS(350b58e0와 eecd8368 모두). 내가 본 것은 FAIL [tests] 하나이고, 주도 세션의 main 사본 gate 결과는 보지 못했다.
- F1~F4는 실행으로 재현하지 않았다.
- 결과 패널: `hbs_view_results`는 판정 줄의 표지만 보이고 `TestResult::slot_overruns`를 쓰지 않는다. 판정 줄이 없는 슬롯(동작만 있는 슬롯)의 넘김은 패널에 나오지 않는다. `ux.md`의 「결과의 테스트 행」과 J164의 「패널」이 SLOT-G의 몫인지 확인이 필요하다.
- 격자 슬롯의 폴링 `always`·`never`: 첫 표본이 S보다 늦으면(깨움 지터와 step의 첫 줄) `Line`이 `js`부터 첫 요청까지의 거리로 판정 불가(`observation_gap`)를 준다는 것은 코드로만 봤다. 실제 주기에서 얼마나 자주 그런지는 보지 못했다.
- 손 fixture 고침(J189): diff는 흐름 낱말과 `on fail continue` 한 줄에 따른 줄 번호 이동뿐이다. 계약 글(결정 7, 표)에서 줄마다 내가 다시 지은 값과 같다. 엔진 출력을 붙였는지는 흔적으로 가릴 수 없다. 보고는 줄 번호를 손으로 잘못 민 것을 시험이 잡았다고 적었다.
- 가드: 슬롯 아래의 호출(준비의 `subscribe`·`mark`는 `arming_step`, 폴링은 `issue_sample`, 끝 읽기는 `read_call` → `guard::read`)이 모두 기존 길로 가는 것을 코드로 봤다. 정지는 유지(`WaitUntil`) 중에 기존 `run_stop` → `slots::cut`로 곧 끊긴다. 슬롯 때문에 늦어지는 길은 찾지 못했다. 다만 실패한 슬롯 줄이 있는 슬롯은 설계대로 E까지 간다.

REVIEW SLOT-N2 eecd83686fa6f2c116046afecca220c9dd0cd0af verdict=수정 필요

# UXR-RUN2 검토 (별도 검토: 안전 렌즈)
- reviewed_commit: 08b88d216044fdabf8c475b21440ca4b932d0fc4 | base: 88b2455db93d0086ae9a4be41c0d37d60b4c8924 | verdict: PASS

## 수행한 검증
- 읽은 것: `brief.md`(「별도 검토」 문단: 벤치 다시 실행 확인 창이 확인 없이 시작하는 길을 새로 만들지 않는가, AI 조작 응답의 바뀐 낱말이 계약 59의 꼴을 지키는가), `scope.txt`, `report.md`(주도 세션이 줄인 것), `UXR-W/common.md`, `AGENTS.md`, `git diff 88b2455db...08b88d216` 전부(52 파일). 계약 대조: `docs/interfaces/hbs_control_mcp.md` 5절, `fixtures/s10/control/unavailable.operate`, `docs/spec/ux.md` 7절(1201~1205행, 1284행)과 3절 아이콘 표(685행), 요구 문서 ACC-7.33~7.38.
- 안전 렌즈 1(확인 창). `run_confirm.rs`의 새 줄(`rerun_line`, `BenchRunSelection::Tests`, `RERUN_NAMES_SHOWN`)이 `rows_in`의 글만 바꾸는지 봤다. `answer`(꺼진 [시작]은 받지 않음), `refresh`의 `start_reason`(무장 판단 `BenchAction::Keep`), 처음 포커스 [취소], 키 처리(Escape만 답함)는 바뀌지 않았다. `BenchRunSelection`을 읽는 곳은 창의 글뿐이다(`git grep`: 조립의 두 곳은 짓기만 한다). 시작 요청은 그대로 `Launch::answer_bench_rerun`이 `confirming`에 든 `wait.request`(범위 `RunScope::Tests(names)`)로 보내고, 대상·DUT 다시 확인도 그대로다. 창에 보이는 이름은 같은 `rerun.scope`에서 짓는다. 새 시험 `a_rerun_of_the_failed_tests_shows_its_line_and_names_and_still_waits`가 무장 안 된 벤치에서 [시작] 꺼짐, [시작]을 눌러도 답 없음, Escape만 `Cancel`을 본다. 이 꾸러미는 시작 길을 새로 만들지 않는다.
- 안전 렌즈 2(시작 판단의 낱말). `RunStartBlock::Preparing`이 생겼지만 판단의 조건은 그대로다: `start_block_for`(끝나지 않은 실행, 또는 `work.is_some()`)와 `Launch::available`(pending, opening, series, generation, 진행 중 실행)이 막는 경우는 같고 낱말만 갈린다. `RunStartBlock`을 변형별로 갈라 다른 길로 보내는 곳은 없다(`answer_with_paths`, `clause_with_paths`, `engine`은 `Engine`만 따로 다룬다). AI 조작은 `start_available` → `OperationRefusal::RunStart` → `finish_unavailable`로 같은 판단을 쓴다. 실행 전 확인 단계에서 `show`를 다시 부르는 고침은 [시작]·`shell.run.start`를 더 꺼지게 할 뿐이다(셸 명령의 가용성은 패널의 `frame().start`를 읽으므로 `aic_p` 새 시험의 팔레트 부분이 이 고침을 잡는다).
- 계약 59의 꼴. 손 줄 `r-start-preparing`은 계약 fixture의 `unavailable` 답과 같은 꼴이다: `{"outcome":"unavailable","card":N,"reason":{"en":…,"ko":…}}`를 MCP `content` 글로 싣고 `isError:true`. 호출 줄 `c-start-preparing`은 `the_renumbered_lines_are_the_references`가 `unavailable.operate`의 첫 호출과 같음을 본다. 이유 글은 자유 글이고 계약 5절은 `다른 실행이 진행 중임`을 "같은 것"의 보기로만 든다. 카드는 허용을 묻지 않고 끝난다(결과가 `Unavailable`). 엔진 기록이 늘지 않음도 본다.
- `unavailable.operate`를 바꾸지 않은 것: 그 장면(`aic_p::paths`)은 `held-run.script`로 실제 실행 중이라 `다른 실행이 진행 중임`이 맞다. 보고의 판단을 확인했다.
- 그 밖의 diff(문서 묶음, 판정 뜻, 기대·관측, 좁은 이력 행, 표지 툴팁, 검증 수준 툴팁)는 계층, 삼킨 오류, render 안의 일, 정직성 낱말, private 값을 중심으로 읽었다. 시험 밖의 `unwrap`·`expect`·`allow`·`ignore`는 없다. 새 `let _ = this.show(..)`는 같은 파일의 기존 꼴과 같다.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조
1. D·G의 ACC 항목: ACC-7.38(도구 줄에 수와 팩 상태 없음, 문서 묶음에 같은 이유·팩 상태)은 `uxr_run::run2::the_toolbars_facts_stand_in_the_status_bars_document_group`, `fx_ui1b::chrome`의 두 시험, `hbs_view_source` `part2/strip.rs`의 다시 쓴 J86·J88 시험. ACC-7.36(기대·관측, `사라짐` 줄, 좁은 이력 행)은 `hbs_view_results` `tests/results/uxr_run2.rs`의 네 시험. ACC-7.33의 `낡음` 아이콘은 `assembly_marks` 단위 시험. 줄인 보고에는 ACC 항목별 대응표가 없다. 위 대응은 검토자가 시험 이름과 주석으로 맞춘 것이다.
2. 정직성: 옮긴 사실이 상태 표시줄에 그대로 있음(위 run2 시험, 층의 이유와 중단점 알림 포함), 판정 뜻의 두 언어 짝(`the_meanings_of_the_verdict_words_are_the_glossarys_in_both_languages`, 용어집을 읽어 견줌). 충족.
3. 안전: 확인 창의 새 줄이 시작하지 않음(`run_confirm.rs` 시험), 준비 중 낱말이 패널·팔레트(`hbstudio.debug.start`, `shell.run.start`)·AI 조작 응답에서 같음(`aic_p::runs::a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent`). 충족.
4. ADR 0070 글 규칙: 새 글은 `lang.label`·`ui_format!`·`UiPhrase`의 두 언어 짝이다. 새 시험의 주석마다 "Catches …"로 잡을 변이를 적었다. gate 통과는 보고를 따른다.
5. 핵심 gate PASS: 보고를 따른다(범위 파일 사본 건은 주도 세션이 적었다).

## 결함
F1 [경미] `crates/hbstudio/src/assembly_keys.rs` 1153~1176행(실패한 것만 다시 실행의 벤치 확인 창 요청 짓기). 수용 기준 4(시험이 동작을 잡음).
   실패 방식: 조립이 `BenchRerun::tests_line`과 `RunScope::Tests`를 창의 `BenchRunRequest`로 옮기는 자리를 지나는 시험이 없다. 여기서 `rerun_line: None`으로 바꾸거나 `Tests`를 예전처럼 이름을 이은 `Test` 하나로 되돌려도, 벤치 실행의 실패한 것만 다시 실행이 연 창은 「다시 돌릴 테스트」 줄이나 이름 목록 없이 뜬다. 이 꾸러미의 어느 시험도 실패하지 않는다. `run_confirm.rs` 시험은 손으로 지은 요청을, `key_g1` 시험은 패널의 사건(`BenchRerun`)까지만 보고, 조립 시험 `key_g1/rerun.rs`는 [마지막 실행 다시]의 창만 본다. 기대: 조립을 거친 그 창이 그 줄과 이름을 보이는 것이 시험으로 잡힌다.

F2 [경미] `crates/hbs_ui/src/editor/mod.rs`의 `hover_run_mark`와 `element.rs`의 `run_mark_tip`(`test` 줄 표지의 툴팁). 정직성(2절 6·7: 꺼진 이유를 그대로 보임).
   실패 방식: 표지의 툴팁 글은 포인터가 그 표지에 처음 올라올 때 한 번만 묻고, 같은 행에 있는 동안 다시 묻지 않는다. 포인터를 `test` 줄 표지에 둔 채 다른 입구(키, 패널)로 실행을 시작하면 툴팁은 계속 `실행`이라고 말한다. 그 표지를 누르면 `쓸 수 없음(다른 실행이 진행 중임)`으로 거절된다. 반대로 꺼져 있던 이유가 풀려도 툴팁은 옛 이유를 보인다. 기대: 툴팁이 보이는 동안의 판단과 같은 낱말이 보인다(표지 메뉴가 열 때 판단하듯).

## 계약의 문제
- `docs/spec/ux.md` 1200행 근처(실행 전 확인 동안 시작 입구의 이유)와 `docs/interfaces/hbs_control_mcp.md` 5절 「사람과 같은 때」는 아직 `다른 실행이 진행 중임`만 든다. 보기로 든 것이라 어긋남은 아니다. 「문서에 고칠 것」에 이미 있다.
- `ux.md` 3절 아이콘 표(685행)는 탐색 판정의 `찾는 중`을 `Search`로 정한다. 코드의 그 상태는 글이 `쓸 수 없음(찾는 중)`이고, 아이콘은 이 꾸러미부터 `Warning`이다(글과는 맞고 표와는 다르다. 전에는 판정의 아이콘이었다). 표와 글 중 어느 쪽이 맞는지 주도 세션이 정한다.
- ACC-7.36의 좁은 이력 행: 보고의 남은 것대로, 기본 이력 열(330 DIP)에서 판정 칩이 서면 DUT 이름이 가려진다(툴팁에는 있다). 날짜·시각·원천 낱말은 잘리지 않으므로 ACC 문구에는 맞지만, `ux.md` 7의 「이름부터 줄이기」 뜻과는 거리가 있다. 소유자 확인 항목(ACC-7.39)으로 넘어간다.
- 벤치 다시 실행 확인 창이 이름을 20개까지 한 줄씩 보이는 것(`RERUN_NAMES_SHOWN`)은 구현의 선택이다. 계약에는 상한이 없다. 상자는 `overlay_layer`의 `max_h_full`이고 스크롤이 없다. 아래 「확인하지 못한 것」을 보라.

## 확인하지 못한 것
- cargo, gate, 시험 실행(지시에 따라 돌리지 않음). gate PASS는 보고를 따랐다.
- 이름 20개와 `외 {n}개`가 든 확인 창의 실제 높이. 작은 창에서 [시작]·[취소] 단추가 상자나 창 밖으로 밀리는지는 창 없는 시험으로도 그림으로도 보지 않았다(보고: GUI 그림 없음). 밀리더라도 시작하는 길은 생기지 않는다. [시작]은 누를 수 없게 될 뿐이고 Escape는 [취소]다.
- 표지 위에 놓인 툴팁 자리(`editor-run-marker-tip`, 히트박스가 있는 div)가 표지 누르기를 가리지 않는지. gpui의 기본 히트박스는 아래를 막지 않고, 표지를 누르는 기존 시험이 gate에서 통과했다는 것으로 미뤄 보았을 뿐이다.
- 줄인 보고에 없는 「새 시험마다 잡을 변이」의 항목별 표. 시험 주석으로 대신 확인했다.

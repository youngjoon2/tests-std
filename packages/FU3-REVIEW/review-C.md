# FU3-REVIEW 검토 (렌즈 C: 시험의 질과 도구)
- reviewed_commit: baf777ae1c651f362e49959613a56c718b08ebd2 | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

> 주도 세션이 옮김: 검토 에이전트의 마지막 메시지 본문이다.

## 수행한 검증
- worktree `g2`에서 읽기만 했다. 파일, cargo, gate, `test-gate`, 시험은 건드리지 않았다. git은 diff, show, grep, log만 썼다.
- 직접 끝까지 읽은 것:
  - `tools/gate.ps1`, `tools/test-gate.ps1`, `tools/third-party.ps1`(새 파일), `tools/policy/layers.json`, `tools/README.md`
  - `ops/build-app.ps1`, `ops/build-app.cmd`
  - `hbs_testkit`의 `turns.rs`, `supervisor.rs`, `t32_standin.rs`, `tests/cases/supervise.rs`
  - FU3-CONF가 바꾼 시험 진입점
- 바이트도 확인했다.
  - `.ps1` 다섯 개와 `layers.json`: LF만, ASCII만.
  - `ops/build-app.cmd`: ASCII, 줄 211개가 모두 CRLF.
  - 새 PowerShell 줄에 5.1에 없는 문법(`&&`, `||`, `??`, `?.`, `::new`)이 없다.
- 바뀐 Rust 시험은 하위 검토 셋에게 같은 지침으로 나눠 읽혔다(AGENTS 9·12절, TS 규칙). 범위는 hbs_cli·link·engine_client 쪽, 순수·모델·조립 쪽, 키트·셸·뷰 쪽이다. 각 시험에 대해 잡는 변이를 하나씩 이름 붙이게 했다.
  - 결함으로 올린 것 가운데 C-F1, F2, F5, F6, F7, F9, F10, F11, F12, F14, F19, F26은 내가 baf777ae 코드에서 다시 확인했다.
  - 나머지는 하위 검토가 코드를 읽고 짚은 것이다.
- 꾸러미 보고와 판정은 주장을 알기 위해 읽었다: BB2-FIX-FN, FU3-UI, FU3-TOOL, FU3-LIC, FU3-CONF, FU3-ENG `fix.md`, FR `judgment.md` J73~J83.
- FU3-CONF의 차이(`76d88d55..baf777ae`)는 시험, `hbs_testkit`, 계약 문서뿐이다. 제품 코드는 없다.
- 규칙이 약해졌는지:
  - 정책 파일에서 바뀐 것은 `layers.json`의 `appFolder`에 항목을 더한 것뿐이다.
  - `gate.ps1`의 기존 함수에서 바뀐 것은 `$script:Ordinal`을 지역 값으로 바꾼 것뿐이다(동작이 같다).
  - `tools/lib/`는 바뀌지 않았다.
  - 약해진 검사는 찾지 못했다.

## 수용 기준 대조
- **FU3-TOOL 1·2: 충족.**
  - `build-app-{ps1,cmd}-lays-out-what-the-code-finds`가 꾸린 `notices\`의 목록과 SHA-256을 정책 항목과 저장소 바이트에 견준다. `Get-Listing`이 파일마다 SHA-256을 낸다.
  - `build-app-both-shells-lay-out-the-same-files`가 두 셸이 같은 배치를 내는지 본다.
  - 고지문을 뺀 경우와 자산을 더한 경우의 고정 사례가 있다: `app-folder-notice-*`, `app-folder-asset-*`.
- **FU3-LIC 1·2: 함수 수준에서 충족.**
  - 사례: `third-party-repository-holds-what-the-script-writes`, `-list-*`, `-text-*`, `-lock-*`, `-declaration-*`.
  - 결함: gate 본체가 그 함수들을 부르는 배선은 어떤 자체 시험도 지나지 않는다(C-F3).
- **FU3-LIC 3: 쓰는 함수만 시험된다.**
  - `third-party-writer-writes-what-the-check-accepts`가 두 번째 실행에 쓰는 것이 없음을 본다.
  - 스크립트 본체는 인자 거부만 시험된다(C-F4).
- **FU3-CONF 1·2: 시험 쪽은 결정적이다.**
  - `turns`·`supervisor` 시험은 변이 「혼자 차례가 공유 곁에서 잡힘」, 「차례 없음」, 「`supervise`가 혼자 차례를 받음」을 결정적으로 잡는다.
    - 그 변이에서는 기다림 목록에 넣고 빼는 일이 잠금 한 번 안에서 일어나서, `seen_waiting`이 끝내 보지 못한다.
  - 다만 판정은 여전히 제품의 벽시계 기한(5 s와 4 s)이 정한다. 남는 부하는 다른 worktree의 gate와 빌드(자리 둘), 같은 실행 파일 안의 감독되지 않은 시험이다. J78·J83이 받아들인 알려진 한계다.
  - 감독기 밖에서 시뮬레이터를 띄우는 시험이 하나 있어서, 혼자 차례도 이 시험을 비키게 하지 못한다(C-F1).
- **FU3-UI U4(감독기 아래의 막히는 읽기): 충족.** `hbs_assist/tests/operate.rs`의 넷과 `hbs_runs` `fx_ask3`가 감독기 아래에 있고, 시험 자신의 시계 기한이 없다.
- **FU3-ENG F3(제때 보내는 심장박동): 대부분 고쳐졌다.**
  - 고친 곳: `control`, `fx_*`, `bench_run::interactive`, `gate/*`, engine_client `real`의 둘.
  - 같은 꼴이 셋 남았다(C-F5, C-F6, C-F7).

## 결함

C-F1 [주요] `crates/hbs_cli/tests/stage_options/mod.rs:234-266` (`image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it`에 더한 블록). TS-11: 자식 프로세스의 답을 기다리는 시험은 한도 있는 감독기 아래에서 돈다.
   실패 방식:
   - 이 파일에는 `supervise` 호출이 하나도 없다.
   - 새 블록은 `hbs-sim.exe`를 설치 폴더에 복사한 뒤, 시험 프로세스 안에서 `run(...)`을 불러 `ExitCode::Clean`을 기다린다. `run`은 그 시뮬레이터를 띄우고 답을 기다린다.
   - 시뮬레이터가 답하지 않으면 감독기의 사례 한도와 「무엇을 기다렸는가」가 없다. 이 시험은 FU3-CONF의 혼자 차례 곁에서도 돈다.
   - 기대: 감독된 작업자 안에서 돌고, 답이 없으면 한도 안에 실패한다.
   - 같은 무리의 감독되지 않은 실행 시험은 일부러 `hbs-sim.exe`를 두지 않아 띄우기 전에 거부된다. 이 블록은 그 관례도 깬다.

C-F2 [주요] `crates/hbs_view_dut/tests/fields/layout.rs:131-200` (`a_long_profile_key_is_drawn_whole_and_short_keys_keep_the_mocks_column`). TS-1, AGENTS 12절.
   실패 방식:
   - 시험은 `rows.widest_key(...)`를 스스로 부르고, 그 값을 `panel.replace_rows(rows, key, cx)`에 직접 넣는다(167-168행).
   - 제품이 폭을 재서 넘기는 길을 지나지 않는다. 그 길은 `refresh_rows`의 배경 일(`src/lib.rs:290`)과, 언어나 배율이 바뀌면 다시 재는 관찰자(`src/lib.rs:189-202`)다.
   - `lib.rs:290`의 `let key = rows.widest_key(...)`를 `gpui::px(0.)`로 바꾸거나 관찰자의 `refresh_rows`를 지워도 이 크레이트의 시험은 모두 통과한다. `replace_rows`와 `widest_key`를 부르는 시험은 이 파일뿐이다.
   - 그러면 실제 폼에서 긴 키(`role.probe.flash_region…`)가 다시 130 DIP에서 잘린다. 고친 결함(소유자 확인 3)이 돌아온다.
   - 기대: 제품의 경로로 행이 들어온 뒤, 그리고 언어나 배율을 바꾼 뒤에 키 칸이 긴 키를 담는지 본다.

C-F3 [경미] `tools/gate.ps1:2633-2643` (layers 단계의 third-party 갈래). FU3-LIC L2 「어긋나면 gate가 실패한다. 자체 시험에 그 사례가 있다」, AGENTS 9절의 시험의 질.
   실패 방식:
   - third-party 사례는 모두 함수를 직접 부른다.
   - gate 사례 `app-folder-in-the-core-gate`는 배치에 문제가 있는 fixture라서, 「검사하지 않음」 문장에서 멈춘다.
   - 그래서 2636-2641행(`cargo tree` 호출, `$metadata.packages`와 `$files`를 넘김, `$errors += … "third-party: $_"`)을 지나는 자체 시험이 없다.
   - 예: 2641행을 지우면 목록이 어긋나도 gate는 PASS이고, `test-gate`도 PASS다. 저장소의 실제 gate도 어긋남이 없으면 PASS라서 증인이 되지 못한다.
   - `[gate] Third-party licenses:` 줄이나 `third-party:` 오류를 보는 사례도 없다.

C-F4 [경미] `tools/third-party.ps1:110-170` (스크립트 본체). 머리 주석의 약속 「A problem stops it before it writes」, 「third-party\ is not touched before every step has succeeded」.
   실패 방식:
   - 스크립트를 돌리는 자체 시험은 `third-party-script-takes-no-argument` 하나다.
   - 154행의 `if ($problems.Count -gt 0) { … throw }`를 지워도 `test-gate`는 PASS다. 그러면 문제가 있는 채로 폴더를 다시 쓴다.
   - 같은 식으로 `--all-features` metadata에서 루트와 구성원을 고르는 것, 배치에 문제가 있을 때 멈추는 것도 시험이 지나지 않는다.
   - 보고의 두 번 실행 확인은 손으로 한 것이다.

C-F5 [경미] `crates/hbs_cli/tests/control/mod.rs:194` (`let keeps = !immediate && !heartbeat;`, 시험 `a_missing_heartbeat_safes_with_its_own_recorded_reason`). TS-14: 사건의 순서로 단언하고 걸린 시간으로 단언하지 않는다. FU3-ENG F3.
   실패 방식:
   - heartbeat 사례는 `run.start`를 보낸 뒤 심장박동을 하나도 보내지 않는다.
   - 엔진은 start부터 3 s 임대를 잰다. start부터 시뮬레이터의 준비 줄(`EXAMPLE_CONTROL_READY`)까지가 부하로 3 s를 넘으면, 그 위치 전에 실행이 끊긴다.
   - 그러면 "no ready line"이 나거나 기대한 일지와 달라 실패한다.
   - 기대: 같은 꼴인 `gate/rehearsal`과 `debug_faults`의 heartbeat 사례처럼, 위치까지는 임대를 지키고 그 뒤에 끊는다. 지금 그 판정을 정하는 것은 넉넉한 기한이 아니라 제품의 3 s다.

C-F6 [경미] `crates/hbs_engine_client/tests/real/mod.rs:318` (`begin_cycle_debug`의 `block_on(client.start_debug(start))`). FU3-ENG F3 「답을 기다리는 동안에도 심장박동이 제때 간다」.
   실패 방식:
   - 이 도우미를 쓰는 세 시험은 DebugStart의 답(Started)을 심장박동 없이 기다린다. `EngineControl`은 심장박동을 스스로 보내지 않는다.
     - `real_debug_breaks_before_the_group_steps_inside_and_stops_with_channel_evidence`
     - `real_debug_eof_while_held_records_loss_and_end_state_before_process_exit`
     - `the_fault_simulator_counts_the_second_real_on_after_a_debug_resume`
   - 이어지는 `Lease::new()`는 첫 심장박동을 500 ms 뒤에 보낸다. 답까지의 시간에 그 500 ms를 더한 것이 부하로 3 s를 넘으면 `heartbeat_expired`로 끊긴다.
   - 그러면 `eof`와 끝 코드 2를 단언하는 시험이 실패하고, 나머지는 중단점에 닿지 못한다.
   - 기대: 같은 파일의 다른 둘처럼 `lease.answered`로 기다린다.

C-F7 [경미] `crates/hbs_cli/tests/control/mod.rs:419` (`an_unread_control_pipe_cannot_block_the_run_safety_worker`, 이번 범위에서 판정 줄 외에는 그대로). FU3-ENG F3 「같은 꼴을 찾아 이름을 적고 고친다」, TS-14.
   실패 방식:
   - `run_unread_stdout`은 입력을 연 채 두고 심장박동을 보내지 않는다.
   - 3 s 임대 안에 출력 큐가 차서 `output_failed`가 먼저 나야만 기록 단언이 통과한다.
   - 64 × 200 KB 입력의 처리가 부하로 늦으면 `heartbeat_expired`가 먼저 기록되어 실패한다.
   - BB2-FIX-FN 보고의 첫 핵심 gate가 이 시험에서 떨어졌다(「예상한 출력 실패 사건을 기록에서 찾지 못해」). FU3-ENG의 같은 꼴 목록에는 없다.

C-F8 [경미] `crates/hbs_cli/tests/bench_run/interactive.rs:194` (`Client::journal_line`의 `until = now + support::LIMITS.case`. `fx_bench.rs`의 `reached`도 쓴다). TS-11 「무엇을 기다렸는지 보인다」.
   실패 방식:
   - 도우미의 한도는 감독기의 사례 한도와 같은 120 s인데, 그보다 늦게 재기 시작한다. 그래서 일지 줄이 끝내 오지 않으면 언제나 감독기의 사례 한도가 먼저 끝난다.
   - 일지 경로와 기다린 줄을 이름 붙인 panic은 나오지 않는다.
   - 바꾸기 전의 `wait_for_journal_line(…, 8 s).unwrap()`은 그것을 이름 붙여 실패했다.

C-F9 [경미] `crates/hbs_cli/src/engine_control.rs:1476` (`ending_tests::an_internal_failure_ends_by_the_same_judgment_and_4_comes_first`). TS-1. 이 시험은 FU3-ENG F2의 근거로 댄 것이다.
   실패 방식:
   - 시험은 `Ending`을 직접 계산하고 `serve`를 지나지 않는다.
   - 725행 `ending.failed(error.exit_code())`를 지우면 내부 실패가 0(닫힘)으로 끝나는데, 모든 시험이 통과한다. 기대는 2이고, 끊긴 실행이 4면 4다.
   - 887행 `ending.mismatched()`도 같다. 프로토콜 불일치로 끝나는 프로세스 시험이 없다.

C-F10 [경미] `crates/hbs_cli/src/packs/command_test.rs:506` (`the_reasons_of_a_failed_vector_have_both_languages_and_no_debug_form`). TS-1.
   실패 방식:
   - 시험은 `hbs_link`의 `CompletionError::words`만 부른다. 문서 주석은 「the reasons this host words itself」를 본다고 한다.
   - 478-485행을 base 꼴(`format!("command completion: {e:?}")`)로 되돌려도 모든 시험이 통과한다. "command completion"이나 "명령의 끝"을 보는 시험이 저장소에 없다.

C-F11 [경미] `crates/hbs_plan/tests/scenario_csv/mod.rs:578-581`, `:612-615` (`the_csv_table_gives_each_row_its_cells_and_its_source_lines`). TS-1, TS-5. 주석의 주장 「Catches … a table whose text differs from the conversion」.
   실패 방식:
   - `convert(.., Format::Hbt, ..)`는 이제 `Format::csv_table(..).map(|t| t.text())`다(`src/scenario_csv/mod.rs:182`).
   - 그래서 `convert == table.text()`와 두 거부의 같음은 코드 출력을 자기 자신과 견준다. `csv_table`을 어떻게 바꿔도 이 두 단언은 실패하지 않는다.
   - 시험의 나머지(손 CSV, 행, 칸, 원문 줄)는 유효하다.

C-F12 [경미] `crates/hbs_view_packs/src/manager/tests.rs:777` (`each_off_permission_button_says_its_own_reason`). 주석이 주장하는 「같은 이유면 한 줄」(`ux.md` 3절 「같은 이유는 한 번 표시한다」)을 관찰하지 않는다.
   실패 방식:
   - `debug_bounds("text:…")`는 같은 글의 요소가 둘이어도 Some이다.
   - `manager.rs:883-886`의 중복 거르기(`i == 2 || self.reasons[i - 1] != reason`)를 늘 참으로 바꿔, 같은 이유를 두 줄로 그려도 통과한다.

C-F13 [경미] `crates/hbs_view_explorer/tests/surface/source.rs:275` (`arbitrary_file_notes_do_not_choose_their_own_style`). TS-1.
   실패 방식:
   - 도우미가 지은 `detail_style: Note`를 그대로 돌려받는지만 본다.
   - 이 범위에서 `script_rows`로 옮긴 고르기는 시험이 없다. explorer 시험에 Count나 Accent를 보는 곳이 없다.
     - `src/rows.rs:243`: 구역 행은 Count
     - `src/rows.rs:277`: 시험 수 행은 Count
     - `src/rows.rs:334`: 고른 장치는 Accent
   - 예: 334행을 `Note`로 바꿔도 통과한다.

C-F14 [경미] `crates/hbs_view_results/tests/results/presentation.rs:200` (`a_record_page_formats_only_its_own_verdicts`). TS-1. `src/record.rs:504`의 주석이 「페이지 경계를 넘는 반복 step」을 말한다.
   실패 방식:
   - fixture `result_suite()`에서는 앞 페이지와 같은 `StepRef`가 없다. 그래서 `src/record.rs:514-519`의 건너뛰기 셈(`matches.skip`)은 늘 0이다.
   - 그 루프를 지워도 통과한다.
   - 기대값 `all`은 같은 함수 `evidence_page`를 전체 범위로 부른 결과다.

C-F15 [경미] `crates/hbs_ui/src/tree.rs:1603-1609` (`ordinary_rows_are_the_height_their_source_declares`의 주석). 주석은 「a list or a font change that falls back to the tree row height」도 잡는다고 한다.
   실패 방식:
   - 행이 셋이라 모두 그려지고 측정된다.
   - 472행(모양 관찰자)과 644행의 `reset_with_uniform_height` 값은 측정 전 크기 힌트일 뿐이다. 둘을 `tree_row_height()`로 되돌려도 통과한다.
   - 실제로 잡는 것은 978행(그릴 때의 행 높이) 하나다.

C-F16 [경미] `crates/hbs_shell/src/shell_tests.rs:287-288`. 주석 「without activating a toolbar command」를 단언하지 않는다.
   실패 방식: 막대 트랙의 클릭이 아래의 첫 동작 단추에도 닿아, 스크롤과 명령이 함께 일어나도 통과한다.

C-F17 [경미] `crates/hbs_view_conversation/src/lib.rs:334-337` (언어나 배율이 바뀌면 `prepare_chip_strip`). BB2-FIX-UI F13 「첨부나 언어·배율이 바뀔 때 준비한다」의 뒤 절반에 시험이 없다.
   실패 방식:
   - 새 시험 `attachment_overflow_paints_a_horizontal_thumb_and_only_the_visible_chips`(`src/tests.rs:1014`)는 첨부가 바뀌는 경우만 본다.
   - 관찰자의 `this.prepare_chip_strip(cx)`를 지워도 모두 통과한다.
   - 그러면 언어를 바꿔도 칩 낱말(`파일 전체`, `기준 판`)이 이전 언어로 남는다. 배율을 키우면 칩이 옛 폭으로 잘린다.

C-F18 [경미] `crates/hbs_workspace/tests/documents/open.rs:64` (`selected_document_reads_the_handle_after_the_link_changes`). TS-1. J69·J72: 확인한 최종 위치에 묶인다.
   실패 방식:
   - 시험은 문서 글만 본다.
   - `src/documents.rs:308`의 해석을 링크 이름의 재해석(`disk::resolve(&path)`)으로 바꾸고 읽기는 `held.reader()`로 두면, 문서는 다른 위치에 묶이지만 글은 "first fixture"라서 통과한다.
   - 기대: 문서의 위치가 `selected.path()`인지 본다.

C-F19 [경미, 사생활에 닿음] `crates/hbstudio/src/assembly_operate_check.rs:88` (`LayerReason::DutProfileNotLoaded` 등의 경로를 「Profile input/프로필 입력」 역할로 바꾸는 갈래). J68이 요구한 시험 「앱이 지은 진단 글에 프로젝트 밖 절대 경로가 없다」가 이 갈래에 닿지 않는다.
   실패 방식:
   - 새 시험 둘(466행, 526행)은 `ProjectFile` 사유만 본다. hbstudio 시험에 "Profile input", "프로필 입력", `DutProfileNotLoaded`가 없다.
   - 이 갈래를 `p.display()`로 바꿔, 프로필 진단의 `not_run`에 프로필 절대 경로가 실려도 아무 시험도 실패하지 않는다.

C-F20 [경미] `crates/hbs_wire/src/operate/facts.rs:1016` (`len == 0 && offset < total`이면 `Unencodable`). BB2-FN F3 고침의 일부에 시험이 없다.
   실패 방식: 이 줄을 지우면 `records: []`, `offset: 2`, `total: 4`일 때 `"records":[],"next_offset":2`(제자리 반복)가 나가는데, 그래도 wire 시험이 통과한다.

C-F21 [경미] 새 경로 거부 갈래에 시험이 없다. TS-1.
   - 위치:
     - 상위 폴더가 없는 승인 조작: `crates/hbstudio/src/assembly_operate_paths.rs:47`, `assembly_operate.rs:472-480`
     - `create_selected`의 `!held.parent_exists()`: `crates/hbs_workspace/src/documents.rs:613`
     - `held.path() != path` 거부: `documents.rs:518`
     - `hbs_files`의 `read_leaf`가 링크를 따라가지 않고 여는 것(`FILE_FLAG_OPEN_REPARSE_POINT`): `src/save.rs:475-481`
     - `HeldPath::open`의 부모 사슬·최종 이름 재확인: `src/held_path.rs:99-113`
   - 실패 방식:
     - 앞의 세 갈래는 지워도 실패하는 시험을 찾지 못했다.
     - `hbs_files`의 둘은 크레이트 안의 시험이 없고, 끝에서 끝 시험 `aic_f::same::linked_document_operations_use_the_same_editor`로만 지나간다.

C-F22 [경미] `crates/hbs_plan/src/fixtures/csv.rs:122`. TS-5 「fixture는 손으로 만든다(빌더로 만들고 상류 로직을 부르지 않는다)」.
   실패 방식:
   - 공개 fixture가 레지스트리를 `Registry::build`(hbs_catalog의 타입 트리 해석과 CSV 지도 조립)로 짓는다.
   - 해석 규칙이 바뀌면 fixture가 따라 바뀐다.
   - 나머지 값(TreeBuilder, 손 파일, 손 `CsvCommand`, 가짜 digest)은 손으로 만들었고, 계획/CSV 변환 코드는 부르지 않는다.

C-F23 [경미] `crates/hbs_driver_std/src/load.rs:414` (`listed_files_and_syntax_faults_are_said_in_words`). TS-5.
   실패 방식:
   - `PartProblem::NotToml`의 `range`와 `detail`을 `hbs_files::parse_toml(b"id = ")`의 출력에서 가져오고, 기대 글도 그 출력으로 짓는다.
   - 파서가 빈 `detail`을 내도 시험은 통과한다.
   - 파서가 범위 없이 답하면 대상 코드와 상관없는 `at.unwrap()`에서 panic한다.

C-F24 [경미] `crates/hbs_view_source/tests/part2/csv_grid.rs:46, 105, 237, 274`(입력), `:119-120`(기대값). TS-5.
   실패 방식:
   - 뷰 시험의 입력 표와 거부 목록을 제품 변환기 `Format::csv_table`로 짓는다.
   - 119-120행은 기대 글을 뷰가 부르는 바로 그 함수(`error.reason.label(language)`, `error.detail_in(language)`)로 계산한다. 그 루프는 「뷰가 그 함수를 부르지 않음」만 잡는다.
   - 실제 기대는 손으로 쓴 단언이 진다(64-81, 138-158, 287-294행).

C-F25 [경미, 전부터 있던 설정] `crates/hbstudio/Cargo.toml`의 `[[example]] uix_scenes`에 `test = true`가 없다. 대상 시험은 이번 범위에서 바뀐 `examples/uix/scenes.rs:495`의 `capture_matrix_has_96_default_and_72_zoomed_files`다.
   실패 방식:
   - gate의 `cargo test`(`tools/gate.ps1:2764`)는 이 예제의 시험을 돌리지 않는다.
   - 장면 행렬(기본 96, 확대 72)이 깨져도 gate는 PASS다. 보고도 손으로 따로 돌렸다고 적었다.

## 계약의 문제
- FU3-CONF 뒤에도 제품 드라이버 적합성 시험 열다섯의 판정은 제품의 벽시계 기한(5 s와 4 s)이 정한다.
  - `supervise_alone`은 같은 시험 실행 파일 안의 다른 감독된 시험만 비킨다.
  - 다른 worktree의 gate와 빌드(빌드 자리 둘), 같은 실행 파일 안의 감독되지 않은 시험(C-F1 포함)은 막지 않는다.
  - J78·J83이 알려진 한계로 받아들였고 `hbs_testkit.md` 18절에 적혀 있다.
  - AGENTS 12절·TS-13의 「시간 논리는 주입한 시계로」와는 남은 긴장이다. 렌즈 C에서 새로 정할 일은 아니다.
- 심장박동 임대 3 s를 지키는 것 자체도 실시간이다.
  - 엔진은 루프 머리(`engine_control.rs:750` 근처)에서, 큐에 든 입력을 읽기 전에 만료를 판정한다.
  - 그래서 엔진 스레드가 3 s 넘게 굶으면, 시험이 제때 보낸 심장박동이 있어도 만료로 끝날 수 있다.
  - 제품의 동작이다. 실제로 일어나는지는 확인하지 않았다.

## 확인하지 못한 것
- cargo, gate, `tools\test-gate.ps1`, 시험을 하나도 돌리지 않았다(지시대로).
  - 위의 변이가 실제로 시험을 실패시키는지, 또는 통과시키는지는 코드를 읽고 추론한 것이다.
  - C-F5, F6, F7의 경합이 실제로 일어나는지도 관찰하지 않았다. F7만 보고에 실패 기록이 있다.
- 하위 검토가 읽은 Rust 시험(위 「수행한 검증」의 범위) 가운데 C-F13, F15, F16, F17, F18, F20~F24는 내가 다시 확인하지 않았다.
- `turns.rs`의 `an_alone_turn_waits_for_the_shared_turns_and_holds_back_the_shared_turns_asked_meanwhile`는 주석이 셋째로 든 변이 「혼자 차례를 쥔 동안 공유 차례가 잡힘」을 스레드 순서에 따라서만 잡는다.
  - 같은 변이를 `supervisor::tests::the_alone_and_the_shared_cases_take_their_turns_of_the_test_process`가 결정적으로 잡는다. 그래서 결함으로 올리지 않았다.
- 대역 DLL의 차례 고침(`t32_standin.rs`, 선택을 읽은 뒤 일지를 씀)에는 결정적 시험이 없다. 보고가 이를 인정하고, `dll_fault` 시험이 결정적이 된 것을 근거로 든다. 확인하지 못했다.
- 링크를 만드는 새 시험 넷(`open.rs`, `assembly_operate_paths.rs`, `assembly_commands.rs`, `aic_f/same.rs`)은 Windows의 링크 만들기 권한이 필요하다.
  - 권한이 없는 PC에서는 실패한다(통과하지는 않는다). `docs/process/setup.md`에 적혀 있는지는 보지 않았다.
- `aic_a`의 새 기하 단언이 시험 창 폭에서 긴 이름의 줄임 변이를 실제로 잡는지 확인하지 못했다.
- `hbs_ui` 먹 시험(`label_text.rs:568`)은 네이티브 글꼴 시스템을 쓴다. 결과가 OS의 글꼴 대체에 기대는지 확인하지 못했다.
- uix 장면 그림의 결정성(같은 SHA-256)은 보고의 주장이다. 그림을 찍거나 견주지 않았다.
- third-party 검사의 실제 출력(패키지 263개, 본문 161개)은 다시 만들지 않았다. 함수의 논리와 자체 시험의 단언만 읽었다.
- 렌즈 밖: 하위 검토가 `hbs_files/src/save.rs:522`에서 공개 `save_selected(.., SaveBaseline::Replace)`가 있는 파일을 받으면 닿는 `unreachable!`을 보았다. 지금 호출자는 Replace를 넘기지 않는다. 차단급이 아니라 적지 않고, 렌즈 A의 몫으로 둔다.

REVIEW FU3-REVIEW-C baf777ae1c651f362e49959613a56c718b08ebd2 verdict=수정 필요

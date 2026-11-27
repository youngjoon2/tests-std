# BB-FG 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 17 | package: BB-FG | status: done
- branch: pkg/BB-FG | commit: 13bbb096a31f6db2f1abb8481ea348d846891234 | gate: PASS

## 변경 요약

- **BB-X-4 고침.** 통전 기록부의 읽기마다 시작할 때 Station에서 번호를 받는다(`Station::begin_ledger_read(cx) -> Option<LedgerTicket>`). 읽은 것은 그 번호로 준다(`note_ledger_read(ticket, reading, cx) -> bool`). Station은 그 읽기보다 늦게 시작한 읽기를 이미 받았으면 받지 않는다(`false`, 사건 없음). 그래서 `BenchSnapshot::ledger`는 받은 읽기 가운데 가장 늦게 시작한 읽기다. 끝나는 차례와 실패에 상관없다. 기다릴 것 없이 곧바로 끝나는 읽기(저장소 위치 자체가 오류)는 지금의 `note_ledger`이고, 그때까지 시작한 모든 읽기보다 늦은 읽기로 센다. 조립(`assembly_bench.rs`)과 벤치 패널(`hbs_view_bench`)이 둘 다 번호를 받는다. 패널은 읽기가 끝나면 자기 읽기가 아니라 Station의 마지막 읽기로 행·줄·[안전 상태로]를 그린다. 조립은 Station이 받지 않은 읽기로는 아무것도 말하지 않는다. 다만 시작의 읽기는 그 마지막 읽기로 시작 알림을 한 번 말하고, 물음은 지금처럼 띄운다. 시험: `hbs_station`의 `tests/bench/ledger_order.rs` 둘, `hbs_view_bench`의 `tests/panel/bb_fg.rs` 둘, `hbstudio`의 `tests/bb_fg/ledger.rs` 둘.
- **BB-X-5 고침.** 예제와 새 프로젝트의 만들기가 같은 새 모듈 `hbs_workspace/src/made.rs`를 쓴다. 만든 파일은 만들기가 끝날 때까지 열어 두고 읽기만 나눈다(`create_new`, 접근 `GENERIC_WRITE|DELETE`, 공유 `FILE_SHARE_READ`). 그동안 다른 작성자는 그 파일을 쓰거나, 이름을 바꾸거나, 다른 파일로 바꾸거나, 지울 수 없다. 되돌리기는 이름으로 지우지 않는다. 그 파일의 핸들로 곁의 `<이름>.hbs-rollback`으로 옮기고(`hbs_files::rename_handle_no_replace`), 닫고, 거기서 지운다. 시험: `src/example.rs`의 `another_writers_file_is_not_removed_and_its_folder_is_named`, `src/new_project/place.rs`의 `another_writers_file_is_not_removed`(없던 폴더와 있던 빈 폴더).
- **BB-X-9 고침.** 바이트를 다 쓰지 못한 파일도 만든 파일로 잡아 두고 다른 파일과 같이 되돌린다(전에는 `let _ = fs::remove_file`로 지우기 실패를 버렸다). 옮기거나 지우지 못한 파일은 남고, 첫 원인 뒤에 `남은 파일 {경로}: {원인}`으로 알린다. 원래 있던 빈 폴더에서도 그렇다. 새 프로젝트의 남은 폴더 글은 예제와 같은 꼴 `남은 폴더 {경로}: {원인}`이 되었다(전에는 `남은 폴더 {경로 · 원인}`). 시험: `src/new_project/place.rs`의 `a_made_file_left_in_a_folder_that_was_there_is_named`(같은 자리의 다시 만들기가 `폴더가 비어 있지 않음 · {경로}`로 거부되고, 그 까닭이 앞 실패의 글에 있음), `src/example.rs`의 `a_made_file_that_cannot_be_removed_is_named_with_the_first_cause`.
- **BB-X-6 고침.** 변경 검토 상세의 바뀐 줄을 `gpui::uniform_list`로 그린다(`diff_lines`). 크기는 내용에서 재고 192 px로 묶는다. 상세 전체는 지금처럼 240 px까지이고 넘치면 스크롤한다. render는 보이는 줄의 글과 요소만 짓는다. 줄의 글, 차례, 색은 같다. 목록은 초점을 받지 않아 키 흐름도 같다. 스크롤 자리는 행마다 따로다(목록의 식별자에 행 번호). 시험: `src/tests.rs`의 `a_fragment_of_many_lines_draws_only_the_lines_in_view`.
- **BB-X-7 고침.** `Built::card_lines`를 `HashSet<LineId>`에서 `HashMap<LineId, usize>`로 바꿨다. 이 파일의 카드마다 줄에서 `cards` 차례로 가는 색인이고, 카드를 지을 때(배경) 함께 짓는다. render의 띠 글은 이 색인을 한 번 찾는다. 카드 목록을 처음부터 훑지 않는다. 띠 글은 키트의 `painted_text`로 감쌌다(선택자 `text:카드: …`, 보이는 글은 같다). 훑기에는 정확성 결함도 있었다. 줄 식별자는 파일마다 1부터 시작한다. 그래서 같은 식별자를 가진 다른 파일의 카드(부른 그룹이 가져온 카드)가 앞에 있으면 훑기는 그 카드의 제목을 보였다. 시험: `tests/steps/bb_fg.rs`의 `the_chosen_card_is_named_by_the_index_of_this_files_cards`.
- **BB-X-2의 앱 몫 고침.** 결과 화면에서 내보내기가 끝났을 때, 끝나지 않은 기록이면 `내보냄 · <형식> · <경로>` 뒤에 기록의 행과 같은 글을 붙인다. 아이콘은 Warning이다. 꼬리 없는 기록은 ` · 기록 미완`이다. 찢긴 기록은 그 뒤에 그 줄의 행 ` · 찢긴 마지막 줄 · <경로> · <n>행 · <바이트 수>바이트 · <바이트>`(FX-UI2c의 꼴)가 붙는다. 세 형식 모두 같다. 내보낸 바이트는 바뀌지 않았다. 시험: `hbs_view_results`의 `tests/results/bb_fg.rs`의 `the_export_of_a_record_that_did_not_end_says_so`.
- 계약 문서: `hbs_station.md`(「기록부의 읽기」 아래 「읽기의 차례」), `hbs_view_bench.md`(「한 읽기」 아래), `hbstudio.md`(「연결 없이 안전 상태로」의 「읽기」 아래), `hbs_workspace.md`(27.3.2 「쓰기」 아래, 「작성 화면의 고침」의 「예제 만들기」 아래), `hbs_view_review.md`(FX-UI2b 절 안), `hbs_view_steps.md`(「고른 카드」 아래), `hbs_view_results.md`(내보내기의 끝 글, FX-MEAS2의 글). 모두 다루는 절의 하위 항목으로 두었고 파일 끝에 붙이지 않았다.

## 수용 기준별 근거

기준 1과 2~4의 시험이다. 시험마다 잡는 변이를 적는다. 「실행함」은 그 변이를 잠시 넣고(편집 도구로) 시험이 실패하는 것을 본 뒤 되돌렸다는 뜻이다.

| 지적 | 시험 | 잡는 변이 |
|---|---|---|
| BB-X-4 | `hbs_station` `bench::ledger_order::the_read_that_began_last_stays_whichever_order_the_reads_end_in` | Station이 끝나는 차례대로 받음(차례 검사 없음, 실행함). 시작이 아니라 끝으로 차례를 셈. 실패한 읽기가 차례를 끊음. 짝 여섯 × 끝 차례 둘을 보고, 받지 않은 읽기는 사건이 없어야 한다 |
| BB-X-4 | `hbs_station` `bench::ledger_order::a_read_that_ends_at_once_is_later_than_every_read_begun_before_it` | 곧바로 끝나는 `note_ledger`가 그 앞에 시작한 읽기에 덮임(실행함: 같은 변이로 실패) |
| BB-X-4 | `hbs_view_bench` `tests::bb_fg::the_panels_read_that_ends_after_a_later_read_changes_nothing` | 패널이 번호 없이 줌(`note_ledger`, 실행함). 패널이 자기 읽기로 행을 그림(실행함). 둘 다 행 없음으로 실패한다 |
| BB-X-4 | `hbs_view_bench` `tests::bb_fg::an_earlier_read_that_ends_after_the_panels_read_changes_nothing` | 앞서 시작한 빈 읽기가 패널의 읽기를 덮음(Station의 차례 검사 없음). 이 변이는 실행하지 않았다 |
| BB-X-4 | `hbstudio` `bb_fg::ledger::the_start_and_panel_reads_that_end_after_a_later_read_leave_its_channels` | 조립이 번호 없이 줌(실행함: 채널, 가용성, 패널 단추가 모두 빔). 시작과 패널의 읽기가 섞인 경우다. 주 창이 열린 때 둘 다 배경을 기다린다. 받지 않은 시작의 읽기가 시작 알림을 말하지 않는 것도 잡는다 |
| BB-X-4 | `hbstudio` `bb_fg::ledger::an_earlier_read_that_ends_after_the_start_and_panel_reads_changes_nothing` | 주 창 전에 시작한 빈 읽기가 시작과 패널의 읽기 뒤에 끝나 상태 표시줄의 [안전 상태로]를 지움. 이 변이는 실행하지 않았다 |
| BB-X-5 | `hbs_workspace` `example::tests::another_writers_file_is_not_removed_and_its_folder_is_named`, `new_project::place::tests::another_writers_file_is_not_removed` | 만든 파일을 잡아 두지 않음. 공유 `READ|WRITE|DELETE`를 실행했다: 다른 작성자의 바꾸기·지우기·덮어쓰기가 성공해 `[false, false, false]`로 실패한다. 이름으로 지우는 되돌리기는 다른 작성자의 바이트를 지운다 |
| BB-X-9 | `hbs_workspace` `new_project::place::tests::a_made_file_left_in_a_folder_that_was_there_is_named` | 다 쓰지 못한 파일을 잡지 않음(성공한 파일만 목록에, 실행함). 글이 첫 원인뿐이라 실패한다. 이것이 이미 있던 빈 폴더의 실패 방식 그대로다. 남은 파일을 알리지 않는 것도 잡는다 |
| BB-X-9 | `hbs_workspace` `example::tests::a_made_file_that_cannot_be_removed_is_named_with_the_first_cause` | 위와 같은 변이(실행함). 예제 쪽의 `남은 파일 … · 남은 폴더 …` 꼴을 두 언어로 본다 |
| BB-X-6 | `hbs_view_review` `tests::a_fragment_of_many_lines_draws_only_the_lines_in_view` | 바뀐 줄을 모두 자식으로 짓는 상세(실행함: `1200 changed lines painted`). 그린 줄 수가 보이는 높이에 묶이는지(20 이하) 창 없이 본다. 스크롤하면 마지막 줄 `+ 602:     wait 2 s`에 닿는다 |
| BB-X-7 | `hbs_view_steps` `steps::bb_fg::the_chosen_card_is_named_by_the_index_of_this_files_cards` | render 안의 `cards.iter().find(..)`(실행함: `카드: Mine` 없음). 훑기를 다시 넣으면 같은 줄 식별자의 앞 카드를 골라 실패한다. 큰 문서에서 그린 행 수가 묶이는지는 기존 `large_projection_and_repeat_are_virtualized`가 본다 |
| BB-X-2 앱 | `hbs_view_results` `results::bb_fg::the_export_of_a_record_that_did_not_end_says_so` | 끝나지 않은 기록의 내보내기를 끝난 기록과 같은 글과 Info로 말함(실행함). 손 기록 `rails`의 꼬리 없는 판과 꼬리가 7바이트에서 찢긴 판, 세 형식, 두 언어를 본다. 줄 단위 CSV는 손 기준 `LINES_RAILS` 그대로여서 바이트가 바뀌지 않음도 본다. Warning 아이콘은 선택자 `status:triangle-alert.svg:…`로 본다 |

- 기준 5: 핵심 gate PASS(아래).

## 설계 결정과 이유

- **번호는 시작할 때, 판단은 Station에서.** 두 작성자의 차례를 한 곳(Station)에서 셈해야 조립과 패널이 같은 규칙을 쓴다. 번호를 읽기의 끝에서 받으면 늦게 끝난 옛 읽기가 가장 큰 번호를 받는다. 그래서 배경 읽기를 띄우기 전에 받는다.
- **받는 조건은 "받은 읽기보다 늦게 시작함".** "가장 늦게 시작한 읽기만" 받으면, 그 읽기가 끝나지 않을 때(패널의 다시 읽기가 앞 작업을 버리거나 창이 닫힐 때) 그 사이에 끝난 읽기가 버려진다. 그래서 받은 것보다 늦은 읽기는 받는다. 결과로 화면은 끝난 읽기 가운데 가장 늦게 시작한 읽기를 보이고, 가장 늦게 시작한 읽기가 끝나면 그 뒤로 그것이 남는다.
- **곧바로 끝나는 읽기의 뜻.** `note_ledger`는 서명을 그대로 두었다(공개 표면은 넓히기만). 뜻은 "지금 시작해서 지금 끝난 읽기"다. 번호를 쓰지 않으므로 번호가 바닥나도 쓸 수 있다.
- **번호의 바닥(2^64).** `checked_add`가 실패하면 Station이 `Failed(통전 기록부 읽기 번호를 모두 사용함)`을 들고 읽기는 시작하지 않는다. 그래서 상태 표시줄과 패널이 기록부를 모른다는 사실을 보인다. 숨은 실패나 깎인 번호가 없다.
- **조립의 알림.** 받지 않은 읽기의 결과로 말하면 지난 사실을 말하게 된다. 그래서 알림과 물음은 늘 Station의 마지막 읽기로 한다. 시작 알림만은 시작의 읽기가 끝날 때 그 마지막 읽기로 한 번 말한다. 그러지 않으면 패널의 읽기가 먼저 끝난 시작에서 FR-GAP-12의 시작 알림이 사라진다.
- **만든 파일을 잡아 둠 + 핸들로 옮겨 지움.** `std`만으로는 핸들로 지울 수 없다(`FileDispositionInfo`는 `windows` 크레이트의 몫인데, `hbs_workspace`의 Cargo.toml은 보호 경로다). 그래서 두 겹으로 막는다. 만들기 동안 공유를 읽기만 두어 다른 작성자가 그 이름의 파일을 바꾸지 못하게 한다. 되돌리기는 이름이 아니라 핸들로 옮긴다(`hbs_files`의 공개 `rename_handle_no_replace`). 옮길 이름이 이미 있으면 바꾸지 않고 실패한다. 그러면 파일은 제자리에 남고 알린다. 다시 시도하지 않는다.
- **시험의 이음매.** `create_example`처럼 `create_project(…, fill)`을 두었다(`made::Fill<'_>`). 시험이 쓰기 실패와 다른 작성자의 동작을 그 사이에 넣는다. 제품 경로는 `made::fill`(쓰고 동기화)이다.
- **검토 상세.** `hbs_ui::VirtualList`는 초점과 Tab 자리를 가져 키 흐름이 바뀐다. 그래서 초점 없는 `gpui::uniform_list`를 바로 썼다. 줄 높이를 따로 두지 않았다(측정한 첫 줄의 높이, 한 줄 글이라 모두 같다). 그래서 줄 간격이 전과 같다.
- **단계 보기.** 색인은 `Built`를 지을 때(배경) 한 번 짓는다. `selected_card`의 포함 검사도 같은 색인을 쓴다. 한 줄에 이 파일의 카드가 여럿이면 처음 것을 쓴다(전의 `find`와 같은 고름).
- **내보내기 글.** 새 상태 낱말은 없다. 기록의 행이 이미 보이는 `기록 미완`과 찢긴 줄의 행 글을 그대로 붙인다. ux 3절에서 `기록 미완`의 아이콘이 Warning이므로 그 줄도 Warning이다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_station, hbs_view_bench, hbs_view_results, hbs_view_review, hbs_view_steps, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1847 file(s) from 57 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 465 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

앞의 두 번은 실패했다. 첫째는 `scans`: 시험 글에 JSON 키 문자열 `"k"`. 둘째는 `clippy`: `type_complexity`, 쓰지 않는 import, `sliced_string_as_bytes`. 모두 고치고 다시 돌렸다. 세 번째의 시험 요약은 1115개 통과, 0개 실패다. 커밋은 통과한 그 트리 그대로다.

## 계약과 다른 점, 남은 것

- **공개 표면.** 더한 것: `hbs_station::LedgerTicket`, `Station::begin_ledger_read`, `Station::note_ledger_read`. `Station::note_ledger`는 서명이 같고, 뜻이 "곧바로 끝나는 읽기(그 전에 시작한 읽기보다 늦음)"로 좁혀졌다. 다른 꾸러미 범위의 크레이트는 이것을 쓰지 않는다. `create_welcome_example`과 `create_new_project`는 서명이 같다. 새 프로젝트 실패 글의 남은 폴더 꼴은 위처럼 바뀌었다(`hbs_view_dut`가 그 글을 그대로 `저장 실패 · {이유}`로 보인다).
- **남는 틈(BB-X-5).** 되돌리기에서 옮긴 파일을 닫은 뒤 지우기 전의 한순간, 다른 작성자가 바로 그 `<이름>.hbs-rollback`에 파일을 두면 그 파일을 지운다. 다른 작성자가 쓰는 프로젝트 파일 이름은 이름으로 지우지 않는다. 이 틈을 닫으려면 핸들로 지워야 한다(리드에게 요청 1). 계약 글(`hbs_workspace.md`)에도 이 틈을 적었다.
- **BB-X-6의 남은 몫.** 비교가 배경에서 오기 전(보통 다음 몇 프레임)과 비교가 없는 행은 지금처럼 `변경 전`/`제안`의 발췌 둘을 글 요소 둘로 보인다. 요소 수는 둘이지만, 발췌가 크면 그 글의 배치 비용은 크기에 비례한다. 보이는 글을 그대로 두라는 지시에 따라 바꾸지 않았다.
- **BB-X-4 시험의 한계.** gpui 시험 스케줄러는 실행할 일을 씨앗에 따라 고른다. 그래서 진짜 읽기 둘이 같은 파일을 서로 다른 순간에 읽게 만들 수 없다. 섞인 경우의 `hbstudio` 시험은 한쪽 읽기를 Station의 공개 표면(두 읽기가 쓰는 것과 같은 호출)으로 시험이 만든다. 다른 쪽은 진짜 시작·패널의 읽기다. 패널 시험은 패널의 진짜 읽기를 옛 쪽과 새 쪽에 각각 둔다. 번호 바닥(2^64) 갈래는 시험하지 않았다.
- **새 화면 라벨(영어 / 한국어).** `ledger read numbers exhausted` / `통전 기록부 읽기 번호를 모두 사용함`(Station의 실패 이유), `Remaining file {path}: {cause}` / `남은 파일 {경로}: {원인}`. 새 프로젝트의 `Remaining folder {path}: {cause}` / `남은 폴더 {경로}: {원인}`은 예제의 꼴을 따랐다. 새 상태 낱말은 없다.
- **fixture.** 새 fixture 파일과 폴더는 없다. 기존 `fixtures/s9/safe/energize.json`과 `fixtures/s9/measurements/rails.*`(`hbs_runs::fixtures`)를 읽는다. 바꾼 fixture도 없다.
- **소유자 확인 필요(화면).** 변경 검토 상세의 바뀐 줄 목록(192 px 안의 스크롤, 상세 240 px 안의 겹친 스크롤, 긴 줄의 잘림). 단계 보기 띠의 `카드: …` 모양(`painted_text`로 감쌈). 결과 화면 내보내기 줄의 Warning 아이콘과 긴 찢긴 줄 글. 시작할 때 기록부 알림과 물음이 전처럼 한 번씩 뜨는지.
- 범위 밖 파일, 조율 worktree, BB-FN의 worktree(n2)는 건드리지 않았다. 실장비, GUI, 화면 도구, TCP는 쓰지 않았다.

## 의존성과 lock 변경

없음. `hbs_workspace`는 이미 의존하는 `hbs_files`의 공개 `rename_handle_no_replace`와 `std::os::windows::fs::OpenOptionsExt`만 썼다.

## 리드에게 요청

1. **핸들로 지우기(BB-X-5의 마지막 틈).** 되돌리기의 "닫고 지우기"를 핸들 하나로 하려면 `SetFileInformationByHandle(FileDispositionInfo)`가 필요하다. 두 길이 있다. (가) `hbs_workspace`에 `windows`(Win32_Foundation, Win32_Storage_FileSystem)를 더한다: 보호 경로인 Cargo.toml과 `dependencies.md`를 바꿔야 한다. (나) `hbs_files`에 공개 도우미(예: `remove_handle(&File)`)를 둔다: `save.rs`에 이미 같은 호출이 있고, 지금 BB-FN이 고치는 크레이트다. 그 뒤 `made::remove_held`가 옮기기 없이 핸들로 지우게 바꾸면 틈이 없어진다.
2. **설명서.** 새 프로젝트·예제 실패 글의 `남은 파일 {경로}: {원인}`과, 결과 화면 내보내기에 붙는 ` · 기록 미완`(찢긴 줄이면 그 행)을 설명서의 해당 장(「예제 열기」, 「새 프로젝트」, 결과 화면의 내보내기)에 옮기는 일은 문서 꾸러미의 몫이다. 이 꾸러미는 설명서를 고치지 않았다.

REPORT BB-FG 13bbb096a31f6db2f1abb8481ea348d846891234 gate=PASS

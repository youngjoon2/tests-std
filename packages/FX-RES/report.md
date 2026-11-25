# FX-RES 보고
- rev: 16 | package: FX-RES | status: blocked
- branch: pkg/FX-RES | commit: bbee11a58b0f714c8de2a31288a172240cf4f3a1 | gate: FAIL

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

막힌 것은 하나다. 마지막 커밋의 핵심 gate는 범위 밖 `hbs_workspace` 시험 하나에서만 실패한다(판정 96 9절 마지막 행, FX-GEN-W의 몫). 그 앞 커밋 `f31ed77`은 이 꾸러미의 코드, 시험, `hbs_ui.md`를 뺀 계약 문서 전부이고 핵심 gate PASS다. 아래 「gate 출력」과 「리드에게 요청 1」.

## 변경 요약

지적마다 한 일이다. 모두 새 기능이다. 그래서 고치기 전 코드에서는 시험이 쓰는 표면이 없어 시험이 컴파일되지 않는다. 예: `RecordAction::NextFailure`, `RecordedWalk::step_back`, `Tree::allow_marks`, `Runs::select_removals`, `RunResults::export`, `RunPanel::end_summary`. 괄호 안은 각 시험이 잡는 변이다.

**FR-UXB-33 (실행 끝의 판정 요약, 결과로 가는 길, 실패만 보기, 다음·이전 실패): 고침.**
- 실행 패널.
  - 끝난 실행의 상태 줄 아래에 `판정 · 통과 2 · 실패 1 · 중단(정지) 1`이 온다.
  - 낱말은 ux 3절 판정 축과 그 이유다. 0인 판정은 적지 않는다. 아이콘은 가장 나쁜 것이다.
  - 기록이 없거나 읽지 못한 실행은 `결과 · 쓸 수 없음(<이유>)`이고 수를 짓지 않는다(판단 1). 테스트가 없는 기록에는 줄이 없다.
  - 끝난 실행에는 [결과 보기]가 있다. 누르면 `ShowResults` 사건이 나고 조립이 결과 패널을 앞으로 낸다.
  - 시험
    - `hbs_view_run` `run::fx_res::a_finished_run_counts_its_verdicts_under_its_end`: 판 1의 실패·통과 기록, 판 2의 정지 기록, 두 언어 (변이: 이유 없는 `중단`, 돌지 않은 테스트 빠짐, 가장 나쁘지 않은 아이콘)
    - `run::fx_res::a_run_without_a_record_says_why_and_counts_nothing` (변이: 기록 없는 실행의 `통과 0` 같은 수, 실행 중의 줄이나 단추)
    - `run::fx_res::show_results_of_a_finished_run_asks_the_host_for_the_results` (변이: 단추가 없거나 사건이 없음)
    - `hbstudio` `fx_res::show_results_of_the_run_panel_brings_the_results_forward` (변이: 조립이 사건에 답하지 않음)
    - `hbs_runs` `results::fx_res::the_verdicts_of_a_finished_run_are_counted_with_their_reasons` (변이: 이유를 버려 두 이유가 한 수가 됨, 돌지 않은 테스트 빠짐, 0의 수)
- 결과 보기.
  - [실패만 보기](켜고 끈다), [이전 실패], [다음 실패]를 더했다.
  - 실패는 판정이 실패·판정 불가·오류·중단인 결과 행과 원인 행이다.
  - 실패만 보기는 다음 행만 보이고, `실패만 보기 · 전체 <n>행 중 <k>행`을 말한다.
    - 기록 머리
    - 실패와 그 증거
    - 실행이 잘못된 사정의 행: 거부, 정지, 무장 거부, 기록 미완, 찢긴 줄
  - 다음·이전 실패는 돌지 않는다. 없으면 `쓸 수 없음(다음 실패 없음)` 같은 이유다.
  - 시험
    - `hbs_view_results` `results::fx_res::only_the_failures_show_and_the_next_and_previous_failure_go_through_them`: 판 1과 판 2 (변이: 실패를 숨기거나 통과를 남기는 거르기, 실패 하나를 건너뛰거나 조용히 도는 다음, 켜고 끌 때 고른 행을 잃음)
    - `results::fx_res::a_record_without_a_failure_has_no_failure_to_go_to` (변이: 통과 행으로 가는 다음 실패)

**FR-UXB-34, FR-GAP-10의 (1) (결과 화면에서 내보내기): 고침.**
- 결과 보기에 [JUnit XML로 내보내기], [CSV로 내보내기]를, 팔레트에 명령 둘을 더했다.
- 바이트는 `hbs_runs::RunResults::export`가 짓는다. `hbs_record::export`를 그 기록의 머리·접기와 확인된 입력 사본으로 부른다. `hbs.exe`를 띄우지 않는다.
- 파일은 시스템 경로 창에서 고른다. 쓰기는 `hbs_run_store::write_export`(IO 계층, `hbs_files::save_file`)가 배경에서 한다.
- 있는 파일은 `파일 바꾸기` 물음 뒤에만 바꾸고, 물을 때 본 그 파일만 바꾼다.
- 실행 폴더 안은 거절한다. 실패는 경로, 단계, 시스템의 글이다.
- 벤치가 연결된 동안은 조립의 경로 창과 같은 경고를 먼저 묻는다.
- 시험
  - `hbs_view_results` `results::fx_res::the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export`. 바이트를 손 기준과 견준다.
    - 판 2 기록: `fixtures/s7/stop/first-stop.csv`·`.xml`
    - 판 1 기록: `fixtures/s7/export/no-verdict.csv`·`.xml`
    - 변이: 다른 내보내기 판, 화면 언어를 따르는 바이트, UTF-16, 고른 곳이 아닌 자리
  - `results::fx_res::a_file_at_the_chosen_path_is_replaced_only_when_the_person_says_so` (변이: 묻지 않고 덮어씀, 취소했는데 씀, 경로와 원인이 없는 실패, 실행 폴더 안에 씀)
  - `results::fx_res::while_a_bench_is_connected_the_path_window_is_warned_of_first` (변이: 벤치 연결 중 경고 없이 경로 창)
  - `hbs_runs` `results::fx_res::a_records_export_is_the_hand_reference_and_a_missing_input_copy_is_its_failure`, `an_export_is_written_new_never_over_a_file_and_never_in_the_run_folder`
  - `hbs_run_store` `export_file::an_export_is_written_new_and_replaces_only_the_file_the_person_saw`, `a_write_that_fails_names_the_path_and_the_step` (변이: 덮어쓰기, 낡은 판으로 바꾸기, 남은 임시 파일)
  - `hbstudio` `fx_res::the_palette_reaches_the_results_flow_with_the_buttons_reasons`: 팔레트의 CSV 내보내기가 손 기준 바이트를 쓴다
- 판 2 손 기록 `crates/hbs_runs/src/fixtures/first-stop.run.jsonl`을 새로 썼다.
  - 기점에서 만들어 둔 `hbs.exe`(`target\debug`)로 이 기록을 내보내 `first-stop.csv`·`.xml`과 해시가 같음을 한 번 확인했다.
  - 시험이 아니라 손 기록의 확인이다.

**FR-UXB-35 (기록 걷기의 처음으로와 한 걸음 뒤로, 여러 기록 지우기): 고침.**
- 기록 걷기.
  - [처음으로], [한 걸음 뒤로]와 팔레트 명령 둘을 더했다.
  - 한 걸음 뒤로는 기록 처음부터 Step In이 서는 자리들 가운데 지금 자리 바로 앞의 자리다(`RecordedWalk::step_back`).
  - 기록만 읽고 아무것도 보내지 않는다. 앞으로 갔다 돌아오면 같은 자리의 같은 값이다(판단 5).
  - 처음에서는 `쓸 수 없음(기록 처음)`이다.
  - 시험
    - `hbs_runs` `results::fx_res::a_step_back_returns_to_each_point_a_step_in_left_and_the_start_is_the_first_point`: s3_cycle 기록의 모든 Step In 자리를 거꾸로 되짚는다. 기록에 Step In이 서지 않는 점이 있음도 확인한다 (변이: 기록 점 하나씩 뒤로 감)
    - `hbs_view_results` `results::fx_res::the_record_walk_steps_back_and_goes_to_its_start` (변이: 뒤로 간 자리의 위치 값이 다름, 처음에서 꺼지지 않음)
- 여러 기록 지우기.
  - 키트 트리에 표시를 더했다(`Tree::allow_marks`): Ctrl과 누르기, Ctrl+Space, Shift와 누르기나 목록의 키.
  - 결과 보기는 이력 트리에서 표시를 허용하고, 한 번의 확인으로 지운다.
  - 표시한 기록의 수와 크기를 보인다: `고른 기록 <n>개 · <합계> B`. 모르는 크기는 따로 센다.
  - 빠지는 기록은 확인 창의 세부에 이유와 함께 적힌다.
    - 진행 중인 실행 기록
    - 결과 보기가 연 기록
    - 나열되지 않은 폴더
    - 바뀐 기록
    - 크기를 읽지 못한 기록
  - 못 지운 기록은 답의 알림에 이유와 함께 적힌다. 지우는 것은 저장소의 정리(실행 폴더)뿐이다.
  - 시험
    - `hbs_ui` `tree::fx_res::a_tree_without_marks_allowed_marks_nothing`, `the_keyboard_marks_a_range_and_single_rows_and_a_choice_clears_them`, `ctrl_and_shift_presses_mark_and_the_marks_follow_their_ids` (변이: 허용 없이 표시, 표시를 고르기로 보냄, 고르기가 표시를 남김, 새 원천에서 표시를 잃거나 다른 행에 남김)
    - `hbs_runs` `results::fx_res::several_records_are_deleted_after_one_selection_and_the_rest_left_out_with_why` (변이: 첫 실패에서 멈춤, 나열되지 않은 폴더를 지움, 이력이 바뀐 뒤 지움)
    - `hbs_view_results` `results::fx_res::marked_records_are_deleted_after_one_confirmation_that_counts_them`: 네 행을 Shift+End로 표시한다. 연 기록과 `old` 폴더가 빠진다. 확인 뒤 바뀐 기록 하나는 지우지 못하고, 그 폴더와 이유가 알림이다 (변이: 연 기록이나 나열되지 않은 폴더를 지움, 못 지운 것을 말하지 않음)

**FR-UXB-13 (필독으로 받음).** FX-UI2d가 고친 지적이다. 이 꾸러미에서 바꾼 것은 없다.

## 수용 기준별 근거
1. **공통 4절 1.** 지적마다 시험과 변이를 위에 적었다. 이의와 범위 밖 요청은 없다.
2. **공통 4절 2.** 걸린 계약 판단(D-*)은 없다. 판정 97과 지시의 판단 1~5는 계약 문서에 적었다. 절은 다루는 절 곁에 두었다.
   - `hbs_view_results.md`: 「5단계 기록 걷기와 정리」 아래 「FX-RES · 결과 흐름」(FX-UI2d 절 다음)
   - `hbs_view_run.md`: FX-UI2의 「끝난 까닭」 항목 아래, FX-UI2d 다음
   - `hbs_runs.md`: 「이력에서 고른 실행의 정리」 아래 「FX-RES · 결과 흐름의 모델 몫」
   - `hbs_run_store.md`: 2절 아래 「2.1 FX-RES · 내보낸 기록의 파일」
   - `hbs_ui.md`: 46.18의 읽기 목록 끝, 보장 앞(커밋 `bbee11a`)
   - `hbstudio.md`: 49.11.1 아래 「49.11.1.1 꾸러미 FX-RES」
3. **공통 4절 3.** 모두 창 없는 시험이다: 그린 글의 선택자, 프레임, 모델 사건, 시뮬레이션한 경로 창, 디스크의 바이트. 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.
4. **공통 4절 4.** `f31ed77`은 핵심 gate PASS다. 마지막 커밋 `bbee11a`는 범위 밖 시험 하나로 FAIL이다(아래).
5. **지시의 수용 기준 1.** 목표마다 창 없는 gpui 시험이 있다. 손 기록을 실행 폴더에 두고 연다.
   - 판 1: `fixtures/s1/runs`, `fixtures/s2/runs/s3_cycle`
   - 판 2: `hbs_runs::fixtures`의 `STOPPED_RECORD`, `SECOND_STOP_RECORD`, `FIRST_STOP_RECORD`
6. **지시의 수용 기준 2.** 화면 내보내기의 바이트를 손 기준 내보내기 파일과 견준다. 같은 기록의 `hbs_record` 내보내기 바이트와도 같다(`hbs_runs`의 시험).
7. **지시의 수용 기준 3.** 여러 기록 지우기는 확인 겹침(`RemovalPrompt`)을 거친다. 빠진 것, 못 지운 것과 그 이유를 보인다.
8. **지시의 수용 기준 4.** 새 화면 라벨은 두 언어다(아래). 새 상태 낱말은 없다.
   - 쓴 상태 낱말: 판정 축의 낱말과 이유, `쓸 수 없음(이유)`, `기록 미완`, `알 수 없음`
   - `찾는 중`은 메시지로 썼다.

## 설계 결정과 이유
- **판정 요약의 낱말은 `hbs_runs`에 둔다.** 실행 패널은 결과 보기에 의존할 수 없다. `verdict_text_in`은 결과 보기 `words.rs`의 `verdict`와 같은 표의 사본이다. 지시대로 `words.rs`의 미평가 이유는 FX-UI2e의 몫이라 그 표를 옮기지 않았다(요청 2).
- **실패의 범위.** "실패만"은 판정이 실패·판정 불가·오류·중단인 행이다.
  - 설계 7장의 종료 코드에서 실행을 깨끗하지 않게 하는 판정(1과 2)이다.
  - 오류와 중단을 빼면 오류로 끝난 실행에서 갈 곳이 없다.
  - 정의는 계약에 적었다.
- **실패만 보기는 보이는 행의 목록만 바꾼다.** 기록의 행은 한 번 지은 그대로이고, `Items::only`(정렬된 항목 번호)가 보이는 행이다.
  - 행 식별이 같아서 고른 행이 남는다. 다시 짓는 비용이 없다.
  - `position`은 이분 탐색이라 행을 훑지 않는다.
- **한 걸음 뒤로의 뜻.** 기록 점 하나 뒤로 가면 경계와 같은 줄의 점에서 멈춰 Step In과 짝이 맞지 않는다. 그래서 Step In이 서는 자리의 사슬에서 앞 자리로 간다. 사슬은 지금 자리까지 한 번 훑으며 배경에서 한다(기존 걸음과 같다).
- **표시는 키트 트리의 선택적 기능이다.** `TreeEvent`에 갈래를 더하면 모든 갈래를 맞추는 다른 꾸러미의 뷰가 깨진다(`hbs_view_diagram`, `hbs_view_explorer`, `hbs_view_source`, `hbs_view_steps`). 그래서 따로 `TreeMarked` 사건을 두었다. 표시는 고르기가 아니어서 `Selected`를 보내지 않는다.
- **연 기록은 여러 기록 지우기에서 빠진다(판단 4).**
  - 표시만으로는 기록을 열지 않는다.
  - 연 기록을 표시하면(예: 연 기록에서 Shift로 범위를 표시) 그 기록은 빠진다. 표시 줄과 확인 창이 그 사실을 말한다.
  - 표시가 없을 때의 [선택한 기록 삭제]는 지금처럼 연 기록을 지운다(FX-UI2d의 동작). 요청 3.
- **내보내기의 경로 창은 결과 보기가 연다.**
  - 조립의 경로 창 흐름(`PathPurpose`, `before_path`)은 `assembly_bench.rs`에 있어 범위 밖이다.
  - 그래서 결과 보기가 스스로 창을 열고, 조립은 `set_path_guard`로 벤치 연결 여부만 준다.
  - 연결된 동안의 경고는 결과 보기의 물음(`RemovalPrompt`)이다. 답은 이미 있는 `removal_answer` 길로 온다. 조립의 `assembly_tabs.rs`, `assembly_window.rs`를 고치지 않는다.
  - 경고의 글은 조립의 경로 창 경고와 같은 짝이다.
- **`RemovalPrompt`를 이 보기의 물음 전체로 넓혔다.** 조립이 이 사건을 받아 겹침을 열고 답을 `removal_answer`로 돌려준다. 새 사건 형을 두면 그 구독을 범위 밖 파일에 더해야 했다.
- **실행 폴더 안에는 쓰지 않는다.** 그 폴더의 파일은 저장소가 정리에서 하나하나 확인한다. 다른 파일이 있으면 그 실행 기록을 지울 수 없게 된다.
- **경로 창이 제안하는 자리.** 기록의 프로젝트(`project_root`)가 있으면 그 프로젝트, 없으면 실행 폴더들의 폴더다. 그 폴더에 파일을 두어도 이력 나열은 파일을 건너뛴다.
- **단추는 한 줄에 감긴다.** 삭제, 결과 흐름 다섯, 기록 걷기 여덟이 한 흐름이다. 줄을 셋 쌓으면 결과 행이 밀렸다.
- **팔레트의 새 표.** 지시대로 `commands_wave3.rs`에 두었다.
  - `lib.rs`가 범위 밖이라 `assembly_commands.rs`가 `#[path = "commands_wave3.rs"] mod wave3;`로 읽고 내보내지 않는다.
  - 시험은 제목을 글로 쓰고, `scenario::commands`는 `+ 7`로 센다.

**새 화면 라벨**(영어 / 한국어). 새 상태 낱말은 없다.
- 결과 보기의 단추
  - `Failures only` / `실패만 보기`
  - `Previous failure` / `이전 실패`, `Next failure` / `다음 실패`
  - `Export JUnit XML` / `JUnit XML로 내보내기`, `Export CSV` / `CSV로 내보내기`
  - `Go to start` / `처음으로`, `Step Back` / `한 걸음 뒤로`
  - `Delete {n} marked records` / `고른 기록 {n}개 삭제`
- 이유
  - `Start of record` / `기록 처음`
  - `No failure in the record` / `기록에 실패 없음`
  - `No next failure` / `다음 실패 없음`, `No previous failure` / `이전 실패 없음`
  - `Exporting a record` / `기록을 내보내는 중`
  - `Open in the results view` / `결과 보기가 연 기록`
  - `No record can be deleted` / `지울 수 있는 기록 없음`
- 줄
  - `Failures only · {k} of {n} rows` / `실패만 보기 · 전체 {n}행 중 {k}행`
  - `{n} records marked · {total} B` / `고른 기록 {n}개 · {total} B`
  - `{n} records marked · known size {total} B · size unknown {k}` / `고른 기록 {n}개 · 알 수 있는 크기 {total} B · 크기 알 수 없음 {k}개`
  - ` · the record open in the results view is not deleted` / ` · 결과 보기가 연 기록은 지우지 않음`
- 내보내기
  - `Exported · {format} · {path}` / `내보냄 · {format} · {path}`
  - `Export failed · {path} · {step} · {detail}` / `내보내기 실패 · {path} · {step} · {detail}`
  - 단계: `reading the file already there` / `있던 파일 읽기`, `writing the temporary file` / `임시 파일 쓰기`, `putting the file in place` / `파일을 제자리에 두기`
  - ` · temporary file left · {path} · {why}` / ` · 남은 임시 파일 · {path} · {why}`
  - `Export failed · {path} · inside the run record folder {folder}` / `내보내기 실패 · {path} · 실행 기록 폴더 {folder} 안`
  - `Export failed · input {digest} · {why}` / `내보내기 실패 · 입력 {digest} · {why}`, `not in the record's inputs` / `기록의 입력에 없음`
  - `Export failed · system path dialog · {error}` / `내보내기 실패 · 시스템 경로 창 · {error}`
  - `A file is already at {path}` / `{path}에 이미 파일이 있음`
  - 내보내기 함수의 거절 다섯. 예: `Record source mismatch` / `기록의 원천이 일치하지 않음`. `hbs export`의 글과 같은 뜻이다.
- 물음
  - `Replace file` / `파일 바꾸기`
  - `A file is already at this path. Replace it with the export?` / `이 경로에 이미 파일이 있습니다. 내보낸 내용으로 바꿀까요?`
  - `Replace` / `바꾸기`
  - `Delete run records` / `실행 기록 삭제`
  - `Delete {n} run records and their attachments?` / `실행 기록 {n}개와 그 첨부를 삭제할까요?`
  - `{size} B when selected` / `선택 당시 {size} B`, ` · {k} left out: …` / ` · 빠짐 {k}개: …`, `{n} more` / `외 {n}건`
  - `Confirmation IDs exhausted` / `확인 번호를 모두 사용함`
  - 경로 창 경고는 조립의 짝을 그대로 썼다.
- 지운 답: `{n} records deleted` / `기록 {n}개 삭제함`, ` · {m} not deleted: …` / ` · {m}개 삭제하지 못함: …`
- 실행 패널: `Verdicts` / `판정`, `Results` / `결과`, `Show results` / `결과 보기`
- 팔레트 제목 일곱
  - `Results: Go to start of record` / `결과: 기록 처음으로`
  - `Results: Record walk Step Back` / `결과: 기록 걷기 한 걸음 뒤로`
  - `Results: Show failures only or all rows` / `결과: 실패만 보기 켜고 끄기`
  - `Results: Previous failure` / `결과: 이전 실패`
  - `Results: Next failure` / `결과: 다음 실패`
  - `Results: Export selected record as JUnit XML` / `결과: 선택한 기록을 JUnit XML로 내보내기`
  - `Results: Export selected record as CSV` / `결과: 선택한 기록을 CSV로 내보내기`

## gate 출력

커밋은 둘이다.
- `f31ed77d58e15ae63bf0e9db73e6ebf18420ccf5`: 코드, 시험, `hbs_ui.md`를 뺀 계약 문서. 이 트리로 돈 gate를 그대로 커밋했다(`target\fxres-gate4.log`).
- `bbee11a58b0f714c8de2a31288a172240cf4f3a1`: `docs/interfaces/hbs_ui.md`의 46.18 절만 더한다(키트 트리의 표시).

`f31ed77`의 핵심 gate(`D:\hbstudio-wt\g2\target\fxres-gate4.log`). `hbstudio` 233개를 포함해 고른 시험이 모두 통과했다.
```
[gate] Selection: owners of changed files [hbs_run_store, hbs_runs, hbs_ui, hbs_view_results, hbs_view_run, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1694 file(s) from 59 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 426 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`bbee11a`(마지막 커밋)의 핵심 gate(`D:\hbstudio-wt\g2\target\fxres-gate5.log`).
```
[gate] Selection: owners of changed files [hbs_run_store, hbs_runs, hbs_ui, hbs_view_results, hbs_view_run, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_workspace (docs/interfaces/hbs_ui.md), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1857 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 436 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
test scenario_state::a_test_case_must_release_each_role_before_its_boundary_in_both_formats ... FAILED
test result: FAILED. 318 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.07s
[gate] FAIL [tests]: cargo test failed (exit 101)
```

- **실패의 원인.** `hbs_ui.md`를 바꾸면 gate가 그 문서를 읽는 `hbs_workspace`를 고른다. `hbs_workspace`의 `scenario_state::a_test_case_must_release_each_role_before_its_boundary_in_both_formats`가 실패한다: CSV 대응 선언 둘이 `Missing provider or spelling`으로 거부된다.
  - 이 시험은 판정 96 9절 마지막 행에 적힌 기점의 병합 간섭이다: 팩 이름공간 밖 타입 id `supply`(GEN-R-15). FX-GEN-W가 고친다.
  - `hbs_workspace`의 의존에는 이 꾸러미가 바꾼 크레이트가 없다.
  - `hbs_ui.md`는 그 크레이트의 다른 시험(`surface::contract27::settings`)이 문자열 둘을 찾으려고 읽을 뿐이다.
  - 기점 이후 그 크레이트의 바이트는 그대로다.
- **앞 gate들.**
  - `fxres-gate1.log`는 scans에서 실패했다: 시험 글에 전송 키 `"run"`이 있었다. 기록 글의 실행 id만 바꾸게 고쳤다.
  - `fxres-gate2.log`는 clippy의 `type_complexity`, `redundant_closure`에서 실패해 고쳤다.
  - `fxres-gate3.log`는 `bbee11a`와 같은 트리이고 같은 시험 하나로 실패했다.
- 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **설계 16장 OD-7.1의 문장.** 지시대로 고치지 않았다. 문서 꾸러미가 "명령줄과 결과 화면 둘 다"로 고칠 문장이다(요청 4).
- **바꾼 기존 시험.**
  - `hbs_view_results` `results::fx_ui2d::the_palettes_record_actions_say_the_buttons_reasons_and_do_what_they_do`: `RecordAction::ALL`이 14개가 되어 FX-UI2d의 앞 일곱만 견주게 했다. 기대 이유는 그대로다.
  - `hbs_view_results`의 시험 창(`tests/support/mod.rs`)을 800×600에서 1000×720으로 키웠다. 단추가 늘어 FX-UI2d 시험이 읽는 아래 행(돌지 않은 테스트 행)이 화면 밖으로 밀렸다.
  - `hbstudio` `scenario::commands`의 명령 수에 `+ 7`을 더했다.
  - `hbstudio` `surface::one_language`의 `SYSTEM_TEXT`에 결과 보기 경로 창의 gpui 오류 글 셋을 더했다(22 → 25).
- **공개 표면.** 넓히기만 했다. 예외는 둘이다.
  - `RecordAction::ALL`의 형이 `[Self; 7]`에서 `[Self; 14]`가 되었다. 쓰는 곳은 이 범위의 시험뿐이다.
  - `TreeRowFrame`과 `ResultsFrame`에 칸이 늘었다. 범위 밖에서 이 구조체를 식으로 짓는 곳은 없다.
- **루트 `fixtures/`.** 바꾸지 않았다.
  - 새 손 기록은 `crates/hbs_runs/src/fixtures/first-stop.run.jsonl`이다.
  - 루트에서 읽기만 하는 것: `fixtures/s7/stop/two.hbt`, `first-stop.*`, `fixtures/s7/export/no-verdict.*`, `fixtures/s1/runs/*`, `fixtures/s1/project/tests/no_verdict.hbt`, `fixtures/s2/runs/s3_cycle.run.jsonl`
- **`hbs_debug`.** 범위에 있으나 고칠 것이 없었다. 기록 걷기는 `hbs_runs::debug`에 있다.
- **남은 것.** 겹침을 열지 못할 때 조립의 알림은 내보내기 물음에도 「기록 삭제 확인 창을 열 수 없음」이다. 그 글은 `assembly_window.rs`에 있어 범위 밖이다. 드문 길이다.
- **소유자 확인 필요.**
  - 결과 패널의 단추 줄: 14개가 감겨 2~3줄이 된다. 아래 dock의 기본 높이(300 px)에서 결과 행이 보이는 높이.
  - 실패만 보기 단추의 켠 모양(키트 `selected`)과 그 아래 상태 줄.
  - 이력 트리의 표시한 행 배경(고른 행과 같은 `GhostSelected`)과 커서 행의 구별.
  - 실행 패널의 판정 요약 줄의 자리와 [결과 보기] 단추.
  - 시스템 경로 창이 제안하는 폴더와 이름, 경고와 바꾸기 물음의 글.
  - 연 기록이 표시에 있을 때 빠지는 동작(판단 4)이 쓰기에 자연스러운지.

## 의존성과 lock 변경
없음. `Cargo.toml`과 `Cargo.lock`은 그대로다. `hbs_run_store`는 이미 의존하는 `hbs_files`의 `save_file`을 쓴다.

## 리드에게 요청
1. **gate의 실패(질문).** 마지막 커밋의 핵심 gate는 범위 밖 `hbs_workspace` 시험 하나로만 실패한다(위 「gate 출력」). 다음 가운데 하나를 바란다.
   - FX-GEN-W가 그 시험을 고친 뒤 병합한다.
   - 이 실패를 기점의 것으로 보고 받는다.
   - `hbs_ui.md`의 46.18 절(`bbee11a`)을 빼고 `f31ed77`까지만 받는다. 이 경우 키트 트리의 표시 표면은 계약 문서에 없다.
2. **판정 낱말의 표 하나로.** `hbs_runs::verdict_text_in`과 `hbs_view_results/src/words.rs`의 `verdict`·`verdict_reason`이 같은 낱말의 두 표다. `hbs_cli/src/output.rs`도 따로 있다.
   - FX-UI2e가 `words.rs`에 `Stopped`를 더한 뒤, 결과 보기가 `hbs_runs::verdict_text_in`을 쓰게 하여 한 표로 줄이는 일을 바란다.
   - 그 전에는 FX-UI2e가 더하는 미평가 이유를 `hbs_runs::verdict_text_in`에도 더해야 한다. 그러지 않으면 실행 패널의 요약에서 그 이유가 `이 버전이 모르는 값`이 된다.
3. **판단 4의 "결과 보기가 연 기록".** 지시대로 빠지게 했다. 다만 연 기록에서 Shift로 범위를 표시하면 그 기록이 늘 빠진다. 연 기록도 함께 지우고 결과 보기가 그것을 닫게 할지 판단을 바란다. 한 기록 삭제는 이미 그렇게 한다.
4. **문서 꾸러미.** 다음을 고치는 일이다.
   - 설계 16장의 OD-7.1: 내보내기의 진입점은 명령줄과 결과 화면 둘 다다.
   - 설명서의 "실행 기록 내보내기": 경로를 옮겨 쓰지 않고 결과 패널에서 내보낸다.
   - 결과 흐름: 실패만 보기, 다음·이전 실패, 처음으로·한 걸음 뒤로, 여러 기록 표시와 지우기.
   - 실행 패널의 판정 요약과 [결과 보기].

REPORT FX-RES bbee11a58b0f714c8de2a31288a172240cf4f3a1 gate=FAIL

# S47-X 검토 (6단계, 렌즈 C: 검토와 편집의 바이트)
- reviewed_commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | base: ed4d3360181a265e3e1293c4e2dab4e354cfe306 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`, `brief.md`, `scope.txt`, `plan-6.md`, `report-6.md`, `review-brief-6.md`, 판정 82~85절, 설계 6.10절·7장 113행·9장·16장 6절과 F7.3, ux 8절과 3절의 해당 낱말, ADR 0037, requirements의 AST-1~9·UI-15·ACC-6.x·ACC-7.6, 계약 문서의 6단계 절(`hbs_text.md`, `hbs_script.md`, `hbs_plan.md`, `hbs_bench.md`, `hbs_assist.md`, `hbs_runs.md`, `hbs_workspace.md`, `hbs_record.md`, `hbs_cli.md`의 내보내기 절).
- `git diff ed4d3360...6d48d88d`에서 렌즈 C의 크레이트는 끝까지 읽었다: `hbs_text`(review.rs, buffer.rs), `hbs_script`(edit.rs, parse.rs), `hbs_plan`(impact.rs와 시험), `hbs_bench`(profile_edit.rs), `hbs_assist`(proposal.rs, review.rs, review_state.rs, bench_attachment.rs와 시험), `hbs_workspace`(analysis.rs의 ReviewContext, beside.rs, derived.rs, form/author.rs, settings.rs), `hbs_runs`(reviewed_input.rs, control.rs), `hbs_record`(S7-CX), 그리고 이 몫을 잇는 `hbstudio`의 assembly_assist_review.rs, assembly_author.rs, `hbs_view_command`의 author.rs, `hbs_view_run`의 review.rs와 시험, 시험 `hbstudio/tests/stage6/`. 다른 렌즈의 크레이트는 걸치는 곳만 훑었다.
- 참고로 읽은 기존 코드: `hbs_text::compare_lines`, `TextBuffer::edit`/`edit_document`, `TextDocument::parse`, `hbs_files::parse_toml`의 범위 규칙, `hbs_schema::Tree`, `hbs_files::chain`.
- 기준 파일: `fixtures/s6/review/*`, `fixtures/s6/scenario/*`, `fixtures/s6/author/*`, `fixtures/s7/export/*`를 바이트(`cat -A`)로 보았다. `fixtures/s1/runs/no_verdict.run.jsonl`과 대조했다.
- cargo와 gate는 돌리지 않았다(지시). 아무 파일도 고치지 않았다.

## 수용 기준 대조

| 기준 | 확인 | 판단 |
|---|---|---|
| S6-N3 원문 줄 조각의 선택 반영(BOM, 혼합 개행, 끝 개행, 선택하지 않은 바이트, 한 번 되돌리기) | `hbs_text/tests/review/mod.rs`의 속성 시험과 네 사례. 선택하지 않은 조각과 이웃 주석 줄의 바이트, `apply_at`의 낡은 판 거부, undo 한 번을 손 바이트로 단언한다 | 닫힘. 다만 줄 끝만 바뀐 조각의 표시는 F7 |
| ACC-6.4 DUT 허용 목록 | `profile_edits_check_both_paths_even_for_renames_and_mixed_selections`, `protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone`, `unparsable_target_and_protected_table_rename_cannot_be_applied` | 닫힘. 손 사례 파일의 일부 행은 시험이 없다(F8) |
| 벤치 드라이버 값만 돌려 씀 | `explicit_bench_attachment_maps_only_its_selected_driver_back_to_the_original`: 원본의 이웃 주석·주소·시리얼 바이트가 그대로이고 드라이버 토큰만 바뀐다. 배선을 건드린 제안은 모든 조각이 거부된다 | 닫힘 |
| 낡은 문서 판의 거부 | 반영은 `Documents::edit`의 `StaleBase`와 `apply_reviews`의 판 대조가 막는다. 화면의 `낡음`은 없다 | 거부는 됨, `낡음` 표시는 F4. 계약 글과 코드의 어긋남은 F12 |
| TOML 조각의 단위(판정 82.4) | 보통 표·키는 파서 범위로 묶인다 | 표의 배열(F1), 새 표의 머리와 키의 분리(F2) |
| AST-6 미해석 조각만 막힘 | 모델 시험은 고정 분석기를 쓴다 | 앱의 분석기로는 다른 조각까지 막힌다(F3) |
| ACC-6.5 계획 비교 표시 | `hbs_plan/tests/impact/mod.rs` 넷. 다섯 갈래, 그룹·변수 경유, 반대 사례(뒤집은 비교가 비어 있음), 단위가 다른 같은 값 | 대체로 닫힘. 방전 대기는 같은 줄 목록 안에서만 잡힌다(F5) |
| 계약 36·AST-9 확인 전 시작 요청 0 | `hbs_runs` 단위 시험(재사용·취소·모드·입력 변경), `hbs_view_run`의 `saved_current_input_opens_one_session_and_reuses_the_selection`(확인 전 `started` 비어 있음), 앱 시나리오(`Working(Review)`). 시작 경로는 `Runs::start_selection` 하나다 | 닫힘. 나열하는 줄의 내용은 F6 |
| S6-C-AUTHOR·S6-G-AUTHOR 작성 바이트 | `root_positions_and_duplication_preserve_comments_bom_endings_and_one_undo`, `an_authored_empty_step_keeps_its_diagnostic_until_its_first_child`, 앱의 `keyboard_authoring_from_empty_project_matches_the_handwritten_scenario`(빈 원문에서 손 기준 `scenario.hbt`와 같은 바이트, 단위 없는 값 거부, undo/redo, 저장 바이트) | 삽입 길은 닫힘. 한계·범위 검사(F9), 아래로 옮기기와 `uses` 동반 삽입(F10), BOM만 있는 원문(F11) |
| ACC-7.6 기준 원문 | 위 앱 시험이 빈 프로젝트에서 블록과 명령 셋(main.off, main.set, wait)과 인자를 만들어 손 기준과 바이트로 견준다 | 7단계 기준이다. 시뮬레이션으로 돌리는 몫은 아직 없다(계획 S7-AUTHOR-E2E) |
| S7-CX 내보내기(설계 7장 113행, F7.3, 판정 85.3) | 계약 글과 손 기준만 있고 `export` 함수와 `hbs export`는 아직 없다(7단계 계약 행) | F13, 계약의 문제 3~5 |

## 결함

F1 [주요] `crates/hbs_assist/src/review.rs:108-119`(`toml_spans`). 판정 82.4(배열·여러 줄 값은 값 전체가 한 단위, 파서가 확인한 키 경계).
   `toml_spans`는 `TreeKind::Table`에만 내려가고 `TreeKind::Array`의 원소 표에는 내려가지 않는다. `parse_toml`의 규칙 6(`crates/hbs_files/src/codec.rs:12`)대로 표의 배열(`[[rule]]`, `[[driver]]`, `[[command]]`) 항목의 범위는 첫 머리 `[[...]]`뿐이므로, 원소 안의 키와 둘째 이후 원소의 머리 줄은 어떤 소유자도 없이 줄마다 따로 소유된다.
   실패 방식: 시뮬레이션 모델 `[[rule]]\nwhen = [\n  "a",\n  "b",\n]\n`의 사본에서 `"a"`와 `"b"`를 함께 바꾸면 조각이 둘로 나뉘고, 하나만 수락해 배열의 일부만 바뀐 원문이 된다. 같은 원소 안의 여러 키, 새 원소의 머리와 키도 줄마다 따로 수락된다. 기대: 여러 줄 값은 값 전체가 한 조각이고 원소의 키는 키 경계로 묶인다. 같은 비재귀가 `crates/hbs_bench/src/profile_edit.rs:83-96`(`collect`)에도 있어, DUT 프로필에 표의 배열이 있으면 원소 안의 값 변경이 경로 변화로 보이지 않는다(지금 DUT 스키마는 그런 키를 모르는 키로 막아 드러나지 않는다).

F2 [주요] `crates/hbs_assist/src/review.rs:158-183`(`grouped`의 한쪽 삽입·삭제 분할)과 `crates/hbs_assist/src/proposal.rs:293-303`. 판정 82.4(테이블 소속 변경은 양쪽 의미 경로를 본다, 대상이 모호한 편집은 수락하지 않는다).
   새 표를 더한 제안에서 머리 줄 `[x.y]`와 그 아래 키 줄은 서로 다른 소유자라 서로 다른 조각이 된다. 키 조각만 수락하면 그 키는 원래 문서에서 앞에 있는 표에 들어가 사본과 다른 의미 경로를 얻는다. DUT가 아닌 TOML은 다시 파싱만 하고, DUT는 반영 결과의 경로만 본다.
   실패 방식: DUT 프로필 `...[var]\nx = 1\n`에 사본이 `[role.extra]\ntype = "relay"\n`를 더하면 두 조각이 나오고, 둘째(`type = "relay"`)만 수락하면 `var.type = "relay"`가 되어 허용 키로 통과한다. 시뮬레이션 모델에 새 `[[rule]]` 원소를 더한 제안에서 `draw = {...}` 줄만 수락하면 앞 규칙의 키가 된다. `.hbt`도 같다: 새 `test B`와 그 `step T`가 두 조각이 되고 `step T`만 수락하면 앞 테스트 `test A`의 step이 되며, 위험 표시가 없으면 아무 알림 없이 들어간다. 기대: 수락한 키나 블록이 반영 결과에서 사본과 다른 표·부모에 놓이면 수락하지 않거나 그 소속 변화를 보인다.

F3 [주요] `crates/hbs_plan/src/impact.rs:318-335`, `crates/hbstudio/src/assembly_assist_review.rs:22-61`, `crates/hbs_workspace/src/analysis.rs:1530`(`check_review_data`), `crates/hbs_assist/src/proposal.rs:305-308`. AST-6, UC-6.10(풀리지 않은 줄이 든 그 조각만 수락할 수 없다), `review.rs`의 `ChangedOwners` 주석("another step ... does not veto this one").
   앱의 분석기는 뒤 계획의 `unknown_after` 전부를 그 조각의 `unresolved`로 돌려주고, `facts`는 계획의 모든 Error·Unresolved 진단(파싱 진단 포함)과 값 비교를 못 한 자리를 넣는다. TOML 파일은 `check_review_data`가 파일 전체의 오류를 돌려준다. 그래서 문서 어디엔가 이미 있던 미해석 줄 하나가 그 문서의 모든 조각을 `미해석`으로 거부한다. 모델 시험 `an_unresolved_line_blocks_its_own_step_and_repairing_that_step_is_allowed`는 늘 빈 평가를 돌려주는 `checked`를 써서 이 길을 지나지 않는다.
   실패 방식: 그 시험과 같은 원문(`step broken`에 `    wait`, `step clear`는 정상)을 앱에서 첨부하고 사본이 두 step의 wait 값을 바꾸면, `step clear` 조각도 `Unresolved`로 거부된다. `let` 값을 한계 있는 인자에 쓰는 테스트처럼 비교가 원래부터 모르는 자리를 가진 파일도 같다. 기대: 그 줄을 담은 조각만 막히고 다른 조각은 수락할 수 있다. 시험은 앱이 쓰는 분석 규칙으로 이 성질을 잡아야 한다.

F4 [주요] `crates/hbs_assist/src/review_state.rs`(`ReviewSnapshot`), `crates/hbstudio/src/assembly_assist_review.rs:396-401`. ux 8절 [요구] "제안의 기준 판 뒤에 문서가 바뀌었으면 제안은 '낡음'이다", 설계 16장 6.2, UC-6.11, I3.
   검토 스냅샷에는 기준 판과 지금 판을 견주는 상태가 없고, 문서가 바뀌어도 검토를 다시 내지 않는다. 판이 다르면 수락을 누른 뒤에야 대화 알림 `Document revision changed`(언어를 따르지 않는 영어 글)가 나온다.
   실패 방식: 턴이 끝나 검토가 열린 뒤 사용자가 그 문서를 한 글자 고치거나, 조각 하나를 수락한 뒤 Ctrl+Z로 되돌리면, 검토 행은 그대로 `수락` 가능하게 보이고 어느 행에도 `낡음`이 없다. 기대: 그 제안은 `낡음`으로 보인다. 이것을 확인하는 창 없는 모델 시험도 없다.

F5 [주요] `crates/hbs_plan/src/impact.rs:411-475, 547-554`(`walk`의 `released`). ACC-6.5와 설계 9장(관측자 약화: 방전 대기 삭제, 그룹과 변수를 거친 변화도 잡힌다).
   방전 대기는 같은 노드 목록 안에서 전원을 끄는 호출 바로 뒤의 `wait`만 센다. `released`는 `walk` 호출마다 새로 false이고 `Step`, `Call`, `Repeat`, `ForEach`의 안쪽 걸음은 바깥으로 그 값을 돌려주지 않는다.
   실패 방식: 앞 `test T\n  step Off\n    main.off\n  step Settle\n    wait 2 s\n`, 뒤에서 `step Settle`을 지우거나 `wait 1 ms`로 줄이면 관측 약화가 나지 않고, 그 조각은 개별 확인 없이 "모두 수락"에 든다. 전원을 끄는 그룹을 `call`한 뒤 부른 쪽의 `wait`를 지운 경우도 같다. 기대: 같은 step 안에서 지운 경우(시험이 잡는 경우)와 같은 표시. 시험 이름의 "shortened discharge wait"는 시험에 없고 지운 경우만 있다.

F6 [경미] `crates/hbstudio/src/assembly_assist_review.rs:153-209`(`reviewed_lines`). AST-9, 계약 36(수락한 통전·설정 증가 줄).
   있는 위험 종류마다 반영한 편집의 바뀐 줄 전부를 그 종류로 싣는다. `Impact`의 원인 자리(`after.line`)는 쓰지 않는다. 지우기만 한 범위는 편집 전 문서의 줄 번호를 쓰는데, 함께 싣는 경로·다이제스트는 편집 뒤 파일의 것이다.
   실패 방식: 위험 조각이 `main.on`을 더하고 같은 step의 다른 줄 둘을 고치면, 실행 전 확인에 세 줄이 모두 "전원 넣는 동작 증가"로 보인다. 통전과 설정 증가가 함께면 같은 줄이 두 번 나온다. 지우기만 한 범위의 줄 번호는 저장된 파일의 다른 줄을 가리킨다. 나열되는 줄(번호, 글, 종류)을 단언하는 시험은 없다. 앱 시나리오는 `Working(Review)`만 보고, `hbs_view_run` 시험은 손으로 만든 `ReviewedRunInput`을 넣는다.

F7 [경미] `crates/hbs_text/src/review.rs:31-33`과 `crates/hbs_assist/src/review_state.rs:113-126`. 정직성 규칙(바뀐 것을 보인다).
   본문이 같고 줄 끝만 다른 줄은 바뀐 범위가 되지만, 검토 행의 변경 전·제안 글은 줄 끝을 보이지 않는 같은 글이다.
   실패 방식: CRLF 원문에 대해 사본이 줄 끝을 모두 LF로 바꾸고 wait 값 하나만 고치면, 거의 모든 단위가 조각이 되고 그 가운데 줄 끝만 바뀐 조각은 변경 전과 제안이 똑같아 보인다. "모두 수락"은 그 줄들의 줄 끝을 LF로 바꾼다. 기대: 줄 끝만 바뀐 조각을 그렇게 알아볼 수 있다.

F8 [경미] `fixtures/s6/review/profile.cases`, `fixtures/s6/review/impact.cases`. AGENTS 12절, `hbs_bench.md`·`hbs_plan.md`의 6단계 절("손 사례는 ... 에 있다").
   두 파일을 읽는 시험이 없다. 계약은 이 파일을 손 사례로 가리키지만 시험은 따로 손으로 쓴 사례를 쓴다.
   실패 방식: `profile.cases`의 `image.app` 삭제, `allow_unguarded` 추가, `pause_limit` 편집, `role.supply.type` 이름 바꾸기 행에는 시험이 없다. 예를 들어 `profile_edit`에 `image`를 허용하는 갈래를 더하는 변이를 어떤 시험도 잡지 않는다. 파일의 행을 바꾸거나 지워도 아무 시험도 실패하지 않는다.

F9 [주요] `crates/hbs_workspace/src/form/author.rs:335-337, 759-801`(`check_insertion`). 계획 6의 S6-G-AUTHOR 검증 "한계·단위 오류", ADR 0037 B3(한계와 단위 규칙은 폼과 같다), 렌즈의 "단위·한계 검사".
   DUT 한계와 인자 범위는 `encode`가 보지 않고 `check_insertion`의 계획 진단에만 기댄다. 이 함수를 지나는 시험이 없다. 앱 시험은 DUT가 없는 빈 프로젝트에서 돌고, 단위 없는 `5`의 거부는 `encode`에서 난다.
   실패 방식: `check_insertion` 호출을 지우거나 겹침 조건을 뒤집어도 모든 시험이 통과한다. DUT가 선택된 프로젝트에서 한계를 넘는 `main.set voltage=...`나 범위 밖 인자를 폼으로 넣었을 때 거부되고 원문이 그대로인지 확인하는 시험이 없다.

F10 [경미] `crates/hbs_script/src/edit.rs:205-237`(`move_sibling`), `crates/hbs_workspace/src/form/author.rs:298-314`, `crates/hbstudio/tests/stage6/author.rs:150-181`. AGENTS 12절, 계획 6 S6-C-AUTHOR "삭제·복제·이동의 바이트".
   아래로 옮기기 갈래(`siblings.get(at + 2)`)를 지나는 시험이 없고, DUT의 역할을 고를 때 `InsertUses`와 함께 내는 두 패치 묶음도 시험이 없다. 앱 시험의 옮기기·지우기·복제는 바이트 전체가 아니라 부분 문자열로만 본다(`moved`는 결과에서 받아 쓴다).
   실패 방식: `at + 2`를 `at + 1`로 바꾸는 변이(아래로 옮기기가 제자리 또는 다른 자리)나 `uses` 패치를 빼는 변이를 어떤 시험도 잡지 않는다. 지우기에서 다른 줄을 함께 지워도 `!contains("wait 2 ms")`는 통과한다.

F11 [경미] `crates/hbs_script/src/edit.rs:614-645`(`insert_root`의 `Last`)과 `insert_lines`(502-513). 렌즈의 "삽입 위치(빈 원문)".
   BOM만 있는 파일은 끝 개행이 없는 빈 줄 하나로 읽혀, 루트 삽입이 "열린 끝" 규칙으로 줄 끝을 앞에 붙인다.
   실패 방식: `EF BB BF` 세 바이트 파일(Windows 메모장의 "BOM 있는 UTF-8" 빈 파일)에서 "Add at file level → uses"를 하면 원문이 `\u{feff}\nuses supply main`이 되어 빈 첫 줄이 생기고 끝 개행이 없다. 빈 파일에서는 `uses supply main\n`이다. 기대: BOM 뒤의 빈 원문도 빈 원문과 같은 줄 모양을 얻는다.

F12 [경미] `crates/hbs_text/src/buffer.rs:124-138`, `docs/interfaces/hbs_text.md:557`, `crates/hbs_assist/src/proposal.rs:158`, `crates/hbstudio/src/assembly_assist_review.rs:249`. AGENTS 10절(쓰지 않는 코드), 계약 글이 코드와 맞음.
   계약은 "문서 모델이 식별자를 확인하고 `TextBuffer::apply_at`이 판을 확인한다"고 쓰지만 제품 코드에서 `apply_at`과 `ReviewedEditError`를 부르는 곳이 없다(시험만 부른다). 판 확인은 기존 `Documents::edit`의 `StaleBase`가 한다. 또 앱은 `ReviewedDocument::select`에 문서의 지금 판이 아니라 첨부가 가진 기준 판을 넘겨, 그 안의 `Stale` 거부는 앱에서 나지 않는다.
   실패 방식: `apply_at`을 지워도 제품 동작은 같고, 계약 글이 말하는 확인 경로는 실제 경로가 아니다.

F13 [주요] `docs/interfaces/hbs_record.md:1164-1173`(내보내기 판 1)과 `fixtures/s7/export/`. 설계 16장 F7.3, 판정 85.3("테스트는 (파일, 제목)이나 `id` 줄").
   계약은 testcase를 classname(입력 경로나 원천 digest)과 name(원문 제목)으로만 가리키고 `id` 줄 규칙이 없다. CSV 열에도 id가 없고, 손 기준에도 `id` 줄이 있는 테스트가 없다.
   실패 방식: 이 계약대로 구현하면 `id` 줄이 있는 테스트도 제목으로만 가리켜진다. 제목을 바꾸면 CI에서 다른 테스트로 보이고, 같은 파일의 같은 제목 두 테스트를 가를 수 없다. 기대: F7.3대로 `id` 줄이 있으면 그것으로 가리킨다(아래 계약의 문제 3).

## 계약의 문제

1. **TOML 조각의 소속 규칙(F1, F2).** 판정 82.4는 "테이블과 키 경계"를 단위로 삼지만, 새 표(또는 표의 배열 원소)의 머리와 그 키를 따로 수락할 수 있는지, 수락하면 반영 결과의 경로를 사본의 경로와 견주는지는 계약(`hbs_assist.md` 조각과 반영 절)에 없다. `.hbt`의 새 테스트와 그 step도 같다(설계 6.10의 단위 규칙만으로는 정해지지 않는다).
2. **방전 대기의 정의(F5).** `hbs_plan.md`의 표는 "방전 대기를 제거"라고만 쓴다. 어떤 `wait`가 방전 대기인지(같은 블록, 다음 step, 그룹 호출 뒤)가 계약에 없다.
3. **내보내기의 `id`(F13).** 기록의 경로 마디는 `test:<순번>`이고 `enter` 줄에는 제목만 있어, 계약의 입력(`Header`, `RunResult`)만으로는 `id` 줄을 알 수 없다. 기록에 id를 더할지, 내보내기가 기록의 입력 바이트를 읽을지, F7.3을 고칠지 주도 세션이 정해야 한다.
4. **내보내기의 낱말과 언어.** JUnit의 `type`과 CSV의 `verdict`에 한국어 화면 낱말(`통과`, `판정 불가` …)을 언어와 상관없이 싣는다. ADR 0037 A5는 기록·전송 철자를 언어와 떼어 두고 화면 낱말은 두 언어로 둔다. 설계 7장 "CSV는 판정 낱말을 그대로"가 ADR 0037 뒤에도 한국어 낱말을 뜻하는지 정해야 한다. 또 CSV의 판정 없음 행은 `reason`에 `판정 줄 없음`을 싣는데 계약은 `reason`을 "원철자"라고 쓴다.
5. **실행 수준 `[run]` 항목과 묶음 수.** 계약은 `[run]` 항목이 "실제 테스트 수나 판정 줄 수를 만들지 않는다"고 쓰지만, testsuite의 `tests`/`errors`/`skipped` 속성에 그 error가 드는지는 정하지 않았다. 빠지면 제어를 잃은 실행의 묶음 속성이 `errors="0"`이 된다. `[run]`, 연습 표지, 같은 다이제스트의 경로 여럿, XML에 쓸 수 없는 글자, 속성의 탭·CR·LF에는 손 기준이 없다.

## 확인하지 못한 것

- cargo를 돌리지 않았으므로 위 실패 방식은 코드를 읽고 따라간 것이다. F3, F5, F11은 입력을 정해 두었으니 시험 하나로 재현할 수 있다.
- `ReviewedRunInput::match_request`는 경로를 바이트 그대로 견준다. 첨부한 문서의 경로와 실행 입력(테스트, import, 프로필 사슬)의 경로가 표기만 다를 때(대소문자, 구분자, 정규화) 확인이 건너뛰어지는지는 실제 경로 생성까지 따라가지 못했다.
- 에이전트가 고친 팩 매니페스트·기술 파일을 수락한 뒤, 개발 중 팩이 다시 허용을 요구하는지(UC-6.9)는 렌즈 밖이라 보지 않았다.
- 검토 행의 화면 모양(발췌의 줄 끝, 긴 조각), 작성 메뉴의 꺼진 후보와 이유는 렌즈 D와 소유자 확인 몫이다.
- S7-CX의 `export` 함수와 `hbs export`는 아직 없어 바이트를 실제 출력과 견주지 못했다.

REVIEW S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb verdict=수정 필요

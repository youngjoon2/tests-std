# T114 r1 리뷰
- task: T114-connect-ui | round: 1 | reviewed_commit: 3da0a924e8fe86c4c54c67fb40425029f1a05f1c
- main_at_review: cc6345844f02b0d74c96628fe530596dcbd59d38 | merge_tree: 322afd9471986172bdbe11d20e5cc7afa0df934e
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`). 매니저의 REVIEW-REQUEST(2026-11-19)로 시작했다. 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 45.8 GiB, 다른 cargo 빌드 없음 |
| 1~2 | main = `cc63458…`(지시서의 기준 dd2cafe 뒤에 T108~T112가 들어감). detached |
| 3 | `git merge --no-ff --no-edit 3da0a92…` 충돌 없음 |
| 4 | merge_tree `322afd9471986172bdbe11d20e5cc7afa0df934e` |
| 5 | main의 gate 사본(`-j 2`)을 `-Tree D:\hbstudio-wt\review-3 -Brief …\T114-connect-ui\brief.md -ChangeBase cc63458…`로 돌렸다. PASS, 516초. PowerShell 도구에서 직접 돌렸다(그때의 `env.ps1`은 `cpus=14,15`). `test result: ok` 140번(통과 합계 1,491), 대소문자를 가린 `FAILED` 0번. hbs_view_connection 7, hbs_view_problems 17, hbstudio 44, connection_consumer 23, hbs_project 262개 |
| 6 | `git diff cc63458...3da0a92`를 처음부터 끝까지 읽었다. 바뀐 경로 20개(아래). 모두 수정 가능 경로 안이다 |
| 7 | 변이 열셋(아래) |

- 바뀐 경로 20개: `Cargo.toml`(members 한 줄), `Cargo.lock`(새 패키지 항목, hbstudio 의존 두 줄), `crates/hbs_view_connection/**`(새 패키지: 매니페스트, README, `lib.rs`, `presentation.rs`, `tests.rs`), `crates/hbs_project/src/{connection,inspection}.rs`, `crates/hbs_project/tests/connection_consumer.rs`, `crates/hbs_view_problems/src/{presentation,tests}.rs`, `crates/hbstudio/{Cargo.toml, README.md, src/assembly.rs, src/assembly_panel_tests.rs, src/assembly_tests.rs, src/main.rs, src/tests.rs}`, `docs/interfaces/hbs_project.md`.
- 매니페스트: 새 패키지의 일반 의존은 gpui·`hbs_ui`·`hbs_project`, dev 의존은 gpui `test-support`·`futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`)다. `hbstudio`는 일반 의존에 `hbs_view_connection`, dev 의존에 같은 `futures`. lock은 새 패키지 항목과 hbstudio 의존 두 줄뿐이다. 새 외부 패키지가 없고 gate의 구조·라이선스 검사가 PASS다(워크스페이스 모듈 23개).
- 수용 기준 1의 grep: `crates/hbs_view_connection/src/{lib,presentation}.rs`에 `hbs_rpc`·`hbs_hilbench` 글자와 `{:?}`가 없다. `crates/hbs_view_problems/src/presentation.rs`의 사용 가능 여부 줄(`availability`)과 자세히(`availability_details`)에도 없다. 그 파일의 나머지 `{:?}`(149·157·161·214·262·331·359~371·434·465·473·474줄)는 검사 결과 쪽이라 지시서의 범위 밖이고, 보고서가 후속 후보로 적었다.
- 파일 IO: 제품 코드에 새 파일 IO가 없다. 상태 폴더는 T107의 실행 저장소가 다룬다. 시험의 폴더는 `target\` 아래이고, 새 시험은 상태 폴더(`<tree>\FAKE-local`)와 프로젝트 root(`<tree>\FAKE-project`)를 따로 둔다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, 접점 2 문서 19·21절, 결정 기록 55, `ux.md` 1·3절에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 상태 여섯 | 연결 안 됨 / 사용 불가(이유) / 연결 중 / 연결됨 / 끊는 중 / 끊김(이유) | 결정 2, 수용 기준 2 |
| 대역 | Declared는 "대역 <시나리오>", NotDeclared는 표시 없음("실제 hilbench"라고 쓰지 않음), Unchecked는 "대역 여부 확인 안 됨" | 결정 2, 정해진 것, 추측 금지 |
| 늘 / 설정이 바뀐 연결 | "연동 미검증" / "다시 연결하면 적용" | 결정 2 |
| 자세히 | 실행 파일, 작업 폴더, 상태 폴더, 연결 사용 불가 이유, `failure`의 원래 문구, 끊김 이유와 최근 사건, 근거 계약 ID | 결정 2 |
| 단추 | 누를 때만 `connect`·`disconnect` 한 번. 사용 불가면 비활성과 이유, 요청 0회. 거절 이유를 바로. 끝나지 않는 close에서 "끊는 중"이 남음. Tab과 Enter·Space | 결정 2, 수용 기준 3 |
| 모델 문구 | 끊김 이유(전송 끝, 스트림 끝, driver 해제), 저장소 오류(경로·이유), 사용 불가 각 갈래, 사건 한 줄씩, 계약 ID. 더하기만. `failure.description`과 원래 오류는 그대로. `InspectionUnavailable`의 Display가 어느 갈래에서도 Debug가 아님 | 결정 3, 수용 기준 4 |
| 조립 | 같은 설정·Workspace·지식 공급과 시작 때의 `SettingsLocations`로 연결 서비스 하나. `Studio`가 보관. 시험 주입 길. 상태 항목 하나 더함, 패널·메뉴는 그대로. 시작에 프로세스·지식 조회 없음. 프로젝트를 열면 실행 서비스가 열리고 검사 패널이 같은 것을 봄. 연결 뒤 검사 가능 여부가 연결 사유를 벗어남 | 결정 5, 수용 기준 5 |
| 검사 패널 | 사용 가능 여부 줄과 자세히가 사람 문구. 갈래의 뜻 그대로. 연결 사유에 "상태 표시줄의 hilbench 항목에서 연결" 같은 안내(연결 뷰를 참조하지 않음). 경로는 Debug 따옴표 없이 | 결정 4, 수용 기준 6 |
| 바뀌는 기존 시험 | 문제 3의 셋뿐. 그 밖의 시험은 뜻 그대로. 상태 표시줄 높이 단정 그대로 | 문제 3, 그 밖의 제약 |

구현과 시험은 위와 맞는다. 다른 점은 "지시서의 문제"와 관찰에 적는다.

### 읽은 것

- 모델(`hbs_project`)
  - `ConnectionViewSnapshot::text() -> ConnectionText{status, connect_unavailable, surrogate, details}`를 더했다. 스냅샷에서 사람 문구를 만든다. 원래 오류와 사건은 스냅샷에 그대로 남는다.
  - `ConnectionStatus`, `ConnectionUnavailable`에 Display를 더했다(여섯 상태와 사용 불가 모든 갈래).
  - 끊김 이유는 전송 끝(표준 출력 닫힘·연결 소유자 해제·전송 오류), 사건 스트림 끝(마지막 전송 오류가 있으면 함께), 사건 구동기 해제다. 저장소 오류는 "상태 저장소 오류: <이유> · 경로: <경로>"다. 계약 ID는 "근거 계약 ID: …" 또는 "제공 안 됨"이다.
  - 사건은 종류마다 한 줄이다. 원문은 256자까지만 미리 보이고 제어 문자를 공백으로 바꾸며 "… (앞부분 256자)"를 붙인다. 표준 오류 바이트는 미리 보기에서만 손실 변환하고, 정확한 바이트는 스냅샷에 남는다고 주석에 적었다. 서버 요청의 응답 쓰기는 "로컬 쓰기 완료(서버 수신 여부 미확정)"다.
  - 실패의 자세히는 "<연결|끊기> 실패 원문: <description>"이다.
  - `InspectionUnavailable`의 Display에서 `{self:?}`를 없앴다. 연결·도구·바깥 변경·원천·진행 중·등록 안 됨·서비스 닫힘이 각각 사람 문구이고, 저장하지 않은 편집 두 갈래는 전과 같은 "저장하지 않은 편집 있음: 저장 후 검사"다. 도구 사용 불가 이유, 경로 문제, MCP 오류, 응답 해석 오류, 원천 오류(`RunError` 모든 갈래), 파일 오류(OS 코드 포함)의 문구 표를 모델에 두었다.
  - `InspectionUnavailable::details()`는 연결이면 연결 관찰과 사건 줄, 도구·경로면 "요청 경로: <경로> · 작업공간: <경로>"와 계약 ID 줄이다.
- 연결 항목 뷰(`hbs_view_connection`)
  - `ConnectionStatusView::new(connection, appearance, cx)`. 서비스를 관찰해 `ConnectionPresentation`을 준비한다(render 밖).
  - 요약: "hilbench <상태> · <대역 표시> · <연동 미검증 문구> · 다시 연결하면 적용 · 요청 거절: <이유>"에서 해당하는 것만.
  - 단추 셋: 연결(실행 서비스의 세션 실행 파일이 있었거나 연결됨·끊김이면 "다시 연결"), 끊기(연결됨일 때만), 자세히(펼침).
  - 단추를 누를 때만 `connect`·`disconnect`를 부르고, `Err`이면 `to_string()`을 바로 요약에 붙인다.
  - 펼침은 상태 줄 높이를 늘리지 않는 겹침 창이고, 자세히 글을 한 덩어리로 보인다. 펼침 안의 화살표·Page·Home은 스크롤, Escape·Tab은 닫기다. 앱 바인딩은 없다.
  - 아이콘은 사용 불가·끊김이 경고, 연결 안 됨이 빼기, 나머지가 정보다.
- 검사 패널: 사용 가능 여부 줄은 `error.to_string()`이고, 자세히는 `error.details()`(도구·경로면 늘, 그 밖은 펼쳤을 때) 위에 지금의 도구 목록 원문 펼치기를 그대로 둔다. 연결 사유에는 "상태 표시줄의 hilbench 항목에서 연결" 줄을 더한다. 연결 서비스나 연결 뷰를 참조하지 않는다.
- 조립(`hbstudio`)
  - `initialize`가 지식 공급 다음에 같은 설정·Workspace·지식 공급과 시작 때 얻은 `SettingsLocations`(clone)로 연결 서비스를 만든다. 제품은 `ConnectionService::new`, 시험은 `with_backend`를 주입한다.
  - `Studio._connection`이 보관한다.
  - 상태 항목 "connection"을 지식 다음에 등록한다. 패널과 메뉴는 그대로다.
  - 지식 상태 항목의 등록은 모양 객체를 clone하도록만 바뀌었다.
- 바뀐 기존 시험
  - `registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run`은 `…_connection_reason_with_run`이 되었다. 단정이 "사용 불가(연결): 연결 안 됨", 연결 안내, `run().is_some()`으로 바뀌었다(문제 3).
  - 검사 패널 시험의 세 문구(Dormant·ToolAbsent·ScriptMismatch의 Debug)가 사람 문구로 바뀌었다(문제 3).
  - `registered_command_reads_the_studio_supply_and_injected_selected_command`의 `run().is_none()`이 `is_some()`이 되었다(지시서의 문제 1).
  - `assembly_tests.rs`는 fixture 경로와 `initialize` 인자만 바뀌었다. 단정은 그대로다(diff 확인).
- 새 조립 시험 `registered_connection_opens_one_run_without_queries_and_drives_inspection_availability`
  - 시작 뒤 backend 생성 0회, 프로젝트를 열면 1회. 지식 조회 0회, 연결 0회.
  - 연결 서비스와 프로젝트의 실행 서비스가 같은 엔터티다.
  - 검사 가능 여부가 연결 사유이고 안내가 그려진다.
  - "연결" 단추를 누르면 연결 1회, "연결됨"과 대역 시나리오가 그려진다. 검사 가능 여부가 Available이고, 검사 서비스의 지식이 `Studio`의 지식과 같은 Arc다.
  - 아래 영역을 닫아도 연결이 그대로다. 프로젝트를 닫으면 실행 서비스가 놓인다.

### 변이 (review-3에서 하나씩 적용하고 그 패키지의 시험을 돌린 뒤 되돌렸다)

모델 변이는 `cargo test --locked -j 2 -p hbs_project --test connection_consumer`, 뷰 변이는 `-p hbs_view_connection --lib`, 검사 패널 변이는 `-p hbs_view_problems --lib`다. 변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37).

| # | 변이 | 결과 |
|---|---|---|
| C1 | Unchecked 대역에 표시를 붙이지 않는다 (결정 2) | 잡힘: `connection_text_tracks_six_statuses_surrogates_and_retains_raw_operation_error` |
| C2 | NotDeclared를 "실제 hilbench"로 보인다 (정해진 것) | 잡힘: 같은 시험 |
| C8 | driver 해제의 끊김 이유를 빈 글자로 (결정 3) | 잡힘: `connection_text_describes_disconnect_variants_and_all_event_shapes` |
| C12 | 자세히에서 `failure.description`을 뺀다 (결정 2·3) | 잡힘: `connection_text_covers_every_local_rejection_and_preserves_failure_evidence` 등 둘 |
| C13 | 계약 ID를 늘 "제공 안 됨"으로 (결정 2) | 잡힘: `inspection_text_covers_availability_categories_and_preserves_paths` 등 둘 |
| C15 | "끊는 중"을 "끊김"으로 (결정 2) | 잡힘: `connection_text_tracks_six_statuses_…` |
| C3 | "다시 연결하면 적용"을 빼다 (결정 2) | 잡힘: `surrogate_and_changed_setting_follow_the_same_session` |
| C4 | "연동 미검증"을 빼다 (결정 2) | 잡힘: `pointer_actions_submit_once_and_preserve_pending_close` 등 둘 |
| C5 | 사용 불가여도 연결 단추를 켠다 (결정 2, 수용 기준 3) | 잡힘: `unavailable_location_setting_and_storage_keep_reasons_and_disable_connect` 등 둘 |
| C6 | 거절 이유를 보이지 않는다 (수용 기준 3) | 잡힘: `action_failure_keeps_original_description_and_rejection_is_immediate` |
| C7 | 끊기 단추를 늘 켠다 (결정 2) | 잡힘: `pointer_actions_submit_once_and_preserve_pending_close` |
| C9 | 도구·경로 사용 불가 이유를 Debug로 (결정 3, 수용 기준 4) | 잡힘: `unavailable_reasons_are_visible_and_disable_both_actions` |
| C10 | 검사 패널의 연결 안내를 뺀다 (결정 4) | 잡힘: 같은 시험 |

모두 컴파일되었고 시험의 단정에서 실패했다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 바뀐 경로 20개, 매니페스트·lock(위), grep(위) |
| 2 | 확인됨 | 뷰 시험 일곱과 모델의 `connection_text_*` 셋(여섯 상태, 세 대역, 사용 불가 갈래, 실패 원문, 끊김 세 갈래와 사건). C1~C4·C8·C12·C13·C15 |
| 3 | 확인됨 | `pointer_actions_submit_once_and_preserve_pending_close`(연결·끊기 한 번, 끝나지 않는 close의 "끊는 중"), `unavailable_location_setting_and_storage_keep_reasons_and_disable_connect`(비활성, 요청 0회), `action_failure_keeps_original_description_and_rejection_is_immediate`, `tab_enter_space_reach_actions_and_details_without_app_bindings`. C5~C7 |
| 4 | 확인됨 | `connection_text_*` 셋, `inspection_text_covers_availability_categories_and_preserves_paths`, `inspection_text_covers_tool_and_path_rejection_variants_without_debug_names`, `file_failure_text_retains_io_cause_path_operation_and_optional_os_code`. C9 |
| 5 | 확인됨 | `registered_connection_opens_one_run_without_queries_and_drives_inspection_availability`(위), 바뀐 T108 시험 |
| 6 | 확인됨 | `unavailable_reasons_are_visible_and_disable_both_actions`(갈래별 문구, 연결 안내, 경로가 따옴표 없이, `Some("` 없음). C9·C10 |
| 7 | 확인됨 | 그 밖의 시험이 시험 병합 트리에서 통과(hbstudio 44개). `assembly_tests.rs`의 diff는 fixture와 인자뿐 |
| 8 | 확인됨 | 보고서와 `crates/hbstudio/README.md`의 15분 점검표 |
| 9 | 확인됨 | 보고서에 항목의 꼴과 문구 표, 모델 문구 표, 바꾼 시험과 이유, 조립 순서, 검사 결과 쪽 Debug의 후속 후보, 시험 수와 시간, gate 시간이 있다 |

## 결함

없음.

## 이전 결함의 상태

첫 회차라 없음.

## 지시서의 문제

1. 문제 3이 "뜻을 일부러 바꾸는 시험은 셋뿐"이라 했으나 T108의 `registered_command_reads_the_studio_supply_and_injected_selected_command`에도 `run().is_none()` 단정이 있었다. 결정 5(프로젝트를 열면 실행 서비스가 열린다)의 필연적 결과라 `is_some()`으로 바뀌었다. 같은 공급자·고른 명령·조회 3회라는 그 시험의 목적은 그대로다. 개발자가 보고서에 적었다. 결함으로 세지 않는다.

관찰(결함 아님)
1. 연결 단추의 거절 이유("요청 거절: …")는 다음 단추 동작까지 요약에 남는다. 그 사이 상태가 바뀌어도(예: 프로젝트를 연 뒤) 지난 거절이 함께 보인다. 지난 사건의 기록이라 틀린 말은 아니지만, 사용자 점검표에서 오래 남는지 함께 보면 좋다. 사용 불가면 단추가 꺼져 있어 거절은 경합에서만 생긴다.
2. 사건 미리 보기의 표준 오류는 손실 변환(대체 문자)이다. 한 줄 미리 보기에만 쓰고 정확한 바이트는 스냅샷에 남는다고 코드와 문서에 적었다. 원문 보기는 이 작업의 범위가 아니다.
3. 검사 결과 쪽의 Debug 문구(위 grep의 줄들)는 지시서의 범위 밖이고 보고서가 후속 후보 목록을 적었다.
4. `Self::Operation(error)`(동작 진행 거절)의 Display는 "<연결|끊기> 실패"뿐이고 원문은 자세히의 "실패 원문" 줄에 있다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench와 대역 실행 파일로 하는 연결, 검사, 끊김 | 시험은 T107의 `Peer`만 썼다. 대역과 실제 hilbench를 띄우지 않았다(`AGENTS.md` 3절). 보고서의 점검표가 대역 점검을 사용자 확인 필요로 넘긴다. 연결과 대역 표시는 연동 미검증이다 |
| 실제 Local AppData 아래 상태 폴더 | 시험은 `target\` 아래 가짜 자리를 썼다 |
| 실제 창: 상태 표시줄의 두 항목, 펼침의 위치와 스크롤, 높은 DPI, 좁은 창 | 시험 플랫폼만 썼다. 실행 파일을 띄우지 않았다 |
| 같은 폴더의 두 번째 실행 파일(상태 폴더 임차) | 점검표의 선택 항목. 시험하지 않았다 |
| 성능 목표 | 재지 않았다 |

## gate 출력

시험 병합 트리(main cc63458 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t114r1-gate.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor dd2cafe199ef5dae66f55a3f9dc7988a8a4094c2 HEAD
> git merge-base --is-ancestor cc6345844f02b0d74c96628fe530596dcbd59d38 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T114-connect-ui\brief.md; change-base=cc6345844f02b0d74c96628fe530596dcbd59d38
...
Running unittests src\lib.rs (target\debug\deps\hbs_view_connection-a47414d935715c3e.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
Running unittests src\lib.rs (target\debug\deps\hbs_view_problems-247c93bba1d8bd8e.exe)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.76s
Running unittests src\main.rs (target\debug\deps\hbstudio-7b396731e4ded2dd.exe)
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.70s
Running tests\connection_consumer.rs (target\debug\deps\connection_consumer-df6ee0e58490445e.exe)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 262 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.15s
...
[gate] Architecture: 23 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-906433fd195b4e128956177b457a9dd0.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate_exit=0 seconds=516`.

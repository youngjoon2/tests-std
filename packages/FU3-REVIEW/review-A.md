# FU3-REVIEW 검토 (렌즈 A: 안전·정직성·계약)
- reviewed_commit: 76d88d55d4885b4a2b0b038840f943ff359ccf9b | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

> 주도 세션이 옮김: 검토 에이전트의 마지막 메시지 본문이다.

## 수행한 검증
- **읽은 지시와 판정.** `brief.md`, `AGENTS.md`(worktree와 같은 판), `packages/BB2/judgment.md`, `packages/FR/judgment.md`의 「BB2」·「FU3」 절(J73~J82). 꾸러미별로 읽은 것:
  - BB2-FIX-FN의 `brief.md`, `fix.md`(J68·J69), `fix-2.md`(J70~J72), `review.md`, `report.md`
  - FU3-ENG의 `brief.md`, `review.md`, `fix.md`
  - FU3의 `common.md`, BB2-FN의 `review.md`(F1~F6)
- **읽은 차이.** `g2`에서 `git diff 66de98ec..76d88d55`의 렌즈 A 범위를 읽었다.
  - `hbs_cli`: `engine_control.rs`, `stage_three.rs`, `peer.rs`, `packs/command/{host,values}.rs`, `packs/command_test.rs`, `packs/projection.rs`
  - `hbs_engine_client`(`types.rs`, `events.rs`), `hbs_rpc`(`said.rs`, `lib.rs`)
  - `hbs_link`: `command.rs`, `command/{process,bind}.rs`, `words.rs`, `conformance/connection.rs`
  - `hbs_driver_std/src/load.rs`
  - `hbs_files`: `held_path.rs`, `save.rs`, `chain.rs`, `input.rs`, `limits.rs`, `lib.rs`
  - `hbs_workspace`: `documents.rs`, `made.rs`, `disk.rs`, `analysis.rs`, `bench_pins.rs`, `scenario_file.rs`, `lib.rs`
  - `hbs_assist`: `peer.rs`, `host_message.rs`, `operate.rs`, `tests/operate.rs`
  - `hbs_wire/src/operate/{facts,fact_page,test_list}.rs`와 그 시험
  - `hbstudio`의 `assembly_operate{,_act,_check,_look,_paths,_run}.rs`, `assembly_assist_review.rs`의 제안 대상, `tests/aic_f`, `tests/aic_a`
  - `hbs_runs/src/{control,lib,export,result}.rs`, `hbs_view_run/src/launch.rs`의 AI 시작 길
  - `tools/policy/layers.json`
- **대조한 계약.** `hbs_cli.md`(22.4·22.5, 「꾸러미 FU3-ENG」), `hbs_engine_client.md`, `hbs_rpc.md`, `hbs_control_mcp.md`(§3, §3.1, §4.4, §7), `hbs_files.md`, `hbs_link.md`, `hbs_driver_std.md`, `conformance.md`, `hbstudio.md`.
- **엔진 끝 코드.** `serve`/`serving`/`Ending`/`holds`의 모든 반환 길과 `main.rs`의 엔진 모드 끝 코드 매핑을 따라갔다. `Service::busy`/`connected`/`Drop`도 확인했다.
- **추가로 훑은 것.**
  - 추가된 줄에서 private 값: IP, COM, 사용자 경로, 이름
  - 환경 변수 읽기, 재시도, `unwrap_or_default`
  - Cargo.toml 변경: 없음
  - `third-party/README.md`의 절대 경로: 없음
- **돌리지 않은 것.** cargo, gate, 시험은 돌리지 않았다(지시대로).

## 수용 기준 대조
| 렌즈 항목 | 결과 |
|---|---|
| 장비 안전(AGENTS 3절) | 가드, `CheckedCall`, 무장, transport에는 변경이 없다. 시험의 팩 재허용(`bench_run::Case::patient_driver`)은 사례의 PC 저장소 자리(`self.root`)에 쓴다. 문제 없음 |
| 끝 코드와 제어 상실(J73, J75, J76) | 코드는 판정 표대로다. 표의 다섯 경우와 내부 실패는 `ending_tests`가 본다. 계약 머리 문장 하나가 코드보다 넓다(A-F6) |
| 기록 바이트 | `hbs_link`의 `Fault::kept`와 `values.rs`가 `detail`의 앞 바이트를 지닌다. 드라이버 글 변경은 계약에 적혀 있다. 문제 없음 |
| private 값과 경로 가림(FN-F1, J68, J71) | `list_packs`, `list_profiles`, `list_records`, 진단은 고쳤다. 같은 꼴의 다른 길이 남았다(A-F1, A-F4) |
| 경로의 경계(UI-F8, J69, J70, J72) | 연 핸들로 검사하고 그 핸들로 읽는다. 시험이 있다. 거부 이유가 까닭을 말하지 않고, 링크가 아닌 재분석 지점까지 거부한다(A-F2). 벤치 실행의 파일 이름이 바뀌었다(A-F3) |
| 롤백 데이터 손실(FN-F2) | 같은 핸들에 delete-on-close를 건다. 시험이 있다. 해결 |
| 쪽 조회(FN-F3)와 백그라운드 조회(FN-F4) | 단독 쪽, `truncated`, `<필드>_count`, `next_offset` 전진을 시험이 본다. 조회는 백그라운드다. 해결 |
| 삼킨 오류, 재시도, fallback, 새 설정 | 새 설정·환경 변수·재시도는 없다. 엔진 내부 실패는 이제 stderr에 말해진다. 기본값 채우기 하나가 있다(A-F7) |
| 계약 문서 | 새 공개 표면 몇이 계약에 없고, 한 줄은 낡았다(A-F5) |

## 결함

**A-F1 [차단] 앱이 지은 이유 글 가운데 일부가 아직 호스트 절대 경로를 에이전트에게 준다**
- **위치.**
  - `crates/hbstudio/src/assembly_operate_look.rs:101`: `get_record`가 기록을 읽지 못하면 `ResultsError::message_in`
  - `assembly_operate_look.rs:740`: 테스트 id 조회 실패. `ExportFailure::Input`과 그 `ResultsError` 원인
  - `crates/hbstudio/src/assembly_operate_act.rs:522`, `:612`: `export_record`의 읽기와 실패. `ExportFailure::message_in`
  - `assembly_operate_act.rs:39-41`: `file_error`. `import_test`/`export_test`의 `FileError::Read`
- **어긴 요구.**
  - 계약 59 §7 「앱이 지은 글에 프로젝트 밖의 절대 경로를 싣지 않는다」, 「프로젝트 안의 파일을 상대 경로로」
  - 판정 FN-F1(차단, private 값)과 J68: 앱이 지은 글에는 경로 대신 자리의 역할 이름
- **실패 방식.**
  - **상황.** 열린 폴더가 프로젝트의 하위 폴더다. 프로젝트 파일은 상위에 있다(`find_project`가 위로 찾는다). 실행 기록은 `<상위>\.hbstudio\runs\<id>`에 있다(`hbs_workspace::run_folder` → `run_folder_place`). 그 기록 하나의 `run.jsonl` 끝 줄에 LF가 없거나 읽기가 실패한다.
  - **`list_records`.** 그 기록의 `unreadable`은 역할 「Run record」/「실행 기록」이다(`fact_location`).
  - **`get_record {id}`.** 같은 기록에 대해 `could_not_perform` 이유가 `쓸 수 없음(<상위 폴더의 절대 경로>\.hbstudio\runs\<id>\run.jsonl · …)`다. 열린 프로젝트 밖의 절대 경로이고 사용자 폴더 이름이 든다.
  - **열린 폴더가 프로젝트 자신일 때.** 같은 이유에 프로젝트 안 파일의 절대 경로가 실린다. 기대는 상대 경로다.
  - **같은 꼴의 다른 길.**
    - `get_record`의 입력 사본을 읽지 못함(입력 사본 경로)
    - `export_record`의 `InsideRecord`: 물리 대상 경로와 기록 폴더
    - `export_record`의 `Write`: 대상과 남은 임시 파일
    - `export_record`의 `Input`
    - `import_test`·`export_test`의 읽기 실패: `HeldPath`의 물리 이름 `\\?\…`. 절대 경로 `source`를 연결 이름으로 주면, 에이전트가 주지 않은 연결 대상의 위치가 나간다.
  - **기대.** 이 글들도 `list_records`처럼 프로젝트 안은 상대 경로, 밖은 역할 이름이다. 시스템 원인은 그대로 둔다.
  - **시험.** 이 길들을 보는 시험이 없다. `tests/aic_f/same.rs`의 `an_unreadable_record_is_listed_with_its_reason`는 `list_records`만 본다.

**A-F2 [주요] 경로 검사가 연결점이나 확인 중의 바뀜을 거부할 때 까닭을 말하지 않고, 링크가 아닌 재분석 지점도 거부한다**
- **위치.**
  - `crates/hbs_files/src/held_path.rs:100-101`(조상의 재분석 지점), `:106`(부모의 최종 이름이 바뀜), `:112`(파일의 부모가 다름), `:77`, `:89-90`, `:119`
  - `crates/hbstudio/src/assembly_operate_paths.rs:234`, `:283`
- **어긴 요구.**
  - UI-F8 판정: 연결점으로 밖을 가리키는 경로는 거부하고 이유를 보인다
  - 정직성 7: 쓸 수 없음(이유)
  - 같은 파일의 F10 시험 `a_failure_names_the_argument_and_the_systems_text`가 지키는 「OS의 글이고 Rust 이름이 아니다」
- **실패 방식.**
  - **(a) 이유 글.** 위 자리는 `io::Error::from(ErrorKind::InvalidInput)`을 돌려준다. `system_text`는 그 `Display`를 시스템의 글로 싣는다. 그래서 두 언어 모두 이유가 `경로를 확인하지 못함 {path}: invalid input parameter` / `Could not check the path {path}: invalid input parameter`다. 운영체제의 글이 아닌 Rust `ErrorKind`의 글이다. 무엇 때문인지(조상의 재분석 지점, 검사 중 이름이 바뀜)도 말하지 않는다.
  - **(b) 거부 범위.** `physical`은 OS가 푼 최종 이름이라 심볼릭 링크와 정션은 이미 풀려 있다. 그래도 조상 검사는 `FILE_ATTRIBUTE_REPARSE_POINT`가 선 디렉터리를 모두 거부한다. 남는 것은 링크가 아닌 재분석 지점이다: 클라우드 동기화 폴더의 자리 표시자 디렉터리, 볼륨 마운트 지점 같은 것. 그런 폴더 아래 프로젝트에서는 프로젝트 경로 인자를 받는 모든 조작이 (a)의 글로 거부된다(`open_document`, `get_diagnostics`, `start_simulation`, `save_document` 들). 그 경로들은 프로젝트 밖으로 나가지 않는다.
  - **기대.** 프로젝트 밖으로 이끌지 않는 재분석 지점은 받는다. 거부하는 경우는 그 까닭을 보인다.
  - **근거의 수준.** (b)는 코드로 추론했다. 그런 폴더의 속성은 관찰하지 않았다.

**A-F3 [주요] AI가 시작한 벤치 실행은 실행 요청의 파일이 물리 이름이라 `get_run`의 `file`이 파일 이름만 된다**
- **위치.**
  - `crates/hbstudio/src/assembly_operate_run.rs:996`(`start_bench_card`): `let file = selected.path().to_owned()`
  - 시뮬레이션 시작(`:244`)은 검사가 준 작업공간 이름(`Checked::names`)을 쓴다
  - `crates/hbs_runs/src/lib.rs:196`: `RunChoices::selected_file`, "Only the engine handoff uses it"
  - `assembly_operate_look.rs:470-474`, `:624`: `get_run`의 `file`
- **어긴 요구.** 계약 59 §3.1 `get_run`의 `file`(프로젝트 경로), §3의 경로, 정직성 1(틀린 값). base는 `project_path(&root, &start.file)`로 작업공간 이름을 줬다.
- **실패 방식.**
  - `start_bench_run {"file": "tests/a.hbt"}`로 시작한 실행의 `RunRequest.file`은 `\\?\C:\…\tests\a.hbt`다.
  - `get_run`의 `named`에서 `project_path_of(<작업공간 이름의 뿌리>, <\\?\ 이름>)`의 `strip_prefix`가 실패한다(접두어가 `Disk`와 `VerbatimDisk`로 다르다). 그래서 파일 이름으로 내려가 `"file": "a.hbt"`가 된다. 이 꼴은 프로젝트 밖 파일에 쓰는 것이다.
  - 같은 파일을 `start_simulation`으로 시작하면 `"tests/a.hbt"`다. 에이전트가 이 값을 프로젝트 경로로 다시 쓰면(`get_diagnostics {"file": "a.hbt"}`) `프로젝트에 없는 파일`이 된다.
  - 사람의 「마지막 실행 다시」도 그 물리 이름을 물려받는다.
  - **기대.** 실행 요청의 파일은 작업공간 이름이고, 물리 이름은 엔진에 넘길 때(`selected_file`)만 쓴다.
  - **시험.** 이 경우의 시험이 없다.

**A-F4 [경미] `get_diagnostics`의 층 이유가 프로젝트 안의 입력도 역할로만 말하고, 한 갈래는 절대 경로를 그대로 싣는다**
- **위치.** `crates/hbstudio/src/assembly_operate_check.rs:80-92`(`layer_line`), `crates/hbs_workspace/src/analysis.rs:1640-1646`
- **어긴 요구.** 계약 59 §7: 프로젝트 안의 파일은 상대 경로, 외부 자리는 역할 이름
- **실패 방식.**
  - **(a) 역할로만 말함.** `layer_line`의 `show`는 경로를 보지 않는다. DUT 프로필 사슬의 프로젝트 안 층(`duts/base.dut.toml`)이나 열린 뿌리의 `hbstudio.toml`도 `Profile input`/`프로필 입력`, `Project file`/`프로젝트 파일`로 바뀐다. 에이전트는 어느 파일인지 알 수 없다. 같은 사실을 `list_profiles`의 `unreadable`은 상대 경로로 준다.
  - **(b) 절대 경로.** `profile_problem_cause`의 `ProcedureProblem::NotUnicode { path }` 갈래만 `show`를 거치지 않고 `path.display()`다. 그 갈래가 나면 `not_run`에 절대 경로가 실린다. 유니코드가 아닌 경로에서만 닿는다.

**A-F5 [경미] 새 공개 표면이 계약 문서에 없고, 한 줄은 낡았다**
- **위치.** `docs/interfaces/hbs_files.md`, `hbs_workspace.md`(2037행), `hbs_runs.md`, `hbs_wire.md`
- **어긴 요구.** 계약 문서가 공개 표면을 적는다(`AGENTS.md` 9절: 계약 문서와 골격).
- **실패 방식.**
  - 계약에 없는 표면:
    - `hbs_files`: `HeldPath`(`open`/`reader`/`is_file`/`parent_exists`/`existing`/`path`), `save_selected`, `read_limited_file`, `delete_on_close`, `InputError::message_with_paths`, `ChainError::message_with_paths`
    - `hbs_workspace`: `Documents::open_selected`/`save_selected`/`create_selected`/`selected_document`, `scenario_file::read_held`, `layer_reason_with_paths`
    - `hbs_runs`: `ResultsError::message_with_paths`, `RunChoices::selected_file`
    - `hbs_wire`: `operate::TestListPage`
  - `hbs_workspace.md` 2037행은 아직 `saved_bench_devices(bench: &Path)`다. 코드는 `saved_bench_devices(bench, shown)`이고 오류 글의 경로가 `shown`이다.
  - 핸들의 공유 방식(`FILE_SHARE_READ`만)과 유지 기간 같은 동작이 크레이트 계약 어디에도 없다. 계약 59 §4.4의 한 문단만 있다.

**A-F6 [경미] `hbs_cli.md` 22.5 머리 문장이 코드보다 넓다**
- **위치.** `docs/interfaces/hbs_cli.md` 22.5 「엔진 모드의 종료 코드」 머리, `crates/hbs_cli/src/engine_control.rs`의 `serve`/`serving`
- **어긴 요구.** 계약 글이 코드의 사실과 같다.
- **실패 방식.**
  - 머리 문장: 「제어 상실이나 내부 실패가 끊은 실행의 접힌 끝 코드가 4면 엔진의 끝 코드도 4다」
  - 코드: `Ending::finished`는 `lost.is_some()`일 때만 불린다. 표의 마지막 줄도 「제어 상실이 끊은 실행」만 적는다.
  - 결과: 실행이 진행 중이고 제어 상실이 없을 때 내부 실패로 `serving`이 `Err`로 돌아오면(예: 순서가 어긋난 실행 갱신의 `failure(...)?`), 그 실행의 접힌 코드는 읽히지 않고 엔진은 2로 끝난다. 시뮬레이션 실행이면 프로세스가 끝나며 기록이 미완으로 남는다.
  - 기대: 문장과 표와 코드가 같은 경계를 말한다.

**A-F7 [경미] 코드 명령 적합성의 거부 글이 없는 엔진 글을 빈 글로 채운다**
- **위치.** `crates/hbs_cli/src/packs/command_test.rs:303`: `refused.text.as_deref().unwrap_or_default()`
- **어긴 요구.** 정직성 6: 없는 것은 없다고 보인다. 기본값으로 바꾸지 않는다.
- **실패 방식.** 엔진의 거부 `Detail`에 `text`가 없으면, 콘솔 글은 `callback arguments refused (<kind>): ` / `콜백 인자를 거부했다(<kind>): `로 콜론 뒤가 빈다. 기대: 글이 없음을 그대로 보이거나 꼴에서 뺀다. base의 `Debug` 꼴은 `text: None`으로 그 사실을 보였다.

## 계약의 문제
- **「열린 프로젝트」의 뿌리.** 프로젝트 파일이 열린 폴더 위에 있을 때 무엇이 뿌리인지 계약 59가 말하지 않는다. 코드는 일관되게 열린 폴더를 뿌리로 친다(`PathRules.project`, `fact_location`의 「Run record」, J71의 「열린 폴더 위로 프로젝트 파일을 찾다」). 그래서 상위 폴더의 실행 기록과 프로젝트 파일은 「프로젝트 밖」이다. A-F1의 차단 등급은 이 해석에 기댄다. 계약 59 §3과 §7에 그 경계를 적을지 주도 세션의 확정이 필요하다.
- **링크가 아닌 재분석 지점.** 계약 59 §4.4는 연결점(심볼릭 링크, 정션)만 말한다. 그 밖의 재분석 지점(A-F2 (b))을 받을지 거부할지 정하지 않았다.

## 확인하지 못한 것
- cargo, gate, 시험을 돌리지 않았다. 모든 결함은 코드를 읽어 추론한 것이고 관찰하지 않았다.
- A-F2 (b)의 전제는 실물로 확인하지 않았다. 확인하지 않은 것: 클라우드 동기화 폴더의 디렉터리가 재분석 지점 속성을 지니는지, 마운트 지점이 최종 이름에 나타나는지.
- 부모 디렉터리 핸들에 대한 가정도 확인하지 않았다. 그 핸들은 `FILE_READ_ATTRIBUTES`만 연다. NTFS가 그런 핸들만으로 조상 디렉터리의 이름 바꾸기를 막는지는 보지 않았다. 계약 59 §4.4와 `held_path.rs`의 주석이 "이름을 안정시킨다"고 하는 근거다.
- A-F3의 효과 가운데 보지 않은 것: 실행 패널 표시와 기록 머리에 무엇이 남는지(렌즈 B와 기록 쪽 코드)는 읽지 않았다. `get_run`의 `file`만 따라갔다.
- 앱 쪽 크레이트가 새 끝 코드를 받는 길을 돌려 보지 않았다: `hbs_station`의 `SessionEnd`, `hbs_view_run`의 `end_session`. 판정 J73·J75와 FU3-ENG 검토가 본 범위를 넘어서 읽지 않았다.
- 렌즈 B, C, D 쪽은 보지 않았다: 화면, 시험의 질과 도구(`tools/`, `ops/`, `third-party/`), 설명서와 기능 사양서와 코드 지도와 이어받기 안내.

REVIEW FU3-REVIEW-A 76d88d55d4885b4a2b0b038840f943ff359ccf9b verdict=수정 필요

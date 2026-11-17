# T082 r3 보고
- Instruction-Rev: 13
- task: T082-script-model | round: 3 | status: done
- branch: task/T082-script-model | commit: c9dce633d6dd43b5682f9e89c148e845c532f57b | gate: PASS

## 변경 요약

T082 F3-A 모델을 구현했다. r3 결정대로 기존 `DocumentSnapshot`과 CSV 소비자는 그대로 두고, 형식 문서를 `OpenAuthoring`·`AuthoringSnapshot`으로 분리했다. 처음부터 진단이 있는 형식도 원천을 열고 고치며 저장할 수 있고, 현재 계획은 명시적인 오류 상태다. 빈 문서나 낡은 CSV로 대체하지 않는다.

- 새 `Project::open_source`가 `.hbtc`(ASCII 대소문자 무시)를 형식 엔터티로, 다른 확장자를 기존 CSV 엔터티로 연다. 형식 전용 열기·목록·닫기와 `OpenedSource`의 공통 dirty/saving 조회를 추가했다.
- 형식 편집 묶음·undo/redo·저장·감지·재읽기를 직렬 worker와 개별 receipt/event로 연결했다. 저장 중 편집은 계속되며 저장한 입력과 현재 상태를 구분한다.
- 생성 계획에는 T083의 `GeneratedDocument<LineId>`를 사용한다. source revision을 포함한 stamp로 계획·선택·계산의 현재성을 구분한다.
- 원천과 생성 CSV의 상태·저장 결과를 분리했다. 명시적 생성은 원천 stamp와 관찰한 CSV에 묶인 미리보기만 반영한다.
- CSV 가져오기의 원천·raw·이유·첫 생성 차이·변화 종류·대상 존재 상태를 미리 보여 주고, 수락 후 새 `.hbtc`와 CSV를 순서대로 쓴다. 부분 실패는 원천을 남기고 명시한다.
- 파일 계층에 `observe_file`·`create_file`을 추가했다. 기존 교체 저장은 같은 구현을 바이트 입력으로 공유하며 기존 공개 `save_file` 서명은 유지한다.
- 접점 문서 §15와 §1·4·5의 새 파일 계약을 작성했다. hbs_script 문서는 §5 제목의 구현 링크 한 줄만 바꿨다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 수정은 hbs_project 및 허용된 두 접점 문서뿐. 기존 공개 서명·DocumentSnapshot 불변, 뷰·실행 파일·Workspace 변경 없음. 기존 시험과 최종 gate 통과 |
| 2 | `separate_opening_dispatches_extensions_and_keeps_initial_invalid_source_without_a_plan`: 혼합 확장자, CSV 분기, 초기 형식 오류, 비 UTF-8 열기 실패. `authoring_fixture_keeps_bom_mixed_endings_raw_and_edit_locality_through_save`: 원천 BOM·혼합 끝·raw·끝 줄바꿈 없음과 편집 국소성 |
| 3 | `source_batch_history_and_quote_only_changes_invalidate_stamps_without_changing_csv`, `queue_rechecks_source_stamp_and_rejects_csv_edit_proposal_and_slot_command`: 묶음 한 번 undo, redo, 무변경·낡은 기준 거절, 큐 대기 뒤 기준 재검사 |
| 4 | 생성 fixture의 모든 구조 행 WindowTime 300과 400 기대 CSV를 직접 단정. `current_plan_disappears_on_error_and_last_derived_result_remains_stale_until_repaired`, 초기 오류 열기 시험. DerivedModel은 유효 생성 CSV에 기존 calculate_analysis를 그대로 사용 |
| 5 | `generated_identity_tracks_moves_insertions_deletion_undo_and_shared_selection`, `identical_raw_moves_and_reload_have_distinct_identity_lifetimes`, `script_generation_contract`의 4개 시험: 구조·raw의 ID 유지, 이동, 신규·삭제·undo/redo와 공유 선택 |
| 6 | 같은 tc 값의 인용만 바꾼 뒤 CSV는 같아도 SourceStamp와 생성 계획 RevisionStamp 모두 Stale. 실제 source_revision getter도 단정 |
| 7 | CSV Edit·실제 로컬 Proposal·SlotPreview를 각각 Rejected로 확인하고 원천·stamp 불변을 단정. 원문 치환으로 우회하지 않음 |
| 8 | `artifact_observations_and_save_preserve_nonmatching_outputs`: 일치·내용 다름·줄바꿈만 다름·없음·폴더. 초기 오류/진단 저장 시험에서 기준 생성 불가도 확인 |
| 9 | 상태별 Save 시험, `source_conflict_stops_both_writes_and_csv_failure_reports_partial_success`, `source_readonly_failure_and_failed_reload_preserve_history_and_baseline`, `saving_diagnostics_keeps_source_and_requires_explicit_csv_generation_after_repair`: 두 파일 성공·건너뜀·원천 충돌·원천 쓰기 실패·CSV 읽기 전용 부분 실패·진단 저장·기준 유지 |
| 10 | `generation_preview_binds_source_and_disk_and_creates_only_missing_outputs`: 실제→새 바이트, 원천 Stale, 디스크 Conflict, 명시적 덮어쓰기, 부재 생성, 비 UTF-8 CSV의 정확한 줄 차이. 진단이면 preview 없음은 계획 오류 시험 |
| 11 | `import_tests`의 문서 02 예시·정규화·거절·부분 실패·프로젝트 수명·기존 CSV 감지 시험과 Windows의 `import_rechecks_original_csv_after_verified_source_creation_and_preserves_both_observations`. 원천 생성 뒤 CSV가 바뀌는 결정적 순서도 검증 |
| 12 | Windows 새 파일 시험 3개: 생성 후 실제 바이트·ID 확인, 이름 점유·폴더·잘못된 경로 거절, 검증 실패 시 자기 파일 정리, 바뀐 타인의 파일은 삭제하지 않고 원인 보존 |
| 13 | `save_retains_input_while_edits_continue_and_open_deduplicates_after_publication`: 형식 dirty/saving과 공통 OpenedSource 조회, 저장 중 편집·중복 Save/Reload 거절, 저장 후 새 편집 미저장. r3 결정에 따라 T073 화면 연결 자체는 F4 |
| 14 | 아래 설계·실패 표·비용·접점과 문서 §15에 기록 |
| 15 | hbs_project 단위 176개 PASS(2.60초), 생성 계약 통합 4개 PASS(0.00초). r3 신규 단위 26개(형식 21·Windows 4·파생 계산 1). 전체 workspace gate 278.9448037초 PASS. 범위·도구체인·의존 검사 포함. 최종 작업 트리 clean |

## 설계 결정과 이유

### r3 결정 1~3과 열기 경로

`Project::open`·`OpenDocument`·`DocumentSnapshot`은 기존 CSV 표면으로 유지했다. 형식 인식은 **추가한** `Project::open_source`가 담당하며 반환은 `OpenedSource::{Csv, Authoring}`다. 형식만 다룰 때는 `open_authoring`을 쓴다. 기존 Workspace의 visible과 원문·탐색·다이어그램·실행 파일의 타입을 바꾸지 않았다.

Project 안에 형식 엔터티 목록을 따로 소유하고, 기존 파일 작업 토큰·지식 공급·SelectionModel을 함께 쓴다. 현재 공유 선택 접점은 stamp와 `Arc<hbs_doc::Document>`를 받으므로 **유효한 생성 계획**을 그대로 연결할 수 있었다. Workspace가 형식 화면을 소유하게 만드는 일은 F4이며, 이번 모델에는 화면 연결 없이도 열기·이력·저장·선택을 시험할 표면이 있다. B3 차단은 발생하지 않았다.

화면의 닫기 확인에 필요한 dirty/saving은 형식 snapshot과 `OpenedSource`에서 제공한다. 형식 화면·닫기 UI가 이미 연결됐다고 주장하지 않는다. r3의 “형식 문서를 화면에 보이는 일은 F4”를 따른다.

### 현재 계획의 부재와 저장 기준

`AuthoringSnapshot.source`는 항상 읽은 UTF-8 원천이다. `plan: Result<Arc<GeneratedPlan>, Arc<PlanError>>`는 현재 revision의 생성 계획 또는 원천 진단·대응 실패다. 초기 `tc\n`도 열리고 진단의 원문·행 위치를 보존한다. 초기 오류에는 DerivedModel도 없다.

이후 원천에 오류가 생기면 현재 plan은 Err이고 DerivedModel 입력을 suspend한다. 마지막으로 적용한 결과는 원래 stamp 그대로 남으며 last_freshness는 Stale이다. 진행 중이던 이전 계산도 적용하지 않는다. 그 작업이 끝나 idle이 되는 변화까지 알린다(`suspended_input_discards_inflight_result_and_notifies_idle_without_empty_analysis`).

`saved_source`와 `saved_plan`을 분리했다. 저장 원천에 오류가 있어도 정확한 저장 바이트·dirty 기준은 필요하고, 그 원천이 생성되지 않는 사실도 따로 유지해야 하기 때문이다. saved_plan은 저장 원천으로 생성한 결과이며 **디스크 CSV의 내용이 아니다**. 손으로 바뀐 CSV를 새 기준으로 채택하지 않는다.

### SourceStamp와 기존 RevisionStamp

원천은 `SourceStamp(DocumentId, EditorId, hbs_script::Revision)`로 추적한다. 이 값은 CSV가 한 번도 생성되지 않았어도 존재하므로 형식 편집·미리보기의 기준 검사에 쓸 수 있다.

유효 생성 계획은 기존 RevisionStamp에 `source_revision`을 더해 공유 선택·DerivedModel에 넘긴다. `new`와 `revision() -> hbs_doc::Revision`은 그대로다. 새 필드는 동등성·Hash·freshness에 들어가며 getter를 제공한다. 인용만 바뀌거나 동일 raw 줄이 이동하여 CSV 바이트가 같아도 원천 revision이 달라 낡음이 된다.

GeneratedDocument는 CSV 편집 이력이 없다. 첫 **실제 유효 생성 문서**에서 얻은 초기 읽기 revision을 기존 CSV revision 칸에 유지하고 실제 변경은 source_revision으로 구분한다. CSV가 없는 초기 상태를 r0·빈 문서로 대신하지 않는다. 따라서 SourceStamp와 유효 계획 stamp를 분리했고, `revision()` 하나를 형식 현재성의 근거로 쓰면 안 된다고 문서화했다.

### r2 결정 1·2: 행 ID와 수명

매 생성의 `GeneratedCsv.map.csv_to_source` 전체를 그 원천의 line_id에 연결하여 `GeneratedDocument<LineId>`에 넘긴다. raw·미확정·주석·빈 줄도 포함하며 헤더만 None이다. 대응할 source_line은 있는데 ID가 없으면 PlanError다.

하나의 형식 EditorId에서 처음 유효한 생성 때 하나의 생성 수명이 시작한다. 편집·undo/redo·오류 구간·저장·명시적 생성·외부 변경 **감지**로 수명을 끊지 않는다. 같은 키의 최초 RowId가 복원되며 신규 키가 이를 물려받지 않는다. 명시적 Reload 성공과 문서 재열기만 새 수명이고 Reload 실패는 기존 상태를 유지한다. 짝 표를 자동 절단하지 않는다. 메모리는 이 수명에서 한 번이라도 ID를 받은 키 수에 비례한다.

유효 계획은 기존 공유 선택에 게시한다. 오류 중에는 해당 문서의 진행 중 선택/위치 조회를 중단하고 과거 선택과 그 검사 당시 stamp를 보존한다. 과거 Present/Missing을 현재 오류 revision의 사실로 읽지 않도록 현재 plan 존재를 먼저 확인하는 소비 규칙을 문서화했다. 새 Presence 값이나 빈 문서가 필요하지 않았다.

### 저장 순서와 실패 갈래

Save는 캡처한 원천의 기준을 검사한 다음 기존 CSV 상태를 관찰하고 원천을 저장한다. 원천 저장 성공·현재 생성 성공·저장 전 CSV Matches를 모두 만족할 때만 CSV를 쓴다. 내부 바이트 함수로 기존 ReplaceFileW·백업·검증 절차를 공유하여 형식 문법을 CSV 문서 모델로 재직렬화하지 않는다.

| 분기 | 결과와 보존 |
|---|---|
| 원천 바깥 변경/저장 실패 | CSV 쓰기 없음. source 오류와 Skipped(SourceSaveFailed). 기존 저장 기준과 dirty 유지 |
| 원천 저장 성공·현재 진단 | 원천 기준 갱신, saved_plan은 오류. CSV Skipped(Plan), 원래 CSV 유지 |
| 기존 CSV 다름/없음/확인 불가 | 원천만 저장. CSV Skipped(Artifact)에 저장 전 상태·이유 |
| 원천 성공·CSV 쓰기 실패 | source Saved와 CSV Written(Err) 동시 반환. 원천 저장 기준은 갱신, 실제 산출물 재관찰 |
| 두 파일 저장·검증 성공 | 각각의 Saved와 remaining_backup 보존. 실제 생성 CSV 바이트 확인 |
| 저장 도중 새 편집 | 저장 입력만 기준으로 채택. 새 원천과 이력은 유지, 캡처한 원천과 다르면 dirty=true |

두 파일의 저장이 함께 원자적이라고 주장하지 않는다. 원천 dirty와 CSV 산출물 불일치는 별개다. 진단 저장 뒤의 첫 정상 저장도 이전 기준의 생성 불가 때문에 CSV를 건너뛰며 그 마찰을 자동 우회하지 않는다.

### 명시적 생성·가져오기와 차이

GenerationPreview는 private 필드의 source stamp·CSV DiskSnapshot·정확한 새 바이트를 소유한다. Generate는 preview만 받으며, source 변경은 Stale, CSV 변경은 Conflict다. 없는 출력은 create_new로만 만든다. 명시적 생성은 원천을 자동 저장하지 않는다.

ImportPreview도 프로젝트 수명과 원래 CSV 관찰·정확한 원천/생성 바이트에 묶인 읽기 전용 값이다. 대상 원천이 있으면 쓰지 않는다. 원래 CSV를 먼저 재검사하여 이미 낡았으면 생성 전에 거절하고, 새 원천 생성·검증 후 CSV 교체 직전에도 기존 저장 절차로 다시 검사한다. 그 두 단계 사이 외부 변경은 검증된 원천을 남긴 부분 실패로 반환한다. 가져온 원천을 자동 열거나 실패 원천을 지우지 않는다.

ByteDiff는 비 UTF-8 디스크 바이트도 보존한다. 부재(None)와 빈 파일을 구분하며, BOM은 물리 줄과 별개 변경이다. 동일한 앞·뒤 물리 줄을 제외한 가운데를 한 변경 구간으로 보여 준다. 최소 LCS 목록이라는 주장은 없지만 표시한 범위를 적용하면 정확한 새 바이트가 된다. 첫 가져오기처럼 모든 줄의 인용·줄바꿈이 달라질 때도 비용·보조 메모리가 선형이고 제곱 행렬이 필요하지 않아서 이 방식으로 정했다. 작은 BOM·혼합 끝·비 UTF-8 입력 100쌍에 전체 차이 반영 시 정확한 목표 바이트를 재현하는 것을 검증한다.

첫 가져오기 변화는 별도로 BOM 제거, LF화, 인용, 주석 앞 공백, 헤더 이동의 종류와 원래 줄 번호를 제공한다. preamble의 raw·주석·빈 줄이 헤더 뒤로 이동하는 실제 바이트도 diff에 그대로 있다.

### 성능 측정

| 작업 | 입력 | 한 번의 관찰 |
|---|---|---|
| Description 편집 제출 → 새 계획 게시 | 형식 10,000줄, 90,007바이트 | 171.984ms |
| 가져오기 미리보기 | CSV 10,000행, 178,945바이트 | 161.537ms |

명령: `cargo test -p hbs_project -j 2 --locked --offline measure_t082 -- --nocapture`. 두 시험은 같은 실행기의 기본 스케줄로 실행했고, 2 passed / 0 failed, 0.36초였다.

측정은 Windows/MSVC Rust 1.98.1의 debug test profile, 창 없는 TestAppContext다. 입력 준비·파일 만들기·초기 열기는 타이머 밖이다. 편집 시간은 한 Description 편집 제출부터 새 계획 게시·현재성 확인까지다. 가져오기는 CSV 파일 읽기·import·생성·차이·대상 관찰·preview 반환을 포함한다. 단일 시험 실행 관찰이며 시간 통과 조건을 두지 않았다. release·실제 UI 프레임·hilbench 성능으로 일반화하지 않는다.

## gate 출력

명령은 지정된 gate 그대로다. `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`. cargo는 한 번에 하나, gate와 직접 시험 모두 `-j 2`다.

첫 gate는 PASS(322.7900653초)였다. 이후 파생 계산 정지 완료 통지·새 파일 실패 시험·BOM 차이를 보완한 두 번째 gate는 새 경로 시험 하나로 FAIL(246.3124701초)했다. 시험의 `PathBuf::join`이 verbatim Windows 경로의 `..`를 미리 정리하여 정상 경로를 API에 전달한 것이 원인이었다. `OsString`에 경로를 붙여 부모 이동 표기가 남은 입력을 전달하도록 수정했다. 파일 API는 바꾸지 않았고 해당 시험은 다시 PASS했다. 사용하지 않는 ImportError 변형도 제거한 뒤 최종 gate를 실행했다.

두 번째 gate 실패 출력:

```text
---- windows::tests::authoring::new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced stdout ----

thread 'windows::tests::authoring::new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced' (46064) panicked at crates\hbs_project\src\windows\tests\authoring.rs:18:5:
assertion failed: matches!(crate::create_file(&tree.root.join("outside/../new.csv"),
    b"bad path"), Err(SaveError::Failed { cause, .. }) if cause.kind ==
    FileErrorKind::InvalidPath)


failures:
    windows::tests::authoring::new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced

test result: FAILED. 175 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.67s

error: test failed, to rerun pass `-p hbs_project --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
T082 r3 gate seconds: 246.3124701
```

최종 gate의 hbs_project 시험 결과:

```text
     Running unittests src\lib.rs (target\debug\deps\hbs_project-7f1795dfe44e0b7a.exe)
test result: ok. 176 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.60s
     Running tests\script_generation_contract.rs (target\debug\deps\script_generation_contract-65428bb1d54820ce.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

최종 gate 마지막 요약부:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-da3a0a3a937e46158860e7f9fa547f75.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T082 r3 gate seconds: 278.9448037
```

## 접점

- `docs/interfaces/hbs_project.md` §15(저작 형식 문서), §1·4·5(새 파일 생성·실패). `hbs_script.md` §5 제목의 링크 한 줄.
- 새 표면: `Project::open_source/open_authoring/authoring_documents/close_authoring/close_source/preview_import/apply_import`, `OpenedSource`, `OpenAuthoring`, `AuthoringSnapshot`, `SourceStamp`, `GeneratedPlan`, 계획·산출물·저장·미리보기·가져오기 결과 타입, `observe_file/create_file`.
- 기존 공개 서명은 유지. RevisionStamp에 source_revision, DerivedModel에 suspend/has_input, SelectionModel에 해당 문서의 계산 중지 표면만 추가.
- F4 소비 fixture: `hbs_project::fixtures::{AUTHORING_SOURCE, AUTHORING_CSV}`. 명시적 BOM·혼합 줄바꿈·raw·끝 줄바꿈 없음과 정확한 기대 바이트를 모델 시험이 확인한다. 실제 호출 예제는 `src/authoring/tests.rs`와 그 하위 import_tests/lifecycle_tests다.
- F3-B는 같은 snapshot의 `plan.csv.map/rows`, `plan.source_lines`, `source.line(id)`를 사용한다. 생성 위치가 현재와 다른 원천 revision의 줄에 붙지 않도록 두 stamp와 대응표 수명을 함께 읽어야 한다.

## 지시서와 다른 점, 남은 것

- r3 결정으로 최초 brief의 `DocumentSnapshot.document`에 형식 계획을 넣는 경로를 대체했다. 기존 Project::open/Workspace 반환 타입 대신 추가 open_source가 두 종류를 분기한다. 기존 소비자는 변경하지 않았다.
- r3의 허용 선택에 따라 원천 전용 SourceStamp와 유효 계획의 기존 RevisionStamp를 분리했고, 저장 원천과 저장 계획도 분리했다.
- 형식 화면·탐색 목록·T073 화면의 형식 연결은 F4다. 형식 슬롯 명령·외부 위치 이동·실행 기록·Wait 경고는 F3-B다. 이번 모델의 거절과 설명 문서에 그 경계를 보인다.
- 실제 Windows 파일 API의 검사와 교체 사이 외부 경쟁·조상 이동 등의 기존 한계는 그대로다. 새 파일 검증 실패도 자기 ID가 확인되는 파일만 정리하고 다른 ID이면 정리 오류를 남긴다.
- 실제 데스크톱 입력·화면 읽기·창 목록 조회는 하지 않았다. 이번 작업은 모델 시험으로 확인하는 범위다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

r3에서는 manifest·lock을 바꾸지 않았다. 새 기준 bb939e1 대비 전체 작업의 차이는 r1에서 승인된 `hbs_project -> hbs_script` 경로 의존과 lock 연결 한 줄씩뿐이다. 외부 패키지·외부 코드 반입·새 환경 변수·설정·fallback 경로 없음. 새 파일 절차는 같은 패키지의 기존 Windows 파일 함수와 승인된 windows API를 재사용한다.

r3 rebase 없음. 지정된 r2 `7ee5dc57132d4cecab4ac2775c4cc1c272e75369`에 이어 커밋했다. r2에서 수행한 rebase의 이력은 r1 원본 `e7cfbd85984f85716d4fc84f2e2a86f8be68f22f` → 기준 `bb939e11f62a2dff082be0e66c18fb477638aba2` 위 `5b1123a74567f892f1f61b7780eef58e7532f645`이고 당시 충돌은 없었다. 이번에도 충돌 없음.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. HC-146은 계속 **연동 미검증**이다. 명령 지식 없이 생성한 셀 글자·원천 대응과 Studio 계획을 시험했으며, hilbench가 가져오기 전후 바이트를 같은 실행 의미로 읽는다고 주장하지 않는다. 형식 slot window를 곧 관측 창이라고 부르지 않는다.

## 매니저에게 요청

추가 결정 요청 없음. 접점 2의 추가 표면을 리뷰·병합한 뒤 F4는 새 open_source와 형식 snapshot을 사용해야 한다. F3-B의 슬롯 명령과 위치 연결은 이 생성 대응표·원천 ID 수명을 바탕으로 이어갈 수 있다.

## 사용자 지시

> [dev-a] T082 r3: D:\hbstudio-wt\coord\tasks\T082-script-model\fix-r3.md를 읽고 수행

# T107 r1 보고
- Instruction-Rev: 13
- task: T107-connect-model | round: 1 | status: done
- branch: task/T107-connect-model | commit: 003ceb595e568b9a5d9feef19ae6674ca628e84a | gate: PASS

## 변경 요약

- ConnectionService를 추가했다. 현재 Workspace의 프로젝트마다 주입받은 Local AppData 아래 hbstudio/run-state로 실행 서비스를 열고, 명시적 연결과 끊기를 기존 실행 큐에 한 번씩 제출한다.
- 연결 상태, 현재 세션/시도 실행 파일, 작업·상태 폴더, 원래 실패와 끊김 사건, 대역 표시, 연동 미검증, 다음 연결 적용 여부를 ConnectionViewSnapshot으로 게시한다.
- KnowledgeSupply의 현재 값(None 포함)을 검사 서비스와 디버그에 전달한다.
- 공개 backend 주입, C2용 소비자 fixture, 외부 소비자 시험 17개, 접점 2의 21절을 추가했다.
- 기준 커밋에 T104 1f9aaa5와 T105 e7da67d가 모두 포함됨을 확인했다. 변경은 허용된 10개 파일이며 매니페스트·lock·UI·실행 파일은 바꾸지 않았다. 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 위치는 별도 표기가 없으면 crates/hbs_project/tests/connection_consumer.rs다.

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths: 10 changed paths authorized. 기존 코드의 Project/Workspace 생성 의미를 유지했다. no_project_opening_checking_and_bad_setting_reject_without_connecting, newly_opened_service_receives_knowledge_published_before_its_creation는 연결 서비스 없는 Project의 run()이 None임을 확인한다. 기존 전체 시험도 통과했다. |
| 2 열기·위치·해제 | no_project_opening_checking_and_bad_setting_reject_without_connecting은 한 번 열기, 지정 위치, 연결/close 요청 0회를 검증한다. location_error_retains_the_cause_without_opening_storage, unusable_and_workspace_contained_directories_preserve_storage_errors, duplicate_workspace_lease_is_unavailable_and_new_project_releases_old_owner는 위치 오류·파일을 폴더로 사용·작업 폴더 포함·임차 오류를 구분한다. 프로젝트와 서비스의 WeakEntity 해제도 확인한다. |
| 3 연결 전 조건 | no_project_opening_checking_and_bad_setting_reject_without_connecting과 위 저장소 시험, cooperative_close_stays_pending_and_serializes_later_run_operations가 각 사유와 거절 시 추가 송신 없음, 설정 이유 원문 동등성을 검증한다. |
| 4 연결·실패·통지 | connection_transitions_follow_service_events_and_preserve_recent_faults는 정확한 실행 파일/root, 한 번 연결, prepare 완료 전 Connecting, 독립 종료 신호를 검증한다. raw_connect_and_prepare_failures_remain_without_retry는 connect/prepare 실패의 원래 RunError Display와 자동 재시도 없음을 확인한다. fault_then_stream_end_keeps_original_reason_and_bounded_events는 Fault만으로 끊지 않음과 원문 오류·16개 사건·discarded_events를 확인한다. |
| 5 대역 표시 | surrogate_is_scoped_to_session_executable_and_retained_across_other_knowledge, same_executable_reload_changes_marker_but_none_does_not_erase_it, other_executable_knowledge_does_not_certify_unchecked_session이 Unchecked/Declared/NotDeclared, 같은 실행 파일 갱신, 다른 지식과 None에서 기존 표시 보존을 검증한다. |
| 6 설정 변경 | surrogate_is_scoped_to_session_executable_and_retained_across_other_knowledge가 다른 경로·사용 불가로 바뀔 때 applies_on_reconnect, 기존 Connected 유지, 추가 연결 없음, 다음 명시적 연결 시 새 경로 적용을 확인한다. |
| 7 끊기·기록 | cooperative_close_stays_pending_and_serializes_later_run_operations가 한 번 close, 미완료 동안 Disconnecting, 중복 거절, 직접 실행 큐에 넣은 후속 연결의 대기를 검증한다. close_completion_and_error_keep_original_connection_evidence가 close 오류 원문과 종료 사건을 확인한다. disconnect_and_close_preserve_job_status_source_and_durable_bytes는 JobId·running 상태·시작 원문·소스 바이트·영구 파일 바이트·미취소·미요약·비terminal을 확인한다. |
| 8 지식 전달 | knowledge_some_other_some_none_reaches_inspection_and_debug가 검사 서비스의 동일 Arc 전달과 debug_support의 KnowledgeAbsent/Client/ExecutableMismatch 전이를 확인한다. newly_opened_service_receives_knowledge_published_before_its_creation는 먼저 게시된 지식을 나중에 열린 실행 서비스가 받음을 확인한다. late_construction_forwards_current_knowledge_to_already_opened_service는 기존 실행 서비스 재사용을 확인한다. |
| 9 공개 길 | fixtures/connection.rs를 외부 통합시험에서 #[path]로 포함했다. 모든 표시 상태와 세 대역 표시를 hbs_project 공개 표면으로 만들며 IO 크레이트를 직접 참조하지 않는다. |
| 10 비용 | ConnectionService에 파일·프로세스 IO나 타이머·폴링이 없다. RunService의 백그라운드 열기/execute와 RunChanges/observe를 사용한다. 생성·열기 시험은 backend의 connect/close 요청 0회다. |
| 11 문서·gate | docs/interfaces/hbs_project.md 21.1~21.6에 조립·표면·전이·사유·대역·큐·fixture·가정 금지를 적었다. 기존 10.6·16.1·19.1절에는 한 줄 참조만 추가했다. 최종 gate PASS. |

추가 수명 시험 project_replacement_during_opening_and_connection_never_revives_old_session은 열기 중 프로젝트 교체, prepare 대기 중 프로젝트 제거, 이전 엔터티 해제와 새 상태 보존을 확인한다.

시험 수와 시간:
- 새 소비자 시험: 17 passed, 0 failed, 0 ignored, 0.14초(Rust 출력).
- 최종 전체 gate: 1,370 passed, 0 failed, 0 ignored. 135개 결과 묶음의 합계이며 0개 시험 묶음과 doctest도 포함한다.
- 최종 gate 경과: 415.7198098초(약 6분 56초, 빌드·전체 시험·의존성·경로 검사 포함).
- 최종 clippy 빌드 출력: 18.66초. test 빌드 출력: 2분 12초.
- 검증은 지정된 gate를 PowerShell에서 직접 실행했다. 동시 cargo 실행과 새 툴체인 설치는 없었다.
- 새 시험은 실제 hilbench·대역 실행 파일·실제 에이전트·실제 Local AppData·창·sleep을 사용하지 않는다. 전체 gate에 원래 있던 시험은 그대로 실행했다.

## 설계 결정과 이유

1. Workspace를 관찰하는 연결 서비스가 열기를 맡는다. 기존 Project/Workspace 소비자의 자동 열기 계약을 바꾸지 않고 C2에서만 조립할 수 있다.
2. 상태 폴더 선택은 주입된 SettingsLocations만 사용한다. 생성·임차·포함관계·손상 판단은 기존 저장소에 그대로 맡긴다. 새 설정·환경 변수·fallback이 없다.
3. status와 connect_unavailable을 나눴다. 기존 세션의 연결 상태와 새 연결 요청의 조건은 다르므로, 설정이 잘못돼도 살아 있는 세션을 사용 불가로 오표시하지 않는다.
4. 진행 중인 명시적 동작만 Connecting/Disconnecting으로 덧붙이고, 실제 연결·끊김은 RunService::connection에서 읽는다. 실패는 원래 RunError 및 그 Display를 남긴다.
5. RunSnapshot.executable을 추가했다. 설정 경로가 아니라 실행 모델이 사용한 경로를 읽어 기존 Project의 세션을 재사용하는 경우도 표시한다. 저장 형식은 바꾸지 않았다.
6. 대역 표시는 같은 PathBuf 실행 파일의 LoadedKnowledge만 사용한다. 다른 실행 파일/None은 세션에서 확인한 표시를 지우지 않는다. 별도 capabilities 조회는 하지 않는다.
7. 실제 RunModel·저장소·EventDriver·큐를 소비자 시험에서 쓰도록 내부 backend 경계를 공개했다. 기존 Client와 실행 동작의 의미는 유지했다.
8. 큰 StoreError 원문을 상태 갱신마다 포그라운드에서 복제하지 않도록 RunService가 백그라운드에서 Arc를 준비한다.
9. 프로젝트를 보관하는 필드를 새 서비스에 두지 않았다. 세대가 바뀌면 실행 서비스·구독·대기 Task를 놓고, 늦은 완료는 세대로 걸러낸다.

## gate 출력

최종 명령:
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T107-connect-model\brief.md

최종 새 소비자 시험 요약과 마지막 gate 출력 원문:

```text
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d97d4df6c7994c27bc930a9f05691ea9.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

수정한 중간 실패:
- 미사용 AppContext import와 큰 Err variant 경고: import 제거, ItemState를 Box로 보존했다.
- 초기 13개 소비자 시험 중 11개가 종료 시 임시 폴더 삭제에서 공유 위반으로 실패했다. 상태 검증 뒤 fixture 종료 순서의 문제였다. Harness::drop에서 프로젝트를 비우고 실행기가 살아 있을 때 해제 작업을 소진하도록 수정했다.
- 최종 17개 시험은 폴더 정리까지 통과했다.

중간 실패의 마지막 출력 원문:

```text
error: unused import: `AppContext`
error: the `Err`-variant returned from this function is very large
[gate] FAIL [clippy]: cargo failed (exit 101)

called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }
test result: FAILED. 2 passed; 11 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
error: test failed, to rerun pass `-p hbs_project --test connection_consumer`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

접점 2의 21절 추가 제안이다. C2 소비자 fixture는 crates/hbs_project/fixtures/connection.rs, 외부 소비자 시험은 crates/hbs_project/tests/connection_consumer.rs다.

| 공개 표면 | 용도 |
|---|---|
| connection::ConnectionService::new / with_backend | 제품 조립 / 프로세스 없는 시험 주입 |
| snapshot() / run() | 준비된 상태와 현재 실행 서비스 관찰 |
| connect(cx) / disconnect(cx) | 현재 조건 확인 후 한 번 큐 제출. 완료·원래 오류는 snapshot 관찰 |
| ConnectionViewSnapshot / ConnectionStatus / ConnectionUnavailable | 상태, 원래 사유, 현재 경로, 사건, 연결 적용 안내 |
| SurrogateStatus | Unchecked / NotDeclared / Declared(원문 시나리오) |
| RunSnapshot.executable | 모델의 최근 세션/연결 시도 경로 |
| RunService::storage_error() | 원문 저장소 오류의 공유 참조 |
| InspectionService::knowledge() | 현재 전달된 지식 참조 |
| RunModel::with_backend / RunService::open_with_backend / Project::open_run_with_backend | 같은 모델·저장소·큐를 사용하는 주입 길 |

내부에서 공개로 바꾼 것:
- run::backend 모듈의 Backend, Connected, EventStream, EndMonitor.
- RunModel::with_backend.
- trait 구현에 필요한 기존 클라이언트 사실 타입과 전송 사건 타입을 backend 모듈에서 재공개했다. UI fixture가 IO 크레이트를 직접 의존하지 않아도 된다. Client는 비공개다.

C2 조립 순서:
1. 기존 SettingsLocations로 SettingsService를 만들고 시작 Reload를 요청한다.
2. Workspace를 만든다.
3. 같은 설정 서비스와 Workspace로 KnowledgeSupply를 만든다.
4. 같은 세 엔터티와 SettingsLocations로 ConnectionService를 만들고 조립부에 보관한다.
5. 연결 상태 항목은 이 엔터티를 observe한다. 사용자 동작에서만 connect/disconnect를 호출한다.
6. Workspace에 프로젝트를 넣거나 파일을 연다. 연결 서비스가 실행 저장소를 연다.
7. 검사 패널은 기존 RunService::inspections를 사용한다. 지식 전달은 연결 서비스가 담당하므로 조립부에서 중복하지 않는다.

## 지시서와 다른 점, 남은 것

- 범위·의존성·행동 요구의 변경 없음.
- C2의 상태 표시줄·실행 파일 조립·검사 패널 문구, M6/M7 화면은 지시서대로 남겼다.
- 실제 hilbench 연동·실제 화면 외관·사용자 입력은 확인하지 않았다. 본 작업의 창 없는 시험은 실제 연동 검증을 의미하지 않는다.
- 중간 실패의 진단 폴더와 gate 로그는 target 아래에 남아 있다. 실패 폴더를 정리하고 커밋하려던 복합 명령이 자동 승인 검토에서 거절됐으며, 사유는 "blocked by policy"로만 제공됐다. 선택적인 정리는 생략하고 별도 git 명령으로 커밋했다. 최종 성공 시험이 만든 폴더는 fixture가 정리했다. 이 생성물은 커밋에 포함되지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 gpui와 futures의 시험 기능을 사용했다. 외부 코드를 가져오지 않았다. 기존 저장소의 지식 fixture를 재사용하고 연결용 가짜 상대를 새로 작성했다.

## "연동 미검증"으로 둔 가정

기존 run::INTEGRATION_NOTICE와 Feature::Summary.contracts()를 그대로 게시한다. HC-168·HC-215~224 등의 상태를 승격하지 않는다. 새 HC 제안은 없다.
- 대역 선언이 없다는 사실은 실제 hilbench 확인이 아니다.
- 연결·끊김·끊기는 job의 PASS/취소/실패/terminal 판정이 아니다(HC-097, 문서 04 §5).
- Studio의 상태 폴더를 hilbench state-dir로 해석하거나 인자를 추가하지 않는다.
- 시험 상대의 동작은 실제 hilbench 동작이라고 주장하지 않는다.

## 매니저에게 요청

없음. C2가 새 21절과 소비자 fixture를 사용하면 된다.

## 사용자 지시

> [dev-a] T107 r1: D:\hbstudio-wt\coord\tasks\T107-connect-model\brief.md를 읽고 수행


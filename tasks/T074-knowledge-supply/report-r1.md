# T074 r1 보고
- Instruction-Rev: 11
- task: T074-knowledge-supply | round: 1 | status: blocked
- branch: task/T074-knowledge-supply | commit: 65547e8933d43c4a2a6e3e73d30bb0f095122d26 | gate: PASS

## 변경 요약

- `hbs_project::knowledge::KnowledgeSupply`: 설정 service와 Workspace를 관찰하고, 설정 경로와 프로젝트 root로 세 조회를 순서대로 백그라운드 실행한다. 모두 성공한 스냅샷만 Project에 공급한다.
- 경로 변경 시 먼저 지식을 비우며, 같은 경로의 재조회 중에는 기존 지식을 유지한다. 실패 시 지식 없음, 진행 중 중복 재조회 거절, 늦은 결과 폐기를 구현했다.
- `hbs_view_knowledge::KnowledgeStatus`: 다섯 상태의 아이콘·문구, 대역 시나리오, 연동 미검증, 상세 보기, 키보드 재조회. 판 셋은 제공 안 됨, 프로필은 이유 있는 사용 불가다.
- 접점 2 문서 12절에 생성·등록 순서와 상태·오류·한계·시험 fixture를 추가했다. 기존 절은 변경하지 않았다. 실행 파일은 변경하지 않았다.
- 허용 범위의 구현·검증·커밋은 마쳤다. **수용 기준 10의 실제 셸 등록 통합시험은 미완료**다. 승인 의존성 목록에 없는 `hbs_shell` dev 의존성이 필요하여 질문했으며, 답이 없는 상태로 추가하지 않았다. 현재 UI 시험은 시험용 Root 안에 항목을 넣어 그린다. 이것을 실제 셸 등록 시험이라고 주장하지 않는다.

## 수용 기준별 근거

시험의 접두사는 모델 `crates/hbs_project/src/knowledge/tests.rs`, 뷰 `crates/hbs_view_knowledge/src/tests.rs`다.

| 기준 | 근거 / 상태 |
|---|---|
| 1 경로 | `creation_and_missing_checking_paths_do_not_query_or_poll`, `sequential_queries_publish_snapshot_and_recalculate_existing_document`, `default_path_metadata_is_preserved_without_discovery_by_supply`: Checking/Unavailable 조회 없음, FilePresent의 정확한 경로·root와 순서, 기본 위치 표지 |
| 2 성공 공급·계획 | `sequential_queries_publish_snapshot_and_recalculate_existing_document`: 세 응답이 모두 도착한 뒤 스냅샷의 명령과 공급 Catalog가 같음, 열린 문서의 새 지식 세대와 공개 calculate_analysis 결과 비교 |
| 3 실패 | `every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts`: 각 단계에서 실패, 앞 지식 제거, 실패 단계·원인·원문 stdout/stderr 보존, 실패 뒤 추가 단계 없음. 순서 시험은 완료 전 부분 지식을 게시하지 않음을 확인 |
| 4 시점 | `creation_and_missing_checking_paths_do_not_query_or_poll`, `sequential_queries_publish_snapshot_and_recalculate_existing_document`, `coalesced_project_aba_is_a_new_generation_and_does_not_restart_same_project`: 새 프로젝트·경로·명시 재조회만 실행. 시험 시각 1시간 전진, 같은 프로젝트 재설정, 글꼴 변경, 같은 경로의 설정 Reload는 재조회하지 않음 |
| 5 중복·늦은 결과 | `path_change_clears_immediately_serializes_and_discards_even_aba_results`, `project_replacement_and_close_reject_old_completion_without_cancellation`, `missing_path_during_flight_keeps_observation_and_never_injects_result`, `coalesced_project_aba_is_a_new_generation_and_does_not_restart_same_project`: 한 묶음 직렬 실행, 중복 거절, 경로/프로젝트 교체 및 A→B→A 뒤 결과 폐기, 앞 묶음 종료 후 최신 대상 시작 |
| 6 다섯 상태 | 뷰 `status_draws_all_five_states_errors_paths_versions_and_profile`: 실제 render 경로에 기록된 아이콘·문구, 경로 이유, 실패 단계·원인, 시작 시각·실행 파일·타임아웃 없음 |
| 7 대역·미검증 | 같은 뷰 시험: `capabilities-surrogate.json`의 대역 시나리오, 같은 경로 재조회 중 계속 표시, 표시 없는 fixture에서는 대역 문구 없음. 두 성공 경우 모두 연동 미검증 |
| 8 판·프로필 | 같은 뷰 시험과 모델 성공 시험: runner/catalog/KB 각각 제공 안 됨. 프로필 사용 불가(설치본에 프로필 기능 없음) |
| 9 키보드 | 두 뷰 시험: TestPlatform의 Enter/Space로 재조회, 진행 중 재전송 없음, 상세 열기·방향키·PageDown·Escape. 새 전역 바인딩 없음. 시험 앱에서 install_text_input_keymap을 마지막에 등록 |
| 10 조립 | **부분 확인 / blocked.** 하나의 설정 service·Workspace·공급자·상태 항목 연결, 생성만으로 조회 없음, 프로젝트·경로·키보드 재조회에 따른 그리기 기록은 확인. 실제 Shell Registry 등록 시험은 승인되지 않은 dev 의존성이 필요해 미실시. hbstudio 변경 없음, 기존 hbstudio 시험 3개 통과 |
| 11 경계 | 기본 백엔드의 실행은 Request::execute만 사용. JSON 해석은 Query::finish에 위임. gate 구조·의존 검사 통과. 대역 패키지에 의존하지 않음 |
| 12 문서 | `docs/interfaces/hbs_project.md` 12.1~12.5. 필수 다섯 가지 금지 가정과 분류 미제공의 한계를 명시 |
| 13 사용자 점검 | 아래 조립 2차 점검표. 실제 창/화면/장비/설치본의 사용자 확인은 하지 않음 |
| 14 검증·범위 | 최종 gate PASS. 허용 경로 13개만 커밋. 작업 트리 깨끗함. 아래 시험 수·시간 |

## 설계 결정과 이유

### 공급 상태와 조회 시점

생성은 구독과 메모리 상태 준비뿐이다. 비어 있는 Workspace에 공급자를 먼저 붙인 뒤 프로젝트를 넣는 순서로 최초 조회를 시작한다. 이미 프로젝트가 든 Workspace에 붙였다면 생성 후 명시적으로 reload한다. 설정 service를 중복 생성하지 않는다.

프로젝트 없음은 Absent, 경로 확인 중/사용 불가는 이유 있는 Unavailable이다. FilePresent 경로와 프로젝트 root에서 세 조회를 순차 실행한다. 같은 경로 재조회 중 기존 loaded를 유지하고, 실패하거나 입력이 바뀌면 None이다. 자동 폴링·타이머·재시도·부분 지식·캐시 대체가 없다.

### 늦은 결과와 한 번에 하나

공급자 전체에 실행 중인 묶음 하나와 최신 대기 대상 하나만 둔다. 프로젝트가 달라져도 이전 묶음이 끝나야 다음 묶음을 시작한다. 입력 변경마다 불투명 세대 토큰을 교체하여 A→B→A도 앞 결과를 받지 않는다. 완료 시 입력을 다시 읽어 아직 observe가 실행되지 않은 변경도 확인한다.

Workspace에 읽기 전용 `project_generation()`을 추가했다. 같은 엔터티 재설정은 불변이고, 실제 교체마다 새 정체성이다. GPUI가 알림을 합쳐 프로젝트 A→B→A의 최종 값만 보여도 교체 이력을 놓치지 않기 위해 필요하다. T064의 기존 표면과 동작은 유지한다.

앞 프로세스를 종료하거나 요청을 재전송하지 않는다. 세 조회·해석·스냅샷 생성·Catalog 복제와 큰 결과의 해제는 백그라운드다. 타임아웃은 없으며 진행 중인 실행 파일과 시작 시각은 유지된다. 현재 시각이나 예상 완료 시각을 반복 갱신하지 않는다.

### 시험에서 조회를 갈아 끼운 자리

`KnowledgeBackend::query(KnowledgeSource, KnowledgeQuery) -> QueryFuture`를 with_backend에 주입한다. 기본 구현은 hbs_hilbench::Request만 실행한다. 공유 fixture `crates/hbs_project/fixtures/knowledge.rs`의 Queries는 waker와 수동 응답 해제로 한 단계씩 진행한다. 해제 전에는 다음 조회가 불가능하다. 실제 프로세스·네트워크·sleep을 쓰지 않는다.

공용 hilbench fixture 바이트는 `KnowledgeQuery::decode`를 거쳐 Query::finish로 해석한다. 이 어댑터에는 JSON 키나 해석 로직이 없다. fixture는 cfg(test)이며 제품 fallback으로 포함되지 않는다.

### 조립 2차 생성·등록 순서

1. 앱의 설정 service 하나를 만들고 T067 시작 Reload를 수행한다.
2. 빈 Workspace 하나를 만든다.
3. 두 엔터티로 KnowledgeSupply::new를 만들고 조립부가 수명을 유지한다.
4. StatusItem::new의 생성 콜백에서 KnowledgeStatus::new(supply, appearance, cx)를 등록한다. 뷰의 생성도 조회를 하지 않는다.
5. 프로젝트를 Workspace에 넣거나 첫 open_path를 요청한다. 이후 경로 변경과 명시 재조회가 후속 조회를 시작한다. 키맵은 기존 계약대로 마지막에 install_text_input_keymap을 등록한다.

## gate 출력

최종 실행: 지시서의 gate 명령. Rust 1.98.1 MSVC, -j 4, cargo 동시 실행 없음.

- 최종 gate 벽시계 시간: **5분 41.672255초**.
- cargo가 보고한 통과 합계: **836개**, 실패 0개.
- 추가 시험: 모델 8개, 뷰 2개. 추가 모델 8개만의 시간을 따로 계측하지는 않았다.
- 추가 모델 시험을 포함한 hbs_project 전체: **117개 / 4.41초**.
- hbs_view_knowledge: **2개 / 0.04초**.
- 기존 hbstudio: **3개 / 0.03초**.

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 17 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9ef1a1fc5d9d44d4a0252df45c35259c.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

중간 gate 두 번은 컴파일 오류를 수정하는 데 사용했다. 각각 19.4469133초, 16.4208800초였다. 실패 부분 원문:

```text
error[E0308]: mismatched types
  --> crates\hbs_project\src\knowledge\backend.rs:39:45
   |
39 |                 exit: hbs_rpc::Exit { code: exit_code },
   |                                             ^^^^^^^^^ expected `Option<i64>`, found `Option<i32>`
   |
   = note: expected enum `std::option::Option<i64>`
              found enum `std::option::Option<i32>`
[gate] FAIL [clippy]: cargo failed (exit 101)

error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
   --> crates\hbs_view_knowledge\src\tests.rs:129:34
    |
129 |             .update(|window, cx| window.focus(&self.status.read(cx).reload_focus, cx));
    |                                  ^^^^^^^-----^^^^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^
    |                                  |      |                       |
    |                                  |      |                       immutable borrow occurs here
    |                                  |      immutable borrow later used by call
    |                                  mutable borrow occurs here

error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
   --> crates\hbs_view_knowledge\src\tests.rs:204:30
    |
204 |     t.cx.update(|window, cx| window.focus(&t.status.read(cx).details_focus, cx));
    |                              ^^^^^^^-----^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^^
    |                              |      |                    |
    |                              |      |                    immutable borrow occurs here
    |                              |      immutable borrow later used by call
    |                              mutable borrow occurs here
[gate] FAIL [clippy]: cargo failed (exit 101)
```

종료 코드 어댑터를 원래 i64에 맞추고 시험의 FocusHandle을 복제하여 빌림을 분리했다. 최종 gate에서 모두 해결됐다. 검증 기록은 worktree의 target 아래에만 있다.

## 접점

- 제안: 접점 2 문서 12절, knowledge 모듈 공개 표면, Workspace의 ProjectGeneration.
- 소비자 fixture: `crates/hbs_project/fixtures/knowledge.rs`. 포함 예는 모델·뷰 tests.rs에 있다.
- 상태 항목: `hbs_view_knowledge::KnowledgeStatus::new`, `presentation()`.
- 접점 5·7, T061·T067의 기존 공개 표면은 변경하지 않았다.

## 지시서와 다른 점, 남은 것

1. 실제 셸 등록 시험은 승인 대기다. 현재 시험용 Root는 셸을 대신 검증한 것으로 세지 않는다. 수용 기준 10은 미충족이며 작업 전체는 done이 아니다.
2. 제품 실행 파일에 연결하는 일과 실제 Windows 외관·입력 확인은 지시서대로 조립 2차에 남는다.
3. 현재 catalog 응답 계약은 분류·대기 성격·역할·증거 종류를 공급하지 않는다(접점 7 §3, 접점 5 §4). 명령을 불러왔어도 다이어그램의 해당 항목은 미확정일 수 있다. 명령 이름·lifecycle로 채우지 않았다. 분류가 반드시 알려짐이어야 한다는 기대를 두려면 별도의 공급 계약 작업이 필요하다.
4. 제품 파일 IO를 새로 만들지는 않았다. **시험 코드에는** target 아래 배타 폴더 생성, 가짜 exe/TC 바이트 작성, 기존 SettingsService의 읽기·쓰기, 성공 시 자기 폴더 삭제를 추가했다. 실행 파일처럼 이름 붙인 가짜 파일은 실행하지 않는다. 실제 사용자 설정 폴더를 읽지 않는다.

조립 2차 사용자 점검표:

- 설정 1번을 비운 상태에서 기본 설치 위치가 없으면 사용 불가와 이유가 보이는지.
- 설정 1번에 대역 실행 파일을 명시했을 때 불러옴·대역 시나리오·연동 미검증, 명령 수가 보이는지.
- 다이어그램에 공급된 항목이 반영되고, 분류 등 미제공 항목은 미확정으로 남는지.
- Enter/Space 다시 불러오기, 같은 경로 조회 중의 기존 지식·대역 표시, 중복 재조회 비활성 이유.
- 잘못된 경로로 바꾸면 즉시 지식을 비우고 경로·이유를 보이는지.
- 끝나지 않는 조회의 시작 시각·실행 파일·타임아웃 없음, 새 경로의 대기 표시.
- 긴 원인·시나리오, 좁은 창·높은 DPI에서 상태 행과 상세의 스크롤·포커스·실제 글리프.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- workspace members에 hbs_view_knowledge 한 줄, 새 매니페스트에 승인된 gpui/hbs_ui/hbs_project와 dev gpui test-support만 추가했다.
- Cargo.lock은 hbs_view_knowledge 항목 9줄만 추가했다. 외부 패키지 추가 없음. hbs_project 매니페스트 변경 없음. hbs_shell dev 의존성은 추가하지 않았다.
- 외부 소스 복사 없음. 기존 hbs_ui Button·포커스·아이콘을 사용하고, 저장소의 menu.rs에 있는 GPUI anchored/deferred/canvas 구성 패턴을 참고했다. 그 GPUI API의 고정 커밋은 e8bc16acee5ae1937600d571d441c4b5d7b0d288, 라이선스 Apache-2.0이다. Zed의 다른 크레이트 소스를 열거나 의존하지 않았다. 기존 아이콘은 hbs_ui의 기존 고지·라이선스 범위다.

## "연동 미검증"으로 둔 가정

- Query::contracts()의 DocumentedUnverified/AssumedUnverified를 그대로 보관한다. 실제 hilbench로 확인하지 않았다.
- 대역 표시는 실설치 확인과 별개다. 표시 없음도 실설치 확인이 아니다.
- runner/catalog/KB 버전은 HC-158의 제공 안 됨이다. schema/tool/data로 채우지 않는다.
- 프로필은 ADR 0013의 미지원 갈래다. 새 hilbench 가정 행을 추가하자는 제안은 없다. 분류가 미제공인 기존 계약 공백을 코드로 메우지 않았다.

## 매니저에게 요청

수용 기준 10을 완료할 수 있도록 **hbs_view_knowledge의 시험 전용 hbs_shell dev 의존성**을 승인해 주기 바란다. 변경은 이미 허용된 새 매니페스트와 그 새 패키지 lock 항목 안에서 끝난다. 기존 gate는 뷰→셸 방향을 허용한다. 대안은 실제 셸 등록 시험을 조립 2차의 수용 기준으로 명시적으로 옮기는 것이다.

이유: 지시서의 "승인된 의존성 변경"은 dev 의존성에 gpui test-support만 적었다. hbs_shell은 내부 패키지이므로 AGENTS.md 3절의 외부 크레이트 제한 때문이 아니라, 이번 지시서에 명시된 승인 변경 범위를 따르기 위한 요청이다. 이 질문은 창에 비동기로 전달했으나 답이 없어 승인으로 간주하지 않았다. 임의 소스 include나 의존성 우회로 셸 시험을 만들지 않았다.

## 사용자 지시

> [dev-a] T074 r1: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md를 읽고 수행

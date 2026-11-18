# T104 r1 보고
- Instruction-Rev: 13
- task: T104-problems-panel | round: 1 | status: done
- branch: task/T104-problems-panel | commit: 63310188aeb3951a4b4d6ca75094995f1a3bb607 | gate: PASS

## 변경 요약

- `hbs_view_problems`를 추가했다. Studio 검사와 hilbench 검사는 각각 별도 목록·출처 라벨·기준 revision을 갖는다. 돋보기는 키트 아이콘, 방패는 새로 작성한 로컬 SVG다.
- hilbench의 가용성·진행·결과 불명·응답 실패 갈래·잘림·원문·제한된 검사 범위를 표시한다. 원문 펼치기는 전체 응답과 도구 목록을 글자 변경 없이 표시 조각으로 나눈다.
- 현재 stamp와 모델의 현재 행 연결을 확인한 뒤 공유 선택으로 보낸다. 모호한 후보는 별도 가상 목록에 표시하며 자동 선택하지 않는다. 다른 바이트의 결과는 검사 당시 줄 번호와 원문만 표시한다.
- 검사 요청과 저장 후 검사를 분리했다. 저장 성공 receipt 뒤 한 번 요청하며 실패·충돌·저장 중 문서 교체 시 요청하지 않는다.
- 보이는 문서를 따라가고 닫힌 문서의 등록을 해제한다. 열린 문서 사이를 전환하면 기존 결과를 유지한다.
- 가짜 자료 견본과 사용자 확인 점검표를 추가했다. 앱 등록과 기존 패키지는 변경하지 않았다. 커밋 후 worktree는 깨끗하다.

## 수용 기준별 근거

시험은 `crates/hbs_view_problems/src/tests.rs`, 원문 표시 시험은 `src/presentation.rs`의 시험 모듈에 있다. 아래의 패널 시험은 GPUI 시험 플랫폼만 사용한다.

| 기준 | 근거 |
|---|---|
| 1 경계 | 아래의 일반/dev 의존 출력. gate에서 21개 workspace 모듈의 계층·방향·라이선스·출처와 허용 경로 12개 통과. lock은 `hbs_view_problems` 항목만 추가 |
| 2 두 칸 | `source_lists_preserve_order_duplicates_candidates_and_current_selection`, `studio_applies_undetermined_counts_and_reload_guard`. 해당·판정 불가 행과 종류별 해당 안 됨 수, 별도 출처·목록 확인 |
| 3 hilbench 상태 | `production_without_run_never_creates_service`, `unavailable_reasons_are_visible_and_disable_both_actions`, `all_response_branches_and_original_payloads_remain_distinct`. 연결/도구/원천/바깥 변경/진행/미등록/닫힘을 분리. 도구 목록 표시의 공통 함수는 `expanded_tool_pages_keep_page_order_and_unknown_fields`로 원문·페이지 순서 확인 |
| 4 revision | `edits_reload_and_stale_clicks_never_relookup_current_rows`, `studio_stale_and_updating_are_projected_without_recalculating`, `previous_studio_text_stays_stale_until_new_catalog_projection_is_published`. 편집·다시 읽기·명령 지식 교체와 표시 준비 중의 낡음 확인 |
| 5 잘림·한계 | `all_response_branches_and_original_payloads_remain_distinct`, `source_lists_preserve_order_duplicates_candidates_and_current_selection`. 잘림 셋, limitation/input_notice, 실패와 결과 불명의 분리 확인 |
| 6 위치 | `source_lists_preserve_order_duplicates_candidates_and_current_selection`은 포인터로 모호한 진단과 두 번째 후보를 고른다. `slot_only_not_found_and_unreadable_do_not_promote_partial_matches`, `p4_selects_physical_row_and_failures_never_use_lookup`, `edits_reload_and_stale_clicks_never_relookup_current_rows`, `studio_applies_undetermined_counts_and_reload_guard`가 나머지 갈래와 이동 차단 확인 |
| 7 단추 | `buttons_send_once_and_save_success_precedes_inspection`: Enter·Space, 진행 중 중복 입력, 저장 이후 backend 요청 수. `save_conflict_does_not_send_and_shows_original_cause`: 저장 충돌 때 요청 0회와 원래 사유 확인 |
| 8 문서 수명 | `workspace_switch_close_and_project_replacement_release_tracking`: 문서 전환/복귀, 보이지 않는 문서 닫힘, 보이는 문서 닫힘, 프로젝트 교체 확인 |
| 9 비용 | `ten_thousand_diagnostics_construct_only_viewport_rows`: 오류 10,000개에서 index 0/5,000/10,000을 노출. 각 프레임 생성 행이 0보다 크고 60보다 작으며 해당 행 paint와 스크롤 막대 확인. 후보·슬롯 원문은 선택한 진단 하나에만 준비 |
| 10 키·포커스 | `buttons_send_once_and_save_success_precedes_inspection`: Tab/Shift+Tab 순환, Enter·Space 단추 확인. 패널에 앱 바인딩/원시 키 리스너 없음. `install_text_input_keymap`으로 시험 초기화 |
| 11 견본 | `examples/problems.rs`, `examples/support/mod.rs`, `README.md`. fixture 상수는 `specimen_payloads_remain_the_t099_handwritten_fixture`에서 T099 원본과 바이트 동일성 확인. 창 제목·패널 머리의 가짜 자료 표시, 가짜 CSV 편집/재읽기, 6개 응답 시나리오, 공유 선택 표시 제공. 실제 창 확인은 아래 점검표 |
| 12 보고·gate | 최종 전체 gate PASS. 패널 시험 16개와 견본 시험 1개 통과. 문구 표·근거·시간·gate 출력은 아래에 기록 |

최종 gate의 패널 시험은 **1.99초**, 견본 fixture 시험은 **0.00초**다. 최종 전체 gate는 **332.49초**(빌드·전체 시험·의존 검사 포함), 그중 clippy 15.02초, 시험 빌드 30.03초다. 앞선 전체 gate도 PASS였으며 584.51초였다. 이후 지식 교체 시 낡음과 새 응답의 후보 초기화를 보완하고 최종 전체 gate를 다시 실행했다. 실제 창·스크린샷·데스크톱 입력·실제 hilbench·장비·실제 AI는 사용하지 않았다.

### 문구 표와 근거

| 표시 | 근거·뜻 |
|---|---|
| Studio 검사 / hilbench의 판단이 아님 | 문서 02 §6, LINT-1, UX §3 |
| 해당 / 해당 안 됨 수 / 판정할 수 없음(미확정)과 이유 | 지시서 결정 4, `StudioCheck`/`CheckSummary`의 원래 판정 |
| hilbench 검사 / 제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다 | 문서 04 §3, HC-086. `limitation()`을 실패·불명 결과에도 사용 |
| Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다 | 문서 04 §3, `limitation()` |
| 현재(기준 rN) / 낡음(기준 rN) / 다시 읽기 전 결과 / 갱신 중 | 문서 02 §5, 접점 2 §10.4·19.4. 문서·Editor·revision·지식 세대를 구분 |
| 사용 불가(실행 서비스가 열리지 않음) | 지시서 결정 2. 다른 서비스나 모의 결과로 대신하지 않음 |
| 사용 불가(연결/도구·경로/원천/바깥 변경/진행 중/등록 안 됨/서비스 닫힘)과 원래 이유 | 접점 2 §19.2, FB-3·4 |
| 저장하지 않은 편집 있음: 저장 후 검사 / 저장 실패·충돌 / 검사 요청 안 함 | 지시서 결정 5·6, 접점 2 §19.1, I9 |
| 결과 없음 / 진행 중 / 결과 수신 / 결과 불명 | 접점 2 §19.4. NoResponse/Transport만 불명이며 자동 재전송하지 않음 |
| 검사 보고 아님·envelope·code 원문 / 검사 도구 실패(isError) / 검사 응답 형태 오류 / MCP 거절 | 접점 2 §19.4. 원래 응답 갈래를 유지하며 code의 의미를 새로 추측하지 않음 |
| 잘림 / 잘림 없음(완전함을 보장하지 않음) / 잘림 여부 미확정 | 문서 02 §5, LINT-2. 빈 오류·NotTruncated를 PASS로 올리지 않음 |
| 정확 / 모호·후보 목록 / 슬롯까지 / 없음 / 읽지 못함 / 위치 없음 / P4 실패 이유 | UX §2, 접점 2 §18·19.4. legacy line은 줄 번호로 사용하지 않음(HC-166) |
| 지금 문서와 다름: 검사 당시 행만 / 연결 준비 중 | 지시서 결정 7. 현재 문서로 다시 찾지 않음 |
| hilbench가 같은 바이트를 읽었는지 확인할 수 없다(P4 없음) 또는 모델의 P4 경로 문구 | `route.limitation()` 원문, 접점 2 §18.2 |
| 요청할 때 관찰한 저장 바이트·이후 읽기 전 변화 확인 불가·메모리 보관 수명 | `input_notice()` 원문, 접점 2 §19.4 |
| 연동 미검증 | 문서 01 §1, 기존 T098/T099 가정. 검사 완료·대역 시험을 실제 연동 검증으로 보지 않음 |
| 가짜 자료 · 개발용 견본 | 명시적으로 주입한 견본에만 표시. 실제 검사 응답의 출처를 추측한 표시가 아님 |

## 설계 결정과 이유

1. 두 개의 검사 목록과 선택된 진단의 원문/후보 목록을 고정 높이 `VirtualList`로 구현했다. 모호한 진단을 열어도 후보는 선택되지 않는다. 후보의 순서·원문은 모델이 준 것 그대로다. 슬롯까지 연결은 슬롯을 선택하며 개별 행 일치로 승격하지 않는다.
2. 표시 데이터 준비는 실행 중 작업 하나와 교체 가능한 최신 입력 하나로 합친다. 문구·원문 분할·후보 전개·큰 버퍼 해제는 백그라운드다. 새 결과를 표시할 때 전체 후보를 모든 진단에 복제하지 않는다. 목록 동일성 비교도 백그라운드에서 하여 행 키보드 선택을 불필요하게 초기화하지 않는다.
3. 공유 선택 직전 Workspace의 현재 문서와 stamp를 확인한다. Studio는 같은 Editor 안의 행 ID만 사용한다. hilbench는 결과 Arc와 현재 stamp의 `current_links`를 다시 확인한다. 이전 프레임의 목록 사건, 새 응답, 재읽기가 다른 행을 선택하지 못한다.
4. 현재 행 연결이 준비되지 않았을 때 보관본 연결은 원문 설명에만 사용한다. 그 행 ID로 현재 문서를 선택하지 않는다. 바이트가 다른 경우에도 당시 행을 고르면 원문을 읽을 수 있지만 현재 행 선택은 하지 않는다.
5. 열린 문서의 검사 등록은 보이는 문서를 떠나도 유지하고, Project의 열린 목록에서 사라질 때 해제한다. 프로젝트 교체와 패널 해제에서는 해당 패널이 등록한 항목을 해제한다.
6. 저장 후 검사 작업은 개별 저장 receipt를 기다린다. 성공 뒤에도 동일 문서·Editor·서비스인지 확인하며, 추가 편집 등의 송신 직전 판정은 검사 서비스가 맡는다.
7. `for_fixture`는 견본/시험이 명시적으로 주입하는 별도 생성 표면이다. 항상 가짜 자료 표시를 붙인다. 제품 `create`는 기존 `Project::run()`만 사용하고, 서비스 부재를 이 경로로 대체하지 않는다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T104-problems-panel\brief.md
```

최종 gate의 마지막 요약부 원문(실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-ca45024cbbe5452ab3f494e22bb4bdf0.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T104_GATE_SECONDS=332.4888335
```

## 접점

기존 모델·키트·셸 접점 변경이나 새 접점 제안은 없다. 조립이 사용할 표면은 `hbs_view_problems::create(workspace, appearance, window, cx)`이며 생성 함수 문서 주석과 README에 다음 순서를 적었다.

1. 공용 Workspace/UiAppearance와 프로젝트를 준비한다.
2. 조립에서 기존 RunService를 열고 `inspections(cx)`를 얻는다.
3. 지식 공급의 게시값을 `set_knowledge(Some(loaded))` 또는 `None`으로 연결한다. 검사 전 준비하고 이후 게시도 전달한다.
4. `Panel::new("problems", "검사", Region::Bottom, move |window, cx| hbs_view_problems::create(workspace.clone(), appearance.clone(), window, cx))`로 등록한다.
5. 앱 키 등록 뒤 마지막에 `install_text_input_keymap`을 호출한다. 이 뷰는 키를 등록하지 않는다.

소비자 fixture는 기존 `crates/hbs_project/fixtures/inspection.rs` 그대로다. 새 view의 예제와 시험은 IO 크레이트를 직접 가져오지 않는다.

## 지시서와 다른 점, 남은 것

- 수정 경로·기준 커밋·의존 허용 범위의 이탈 없음. 보호 경로는 허용된 세 매니페스트/lock 위치만 변경했다.
- 실행 파일 등록과 지식 공급 연결, 형식 문서, 실행 결과·디버그, 앱 키 바인딩은 지시서대로 범위 밖이다.
- **사용자 확인 필요:** 실제 픽셀, 높은 DPI, 밝은/어두운 테마의 아이콘·글리프·툴팁. 견본은 빌드와 fixture 시험만 했고 창을 띄우지 않았다. 10분 점검표는 `crates/hbs_view_problems/README.md`에 있다.
- 견본 준비 한 줄: `. .\ops\env.ps1; cargo run --locked -j 2 -p hbs_view_problems --example problems`. 실행 파일 옆 새 자기 폴더에 가짜 CSV만 만든다. 모호 후보·공유 선택, 편집 뒤 낡음/DifferentBytes, 저장 후 검사, 재읽기, 잘림 셋·불명·busy·긴 목록을 확인한다.
- 앱과 대역을 함께 실행하는 점검은 후속 조립 작업의 점검표로 넘긴다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

`cargo tree --locked -p hbs_view_problems -e normal --depth 1` 출력:

```text
hbs_view_problems v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_problems)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_doc)
├── hbs_plan v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_plan)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_ui)
```

`cargo tree --locked -p hbs_view_problems -e dev --depth 1` 출력:

```text
hbs_view_problems v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_problems)
[dev-dependencies]
├── futures v0.3.34
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
└── gpui_platform v0.1.0 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
```

dev 기능은 gpui `test-support`, futures `=0.3.34`/`default-features=false`/`std,async-await,executor`다. gpui_platform은 기존 workspace 고정판이다. hbs_catalog는 가짜 견본·시험의 명시적 명령 분류를 공급한다. hbs_shell이나 새 외부 패키지는 추가하지 않았다. Cargo.toml members는 hbs_view_diagram 바로 뒤 한 줄, Cargo.lock은 새 패키지 항목 14줄뿐이다.

외부 코드를 가져오지 않았다. GPUI 계열은 고정 커밋의 Apache-2.0 공개 API를 사용하며 이 저장소의 기존 뷰·키트 사용 패턴을 참고했다. 방패 SVG는 새로 작성했다. 기존 테마·돋보기 등은 hbs_ui의 부품과 고지를 따른다. T099 fixture는 저장소 내부 자료이고 견본용으로 필요한 손작성 상수만 옮겨 테스트 전용 panic 도우미를 제거했다. 상세는 패키지 `NOTICE.md`에 있다.

## "연동 미검증"으로 둔 가정

새 hilbench 의미·필드·설정·환경 변수·fallback을 만들지 않았다. 기존 T098/T099의 가정 상태와 `route.limitation()`, `limitation()`, `input_notice()`를 표시한다. HC-086의 검사 범위, HC-166의 legacy line 미확정, P4의 해시·줄 번호와 lookup 한계를 실제 연동 확인으로 승격하지 않는다. 가정 목록에 새 항목을 제안할 것은 없다.

`InspectionResult`에는 응답이 대역에서 왔는지를 알려 주는 필드가 없다. 따라서 제품 검사 응답에 추측으로 "대역"을 붙이지 않았다. 명시적으로 주입한 견본만 "가짜 자료"라고 표시한다.

## 매니저에게 요청

차단 질문·새 의존·기존 접점 수정 요청은 없다. 후속 조립 작업에서 하단 패널 등록과 검사 서비스의 지식 공급 연결, 앱/대역 점검을 수행하면 된다. 실제 창 확인은 README의 사용자 점검표를 사용한다.

## 사용자 지시

> [dev-a] T104 r1: D:\hbstudio-wt\coord\tasks\T104-problems-panel\brief.md를 읽고 수행

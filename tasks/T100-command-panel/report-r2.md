# T100 r2 보고
- Instruction-Rev: 13
- task: T100-command-panel | round: 2 | status: done
- branch: task/T100-command-panel | commit: a7e43b57ee55ddff69249b1615473fef3ea7aca8 | gate: PASS

## 변경 요약

새 패키지 `hbs_view_command`를 추가했다. 보이는 문서의 공유 행 선택을 따라 명령 이름·alias·허용 Params 키·행의 Params 원문·lifecycle·effect·분류·대기 성격·역할·증거 종류와 KB 카드를 표시한다. 모든 조회는 기존 모델을 통한다. 실제 실행 파일 조립이나 다른 패키지 소스는 바꾸지 않았다.

가짜 자료 견본 `examples/command.rs`와 사용자 점검표 `README.md`를 추가했다. 실제 견본 창은 실행하지 않았다. r1의 의존성 누락은 fix-r2 및 brief-v2의 gpui_platform dev 의존 승인으로 해소했다.

## 수용 기준별 근거

시험 이름은 `crates/hbs_view_command/src/tests.rs`의 함수다.

| 기준 | 근거 |
|---|---|
| 1 | 일반 의존은 gpui, hbs_ui, hbs_project, hbs_doc, hbs_catalog뿐. 아래 cargo tree 및 gate 의존·경로 검사. |
| 2 | `selection_catalog_states_and_non_row_guidance`, `document_project_and_deleted_row_never_rebind_equal_row_ids`: 행·슬롯·TC·없음, 문서·프로젝트 교체, 삭제된 행. |
| 3 | `selection_catalog_states_and_non_row_guidance`, `empty_catalog_and_unavailable_failed_supply_stay_distinct`, `malformed_command_and_unresolved_params_preserve_raw_input`: 유일·모호·없음·빈 지식·지식 없음·읽지 못한 칸. |
| 4 | `unique_alias_fields_raw_params_and_p11_evidence`, `absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup`: 알려짐·빈 값·제공 안 됨·P11 미검증과 HC ID, Checking/Missing 때 조회하지 않음. |
| 5 | `unique_alias_fields_raw_params_and_p11_evidence`, `malformed_command_and_unresolved_params_preserve_raw_input`: 원문 키·값과 미확정 이유, 허용 키 밖의 키를 판정하지 않음. 실제 두 열은 행 생성 콜백에서 구성. |
| 6 | `unique_alias_fields_raw_params_and_p11_evidence`: 출처 경로·프로필·명령 출처 문구. 대역 시나리오는 항상 패널 머리에 표시. |
| 7 | `unique_alias_fields_raw_params_and_p11_evidence`: 조회 중→받음, 요청/응답 id 불일치, 중복 출처 식별자, 한글·CRLF/LF/CR 물리 줄을 이어 붙인 바이트 동일성. |
| 8 | `partial_tokens_remain_raw_and_never_continue`: next_offset·next_part 원문과 부분 문구, backend 호출 수 불변. |
| 9 | `reload_marks_old_card_stale_and_requests_new_generation_once`, `late_card_does_not_replace_new_selection_or_empty_selection`, `card_unavailable_reason_and_stale_failure_retry_rejection_are_visible`: 낡음·새 지식·늦은 결과·사용 불가. |
| 9-1 | `failure_only_retries_on_user_activation_and_reports_rejection`: Enter/Space마다 명시적 한 번, 유휴 재시도 없음, false 거절 표시와 조회 횟수. |
| 10 | `ten_thousand_lines_construct_only_visible_rows_at_each_position`: 1만 줄의 처음·가운데·끝 모두 생성 행 80개 미만, painted 수 + 4 이내, 선택한 행 실제 paint. `long_alias_collection_is_virtual_and_every_candidate_remains_reachable`: 후보 1천 개의 정보 목록도 같은 가상화. |
| 11 | `tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible`: 패널 안의 Tab/Shift+Tab, 목록 End, 재시도 키. 버튼이 사라질 때 영역으로 포커스를 돌린 뒤 Tab도 확인. 별도 앱 키 바인딩 없음. |
| 12 | 견본과 README의 10분 점검표. 창 제목·패널 탭의 가짜 자료 표시, 실제 실행은 사용자 확인 필요. |
| 13 | 이 보고서의 문구·근거·시험 시간, 최종 gate 및 커밋 범위. |

## 설계 결정과 이유

- Workspace·현재 OpenDocument·현재 SelectionModel·KnowledgeSupply를 관찰한다. 문서나 프로젝트가 바뀌면 이전 엔터티의 구독을 놓고 현재 엔터티에 연결한다. origin의 문서·Editor 정체성, 현재 stamp, Presence를 확인한 뒤에만 Row::command_name과 catalog.lookup을 사용한다.
- 명령 정보 준비와 KB 본문 준비는 별개다. 문서·선택·지식이 바뀐 때만 명령 정보를 준비하며, 카드의 같은 결과 Arc를 단순 관찰하는 일은 본문을 다시 나누지 않는다. 준비·정렬 없는 렌더는 이미 준비한 SharedString과 가상 목록 엔터티를 조합한다.
- catalog 조회·문구 준비·본문 물리 줄 분할과 큰 행 묶음 해제는 백그라운드다. 게시 전에 현재 입력과 세대 토큰을 재확인한다. 늦은 준비 결과가 새 선택을 덮지 않는다.
- 정보와 본문은 각각 고정 높이 VirtualList이며 스크롤 막대를 켠다. 허용 Params 키와 원문 Params를 같은 정보 행의 두 열에 둔다. 키 목록을 schema로 취급하지 않는다.
- 모호한 조회에서는 모든 후보 이름과 일치한 철자를 보여 주고 후보를 자동 선택하지 않는다. 후보 개별 탐색 기능은 추가하지 않았다.
- 요청은 선택·문서·지식 세대 변화에만 연결했다. 관찰·시간 경과로 재요청하거나 실패를 자동 재시도하지 않는다. 같은 지식의 캐시·진행 중 요청 조정은 모델이 맡는다. 새 지식이 도착하면 현재 선택의 카드를 한 번 요청한다.
- 이전 카드의 낡음은 최신 모델 스냅샷에서 즉시 읽는다. 지식 재조회 중 이전 카드를 보존하고 낡음을 표시하며 새 결과로 교체한다. 새 행을 고르거나 선택을 없애면 이전 카드 표시를 즉시 비운다.
- 긴 문구·본문 줄은 TruncatedLabel과 원문 툴팁을 쓴다. 줄 끝 바이트를 보존한다. sources를 경로로 해석하거나 열지 않는다.
- 패널 내부는 FocusRegion이다. 자체 키 바인딩 없이 키트 버튼과 목록을 사용한다. 재시도 버튼이 사라질 때 그 버튼의 포커스를 영역으로 복귀시킨다.

### 표시 문구와 근거

| 문구·표시 | 근거 |
|---|---|
| 행을 고르면 그 명령을 보입니다 | brief-v2 매니저 결정 2 |
| 다른 문서 또는 이전 편집 세대 / 존재 확인 중 / 현재 문서에 없음 | 접점 2 §10.5·§11 |
| 명령 칸을 읽지 못함 + 이유·행 원문 | Row::command_name, 접점 1 §9.2, HC-191 |
| 이 명령 지식에 없음. 설치본이 그 명령을 모른다는 뜻은 아닙니다 | 접점 5 §3 |
| 명령 지식 없음 / 조회 중 / 실패 / 빈 명령 지식 (명령 0개) | 접점 2 §13.2·§13.3, AGENTS §2.5 |
| 알려짐 / 제공 안 됨 / 연동 미검증 + HC ID | CAT-5, 접점 5 §2, UX §3 |
| 허용 Params 키와 행 Params 원문·미확정 이유 | 문서 04 §1 L19, CAT-5, HC-150·HC-199 |
| 대역 + 시나리오 / 지식의 출처 + 경로 | 접점 2 §13.4, PRF-1 |
| 프로필·명령의 출처: 사용 불가(설치본에 프로필 기능 없음) | brief-v2 결정 3, PRF-1·AC-P.1 |
| KB 카드 조회 중 / 받음 / 실패 + 종류·원문 / 사용 불가 + 모델 이유 | 접점 2 §13.6 |
| 낡음 · 지식이 바뀜. 새 요청의 결과로 바뀝니다 | 접점 2 §13.6, brief-v2 결정 4 |
| 부분: 이어 읽는 방법이 정해지지 않아 더 읽지 않았음(Q-05) | 문서 01 §5, HC-011·HC-161·HC-203, 가정 목록 §14.4 |
| 전부: 이어 읽기 키가 없음. 명령 설명의 완전성을 확인한 것은 아님 | HC-203, brief-v2 추측 금지 |
| 요청 id / 응답 id / 연동 미검증 (HC-162, HC-203) | 접점 2 §13.6 |
| 출처 식별자 (파일 링크 아님) | 문서 01 §5, HC-012 |
| 다시 시도 / 접수됨 / 접수 안 됨 + 현재 상태 이유 | 접점 2 §13.6, brief-v2 결정 4 |

## gate 출력

최종 소스 고정 뒤 다음 명령으로 검증했다. 빌드는 MSVC Rust 1.98.1, 병렬 수는 지시대로 2다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md
```

- 최종 gate: **PASS, 429.3365611초**(벽시계). 로그: `target/t100-gate-r2-verified.log`.
- 최종 gate의 시험 출력에서 passed 합계 **1,212개**, 실패 0개. 새 패널 시험 **14개, 2.70초**.
- 앞선 `cargo test -p hbs_view_command --all-targets -j 2 --offline`: 패널 14개 3.37초, 견본 fixture 시험 1개 0.05초 통과. 실제 견본 main이나 native 창을 실행하지 않는 시험이다.
- 첫 gate는 37.7579389초에 견본의 불필요한 unit 바인딩으로 실패했다. 바인딩을 없앴다. 다음 gate는 821.870863초에 통과했으나 실행 도중 마지막 상태 문구·시험 수정이 있었으므로 최종 근거로 삼지 않았다. 위 429.3365611초 gate는 그 수정을 포함해 소스를 고정한 뒤 새로 시작했다.
- `git diff --cached --check` 통과. 최종 커밋은 r1 커밋에 이어진 `a7e43b57ee55ddff69249b1615473fef3ea7aca8`; 변경 경로 9개 모두 허용 범위다. 커밋 뒤 dev-b 작업 트리는 깨끗하다.

최종 새 패널 시험 출력:

```text
Running unittests src\lib.rs (target\debug\deps\hbs_view_command-57c801160d2f9837.exe)

running 14 tests
test tests::empty_catalog_and_unavailable_failed_supply_stay_distinct ... ok
test tests::ten_thousand_lines_construct_only_visible_rows_at_each_position ... ok
test tests::failure_only_retries_on_user_activation_and_reports_rejection ... ok
test tests::partial_tokens_remain_raw_and_never_continue ... ok
test tests::document_project_and_deleted_row_never_rebind_equal_row_ids ... ok
test tests::absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup ... ok
test tests::reload_marks_old_card_stale_and_requests_new_generation_once ... ok
test tests::late_card_does_not_replace_new_selection_or_empty_selection ... ok
test tests::tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible ... ok
test tests::long_alias_collection_is_virtual_and_every_candidate_remains_reachable ... ok
test tests::unique_alias_fields_raw_params_and_p11_evidence ... ok
test tests::card_unavailable_reason_and_stale_failure_retry_rejection_are_visible ... ok
test tests::malformed_command_and_unresolved_params_preserve_raw_input ... ok
test tests::selection_catalog_states_and_non_row_guidance ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.70s
```

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 20 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-6513f90bd8e64997a6acdf00c4e91242.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 gate의 실패 부분 원문(현재 수정 완료):

```text
error: this let-binding has unit value
   --> crates\hbs_view_command\examples\command.rs:173:13
    |
173 |             let _ = cx.update(|cx| choose(&opened, Some(0), cx));
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_unit_value
    = note: `-D clippy::let-unit-value` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::let_unit_value)]`
help: omit the `let` binding
    |
173 -             let _ = cx.update(|cx| choose(&opened, Some(0), cx));
173 +             cx.update(|cx| choose(&opened, Some(0), cx));
    |

error: could not compile `hbs_view_command` (example "command") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

## 접점

기존 접점 변경 없음. 조립용 생성 함수는 다음과 같다.

```rust
pub fn create(
    workspace: Entity<Workspace>,
    supply: Entity<KnowledgeSupply>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<CommandPanel>
```

셸의 Panel::new 생성 콜백에서 그대로 호출한다. 등록 예는 라이브러리 문서 주석과 README에 있다. 별도 키 등록 함수는 필요 없다. 견본은 같은 함수를 Region::Right에 등록한다. 가짜 자료는 `crates/hbs_view_command/fixtures/sample.rs`, 재사용한 응답 장벽은 기존 T084의 `crates/hbs_project/fixtures/cards.rs`다.

## 지시서와 다른 점, 남은 것

구현 범위 차이 없음. 보고 경로와 gate 지시서는 fix-r2의 report-r2.md 및 brief-v2.md를 따랐다. 실행 파일 조립, 실제 대역 classified·next-offset 점검, Expect/Params 키 후보, 프로필 기능은 지시서대로 범위 밖이다.

**사용자 확인 필요:** 실제 글리프·툴팁·스크롤·높은 DPI 외관과 native 키 조작. 견본 창은 띄우지 않았고, 화면·창 읽기나 데스크톱 입력 합성을 하지 않았다. 실제 hilbench·장비·AI 에이전트를 실행하지 않았다. 시험의 입력은 GPUI TestPlatform 안에서만 발생한다.

사용자 점검 명령(먼저 저장소 루트에서 ops/env.ps1 초기화):

```powershell
cargo run --locked -p hbs_view_command --example command -j 2
```

메뉴에서 전체·다른 응답 id, next_offset, next_part, 실패와 다시 시도, 1만 줄, 모호, 없음, 빈 명령을 고르고 README의 10분 점검표를 따른다. 가짜 CSV·설정은 실행 파일 옆의 매번 새 전용 폴더에만 만든다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

루트 Cargo.toml은 members 한 줄, Cargo.lock은 hbs_view_command 항목만 추가했다. gpui_platform은 fix-r2가 승인한 dev 의존이며 일반 의존에 넣지 않았다. 새 외부 패키지·버전·feature 변경은 없다(gpui 시험의 승인된 test-support 제외).

외부 Rust 코드를 복사하지 않았다. GPUI 시작 API는 고정 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 gpui와 gpui_platform 공개 표면을 확인했으며 두 크레이트의 라이선스는 Apache-2.0이다. 견본 시작과 시험 조립은 이 저장소의 기존 패턴을 사용했다. 아이콘·테마·툴팁은 hbs_ui를 그대로 사용한다.

일반 의존성 확인 명령과 출력:

```text
> cargo tree --locked -p hbs_view_command -e normal --depth 1
hbs_view_command v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_command)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

## "연동 미검증"으로 둔 가정

새 가정 제안 없음. 공급된 근거를 유지했다: 이름 비교 HC-188, CSV/Params 읽기 HC-146·147·148·150, catalog HC-199, 분류 제안 P11 HC-226~230, 카드 id HC-162와 본문·coverage HC-203. Q-05 이어 읽기와 본문 내부 구조는 확정하지 않았다. 대역의 통과를 실제 hilbench 연동 확인으로 세지 않는다.

## 매니저에게 요청

새 요청 없음. r1의 gpui_platform 차단은 fix-r2에서 해소됐다. 후속 조립에서 위 생성 함수를 등록하고 실제 대역 점검을 이어가면 된다.

## 사용자 지시

> [dev-b] T100 r2: D:\hbstudio-wt\coord\tasks\T100-command-panel\fix-r2.md를 읽고 수행


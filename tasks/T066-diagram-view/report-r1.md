# T066 r1 보고
- Instruction-Rev: 10
- task: T066-diagram-view | round: 1 | status: done
- branch: task/T066-diagram-view | commit: 0d8741cfe953e37ebf6891e9fa477c37c0f54a47 | gate: PASS

## 변경 요약

`hbs_view_diagram`을 추가했다. `Analysis`의 TC·슬롯 순서, Action·Wait 순서, 공유 관측 규칙·결정 행, 직접 대기·조건 대기 상한, 증거 세 모양을 고정 높이 가상 목록으로 표시한다. 원문 및 미확정 이유를 보존하고 선택한 항목의 상세에서 계산 규칙·가정·공급 근거를 볼 수 있다.

프로젝트 공유 선택의 Row·Slot·TestCase를 보내고 받는다. 문서 stamp와 catalog 세대가 다른 결과는 낡음이며 선택 전송을 차단한다. 처음 표시 준비 전은 계산 중이다. 문서 교체·해제 및 Editor 교체 시 이전 행의 선택과 포커스를 정리한다.

제품 앱 등록은 지시서대로 하지 않았다. 파일 IO 없는 별도 개발용 견본을 release로 빌드했다. 견본이나 실제 창을 실행하거나 읽지 않았다.

## 수용 기준별 근거

시험 위치는 `crates/hbs_view_diagram/src/tests.rs`, 견본 시험은 `examples/diagram.rs::tests`다. 기대값의 문서 절·줄은 각 시험 옆에 적었다.

| 기준 | 근거 |
|---|---|
| 1 | gate 구조·의존성 검사 PASS. 일반 의존 트리는 아래에 원문을 첨부 |
| 2 | 변경은 새 패키지, members 한 줄, lock의 새 패키지 항목뿐. 제품 소스에 파일·프로세스·네트워크 호출 없음 |
| 3 | `numeric_slot_order_nonadjacent_actions_and_both_gap_scopes`: 숫자 순서, 비인접 행의 파일 순서, TC 한정·전체 소속 미확정과 원인 |
| 4 | `four_observation_rules_tied_winners_and_unknowns`: 100/300/300 + Expect 1000의 300과 동률 결정 행, Expect-only 40, 최소 5, zero-cycle 뜻, 미확정 |
| 5 | `direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate`: 50/100, 100/0, 빈 값·비수치·0·음수, 조건 상한 250·미확정, WindowTime 출처, 대기 성격 미제공 수 |
| 6 | `actual_paint_records_shapes_axes_source_and_exact_text`: 일반 Action은 순서 번호만, 상대 시간축·ms 없음 |
| 7 | `three_evidence_shapes_have_no_judgment_or_invented_capture_timestamp` 및 실제 paint 기록 시험: 0~300 구간, 끝 부근 지점, 시각 없는 연결; 미제공·Other·관측 미확정·분류 미확정; 판정 시점 미정 |
| 8 | 위 두 시험의 도형·축 문구, `Graphic::label`, `labels.rs`: 생성하는 모든 ms 문구에 계획 출처. 합계·프레임 수 없음 |
| 9 | `absent_and_empty_catalogs_are_distinct_and_names_are_never_guessed`: None과 공급된 빈 Catalog의 서로 다른 문구, 모든 분류 미확정 |
| 10 | `first_result_edit_and_catalog_staleness_block_selection_until_new_display`: 최초 계산 중, 편집 게시 사건 안에서 이전 결과의 낡음과 선택 차단, 새 450 값, 별도 catalog Arc 세대의 낡음. sleep 없이 시험 실행기와 게시 사건 순서 사용 |
| 11 | `shared_row_slot_tc_selection_external_highlight_missing_and_document_release`: Enter·클릭, 세 선택 종류·현재 stamp, 외부 Row 선택의 노출, Missing 강조 제거, 삭제된 상세 포커스의 목록 복귀. 자세한 근거는 `exact_decoded_cells_raw_source_and_detailed_provenance_are_retained` |
| 12 | `ten_thousand_rows_construct_only_visible_range_at_start_middle_and_end`: 10,000행 → 20,001 표시행; 처음·중앙·끝에서 생성 수 40 미만, paint 행 수 + 측정 4 이하. 그리기 기록도 보이는 범위만 유지 |
| 13 | `panel.rs::prepare`가 GPUI background executor에서 `prepare_analysis` 호출. `render`는 고정 개수 상태 및 두 VirtualList 엔터티, visible callback은 해당 한 행만 사용 |
| 14 | 원문 셀 시험의 한글·둘레 공백·인용값 동일성. `long_exact_description_has_a_tooltip_and_font_extremes_keep_rows_bounded`: 실제 Description 영역을 hover해 툴팁 표시, 전체 원문 전달, UI/내용 글꼴 극값과 행 경계 |
| 15 | `keys_jump_headings_and_details_use_region_focus_without_reserved_keys`: 명시 문맥, 입력 키맵보다 선등록, 슬롯·TC 이동, 상세 열기/닫기, Tab 후 버튼 Enter, 목록으로 포커스 복귀. 예약 F 키·셸 Ctrl-Alt 키 없음 |
| 16 | release 견본 빌드 PASS. `fake_title_and_both_document_examples_are_drawn`: 시험 플랫폼 제목과 그려진 패널 머리의 가짜 표시, 문서 02 원문과 5ms 규칙. 견본 파일 IO 없음 |
| 17 | 아래 15분 이내 사용자 점검표 |
| 18 | 새 라이브러리 시험 13개, 0.72초; 견본 시험 1개, 0.04초. 최종 gate 128.883초. release 빌드 93.883초. API 출처는 아래와 NOTICE.md |
| 19 | gate PASS; 허용된 11개 경로만 변경 |

추가 수명 시험 `project_close_releases_document_and_reload_never_reuses_another_editors_cursor`는 프로젝트 close 후 문서 weak handle의 해제, 보일 문서 없음, Reload로 Editor 정체성이 바뀔 때 로컬 커서·상세 포커스의 정리를 확인한다.

## 설계 결정과 이유

### 표시 행과 비용

표시 행은 TC 머리, 슬롯 머리, Action, Wait, Expect, 분류 미확정, 자리 못 정한 행이다. TC·슬롯 머리와 내용 행의 배경·왼쪽 경계로 묶음을 구분한다. 알려진 슬롯은 `plan.order.known_slots`, 명령 순서는 `action_order`를 사용한다. 미확정 Action 순서는 파일 위치로만 보이며 "순서 아님"을 붙인다. 슬롯을 하나도 갖지 못한 알려진 TC도 머리와 불완전 표시를 남긴다.

표시 준비는 새 파생 결과 게시 또는 입력 교체 때 백그라운드에서 한다. 결과는 원래 `DerivedResult`의 stamp/catalog 세대와 함께 보관하며, 새 요청 토큰과 다른 완료값은 게시하지 않는다. 문서 및 파생 모델 관찰은 weak 수명이고, 프로젝트가 문서를 놓으면 패널도 해제를 관찰한다.

`Analysis`에 Description 셀이 없으므로 정확히 그 결과의 `plan.inputs.document_source`를 hbs_doc으로 읽는다. 새 파싱의 RowId를 기존 분석 ID로 사용하지 않고 원문의 span 시작으로 표시 셀만 연결한다. 실행 의미의 재계산·보정은 하지 않는다. 따라서 낡은 분석의 Description을 최신 문서의 행과 섞지 않으며 Analysis 하나만 받는 견본도 같은 표시 준비를 쓴다.

행·줄·선택 위치 색인은 준비 때 만든다. 행 수 N, 슬롯 수 S, 원문·근거 총량 P에 대해 준비는 O(P + N + S log S), 저장은 O(P + N + S)다. 각 행의 상세는 슬롯 상세 배열을 Arc로 공유한다. 슬롯 원인 목록을 Expect마다 복제하지 않는다. 슬롯·TC 키 이동은 준비된 인덱스에서 이진 탐색한다. 준비된 대규모 결과의 교체·해제도 background executor로 보낸다.

`render`에는 해석·정렬·문서 순회·IO가 없다. 상태 항목 수는 고정 상한이며, 행 만들기는 키트 `VirtualList`의 visible callback뿐이다. 상세 목록도 가상화한다. `DiagramFrame`/`RowPaint`는 실제 제출 문구·도형 종류·상대 축·행 경계만 담으며 전체 상세 배열이나 화면 바깥 행을 붙들지 않는다. OS 화면이나 창을 읽는 기록이 아니다.

### 모양과 문구 표

색은 기존 테마 토큰만 사용한다. 구간은 양 끝 경계가 있는 선, 상태 확보는 끝 부근의 마름모, 데이터 연결은 사각형과 미정 끝점 `?`, 직접 대기는 블록, 조건 대기는 짧은 선들의 점선이다. 숫자 시간에서 Action x좌표·누적 시간·실제 완료 시각을 만들지 않는다. 도형의 5rem 폭은 표시 치수이며 시간 비례 길이가 아니다.

규칙 이름의 전체 표는 `src/labels.rs::rule`의 exhaustive match이며 각 항목에 `Rule::reference()`를 붙인다. 미확정 표는 같은 파일의 `reason`, 문서 판독 사유 표는 `uncertainty`다. 문자열로 사유를 비교하여 분기하지 않는다.

| 규칙/사유 | 표시 | 근거 |
|---|---|---|
| ActionMaximum | 계획 공유 관측 N ms · Action 최댓값 · 결정 줄 모두 | 문서 03 §1 L14,19~20 / Rule::reference |
| ExpectMaximum | 계획 공유 관측 N ms · Expect-only 최장 | 문서 03 §1 L15 |
| ActionExpectZeroMinimum | 계획 공유 관측 5 ms · 최소 관측(계획 5 ms) | 문서 03 §1 L16 |
| ActionOnlyZero | zero-cycle: 추가 공유 대기 없음(inline 동작은 수행) | 문서 03 §1 L17·§3 L47 |
| CatalogUnavailable / CommandMissing | 명령 지식 없음 / 공급된 명령 지식에 일치하는 명령 없음 | hbs_plan.md §2·§7 |
| ClassificationNotProvided / OtherClassification | 분류 제공 안 됨 / 이 버전이 모르는 분류와 원문 | hbs_plan.md §7, HC-154 |
| CommandCellUnavailable / Empty / DocumentInput | 읽을 수 없는 셀 / 빈 명령 / 원래 문서 판독 사유 | hbs_plan.md §7·§8, HC-191 |
| IdentityUnavailable / UnplacedRows | 컬럼·입력 상태, 불완전한 TC/전체 범위, 미배치 행 참조 | hbs_plan.md §4·§7 |
| EmptyWaitTime / WaitTimeNotation / Overflow / NonPositive | 비어 있음 / 숫자 표기 미확정 / Studio 표현 범위 초과 / 양수가 아님 | 문서 03 §3 L48, HC-189 |
| WaitCompositionUnspecified | Wait와 공유 cycle의 합성 미정 | hbs_plan.md §6, HC-153 |
| WaitBehaviorNotProvided / Other / ClassificationWaitMismatch | 조건 대기인지 모름 / 모르는 원문 / 분류와 대기 성격 불일치 | hbs_plan.md §6.1, HC-213 |
| 조건 상한의 Missing/Ambiguous/Empty/Notation/Overflow/NonPositive | 공급 키 없음·복수 후보·빈 값·숫자 표기·표현 범위·양수 조건을 각각 표시 | hbs_plan.md §6.1, HC-214 |
| ConditionalWaitCycleUnspecified | 조건 대기의 cycle 기여 미정 | 문서 03 §3 L50, Rule::ConditionalWaitCycle |
| EvidenceKindNotProvided / OtherEvidenceKind | 증거 종류 제공 안 됨 / 모르는 원문 | hbs_plan.md §13, HC-190 |
| SlotObservationIncomplete / EvidenceRowUnplaced | 관측 창 미확정과 슬롯 참조 / 소속 미확정과 미배치 행 참조 | hbs_plan.md §13 |
| ClassificationEvidenceMismatch / CannotCheck | 증거 표현 불가와 원인; 증거 도형 없음 | hbs_plan.md §13 |
| JudgmentTimeUnspecified | 판정 시점 미정 | 문서 03 §4 L58, HC-063 |

미확정 이유는 원인 줄 번호와 함께 전부 보관한다. 한 줄 폭을 넘는 문구는 키트 툴팁으로 전체를 보고, 상세 목록에서도 읽는다. 원문의 Command·Description은 trim이나 대소문자 변환 없이 보인다. "모든 시간에 계획"은 생성한 시간 라벨의 규칙이며, 문서 02의 Description 원문 `100ms 직접 대기` 등 사용자가 쓴 글자를 고쳐 쓰지는 않는다.

### 선택과 키

공유 선택의 확정 강조는 왼쪽 강조선이고 목록 커서는 키트의 선택 배경이다. Present인 현재 문서의 선택만 항목 색인으로 찾아 노출한다. Checking은 확인 중, Missing은 확정 강조와 목록 선택을 지우고 이웃을 고르지 않는다. Enter와 클릭 전에도 stamp/catalog 세대를 재검사한다. 오래된 paint에서 발생한 클릭은 준비 결과 Arc 정체성으로 거절한다.

| 키 | 동작·문맥 |
|---|---|
| Up/Down/Home/End | 키트 목록의 커서 이동 |
| Enter | `HbsDiagramList`에서 현재 항목을 공유 선택으로 보냄 |
| Alt+Down / Alt+Up | `HbsDiagram`에서 다음/이전 슬롯 |
| Alt+PageDown / Alt+PageUp | 다음/이전 TC |
| Alt+Enter | 자세한 사실 열기/닫기 |
| Escape | 자세한 사실 닫기, 상세에 포커스가 있으면 목록 복귀 |
| Tab / Shift+Tab | 전달받은 FocusRegion 안에서 목록·상세 버튼·열린 상세 목록 순환 |

버튼 Enter는 목록 선택 키에 가로채이지 않는다. F5/F6/F9/F10/F11, 셸 Ctrl-Alt 조합은 등록하지 않는다.

## gate 출력

최종 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T066-diagram-view\brief.md
```

최종 gate의 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-e321be8d0fb14aa2a29c5eadfc5f3f40.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최종 gate 실패 부분은 없다. 개발 중 clippy 및 시험 오류를 수정한 뒤 전체 gate를 다시 통과시켰다. 전체 로그는 작업 트리의 `target/t066-gate-r1.log`에 있다.

## 접점

확정된 기존 접점 변경이나 새 접점 제안은 없다. 후속 조립 작업이 사용할 표면:

- 생성: `cx.new(|cx| DiagramPanel::new(project, document, appearance, region, window, cx))`. `region`은 셸의 해당 영역 `FocusRegion`을 전달한다.
- 문서 교체/해제: `panel.set_document(Option<Entity<OpenDocument>>, window, cx)`. None은 "보일 문서 없음"이며 이전 구독·문서 참조·표시를 놓는다.
- 키: 앱 초기화에서 `install_diagram_keymap(cx)`를 호출하고, 다른 모든 앱 바인딩까지 등록한 다음 마지막에 `install_text_input_keymap(cx)`를 호출한다.
- 관찰 없는 입력: `DiagramPanel::from_analysis` / `set_analysis`; Analysis와 견본 머리 문구를 받는다. 제품 fallback이 아니다.
- DIAG-4가 얹힐 자리: `prepare_analysis`의 TC/슬롯/행 인덱스에 같은 Analysis의 relations를 연결하여 가시 행별 트랙 조각을 준비하고, `drawing::row`에 별도 열로 그릴 수 있다. 슬롯 간 누적 시간축을 만들 필요가 없다. 실제 트랙과 연결 후보 표시는 이번 구현에 없음.

## 지시서와 다른 점, 남은 것

수정 범위 및 구현 범위의 이탈은 없다. 지속 자원/context 트랙, 보이는 문서 연결·앱 등록, 재생 키·breakpoint, KB/AI, live/실측, 검사 결과는 다음 작업이다. 실행 파일에는 명령 지식 공급이 없다는 기존 조건을 바꾸지 않았다.

창 없는 시험의 레이아웃·입력 사건 결과를 실제 Windows 글리프·DPI·화면 품질의 인증으로 주장하지 않는다. 다음은 사용자 확인 필요다.

### 사용자 확인 필요 — 15분 이내

1. 아래 명령으로 견본을 실행한다(개발자는 실행하지 않았음).

   ```powershell
   & 'D:\hbstudio-wt\dev-b\target\release\examples\diagram.exe'
   ```

2. 제목과 패널 머리에 "가짜 명령 지식 — 개발용 견본"이 유지되는지 확인한다. 기본 문서의 첫 슬롯은 계획 공유 관측 300 ms, Action 최댓값, 결정 줄 3이다.
3. 같은 슬롯의 수신 구간·상태 지점·저장 데이터 연결을 색 없이도 구별할 수 있는지 본다. 상태 지점이 정확한 확보 시각으로 읽히지 않는지, 데이터 연결의 다른 끝이 미정인지 본다.
4. 슬롯 2의 직접 대기 50 ms와 공유 관측 100 ms를 따로 확인한다. 슬롯 3은 직접 대기 100 ms와 "추가 공유 대기 없음"이며 전체 소요가 0이라는 문구가 없어야 한다. 슬롯 4는 최대 250 ms 점선과 "더 짧을 수 있음"이다.
5. "문서 02 · context 예시" 버튼으로 원문 예시를 바꾸고 최소 관측 5 ms와 다음 슬롯의 직접 대기 100 ms를 확인한다. 전환 때 계산 중 표시는 실제 준비가 끝나면 사라져 짧게 보일 수 있다.
6. Up/Down, Alt+Up/Down, Alt+PageUp/PageDown, Alt+Enter, Escape, Tab/Shift+Tab을 써 본다. 상세에서 분류·WindowTime·대기 성격·증거 종류·규칙·HC 근거와 원문을 읽는다. 이 견본에는 프로젝트 공유 선택 연동이 없다.
7. 긴 한글 Description의 말줄임·전체 툴팁과 둘레 공백·인용값을 보고, 높은 DPI 및 좁은 창에서 글리프·도형·포커스 테두리를 확인한다.
8. "계획(Studio 계산)", "연동 미검증", "판정 시점 미정"을 확인한다. 낡음·공유 선택 차단은 모델 없는 견본에서 재현하지 않는다. 해당 경로는 창 없는 모델 시험으로 검증했으며, 실제 사용자 화면 확인은 후속 앱 연결 때 필요하다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존은 gpui, hbs_ui, hbs_project, hbs_doc, hbs_plan, hbs_catalog다. dev 의존은 gpui test-support와 gpui_platform뿐이다. 새 외부 패키지는 없다. 루트 Cargo.toml은 members 한 줄, Cargo.lock은 hbs_view_diagram 항목 13줄만 추가했다.

```text
hbs_view_diagram v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_diagram)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_plan v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_plan)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

외부 구현 코드를 복사하지 않았다. GPUI 공개 API를 확인한 출처는 zed 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, `crates/gpui/src/app/{context,entity_map,async_context,test_context}.rs`, `window.rs`, 시험 플랫폼 `platform/test/window.rs`이며 Apache-2.0이다. 패키지 NOTICE.md 및 사용 지점 주석에 기록했다. 기존 hbs_ui 위젯·테마·아이콘의 출처는 해당 패키지 NOTICE.md를 따른다. GPL 모듈 구현은 읽거나 가져오지 않았다.

견본 빌드:

```powershell
cargo build --locked --release -p hbs_view_diagram --example diagram -j 4
```

산출물: `D:\hbstudio-wt\dev-b\target\release\examples\diagram.exe`. 빌드 결과 PASS. 실행하지 않았다.

## "연동 미검증"으로 둔 가정

새 가정은 만들지 않았다. `Fact::basis`의 rules/assumptions/catalog_evidence를 별개로 표시한다. 기존 HC-146~150·187·191의 문서 판독, HC-151~154의 계획/분류, HC-188~190의 조회·공급/직접 대기·증거, HC-205·206의 증거 위치, HC-213·214의 조건 대기를 확인된 연동으로 올리지 않았다. 가짜 명령 지식은 시험과 견본 내부에만 있으며 미검증 근거를 갖는다.

## 매니저에게 요청

코어·키트 접점 변경이나 추가 의존성 요청은 없다. 후속 작업에서 보이는 문서 및 중앙 패널 등록을 위 표면에 연결하고, 사용자 점검 결과로 실제 화면 확인 항목을 닫아야 한다.

## 사용자 지시

> [dev-b] T066 r1: D:\hbstudio-wt\coord\tasks\T066-diagram-view\brief.md를 읽고 수행

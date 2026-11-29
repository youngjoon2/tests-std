# UIX 검토 (몫 2: 트리, CSV, 슬롯, 다이어그램)
- reviewed_commit: 82a541f18705ed173c94da54e8363be642b70226 | base: f67aa0aead6c9d4fb0580c4e31044b77849cfe40 | verdict: 수정 필요

판정은 수정 필요다. 주요 결함 다섯은 정직성 둘(F1, F2), 키가 바뀐 것 하나(F3), 시험 공백 둘(F4, F5)이다. 파일은 고치지 않았다. 다른 검토자의 `review.md`를 덮어쓰지 않으려고 검토 본문은 이 메시지에만 둔다. 마지막 줄은 아래에 있다.

## 수행한 검증
- 읽은 것:
  - `D:\hbstudio-wt\g1\AGENTS.md`(Rev 20)
  - UIX-B 지시(추가 1~3), `scope.txt`, `status.md`, `report.md`
  - UIX 지시(추가 1~6)와 `report.md`의 관련 행
  - ADR 0038, 0052, 0053
  - 확정 견본 `D:\hbstudio-wt\coord\packages\UIX\ui-mock.html`의 HTML·JS 원본(트리, CSV, 슬롯, 다이어그램 부분)
- diff 범위: `git diff f67aa0a...82a541f1`를 끝까지 읽었다.
  - 대상: `crates/hbs_view_explorer`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`
  - `crates/hbs_workspace`: `index.rs`, `lib.rs`, `project.rs`, `scan.rs`, `scenario_file.rs`
  - 빼고 본 것: `settings.rs`, `fixtures/settings.rs`, 설정 시험, `contract27`의 설정 줄
- 함께 읽은 계약 문서: `hbs_view_*.md`(넷), `hbs_workspace.md`의 새 절
- 판단에 필요해 함께 본 코드:
  - 변환기 `hbs_plan/src/scenario_csv/{mod,reverse}.rs`, 투영 `hbs_plan/src/projection.rs`
  - 키트 `hbs_ui/src/{tree,list,table,theme}.rs`
  - `hbs_workspace/src/{beside,derived,analysis}.rs`의 프로필 해석
  - 조립 시험 `hbstudio/tests/{test_formats,fx_ui1b/views,lang/panels,measurements}`
- render 안의 일:
  - CSV 표와 대응 줄은 배경(`refresh`의 `background_spawn`)에서 짓는다.
  - 탐색기 행은 배경 빌드다.
  - 다이어그램 행과 표지 범위는 `Visible::build`(배경)에서 짓는다. render는 고른 행 하나와 고정 일곱 범례만 다룬다.
  - 슬롯 요약은 `Built::new`(배경)에서 짓는다.
  - render에 해석, 정렬, 문서 크기에 비례하는 할당이 없다.
- 가상화와 고정 높이:
  - 카드 레일은 `uniform_list`에 5 rem 고정이다.
  - CSV는 키트 `Table`, 사슬은 `VirtualList`, 역할 줄은 `VirtualList`다.
- 스냅샷 복제: `Indexed`에 더한 필드는 Arc 둘이다. `Visible`과 `Grid`는 Arc와 Rc로 공유한다. 싸다.
- 하지 않은 것: cargo, gate, 그림 보기(AGENTS 4절).

## 수용 기준 대조
UIX-B 지시의 수용 기준 기준이다.

1. **견본대로인가: 대체로 그렇다.**
   - 구현된 것: 트리 세 구역과 [Tests | Folders], 슬롯 세 칸(Slots·Timeline+Rows·Details), 다이어그램의 줄 맞춘 한 행과 붙은 축 머리·Selected·범례, CSV 표(6열+`.hbt`, 띠, Details)와 거부 표(줄·이유·세부·원문).
   - 다른 점 일부는 보고에 없다(F7d, F8, F9).
2. **새 구조를 보는 시험: 부분 충족.**
   - 트리 세 구역과 항목, 고른 프로필: `scripts_commands_and_profiles_come_from_the_index`, `selected_profile_expands_declared_role_types_and_simulation`, `bound_profile_follows_the_current_choice_and_later_changes`.
   - CSV 열·띠·대응 줄·거부·Details 내용: `decoded_fields_slot_bands_and_details_follow_the_source`, `refusal_keeps_the_source_and_uses_the_translated_detail`, `csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`.
   - 다이어그램: 행 안 정렬과 Selected는 `fx_lane` 보강이 본다. Selected의 내용은 조립 시험 `lang::panels`가 본다.
   - 슬롯 보기: 카드·Timeline·Rows·Details의 내용을 보는 시험이 없다(F4).
3. **UI 14 잘림:** Tests/Folders 단추, CSV 머리, 슬롯 머리 단추는 시험이 본다. 구역 머리 힌트, 카드 글, Selected·범례 글은 시험이 없다. 이 글들은 `TruncatedLabel`로 줄임과 툴팁이 있다.
4. **명령·키·낱말·정직성: 미충족.** F1, F2, F3, F7a.
5. **gate:** UIX 보고에 82a541f1에서 PASS로 적혀 있다. 다시 돌리지 않았다.

ADR 0053 결정 대조:
- **4(기본만, 자세한 것은 Details):** 충족. Details 항목 일부가 모자라다(F9).
- **5(트리):**
  - 내용은 인덱스에서만 온다: 구문 트리의 `test`·`group`, 기존 프로필 해석기의 역할·타입·`sim`.
  - 파일 종류는 `hbs_files::kind` 표만 쓰고 이름에서 짐작하지 않는다.
  - 벤치와 그 밖의 파일은 Tests 보기에 없고, 시험이 이를 본다.
  - 다만 F1.
- **6(다이어그램):** 부분 충족(F7).
- **7(슬롯):** 부분 충족(F2, F4, F8).
- **8(CSV):** 같은 `convert`를 부르고 거부 낱말도 같다. 띠 표시는 F6, 복제는 F10.

## 결함
F1 [주요] `crates/hbs_view_explorer/src/rows.rs`:255-346 `script_rows`(기본 Tests 보기). 어긴 요구: UIX 지시 판단 3(읽지 못한 것은 지금 규칙의 낱말로 보인다), 정직성 2·6.
   실패 방식:
   - 프로젝트에 읽지 못한 폴더(`EntryKind::Folder`에 `issue`)나 링크가 있다고 하자.
   - Folders 보기는 경고 아이콘과 이유가 있는 행을 보인다(`folder_row`, `link_row`).
   - 기본 Tests 보기는 그 항목을 `_ => {}`로 버린다.
   - 그 아래의 테스트 파일은 알 수 없는데도 Test scripts 목록은 아무 표시 없이 완전한 목록처럼 보인다.
   - 훑기 전체가 잘렸을 때만 `Too many entries` 행이 있다.
   - 같은 곳에서, 해석하지 못한 DUT 프로필은 접힌 행이 보통 파일 행(아이콘 File, 주석 없음)이다. 펼치기 전에는 쓸 수 없다는 것이 보이지 않는다.
   - 기대: 내용을 모르는 항목과 쓸 수 없는 프로필이 Tests 보기에서도 이유와 함께 보인다.

F2 [주요] `crates/hbs_view_steps/src/view.rs`:769-775 `show_slot_rows`, `rows.rs`의 `SlotRows`, `cards.rs`의 레일. 어긴 요구:
- 정직성 2·6
- 투영 계약(`hbs_plan/src/projection.rs`의 "A skipped test has no part ... it is shown as skipped, not as empty")
- `hbs_view_steps.md` 4(`unresolved` 명령은 원문과 `풀리지 않음`으로 보인다)

   실패 방식:
   - (a) 건너뛴 테스트:
     - 계획이 건너뛴 테스트(`TestProjection.skip`)는 카드가 없다. 그 사실은 테스트 행의 detail `계획 · 건너뜀(…)`뿐이다.
     - 카드가 하나라도 골라져 있으면 Rows는 그 카드의 하위 행만 보인다. 원문 캐럿이 step 안에 있으면 늘 그렇다.
     - 그동안 건너뛴 테스트는 단계 보기 어디에도 보이지 않는다.
     - `loop_values_and_skip_reason_come_from_the_plan_rows`는 고른 카드가 없을 때만 본다.
   - (b) 풀리지 않은 카드:
     - `CardRecord.unresolved`인 카드(풀리지 않은 줄의 raw 카드 포함)가 레일에서 다른 카드와 똑같이 보인다(제목, 줄, 개수, 표식).
     - 레일 코드는 `unresolved`를 읽지 않는다. 그래서 고르기 전에는 `풀리지 않음`이 보이지 않는다.
     - 이전 트리는 모든 행에 Error 아이콘과 `풀리지 않음`을 보였다.
   - 기대: 건너뜀과 풀리지 않음이 레일에서도, 카드를 고른 상태에서도 보인다.

F3 [주요] `crates/hbs_view_diagram/src/view.rs`:815-845(사슬의 키), `crates/hbs_view_steps/src/cards.rs`:120-157(레일의 키). 어긴 요구: 수용 기준 4(지금 있는 키 그대로), `hbs_view_diagram.md`의 "사슬의 고정 높이 트리", `hbs_view_steps.md` 5절(`enter`, `space`).
   실패 방식: 다이어그램의 사슬이 키트 트리에서 `VirtualList`와 손으로 쓴 키 처리로 바뀌었다.
   - 펼친 call 아래 줄에서 `←`: 전에는 부모 줄로 갔고, 이제 아무 일도 없다.
   - 펼친 상자에서 `→`: 전에는 첫 자식으로 갔고, 이제 아무 일도 없다.
   - Enter/Space를 누른 채 두면: 전에는 한 번만 접혔고(`!event.is_held`), 이제 반복 입력마다 접고 편다.
   - 단계 보기는 `Focusable`이 Rows 트리에서 새 카드 레일로 옮겨졌다. 레일에서 Enter/Space(계약 5절의 선택/접기)와 PageUp/PageDown은 아무 일도 하지 않는다.
   - 이 변경들은 보고에 없다.

F4 [주요] `crates/hbs_view_steps/tests/steps/fx_lane.rs`:235-282. 어긴 요구: UIX-B 수용 기준 2("슬롯 보기의 카드·Timeline·Rows·Details … Details의 내용").
   실패 방식:
   - 보강한 시험은 구역 머리 넷의 배치와 단추 글 폭만 본다.
   - 아무 시험도 보지 않는 것:
     - 카드의 제목, 줄, 종류별 개수, 미리보기
     - 카드를 고르면 Rows가 그 카드 하위로 좁혀지는 것
     - Timeline의 역할 줄과 창 끝 점선, `In order · no time window`
     - Details의 원문, 줄, 계획 시간
     - [Go to line]이 `GoToLine`을 내는 것
   - 예: `slots::build`가 개수를 다른 카드에 더하거나, Details가 고른 행 대신 다른 행을 보여도 모든 시험이 통과한다.
   - 보고가 적은 "잡는 변이"(Slots·Timeline·Rows·Details 누락)는 머리 글에만 해당한다.

F5 [주요] 보고가 시험했다고 적은 동작을 잡는 시험이 없다.
   - (a) .hbt→CSV 거부 표의 활성(Enter/두 번 누르기 → `TestFormatEvent::GoToLine`, `crates/hbs_view_source/src/test_format.rs`:233-243)
     - 이번에 새로 바뀐 경로다.
     - `a_refused_row_of_the_converted_view_leads_to_its_line`은 CSV→.hbt 방향(트리 경로)이다.
     - 보고가 근거로 든 시험은 활성을 보지 않는다: `refusal_keeps_the_source_and_uses_the_translated_detail`(순수 함수), `view_source_leads_back_from_the_csv_view`(명령).
   - (b) 기본 Tests 보기의 태그 필터(`rows.rs`:262-279)
     - 하니스(`tests/support/mod.rs`:106)가 기존 탐색기 시험을 모두 Folders로 돌린다.
     - 새 시험 넷에는 필터가 없다.
   - (c) `crates/hbs_workspace/src/project.rs`의 `index_saved`에서 DUT 프로필 저장 시 다시 훑기: 시험이 없다.
   - 실패 방식: 셋 중 어느 것을 깨도 모든 시험이 통과한다.
     - 거부 표가 `GoToLine`을 내지 않는다.
     - Tests 필터가 읽지 못한 파일을 숨긴다.
     - 조상 프로필을 저장한 뒤 옛 역할이 남는다.

F6 [경미] `crates/hbs_view_source/src/test_format.rs`:216-224. 어긴 요구: ADR 0053 결정 8(슬롯마다 띠, 고른 행).
   실패 방식:
   - 띠가 바뀐 슬롯의 행에서 칸 안쪽 div가 불투명 `PanelBackground`(0x2f343eff / 0xebebecff)를 칠한다.
   - 그 색이 `Table` 행의 `GhostSelected`와 hover 바탕을 덮는다. 그 슬롯의 행을 골라도 칸 여백 띠만 선택색으로 보인다.
   - 띠 자체도 칸의 padding 안쪽, 글 높이만큼만 칠해져 행 전체 띠가 아니다.
   - 기대: 고른 행과 hover가 띠와 관계없이 보이고, 띠는 행 전체다.
   - 코드로 판단했고 그림은 보지 않았다.

F7 [경미] 다이어그램 그리기.
   - (a) `drawing.rs`:158-166: 길이를 모르는 표지(shape 없는 WaitGap·WindowBar·Delay·HoldMark)의 트랙에 `알 수 없음`/`Unknown`을 그린다.
     - `ux.md` 3절에서 계획 길이의 낱말은 `모름(이유)`다(계약 56, "원인도 함께").
     - 행에서는 원인이 빠지고 다른 범주의 낱말이 쓰인다. Selected에는 맞는 글이 있다.
   - (b) `drawing.rs`:133-160: 조건 대기 상한 점선이 트랙 왼끝에서 시작한다. 축에 지령–응답 빗금이 있으면 대기가 기준보다 앞, 빗금 자리 안에서 시작하는 것처럼 그려진다.
   - (c) `view.rs`:793-810: 축이 행과 어긋난다.
     - 축 머리는 뷰 전체 폭을 42/58로 나눈다.
     - 행은 `VirtualList` 행의 좌우 padding 안에서 42/58로 나눈다.
     - 그래서 축과 표지가 padding만큼 어긋난다. 보강 시험은 같은 행 안 두 칸의 y만 본다.
   - (d) 범례(`view.rs`:867-905)에 빗금(지령부터 응답까지, 모름), 상한 점선, 모르는 길이가 없다. 견본의 범례에는 있다.

F8 [경미] `crates/hbs_view_steps/src/view.rs`:234-306, 1473-1530(Timeline의 역할 줄).
   실패 방식:
   - 두 줄의 트랙 폭이 다르다.
     - 역할 줄: 이름 칸 24% 뒤의 남은 폭 전체가 트랙이다.
     - 아래 창 레인(`lane_row`): 26% 뒤에서 `CHIP_REM`(10 rem) 칸을 뺀 폭이 트랙이다.
   - 그래서 같은 `shape.end`가 두 줄에서 다른 x에 그려지고, 창 끝 점선이 레인 축과 맞지 않는다. 역할 줄에는 축 눈금도 없다.
   - 역할 줄은 원문 순서가 아니라 이름 차례(BTreeMap)다.
   - Rows 구역이 Timeline 구역 안에 들어 있다. 견본은 두 구역이 나란하다.

F9 [경미] 견본과 다른 점인데 보고에 없다.
   - 탐색기:
     - Commands·DUT profiles 구역이 처음에 접혀 있다(`view.rs`:232). 견본은 셋 다 펼친다.
     - 그래서 고른 프로필의 「Selected」가 처음에 보이지 않는다.
     - 구역 머리에 개수가 없다.
   - CSV Details:
     - "CSV row", ".hbt 줄 n" 이름표와 슬롯(TC·Sequence)이 없다.
     - within 행의 대응 줄이 expect 줄 하나뿐이다(`csv_grid.rs`:66-68). 견본은 "lines 10-11"이다. WindowTime의 근거인 within 줄이 Details에 없다.
   - 슬롯 Details에 견본의 Slot(Where, Rows)과 Reading이 없다.
   - 다이어그램 행에 견본의 짧은 이름표가 없고, 고른 행이 없으면 Selected가 비어 있다.

F10 [경미] `crates/hbs_view_source/src/csv_grid.rs`. 어긴 요구: AGENTS 10(중복 구현).
   - 117-132행: 이유 낱말 표가 `hbs_plan::scenario_csv::Refusal::label`의 표를 글자째 옮겼다.
   - 54-106행: 변환기(`reverse.rs`의 `step`/`row`)의 행 차례를 뷰에서 다시 걸어, 대응 줄을 위치로 짝짓는다.
   - `display_cells`가 CSV 인용을 따로 푼다.
   실패 방식:
   - 변환기의 낱말이 바뀌면 뷰는 옛 낱말을 보인다.
   - 행 차례가 바뀌면(예: within 아래 여러 줄 허용) 같은 슬롯 안에서 다른 원문 줄을 대응 줄로 보인다.
   - TC#·Sequence 검사는 슬롯을 넘는 어긋남만 잡는다.

F11 [경미] 쓰지 않거나 계약에 없는 공개 API.
   - `StepsView::rows_focus_handle`(`crates/hbs_view_steps/src/view.rs`:424)은 어디서도 쓰지 않는다.
   - `ExplorerView::expand_entry`(`crates/hbs_view_explorer/src/view.rs`:332)는 개발용 장면(`crates/hbstudio/examples/uix`)만 쓰고 `hbs_view_explorer.md`에 없다.

F12 [경미] `crates/hbs_view_diagram/src/view.rs`:540-548. echo를 세운 뒤 `list.select(index)`의 결과를 버린다(삼킨 오류).
   실패 방식:
   - 선택이 거절되면 echo가 남는다.
   - 다음에 사람이 그 행을 고르면 `mark_selected`가 그 사건을 제 것으로 보고 버린다. 원문 선택이 따라가지 않는다.
   - 이전 트리 경로는 실패 때 echo를 지웠다.

F13 [경미] `crates/hbs_view_explorer/src/rows.rs`:283-295와 `view.rs`의 `activate`.
   실패 방식:
   - 저장되지 않은 편집이 있는 파일의 그룹 행에 「Based on saved contents」(OD-30)가 없다. 같은 파일의 테스트 행에는 붙는다.
   - 그룹 행을 활성하면 그룹 줄이 아니라 파일의 처음을 연다.

## 계약의 문제
- `hbs_view_diagram.md` 46행의 "사슬의 고정 높이 트리와 타임라인의 가상 목록"이 그대로 남아 있다. 새 절의 "한 가상 행"과 맞지 않는다. 사슬의 키도 계약에서 정해지지 않은 상태가 됐다(F3).
- `hbs_view_steps.md` 5절의 키 목록이 새 카드 레일과 Rows 트리 중 어느 쪽 것인지 불분명하다.
- 촘촘한 행에 두는 모르는 길이의 낱말을 정해야 한다.
  - 견본의 범례는 "Unknown length (person)"이다.
  - ux.md 3절은 `모름(이유)`다.
  - 주도 세션이 정한다.

## 확인하지 못한 것
- 그림(`D:\hbstudio-wt\g1\target\uix\shots\`)은 보지 않았다. 소유자 확인이 필요한 것:
  - 띠와 선택색(F6)
  - 축 어긋남(F7c, F8)
  - 카드 미리보기 글자(━ ┄ ▬ ▧ ◆ │)가 실은 UI 글꼴에 있는지
  - 좁은 패널에서 구역 머리 힌트의 줄임
- cargo와 gate는 돌리지 않았다. UIX 보고의 PASS를 그대로 둔다.
- 조립 크레이트의 시험과 장면 창, 다른 뷰 크레이트, 설정 파일과 설정 시험은 이 몫이 아니다.

REVIEW UIX-2 82a541f18705ed173c94da54e8363be642b70226 verdict=수정 필요

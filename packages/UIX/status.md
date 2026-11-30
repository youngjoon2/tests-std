# UIX 진행 기록

## fix-6 마무리 · 병렬 핵심 gate PASS

- 최종 커밋 `331108589339e53e1f3ba3fedceb887aa061e616`. 주도 세션의 UIX-B 병합 `08850106` 위에서 조립 시험 두 개의 기대값을 J50의 `4–5줄`과 J61의 자원 보유자 `test`에 맞췄다.
- 기본 96장과 확대·축소 23장 모두 다시 찍었다. 병렬 핵심 gate에서 조립 시험 381개를 포함한 2,769개가 통과했다. [갤러리](../../../g1/target/uix/shots/index.html) · [gate 로그](../../../g1/target/uix/fix6-integrated-core.log)
- G1~G8 판정과 근거를 기록했다. G7② 결과 이력 앞의 빈 펼침 칸은 소유자 확인의 경미 항목으로 남았다. [끝 보고](report.md)

## fix-6 키트 G1·G3 완료 · UIX-B 기다림

- 커밋 `4a072a67aa8391a602c47d349bdd346bfe44a11b` (pkg/UIX).
- G1. 키트 표가 셀마다 해당 글꼴 크기로 줄 높이를 정하도록 고쳤다. CSV 보기는 기존 코드 글꼴과 가로 말줄임을 그대로 쓴다. UI 14 / 내용 15에서 이전 코드가 밑줄을 자르는 현상을 재현했고, 수정 후 세 가지 크기 조합에서 `_`, `g`, `p`, `é`의 모든 잉크 행이 보임을 검사했다. [이전 코드의 실패](../../../g1/target/uix/fix6-cell-before.log)
- G3. Steps에서 본문 크기를 유지하며 굵게 그리려면 `TruncatedLabel::new(id, text, appearance).font_weight(gpui::FontWeight::SEMIBOLD)`를 쓴다. UIX-B는 이를 `setup`, `Boot banner and current`, `Marker in RAM`의 라벨에 직접 지정한다. 전체 이름과 말줄임표가 보이는 폭 모두에서 굵기를 검증했다.
- 키트 시험 460개와 전체 대상·기능 Clippy 통과. [시험 로그](../../../g1/target/uix/fix6-kit-tests.log) · [Clippy 로그](../../../g1/target/uix/fix6-kit-clippy.log)
- UIX-B 기다림.

## fix-5 완료 · 병렬 핵심 gate PASS

최종 커밋 `474e40c90214b01d899685f9293fc4489beb32bf`에 모니터 머리 메뉴와 수동 한계의 선택 동작, 영어 Results 촬영 조건, 실패 조립 시험 네 건의 기대값·화면 검증, +4 양쪽 표의 마지막 열과 CSV 원문 툴팁 검증, 공통 문서와 뷰·셸 계약을 담았다. `pkg/UIX` 작업 트리는 깨끗하다. 보통 병렬 핵심 gate에서 조립 381개를 포함해 2,765개 시험이 통과했고 실패·무시·필터 제외는 모두 0개다. [로그](../../../g1/target/uix/fix5-integrated-core.log)

기본 96장·확대/축소 23장을 다시 찍었고, 모니터 머리 메뉴 그림 5장과 설명서 후보 9장을 확인했다. 끝 보고의 F1~F19 각 행에 담당·판정·그림과 필요한 시험을 적었다. 이 꾸러미의 미결 수정은 없다. 다음은 주도 세션의 main 사본 gate와 소유자 확인이다. [끝 보고](report.md) · [최종 갤러리](../../../g1/target/uix/shots/index.html)

## fix-5 통합 촬영 완료

24개 장면의 기본 96장, 확대·축소 23장, 모니터 머리 메뉴 5장을 다시 찍었다. 119개 갤러리 항목과 부속 다섯 그림의 생성 시각·해시·PNG 청크를 확인하고 설명서 후보 아홉 개를 원본과 화소 단위로 대조했다. 실제 창의 `Stopped`와 모니터 머리 메뉴는 두 언어에서 확인했다. 1400 DIP 창의 +4에서 모니터의 Age·Strip과 CSV 마지막 `.hbt` 열이 막대를 끝까지 끌 때 보이며, 다른 거부 행의 원문 칸을 가리키면 들여쓰기를 그대로 표시하는 조립 시험도 통과했다. 최종 병렬 핵심 gate 진행 중. [갤러리](../../../g1/target/uix/shots/index.html) · [촬영 검사](../../../g1/target/uix/fix5-integrated-verified.log) · [설명서 후보](../../../g1/target/uix/fix5-integrated-manual.log)

## fix-5 병합 후 통합 검증

UIX-B `d98a5b46`을 포함한 병합 `e27c93f4`에서 작업을 이어간다. 영어 Results의 실제 창으로 `Stopped`와 앞의 `1 failed`·`2 passed`를 확인했다. 세 기본·확대 영어 그림을 먼저 얻었으며 전체 119장을 다시 촬영하고 있다. 모니터 머리 메뉴 동작과 양언어 비활성 이유, 조립 시험 네 개, 공통 문서와 병렬 핵심 gate를 검증한다. [영어 Results 사전 촬영](../../../g1/target/uix/fix5-results-en-preview.log)

## fix-5 UIX-B 기다림

UIX의 현재 끝 커밋은 `dc896ddfcd75814b274d0ce87ae77ad6a77a748b`다. 키트 `6e81b9d8`, F19 `5fbf4cb6`, F6 `fe1de017`, F18의 조립 몫 `dc896ddf`까지 커밋했다. 네 담당 크레이트의 `clippy --all-targets --all-features -- -D warnings`가 통과했다. [Clippy 로그](../../../g1/target/uix/fix5-own-clippy.log) · [새 장면 파일 검증](../../../g1/target/uix/fix5-preview-verified.log)

**F18(C4-N9·A4-N8), 조립·원문 뷰 접점.** 조립은 각 마디의 첫 글자와 `…`에 필요한 폭을 현재 글꼴로 재어 확보하고 경로 전문 툴팁을 유지한다. 실제 CSV 조립 시험은 +4에서 `tests`·`action-event.hbt`·`1`·팩 상태가 보이는 영역에 각각 들어가는지 검사한다. 1600 DIP는 통과했다(그림 없음, `fx_ui1b::chrome::the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`). 1400 DIP의 `uc04-csv-table-en-dark-zoom+4.png`에서는 `t…` 뒤 파일 마디가 여전히 가려진다. 조립은 `a…`에 필요한 21.06 DIP에 대해 22 DIP를 주었지만, UIX-B 원문 뷰가 74 DIP 경로·범위 영역의 44%인 32.5 DIP로 전체 파일 경로를 자른다. 두 번째 마디의 실제 표시 폭은 0이다. UIX-B는 도구 줄에서 폴더·파일·범위에 자리를 함께 확보하고, 팩 이름이 먼저 줄어도 상태 낱말은 온전히 두어야 한다. [1400 DIP 장면](../../../g1/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) · [두 폭의 조립 시험](../../../g1/target/uix/fix5-crumb.log)

주도 세션의 UIX-B 완료 통지·병합 후 F13·F16의 뷰 연결과 F18을 포함한 조립을 재검증하고 공통 문서, 119장(기본 96·확대/축소 23) 전체 재촬영, 보통 병렬 핵심 gate, F1~F19 끝 보고를 마친다.


## fix-5 설정 F6와 칩 F12 확인

`fe1de017064648635f98d7e63e0cb5212c5f3134`에서 820×520 DIP 설정 창의 단추 입체감 선택지와 Reset을 한 줄에 놓고, 항목이 넘칠 때 오른쪽 열에 세로 막대를 표시했다. 영어 One Dark +4 그림에서 네 선택지와 Reset, 오른쪽 막대, 고정 바닥 줄을 확인했다. 한국어 +4는 그림 없음. `the_depth_choices_and_reset_share_one_row_at_default_and_plus_four`가 영·한 UI 14·18을, `wheel_and_scrollbar_reveal_the_last_setting_above_the_fixed_footer`가 휠과 막대로 마지막 항목까지 이동하는 동작을 확인한다. 설정 시험 96개 통과. [설정 +4](../../../g1/target/uix/shots/uc13-settings-en-dark-zoom+4.png) · [시험](../../../g1/target/uix/fix5-settings.log)

F12는 `uc07-debug-en-dark.png`와 `uc07-debug-en-light.png`에서 실행 상태 칩 네 변을 각각 확인했다. 실제 테는 `#DEC184`·`#A48819`, 안쪽은 인접 패널과 같은 `#2F343E`·`#EBEBEC`다. [One Dark](../../../g1/target/uix/shots/uc07-debug-en-dark.png) · [One Light](../../../g1/target/uix/shots/uc07-debug-en-light.png) · [화소 측정](../../../g1/target/uix/fix5-chip-pixels.log)


## fix-5 확대 장면 F19

`5fbf4cb68a7a2bf74b8525fac76897590ddf1ab0`에서 기본 96장과 확대·축소 23장의 파일 이름이 모두 고유한지 시험했다. 추가한 영어 One Dark +4 세 장을 그려 보았다. CSV 거부표, 검토의 삭제·추가 줄, Problems의 진단을 각각 확인했다. [CSV 거부표](../../../g1/target/uix/shots/uc04-csv-refused-en-dark-zoom+4.png) · [검토](../../../g1/target/uix/shots/uc11-review-en-dark-zoom+4.png) · [Problems](../../../g1/target/uix/shots/uc04-problems-en-dark-zoom+4.png) · [촬영 행렬 시험](../../../g1/target/uix/fix5-scenes.log)


## fix-5 키트 인계 · J57·J63

`6e81b9d86bb0a2c83d74f6bfdf3ec8487badb2a8`에서 키트·셸 시험 702개가 통과했다. [시험 로그](../../../g1/target/uix/fix5-kit.log) · [키트 표 계약](../../../g1/docs/interfaces/hbs_ui.md#4617-표-table)

- **F1·F2·F16 스크롤.** `.with_min_width_rem(width)`에 표의 고정 열 너비 합과 가변 열에 남길 너비를 UI rem으로 준다. 머리와 가상 행이 가로로 함께 움직이고, 넘치는 축에만 막대가 생긴다. 일반 Run 열·Inspect·모니터 영역에서는 뷰에 `ScrollHandle`과 `Scrollbar::new(ScrollAxis::Vertical, handle.clone())`를 보관한다. 제자리의 `.relative()` 부모에 `.track_scroll(&handle)`이 달린 스크롤 요소를 먼저, `bar.element(style)`을 바로 뒤에 둔다. 가로는 `ScrollAxis::Horizontal`을 쓴다. 막대는 뷰포트 안쪽 가장자리에서 실제 핸들을 조작한다.
- **F12 칩.** `.chip()`과 트리의 상태 칩은 글과 같은 상태색으로 1 DIP 테를 그린다. 경고 테는 One Dark `#DEC184`, One Light `#A48819`다.
- **F13 항목 간격.** `UiMetrics::status_item_gap()`은 상태 항목의 내용 끝에서 다음 내용 시작까지의 거리(기본 18 DIP)다. 팩과 진단 수 사이에서 기존 flex gap이 있으면 그만큼 뺀 나머지만 margin으로 준다. `status_group_gap()`은 무리 구분선에 쓴다.
- **F18 분담.** 조립은 폴더·파일 각 마디의 첫 글자와 말줄임표 폭을 보장한다. 원문 뷰가 조립 경로에 씌우는 폭 상한(`hbs_view_source/src/view.rs`의 `0.44`)도 UIX-B 쪽에서 조정해야 두 마디와 범위 제목·팩 상태가 함께 보인다. 통합 때 +4 CSV 장면과 1400·1600 DIP 조립 시험으로 대조한다.


## fix-4 마무리 완료

`pkg/UIX`의 최종 커밋은 `2b5598044cad873cd655dfe16ba5e1259a152e34`다. 주도 세션이 합친 UIX-B `45da6acf`의 조립 시험 아홉 건, 키트 차이 세 곳, 두 꾸러미의 공통 문서를 마쳤다. 최종 커밋의 보통 병렬 핵심 gate에서 시험 2,760개가 통과했고 실패·무시·필터 제외는 모두 0개다. [gate 로그](../../../g1/target/uix/fix4-integrated-core.log)

기본 96장과 확대·축소 20장을 다시 찍고 설명서 후보 아홉 장을 원본과 픽셀 단위로 확인했다. [갤러리](../../../g1/target/uix/shots/index.html) · [74행 대조와 최종 보고](report.md)

J47의 CSV 변환기 거부 사유는 판정대로 주도 세션의 후속이다.


## 대화 변경 요약 정렬

`8ae5fe334f6325768ef46d25b695dcb8287f91eb`에서 A3-N11·B49의 변경 요약 글을 바로 아래 입력 테두리와 맞췄다. 실제 글자 위치가 1 DIP 이내인지, Enter로 검토를 여는지 확인했다. [표적 시험](../../../g1/target/uix/fix4-composer-check.log)


## fix-4 키트 마무리

`041147207924c1018237abb142fcf8842f4035d0`에 대화 입력 바탕, Steps Rows 사이의 구분선, 기본 25 DIP 다이어그램 사슬을 반영했다. 다이어그램은 그리는 높이와 키보드 페이지 계산에 같은 값을 쓰며 UI 12·내용 24에서도 글과 선이 들어간다. 키트·다이어그램 시험 478개 통과. [시험 로그](../../../g1/target/uix/fix4-joined-kit.log)


## fix-4 조립 시험

`d96f7114ce28b5cd67db6b68484b9d7b175b384c`에 J50·J53의 조립 시험 아홉 건을 반영했다. 두 DUT의 완료 수와 각 프로필 이름·상태의 같은 행 배치를 확인했다. 첫 병렬 조립 검사에서 별도 실행 종료가 관찰된 사람 응답·모니터 시험 둘은 원래 단언으로 재실행해 통과했다. [조립 시험](../../../g1/target/uix/fix4-joined-assembly.log) · [두 시험 재검증](../../../g1/target/uix/fix4-clock-check.log)


## fix-4 통합 마무리 진행

주도 세션이 UIX-B의 `45da6acf`를 `30aabc76`으로 병합했다. J50·J53 조립 시험 아홉 건과 A3-N11·C25·C31 키트 변경을 통합하고 있다. 비교표의 고칠 줄은 A 14개, B 14개, C 33개, D 13개다. 재촬영 116장과 병렬 핵심 gate 결과는 완료 뒤 끝 보고에 적는다.


## UIX-B 추가 인계 · 키트 트리

커밋 `b778af9fc52f29c0ba32cb8d2028217e5041ba1c`에 네 가지 자리를 함께 넣었다. 주도 세션이 UIX-B에 인계한다. [트리 계약 46.18](../../../g1/docs/interfaces/hbs_ui.md#4618-트리-tree)

1. **단계 Rows (J48).** 명령 요약 원문은 `TreeRow.label`에 두고 `TreeSource::row_label_style(index)`에서 `TreeLabelStyle::Code(spans.clone())`을 돌려준다. `spans`는 이름 안의 UTF-8 바이트 범위 순서로 만든 `Arc<[editor::TokenSpan]>`이다. 줄 위치는 `row.detail`에 넣고 `row_style(index).detail`을 `TreeDetailStyle::Trailing`으로 두면 오른쪽에 작은 흐린 글로 정렬된다. 구역 없는 목록에 코드와 일반 행이 섞이면 `has_variable_row_heights()`에서 `true`를 돌려준다.
2. **Problems 상태 아이콘 (D3-N6).** 이름을 맞출 같은 깊이의 모든 행에서 `reserve_icon_space(index)`가 `true`를 돌려주게 한다. 상태 아이콘이 있는 행은 `row.icon = Some(icon)`, 없는 행은 `None`을 준다. 두 행 모두 아이콘 한 칸을 차지한다.
3. **탐색기·벤치 설명 머리 (B12, B3-N4).** `row_label_style(index)`에서 `TreeLabelStyle::Description`을 돌려주고 번역된 한 줄을 `row.label`에 넣는다. 탐색기 설명은 `icon: None`을 쓴다. 벤치 출처는 `icon: Some(Icon::Info)`와 `row_tooltip(index)`에 출처 전문을 주면 이름 뒤 정보 아이콘에서 읽을 수 있다.
4. **결과 근거 (D13).** 근거 이름과 실제 값을 한 행에 두면 `TreeLabelStyle::MutedPrefix { bytes: prefix.len() }`을 쓴다. `prefix`는 현재 언어로 표시할 앞말(`evidence`, `근거`)이다. 뒤따르는 값은 본문색을 유지한다. 이름 전체를 흐리게 하려면 `TreeLabelStyle::Muted`를 주고, 기록 시각은 `row.detail`과 `Trailing`으로 오른쪽에 둔다.

키트와 관련 뷰 다섯의 시험 666개 및 같은 여섯 크레이트의 전체 대상 Clippy를 통과했다. **UIX-B 기다림.** [시험 로그](../../../g1/target/uix/fix4-tree-handoff-final.log) · [Clippy 로그](../../../g1/target/uix/fix4-tree-handoff-clippy.log)


## 세 번째 소유자 리뷰 · UIX-B 기다림

- UIX 자체 수정과 공통 문서 반영을 마쳤다. `pkg/UIX` HEAD `e7c88eec32b3a11b7d2cc2be3e8e21063af326ea`, 작업 트리가 깨끗하다. 키트 인계 `95fe5e16`, 확대 장면 `b43b7c09`, 설정·재생 위치 `fc6afb57`, CSV 조립 회귀 시험 `13d55d67`·`8b0f9f77`, 공통 문서 `e7c88eec`.
- [자체 핵심 gate 원문](../../../g1/target/uix/fix4-own-core.log). 보통 병렬 실행에서 범위·서식·링크·계층·정책·의존성·Clippy를 통과했다. 시험 결과 합계는 통과 2,743, 실패 1, 무시 0이다. 실패는 `fx_ui1b::chrome::the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`다. J53/C2-N2의 실제 CSV와 DUT, 영어 UI 18/내용 19, 1400×860에서 팩 상태 글의 오른쪽이 x=751.2이고 남은 내용 칸은 x=734.5에서 끝난다. [17 DIP 잘림을 보여 주는 실제 도구 줄](../../../g1/target/uix/fix4-preview-toolbar.png). UIX-B의 원문 뷰가 고정 상태를 우선 배치하는 변경을 받은 뒤 이 단언을 그대로 재검증한다.
- [최종 자체 촬영 로그](../../../g1/target/uix/fix4-preview.log)와 [12장 검증](../../../g1/target/uix/fix4-preview-verified.log). [설정 바닥의 실제 보조 글](../../../g1/target/uix/fix4-preview-settings-footer.png)과 116개 행렬을 확인했다. 환영 본문과 모델에는 이 판정에 필요한 별도 변경이 없었다. 환영 때 보이는 Project의 빈 안내는 Explorer가 공통 키트 여백을 적용할 부분이다. J47은 지정된 주도 세션 후속이다.
- **UIX-B 기다림.** 이번 회차 완료 통지가 오면 뷰 변경을 합치고 보고의 문서 몫·회차별 남은 조립 단언을 대조한다. 이어서 116장 전체와 설명서 그림을 다시 만들고, 핵심 gate와 A3~D3 행별 최종 보고를 마친다.


## 설정과 조립

- `fc6afb578e172782eca4ad61b4d86ae06cf5cf0a`. A3-N4 설정 바닥의 벤치 상태는 보조 크기·흐린 글이다. A3-N7 메뉴·문서 탭 여백과 영어·한국어 글꼴을 창에서 측정하는 시험을 통과했다. J50 계획 표지는 `Plan · line 9` / `계획 · 9줄`로 원문·단계·다이어그램에 전달된다.
- `13d55d676aa8ead9c31d5015c1e95efc61416ce0`. C2-N2의 좁은 폭을 실제 CSV 조립 시험으로 검사한다. [병합 전 시험](../../../g1/target/uix/fix4-own-tests.log)에서 새 C2-N2 한 건이 실패했다. 그 밖의 hbstudio 조립 시험 378개와 설정 뷰·키트 시험은 통과했다. 완성된 행에 맞춰 [실행 패널 계획 표지 시험](../../../g1/crates/hbstudio/tests/fx_replay/mod.rs)의 독립 `frame.position` 단언 3개도 통합 때 대조한다.


## J53 · 확대 장면

- `b43b7c091ad482cc27b23b17db15f06c47886419`. 기존 96+8과 영문 One Dark +4 12장을 합친 [116개 촬영 조합 검증](../../../g1/target/uix/fix4-preview-matrix.log). 설정은 독립 창의 실제 프레임에서 UI 18·내용 19와 820×520을 확인하고 저장한다.
- UIX-B 병합 전 [새 12장 촬영](../../../g1/target/uix/fix4-preview.log), [픽셀 파일 검증](../../../g1/target/uix/fix4-preview-verified.log). [확대 CSV의 도구 줄](../../../g1/target/uix/fix4-preview-toolbar.png)에서 `Product location (unverified)`의 오른쪽이 잘리는 C2-N2를 재현했다. 소스 뷰의 폭 우선순위를 통합한 뒤 같은 회귀 시험과 실제 그림으로 다시 확인한다. 전체 116장 재촬영은 UIX-B 통합 단계다.


## 세 번째 소유자 리뷰 · 공통 키트·셸 인계

- 가지 `pkg/UIX`, 커밋 `95fe5e16634567f087218ab2a91949938e205ec3`. UIX-B가 이 커밋을 받으면 뷰에서 아래 계약을 쓸 수 있다. 사용법은 [키트 계약](../../../g1/docs/interfaces/hbs_ui.md), [고정 어휘와 아이콘](../../../g1/docs/spec/ux.md)에 있다.
- J45 · A3-N2/B3-N6. 원문 뷰의 심각도 `Unresolved`를 `editor::MarkStyle::Unresolved`로 연결한다. `Mark.label`에는 번역된 심각도, `Mark.message`에는 계획 원문을 준다. 키트가 아이콘에 툴팁을 달고 원문을 한 번 표시한다. Command는 `DiagnosticKind::Unresolved.icon()`과 같은 색을 쓴다.
- B15/B3-N2·N3·N5. 빈 안내와 폴더 필터만 `style.panel_inset().child(...)`로 감싼다. 트리 목록은 패널 폭을 쓰고, 보통 행의 이름·메모 간격과 첫 구역의 윗선은 키트가 처리한다. 별도 폴더 뿌리(B2-N1)의 들여쓰기는 Tree 0단계와 맞춘다.
- C13/J51. 데이터 표는 `with_header_style(TableHeaderStyle::Data).with_right_aligned_header(0)`으로 머리·본문의 선과 수치 열을 맞춘다. 실행·모니터 머리는 `StatusLabel::chip()`, 트리 판정은 `TreeDetailStyle::Status`를 쓰면 패널 바탕이 보인다. Kind·Target·Record 값에는 일반 글을 쓴다.
- C29/C33. `LeadHatch::Axis.paint(bounds, style, window)`에 실제 원점까지의 눈금 머리 칸을, `LeadHatch::Window.paint(...)`에는 창 앞 구간을 준다. 기본 11 DIP 높이의 창 빗금은 `lane_track`에도 적용된다. 접기·펴기에는 순서대로 기존 `Icon::StepOut`, `Icon::StepInto`를 쓸 수 있다.
- J53/J55 · C2-N2/C3-N4. 소스 도구 줄의 팩에는 `Icon::Pack`을 쓰고 기존 상태 색조와 툴팁을 보존한다. 진단 수와 팩 사이의 전체 간격은 `metrics.status_group_gap()`이다. 셸 도구 줄에서 보기 선택·실행 단추는 폭을 유지하고 내용 칸은 남는 폭을 쓴다. 뷰는 빵부스러기의 36% 하한을 없애고 팩 이름·경로부터 줄인다. 조립 시험은 실제 고정 상태 글까지 측정한다.
- A3-N7. 메뉴 머리와 문서 탭의 가로 여백을 맞췄다. [키트·셸 시험](../../../g1/target/uix/fix4-kit-final.log).
- J47의 CSV 명령 대응 거부 사유는 주도 세션 후속이다. 변환기 `hbs_plan`은 이 회차의 범위 밖이다.


## 다시 대조 3 · 통합 완료

- 완료 커밋 `46e83e37e9c72f2f3189217c231cd361ceb7d9a6` (`pkg/UIX`). 작업 트리가 깨끗하다. 자체 수정 `7e2a3009` 뒤 UIX-B `4fecef7417dc5f66b321f13afeebf004ba2c18d3`을 `--no-ff` 병합 `a4b69137730deab6de4cef18a00ae17328e60393`으로 합쳤다.
- [보통 병렬 핵심 gate](../../../g1/target/uix/fix3-integrated-core.log) PASS. 2,746개 통과, 실패·무시 0개. UIX-B 인계 시험 9개, 기본·확대 Run 배치, D37 진단 위치, 한·영 비활성 이유와 독립 조작 응답 시험을 포함한다.
- 24장면의 두 언어·두 테마 96장과 원문·벤치 +4/−2 8장을 재촬영했다. [104장 갤러리](../../../g1/target/uix/shots/index.html) · [PNG 검증](../../../g1/target/uix/fix3-integrated-verified.log) · [설명서 후보 9장의 픽셀 대조](../../../g1/target/uix/fix3-integrated-manual.log)
- 두 꾸러미의 문서를 정리하고 A 21·B 33·C 37·D 31행 각각의 담당과 근거, J31~J44의 처리 결과를 [최종 보고](report.md)에 적었다.

## 병합 전 UIX 자체 수정 기록

- UIX 자체 수정 끝. 가지 `pkg/UIX`, 마지막 커밋 `7e2a3009b006876c504e1a750112bad6beaa350e`, 작업 트리 깨끗함. 키트·셸 `71723242` → 설정·환영·탭·메뉴 `a4152724` → 대화 발화자 모델 `89ac280d` → 조립·장면·공통 문서 `7e2a3009`.
- 이 커밋의 **보통 병렬 핵심 gate PASS**, 2,742개 통과, 실패 0, 무시 0. 작성 시험은 키보드로 항목 검색·선택, 저장 바이트와 실제 실행 기록 대조를 유지한다. 감독 한도 65초에서 한·영 두 시험 18.97초. [핵심 gate 원문](../../../g1/target/uix/fix3-own-final-core.log) · [작성 시험](../../../g1/target/uix/fix3-author-improved.log)
- A9·A11·A15·A46·A2-N1/2/5/6/8/9/10/11·C1·C2-N1/3/10, J31~J35·J38~J44의 UIX 몫을 구현했다. …와 도구가 같은 패널 안에서 동작하는지 실제 한영 글꼴·두 배율로 확인했다. 설정 설명은 최종 한국어 기본 창 820×520에서 한 줄에 들어간다. [최종 설정 그림](../../../g1/target/uix/shots/uc13-settings-ko-dark.png) · [확대 원문](../../../g1/target/uix/shots/uc04-source-en-dark-zoom+4.png)
- **UIX-B 기다림.** 완료 통지를 받으면 뷰 변경을 합쳐 아래 바인딩과 뷰별 단어 줄바꿈·진단 수·DUT 폼의 두 번째 줄까지 확인한다. 그때 두 꾸러미 문서와 화면별 대조표 122행(A 21, B 33, C 37, D 31), 기본 96장과 확대·축소 8장, 통합 핵심 gate 및 끝 보고를 마무리한다.

### 키트와 셸 사용법 및 단계별 검증

- 첫 커밋 `71723242f204dd95d28ed829bdaf828324b87887` (pkg/UIX). 다음 단계는 위 커밋 목록에 이어진다.
- J31. 견본의 14 DIP 기준 치수는 `style.metrics.scaled_px(value)`로 환산한다. 1 DIP 경계선만 그대로 둔다. 구역 행과 표는 키트의 치수를 사용한다. 트리 구역 머리는 가시 범위에서 별도의 높이와 구역 간격을 갖는다.
- J32/J34/J35. `hbs_ui::icons::DiagnosticKind::{Error, Warning, Unresolved, Hint}`의 icon/color/shows_zero를 양쪽에서 사용한다. 알려진 오류·경고는 0도 표시하고 풀리지 않음·정보는 양수만 표시한다. 꺾쇠는 `style.breadcrumb_separator()`로 그린다. 이름 다음에 상태가 오면 `StatusLabel::with_context(id, name, full_text)`를 쓴다. 기본 StatusLabel은 본문 맨 글, 상태 표시줄은 `.status_bar()`, 실행 머리는 `.chip()`이다.
- J40/J41/J43/J44. 대화상자 기본 ×의 Esc는 툴팁에 있다. 선택 네모는 `style.checkbox_mark(...)`, 단축키가 오른쪽에 놓인 전폭 단추는 `Button::full_width_with_shortcut(...)`를 쓴다. 글이 있는 메뉴 트리거는 끝에 꺾쇠가 붙는다. 패널 탭은 `style.panel_tabs()` 및 `ButtonKind::PanelTab`. Inspect와 모니터 표는 `TableHeaderStyle::Readings`, 자료 표는 `Data`; 숫자 열 머리는 `.with_right_aligned_header(index)`. 실행·재생의 들어가기/나오기는 `Icon::StepInto`, `Icon::StepOut`.
- DUT·벤치 문서에서 `DocumentTab::editor_toolbar(content, None)`은 실행 단추 없이 경로와 하위 보기 고르기를 한 줄에 둔다. 조립이 이 자리를 연결한다. UIX-B는 원문/CSV의 현재 범위와 뷰별 행을 연결한다.

- 조립이 경로를 마디별로 그린다. `SourceToolbar`는 현재 테스트·step이 있을 때 경로 부모에 `Token::TextMuted`를 주면 된다(파일 이름이 상속한다). 마지막 현재 항목은 본문색, 구분자는 `style.breadcrumb_separator()`이다. 새 소스/폼 줄을 쓰는 DUT·벤치 폼은 자체 두 번째 제목·조작 줄과 겹치지 않도록 뷰가 배치한다.
- J33 장치 이름·드라이버는 `BenchDeclaration.devices`, 역할은 `wiring/dut_wiring`, 실제 선언 타입은 `RegistryReady::bench_drivers()`의 드라이버별 `implements`다. UIX-B의 BenchPanel 레지스트리 바인딩을 최종 조립에서 연결한다. J34의 파일 종류 이유는 `hbs_workspace/src/analysis.rs`의 영문 원천도 반영한다.
- J38은 모델이 ACP 발화의 말머리에 승인한 시점의 이름을 담는다. 뷰는 `row.caption`을 사용한다. D24의 정상 다중 프로필 시뮬레이션은 `RunsSnapshot.series`를 쓴다. UC07은 디버그 계약상 파일 하나와 프로필 하나다(`Launch::confirm`, `hbs_view_run.md` 실행 설정). 그 장면에 둘째 프로필이나 1 / 2를 넣을 수 없다. 두 프로필의 정상 실행은 별도 조립 시험에서 검증한다.

- 설정·환영과 탭·메뉴 후속 커밋 `a4152724d3d1d975ad111cf8b5e1465110a20cd8`. 설정·환영 치수는 UI 12·14·18·24에서 검사한다. J39 표·검색·상태 설명을 같은 표시 이름으로 고쳤다. 메뉴를 포인터로 열면 첫 비활성 행의 이유부터 보이고, 키보드는 활성 행을 드러낸다. 저장된 문서 탭에서 ×까지 빈 폭을 줄였으며 오른끝 클릭과 저장 안 됨 점은 유지한다.
- 원문·벤치 × 영어·한국어 × 확대·축소 8장을 각각 1400×860으로 중간 촬영했다. 18/19, 12/13은 저장된 설정과 그린 프레임에서 확인했다. 이 중간 촬영에서 확대 머리 영역 넘침을 찾아 아래에서 고쳤다.

- J38 모델 커밋 `89ac280d59cc955bacb8da2d0cfaec3a37e238a2`. 실제 턴에서 넘어온 제공자 이름을 응답 발행 때 저장한다. 두 언어의 사람 말머리는 `You` / `나`이고, 제공자 모름·생각·권한·도구 사건을 각각 시험한다.
- 확대 머리를 수정한 뒤 중간 그림 22장(원문·벤치의 확대/축소 8장 포함)을 다시 찍었다. [촬영 로그](../../../g1/target/uix/fix3-visual-check.log). 하단 머리와 …가 오른쪽 영역 경계에 맞고, 12·18의 실제 경계, 상태 전체 폭, 양끝 스크롤, 메뉴 클릭 [회귀 시험](../../../g1/target/uix/fix3-zoom-header2.log)이 통과했다. [DUT·한영 헤더·실제 복수 프로필 조립 시험](../../../g1/target/uix/fix3-app-cases.log)도 통과했다.

## 소유자 리뷰 마무리 완료

- UIX-B 끝 `9e61006e`를 `891d6d09`에서 합쳤다. 최종 커밋 `f3ccf398e38606d93f81f42dda9feaa55ab43d5d`, 가지 `pkg/UIX`, 작업 트리 깨끗함.
- 보통 병렬 핵심 gate PASS. 시험 2,725개 통과, 실패·무시 0개. UIX-B 조립 시험 24개의 개별 통과와 비교표 189행의 근거를 확인했다.
- 최종 촬영 24장면 × 두 언어 × 두 테마, 96장. 설명서 후보 9장은 원본 픽셀과 일치한다. [끝 보고](report.md) · [갤러리](../../../g1/target/uix/shots/index.html) · [핵심 gate 원문](../../../g1/target/uix/join-final-core.log)

## 소유자 리뷰 마무리 진행

- 공용 수기 헤더 `7f37a65b`에서 기록 3개의 원래 사건 바이트를 보존했다. 마지막 촬영 96장(209.6초), 원본 크기·검사합·갤러리 링크 및 설명서 후보 9장 픽셀 대조를 통과했다. 보통 병렬 핵심 gate 실행 중.
- 출처와 턴 `553324d1`, 셸·조립 `1d72856a`, UIX-B가 보고한 조립 시험 24개 `17660bc4`, 이력의 실제 판정 `69c8a6b0`를 반영했다. 24개는 통합 시험에서 모두 통과했다.
- `1e108465`에서 기본 폭의 편집기 범위·진단 수·Project와 대화 머리·추세가 온전히 보이는지 실물로 확인했다. `bddf1754`에서 결과 열 330 DIP, 실제 기록 셋의 선택·근거와 준비 검사를 적용했다. 공통 문서와 최종 촬영·병렬 gate 검증 중.
- UIX와 UIX-B 끝 커밋을 `891d6d09`에서 no-ff로 합쳤다. 작업공간 계약의 두 절을 모두 보존했다. 병합 직후 조립 시험 354개 통과, 보고된 24개 중 20개 실패를 재현했다. 머리 도구·문맥, 기록 판정과 제안 턴을 연결하고 최종 장면과 gate를 검증 중이다.

## 소유자 리뷰 · UIX-B 기다림

- `pkg/UIX`의 UIX 단독 작업을 마쳤다. 현재 커밋 `048ba4adc1e206e3c0b82d08cce28a488d61c1d1`. 작업 트리는 깨끗하다.
- 커밋 순서: `67c0e5c5` 키트·셸 공용 자리, `7e63f7ec` 확대의 설정 파일 저장, `7f44e5ad` 독립 설정 창, `76fbf546` 확대·벤치 메뉴와 키, `d2e53c86` 환영·머리·상태 표시줄, `9a84ae04` 24개 장면 및 fixture, `048ba4ad` 설명서·요구·설계·조립 계약. 새 자리 사용법은 바로 아래 두 인계 절과 `docs/interfaces/hbs_ui.md`, `hbs_shell.md`에 있다.
- 6개 크레이트의 전체 기능 시험 1,570 PASS(실패·무시 0), 같은 대상의 모든 타깃 Clippy `-D warnings` PASS. 기본 병렬 시험 원문은 [owner-app5.log](../../../g1/target/uix/owner-app5.log), [Clippy](../../../g1/target/uix/owner-clippy2.log)다.
- 최종 단독 빌드에서 영어·어두운 테마 장면 11개를 61.1초에 촬영했다. Folders의 펼친 파일, Outline의 테스트, Problems의 실제 진단 위치, 정지한 실행·모니터, 대화의 대상 파일과 권한 요청을 확인했다. 이전 한영 촬영에서 주 창 1400×860, 독립 설정 창 820×520을 실측했다. [11개 촬영 원문](../../../g1/target/uix/owner-preview3.log) · [장면 6개 대조 그림](../../../g1/target/uix/owner-scenes-review.png) · [설정](../../../g1/target/uix/shots/uc13-settings-ko-dark.png)
- 주도 세션이 이번 UIX-B 병합을 알리면 뷰가 제공하는 머리 부제·도구·더 보기와 편집기 내용을 조립한다. 탐색기 시각 들여쓰기, 상세 이름 열, 연결 전 선언 장치와 모니터 표를 대조한 뒤 UIX-B 문서 몫, 장면 24개×2언어×2테마, 보통의 병렬 핵심 gate와 표 줄별 최종 보고를 마친다.

## 소유자 리뷰 진행 · 후속 키트 자리

- `d2e53c86`에서 패널 제목·환영 구역 머리의 한국어/영어 자간, 열린 폴더를 따르는 부제, 상태 표시줄 오른쪽 정렬을 확인했다.
- `docs/interfaces/hbs_ui.md`의 「치수와 글자」. `TruncatedLabel::heading()`은 semibold·보조 크기·0.06em 자간을 쓴다. `TreeSource::visual_depth(index, depth)`로 실제 부모·키 탐색을 유지하고 보이는 들여쓰기만 바꿀 수 있다. 탐색기 Tests 구역의 파일·테스트에는 `depth.saturating_sub(1)`을 쓴다. `UiStyle::section_row_with_label_width(label, value, px(90.))`는 CSV 상세의 이름 열이며 슬롯 상세는 64 DIP, 기본 행은 130 DIP다. 좁은 창의 45% 한도는 같다.

## 소유자 리뷰 진행 · 설정 창과 앱 명령

- `7f44e5ad` 설정 독립 창. 영어·한국어 장면에서 viewport 820×520 DIP와 바닥의 실제 벤치 상태를 확인했다.
- `76fbf546` 주 창과 설정 창에서 확대 키를 연결했다. View 메뉴·팔레트도 같은 동작을 쓰며, 벤치 페이지와 장비 기록부 다시 읽기는 현재 선택·저장소 상태를 사용한다. 세 확대 조립 시험과 두 벤치 동작 시험이 통과했다.

## 소유자 리뷰 진행 · 설정 7·8 확대 저장

- `7e63f7ece88bc560e0a951aa66de8ec0cba5a017`에서 두 글꼴을 한 번에 저장한다. 두 키 가운데 하나라도 한계에 닿거나 파일을 고칠 수 없으면 이유를 돌려준다. 원래 크기로 돌아가면 두 키를 지운다. 주석과 줄 끝 보존, 파일 충돌, 다시 열었을 때의 두 값까지 설정 쓰기 시험 15개가 통과했다.

## 소유자 리뷰 진행 · 키트와 셸 인계

- 첫 커밋 `67c0e5c5133f08c7e9fc1dac041a37641f49b83e` (pkg/UIX). UIX-B가 쓸 공용 자리가 준비됐다.
- `docs/interfaces/hbs_shell.md`의 「소유자 리뷰의 패널 머리와 편집기 도구 줄」. 조립에서 `Panel::header`에 `PanelHeader::default().subtitle(view).tools(view).more(…)`를 준다. 부제와 도구는 지속되는 GPUI 뷰이며 More 항목은 메뉴를 열 때 상태를 조회한다. 셸이 마지막에 Close panel을 붙인다. 문서는 `DocumentTab::editor_toolbar(view, RUN_START)`를 사용한다. UIX-B는 각 뷰의 내용과 동작을 제공하고, 두 가지가 합쳐지면 조립에서 연결한다.
- `docs/interfaces/hbs_ui.md`의 「치수와 글자」. 트리는 `TreeSource::row_style`로 구역 머리와 오른쪽 개수·상태를, `row_icon_color`와 `row_tooltip`으로 아이콘 색과 전체 글을 준다. 본문은 기본, 보조 글은 `TruncatedLabel::secondary()`, 코드는 `code()`다. 선택 행·카드에는 `UiStyle::selected_row_color()`와 1 DIP 포커스 테를 쓴다.
- 같은 문서 「소유자 리뷰의 상태 표시와 동작 아이콘」과 「메뉴·대화」. `Button::icon_only(…).disabled_reason(Some(reason))`은 꺼진 동작을 막고 이유를 툴팁에 보인다. `DialogFrame::new(style, title, body, on_cancel).status(text).left(element).right(element)`는 ×·Esc, 막, 바닥 동작을 제공한다. 메뉴·팔레트의 이유는 오른쪽 키 칸에 보인다.
- Lucide 오류 아이콘 원본은 `circle-x.svg`, 벤치는 `monitor.svg`다. UIX-B의 옛 SVG 이름을 검사하는 시험은 이 이름을 사용한다. CSV 선택 행의 도색 시험은 `selected_row_color()`를 기준으로 한다.

## 마무리 완료

- 가지 `pkg/UIX` · 최종 커밋 `52a9d8d97aa32e276c4053d05d73f15c37ec43a6` · 기본 병렬 핵심 gate **PASS**. 시험 2,572개 통과, 실패 0개, 무시 0개. [최종 보고](report.md) · [gate 원문](../../../g1/target/uix/finish-core.log)
- `db588f80` 조립 시험을 새 실행 설정·탐색기·다이어그램에 맞췄다. UIX-B 보고의 22개 중 19개를 병합 직후 재현했고, 최종 조립 시험 369개에서 22개 모두 통과했다.
- `ca560db1` CSV 슬롯 배경이 여백을 포함한 행 전체에 그려진다. 두 테마에서 포인터·선택 우선순위와 5만 행의 가상화를 검증했다.
- `042ac766` 원문·CSV의 실제 앱 장면을 확인하고, 편집기 글꼴 시험의 fixture 의존을 테스트 폴더 안에 뒀다. 19개 장면을 두 언어 × 두 테마로 149.9초에 다시 찍었다. PNG 76개와 설명서 후보 9개의 원본 픽셀을 확인했다. [전체 갤러리](../../../g1/target/uix/shots/index.html) · [후보 목록](report.md#7-공통-문서와-설명서-사진)
- `52a9d8d9`에 UIX-B의 문서 몫을 반영했다. 변환기 공유(review-2 F10)는 주도 세션 판정에 따라 후속이다. 소유자의 실물 검토와 사진 채택을 위해 자료를 남겼다.

## 1차 수정 인계 기록 (76e03ae0)

- UIX 수정 커밋 `76e03ae021900b9de525d47d86c72eb4df6f892e` (가지 `pkg/UIX`, 검토한 커밋 `82a541f18705ed173c94da54e8363be642b70226`).
- **G1.** 감독 시험이 작업 카드나 채널 상태를 본 다음 같은 GPUI 시험 스레드에서 파이프 응답을 기다렸다. 응답을 보내는 작업이 아직 GPUI 실행기에 있으면 양쪽이 서로를 기다렸다. 파이프 읽기를 별도 스레드로 옮겨 응답·오류가 도착하면 시험을 깨운다. 모의 엔진을 쓰는 시험에는 실제로 실행할 프로그램만 복사한다. 수정 전 기본 병렬 실행에서 4건이 90초를 넘겼다. 수정 후 같은 병렬도로 조립 시험 369개가 두 번 모두 통과했다(81.14초, 80.15초). 인수에서 실패한 세 건과 파이프 대기 중 GPUI가 응답을 보낼 수 있는지 보는 새 시험을 포함한다. 시험별 기한은 그대로다. [수정 전](../../../g1/target/uix/fix-assembly.log) · [조립 시험](../../../g1/target/uix/fix-g1-after.log) · [다섯 크레이트 시험](../../../g1/target/uix/fix-verified.log)
- **V1·V2.** Command 원문 상자가 두 번째 줄의 밑줄과 내림획까지 그린다. 가운데 탭은 제목과 표시에 맞춰 폭을 정하고, 활성 파일의 닫기 표시와 수정한 탭의 점을 제목 뒤에 놓는다. 원문과 단계 장면을 한국어·영어 × 밝게·어둡게로 8장 찍었다. 원문 상자의 밑줄과 두 장면의 파일 닫기 표시를 실물에서 확인했고, 저장 안 된 점은 시험에서 확인했다. [원문 네 가지](../../../g1/target/uix/fix-source-detail.png) · [탭 여덟 가지](../../../g1/target/uix/fix-shots/center-tabs.png)
- **검토 1 F1·F4·F5·F10·F13.** 벤치 패널 메뉴는 열 때 명령의 가용 여부와 이유를 다시 읽는다. 메뉴 묶음 구분선과 머리 사이 포인터 이동을 구현했다. 일곱 메뉴 74행의 명령 연결은 독립 기댓값으로, 두 언어의 글과 단축키는 실제 글자 폭으로 검증했다. 공간이 부족한 패널은 상태 아이콘의 선택이 풀리고 이유가 상태줄에 보인다. J6에 따라 꺼진 이유는 이름 뒤에 둔다. 이 위치는 견본과 다르다.
- **검토 1 F2·F3·F7·F8·F9·F16.** 네 가지 버튼 깊이, 눌림, 키보드 포커스와 상태줄 버튼을 견본에 맞췄다. UI 기준 14에서 제목·본문·보조는 각각 1·0.875·0.78rem, 내용 글꼴 기본은 15다. Windows 글꼴로 실제 편집기와 UI 키트의 그리기를 확인했다. 패널 아이콘 여덟 개를 Lucide 0.577.0의 원본 SVG로 교체했고 전체 28개의 파일과 고정 지문을 대조했다.
- **검토 1 F6·F11·F12·F14·F15·F17.** 잘못된 설정을 읽기 전에 기본과 다른 값을 실제로 적용해 갱신을 검증한다. 환영 행은 키트의 공통 행을 쓰고, 글꼴 크기 행은 Tab으로 `− → 숫자 → + → 기본값으로` 순서로 이동한다. 쓰지 않는 API와 설정 경로의 `unreachable!`를 정리했다. 장면 창이 쓰는 Windows 기능과 개발 의존을 문서화했다. 배치 전체 복원과 파일 메뉴의 개별 가용성 단언을 복구했고, 시험별 변경 이유를 정리했다. [시험 대조표](../../../g1/target/uix/fix-test-changes.md)
- **검토 4 F1~F9 및 검토 2·3 공통 문서.** 오른쪽 영역에서 명령·대화가 한 자리를 쓰는 규칙, 읽기 전용 CSV와 표 편집 제외의 구분, 설정·글꼴·아이콘, 내보내기 명칭을 설계·계약·설명서에 반영했다. 촘촘한 행의 `모름(이유)`와 영어 범례 `Unknown length`도 화면 기준에 명시했다. 설명서의 일곱 메뉴 74행과 팔레트 98행을 대조했다.
- **확인.** 다섯 크레이트 전체 기능 시험 1,151개 통과. [Clippy](../../../g1/target/uix/fix-clippy-final.log)와 [전체 Rust 서식 검사](../../../g1/target/uix/fix-format.log) 통과. 메뉴 글자와 단축키가 펼친 메뉴의 양 경계 안에 들어오는지도 [재검증](../../../g1/target/uix/fix-menu-edges.log)했다. 다음 단계는 주도 세션의 UIX-B 수정 병합 후 두 꾸러미의 문서 몫 반영, 전체 장면 76장 재촬영, 기본 병렬 핵심 gate, `report.md` 갱신이다.

## 1차 구현 완료 (82a541f1)

- UIX-B 끝 커밋 53f5d707을 포함한 최종 커밋 82a541f18705ed173c94da54e8363be642b70226에서 핵심 gate PASS. 시험 2,556개 통과. 조립 시험 여섯, 글꼴 오류의 언어, 모니터 열, 상태 칩 줄바꿈, 팩 원문 툴팁을 검증했다.
- 장면 19개를 두 언어 × 두 테마로 재촬영했다. PNG 76장, 전체 113.6초. 설명서 후보 9장의 픽셀을 해당 원본 장면과 대조했다.
- 공통 문서와 [끝 보고](report.md)를 마쳤다. 작업 트리는 깨끗하고 구현 막힘은 없다. [최종 갤러리](../../../g1/target/uix/shots/index.html)와 설명서 후보의 채택 여부는 소유자 끝 리뷰에 넘긴다.


## V 끝

- 가지 `pkg/UIX` · 커밋 `3ebc42f49f23ed0c419aec8b32c3f38ae6230d09`
- UC-1부터 UC-14까지 실제 앱 화면 16개를 촬영했다. UC-5는 단계와 다이어그램, UC-9는 벤치 패널과 설정 마법사를 각각 찍었다. 영어·한국어와 One Dark·One Light를 조합해 기준 PNG 64장을 보관했다.
- 기준 그림 모음은 [V 기준 갤러리](../../../g1/target/uix/shots/baseline/index.html)에서 연다. 각 축소 그림을 누르면 원본 크기로 열린다.
- 다시 찍으려면 `g1`의 PowerShell에서 아래 명령을 실행한다. 결과는 `target\uix\shots\index.html`과 같은 자리의 PNG다. 최초 기준본은 `target\uix\shots\baseline\`에 따로 보관했다.

```powershell
.\crates\hbstudio\examples\uix\capture.ps1
```

## 촬영과 검증

- 장면마다 설정, 배치, 최근 폴더, 통전 기록부와 사용자 팩 자리를 `target\uix\` 아래에 마련했다. 예제 프로젝트와 제품 팩은 사본을 사용했다.
- 메뉴, 탭, 패널, 설정 창과 팔레트는 앱 명령으로 열었다. 디버그·모니터와 대화·변경 검토에는 메모리의 모의 관측값을 공급했고, 결과 패널은 저장된 시뮬레이션 기록을 열었다. 세부 장면은 해당 내용을 읽을 수 있도록 기존 패널을 여닫고 크기를 조절했다.
- 촬영 중 포인터가 행을 강조하지 않도록 개발용 창을 포인터 영역 바깥에 배치했다. gpui가 해당 창에 그린 프레임만 PNG로 저장했다.
- 같은 명령으로 109.4초와 94.8초에 전체를 촬영했고, 각 파일의 SHA-256이 두 회차에서 모두 일치했다. 주 창은 1280×800(60장), 별도 설정 창은 1536×1095(4장)였다. 갤러리의 64개 링크와 원본 파일을 대조하고 네 조합의 그림을 직접 확인했다. 촬영 프로세스는 모두 종료했다.
- 창 없는 새 시험 2개가 저장된 소스의 중단 위치·측정의 출처·가상 시계와, 권한 대기·제안 차이·원문 보존을 확인했다. 중간 gate에서 기존 벤치 닫기 거부 시험이 한 번 90초 제한을 넘겼다. 이 시험을 수정하지 않고 최종 core gate 전체를 다시 통과했다.

`[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)`

## 막힘

없음.

## 다음 단계

**V 끝. 추가 1 기다림 → 도착 확인.** V 검증 중 `brief.md`에 「추가 1 (확정 견본)」과 견본 두 파일이 도착했다. 소유자의 V 종료 지시에 따라 이번 턴은 여기서 마친다. 다음 단계는 추가 1에 따른 K다.

## 진행 중 발견한 범위 의존성

- 막힘(설정 단계). 설정 12를 추가하려면 현재 범위 밖의 `crates/hbs_workspace/src/fixtures/settings.rs`에 있는 길이 10의 스냅샷, `tests/surface/contract27/settings.rs`의 키·기본값과 문서 대조, `tests/fixture/contract27.rs`의 전체 키 목록 및 `tests/fixture/contract27a2.rs`의 값별 직렬화, `src/lib.rs`의 설정 타입 공개 목록을 함께 갱신해야 한다(모두 hbs_workspace 기준). 주도 세션에 해당 경로의 범위 반영을 요청한다. K·T·D·환영은 독립적으로 진행한다. 설정 표와 문서 대조의 끝 검증은 Doc 단계와 맞물린다.

## K 끝: ba45f7535aa3cb90cabfab565c0a041be97daf6b

- 단추 네 종류와 입체감 네 가지, 나뉜 고르기, 떠 있는 면, 정보 구역·행·코드 상자, 글자 세 단계와 메뉴·트리 밀도를 키트에 구현했다. 공개 부품과 쓰는 법은 `docs/interfaces/hbs_ui.md`에 있다.
- IBM Plex Sans KR Regular/SemiBold와 D2Coding Regular를 앱에 실었다. 파일별 공식 출처·버전·크기·SHA-256과 OFL 본문 위치는 `crates/hbs_ui/NOTICE.md`에 있다. 같은 dev 빌드의 hbstudio.exe 크기는 66,715,136 → 75,885,568바이트(+9,170,432)였다.
- 키트 시험 421개와 hbs_ui·hbstudio 전체 대상 clippy 통과. 글꼴 시험은 Windows의 실제 DirectWrite로 한글·영문 행을 그렸을 때 선택된 각 글꼴을 대조한다. 나뉜 고르기는 선택 색과 마우스 상태, 떠 있는 면은 테마와 입체감별 그림자를 대조한다. 트리의 고정 행 높이 시험은 견본의 1.6배 밀도로 맞췄다.
- 환영·소스의 영어·한국어와 다크·라이트 8장을 57.0초에 생성했다(`target/uix/shots/K/`). 막힘 없음(K). 다음은 T, D, 설정, 환영이다.

## T 끝: 7b160d83f48c952718b240e7260c6b8938062f61

- 제목 표시줄에 파일·편집·보기·실행·디버그·벤치·도움말을 넣었다. 최근 폴더와 기록 내보내기는 하위 목록을 쓰고, 키 표기와 꺼진 이유는 명령 팔레트의 등록 정보를 쓴다. 키 목록과 앱 정보는 앱 안에서 연다. 설명서는 외부 프로그램이 필요해 판단 2에 따라 도움말에서 뺐다.
- 두 언어에서 제목과 메뉴가 맞는지, 메뉴에서 기존 명령을 실행하는지, 최근 폴더·키 목록·앱 정보가 열리는지를 창 없는 시험으로 확인했다. 실제 메뉴 그림에서 누락된 설정 단축키를 발견해 고정 키 표와 연결했다. 최종 gate에서 전체 다시 검증한다. 다음은 D.
- 추가 4의 탐색기 접점은 UIX-B의 `ExplorerView::bind_context`다. 현재 g1에는 이 메서드가 없어 주도 세션의 UIX-B 통합이 필요하다. CSV·DUT 장면과 보기 띠는 먼저 구현하고 검증 중이다.

## D 끝: 110067619184d5164abb3b4888898140749bd2e4

- 중앙 문서 탭을 유지하고 나머지 영역은 선택한 패널의 머리·메뉴·닫기로 바꿨다. 상태 표시줄 아이콘으로 패널을 고르거나 접을 수 있다. 소스 위치와 진단 수는 실제 문서에서 읽고 안전 제어는 스크롤과 별도로 유지했다. 저장된 대화 위치와 키보드 포커스 이동을 시험했다.
- .hbt·CSV·Steps·Diagram 보기 띠에는 키트의 나뉜 고르기를 적용했다. 영어·한국어 파일 탭 제목의 실제 너비에 맞춰 빈 공간을 배분한다. 키트·셸·환영 시험 통과. 기존 대화 칩 시험은 사용자가 패널을 여는 실제 명령으로 시작하도록 고쳤다.
- 추가 4 장면 세 가지를 넣었다(`uc04-csv-table`, `uc04-csv-refused`, `uc09-dut-form`). CSV 장면은 공식 시험 fixture와 일치하는 팩 선언을 격리한 사본으로 사용한다. 네 행의 변환 결과와 이유가 붙은 거부 목록, DUT 폼을 장면 창으로 열었다. 프로젝트는 파일의 프로젝트 상대 경로로 펼친다.
- 막힘(추가 4.3). UIX-B `407d1ae3`의 `ExplorerView::bind_context`가 g1에 합쳐지면 프로젝트의 WorkspaceContext를 탐색기 생성 직후 연결하고 시험한다. g1 조립에 적용할 호출을 `target/uix/bind-context.patch`로 준비해 적용 가능 여부를 확인했다. 새 트리・CSV 표 실물 확인도 UIX-B 통합 뒤에 한다. 다음은 설정.

## 설정 끝: edd72bf9204871d7420b206245d64830378f1814

- 설정 12 `button_depth`의 네 가지 값, 즉시 반영과 저장·초기화를 연결했다. 빈 설정은 One Dark, UI 14px, 본문 15px, 부드러운 그림자를 사용한다. 잘못된 값은 원문과 이유를 보인다. 두 창의 실제 모양과 바뀐 키만 쓰는지, CRLF와 모르는 키를 보존하는지 시험했다.
- 추가 3에 따라 품질 규칙 2장의 설정 표·키 표와 workspace 설정 계약을 코드와 함께 갱신했다. 해당 표에 직접 연결된 키트·설정 뷰 계약과 UX 설정 절도 맞췄다. 공유 `lib.rs`와 fixture 계약 시험은 설정에 필요한 줄만 고쳤다. 설정·workspace의 시험 486개 통과. 다음은 환영이다.

## 환영 끝: 525871639e2d9b4d1daf7ea82cebdde01abce935

- 제품 이름과 설명, 아이콘을 붙인 시작 목록, 최근 폴더 이름·경로를 견본에 맞춰 배치했다. 키와 마우스는 같은 기존 명령을 실행한다. 최근 경로와 사용할 수 없는 이유를 툴팁에 남긴다. 두 언어의 시작 줄이 잘리지 않고 경로가 별도 열에 그려지는 시험 통과. 다음은 전체 장면 및 core gate 확인이다.

- 설정 검증 보완 `a248285c72286592c8bab7f9c4f8c20c75e5cae9`. 글자 기본값을 바꾼 뒤 쓰기 fixture에서 쓰지 않는 시험 동작을 정리했다. 글자 크기 줄임·하한 시험은 개별 시험에서 계속 확인한다.

- D 실물 확인 보완 `a34ff8c56adb0a69b96f54fd5ab6402102908129`. 소스의 활성 줄과 상태 표시줄의 위치가 달랐던 장면을 고쳤다. 선택 변경을 받아 같은 줄 안의 한글 열 이동까지 실제로 그린 텍스트와 대조한 회귀 시험을 통과했다.

- D 시험 보완 `2b2409d4dc9e54cc5f761e8ab615f0cf631847d8`. 대화 첨부 선택기를 열기 전에 해당 패널을 먼저 보이는 순서로 고쳤다. 선택 단계·사본·거부 사유와 화면의 첨부 표시 단언을 모두 둔 채 개별 감독 시험 통과.

## Doc 기다림

- 가지 `pkg/UIX`, 코드 끝 커밋 `2b2409d4dc9e54cc5f761e8ab615f0cf631847d8`. 작업 트리는 깨끗하다. 최종 core gate 시험 2,225개 통과. 앞선 실행에서 감독 시험 세 건이 90초에 제한됐고, 마지막 실행은 Rust 시험 하네스의 병렬 수를 2로 두었다. cargo의 빌드 작업 수, 시험 목록과 각 시험의 제한 시간은 그대로다.

`[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)`

- 같은 커밋에서 `.\crates\hbstudio\examples\uix\capture.ps1`로 19개 장면 × 두 언어 × 두 테마, 76장을 125.9초에 재생성했다. `target/uix/shots/index.html`의 76개 연결과 원본을 대조했다. 영어·한국어 소스의 실제 글꼴, 파일 탭의 온전한 제목, 설정 키와 커서 위치를 확인했다.
- 주도 세션이 UIX-B의 끝 커밋을 g1에 합쳐 알리면, `407d1ae3`의 `ExplorerView::bind_context`를 호출해 DUT 선택 표시의 초기값과 변경을 통합 검증한다. 이 호출은 현재 g1 코드에 들어있지 않다. UIX-B의 새 프로젝트 트리·CSV 표·DUT 폼 장면을 다시 찍고, 「문서 몫」을 반영해 공통 문서와 끝 보고를 작성한다.

## 추가 5 통합 확인 중

- `f4dae03f`에서 .hbt → CSV 표가 그려진 직후 팔레트 키가 응답하지 않는 것을 기존 조립 시험 `fx_ui1b::views::view_source_leads_back_from_the_csv_view`가 잡았다. `TestFormatView`가 포커스를 받았던 Tree를 새 Table로 교체하고 셸에 등록된 초점 핸들이 화면에서 사라진다. UIX-B 몫인 `crates/hbs_view_source/src/test_format.rs`에서 변환 전후 실제 키 포커스를 유지할 필요가 있다. 해당 원본과 통합 시험은 유지한다. 추가 5의 문서와 나머지 통합 검증을 계속한다.

- D 추가 5 조립 및 장면 끝 `ca5ca612e1e68e61b8d1f2b169739bef2e2b6110`. 창이 뜨기 전에 고른 DUT가 Tests의 해당 프로필에 표시되고 실제 선택기로 다른 프로필을 고르면 배지가 옮겨지는 시험 통과. `boot.hbt`의 24줄 `within 3 s`를 선택한 Steps/Diagram, 설치된 `std` 0.7.1을 선택한 팩 관리자를 찍었다. 추가 5의 문서 작업을 진행한다.

### 설명서 사진 후보

설명서의 순서와 사진 이름을 유지해 최종 리뷰에서 개별 교체할 수 있게 했다. 후보는 모두 `target/uix/manual/` 아래 한국어 One Dark PNG다. 대상은 격리한 예제이며 일부 화면에 `target/uix/workspace/` 아래의 절대 경로가 나온다.

| 설명서의 자리 | 후보 파일 | 촬영한 장면과 범위 |
|---|---|---|
| 빠른 시작 | example-source.png | uc04-source 전체, 예제 boot.hbt와 명령·문제 패널 |
| 화면 둘러보기 | welcome.png | uc01-welcome 전체, 시작 동작과 최근 폴더 |
| 상태 표시줄 | statusbar.png | uc04-source 하단, 고른 DUT와 대상 |
| 탐색 | explorer.png | uc03-project 왼쪽, Tests와 프로젝트 상대 경로 |
| 문제 패널 | problems.png | uc04-source 아래, 파일과 진단 요약 |
| 실행·디버그 | run-panel.png | uc07-debug 아래, 멈춘 시뮬레이션 |
| 결과 | results.png | uc08-results 아래, 선택한 기록과 상세 |
| 벤치 패널 | bench.png | uc09-bench 왼쪽, 연결 전 상태 |
| 팩 관리자 | pack-manager.png | uc12-packs 가운데, 선택한 std와 상세 |

문서의 기존 사진은 그대로 뒀다. 후보 채택 시 예전 welcome.hbt, 미선택 DUT, 실행 없음, 결과 미선택, 팩 검사 전 사진의 설명을 채택한 후보에 맞춘다.

## 추가 6 통합

- D 조립 검증 `a3246b51`, Doc 공통 문서 `c4138313`을 먼저 커밋했다. 이어 `53f5d707d2f03873040d20d5d2afac3652d0137a`를 `--no-ff`로 병합했다. 병합 커밋은 `ffeea78910e05f9eedd97de33f70c501de724231`이고 충돌은 없었다.
- 추가 5의 UIX-B 기다림을 마쳤다. 기본 트리·실제 CSV 표·Selected·글꼴 오류 검증, 모니터 열과 상태 칩, 최종 촬영·gate·보고를 진행한다.

- K `821c67a4`: 좁은 패널의 긴 상태·공백 없는 값과 통전 기록부를 줄바꿈한다. D `253cfc27`: CSV의 목록과 표에 같은 포커스를 주고 글꼴 등록 실패의 설명을 두 언어로 표시하며 네이티브 진단을 보존했다.
- S `69844679`: 모니터의 값·출처·원천을 모델 자료에서 따로 그린다. 목록·미해석 원문과 구분 기호, 나이·시계·구간·선택 상세를 검증했다. P `775a312a`: 기본 Tests 세 구역에서 파일을 열고 스캔을 확인하며 슬롯 측정은 실제 그린 카드 좌표와 선택을 읽는다. 각각의 집중 시험을 통과했다. 다음은 최종 gate와 실물 76장 확인이다.

- Doc `0e1ee131`: 사용자 설명서·기능 사양·코드 지도·UX·설계 10장과 조립·키트·뷰 계약을 통합된 화면에 맞췄다. 설명서 사진 교체는 소유자 리뷰용 후보로 남긴다.


- S `5657f41b`: 1280px 모니터에서 영어·한국어와 두 테마의 가상 시계 구간과 나이 전체 폭을 실측해 조정했다. 19개 장면 × 네 조합을 대조하는 중 팩 목록의 긴 해시에 전체 글 툴팁이 없고, UC-8 장면이 만든 기록 폴더 이름과 원본 사본 위치가 이력 저장 계약과 맞지 않음을 확인했다. 두 곳을 고친 뒤 전체 장면과 설명서 후보를 새로 만들고 끝 gate를 실행한다.


- UC-12 `7787aa0c`: 팩·상세 목록은 넘치는 행을 말줄임하고 포인터를 올리면 전체 문구를 표시한다. 창 없는 시험에서 표시 폭과 아이콘 자리, 전체 다이제스트 툴팁·복사를 확인했다. 팩 크레이트 시험 10개가 통과했다.
- UC-8 `82a541f1`: 날짜와 8자리 실행 ID를 이력·상세에 일치시키고 기록 입력 네 개를 공유 저장 위치에 놓았다. 촬영 전 같은 실행의 이력 행·결과·원본 실패 줄·근거를 확인한다. 영어 One Dark로 두 장면을 다시 열어 원문과 기록이 표시되는 것을 확인했다. 전체 촬영과 최종 gate 진행 중이다.

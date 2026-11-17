# T054 r1 리뷰
- task: T054-widget-kit | round: 1 | reviewed_commit: d731068793135ceba09ab7a50943dd0fa7a2275f
- main_at_review: f5645e4c112eaed20d948c6a9ed6fb603d5ff5b5 | merge_tree: 37ab3b62715694236e1ecbd2bcdae72a2d0197c7 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 시험 병합은 T048 병합(acf1357) 전에 시작했다. 매니저의 안내대로 f5645e4 위에서 판정한다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach f5645e4`, `merge --no-ff --no-edit d731068`. 충돌은 없다. 시험 병합 커밋은 `450ad00`, 트리는 `37ab3b62`다.
   - main의 gate 사본으로 돌렸고, 같은 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 11개
     - Paths 36개 승인
     - 통과한 시험 557개(개발자의 537개는 기준 9e22b2f 기준)
     - 13:46:41~13:48:38(117초), 최소 여유 commit 10.4 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**
   - 36개(+5529, 지운 줄 없음): 루트 `Cargo.toml`의 members 한 줄, `Cargo.lock`의 `hbs_ui` 항목 8줄, `crates/hbs_ui/**`, `docs/interfaces/hbs_ui.md`
   - 새 외부 패키지는 없다.

## 물은 것

1. **gpui 예제에서 옮긴 코드**
   - 지시서가 든 예제 넷(`tab_stop`, `popover`, `hello_world`, `on_window_close_quit`)과 `hbs_ui`의 원문을 고정 커밋 e8bc16a에서 줄 단위로 비교했다(앞뒤 공백을 빼고 25자 이상인 줄).
   - 겹치는 줄은 예제마다 0~2줄이고, 모두 `fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) …` 같은 시그니처나 `if cx.windows().is_empty() {` 한 줄이다.
   - 따라서 옮긴 것은 공개 API의 쓰는 법 수준이고, 큰 덩어리로 복사한 코드는 없다.
2. **LC-3 출처 표시**
   - gpui를 인용하는 파일 12개와 `examples/gallery.rs`의 머리 주석에 저장소, 전체 커밋, gpui 안의 경로, Apache-2.0이 적혀 있다. 스파이크를 거친 것은 그 브랜치와 커밋도 적혀 있다.
   - 머리 주석이 없는 둘
     - `lib.rs`: 재내보내기뿐이다.
     - `metrics.rs`: 자체 치수라고 적혀 있다.
   - `NOTICE.md`에 파일별 표가 있고, 그 표가 머리 주석과 맞는다.
   - 고지문의 바이트
     - `assets/LICENSE-GPUI-APACHE`는 고정 커밋의 저장소 루트 `LICENSE-APACHE`와 SHA-256이 같다. gpui 크레이트의 `LICENSE-APACHE`는 그 파일을 가리키는 링크다.
     - `assets/LICENSE-ONE-MIT`는 같은 커밋의 `assets/themes/one/LICENSE`와 같다.
     - Lucide SVG 13개와 `LICENSE`는 T009 스파이크(e4b07fa)의 바이트와도, NOTICE의 SHA-256과도 같다.
3. **사용자 점검표**
   - 10분 안에 볼 수 있다.
     - 여는 명령은 한 줄이고, 항목은 12개, 합계 510초다.
     - 항목마다 할 일, 볼 것, 결과 칸이 있다.
   - 지시서가 적은 항목은 모두 들어 있다(두 테마와 OS 전환, 14/16/18과 양 끝, 섞인 이름과 말줄임, 포커스, 툴팁 위치, 분할, 탭 넘김, 메뉴 겹침). 아이콘의 선명도는 항목 1의 "아이콘 선이 보이는지"로만 다룬다.
   - 견본에 점검에 필요한 조작이 다 있다(코드로 확인).
     - 모드 셋, UI 12/14/16/18/24, 내용 12/15/24
     - 목록의 처음·가운데·끝, 빈 목록 전환
   - 견본은 Windows GUI subsystem이라 콘솔 창이 뜨지 않는 것이 정상이다.

## 지시서의 요구

- **경계(기준 1·2)**
  - 일반 의존은 gpui 하나다. gate의 구조 검사가 통과했다.
  - 설명 문서에 금지 낱말 검색 결과가 0건이다. 공개 이름에도 도메인 낱말이 없다.
- **테마(기준 3)**
  - 시험이 `ux.md`의 표를 `include_str!`로 읽어 이름과 값을 해석한다. 표의 행 수와 `Token::ALL`이 같고, 남는 쪽이 없어야 통과한다. 키트의 표를 기대값으로 쓰지 않는다.
  - null과 없음은 `OptionalToken`의 `None`이다. 부품은 OptionalToken을 쓰지 않으므로 메우는 길이 없다.
  - 테마 밖 원문에서 색 리터럴 검색 결과는 0건이다.
- **OS 전환을 사용자 확인으로 둔 이유**는 사실이다.
  - 고정 gpui에서 `simulate_appearance_change`는 `TestWindow`에만 있다. `TestWindow`는 공개로 내보내지 않고, `test_window`는 `pub(crate)`다(`app/test_context.rs:661`).
- **크기 범위(기준 4)**
  - `FontSize::new`는 12..=24 밖을 요청값이 든 오류로 거절한다.
  - 글꼴 상수는 `metrics::FONT_FAMILY` 한 곳이고, 설명 문서에 "S2 결정 전의 임시 값"이 적혀 있다.
- **설명 문서(기준 12)**: 표면, 토큰, 치수, 아이콘, 키보드, 4.3 대조(IME는 U1b), 가정 금지 넷이 있다. 분할 막대의 키보드 조절은 0.5rem 걸음으로 정해 적었다.
- **render 밖의 오류 출력(PF-1)**: 글리프 그리기 실패는 백그라운드 작업에서 표준 오류로 쓴다. 테스트 밖의 `unwrap`, `expect`는 gate의 clippy가 통과했다.

## 변이 시험

`cargo test -p hbs_ui -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(13:48:46~13:49:47, 13:52:14~13:53:08). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 바꾸지 않은 기준선은 28개와 1개로 통과했다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| U1 | 비활성 버튼의 클릭도 실행 | 잡힘: `buttons_and_icon_buttons_activate_by_pointer_enter_space_but_disabled_do_not` |
| U2 | 한글 자모 결합을 끊음 | 잡힘: `every_byte_cut_preserves_nfc_nfd…`, `actual_elision_preserves_complete_korean_syllables…` |
| U3 | 메뉴를 닫을 때 포커스를 돌려주지 않음 | 잡힘: `menu_dismissal_restores_focus_and_paints_above_a_later_sibling` |
| U4 | 글꼴 범위를 25까지 | 잡힘: `font_size_rejects_outside_range_without_clamping` |
| U5 | 빈 상태 문구를 받음 | 잡힘: `status_label_rejects_missing_text…` |
| U6 | Dark `background` 값 한 자리 | 잡힘: `every_color_matches_the_independent_ux_table_in_both_themes` |
| V1 | 숨긴 하위 트리의 포커스를 복구하지 않음 | 잡힘: `tab_order_shift_tab_focus_border_and_hidden_subtree_recovery`와 견본 시험 |
| V2 | 크기 변경 뒤 선택 행 노출을 뺌 | 잡힘: `appearance_changes_keep_distant_selection_inside_the_new_viewport` |
| V3 | 선택 시 행 노출을 뺌 | 잡힘: 목록 시험 셋 |
| V4 | 메뉴를 `deferred` 없이 그림 | 잡힘: 메뉴 겹침 시험 |
| V5 | system + 밝은 OS를 Dark로 | 잡힘: `explicit_modes_ignore_os_and_system_tracks_all_appearances` |
| V6 | OS 밝기 관찰이 새 값을 버림 | **살아남음**(아래 관찰 1) |
| V7 | 분할 크기의 최소값 제한을 뺌 | 잡힘: `dragging_and_keys_resize_both_regions_and_respect_minima` |

## 결함

없음.

## 관찰

1. **OS 밝기 관찰은 시험이 지키지 않는다**(V6).
   - `appearance.rs`의 관찰 함수가 새 값을 버려도 모든 시험이 통과한다. system 모드가 OS 전환을 따라가는지는 점검표 항목 3만 본다.
   - 위의 이유로 지시서가 허용한 경우다. 사용자 점검에서 항목 3을 빼면 안 된다.
2. **점검표의 실행 파일은 dev-b worktree의 `target\release\examples\gallery.exe`다.** dev-b가 다음 작업에서 견본을 다시 빌드하면 바뀐다. 점검표를 사용자에게 넘길 때 보고서의 SHA-256(`4901D386…62A1A5`)을 함께 주면, 점검한 파일이 d731068의 것인지 맞춰 볼 수 있다.
3. 기준 14의 "첫 gate와 그다음 gate"는 둘 다 format 실패(2초대)라서 처음 빌드의 시간을 보여 주지 않는다. 시험까지 간 첫 gate는 6번째(117.7초)다. 이 리뷰의 병합 gate도 117초였다.
4. 검증한 main은 f5645e4이고, 지금 main은 acf1357(T048 병합)이다. T048은 `hbs_ui`를 건드리지 않는다. 재게이트는 매니저가 부탁할 일이다.

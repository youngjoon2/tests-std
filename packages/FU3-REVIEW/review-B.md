# FU3-REVIEW-B 검토
- reviewed_commit: baf777ae1c651f362e49959613a56c718b08ebd2 | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

> 주도 세션이 옮김: 검토 에이전트의 마지막 메시지 본문이다. 주도 세션이 잘라 본 그림 둘(`crop-csv-toolbar-en-dark-zoom4.png`, `crop-steps-details-en-dark-zoom4.png`)로 B-F1과 B-F2를 눈으로 확인했다.

렌즈 B(화면)의 결함은 넷이다: 주요 둘(B-F1, B-F2), 경미 둘(B-F3, B-F4). 주요 둘은 모두 이 범위 안의 FU3-PLAN 변경에서 생긴 회귀이고, 장면 그림에서 직접 확인했다.

## 수행한 검증
- **읽은 것.**
  - 지시: `FU3-REVIEW/brief.md`, `FU3/common.md`, worktree의 `AGENTS.md`.
  - 판정: `BB2/judgment.md`, `FR/judgment.md`의 「UIX」·「BB2」·「FU3」 절(J73~J83).
  - 꾸러미의 지시와 보고: BB2-FIX-UI, FU3-UI, FU3-PLAN, FU3-KIT.
  - ADR 0046·0053·0054, `ux.md`의 차이.
- **읽은 차이.** `git diff 66de98ec...baf777ae`를 화면 크레이트마다 끝까지 읽었다.
  - 대상: `hbs_ui`, `hbs_shell`, `hbs_view_*` 열일곱(welcome은 차이 없음).
  - 조립에서 본 몫: `assembly.rs`, `_commands`, `_menu`, `_register`, `_tabs`, `_test_file`, `_stage5`, `_window`, `_live_line`, `_assist_review`, `fixtures`, `examples/uix`, `tests`.
  - `hbs_plan/src/words.rs`는 뷰가 그 덩이를 그리므로 읽었다.
  - `assembly_operate*`는 렌즈 A라 차단급만 훑었고, 그런 것은 찾지 못했다.
- **GUI 실물 확인.** common.md 「GUI 실물 확인」의 조건대로 했다.
  - worktree에서 `crates\hbstudio\examples\uix\capture.ps1`을 기본 인자로 돌렸다. 도구가 빌드했고 168장을 찍었다(`Captured 168 PNGs in 332.5 s`, exit 0). 168장 모두 이번 촬영에서 새로 쓰였다.
  - 앱 자리는 도구가 `target\uix\sessions\<id>\{local,roaming}`로 바꿔 쥔다(`main.rs` 84~125행에서 확인). 실행은 시뮬레이션만이다.
  - 입력 합성과 창 활성화는 하지 않았다. 끝난 뒤 `uix_scenes`나 `hbs` 프로세스가 남지 않았다(띄운 창은 모두 닫힘).
- **U3 결정성(BOARD ⑪).** `-Scene uc03-project -Zoom 0`으로 한 번 더 찍었다. 네 장의 SHA-256이 두 촬영에서 같다.
  - en-dark `7d75a2c0…`, en-light `a307447b…`, ko-dark `5fc0eb27…`, ko-light `a1fe8082…`
  - 값은 FU3-UI 보고의 값과 다르다. 그 뒤 FU3-KIT이 줄 상자를 바꿨기 때문이다.
  - 기록: `D:\hbstudio-wt\g2\target\fu3-review-b\uc03-first.sha256`, `uc03-second.sha256`.
- **잘라 본 그림.** 모두 `D:\hbstudio-wt\g2\target\fu3-review-b\`에 있고, 커밋하지 않는다.
  - `crop-csv-toolbar-en-{dark,light}-zoom4.png`
  - `sheet-toolbars-zoom4.png`: 편집기 장면 여섯 × 두 언어 × 두 테마의 +4 도구 줄 24개
  - `crop-steps-details-en-{dark,light}-zoom4.png`
- **다시 보고하지 않은 것.** 이미 판정된 후속은 다시 보고하지 않는다: J80-2(Timeline 역할 이름 크기), J81-1(프로젝트 범위 문제 패널의 `· 현재`). +4의 Rows 행 수와 줄 상자 1.4 em로 높아진 다섯 곳은 J80의 소유자 확인 몫이다.
- **돌리지 않은 것.** cargo와 gate는 따로 돌리지 않았다. 장면 도구의 빌드뿐이다.

## 수용 기준 대조
| 꾸러미·항목 | 판정 | 근거 |
|---|---|---|
| BB2-FIX-UI UI-F1 CSV 상세의 행 번호와 `.hbt` 줄 | 충족 | `test_format.rs` 「CSV row {n}」, 그림 uc04-csv-table(`CSV row 2`, `line 4`) |
| UI-F2 DUT 폼 머리 「Current profile」 | 충족 | `section_with_hint`, 그림 uc09-dut-form |
| UI-F3 새 파일 행의 첫 표시 | 충족 | 검토 목록 행이 `TruncatedLabel`과 `flex_shrink_0` 표시를 쓴다. 시험은 `aic_a`의 긴 이름 |
| UI-F4 보기 → CSV | 충족 | `SHOW_CSV` 명령. 시험은 `view_csv_selects_the_csv_subview_in_both_file_formats` |
| UI-F5 잘라내기·복사·붙여넣기의 꺼짐과 이유 | 충족 | 문맥 메뉴와 `ClipboardRefusal` 하나를 쓴다. 메뉴·팔레트를 열 때만 계산한다(render 밖) |
| UI-F6 트리 Page Up·Down | 충족 | `Tree::key_target` |
| UI-F7 넷이 넘치면 공통 막대 | 충족 | 메뉴·벤치 머리 도구·첨부 줄·검토·팩·DUT |
| UI-F9 메뉴 폭 재기 | 충족(비용은 「확인하지 못한 것」) | `MenuWidths`가 render 밖에서 잰다 |
| UI-F10 Steps의 역할 행 | 충족 | `RoleTrack`, `visible_columns` |
| UI-F11 문제 패널 그룹 머리 | 충족 | `FileHeader`를 스냅샷에서 짓는다 |
| UI-F12 표시 글을 render에서 다시 해석하지 않음 | 충족 | 결과의 `HeaderFact`, 실행의 `PositionRow`, 디버그의 `time`·`clock_suffix`, 원문 줄의 `StripLabel`, 단계의 `GroupHeader`, 벤치의 `ledger_value` |
| UI-F13 첨부 칩은 보이는 것만 | 충족(B-F3 참고) | `chip_strip.rs` |
| FU3-UI U1 견본과의 차이 | 충족 | 그림과 코드로 확인. 이의 셋의 근거는 견본·ux와 맞다 |
| FU3-UI U2 낡음 구분, 꺼진 동작의 이유 | 충족 | `problems/fu3.rs`, `manager/tests.rs`, 그림 uc12-packs |
| FU3-UI U3 장면 결정성 | 충족 | 위의 SHA-256 |
| FU3-UI 확대 장면 두 언어·두 테마 | 충족 | +4 68장, −2 4장 |
| FU3-PLAN P1 「대응 없음 / No mapping」 | 충족 | 그림 uc04-csv-refused-ko(22줄 `probe.reset`) |
| FU3-PLAN P2 뷰가 덩이를 다시 해석하지 않음 | 충족(그린 결과는 B-F2) | `Words`, `csv_table` |
| FU3-PLAN P3 창 표기 | 충족 | 단계·다이어그램·범례·ux §3의 글이 같다(그림 uc05-*) |
| FU3-PLAN R1·R2 도구 줄 | **미충족(B-F1)** | +4 영어에서 진단 수가 겹친다 |
| FU3-PLAN R3 `supply`의 아래 끝 | 충족 | K3로 키트에서 닫혔다 |
| FU3-PLAN R4 | 충족 | 코드에 남은 자르기 없음 |
| FU3-PLAN P5 | 충족 | 카드 간격 8, 대기 상자, 플라스크 아이콘, 거부 안내의 자리 |
| FU3-KIT K2 `CsvTable` 이름 | 충족 | `Grid::converted(&CsvTable, …)` |
| FU3-KIT K3 라벨 줄 상자 | 충족 | 그림에서 잘린 아래 끝 없음 |
| FU3-KIT K4 Rows 1.9 rem | 충족 | 그림 uc05-steps |
| FU3-KIT 그림 | 충족 | 단계, 원문·CSV 도구 줄, 실행 패널 |

## 결함

**B-F1 [주요]** 원문·CSV 도구 줄이 +4(UI 18)에서 진단 수 위에 팩 항목을 겹쳐 그린다.
- **위치.** `crates/hbs_view_source/src/view.rs` 826~845행의 `path_counts` 무리.
  - `flex_wrap`은 `has_pack_state && !has_scope`일 때만 걸린다.
  - `counts`는 `flex_none`이고, 무리에 넘침 가림이 없다.
  - base에서는 팩 상태가 있으면 범위와 상관없이 줄을 바꿨다(FU3-PLAN R1의 변경).
- **어긴 요구.**
  - `ux.md` 3절과 J34: 상태 아이콘과 낱말은 온전히 보인다.
  - `AGENTS.md` 2절의 6: 없는 것을 0으로 보이지 않는다는 규칙의 바탕, 곧 진단 수가 읽혀야 한다는 것.
  - `hbs_view_source.md` 「도구 줄의 자리」: 범위가 있으면 진단 수는 범위 오른쪽에 남고 경로와 범위가 최소 너비까지 준다.
- **실패 방식.**
  - 장면 `uc04-csv-table-en-dark-zoom+4.png`와 `-en-light-zoom+4.png`. 범위 `1`이 있고, 미검증 팩 `example`의 `Product location (unverified)`가 있다.
  - 경고 수 `⚠ 0`의 삼각형 위에 팩의 정육면체 아이콘이, `0` 위에 `e…`가 겹쳐 그려진다(그림 좌표 x≈505~550, y≈84~100). 경고 수를 읽을 수 없다.
  - 한국어 두 장과 다른 편집기 장면 스무 장은 겹치지 않는다(`sheet-toolbars-zoom4.png`).
  - 기대: 최소 너비들이 들어가지 않을 때도 진단 수와 팩 항목이 겹치지 않는다. 진단 수 아이콘과 숫자가 온전히 보인다.
  - 지금의 시험 `the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room`(1400·620, 기본 크기)과 `a_zoomed_toolbar_keeps_the_size_of_the_verified_pack_icon`(확인된 팩만)은 이 상태를 보지 않는다.

**B-F2 [주요]** 단계 보기 Details에서 계획의 상태 덩이가 말줄임표로 잘리고, 온전한 글을 보일 툴팁이 없다.
- **위치.**
  - `crates/hbs_view_steps/src/view.rs` 1620~1666행 `detail_phrase`: 덩이마다 `.max_w_full().truncate()`, 툴팁 없음.
  - 같은 꼴: `crates/hbs_view_diagram/src/view.rs` 1169~1196행 Selected의 덩이, 981~1017행 머리 줄의 덩이.
  - base의 `DetailPhrase::new`는 공백마다 덩이를 나눠서 `(device`와 `action)`이 따로 줄을 바꿨다. 이번 범위(FU3-PLAN P2)에서 `모름(장비 동작)` / `Unknown (device action)`이 한 덩이가 되면서 생긴 회귀다.
- **어긴 요구.**
  - `ux.md` 3절 「계획 구간의 기준」 행: 폭이 부족해 줄일 때는 툴팁에 이유까지 온전히 보인다.
  - J34: 상태 낱말은 잘리지 않는다.
  - `AGENTS.md` 2절의 2: 모르는 것은 값이고 원문과 함께 그대로 보인다.
- **실패 방식.**
  - 장면 `uc05-steps-en-dark-zoom+4.png`와 `-en-light-zoom+4.png`에서 Details의 Plan 줄 끝이 `Unknown (device act…`로 그려진다(그림 x≈850~1010, y≈427).
  - 툴팁으로든 다른 줄로든 `device action`을 온전히 보이는 곳이 그 구역에 없다.
  - 다이어그램 Selected와 머리 줄도 같은 코드라 정보 칸이 덩이보다 좁으면 같다. 이것은 그림 크기 안에서는 보지 못했고 코드로만 확인했다.
  - 기대: 덩이가 칸보다 넓으면 그 줄의 온전한 글이 툴팁에 있거나, 상태와 이유가 잘리지 않는다.

**B-F3 [경미]** 대화 첨부 줄이 준비하는 동안 통째로 사라진다.
- **위치.**
  - `crates/hbs_view_conversation/src/chip_strip.rs` 196~233행 `prepare_chip_strip`: 먼저 `rows = Arc::default()`로 비운 뒤 백그라운드에서 잰다.
  - `lib.rs` 1167행은 `chip_strip.is_empty()`일 때 줄을 그리지 않는다.
- **어긴 요구.** `AGENTS.md` 2절의 6(있는 첨부를 없는 것처럼 보이지 않는다), 숨은 상태.
- **실패 방식.**
  - 첨부가 하나 이상인 채로 세 경우 가운데 하나가 일어나면, 재기가 끝날 때까지 그린 프레임에 `attached-copies`가 없다: `attachment_labels`로 고름을 바꿀 때, 언어를 바꿀 때, Ctrl+=/−로 크기를 바꿀 때.
  - 그 사이 기록 영역의 높이도 바뀐다. 칩이 많을수록 그 시간이 길다.
  - 기대: 새 폭이 준비될 때까지 앞의 칩이나 새 칩의 이름이 보인다.
  - 첨부가 든 장면이 없어 그림으로는 보지 못했고 코드로만 확인했다. 시험 `attachment_overflow_paints_a_horizontal_thumb_and_only_the_visible_chips`는 멈춤까지 돌린 뒤에만 본다.

**B-F4 [경미]** 팩 표시 글 `{pack}: {state}`를 짓는 곳이 둘이다.
- **위치.** `crates/hbs_view_source/src/strip.rs` 554~571행 `strip_rows_in`의 `format!("{}: {state}", …)`과 같은 파일 311~313행 `pack_note_text_in`.
- **어긴 요구.** `AGENTS.md` 10절(중복 구현을 남기지 않는다).
- **실패 방식.** 한쪽의 꼴만 바뀌면 원문 도구 줄의 팩 툴팁과 완성 메뉴의 팩 표시(`item_note_in`)가 같은 팩 상태를 다른 글로 보인다. 기대: 한 함수가 짓는다.

## 계약의 문제
- `hbs_view_source.md` 「도구 줄의 자리」는 범위가 있으면 진단 수가 같은 줄에 남는다고만 적는다. 경로·범위·팩 상태의 최소 너비 합이 도구 줄보다 클 때 어떻게 되는지(B-F1의 상태)는 정하지 않는다.
- `hbs_view_steps`의 `detail_phrase` 주석은 J34를 들어 「넓은 덩이는 한 줄로 말줄임표」라고 한다. `ux.md` 3절과 J34의 「전체는 툴팁」 몫은 계약 글에도 코드에도 없다(B-F2).

## 확인하지 못한 것
- **메뉴 폭 재기의 비용.** 메뉴를 열 때 항목(이유 포함)이 바뀌면 `Menu::replace_entries`가 모든 항목을 포그라운드에서 다시 잰다. 그 일이 1 ms를 넘는지(`AGENTS.md` 11절)는 재지 않았다.
- **창 크기.** 장면 도구는 창 크기가 정해져 있다(1400×860). 더 좁은 창, 넓힌 도크, 다이어그램 정보 칸이 좁을 때 B-F2가 생기는지는 코드로만 판단했다.
- **장면이 없는 상태.** 첨부 칩이 든 장면, 검토의 새 파일 장면, 권한 단추 둘의 이유가 다른 장면은 없어 그림으로 보지 못했다. 시험 이름과 코드로만 봤다.
- **툴팁.** 포인터를 올려야 뜨는 것은 입력 합성 금지로 찍지 않았다. 툴팁이 있다고 판단한 곳은 코드로만 봤다.
- **견본과의 대조.** 견본 6판(`ui-mock.html`)을 그림으로 만들어 픽셀로 견주지는 않았다. 색과 간격은 코드의 값과 그림을 눈으로 견줬다.
- **소유자 몫.** J80의 높이 변화 다섯 곳과 +4 Rows 행 수는 다시 판정하지 않았다.
- **시험.** cargo 시험과 gate를 돌리지 않았다. 장면 도구의 예제 시험(`capture_matrix_has_96_default_and_72_zoomed_files`)도 돌리지 않았다.
- **렌즈 밖.** 조립의 `assembly_operate*`와 `hbs_view_run/src/launch.rs`의 확인한 파일 핸들은 렌즈 A의 몫이라 깊이 보지 않았다.

REVIEW FU3-REVIEW-B baf777ae1c651f362e49959613a56c718b08ebd2 verdict=수정 필요

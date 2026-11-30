# FU3-KIT 보고
- rev: 21 | package: FU3-KIT | status: done
- branch: pkg/FU3-KIT | commit: ce116ec968d6417c3a6bed2f95c043e7d40c8556 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다.

## 변경 요약

base 5c763369, 커밋 하나(ce116ec9).

- **K1 계획 낱말의 한 곳: 고침.**
  - `hbs_plan::words`가 계획 구간의 글을 짓는 유일한 곳이다. 위치 낱말 `POSITION`(= `StatusWord::Plan`)과 구간의 머리 `anchored(기준, 언어)`(`계획 · 상대 · 기준 <기준>`)를 더했다. `interval`, `window`는 그 머리 위에 선다.
  - `hbs_workspace`의 `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_POSITION`, `PLAN_CLOCK`을 지웠다. 대신 `pub use hbs_plan::words as plan_words`다. `hbs_plan`에 의존이 없는 실행 뷰가 이리로 닿는다.
  - 쓰는 곳:
    - 실행 뷰: 계획 재생의 `계획 재생 · 계획`, `계획 시간 · 상대 시계`가 `plan_words::{POSITION, RELATIVE}`를 쓴다.
    - 조립: `계획 · n줄`이 `hbs_plan::words::POSITION`을 쓴다.
    - 단계 보기: Rows의 `계획`이 `words::POSITION`을 쓴다.
    - 다이어그램: 자원 레인의 머리가 손으로 잇던 `계획 · 상대 · 기준 동작 지령`을 `words::anchored`로 바꿨다. `PlanInterval::position`/`clock`과 축 글은 `words::POSITION`/`RELATIVE`를 쓴다. `hbs_workspace`에서 다시 내보내던 `PLAN_CLOCK`, `PLAN_POSITION`은 지웠다.
  - 지킴 시험 `the_plan_s_words_are_the_workspace_s_words`(단계 보기)는 거뒀다. `hbs_workspace`의 사람 줄 시험은 `hbs_plan`으로 옮겼다.
  - 시험(두 언어):
    - `crates/hbs_plan/src/words.rs`의 `the_head_of_a_plan_interval_is_its_position_clock_and_anchor`, `a_person_line_s_interval_is_the_unknown_of_the_person_s_answer`
    - 단계 보기 `prepared_window_labels_keep_endpoint_anchor_and_unknown_reason`(이제 `words`를 부른다)
    - 다이어그램 `tests/surface/tables.rs`(위치·시계 낱말이 ux 3절과 같음)
- **K2 변환 표의 이름: 고침.**
  - `hbs_workspace::scenario_file`이 `CsvTable`, `CsvRow`를 다시 내보낸다.
  - 원문 뷰의 `csv_grid::Grid::converted(&CsvTable, …)`가 그 타입을 이름으로 받는다. 뷰의 옮겨 담기 구조체 `Converted`는 지웠다.
  - `Cargo.toml`은 건드리지 않았다. `hbs_view_source`의 `hbs_plan` 의존은 여전히 선택적이다.
  - gate의 `layers` 통과. 단위 시험과 `tests/part2/csv_grid.rs`가 손 행을 `CsvRow`로 짓는다.
- **K3 키트 라벨의 글자 잘림: 고침.**
  - 원인: `label_text.rs`의 줄 상자가 1 em이었고, 라벨이 그 상자로 가렸다.
    - IBM Plex Sans KR의 글꼴 상자(ascent + descent)는 1.5 em이다.
    - 실제 글리프 먹은 기준선 위 0.95 em(É)부터 아래 0.23 em(g)까지다.
  - 고침: 줄 상자를 `metrics::LABEL_LINE_HEIGHT` = 1.4 em으로 했다. 견본 `.mock`의 `line-height:1.4`이고 `code_box`와 같은 값이다. 말줄임, 툴팁, 너비 재기는 그대로다.
  - 시험 `crates/hbs_ui/src/label_text.rs`의 `a_truncated_label_keeps_the_ink_of_its_glyphs_inside_its_box`:
    - 네이티브 글꼴 시스템과 번들 글꼴을 쓴다. 칠한 줄의 글리프마다 래스터 먹을 잰다.
    - 본문, 보조, 코드, 구역 머리, 말줄임, 쌓은 두 줄(아래)에서 먹이 라벨의 상자(곧 가림)와 그 칸 안인지 본다.
    - UI 14(기본), 18(+4), 12(-2)에서 본다.
    - 고치기 전에는 실패했다: `UI 14, "Body jpgy É 한글" at Some('g'): ink 5..26 for a box 0..25`(장치 픽셀, 배율 2). 고친 뒤에는 통과한다.
  - 우회 거둠: 단계 보기의 `DEVICE_LINE`(1.3 em 상자와 음의 위 여백)을 지웠다. 장치 낱말은 다시 키트 라벨이고, 툴팁은 키트 라벨의 것이다.
  - 쌓은 두 줄:
    - 1.4 em 상자 둘(이름 21 + 낱말 15.3 DIP)은 Timeline 역할 행(목록의 2 rem, 28 DIP)에 들지 않았다. 처음 시도의 그림에서 `supply`가 잘렸다(`target\fu3\crop-k3-steps-en-first-try.png`).
    - 견본의 값으로 맞췄다.
      - `TruncatedLabel::stacked()`: 견본 `.tl-lane .rn`의 `line-height:1.25`, `metrics::STACKED_LABEL_LINE_HEIGHT`다. 이 상자도 위 시험이 먹을 본다.
      - `VirtualList::with_lane_rows()`: 견본 `.tl-lane`의 2.4 rem, `UiMetrics::lane_row_height`다.
    - 단계 보기의 역할 목록이 이 둘을 쓴다.
    - 시험 `tests/steps/fx_lane.rs`의 `the_device_word_under_the_last_role_keeps_its_descenders`를 새로 썼다. 두 라벨의 상자가 쌓은 줄 상자이고, 마지막 역할의 행과 역할 목록 안인지를 UI 14·18·12에서 본다.
  - 바뀐 높이(아래 「설계 결정과 이유」의 조사): 행·칸 높이가 정해진 곳은 그대로다(글이 가운데라 1~2 px 반올림만). 글 높이로 정해지는 상자만 커졌다.
    - 환영 화면: 시작 목록 +5 px, 최근 폴더 +10 px. 그림 `target\fu3\pair-k3-welcome-en.png`
    - 편집기 아래 표지 띠: +5 px. 그림 `pair-k3-mark-strip-en.png`
    - 권한 카드: 글 줄과 단추 줄 사이 +5 px. 그림 `pair-k3-permission-card-en.png`
    - 벤치 패널: 장치 목록 +2 px. 그림 `pair-k3-bench-panel-en.png`
    - 단계 Timeline: 역할마다 +0.4 rem(UI 14에서 5.6 DIP). 그림 `pair-k3k4-steps-en.png`
  - 트리 코드 행이 내용 글꼴로 높아지는 규칙도 새 줄 상자를 쓴다(`content × 1.4`). 기본 크기에서는 바뀌지 않는다(21 < 22.4).
  - 키트 시험 둘을 새 상자에 맞췄다.
    - `tests.rs`의 `line_height` 기대값
    - `tree/handoff_tests.rs`: 코드 행과 라벨 상자가 장치 픽셀로 반올림되어 0.5 px 허용
- **K4 Rows의 행 높이: 고침.**
  - `TreeSource::row_height() -> TreeRowHeight`(기본 `Tree`)를 더했다.
    - `Tree`: 견본 `.row`, 1.6 rem
    - `Slot`: 견본 `.srow2`, `UiMetrics::slot_row_height`, 1.9 rem. UI 14에서 26.6 DIP이고, 소유자 확인의 「26.5」는 이 `calc(var(--ui)*1.9)`를 잰 것이다.
  - 트리 하나에 하나다. 일정 높이 목록, 재는 목록, 한 쪽 행 수, 글꼴 변경 뒤의 추정이 같은 값을 쓴다. 구역 띠는 그대로다.
  - 단계 보기의 원천(`Source`, `SlotRows`)만 `Slot`을 준다. 다른 트리는 바뀌지 않았다.
  - 시험:
    - 키트 `ordinary_rows_are_the_height_their_source_declares`: `Tree`와 `Slot`, 두 목록 종류, UI 14·18·12
    - 단계 보기 `the_rows_of_a_slot_are_the_mock_s_row_height`: `Tree`로 잠시 되돌리면 `UI 14: row 0 is 22.5px, not 26.6px`로 실패한다. 확인한 뒤 되돌렸다.
  - 그림: `pair-k3k4-steps-en.png`(왼쪽 FU3-UI 때 22 px, 오른쪽 27 px 간격)
- **K5 `crates/hbs_ui/NOTICE.md`의 두 줄: 고침.**
  - 22행: 「All 48 SVG files」. `assets/lucide/*.svg` 48개, `Icon::ALL` 48개, 모두 `icons.rs`가 싣는다.
  - 83행: 「The family names in `src/metrics.rs` name the three faces that `src/fonts.rs` bundles (IBM Plex Sans KR and D2Coding; section "UIX studio fonts" below)」
  - 시험 `crates/hbs_ui/tests/surface/kit.rs`의 `the_kit_notice_counts_the_icons_and_names_the_bundled_faces`: 아이콘 수가 `Icon::ALL.len()`이고, 옛 문장이 없고, 두 글꼴 이름이 있는지 본다.
- **K6 대화의 통로 글: 고침.**
  - `hbs_assist`는 `hbs_rpc`에 직접 의존하지 않는다. 그래도 `acp::TransportEvent`, `EndReason`, `TransportError`가 `hbs_rpc`의 타입을 다시 내보낸 것이라 `said`를 바로 부른다. `Cargo.toml` 변경은 없다.
  - 대화 기록 행:
    - 끝 사유: `표준 입력이 닫힘` / `Standard input closed`, `표준 출력이 닫힘`, `연결 소유자가 닫힘`
    - 고장: `통신 원문 · <Error::said>`. kind의 `Debug` 철자가 빠졌고, UTF-8이 아닌 발췌는 16진이다.
    - 버린 수: `버린 메시지 / 형식 위반: 2 / 1`, `버린 표준 오류 바이트: 7 이상`. 이제 호스트의 두 언어 글이다.
    - 앞에는 같은 사실을 `입력 닫힘`, `에이전트 출력 닫힘`, `연결 소유자가 닫음`, 머리 `생략된 메시지 / 오류`·`생략된 표준 오류 바이트` 아래의 수(하한은 `+`)로 지었다.
  - `HostMessage::transport`가 `Error::said`를 쓴다.
  - `peer::acp_message`: 통신에 진 요청은 이제 까닭을 보인다.
    - `에이전트 통신 실패 · <Error::said>`
    - `에이전트 응답 없음 · <EndReason::said>`
    - 앞에는 머리만 보였다.
  - 시험 `crates/hbs_assist/src/display.rs`:
    - `the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance`: 사건마다 두 언어의 손 글과 `said`의 글이 같다.
    - `an_agent_error_of_the_transport_says_the_fault_or_the_end`
    - `lib.rs`의 `a_host_row_and_a_transport_fault_read_in_each_language`는 새 꼴에 맞췄다.

## 수용 기준별 근거

1. **계획 구간의 글을 짓는 함수가 하나다(충족).** `hbs_plan::words` 밖에서 `계획 · 상대 · 기준 …`을 짓는 곳이 없다. `hbs_workspace`의 다섯 이름은 지웠다. 실행 뷰, 조립, 단계, 다이어그램이 같은 상수와 함수를 쓴다. 두 언어 시험은 위 K1에 있다.
2. **CSV 뷰가 타입을 이름으로 쓴다(충족).** `Grid::converted(&CsvTable, …)`. gate `layers` 통과.
3. **잘린 라벨의 글리프가 칸 안이다(충족).** 창 없는 시험이 기본, +4, -2에서 본다. 고치기 전 실패한 출력은 위 K3에 있다. `DEVICE_LINE`은 거뒀다.
4. **Rows가 견본의 높이이고 다른 트리는 그대로다(충족).** Rows는 1.9 rem(UI 14에서 26.6)이다. 키트 시험이 기본 트리의 1.6 rem을, 단계 시험이 Rows를 본다.
5. **NOTICE.md 두 줄이 코드의 사실과 같다(충족).** 위 K5 시험.
6. **통로 글이 `said`를 쓴다(충족).** 위 K6 시험.
7. **그림(충족).** 모두 `D:\hbstudio-wt\g2\target\uix\shots\`, 다크.
   - 단계 보기(Rows): `uc05-steps-{en,ko}-dark(-zoom+4).png`
   - 원문·CSV 도구 줄: `uc04-source-*`, `uc04-csv-table-*`
   - 실행 패널: `uc07-debug-*`, `uc06-run-settings-*`
   - 높이가 바뀐 곳: `uc01-welcome-*`, `uc04-problems-*`, `uc09-bench-*`, `uc11-conversation-*`
   - 자른 그림은 `D:\hbstudio-wt\g2\target\fu3\`에 있다.
     - `crop-k3k4-steps-en-after.png`
     - `crop-csv-toolbar-en.png`, `crop-source-toolbar-en.png`
     - `crop-run-panel-en.png`, `crop-run-panel-ko-zoom4.png`
     - 짝 그림 `pair-*.png`(왼쪽 앞, 오른쪽 뒤)
   - 전체 장면 비교: `target\fu3\shots-before`(줄 상자만 1 em으로 돌린 같은 트리)와 `shots-a`(1.4 em). en·다크·기본 24장면이다. FU3-UI 때의 그림은 `target\fu3\shots-fu3ui`로 옮겨 두었다.
   - 실행은 시뮬레이션만이다. 입력 합성은 하지 않았다. 띄운 창은 도구가 닫았다. 커밋한 그림은 없다.
8. **핵심 gate PASS(충족).** 기본 설정. 아래 출력.
   - gate가 고르지 않은 UI 크레이트도 따로 돌려 모두 통과했다: `hbs_shell`, `hbs_view_bench`, `command`, `dut`, `explorer`, `monitor`, `packs`, `results`, `review`, `settings`, `welcome`.

## 설계 결정과 이유

- **K3를 키트 상자 안에서 고친 까닭.**
  - 버린 길: 상자는 1 em으로 두고 세로 가림만 푸는 것(Zed의 `UiLabel` 꼴).
    - 글 높이로 정해지는 부모가 `overflow_hidden`이면 그 부모가 1 em에서 다시 자른다. 키트의 트리 이름 칸이 그렇다. gpui는 한 축만 가리는 것도 두 축을 가린다(`Style::overflow_mask`).
    - 그 잘림은 창 없는 시험이 보지 못한다. 뷰 시험은 가짜 글꼴 시스템을 쓴다.
  - 고른 길: 라벨의 상자 자체가 먹을 담는다.
    - 키트 시험이 진짜 글꼴로 「먹 ⊂ 상자」를 보이고, 뷰 시험은 배치만으로 「상자 ⊂ 칸」을 본다.
    - 줄 상자의 값은 견본의 줄 높이(1.4, 쌓은 두 줄 1.25)다. 지어낸 값이 아니다.
  - 24장면을 1 em과 1.4 em으로 찍어 픽셀을 견줬다. 1~2 px 반올림이 아닌 차이는 「변경 요약」 K3에 적은 다섯 곳뿐이다.
- **역할 행.** 견본 `.tl-lane`의 2.4 rem과 `.rn`의 1.25를 따랐다. 이름은 계속 내용 글꼴이다. 크기를 견본의 `--lbl`로 바꾸는 것은 요구 밖이라 하지 않았다.
- **K4는 행마다가 아니라 트리마다다.** `uniform_list`는 행 높이가 하나다. 단계 보기의 원천 둘이 같은 Rows라 둘 다 `Slot`이다.
- **K6.** 끝 사유와 버린 수는 호스트의 두 언어 글(`HostMessage`)로 옮겼다. 머리는 이미 있던 낱말을 썼다.
  - `Dropped`: 통신 오류 / Transport error
  - `StderrDropped`: 에이전트 표준 오류 / Agent stderr
  - 끝: 연결 종료 / Connection closed
  - 표준 오류의 글과 받은 메시지는 상대가 쓴 바이트라 그대로다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2554 file(s) from 72 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 508 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문서는 범위 안에서 사실에 맞췄다.
  - `hbs_plan.md`: 「계획의 낱말」, 544행의 사람 줄
  - `hbs_workspace.md`: 계획 낱말, `scenario_file`의 다시 내보내기, S7-LANG3 줄
  - `hbs_ui.md`: 치수 표의 슬롯 행, 46.18의 `row_height`·`TreeRowHeight`, 코드 행 규칙, 끝의 「꾸러미 FU3-KIT」 절
  - `hbs_view_steps.md`, `hbs_view_source.md`, `hbs_view_diagram.md`, `hbs_view_run.md`
  - `hbs_assist.md`: 통신 고장의 꼴, 새 절 「통신의 사건과 고장의 글」
- 남은 것:
  - 키트 `Table`의 셀은 자기 요소에 1 em 줄 높이를 쓴다(`hbs_ui.md` 99행). 이번 범위(`TruncatedLabel`) 밖이다. 셀의 먹은 기존 시험(`truncated_code_cells_show_every_ink_row_of_underscores_descenders_and_accents`)이 이미 본다.
  - +4 확대의 단계 보기는 Timeline과 Rows가 높아진 만큼 한 화면의 Rows 행 수가 준다(`uc05-steps-ko-dark-zoom+4.png`에서 두 행). 소유자 확인 필요.
  - 견본과의 어긋남 하나는 그대로다. Timeline 역할 이름의 크기가 내용 글꼴이다(견본 `--lbl`).
  - 소유자 확인 필요: 환영 화면, 표지 띠, 권한 카드, 벤치 패널의 몇 px 변화(짝 그림).

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

- `docs/architecture/code-map/app.md`:
  - 163행 `display_words.rs`: `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_CLOCK`을 지운다. 계획 구간의 글은 `hbs_plan::words`이고 `lib.rs`가 `plan_words`로 다시 내보낸다.
  - 194행: 같은 사실.
  - 427행 `label_text.rs`: 줄 상자는 `metrics::LABEL_LINE_HEIGHT`(1.4 em)이고 쌓은 두 줄은 1.25 em이다.
  - 422행 `metrics.rs`: `slot_row_height`, `lane_row_height`, 두 줄 상자 상수.
  - 441행 `list.rs`: `with_lane_rows`.
  - 450행 `tree.rs`: `TreeRowHeight`(`Tree` 1.6 rem, `Slot` 1.9 rem).
  - 549행: 치수 목록에 슬롯 행 1.9 rem, 레인 행 2.4 rem.
  - 690행 `csv_grid.rs`: `Grid::converted`가 `CsvTable`을 받는다.
  - 801·808·814행(다이어그램): `PLAN_POSITION`, `PLAN_CLOCK`의 다시 내보내기가 없다. 낱말은 `hbs_plan::words`의 `POSITION`, `RELATIVE`, `anchored`다.
- `docs/architecture/code-map/pure.md`, `hbs_plan`의 `words.rs` 줄: `POSITION`, `anchored`. 화면의 계획 구간 글은 여기 한 곳이다.
- `docs/spec/functional-spec.md`:
  - 단계 보기 항목: Rows 1.9 rem, Timeline 역할 행 2.4 rem.
  - 대화 항목: 통신 글이 엔진·적합성과 같은 낱말(`said`).
  - 키트: 라벨 줄 상자 1.4 em.
- `docs/manual/README.md` 4115행 근처: 「에이전트 통신 실패」 뒤에 통신의 원문(`· <동작> · <세부>…`)이 붙는다. 「에이전트 응답 없음」 뒤에 끝 사유(`표준 출력이 닫힘` 같은 것)가 붙는다. 통신 끝의 기록 행 낱말은 `표준 입력이 닫힘`, `버린 메시지 / 형식 위반: m / f` 들이다.
- `docs/process/handover.md` 3.4: FU3-PLAN 요청 1~4, FU3-TOOL 요청 2, FU3-ENG 요청 2를 닫는다.

## 리드에게 요청

1. 키트 `Table` 셀의 1 em 줄 높이(`hbs_ui.md` 99행)도 같은 줄 상자로 맞출지 정해 주세요. 지금은 셀이 자기 가림을 쓰고, 기존 시험이 먹을 본다.
2. Timeline 역할 이름의 크기(내용 글꼴, 견본은 `--lbl`)를 견본에 맞출지 정해 주세요.
3. 보고 파일: 쓰기 도구가 하위 에이전트의 보고 파일 쓰기(`target\fu3\report.md`)를 막았습니다. 이 본문을 꾸러미 폴더의 `report.md`로 옮겨 주세요.

REPORT FU3-KIT ce116ec968d6417c3a6bed2f95c043e7d40c8556 gate=PASS

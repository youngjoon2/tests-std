# 마지막 고침의 확인 3. G1~G8
- 본 그림: 57장
  - 앱 47장(커밋 `33110858`의 `target\uix\shots`).
    - 원래 크기로 연 것 24장: uc04-csv-table en-dark·+4, uc04-csv-refused en-dark·ko-light·+4, uc04-source en-dark·+4, uc04-problems +4, uc05-steps en-dark·ko-dark·+4, uc05-diagram en-dark·en-light·ko-dark·+4, uc07-debug en-dark, uc10-monitor en-dark·+4, uc11-review en-dark·+4, uc12-packs en-dark·ko-light·+4, uc09-bench en-dark(N3 대조용).
    - 잘라 쌓거나 화소만 잰 것 23장: 위 장면의 나머지 영어·한국어 × One Dark·One Light, uc04-source −2와 ko +4, uc04-problems 두 장, uc07-debug와 uc10-monitor의 나머지 셋씩.
  - 견본 1장: full-m-csv.
  - 앞 회차에 잘라 둔 그림 9장: `F1crops\`의 csv-tb-en-dark, src-tb-en-dark, src-tb-en-zp4, steps-zp4-center와 `C4crops\`의 csv-tb-en-dark, center-uc04-csv-table-en-light, steps-zp4-left, steps-lanes-en-dark, steps-mid-top-en-dark.
- 코드: `474e40c9..33110858`의 차이를 읽었다(`hbs_ui` table·label_text·tooltip, `hbs_view_source` view·test_format·csv_grid, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_packs`, `hbs_view_conversation` chips, `hbs_view_run` inspection, 조립 시험 두 곳).
- 재는 법: `crop.ps1`과 `ink.ps1`을 썼다. 새로 쓴 도구는 `F3crops\`의 `rows.ps1`(줄별 잉크 윤곽), `vbar.ps1`(막대 손잡이 색 찾기), `stack.ps1`(쌓기)이다. 잘라 낸 그림도 `F3crops\`에 있다.
- 상태별: 고쳐짐 8(G7은 ①③④) · 일부 0 · 그대로 0 · 나빠짐 0 · 뺌 1(G7②). 새 주요 4: fix-6이 만든 것 둘(N1, N2), 앞에서 놓친 것 둘(N3, N4).

## G 번호마다
| G | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| G1 | 고쳐짐 | (거부 표 `duts ecu_a ecu_b`: 밑줄이 기준선(y 329) 아래 y 331에 두 칸 다 있다. 그 아래 y 332~340은 비어 있다. 편집기의 같은 줄(y 374/376)과 잉크 모양이 화소까지 같다. `step Start the target`의 p·g 꼬리도 두 줄(y 358~359)로 편집기와 같다. 변환 표 `flag=false`의 g는 닫힌 꼬리까지 있다. 네 그림이 같다(`F3crops\refused-orig-stack.png`, `csv-cells-stack.png`). +4에서는 `flag`·`pulse`·`;` 꼬리와 `import`·`setup…`의 p가 다 보인다. 다른 곳: Inspect·모니터 `"BOOT ecu_a"`의 밑줄(네 그림씩, +4), 다이어그램 사슬 `step`·`probe.go`, 단계 Rows `probe.go`·`expect uart.line`, 검토 비교 줄, Command 값 `$dut.var.boot_banner`. 화소 시험은 키트 `truncated_code_cells_show_every_ink_row_of_underscores_descenders_and_accents`(`_ g p é`, 세 크기 조합)다. 칸 밖의 UI 글 한 곳은 새 주요 N3) | uc04-csv-refused ×4·+4, uc04-csv-table ×4·+4, uc07 ×4, uc10 ×4·+4, uc05-diagram, uc05-steps, uc11-review, uc04-source |
| G2 | 고쳐짐 | (잉크 사이 간격, 도구 줄/상태 표시줄. 기본: 아이콘→수 6/6 px, 수→다음 아이콘 19/19 px. −2: 4/4, 17/17. +4: 7/7, 24/24. 한국어와 One Light도 5~6/6, 19~20/19다. 진단 수→팩 아이콘은 기본 19 px, +4 24 px로 항목 간격이다. 팩 아이콘→이름은 4 px로, 같은 그림의 `ⓘ No active run`(4 px)과 같다. 다만 G2를 고치며 생긴 둘: N1, N2) | uc04-source ×4·±, uc04-csv-table ×4·+4, uc04-csv-refused ×4·+4, uc04-problems ×2·+4, uc05-steps·diagram |
| G3 | 고쳐짐 | (`setup`, `Boot banner and current`, `Marker in RAM`이 굵다. 네 그림과 +4(`Boot banner a…`)가 같다. 같은 그림의 보통 굵기 `Boot banner and current`(Run 열)와 견주면 줄기가 더 차 있고, 잉크 폭은 63·41 px 대 61·39 px다. 카드 제목과 같은 굵기 단계다) | uc05-steps ×4·+4 (`F3crops\steps-rail-en.png`, `steps-rail-ko.png`) |
| G4 | 고쳐짐 | (+4에서 `text=;count=0;flag=false`가 Params 칸 안에 끝까지 보이고 g 꼬리도 있다. 표 아래 가로 막대가 있다. 칸 너비는 표를 준비할 때 현재 내용 글꼴로 잰다(`csv_grid.rs` `min_width_rem`). 확대·축소하면 `observe(appearance)`로 다시 잰다) | uc04-csv-table +4 (`F3crops\csv-zp4-params.png`) |
| G5 | 고쳐짐 | (+4 정보 구역 오른쪽에 막대가 있다: 손잡이 x 1020~1024, y 326~473, 칸 끝은 약 505다. 첫 화면은 일곱 항목 가운데 넷이고, 손잡이 길이가 아래에 한 줄쯤 더 있음을 보인다. 끝까지 내린 그림은 없다. 시험은 `scrolling_the_narrow_information_pane_reveals_the_last_legend_item`이다) | uc05-diagram +4 (`F3crops\diag-zp4-center.png`) |
| G6 | 고쳐짐 | (손잡이가 있다. 팩 상세: 기본 x 1103~1105, y 165~552. +4 y 355~391. One Light `#B6B6B9`, 한국어도 같다. 단계 레일: 기본 x 493~495, y 87~435. +4에도 있다. 단계 Details: +4 y 112~368. 기본은 넘치지 않아 막대가 없다. 다이어그램 사슬: +4 y 229~258) | uc12-packs ×4·+4, uc05-steps ×4·+4, uc05-diagram +4 |
| G7 | ①③④ 고쳐짐 · ② 뺌 | (① +4 CSV 도구 줄에 `e…`가 남는다(x 532~549). 그 뒤에 `Product location (unverified)`가 온다. ③ `chips.rs`가 `"{}줄"`, `"{}–{}줄"`이고, 시험과 조립 시험이 `4–5줄`을 본다. ④ `inspection.rs` 209가 `HeldBy::Test`를 `test`로 쓰고, 두 시험이 `· test ·`를 본다. ③④는 그림이 없다. ②는 판정하지 않았다) | uc04-csv-table +4, 코드 |
| G8 | 고쳐짐 | (단계: `DetailPhrase::new`가 덩이를 정한다. 이것은 `Built::new`(view.rs 565, `background_spawn` 안)와 `slots::build`에서 부른다. render의 `detail_phrase`는 덩이를 그리기만 한다. 다이어그램 띠: `Layout::build`(view.rs 576, 백그라운드)가 `caption_parts`를 만들고, render는 그것을 쓴다. 지금의 규칙(숫자+시간 단위, 마지막 `, ` 뒤의 상태 문구, 첫 ` · ` 앞의 배지)은 보고의 「설계 결정」에 있다. 그림: +4 `3 s`, `Unknown (device action)`, ko `모름(장비 동작)`이 한 덩이다. render 안에 남은 다른 자르기는 새 주요 N4) | uc05-steps +4·ko-dark, uc05-diagram +4·ko-dark, 코드 |

## 새 주요
| 번호 | 장면 | 무엇 | 견본 또는 판정 | 앱 |
|---|---|---|---|---|
| N1 | uc04-csv-table en-dark, en-light (기본 크기. fix-6이 만들었다) | 문서 도구 줄의 경로가 `tests › action-event.h… › 1`로, 팩 이름이 `ex…`로 줄었다. 그런데 경로 끝(x 430)과 진단 수(x 615) 사이 184 px가 비어 있다. 앞 회차에는 경로와 `example`이 다 보였다(`C4crops\center-uc04-csv-table-en-light.png`, `F1crops\csv-tb-en-dark.png`). 한국어는 상태 낱말이 짧아 온전하다. 코드: fix-6에서 경로와 진단 수를 `flex_basis(32 rem)`과 `flex_wrap`의 무리로 묶었다(`hbs_view_source/src/view.rs` `path_counts`). 시험 `a_zoomed_toolbar_yields_path_space_before_the_pack_state`는 +4의 337·400·500 DIP에서 이름이 10 px 이상인지만 보므로, 자리가 남는데 줄어드는 것은 잡지 못한다 | 견본은 `tests › pulse.hbt`가 온전하다. 계약 `hbs_view_source.md`: 「좁아지면 팩 이름을 먼저 줄인다」. 기본 폭은 좁지 않다 | 빈자리 옆에서 줄어든 경로와 `ex…`(`F3crops\csv-tb-en-dark.png`, `toolbar-stack.png` 첫 두 줄) |
| N2 | 문서 도구 줄이 있는 +4 그림: uc04-source en·ko, uc04-csv-refused, uc04-problems, uc05-steps, uc05-diagram, uc10-monitor (fix-6이 만들었다) | 검증된 팩의 큐브 아이콘이 9×9 px로 눌렸다. 옆 진단 아이콘은 15 px이고, CSV +4의 미검증 큐브는 13 px다. 기본 크기에서는 10 px로 미검증 큐브(10 px)와 같다. fix-5의 +4에서는 다른 아이콘과 같은 크기였다(`F1crops\src-tb-en-zp4.png`). 한눈에는 `.hbt` 앞의 점처럼 보인다. 코드: 이 표시는 `others`에 들어가 `min_w_0`로 줄어들 수 있는데, 옆 무리의 기준 폭이 32 rem으로 커졌다 | 소유자 지적 ③(확대에서 사라지거나 잘리지 않는다), J56. AGENTS 2절 8(검증 수준을 드러낸다). 도구 줄에서 검증된 팩을 알리는 표시는 이 아이콘 하나다 | 점처럼 작은 큐브(`F3crops\src-tb-en-zp4.png`, `refused-zp4-toolbar.png`) |
| N3 | uc05-steps 네 그림 (앞에서 놓쳤다. fix-4 그림 `C4crops\steps-mid-top-en-dark.png`에도 있다) | Timeline 역할 이름 아래 장치 낱말 `supply`의 아랫줄이 잘린다. p와 y의 꼬리가 기준선(y 258) 아래 한 줄(y 259)뿐이다. 같은 보조 크기의 `supply`(uc09-bench 벤치 패널)는 두 줄(y 317~318)이다. `inspect`(uc12)와 같은 레인의 `debugger`도 두 줄이다. 크게 보면 `y`가 `v`처럼 보인다(`F3crops\steps-supply-en-dark.png`). +4에서는 두 줄이 보인다. 그리는 곳은 `hbs_view_steps/src/view.rs` 1699~1701 `TruncatedLabel ... .secondary()`다 | J65 「어느 칸도 글자의 위아래를 자르지 않는다. 꼬리가 원문 그대로 보여야 한다」(정직성 2). 차이는 1 px다 | 꼬리가 짧은 `supply` |
| N4 | 코드만(그림에는 지금 드러나지 않는다. fix-6 전부터 있다) | render 안에서 글을 잘라 덩이를 정하는 곳이 둘 남았다. ① `hbs_view_diagram/src/view.rs` 1173: 한국어 Selected의 표시 글을 `m.label.split_whitespace()`로 낱말마다 줄 바꿀 덩이로 나눈다. 단계의 규칙과 달리 `3 s`가 `3`과 `s` 두 덩이가 된다. ② `hbs_view_steps/src/cards.rs` 356: 레일 블록 머리를 `g.rsplit_once(" · ")`로 이름과 줄 번호로 나눈다 | J67 「줄을 바꿀 덩이는 스냅샷을 만들 때 한 번 정하고 render는 그리기만 한다」, AGENTS 11절. G8의 줄은 두 곳(단계 Details, 다이어그램 띠)만 이름 붙였으므로 G8은 고쳐짐으로 적었다. ②가 J67에 드는지는 주도 세션이 판정할 일이다 | render 안의 `split_whitespace`, `rsplit_once` |

## 새 경미(묶어서)
- +4 CSV 도구 줄이 두 줄이 됐다. 경로 줄의 잉크가 y 77에서 시작해, 탭 줄 끝(y 75) 바로 아래 2 px에 붙는다. 진단 수 줄은 y 94~108이다. 겹치지는 않지만 빽빽하다(`F3crops\csv-zp4-toolbar-left.png`). 원문·거부·문제 +4의 경로는 `te… › boot… ›`가 됐다(fix-5 `boot.h…`). `te…` 뒤의 넓은 틈은 그대로다.
- 한국어 단계 Details의 계획 글이 `· 길이 3 s (동작 지령부터`처럼 `·`로 시작하는 줄을 만든다. fix-6 전의 규칙을 옮긴 것이다. 다이어그램 Selected(One Light)는 `Length`에서 줄을 바꾸고 `3 s`는 다음 줄에 함께 온다.
- G5: 막대는 있지만 +4 첫 화면에는 여전히 범례 넷만 보인다(J57은 맞다).

## 확인하지 못한 것
- 스크롤한 상태: 다이어그램 +4 정보 구역의 마지막 범례, 팩 상세와 단계 레일·Details의 아래 끝은 그림이 없다. 막대가 있다는 것만 봤고, 닿는 것은 시험 이름으로만 봤다.
- G7③④는 그림이 없어 코드와 시험으로만 봤다. G7②는 빼기로 해서 보지 않았다.
- 한국어와 One Light의 +4는 없다(원문 ko +4 말고).
- N1과 N2의 원인은 코드를 읽고 짐작했다. 배치 값을 재지는 않았다. N3은 그 레인 행의 무엇이 1 px을 자르는지 코드로 가리지 못했다.
- 모든 장면의 `TruncatedLabel` 보조 글을 다 훑지는 못했다. N3과 같은 자름이 다른 고정 행에도 있는지는 맡은 장면에서 꼬리 있는 낱말만 봤다(`debugger`, `inspect`, `Proportional`은 온전하다).

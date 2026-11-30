# FU3-FIX-B 보고
- rev: 21 | package: FU3-FIX-B | status: done
- branch: pkg/FU3-FIX-B | commit: c4ce15c7e8ee683302a9800c1950b8964398610a | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지 본문이다. 주도 세션이 `crop-csv-toolbar-en-dark-zoom4.png`로 B-F1의 고침(진단 수가 경로 아래 줄로 내려가 겹치지 않음)을 눈으로 확인했다.

## 변경 요약
항목마다 고침 또는 이의, 근거, 확인한 시험과 그림이다.
- 「고치기 전 실패」는 고치기 전 코드(시험이 찾는 선택자만 더한 것)에서 새 시험을 돌린 결과다.
- C 항목은 리뷰가 이름 붙인 변이를 잠깐 넣고 돌린 결과다. 넣은 변이는 모두 되돌렸다.

- **B-F1(J86), 고침.** 원문·CSV 도구 줄.
  - 진단 수는 경로·범위 오른쪽 같은 줄에 남는다.
  - 최소 너비의 경로·범위와 진단 수가 팩 항목 옆 한 줄에 들지 않으면, 진단 수가 경로 아래 줄 오른쪽으로 내려간다. 최소 너비는 범위가 있으면 5.1 rem, 경로만이면 3.6 rem이다. 범위가 있든 없든 같은 규칙이다.
  - 경로 무리의 flex basis는 최소 너비이고 overflow는 `Clip`이다. 진단 수는 잘리지 않고 팩 항목 밑으로 가지 않는다.
  - 범위 라벨은 `stacked()`(1.25 em), 진단 수 줄은 0.85 rem다. 두 줄의 합은 1.94 rem으로 도구 줄 높이 2 rem에 든다.
  - 시험: `tests/part2/strip.rs`의 `the_counts_stay_whole_and_apart_from_the_pack_beside_a_scope`. 범위 있음, 미검증 팩, +4·기본·UI 12, 두 언어, 한 줄 모양과 두 줄 모양을 본다.
  - 고치기 전 실패: `English Some((18, 19)) at 405px: the count … is under the pack's items …`.
  - 계약: `hbs_view_source.md` 「도구 줄의 자리」에 방법과 남은 한계를 적었다.
  - 그림: `crop-csv-toolbar-{en,ko}-{dark,light}-zoom4.png`. +4 영어는 두 줄로 진단 수가 온전하고, 한국어는 한 줄이다.
- **B-F2(J87), 고침.** 덩이가 잘리면 툴팁에서 온전한 글을 읽는다.
  - 툴팁이 있는 곳: 단계 Details의 계획 줄과 읽기 줄, 다이어그램 Selected의 표지마다, 다이어그램 머리 띠(`axis_caption`).
  - 툴팁은 잘렸을 때만이 아니라 늘 있다. render 안에서 재지 않기 위해서다.
  - 시험: steps `a_cut_plan_chunk_keeps_the_whole_line_in_its_tooltip`(+4 영어 760 px, 덩이가 칸보다 넓음을 먼저 확인), diagram `the_selected_words_and_the_head_keep_their_whole_line_in_a_tooltip`.
  - 고치기 전에는 툴팁이 없어 실패했다.
- **B-F3, 고침.** `prepare_chip_strip`은 다시 재는 동안 앞의 칩을 둔다. 첨부가 하나도 없게 될 때만 줄을 곧바로 비운다.
  - 시험: `the_attachment_strip_keeps_its_chips_and_follows_the_language_and_the_size`.
  - 고치기 전 실패: `the chips while they are measured`.
- **B-F4, 고침.** `strip_rows_in`이 `pack_note_text_in`으로 글을 짓는다.
  - 시험: `each_pack_state_has_its_word_or_none`을 넓혔다. 팩 상태마다 띠 항목의 글, `pack_note_text`, `item_note`가 같은지 본다.
  - 동작이 바뀌지 않는 정리라 고치기 전에도 통과한다. 앞으로 두 글이 갈라지는 것을 잡는다.
- **J80의 2, 고침.** 키트에 `TruncatedLabel::code_label()`(`LabelRole::CodeLabel`: 코드 글꼴, 본문 크기 = 견본 `--lbl`)을 더했다. Timeline 역할 이름이 이것을 쓴다.
  - 시험: `the_device_word_under_the_last_role_keeps_its_descenders`.
  - 고치기 전 실패: `UI 14: the line box of `main` is 19px, not the label size's`.
- **J81의 1, 고침.** 프로젝트 범위의 층 요약 행에서 ` · 현재`를 뺐다(`layer_row_text`). 낡으면 ` · 낡음`이 붙는다. 툴팁 전문은 그대로다.
  - 시험: `fx_prj.rs`의 `the_project_section_shows_the_report_apart_from_the_open_documents`에 단언을 더했다.
  - 변이(현재 낱말을 되살림)에서 실패했다.
- **C-F2, 고침.** 시험이 실제 DUT 문서를 연다(`Documents::open`). 뷰가 배경에서 읽고 재며, 크기 14→18에서 다시 잰다.
  - 변이 「키를 재지 않음」: `130px for 264.6px at UI 14`로 실패.
  - 변이 「크기가 바뀔 때 다시 읽지 않음」: `266px for 340.2px at UI 18`로 실패.
- **C-F11, 고침.** `convert`의 결과를 손 CSV 파일과, 거부를 손으로 쓴 `Refusal`(줄, 원문, 이유, 두 언어 상세)과 견준다.
- **C-F12, 고침.** 이유 줄마다 선택자 `pack-permission-reason-{n}`을 달았다. 같은 이유면 한 줄인지 본다. 변이에서 `the same reason is shown twice`로 실패.
- **C-F13, 고침.** Count, Accent, Note를 단언한다. 변이 「Accent→Note」, 「시험 수 Count→Note」에서 실패.
- **C-F14, 고침.** 새 시험 `a_step_repeated_across_tests_gives_each_page_its_own_verdict`(두 테스트가 같은 `StepRef`). 변이 「skip 셈 없음」에서 `left [[21]] right [[26]]`로 실패.
- **C-F15, 고침.** 기존 시험의 주석을 실제로 잡는 것으로 좁혔다. 새 시험 `a_measured_tree_counts_its_undrawn_rows_at_their_declared_height`.
  - 변이 「`set_source`의 추정을 트리 높이로」: `6752.8 vs 7980 at UI 14`로 실패.
  - 변이 「글꼴이 바뀐 뒤 추정을 트리 높이로」: `8671.2 vs 10260 at UI 18`로 실패.
- **C-F16, 고침.** 막대 아래의 동작을 활성 횟수를 세는 명령으로 바꿨다. 누른 점이 그 명령 위인지 먼저 확인하고, 누른 뒤 횟수가 0인지 본다. 변이는 돌리지 않았다(키트 스크롤 막대를 바꿔야 한다).
- **C-F17, 고침.** B-F3와 같은 시험이다.
  - 변이 「관찰자의 다시 재기 제거」: `Base revision r7`이 그려지지 않아 실패.
  - 변이 「크기 조건 제거」: 칩 글이 겹쳐 실패(312 > 241.5).
- **C-F22, 부분 고침과 요청.**
  - 공개 fixture는 여전히 `Registry::build`를 쓴다. CSV 지도를 가진 레지스트리를 짓는 공개 길이 그것뿐이다.
  - 대신 고정 시험 `the_hand_pair_s_registry_holds_the_fixture_s_hand_values`가 레지스트리의 값을 손 값과 견준다: 문제 없음, 팩, 동사의 세 인자와 기본값, 사건, CSV 명령 셋.
- **C-F24, 고침.** 뷰 시험의 입력(손 `CsvTable`, 손 `Refusal`)과 기대 글을 모두 손으로 썼다.
- **D-F2, 고침.**
  - `hbs_view_steps.md`: 없는 시험 이름을 지금 시험으로 바꾸고 「뒤에 바뀜」을 달았다. 빗금 라벨을 전문으로 맞췄다.
  - `hbs_view_diagram.md`: 빗금 라벨을 전문으로 맞췄다.
- **D-F3, 고침.** `scenario-csv.md` 39행의 괄호를 방향마다 적었다.
  - .hbt→CSV에서 CSV 꼴이 없는 줄: 대응 없음.
  - CSV→.hbt에서 선언되지 않은 명령: 풀리지 않음.

## 수용 기준별 근거
1. 위 항목마다 고침과 시험이 있다.
   - 고치기 전 실패를 직접 확인한 것: B-F1, B-F2, B-F3, J80의 2.
   - J81의 1과 C 항목은 이름 붙인 변이를 넣어 실패를 확인했다.
   - 예외: B-F4(동작 변화 없음), C-F16(변이를 돌리지 않음), C-F11·C-F22·C-F24(손 값 대조).
2. 그림: 장면 32장을 다시 찍었다. uc04-csv-table, uc05-steps, uc05-diagram, uc04-problems를 두 언어, 두 테마, 0·+4로 찍었다.
   - 원본은 `D:\hbstudio-wt\g2\target\uix\shots\`, 자른 그림은 `D:\hbstudio-wt\g2\target\fu3\`다.
   - 프로젝트 범위 문제 패널의 장면은 없다(시험으로 닫음).
   - 남은 창이나 프로세스는 없다.
3. 핵심 gate PASS. 첫 gate는 새 시험의 clippy `type_complexity`로 떨어졌고, 타입 별칭으로 고친 뒤 PASS다.

## 설계 결정과 이유
- **J86의 방법은 줄 바꿈이다.**
  - 팩 낱말을 아이콘만 남기는 길은 상태 낱말을 숨긴다. 그래서 J34와 부딪힌다.
  - 진단 수는 경로 아래 줄 오른쪽에 둔다.
  - `hbstudio`의 +4 CSV 시험도 그대로 통과한다.
- **범위가 없을 때도 같은 규칙이다.**
- **툴팁은 늘 붙인다.** 잘렸을 때만 붙이려면 render 안에서 재야 해서다.
- **J81은 프로젝트 범위의 행 글만 바꿨다.** 툴팁 전문은 발견 행의 툴팁과 같은 규칙이다.
- **칩 줄은 재는 동안 앞의 칩을 보인다.** 지운 첨부가 재기가 끝날 때까지 잠깐 보일 수 있다.

## gate 출력
```
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2617 file(s) from 76 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 500 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **J86의 「늘」 한계.**
  - 이 한계가 생기는 때: 도구 줄이 최소 경로·범위와 팩 항목 최소 너비의 합보다 좁을 때. +4 영어에서는 404 DIP 아래다.
  - 그때는 줄의 앞부터 가려진다. 경로가 먼저 가려지고, 더 좁으면 진단 수의 왼쪽도 가려진다.
  - 계약 문서에 그 한계를 적었다.
- 툴팁 그림은 찍지 않았다(포인터가 필요하다). 프로젝트 범위 장면도 없다.
- C-F22는 부분 고침이다. C-F16은 변이를 돌리지 않았다. B-F4 시험은 동작 변화가 없어 고치기 전에도 통과한다.

## 의존성과 lock 변경
없음

## 문서에 고칠 것
- `docs/manual/README.md`
  - 1487행 부근(프로젝트 범위): 층 요약 행은 `{층}: 문제 {n}, 경고 {n}, 풀리지 않음 {n}, 힌트 {n}`이다. 낡으면 ` · 낡음`이 붙고, 현재 보고에는 `현재`가 없다.
  - 710·719행 부근(편집기 도구 줄): 자리가 모자라면 진단 수가 경로 아래 줄 오른쪽으로 내려간다. 범위가 있든 없든 같다.
- `docs/spec/functional-spec.md`
  - 923행 부근: 프로젝트 범위 층 요약 행을 위와 같이.
  - 1358행 부근: 진단 수의 두 줄 규칙과 404 DIP 한계.
  - 789행 부근: 잘린 계획 덩이의 툴팁, Timeline 역할 이름의 라벨 크기, 다이어그램 Selected와 머리 띠의 툴팁.
- `docs/architecture/code-map/app.md`
  - `hbs_ui`의 `tooltip.rs`·`label_text.rs`: `TruncatedLabel::code_label`, `LabelRole::CodeLabel`.
  - `hbs_view_source`의 `view.rs`: J86 규칙, `clipping`, 최소 너비 basis.
  - `hbs_view_problems`의 `project_rows.rs`·`rows.rs`: `layer_row_text`, 현재 낱말 없음.
  - `hbs_view_conversation`의 `chip_strip.rs`: 다시 잴 때 앞의 칩을 둔다.
  - `hbs_view_steps`·`hbs_view_diagram`의 `view.rs`: 잘린 덩이의 툴팁.

## 리드에게 요청
1. **C-F22.** `hbs_catalog` fixtures에 CSV 지도를 가진 손 조립 레지스트리 생성자가 필요하다(범위 밖).
2. **J86의 한계 너비(+4 영어 404 DIP 아래).** 그때 팩 낱말을 아이콘만 남기게 할지 정해 주세요.
3. **프로젝트 범위 문제 패널의 장면.** `crates/hbstudio/examples/uix`에 더하는 일이다(범위 밖).

REPORT FU3-FIX-B c4ce15c7e8ee683302a9800c1950b8964398610a gate=PASS
# S1-G1a 수정 전달
- package: S1-G1a | reviewed_commit: 93016f79e50c4f0a112b4ac860d27868dcc82100

별도 검토가 없는 꾸러미다(ADR 0026). 보고서의 "리드에게 요청" 1과 2는 계약의 결함이다. 주도 세션이 받아들였다(`packages\S1-CG\decisions.md` 10절). 이 회차가 그 계약 변경을 함께 한다.

## 고칠 결함

F1 [차단] `crates/hbs_ui/tests/surface/editor.rs`, 시험 `a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset`. 어긴 것: 계획 1.3절 IME 묶음("후보 경계는 첫 paint 전에는 `None`, 그 뒤에는 보기 영역 안").
   실패 방식: `Harness::new`가 한 프레임을 그린 뒤에 빈 `EditorFrame`과 `caret_bounds(0) == None`을 단언한다. 첫 paint에서 경계와 줄과 캐럿을 기록하는 올바른 위젯은 언제나 실패한다. 기대: 이 시험의 단언이 올바른 위젯에서 성립하고, "첫 paint 전에는 후보 경계가 없다"는 성질은 어딘가에서 계속 시험된다.

F2 [차단] `crates/hbs_ui/src/fixtures/cases.rs`, 사례 `"paste: LF in the clipboard into a CRLF row"`. 어긴 것: 붙여넣기 뒤의 캐럿은 넣은 글의 끝이다(다른 붙여넣기 사례와 같다).
   실패 방식: `"ab\r\n"`의 1에 `"x\r\ny\r\nz"`(7바이트)를 넣으면 넣은 글의 끝은 8인데, 사례는 끝의 선택과 요청의 선택을 `c(9)`로 적었다. 기대: 둘 다 `c(8)`.

F3 [경미] `crates/hbs_ui/NOTICE.md`. 어긴 것: LC-3(gpui 예제와 소스에서 온 파일마다 출처 줄). `NOTICE.md`는 이 꾸러미의 범위라서 S1-G1b(병합됨, main `324c765`)가 쓴 파일의 줄이 빠져 있다.
   실패 방식: 주도 세션이 main(`324c765`)을 이 가지에 병합했다(`4e227e6`). 그래서 이제 이 가지에 `src/picker.rs`, `src/table.rs`, `src/tree.rs`, `src/modal.rs`(더한 upstream), `src/tabs.rs`(더한 upstream), `examples/gallery/{picker,table,tree,modal,tabs}.rs`가 있는데 그 출처 줄이 `NOTICE.md`에 없다. 넣을 줄은 `D:\hbstudio-wt\coord\packages\S1-G1b\report.md`의 "리드에게 요청" 1의 표다. 기대: 그 줄들이 `NOTICE.md`에 있다.
eport.md`의 "리드에게 요청" 1의 표다. 기대: 그 줄들이 `NOTICE.md`에 있다. 이 결함을 고치려면 먼저 main(`324c765`)을 이 가지에 병합한다(git merge. 충돌이 나면 멈추고 보고한다).

## 그 밖

- 보고서의 "계약과 다른 점" 1~10은 모두 받아들였다(결정 10절). 고칠 것이 없다.
- 고친 뒤 핵심 gate를 통과시키고 `report.md`를 새로 쓴다.

## 범위

`scope.txt`의 base를 `324c765`(이 가지에 들인 main)로 옮기고 두 줄을 더했다: `path crates/hbs_ui/tests/surface/editor.rs`, `path crates/hbs_ui/src/fixtures/cases.rs`. 이 두 파일에서는 F1과 F2만 고친다.

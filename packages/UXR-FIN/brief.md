# UXR-FIN 언어 후속과 물결 2의 경미 후속 (Opus, G 차선)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`를 끝까지 읽는다.
- **worktree와 base.** 띄우는 글과 범위 파일에 있다.
- **같은 때.** UXR-C3(n 차선, 문서만)가 `docs/spec/ux.md`, 용어집, 요구 문서를 고친다. 이 꾸러미는 그 셋을 고치지 않는다. 그 문서에 고칠 줄이 생기면 「문서에 고칠 것」에 적는다.
- **원천.** 판정 파일의 UXR-L3 판정(요청 1~4), UXR-RUN2 별도 검토의 경미 F1·F2와 아이콘 줄, UXR-NAV의 남은 둘. 원문은 조율 가지의 `packages/UXR-L3/report.md`, `packages/UXR-RUN2/review.md`, `packages/UXR-NAV/report.md`.

## 목표

1. **원문 지적의 필드를 닫는다(L3 요청 1).** `Diagnostic`의 필드를 공개로 두지 않고, 제품이 지은 지적은 두 언어 짝, 원문은 타입이 드러내는 모양으로 한다. 필드에 묶인 곳(`hbs_view_command` `tests/form/editing.rs`, `hbs_view_source` `tests/part2/fx_gen_w2.rs`, `hbs_view_steps` `tests/steps/mod.rs`, `hbs_view_problems` `tests/problems/fx_ui1b.rs`, `hbs_files` `tests/registry_load/mod.rs`, `hbs_wire` `src/knowledge/static_input/device.rs`, `hbs_workspace` fixture의 한국어만 든 손 지적 둘)을 함께 고친다. `hbs_wire`는 읽는 자리 하나만 고친다(바이트는 바꾸지 않는다). 모양은 `hbs_schema.md` 2·9.2절에 적는다.
2. **표지 없는 시스템의 글(L3 요청 2).** `BARE_SYSTEM_TEXT_PLACES`의 여덟 파일(뷰 다섯의 일곱 파일과 `hbs_workspace` `analysis.rs`)을 `system_text_in`의 꼴로 옮기고, 옛 이름(`io_text_in`과 짜인 옛 함수)을 지운다. 손 목록이 비고, 표지 없는 자리가 다시 생기면 시험이 실패한다.
3. **`hbs_transport`의 `hbs_schema` 의존(L3 요청 3).** 의존을 더해 선언의 표지를 읽게 하고 `WRITES_MARKERS`를 비운다. 계층 규칙(`AGENTS.md` 5절, `tools/policy/layers.json`)이 허락하는지 먼저 본다. 허락하지 않으면 하지 않고 보고한다. 매니페스트와 lock이 바뀌면 `tools\vendor.ps1`과 `tools\third-party.ps1`의 차례(`docs/process/lead.md` 4절)를 따른다.
4. **`hbs_assist` 통로 오류 글(L3 요청 4).** `operate/link.rs`·`peer.rs`의 `system_text`가 운영체제 글과 `{:?}` 꼴을 한 글로 두 언어에 싣는 것을 짝과 원문 표지로.
5. **경미 둘(UXR-RUN2 검토 F1·F2).** 벤치에서 실패한 것만 다시 실행이 줄과 이름을 확인 창에 넘기는 조립의 자리를 지키는 시험. `test` 줄 표지의 툴팁이 상태가 바뀐 뒤에도 옛 글을 보이지 않게.
6. **탐색 판정의 `찾는 중` 아이콘**은 `ux.md` 3절 표의 `Search`(판정).
7. **UXR-NAV의 남은 둘.** 빠른 수정 `선언된 이름에서 고르기…`(후보가 있을 때만 켜짐, 한 번의 편집으로 이름만 바꿈, 사람이 고름), 상태 표시줄의 줄·열 항목을 눌러 줄로 가기.
8. **작은 것.** `hbs_ui` `examples/gallery/table.rs`의 `{} B`, `fixtures/README.md`의 `hbs-messages 2` 줄(L3 「문서에 고칠 것」).
9. 바뀐 크레이트 계약 문서를 코드에 맞춘다.

## 수용 기준

1. 목표마다 그것을 보는 시험이 있고 보고에 적는다. 새 시험마다 잡을 변이 하나를 이름 붙인다.
2. 언어 원본 시험의 손 목록(`BARE_SYSTEM_TEXT_PLACES`, `WRITES_MARKERS`, `DOORS`의 화면 밖 몫)이 줄거나 비고, 되살리면 실패한다(변이로 확인).
3. 핵심 gate PASS. 의존이 바뀌었으면 `tools\test-gate.ps1` PASS.

## 범위 밖

- `docs/spec/ux.md`, 용어집, 요구 문서(UXR-C3), 이름 붙은 한계의 크레이트(`hbs_wire`의 읽는 자리 하나 말고).

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-FIN <커밋> gate=PASS|FAIL`.

## 덧붙임 (UXR-WORK에서)

10. **탭 전환기와 다른 탭 닫기.** `shell.tab.switcher`(Ctrl+Tab, 최근 사용 차례), `shell.tab.switcher_back`(Ctrl+Shift+Tab), `shell.tab.close_others`(Ctrl+Shift+Alt+T, 저장 안 된 탭은 창 닫기와 같은 「모두 저장」 확인). `ux.md` 2.1.1절과 ADR 0071 결정 5. Ctrl을 뗄 때의 확정이 창 없는 시험에서 안 되면 보고한다. Help 키 목록의 `아직 없음`이 모두 사라진다.
11. **재진입 패닉.** UXR-WORK의 gate 한 번에서 `hbstudio` `lang::commands::the_run_more_menu_gives_stop_and_rerun_the_buttons_reasons`가 「Shell을 고치는 중에 읽음」으로 패닉했다(재현 안 됨). 어느 길이 셸을 고치는 동안 셸을 읽는지 찾고, 그 차례를 결정적으로 만드는 시험과 함께 고친다. 찾지 못하면 근거와 함께 보고한다.


## 덧붙임 (main 전체 gate 실패, 먼저 할 것)

0. main `df27b1cb2a7574a83b1ae5d4465494920f4ed0ff`(UXR-WORK 병합)의 전체 gate가 `hbs_cli` `language_sources::the_systems_text_is_bare_only_in_the_listed_views`에서 실패한다: UXR-WORK의 새 `crates/hbstudio/src/assembly_work.rs`가 표지 없는 시스템의 글을 쓴다(손 목록에 없는 아홉째 자리). 목표 2와 같은 일이다. 이것을 먼저 고치고 커밋한다. 목표 2를 끝내면 손 목록이 비므로 이 자리도 함께 닫힌다.


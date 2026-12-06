# UXR-NAV 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-NAV | status: blocked(남은 둘은 UXR-FIN) | commit: c36ffda5a149d4a6e62f3c416e3c5df92613bd83 | gate: PASS

- 선언으로 가기 F12: `hbs_plan::name_uses`·`declared_names`(`declare.rs`, 결합기 이름 공간 그대로), `hbs_workspace::Analysis::declaration`, 후보 찾기(선언의 차례, `알 수 없음 · {이름}`), 프로필 없으면 `쓸 수 없음(DUT 프로필을 고르지 않음)`과 다음 동작. 상속 값은 조상 파일의 줄.
- 쓰는 곳 찾기(Shift+Alt+F12): `ProjectSearch::find_references`, 결합이 이은 줄만, 고치면 `낡음`, 몰래 다시 돌지 않음, [다시 찾기].
- 프로젝트 찾기(Ctrl+Shift+F)와 「찾기」 패널(`hbs_view_explorer::SearchView`): 글자 그대로·대소문자 하나, 배경, 멈출 수 있음, 읽지 못한 파일은 이유와 함께 셈, 상한 2000줄·500파일과 `더 있음`, 가상화 트리, `TreeLabelStyle::Matched`. 찾기 막대 규칙을 `hbs_workspace::literal_matches`로 옮김.
- 줄로 가기 Ctrl+G, 파일 찾기 `이름:줄`, 테스트로 가기 Ctrl+T, `NavTarget::Position`(글에 없는 자리는 깎지 않고 거절).
- 위치 이력 Alt+Left/Right(상한 100, 새 이동은 앞 목록 비움, 폴더 바꾸면 비움).
- 들여쓰기 안내선(토큰 `editor.indent_guide`·`editor.indent_guide_active`, 보이는 줄만, 캐럿 블록 활성색, 200줄 찾기 한도).
- 묶음 C 명령 여덟 등록(남은 미등록 9는 묶음 E).
- 시험: `hbs_plan` `declare::*`, `hbs_workspace` `search::*`, 셸 `finder::*`, 탐색 패널 시험, `hbstudio` `uxr_nav::*` 셋, 키트 `guides::tests`·`indent_guides_follow_…`. 표의 변이는 보고 원문.
- 남은 것: 빠른 수정 `선언된 이름에서 고르기…`(새 `FixState` 갈래, 원문 뷰 메뉴 항목, 조립의 이름 바꾸기), 상태 표시줄 줄·열 항목을 눌러 줄로 가기(`Slot::Caret`에 누르기). GUI 그림 없음.
- 문서에 고칠 것: 기능 사양서(탐색 행), 코드 지도(`declare.rs`, `declaration.rs`, `search.rs`, `find.rs` 삭제, `guides.rs`, `assembly_nav.rs`), `runtime.md`(배경 일 둘), 설명서, 이어받기 안내.
- 요청: 1 남은 둘을 다음 꾸러미로, 2 후보 목록 머리를 찾기의 자리 문구로 둔 것, 3 「찾기」 패널의 새 낱말 검토.

REPORT UXR-NAV c36ffda5a149d4a6e62f3c416e3c5df92613bd83 gate=PASS

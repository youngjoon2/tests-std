# UXR-C4 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-C4 | status: done | commit: d6349d641daec7404e2f0ac0724ce570ddc8c99e | gate: PASS

문서만(23 파일): 새 `docs/adr/0072-ui-review-wave-3.md`, 색인, 설계 목차·7·8·9·10장, `ux.md`(2.1, 새 2.3·2.4, 3절 「물결 3의 낱말」, 7, 7.1, 새 7.2, 8.1, 새 8.2, 11, 12절), 용어집 새 9장, 요구(DUT-7·11·12, DEB-5·8~10, EXE-12, AST-19·20, UI-28, PCK-13, ACC-7.40~7.51), `interfaces.md` 3.15절·5장, 크레이트 계약 `hbs_wire`·`hbs_engine`·`hbs_debug`·`hbs_record`·`hbs_station`·`hbs_bench`·`hbs_engine_client`·`hbs_link`·`hbs_view_packs`·`hbs_view_review`·`hbs_view_conversation`·`hbs_control_mcp`.

- 결정 1 첫 벤치(U1, U18~U20): 걸음 장비 타입 → 드라이버(이유·실린 템플릿·[프로젝트에 두기]·[허용…]) → 역할과 한계 → 이 PC 값 → 쓸 파일, `schema = 2` 공용 층과 로컬 층(주소와 기대 신원은 로컬 층), 있는 벤치에 더하기(판 1이면 판을 올리는 줄), 닫기의 물음, 무인 실행 허가 목록과 사람의 거두기(`permit.manage`).
- 결정 2 디버그(U6, U7, U26, U34, G12): 멈춤에 이름의 값(`let`, `for each`)과 멈추게 한 판정(청한 실행만, 새 요청 멤버 `values`), 기록 걷기의 여닫기와 원문·행이 따라옴, 출력 탭이 보관한 줄 전부, 수동 결과의 값(답의 `readings`), 중단점의 프로젝트 유지(엄격한 다시 붙이기)와 켜고 끄기(`Breakpoint::Off`).
- 결정 3 AI(U10, U21~U23, U30, G20): 첫/다음 조각, 줄 범위와 표시, 원문으로, [모두 거절]의 물음(확인이 뒤따름), `대화: 기다리는 카드로 가기`, 경로 [찾아보기…], 끊긴 세션의 기록, 닫은 대화 읽기 전용(메모리 8개). 승인 단위 그대로.
- 결정 4 팩(U17, G19): [폴더 검사]가 허용에 이어짐, `허용 뒤 바뀜`의 바뀐 파일(`changes`)과 [다시 허용…], `pack.manage`의 `test`(명령줄과 같은 러너·기한, `실장비 검증 아님`). 두 확인 그대로. ADR 0060 결정 5 대체.
- 전송: 동결한 제어 통로에 자라는 규칙으로(선택 멤버, `pack.manage`의 `template`·`test`, `permit.manage`), `PROTOCOL`·`CONTROL_PROTOCOL`·`RECORD_VERSION` 그대로, 새 손 기준 `fixtures/s16/`은 구현 꾸러미가.
- 새 고정 낱말 둘(`중단점 꺼 둠`, `실장비 검증 아님`)은 3절 표 대신 규칙의 글머리(구현 꾸러미가 표와 `StatusWord`를 함께).
- 구현 묶음 H(벤치 흐름, 안전 렌즈), I(허가, 안전 렌즈), J(멈춘 값, 엔진 검토), K(기록 걷기), L(콘솔과 수동 결과), M(중단점), N(검토와 대화), O(팩 관리, 안전 렌즈).
- 확인 못 함: 실패에서 멈춘 엔진이 판정 줄의 값·출처·증거 구간을 쥐는지, 반복 회차의 `let` 슬롯, 멈추게 한 줄을 늘 아는지, `watch` 위반·답 없는 사람의 줄의 멈춤, 엔진 클라이언트의 답 기한, `hbs_link` 적합성 글의 두 언어.
- 문서에 고칠 것: 보고 원문의 표(`hbs_workspace`, `hbs_view_bench`, `hbs_view_run`, `hbs_view_results`, `hbs_runs`, `hbs_view_source`, `hbs_shell`, `hbs_view_monitor`, `hbs_view_settings`, `hbs_keymap`, `hbs_machine_store`, `hbs_cli`, `hbs_assist`, `hbs_schema`, `hbstudio`, `conformance`, 설계 4·13장, `quality-rules`, 설명서, 기능 사양서, 코드 지도, `fixtures/README.md`, `wire-fields.txt`·`wire-keys.txt`) — 각 구현 꾸러미가 자기 몫을.

REPORT UXR-C4 d6349d641daec7404e2f0ac0724ce570ddc8c99e gate=PASS

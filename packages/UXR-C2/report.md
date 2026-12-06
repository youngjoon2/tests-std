# UXR-C2 보고 (주도 세션이 마지막 메시지에서 옮김)
- rev: 24 | package: UXR-C2 | status: done
- branch: pkg/UXR-C2 | commit: 0a3fdb2845b967f4a22688884b32c4c93072f064 | gate: PASS

문서만(아홉 파일): 새 `docs/adr/0071-ui-review-wave-2.md`, `docs/adr/README.md`, `docs/design/README.md`, `docs/design/10-ui.md`, `docs/spec/ux.md`, `docs/spec/glossary.md`(새 8장), `docs/spec/requirements.md`(UI-22~27, ACC-7.30~7.39), `docs/spec/zed-reference.md`(새 28절, 고정 커밋의 키맵 파일과 문서), `docs/interfaces/hbs_keymap.md`(새 12.5절, 12.2절에 FLOW 명령 둘, 수 110).

- 결정 1·2(실행 입구, 테스트 중심): F5 = 동작 `hbstudio.debug.start_or_continue`(걸을 것이 있으면 계속, 없으면 새 명령 `디버그: 디버그 시작`), Ctrl+F5 디버그 없이 실행, 시작 동작 여섯은 `확인이 뒤따름`, 벤치와 저장 안 된 입력의 직행 시작은 실행 설정 창. 디버그 키 전부가 새 계획 재생을 열지 않음(F10·F11·Shift-F11 포함). 테스트 행의 마지막 판정(DUT 프로필·대상마다, `기록 없음`), 행·`test` 줄 표지의 실행·디버그, 실패한 것만 다시(실패·판정 불가·오류; 중단·미평가는 수로만).
- 결정 3(탐색): `ux.md` 4.9절(선언으로 가기와 후보 목록, 쓰는 곳 찾기, 글자 그대로의 프로젝트 찾기와 「찾기」 패널, 줄로 가기, 테스트로 가기, 위치 이력), 들여쓰기 안내선(4.6절, 9절 토큰 둘).
- 결정 4(결과): 이력 행 `{날짜} {시:분} UTC · {시험 파일} · {원천} · {DUT}`, 끝 사실은 요약 열, 깨끗하지 않을 때만 결과를 앞으로(포커스는 그대로), 다음·이전 실패 키, 판정의 한 줄 뜻, 기대·관측 칸.
- 결정 5(작업대): 패널 옮기기와 영역 최대화(더 보기와 팔레트, 끌어 놓기 없음, 최대화는 저장 안 함), 탭 전환기·닫은 탭 다시 열기·다른 탭 닫기, 캐럿·스크롤·펼침 복원, 창 활성 때 열린 문서만 디스크와 견주고 알리기만, 열 폭 끌기. pane 분할 없음.
- 결정 6(키·메뉴·팔레트): 키 표 스물세 줄, 문맥 메뉴, 팔레트 두 언어 제목과 차례(등급, 첫 일치 자리, 등록 순서), 꺼진 명령의 키는 이유를 알림(같은 글 알림은 다시 쌓지 않음).
- 결정 7: 편집기 도구 줄은 경로·보기·실행만, 진단 수·검사 상태·팩 상태·중단점 알림은 상태 표시줄의 「문서 묶음」. 9절 [출발점]에 UXR-VIS의 단계. UXR-FLOW의 [요구] 셋. 보조 글 0.78 rem 그대로(소유자 확인 ACC-7.39). L24 그대로.
- 계약과 다른 점: `기록 없음`/`No record`는 3절 두 표가 아니라 3절 규칙 글머리(표는 `StatusWord`와 시험이 견줌; 구현 꾸러미가 표와 선언을 함께 옮김, ACC-7.33). 계약이 코드보다 앞섬(목록은 보고 원문). 탭 문맥 메뉴·모두 닫기는 넣지 않음.
- 문서에 고칠 것: `hbs_shell.md`, `hbs_workspace.md`, `hbs_view_run.md`, `hbs_view_results.md`, `hbs_view_explorer.md`, `hbs_view_source.md`, `hbs_ui.md`, `hbs_view_problems.md`, `hbs_view_packs.md`, `hbstudio.md`, `hbs_debug.md`, `hbs_schema.md`, `hbs_runs.md`, `hbs_run_store.md`, `quality-rules.md` ST-1, 설계 11장과 `layers.json`(찾기 패널), 설계 8·13장, 기능 사양서, 설명서, 코드 지도. ADR 0065 결정 6의 "둘"이 넷으로 는 것은 0071과 색인이 적음.
- 리드에게 요청 1~8과 확인하지 못한 것(gpui의 Ctrl 떼기 사건, 입력 다이제스트의 견줌, 중단점 알림의 글, 설계 8·13장의 줄)은 원문 그대로 판정 파일에 답했다.

핵심 gate PASS(세 번째, 마지막 커밋의 글).

REPORT UXR-C2 0a3fdb2845b967f4a22688884b32c4c93072f064 gate=PASS

<!-- 초안: reviewer-hbstudio-2, 2026-11-17. 근거 자료는 notes\zed-reference.md(절 번호를 "참고서 N"으로 적는다). docs\spec\ux.md(main 2330223)에 더하거나 바꿀 내용이다. 표기 [요구]/[출발점]/[미정]은 ux.md 0절과 같다. ADR 0009가 승인되면 거기서 온 것은 [요구](ADR 0009)로 적는다. -->

# ux.md 개정 초안

## 0. 표기 (0절에 한 줄 더함)

- Zed를 따르는 항목의 근거는 "Zed 기준 참고서 N절"로 적는다. 참고서의 위치는 매니저가 정한다. 제안은 `docs\spec\zed-reference.md`다. Zed의 기준 버전은 gpui 고정 커밋과 같은 v1.28.1이다(ADR 0009).

## 1. 화면 배치 (1절에 더함)

- [출발점] **제목 표시줄은 앱이 그린다**(Zed의 Windows 방식, 참고서 2.8).
  - 내용: 앱 메뉴, 지금 연 폴더와 파일, 오른쪽 끝의 창 버튼(최소화, 최대화, 닫기).
  - 색: 바탕은 `title_bar.background`이고, 창이 비활성이면 `title_bar.inactive_background`다.
  - 창 버튼은 Windows의 끌기·크기 조절·닫기 동작을 그대로 가진다. gpui의 창 버튼 영역 판정을 쓴다(Apache-2.0).
- [출발점] **상태 표시줄** (Zed는 패널 버튼을 상태 표시줄에 둔다)
  - 왼쪽: 패널 열기·닫기 버튼.
  - 오른쪽: 대역 표시, hilbench 연결 상태, 에이전트 상태.
- [요구] 끌어서 바꾼 패널 크기와 열린 패널은 자동 저장되는 UI 상태다(계획 5.5, `quality-rules.md` ST-1). Zed처럼 패널을 다른 영역으로 옮기는 기능은 없다. 영역은 고정이다(`interfaces.md` 4.4).

## 3. 상태와 출처 라벨 (3절 규칙에 더함)

- [요구] One 테마에서는 여러 상태가 같은 색이다(참고서 2.5). 아이콘 + 문구가 없으면 색만으로는 구분되지 않는다.
  - warning = modified = conflict
  - error = deleted
  - info = renamed = 강조 글자
  - success = created
- [미정] Zed의 `created`(추가) 색은 success와 같은 값이다. 3절은 "success 색은 hilbench가 준 PASS에만 쓴다"고 정했다. 변경 검토에서 추가된 행에 `created`를 쓸지는 매니저가 정한다(참고서 7절 C8). 10절에 올린다.

## 7. 디버거 (7절 키 표 아래에 더함)

- [출발점] **키의 문맥** (Zed v1.28.1의 Windows 키맵, 참고서 2.11)
  - step 키(F10, F11, Shift-F11)와 continue(F5)는 정지 중에만 동작한다. 진행 중(정지 아님)에는 아무 일도 하지 않는다.
  - pause(F6)와 stop(Shift-F5)은 세션 중에만 동작한다.
  - 세션 밖에서 Zed의 F6은 다음 영역 포커스, F10은 앱 메뉴, F11은 전체 화면이다. hbstudio가 제목 표시줄에 앱 메뉴를 두면 세션 밖 F10은 앱 메뉴를 연다.
  - 세션 시작은 F4다. 세션이 없을 때 F5는 마지막 세션을 다시 시작한다(Zed `debugger::Rerun`).
- [출발점] **breakpoint 표시.** gutter(줄 번호 옆)를 클릭해 걸고 끈다(Zed와 같음). 계획 재생에서 행에 건 breakpoint가 live에서 슬롯 단위로만 적용될 때는, Zed가 hit 불가로 판정된 breakpoint를 더 눈에 띄게 보이는 것처럼 그 차이를 표시로 보인다.
- [미정] 디버거 현재 위치와 breakpoint의 색. One 테마에 디버거 토큰이 없다(`debugger.accent`, `editor.debugger_active_line.background` 모두 없음). 테마 작업에서 정한다. 10절에 올린다.

## 8. AI 패널 흐름 (8절 끝에 "화면 요소"를 더함)

Zed Agent Panel의 외부 에이전트 화면을 따르되, hbstudio 계획과 다른 곳은 계획을 따른다(참고서 4장).

| 요소 | 내용 | 표기 |
|---|---|---|
| 새 대화 | 대화를 시작할 때 에이전트(Claude / Codex / Copilot)를 고른다. 대화 중에는 에이전트가 고정이다. 에이전트를 바꾸면 새 대화다 | [출발점] |
| 입력란 | Enter로 보내고 Shift+Enter로 줄을 바꾼다. 최소 높이 4줄(Zed 기본) | [출발점] |
| 입력란과 IME | 한글을 조합하는 중의 Enter는 조합을 확정할 뿐 보내지 않는다(`quality-rules.md` WU-6) | [요구] |
| 붙인 범위 | 입력란 위에 칩으로 보인다(TC/슬롯 범위, 기준 revision) | [출발점] |
| 진행 중 추가 입력 | 진행 중에 보낸 메시지는 대기열에 하나 들어가고, 편집·삭제할 수 있다. "지금 보내기"는 지금 턴을 한 번 취소한 뒤 보낸다. 외부 에이전트에는 끼어들기(Zed의 Steer)가 없다 | [출발점] |
| 정지 | 정지 버튼은 `session/cancel`을 한 번 보낸다. "취소 요청됨"과 "취소됨"을 구분한다. 취소하면 대기 중인 권한 요청에는 취소로 답한다(ACP MUST) | [요구](ACP 명세, 계획 5.3의 "한 번만 보낸다"와 같은 방향) |
| 모델·모드 선택 | 에이전트가 준 선택지(`configOptions`)만 그린다. Studio가 선택지를 지어내지 않는다. 모르는 category는 "이 버전이 모르는 값"이다. 마지막 선택은 에이전트별 UI 상태다 | [요구](FB-2, ST-1) |
| 도구 호출 카드 | 에이전트가 알린 `kind`와 `status`를 아이콘 + 문구로 보인다. 편집 카드와 실행 카드는 처음에 펼쳐져 있다(Zed 기본). 카드 안의 diff는 "에이전트 보고"이고 변경 제안이 아니다. 변경 제안은 턴이 끝난 뒤 Studio의 행 단위 비교에서만 나온다 | 카드 모양 [출발점]. "에이전트 보고" 구분은 [요구](T003: 셸로 고친 내용은 편집 diff로 보고되지 않았다) |
| 권한 카드 | 대화 안의 그 도구 카드 자리에 뜬다. 선택지 문구는 에이전트가 준 `name`을 그대로 보이고 `kind`를 함께 적는다. 확인을 기다리는 동안 대화 머리에 "확인 대기"가 보인다. 키는 Zed와 같게 한 번 허용 `Shift+Alt+A`, 한 번 거절 `Shift+Alt+X`다 | [출발점] |
| "항상" 선택지 | `allow_always`와 `reject_always`는 에이전트 쪽에 기억된다. Studio가 보거나 되돌릴 수 없다(ACP). 초안의 안은 이유와 함께 비활성으로 두는 것이다 | [미정](매니저 결정, 참고서 7절 C15) |
| 턴 결과와 오류 | 턴 종료 이유(`end_turn`, `max_tokens`, `max_turn_requests`, `refusal`, `cancelled`)와 `notice`의 심각도를 원문 값과 한국어 설명으로 보인다. 인증이 필요하면 "사용 불가(벤더 CLI에서 로그인 필요)"다. Copilot은 ACP 모드에서 로그인 명령을 받지 않는다 | [요구](FB-2, ADR 0006) |
| 사용량 | 에이전트가 `usage_update`를 보내면 입력란 근처에 사용량/크기를 보인다. 보내지 않으면 "제공 안 됨"이다 | [출발점], 빈 값 처리는 [요구](FB-5) |
| 변경 요약 막대 | 턴이 끝나 변경 제안이 생기면 입력란 바로 위에 "변경 제안: 슬롯 N개, 행 M개"와 "변경 검토 열기"가 나온다(Zed의 accordion bar + Review Changes) | [출발점] |
| 수락·거절 키 | 변경 검토 패널에서 Zed 배치를 따른다: 지금 슬롯 수락 `Alt+Y`, 거절 `Ctrl+Alt+Z`, 전체 수락 `Shift+Alt+Y`, 전체 거절 `Shift+Alt+Z`, 검토 열기 `Ctrl+Shift+R` | [출발점] |
| 알림 | 창이 뒤에 있을 때 권한 확인이 필요해지거나 턴이 끝나면 OS 알림을 띄운다. 소리는 내지 않는다(Zed 기본값). 설정은 없다 | [출발점] |
| 대화 기록 | 대화 목록, 보관, 이어 하기를 둘지 | [미정](사용자 질문, 참고서 8절 Q4) |

- [요구] Zed와 달리 에이전트는 사용자 문서를 직접 고치지 않는다. 체크포인트도 필요 없다. 확정한 변경은 한 번에 되돌릴 수 있는 편집 하나다(8절 8번). Zed는 1.27.0에서 체크포인트를 없애고 "거절하거나 Git으로 되돌리라"고 했다(참고서 4.3).
- [요구] 에이전트에 넘기는 MCP 서버는 Studio의 조회 전용 통로뿐이다. Zed처럼 사용자 MCP 서버를 넘기지 않는다(AI-3). 에이전트가 자기 설정의 MCP 서버를 함께 띄우는 문제는 결정 대기 3번이다(참고서 4.5).

## 9. 스타일 기준 (9절 대체안)

> ## 9. 스타일 기준
>
> [요구] Zed의 모양, 구성, 동작을 따른다. 코드는 가져오지 않는다. Zed의 `ui`·`theme`·`icons`·`assets` 등 GPL 크레이트는 의존도 복사도 하지 않는다(계획 2장, ADR 0005, ADR 0009). 기준은 Zed v1.28.1이고 자세한 것은 Zed 기준 참고서다.
>
> **테마** [요구](ADR 0009)
> - 테마 모드 설정: `system`(기본) / `light` / `dark`. system은 OS의 밝기 모드를 따르고, 바뀌면 재시작 없이 따라간다.
> - 테마는 One Light와 One Dark 한 쌍뿐이다. 다른 테마를 고르는 설정은 없다.
> - 색 값은 Zed 저장소 `assets/themes/one/one.json`(v1.28.1)의 것이다. 파일을 읽어 들이지 않고 값을 우리 테마에 다시 적어 넣는다. 설치본 고지문에 MIT 고지 "Copyright (c) 2014 GitHub Inc."를 넣는다. 두 테마의 값 표는 참고서 2.2절에 있고, 검증에서 전부 원문과 일치했다.
>
> **토큰 대응** [출발점] 어느 토큰을 어느 화면 요소에 쓰는지는 아래와 같다. 토큰의 용도는 Zed 테마 schema의 설명을 따른다(참고서 2.4).
>
> | hbstudio 요소 | 토큰 |
> |---|---|
> | 창 바탕, 제목 표시줄, 상태 표시줄 | `background`, `title_bar.background`(비활성 창 `title_bar.inactive_background`), `status_bar.background` |
> | 좌·우·하단 패널, 탭 막대, 비활성 탭 | `panel.background`, `tab_bar.background`, `tab.inactive_background` |
> | 중앙 내용, 활성 탭, 패널 도구 막대 | `editor.background`, `tab.active_background`, `toolbar.background` |
> | 원문 줄 목록 | `editor.background`, `editor.active_line.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number` |
> | 메뉴, 콤보 목록, 팝업, 대화상자, 툴팁 | `elevated_surface.background`, `border` |
> | 버튼, 입력란 | `element.background / hover / active / selected / disabled` |
> | 목록·트리 행, 아이콘 버튼 | `ghost_element.background / hover / active / selected / disabled` |
> | 키보드 포커스 | `border.focused` |
> | 선택된 체크, 켜진 필터 | `border.selected`, `text.accent` |
> | 구분선 | `border.variant` |
> | 글자 | `text`, `text.muted`, `text.placeholder`, `text.disabled`, `text.accent` |
> | 아이콘 | `icon`, `icon.muted`, `icon.placeholder`, `icon.disabled`, `icon.accent` |
> | 상태 라벨(3절) | `error`, `warning`, `success`, `info`, `hint`와 각각의 `.background`, `.border` |
> | 변경 검토 | `created`, `modified`, `deleted`와 `.background`, `.border`(`created` 사용은 10절 미정) |
> | 검색 일치 | `search.match_background`, `search.active_match_background` |
> | 글자 선택, 커서 | `players[0].selection`, `players[0].cursor` |
> | 스크롤바 | `scrollbar.thumb.background / hover_background / border`, `scrollbar.track.background / border` |
> | 끌어 놓기 대상 | `drop_target.background` |
>
> - 디버거 현재 위치와 breakpoint의 색은 One 테마에 없다. 우리가 정한다(10절).
> - gpui에는 스크롤바 위젯이 없다. 키트가 직접 그린다.
>
> **간격과 모양** [요구] 간격, 요소 높이, 모서리 반경은 **우리가 정한다**. Zed의 값은 GPL 코드에만 있어 읽지 않았다. 공개된 Zed 원칙은 "1rem = UI 글꼴 크기"와 4px grid다(참고서 2.7).
> [출발점] 간격은 4px의 배수, 모서리 4px, 테두리 1px. 간격과 요소 크기는 UI 글꼴 크기에 비례해서, 글꼴 크기를 바꾸면 화면 전체가 함께 커진다. 상태가 바뀔 때 테두리가 생기는 요소는 처음부터 투명 테두리(`border.transparent`)를 둬서 크기가 흔들리지 않게 한다.
>
> **글자**
> - [요구](ADR 0009) UI 글꼴 크기와 내용 글꼴 크기는 설정이다. 기본값은 UI 16px, 내용 15px(Zed 기본값)이다. 내용 글자의 대상은 원문 줄 목록과 셀 값이다([출발점]).
> - [요구] 글꼴 이름은 스파이크 S2가 끝날 때까지 미정이다. 글꼴 이름 설정은 두지 않는다. Zed의 글꼴(IBM Plex Sans, Lilex. OFL 1.1)에는 한글 글리프가 없다고 추정한다(계획 2장·5.1, 참고서 2.6). Windows의 gpui는 글리프가 없으면 시스템 fallback으로 그린다. 한글과 영문이 섞인 줄의 높이는 S2에서 확인한다.
>
> **아이콘** [요구] 아이콘은 upstream Lucide에서 가져온다. 고지문에 Lucide의 ISC와 Feather 유래분의 MIT(Cole Bemis)를 함께 넣는다. Zed의 아이콘 폴더는 Lucide와 Zed 전용 그림, 벤더 로고가 섞여 있어 쓰지 않는다(조사 G6, 참고서 2.10). [출발점] Lucide 원본은 24px 캔버스, stroke 2px다. 그리는 크기는 키트가 UI 글꼴 크기에 맞춰 정한다.

## 10. 미정 사항 (10절 표 수정)

| 동작 | 항목 | 지금 아는 것 | 정하는 때 |
|---|---|---|---|
| 지움 | One Dark와 One Light 중 무엇을 쓰는지 | 테마 모드 설정(system/light/dark)으로 풀렸다(ADR 0009) | — |
| 고침 | 세션이 없을 때 F5의 동작 | Zed는 시작이 F4이고, 세션이 없을 때 F5는 마지막 세션 다시 시작(`debugger::Rerun`)이다(참고서 2.11) | M3 지시서 |
| 더함 | 변경 검토의 "추가"에 `created` 색을 쓸지 | `created`는 success와 같은 값이고, 3절은 success 색을 PASS에만 쓴다 | 테마 작업 지시서 전에 매니저 결정 |
| 더함 | 디버거 현재 위치와 breakpoint의 색 | One 테마에 디버거 토큰이 없다 | 테마 작업 지시서 |
| 더함 | 권한 카드의 "항상" 선택지 | ACP에서 그 결정은 에이전트가 기억한다. Studio가 보거나 되돌릴 수 없다 | M5 지시서 전에 매니저 결정 |
| 더함 | 대화 기록(목록, 보관, 이어 하기) | Zed에는 있고 요구사항에는 없다. ACP `session/load`는 에이전트가 광고할 때만 쓸 수 있다 | M5 전에 사용자에게 여쭘 |
| 더함 | 앱 메뉴의 구성 | Zed는 제목 표시줄에 앱 메뉴를 두고 클릭해야 열린다. 펼친 메뉴 막대는 기본으로 숨긴다(`title_bar.show_menus` false) | 셸 작업에서 dev-b가 제안 |

## 11. 설정 화면 (새 절)

> ## 11. 설정 화면
>
> 설정 항목은 `quality-rules.md` 2장의 표에 있다. 이 절은 화면만 다룬다.
>
> - [출발점] `Ctrl+,`로 연다(Zed와 같은 키). 한 화면에 두 묶음이 있다: "모양"(테마 모드, UI 글꼴 크기, 내용 글꼴 크기)과 "연동"(hilbench 경로, 에이전트 경로 셋). 항목이 적어 Zed의 범주 트리와 검색은 두지 않는다.
> - [요구](ST-6) 바꾸면 바로 반영되고 바로 저장된다. 저장 버튼이 없다. 다음 연결부터 적용되는 경로 설정은 그 사실을 항목 옆에 적는다.
> - [요구](ST-6) 경로 항목은 지금 상태를 함께 보인다: 쓰는 경로, "사용 불가(이유)", 비었을 때 쓰는 기본 위치.
> - [요구](ST-6) 잘못된 값, 깨진 파일, 모르는 키는 원문과 이유를 보인다. 고치기 전에는 파일을 덮어쓰지 않는다.
> - [출발점] 항목마다 "기본값으로" 버튼이 있다.
> - [요구] 창 배치·최근 폴더·마지막 에이전트·에이전트별 마지막 모델과 모드는 이 화면에 없다(ST-1).

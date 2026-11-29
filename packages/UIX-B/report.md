# UIX-B 보고

- rev: 20 | package: UIX-B | status: blocked
- branch: pkg/UIX-B | commit: 4fecef7417dc5f66b321f13afeebf004ba2c18d3 | gate: FAIL

## 변경 요약

| 대조 파일과 항목 | 고침 또는 이의와 근거 |
|---|---|
| `compare-A2.md` A9, `compare-A2.md` A11 | 공통 패널 머리 여백과 제목·부제 간격은 키트·셸 인계분이다. Project 안의 중복 여백은 제거했다. `uc03-project`, `uc03-folders`. |
| `compare-A2.md` A15 | 경로 마디와 현재 범위, 진단 수는 원문 뷰에서 제공한다. DUT 폼에서는 경로를 받는 뷰 API까지 적용했다. 조립에서 이 API를 연결해야 한다. |
| `compare-A2.md` A39 | Run 프로필, 기록 상세, Plan, Monitor, 검토와 팩에 키트 여백을 적용했다. 환영 화면과 셸에서 그리는 문서 도구 줄은 UIX 담당이다. |
| `compare-A2.md` A46, `compare-A2.md` N6, `compare-B2.md` B31, `compare-D2.md` D6, `compare-D2.md` N2 | 키·값 행은 키트의 이름·값 단계를 사용한다. 실행 종류와 상태에는 바탕을 깔지 않는다. `hbs_view_run/src/panel.rs`, `hbs_view_dut/src/lib.rs`. |
| `compare-A2.md` A47 | 벤치 요약에서 영문 원장 키와 채널 값이 차지할 폭을 조정했다. 전체 사유는 비활성 조작의 툴팁에서도 읽을 수 있다. |
| `compare-A2.md` N1, `compare-C2.md` N2, `compare-C2.md` C39 | 팩의 이름과 설치 자리 폭을 먼저 줄이고 상태 아이콘과 낱말은 한 줄로 둔다. 원래 이름·판·상태는 툴팁으로 확인한다. `hbs_view_packs/src/lib.rs`, `hbs_view_source/src/view.rs`. |
| `compare-A2.md` N2, `compare-C2.md` C1, `compare-C2.md` N1, `compare-C2.md` N10 | 편집기 범위는 같은 문서/분석의 최상위 개요에서 찾는다. 현재 선택이 테스트·setup·teardown에 속하면 키트 꺾쇠 뒤에 표시한다. import와 빈 줄처럼 해당 범위 앞인 경우 문서 경로까지만 표시한다. CSV 장면의 초기 선택은 조립 몫이다. `hbs_view_source/src/{view,language}.rs`. |
| `compare-A2.md` N3, `compare-B2.md` B45, `compare-B2.md` B46, `compare-B2.md` B49, `compare-B2.md` B50, `compare-B2.md` N3, `compare-B2.md` N4, `compare-B2.md` N6 | 대화 캡션에 나/You와 알려진 에이전트 이름을 쓴다. 첨부는 가로 칩이다. 제안 수는 검토를 여는 한 줄, 사용량은 보조 글이다. 입력에는 UI 글꼴을 쓰고 턴 중에는 보내기 자리에서 정지한다. `hbs_view_conversation/src/lib.rs`. |
| `compare-A2.md` N4, `compare-B2.md` B18, `compare-B2.md` B20, `compare-B2.md` B21 | 벤치 머리에 설명 툴팁을 달고 값 열을 넓혔다. 안전 상태로 단추는 전폭이며 단축키도 같은 버튼 안에 있다. 꺼진 이유는 축소 가능한 보조 글이다. `hbs_view_bench/src/lib.rs`. |
| `compare-A2.md` N5, `compare-B2.md` B44, `compare-D2.md` D19 | 에이전트 및 Export 메뉴는 병합된 키트의 글 폭과 뒤쪽 꺾쇠를 사용한다. `71723242`, `uc11-conversation`, `uc08-results`. |
| `compare-A2.md` N7, `compare-D2.md` D25 | Inspect·Breakpoints·Output은 키트의 패널 탭이며 선택 탭 밑줄로 구분한다. `hbs_view_run/src/panel.rs`. |
| `compare-A2.md` N8, `compare-A2.md` N9, `compare-A2.md` N10 | 상태 표시줄·탭, 메뉴 팝업 위치와 한국어 Settings는 UIX 소유다. 이 줄에서 바꿀 UIX-B 뷰는 없다. |
| `compare-A2.md` N11, `compare-B2.md` B30 | DutView::editor_toolbar에 문서 경로를 건네면 열기·되돌리기·다시하기·저장과 한 줄로 구성한다. 셸의 보기 전환과 결합하는 조립 호출은 UIX 몫이다. `hbs_view_dut/src/lib.rs`. |
| `compare-A2.md` N12, `compare-A2.md` N13, `compare-D2.md` D23, `compare-D2.md` D26, `compare-D2.md` N1 | Inspect와 모니터가 같은 읽기 표 머리와 행 치수를 쓴다. 시계의 값은 시각과 시계 이름이며 키를 되풀이하지 않는다. `hbs_view_run/src/{panel,debug_controls}.rs`, `hbs_view_monitor/src/lib.rs`. |
| `compare-A2.md` N14, `compare-B2.md` B10, `compare-B2.md` B14, `compare-B2.md` N1 | Folders 뿌리의 꺾쇠와 폴더 아이콘, 한 단계 들여쓴 자식을 표시한다. 키보드와 마우스 양쪽에서 기존 트리 계층과 선택을 따른다. `hbs_view_explorer/src/{view,source}.rs`. |
| `compare-A2.md` N15, `compare-C2.md` C5, `compare-C2.md` C21 | 슬롯 제목은 굵은 UI 본문이다. 물리 줄과 미리보기 설명은 흐린 보조 글, 미리보기에는 테두리를 쓴다. CSV 머리는 키트의 자료 표 모양을 쓴다. `hbs_view_steps/src/cards.rs`, `hbs_view_source/src/test_format.rs`. |
| `compare-B2.md` B1, `compare-B2.md` B4 | 정렬된 패널 머리와 간격이 있는 트리 구역은 공통 키트 인계분이다. 뷰는 트리 바깥 중복 여백을 제거했다. `71723242`, `hbs_view_explorer/src/view.rs`. |
| `compare-B2.md` B6 | 파일의 테스트 수는 우측 수치 열에 둔다. `hbs_view_explorer/src/source.rs`. |
| `compare-B2.md` B11 | 비동기로 트리를 확장한 뒤 캐럿 대상을 선택하고 성공한 요청을 소진한다. 같은 트리의 다음 갱신에서 수동 선택을 덮는 일을 피한다. `hbs_view_explorer/src/view.rs`. |
| `compare-B2.md` B12, `compare-B2.md` B13 | 프로필의 역할·시뮬레이션 소제목은 아이콘 없는 구역 행이다. Commands와 DUT 설명에 call, 테스트 역할 이름과 한계를 명시했다. `hbs_view_explorer/src/{rows,source}.rs`. |
| `compare-B2.md` B15 | 개요에서 테스트 아이콘과 다른 목록 아이콘을 구분해 물들였다. 줄 위치는 키트의 보조 글이다. `hbs_view_source/src/outline.rs`. |
| `compare-B2.md` B23, `compare-B2.md` N7 | 벤치 선언은 `장치 · 타입 → 역할`을 표시한다. 선택한 저장 프로필에서 타입을 해석하고, 드라이버와 DUT별 채널 배선은 툴팁에 둔다. 실측 장비는 관찰 스냅샷에서 읽는다. `hbs_view_bench/src/rows.rs`, `hbs_workspace/src/bench_pins.rs`, `tests/panel/mod.rs`. |
| `compare-B2.md` B34, `compare-B2.md` B35, `compare-B2.md` B37, `compare-B2.md` B39, `compare-B2.md` B40 | 명령 머리의 구분선·종류·줄 번호 뒤로 여러 줄 도움말, 테두리가 이어진 인자와 현재 줄 힌트, 폼 열기 순이다. 긴 목록의 나머지는 계속 가상화한다. `hbs_view_command/src/{interaction,view}.rs`. |
| `compare-B2.md` B47 | 권한 카드는 이력의 도구 요청 자리에 한 번 표시한다. 중복 제목과 포커스색 테두리를 정리했다. `hbs_view_conversation/src/lib.rs` 및 이력 순서 시험. |
| `compare-B2.md` N2 | 지원하지 않는 파일 종류에는 원인을 한 번 표시한다. 별도의 검사 층 실패가 있을 때는 실제 층의 이유가 남는다. `hbs_workspace/src/analysis.rs`, `hbs_view_command/src/view.rs`. 팩 관리 조작, 벤치 단추, 개요의 영어 비활성 사유는 소문자로 시작한다. 팩의 원문 식별자 및 오류 상세는 보존한다. |
| `compare-B2.md` N5 | 벤치 설정 단계는 왼쪽 정렬이며 첫 입력 위의 독립된 선을 제거했다. `hbs_view_bench/src/setup.rs`. |
| `compare-C2.md` C2, `compare-C2.md` C26, `compare-C2.md` C28 | 상세의 원문 들여쓰기와 패널 안쪽 여백을 정리했다. 줄 번호 옆에서 원문으로 이동한다. 선택한 행의 종류와 읽기 대상, 지령부터 응답까지의 빗금과 모르는 시간을 상세에 표시한다. 테스트의 직속 step은 선언 순번으로 표시한다. CSV 변환이 거부된 문서에는 TC·Sequence를 붙이지 않는다. 창 머리는 짧게 쓰고 전체 동작 이름과 조건은 툴팁에 둔다. `hbs_view_steps/src/view.rs`, `hbs_view_diagram/src/view.rs`, `hbs_view_review/src/lib.rs`. |
| `compare-C2.md` C12, `compare-C2.md` C13, `compare-C2.md` C14, `compare-C2.md` N8 | CSV 원문 열은 line/lines, 숫자 열은 수치 서식, 표 머리는 Data 모양을 쓴다. 선택 상세 머리에서 Slot·TC·Sequence를 한 번 표시하고 배지에는 여백을 둔다. `hbs_view_source/src/{csv_grid,test_format}.rs`. |
| `compare-C2.md` C18 | 거부 표에서 Detail에 남는 폭을 배정한다. 긴 원문은 툴팁에 있고 선택한 거부의 전체 설명을 표 아래에 줄 바꿔 표시한다. `hbs_view_source/src/test_format.rs`. |
| `compare-C2.md` C19, `compare-C2.md` C20, `compare-C2.md` C22 | 선택 슬롯의 제목·종류별 수·Plan과 편집 단추를 가운데 머리에 뒀다. 카드의 call 이름은 구문에서 가져오며 Preview가 없는 동작도 눈금을 표시한다. `hbs_view_steps/src/{view,cards,slots}.rs`. |
| `compare-C2.md` C23, `compare-C2.md` C24, `compare-C2.md` N5 | 시간창 목록과 역할별 트랙은 같은 카드 축을 쓴다. 창의 시작·끝, 동작, 조건 유지 길이를 각각 그린다. `for` 길이는 투영에 선언된 조건 줄과 역할이 있을 때만 표시한다. `hbs_view_steps/src/{lanes,slots,view}.rs`. |
| `compare-C2.md` C25 | 고른 슬롯의 자식 행을 평평하게 보이고 원문에서 유도한 요약에 역할·동작·관측 이름을 표시한다. `hbs_view_steps/src/{rows,slots}.rs`. |
| `compare-C2.md` C29, `compare-C2.md` C30, `compare-C2.md` C31, `compare-C2.md` C32, `compare-C2.md` C33, `compare-C2.md` C34, `compare-C2.md` N4 | 사슬에 test와 줄 번호, 계획 머리에 접기·펼치기 단추를 표시한다. 상한이 주어진 조건 대기의 짧은 이름에는 그 시간을 쓰고 전체 뜻은 툴팁에 둔다. 축 눈금과 빗금은 UI 크기에 맞춘다. 상세 및 범례는 안쪽 여백을 가진다. `hbs_view_diagram/src/{layout,view,drawing}.rs`. |
| `compare-C2.md` C36, `compare-C2.md` C42 | 검토의 줄 범위 오른쪽에 거절·수락을 두었다. 비교 줄은 부호, 줄 번호, 원래 들여쓰기를 표시한다. 오른쪽 Conversation은 J42에 따른다. `hbs_view_review/src/lib.rs`. |
| `compare-C2.md` C38, `compare-C2.md` C40, `compare-C2.md` N6, `compare-C2.md` N7, `compare-C2.md` N9 | 팩 상세 머리에 이름·판·자리를 표시한다. 입력과 허용·취소 단추를 맞추고 이유를 아래 전체 폭에 표시한다. Digest·허용 상태·기여 수는 키·값이며 타입 항목은 이름만 사용한다. `hbs_view_packs/src/{lib,manager}.rs`. |
| `compare-C2.md` N3, `compare-D2.md` D36, `compare-D2.md` N5 | 진단 수는 공유 DiagnosticKind의 아이콘을 쓴다. 적용 가능한 검사에서 오류·경고 0은 보이고 풀리지 않음·힌트 0은 생략한다. 현재이며 비어 있는 층의 통과 표시를 없앴다. `hbs_view_source/src/{strip,language}.rs`, `hbs_view_problems/src/{rows,labels}.rs`. |
| `compare-D2.md` D5, `compare-D2.md` D27 | 실행 중 위치는 Run 구역의 키·값이다. Inspect는 읽기와 모르는 대상의 행을 표시하며 자원·관찰자 보조 글은 별도로 둔다. 결과·모니터 글에는 키트 여백을 적용했다. `hbs_view_run/src/{panel,inspection}.rs`. |
| `compare-D2.md` D12, `compare-D2.md` D13, `compare-D2.md` D14 | 기록 상세는 원천·폴더·DUT·파일·선택·플래그·드라이버의 가상 목록이다. 증거 시각은 오른쪽, 물리 줄은 짧게 보이고 파일·연결 상태는 전체 툴팁에서 확인한다. `hbs_view_results/src/{record,view}.rs`. |
| `compare-D2.md` D22, `compare-D2.md` N3, `compare-D2.md` N4 | 정지 머리는 상태·이유·줄과 테두리 칩이다. 실행·재생의 들어가기와 나오기에 고유 아이콘을 쓰고 실행 조작 무리를 선으로 나눈다. `hbs_view_run/src/{panel,debug_controls}.rs`, `hbs_view_results/src/view/playback.rs`. |
| `compare-D2.md` D24 | 단독 실행은 실제 선택한 프로필과 상태를 보인다. 연속 실행은 실제 완료/전체 수, 각 실행의 결과와 남은 프로필별 상태를 표시한다. `hbs_view_run/src/{panel,series}.rs`. |
| `compare-D2.md` D28, `compare-D2.md` D34, `compare-D2.md` N10 | 모니터 머리는 실행 칩과 확인된 효과 등급이다. 수동 읽기/동사를 나뉜 고르기에 두고 보내기·세션 한계 입력을 연결했다. 값·출처 열 폭과 표 머리 기점을 맞췄다. `hbs_view_monitor/src/{lib,form}.rs`. |
| `compare-D2.md` D37, `compare-D2.md` D46 | D46의 진단 메시지는 본문, 위치와 Inspect 표 머리는 보조 단계다. D37에서 두 열의 순서는 일부 해결이다. 위치를 메시지 앞 52 DIP 칸에 두려면 공통 트리의 앞쪽 보조 열 지원이 필요하다. `hbs_view_problems/src/rows.rs`, `hbs_view_run/src/debug_controls.rs`. |
| `compare-D2.md` D40, `compare-D2.md` D41, `compare-D2.md` D43, `compare-D2.md` N6, `compare-D2.md` N7 | 실행 설정은 Tests → Target and profiles → Options 순이다. 테스트 제목은 파일 옆의 보조 글이며 단일 범위는 라디오, 파일·프로필은 채운 체크로 표시한다. 프로필 두 개가 같은 행에서 선택·해제된다. `hbs_view_run/src/settings.rs`. |
| `compare-D2.md` D47, `compare-D2.md` N8, `compare-D2.md` N9 | 실행 종류와 시계에 맞는 값 폭을 배정한다. One Light의 막과 ×의 Esc 툴팁은 병합된 키트가 그린다. `hbs_view_run/src/panel.rs`, `71723242`. |

담당 15개 크레이트 시험 918개 통과, 실패·무시 0개다. 마지막 변경이 있는 원문과 슬롯은 다시 실행해 163개가 통과했다. 해당 조립 회귀 시험과 담당 Clippy도 통과했다. 핵심 gate는 조립 시험 코드의 Clippy에서 멈췄다.

## 수용 기준별 근거

- 프로젝트 지시의 기준점은 `f3ccf398e38606d93f81f42dda9feaa55ab43d5d`이다. 주도 세션이 지정한 키트 `71723242f204dd95d28ed829bdaf828324b87887`을 `--no-ff`로 합쳤다. 병합 커밋은 `a47f547e`다.
- 담당 15개 크레이트는 `hbs_workspace`와 Explorer, Source, Steps, Diagram, Command, Run, Results, Monitor, Bench, Packs, Review, Conversation, Problems, DUT다. 최종 소스로 모든 기능을 켜서 시험했고 같은 15개에 Clippy `--all-targets --all-features -- -D warnings`를 실행했다.
- [담당 시험](../../../g2/target/fix3-verified-tests.log), [마지막 원문·단계 시험](../../../g2/target/fix3-last-view.log), [도구 줄 조립 회귀 시험](../../../g2/target/fix3-scope-layout.log), [담당 Clippy](../../../g2/target/fix3-last-clippy.log), [조립 시험](../../../g2/target/fix3-last-assembly.log), [핵심 gate](../../../g2/target/fix3-final-gate.log).
- 자체 장면 24개를 영어·한국어와 One Dark·One Light로 촬영했다. 팩, 벤치, 개요, 슬롯을 네 조합으로 다시 찍었다. 도구 줄 폭을 수정한 뒤 원문, 문제, CSV와 변환 거부 장면도 네 조합으로 다시 찍었다. [96장 촬영 기록](../../../g2/target/fix3-final-capture.log), [상세 대조 16장](../../../g2/target/fix3-detail-capture.log), [도구 줄 재촬영 16장](../../../g2/target/fix3-scope-capture.log), [원본 장면 폴더](../../../g2/target/uix/shots/).
- 실제와 견본을 나란히 둔 그림에서 트리, 텍스트 단계, 고른 행, 정보 열, 요약과 도구의 배치를 대조했다. DUT 폼과 벤치 설정은 전용 견본이 없어 벤치의 공통 간격과 각각의 리뷰 행을 기준으로 삼았다. [마지막 원문 도구 줄](../../../g2/target/uix/fix3-final-toolbar.png), [편집기·CSV·슬롯](../../../g2/target/uix/fix3-final-editor.png), [벤치·실행·결과·모니터](../../../g2/target/uix/fix3-final-panels.png), [실행 설정·검토·팩·대화](../../../g2/target/uix/fix3-final-docs.png), [탐색기·개요·문제](../../../g2/target/uix/fix3-final-side.png), [슬롯 상세·벤치·팩·개요 최종 대조](../../../g2/target/uix/fix3-final-detail.png), [한국어 One Light](../../../g2/target/uix/fix3-final-forms-light.png).

## 설계 결정과 이유

- 탐색기는 문서와 캐럿의 계층이 도착했을 때 한 번 선택한다. 원문 뷰는 개요 색인을 분석 스냅샷과 함께 갱신한다. 같은 문서 리비전에 새 분석이 와도 이전 테스트 이름을 표시하지 않는다.
- 벤치는 저장된 DUT 역할에서 장치의 타입을 찾는다. 드라이버와 배선은 선언 행의 툴팁에 남긴다. 역할이 모호하거나 읽지 못한 값은 화면에 알려진 범위까지 표시한다.
- 슬롯 타임라인은 계획이 제공한 창 끝과 조건 유지 시간을 사용한다. 역할에 귀속되는 `for` 길이만 그린다. 위치·시계·판정도 각 스냅샷에서 가져온다. 선택 가능한 DUT나 실행 수는 실제 프로젝트와 기록의 수를 사용한다.
- 명령과 검토의 긴 목록 및 기록 상세는 가상 목록을 유지한다. 에이전트 권한 요청은 해당 대화 이력에서 한 번 그린다.

## 문서 몫

- 담당 뷰의 계약 14종에 이번 변경을 반영했다. 공통 `ux.md`에는 심각도별 진단 수, 빈 현재 층의 표시, 벤치 선언·관찰의 구분과 디버그 패널의 맨 글 키·값을 반영한다(J32·33·35).
- 결과 시간에는 시계 이름을 붙이고 Record/기록은 상세에서 한 번 보인다(J37). 대화의 You·제공자 캡션과 중지 단추, 실행 설정의 프로필 선택과 구역 순서, 패널 탭도 공통 명세에 반영한다(J38·41·44).
- 조립 계약에 `DutView::editor_toolbar`의 경로 마디 전달, 실제 선택 범위를 가진 CSV 장면, 원문·벤치의 +4/−2 확대 장면을 적는다. 스튜디오 창 안에서 선택과 확대를 설정할 수 있어야 촬영 결과로 검증할 수 있다.

## 의존성과 lock 변경

없음.

## gate 출력

```text
error: the function `AppHarness::start` doesn't need a mutable reference
   --> crates\hbstudio\tests\fx_ui1b\chrome.rs:322:35
    |
322 |     let mut h = AppHarness::start(&mut native_fonts, scratch.inputs_with_packs()).unwrap();
    |                                   ^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#unnecessary_mut_passed
    = note: `-D clippy::unnecessary-mut-passed` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::unnecessary_mut_passed)]`
help: remove this `mut`
    |
322 -     let mut h = AppHarness::start(&mut native_fonts, scratch.inputs_with_packs()).unwrap();
322 +     let mut h = AppHarness::start(&native_fonts, scratch.inputs_with_packs()).unwrap();
    |
[gate] FAIL [clippy]: cargo clippy (all targets) failed (exit 101)
```

조립 시험을 별도로 끝까지 실행한 마지막 줄이다.

```text
test result: FAILED. 368 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 103.68s
```

## 계약과 다른 점, 남은 것

- D37의 진단 위치가 메시지 오른쪽에 있다. 키트의 트리에 앞쪽 보조 열을 받아야 견본의 왼쪽 52 DIP 위치 열을 배치할 수 있다.
- A2-N11·B30은 뷰의 도구 줄 API까지 제공했다. 이 가지의 DUT 장면에는 조립이 경로와 폼 도구 줄을 연결하기 전의 두 줄이 남는다. CSV 캐럿의 초기 위치와 확대 +4/−2 장면 역시 조립 몫이다.
- A9·B1의 기본 영어 Project 부제에는 3.18 DIP가 부족하다. 아래 조립 시험의 실측 결과다.

| 실패한 조립 시험 | 마지막 실행에서 확인한 이유 |
|---|---|
| `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` | 실행 설정에서 Home·Enter를 보낸 뒤 선택 파일이 없어 확인을 거부했다. 이 키 조합은 J41의 첫 파일 체크를 해제한다. |
| `fx_mon::the_monitor_picks_role_and_verb_and_shows_the_effect_class_before_sending` | 조립 시험이 예전 `수동 요청` 글로 단추를 찾는다. 현재 조작의 글은 `보내기`다(D34). |
| `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation` | 같은 Home·Enter 뒤 파일 범위는 유지됐지만 체크된 테스트 파일이 없어 시뮬레이션 확인에 도달하지 못했다. |
| `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 중단점 상태 칩에 파일·실행 중 위치까지 포함하는 옛 긴 표기를 기대했다. J36의 칩은 `일시 정지 · 중단점 · 7줄`이다. |
| `fx_ui1b::chrome::project_and_conversation_headers_fit_the_default_docks` | 기본 영어 Project 머리에서 셸이 부제 `bench-demo`에 67 DIP를 주고 실제 글꼴로 측정한 폭은 70.18 DIP다. 탐색기 전환 단추는 키트의 compact 모드를 쓴다. 기본 도크 머리의 폭 배분은 UIX의 셸·키트 몫이다. |
| `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | 요청 대기 상태의 팔레트 이유는 일치했다. Bench의 더 보기 메뉴에서 `벤치 설정…`과 `쓸 수 없음(벤치 요청의 응답을 기다리는 중)`이 결합된 메뉴 행을 찾지 못했다. UIX의 메뉴 등록·표시 연결을 확인해야 한다. |
| `lang::commands::the_five_buttons_name_their_operation` | 기본 모니터에서 `Enter manual session limit`이 본문에 그려진다고 검사한다. 이 입구는 이제 더 보기 아이콘이며 이름은 툴팁에 있다(D34). |
| `stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario` | 두 번째 실행에서 실행 설정을 연 뒤 Home·Enter를 누르자 범위가 `None`이었다(`author.rs:268`). 이 시험은 첫 행이 파일 범위 라디오이고 결과가 `Some(File)`이라고 가정한다. J41에서는 첫 행이 테스트 파일 체크다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | CSV 원문 위치 열의 기대값이 `.hbt line 4`와 `.hbt line 6`이다. C12에 맞춘 표시값은 `line 4`와 `line 6`이다. |

## 리드에게 요청

- `4fecef74`를 UIX에 합친 뒤 `fx_ui1b/chrome.rs:322`의 불필요한 가변 참조, 기본 도크 머리의 폭, Bench 더 보기 메뉴 이유를 확인한다. J34·J36·J41 및 C12·D34에서 달라진 조립 시험의 조작과 기대값도 위 표에 적었다.
- Problems 트리에 위치용 앞쪽 보조 열을 제공하고, DUT 도구 줄과 CSV·확대 장면을 조립한다. 공통 문서에 넣을 변경은 「문서 몫」에 정리했다.

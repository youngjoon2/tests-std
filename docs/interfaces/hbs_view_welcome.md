# 환영 쪽

## 38.4 시작 동작

환영 탭에는 제품 이름과 설명, 아이콘을 붙인 시작 목록, 최근 폴더 구역이 차례로 보인다. 각 최근 항목에 폴더 이름과 경로를 따로 표시하고, 긴 경로는 툴팁에서 전부 읽을 수 있다. 키보드로 고른 줄과 포인터로 누른 줄은 같은 동작을 요청한다. 시작과 최근 폴더 행은 키트 `hbs_ui::action_row`의 키보드 실행, 포인터 강조, 포커스 테두리와 툴팁을 공유한다.

빈 작업공간의 시작 동작은 `시뮬레이션 벤치에서 예제 열기`, `새 프로젝트…`, `내 벤치 설정…`, `폴더 열기…` 순서다(`WelcomeAction::ALL`, 38.4.1). 단추 넷 아래에 최근 폴더 목록이 선다(아래 「꾸러미 FX-UI1b (물결 2)」). `WelcomeView`는 선택할 때 발생한 한 번의 `WelcomeAction`을 조립에 전달한다. 초기 포커스는 예제 열기 단추다. 시작 행에는 순서대로 재생, 폴더, 벤치 모니터, 폴더 아이콘을 붙인다. 구역 머리는 보조 크기와 넓은 자간으로 표시하며 영어에서는 `START`, `RECENT FOLDERS`다. 예제 열기는 배포한 예제 프로젝트의 문서와 DUT를 작업공간에서 연다. 시작은 사용자에게 실행 설정을 보여준 뒤 받으며 별도 엔진과 시뮬레이터를 통과한다. 벤치 설정은 설정 흐름을 열고 폴더 열기는 셸의 경로 선택을 사용한다.

예제에는 DUT 프로필과 시뮬레이션 모델, 역할을 사용하는 시험을 둔다. 경로는 예제 루트에서 해석한다. 장비 파일, 소유자 프로필과 기계별 허가 없이 실행할 수 있어야 한다. 결과의 원천은 시뮬레이션이다.

### 38.4.1 새 프로젝트 (꾸러미 FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

- `새 프로젝트…`(`New project…`, `WelcomeAction::NewProject`)는 예제 열기 다음인 둘째 시작 행이다. 초기 포커스는 첫 행인 예제 열기에 둔다.
- 누르면 조립이 시스템 폴더 창(확인 단추의 글 `폴더 선택` / `Select folder`, 창의 언어. 꾸러미 UXR-L2)을 띄우고, 고른 폴더로 새 프로젝트 마법사를 연다(`hbstudio.md` 49.22.1, 마법사는 `hbs_view_dut.md` 38.3.1). 장비 없이 시뮬레이션으로 도는 프로젝트를 빈 폴더에 만든다.
- 벤치 연결 중이나 실행 중에는 예제 열기, 내 벤치 설정처럼 `쓸 수 없음(벤치 연결 또는 실행 중)`으로 꺼진 모양이다. 누르면 조립의 알림이 이유를 말한다.
- 팔레트의 `프로젝트: 새 프로젝트`가 이 단추와 같은 길로 마법사를 열고, 같은 때 같은 이유로 꺼진다(`hbstudio.md` 49.22.1, 수정 회차 1).
- 시험: `hbstudio`의 `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`(누름에서 열린 프로젝트까지), `fx_newprj::steps::under_a_bench_connection_the_new_project_is_not_opened`(꺼진 단추의 이유와 알림).

## 꾸러미 FX-UI1b (물결 2)

시험은 `hbstudio`의 `fx_ui1b::welcome`과 `fx_ui1b::palette`다.

- **최근 폴더**(FR-UXA-36, FR-GAP-16). 네 시작 행 아래 `최근 폴더`(`RECENT_HEADING`)에 UI 상태의 최근 폴더를 최신순으로 열 개까지 보인다. 이름과 경로는 별도 칸이다. 키보드와 포인터로 행을 고르면 `WelcomeRecent(i)`를 낸다. 조립이 `set_recent`로 목록을 준다.
- **쓸 수 없는 시작 동작**(FR-UXA-18). 벤치 연결 중이나 실행 중에는 예제 열기와 내 벤치 설정이 `쓸 수 없음(이유)`로 꺼진 모양이다(`set_unavailable`). 누르면 조립의 알림이 이유를 말한다.

## 꾸러미 BB3-FIX-UI: 쪽의 막대 (BB3-UI F1)

- 창이 환영 쪽보다 낮으면 쪽이 세로로 넘기고 키트의 막대가 쪽 위에 보인다(`ux.md` 4절, J57). 선택자 `welcome-page`. 시험: `src/lib.rs`의 `a_page_taller_than_the_window_shows_the_kit_bar`.

## 꾸러미 UXR-VIS: 가운데 정렬과 키

- 열은 페이지의 가운데(위아래와 좌우)에 서고, 창이 낮으면 위에서부터 스크롤한다. 최대 폭 520 DIP(UI 14), 바깥 여백은 `Space::Wide`.
- `WelcomeView::set_keys([Option<SharedString>; 4])`와 `keys()`: `WelcomeAction::ALL` 순서의 키. 동작 행의 끝에 보조 크기의 흐린 글로 보이고, 키가 없으면 비어 있다(선택자 `welcome-key-{행}:{키}`). 조립이 유효 키 표에서 준다(`hbstudio.md`).
- 시험: `src/lib.rs`의 `the_welcome_column_and_its_actions_follow_the_ui_size_and_fit_a_narrow_window`.

## 꾸러미 UXR-FLOW: 화면 언어와 다음 걸음

- **화면 언어.** 제목 아래 `화면 언어` / `Display language` 줄에 `LANGUAGES`의 차례로 나뉜 고르기 단추 둘이 있다. 단추의 글은 언어의 자기 이름이다(`language_name`: `English`, `한국어`, ADR 0070 B.5). 창의 언어인 단추가 눌려 있다. 누름은 `WelcomeLanguage(UiLanguage)`를 낸다. 뷰는 언어를 고르거나 저장하지 않는다: 조립이 설정 10을 쓴다.
- **다음 단계.** `set_guide(Some(파일 이름))`이면 제목 아래에 머리 `다음 단계` / `Next steps`(`GUIDE_HEADING`. 꾸러미 UXR-L3가 `다음 걸음` / `NEXT STEPS`에서 고쳤다, 판정 UXR-W의 「UXR-L2」 3)와 안내가 선다: `예제를 열었다 · {파일}`, 걸음 셋(`GuideStep::Run`, `Results`, `Debug`, 글은 `GuideStep::text`, 단추는 `button`: [실행…], [결과 보기], [디버그…]), [안내 닫기]. 단추는 `WelcomeGuide::Step(걸음)`과 `WelcomeGuide::Dismiss`를 낸다. 뷰는 실행을 시작하지 않는다. `guide()`가 보이는 안내의 파일이다.
- 시험: `hbstudio`의 `tests/flow/welcome.rs`.

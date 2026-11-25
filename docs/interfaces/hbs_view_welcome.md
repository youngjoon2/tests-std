# 환영 쪽

## 38.4 시작 동작

빈 작업공간에서 제공하는 세 동작은 순서대로 `시뮬레이션 벤치에서 예제 열기`, `내 벤치 설정`, `폴더 열기`다. `WelcomeView`는 선택할 때 발생한 한 번의 `WelcomeAction`을 조립에 전달한다. 초기 포커스는 예제 열기 단추다. 예제 열기는 배포한 예제 프로젝트의 문서와 DUT를 작업공간에서 연다. 시작은 사용자에게 실행 설정을 보여준 뒤 받으며 별도 엔진과 시뮬레이터를 통과한다. 벤치 설정은 설정 흐름을 열고 폴더 열기는 셸의 경로 선택을 사용한다.

예제에는 DUT 프로필과 시뮬레이션 모델, 역할을 사용하는 시험을 둔다. 경로는 예제 루트에서 해석한다. 장비 파일, 소유자 프로필과 기계별 허가 없이 실행할 수 있어야 한다. 결과의 원천은 시뮬레이션이다.

### 38.4.1 새 프로젝트 (꾸러미 FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

- 넷째 동작 `새 프로젝트`(`New project`, `WelcomeAction::NewProject`, 단추 `welcome-action-3`)가 세 동작 뒤에 선다. 앞의 셋의 차례와 자리, 초기 포커스는 그대로다. `WelcomeAction::ALL`은 넷이다.
- 누르면 조립이 시스템 폴더 창(`새 프로젝트를 만들 폴더 선택` / `Choose the folder to make the new project in`)을 띄우고, 고른 폴더로 새 프로젝트 마법사를 연다(`hbstudio.md` 49.22.1, 마법사는 `hbs_view_dut.md` 38.3.1). 장비 없이 시뮬레이션으로 도는 프로젝트를 빈 폴더에 만든다.
- 벤치 연결 중이나 실행 중에는 예제 열기, 내 벤치 설정처럼 `쓸 수 없음(벤치 연결 또는 실행 중)`으로 꺼진 모양이다. 누르면 조립의 알림이 이유를 말한다.
- 팔레트의 `프로젝트: 새 프로젝트`가 이 단추와 같은 길로 마법사를 열고, 같은 때 같은 이유로 꺼진다(`hbstudio.md` 49.22.1, 수정 회차 1).
- 시험: `hbstudio`의 `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`(누름에서 열린 프로젝트까지), `fx_newprj::steps::under_a_bench_connection_the_new_project_is_not_opened`(꺼진 단추의 이유와 알림).

## 꾸러미 FX-UI1b (물결 2)

시험은 `hbstudio`의 `fx_ui1b::welcome`과 `fx_ui1b::palette`다.

- **최근 폴더**(FR-UXA-36, FR-GAP-16). 단추 셋 아래에 `최근 폴더`(`RECENT_HEADING`)와 UI 상태의 최근 폴더(최근 것부터, 열 개까지)가 단추로 선다(`welcome-recent-{i}`). 글은 폴더 이름, 툴팁은 경로다. 누르면 `WelcomeRecent(i)`를 낸다. 조립이 `set_recent`로 목록을 준다.
- **쓸 수 없는 시작 동작**(FR-UXA-18). 벤치 연결 중이나 실행 중에는 예제 열기와 내 벤치 설정이 `쓸 수 없음(이유)`로 꺼진 모양이다(`set_unavailable`). 누르면 조립의 알림이 이유를 말한다.

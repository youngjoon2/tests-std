# 실행 패널과 실행 설정 계약 58

## 입력과 수명

조립은 실행 패널과 설정 창에 같은 `RunServices`를 준다. 묶음은 Station, Runs, Documents, Analysis, Navigator, WorkspaceContext, Project의 엔티티를 주어진 차례로 보관한다. 각 모델의 사건을 따라 읽으며 사용하지 않는 동안 타이머로 조회하지 않는다. 두 생성자는 UiAppearance, 포커스 순번, 창과 앱을 받고 실패 없이 엔티티를 만든다. 설정 창은 열린 탭의 문서 id도 받는다. 활성 문서와 공유 선택은 다른 값이다. 자료가 없는 시점의 프레임은 해당 값을 생략한다.

## 설정과 시작

- F4와 셸의 시작 명령이 설정 대화 상자를 연다. 한 파일 안의 전체, 한 테스트, 태그, 커서 위치의 테스트가 선택지다. 커서가 테스트 안에 있는지는 현재 분석의 개요와 공유 선택의 줄로 판단한다. 각 선택지는 제목, 실제 범위 및 사용할 수 없는 이유를 지닌다.
- DUT 목록은 프로젝트가 찾은 프로필들이다. 처음에는 문맥이 고른 프로필을 보이며 사용자가 선택하면 WorkspaceContext의 문맥을 바꾼다. 시뮬레이션과 벤치 실행을 구분한다. 벤치 실행에는 같은 DUT·벤치 파일에 대해 엔진이 보고한 현재 연결과 무장이 필요하다. 연결된 벤치가 없으면 그 이유를 보인다. 벤치 실행의 종료는 연결을 닫지 않는다.
- 설정의 확인 상태는 Run, SaveAndRun, Unavailable(이유), Working(진행 단계)이다. 입력에 저장 안 된 열린 문서가 있으면 `저장하고 실행`으로 보인다. 저장 답, 저장한 판의 분석 발행, 준비된 실행 입력을 사건으로 따라간 뒤 세션을 연다. 저장 실패 시 실제 오류가 보이고 실행 요청이 생기지 않는다. 다음 과정에 필요한 입력이 오기 전에는 `찾는 중`이다. 닫기 요청은 RunSettingsEvent::Close로 조립이 받는다.
- 패널의 마지막 실행 다시는 RunsSnapshot의 마지막 선택으로 같은 저장·분석·입력 확인을 거친다. 수동 무장 권한이나 벤치 실행 권한을 만들지 않는다. 설정 밖의 시작 요청은 대화 상자를 여는 사건이다.

### FX-START · 테스트 파일, 여러 프로필, 이미지, 실제 속도 (판정 96 물결 3; FR-UXB-25, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27, 판단 D-28의 화면 몫)

- **행의 차례.** 범위, 테스트 파일, 이미지, 실제 속도, DUT 프로필, 대상, 디버그, 실패 때 멈춤. 프레임에 `files`(프로젝트가 찾은 테스트 파일, 경로 차례), `chosen_files`(고른 차례), `chosen_profiles`, `images`(첫 프로필이 선언한 이미지 이름, 읽는 중이면 없음, 읽지 못하면 이유), `image_overrides`(`hbs_runs::RunImage`), `real_time`이 있다.
- **테스트 파일(FR-UXB-25, FR-GAP-10 (2)).** 탭이 테스트 파일이 아니어도(DUT 프로필의 탭) 설정이 열린다. 고르는 것은 프로젝트의 테스트 파일 하나 이상이다: 열린 탭이 테스트 파일이면 그것이 처음 고른 것이고, 아니면 아무것도 고르지 않았고 범위 행은 모두 `쓸 수 없음(고른 테스트 파일 없음)`이다. 행은 `Test file · <이름>`/`테스트 파일 · <이름>`, 고른 행의 상태는 `Selected`/`선택됨`이다. `select_files(files)`, `toggle_file(file)`. 프로젝트 밖의 파일은 `not a test file of the project · <경로>`/`프로젝트의 테스트 파일이 아님 · <경로>`로 거부한다. 범위는 고른 파일들의 것이다: 파일 범위 `File · <a>, <b>`/`파일 · <a>, <b>`, 파일이 둘 이상이면 테스트 행에 파일 이름이 붙고(`Test · <제목> · <파일>`), 태그는 모든 파일의 태그(합)이며, 다른 파일의 테스트도 고르는 이름은 한 파일 안처럼 거부한다(판단 D-16). 커서 범위는 커서가 있는 파일을 고르지 않았으면 `쓸 수 없음(커서가 있는 파일을 고르지 않음)`이다. 탭에 열린 고른 파일(활성 탭이든 아니든)의 범위는 그 문서의 지금 글의 분석에서 온다: 실행이 저장해 돌리는 글이다(`fix.md` F6). 그 분석이 지금 판의 것이 아니면 그 파일의 범위는 아직 모른다(`쓸 수 없음(<파일> · 분석이 낡음)`, `…현재 분석이 없음`). 탭에 없는 파일은 프로젝트 색인(저장된 바이트)이다. 고른 파일 가운데 저장 안 된 열린 문서가 있으면 확인은 `저장하고 실행`이다. 파일마다 그 파일 문서의 준비된 실행 입력(같은 DUT 프로필 사슬)을 기다려 한 실행으로 시작한다. 탭에 없는 파일은 문서로 열고, 연 요청이 답한 문서가 그 파일의 것이다: 탭이 경로를 다른 철자로 지녀도 같다(`fix.md` F7). 고른 파일에 문서가 없거나 두 경로가 한 문서면 `The chosen test file was not opened · <경로>`/`고른 테스트 파일이 열리지 않음 · <경로>`, `The same test file is chosen twice · <경로>`/`같은 테스트 파일을 두 번 고름 · <경로>`로 시작하지 않는다. 사슬이 다르면 `쓸 수 없음(고른 파일들의 DUT 프로필 실행 입력이 다름)`이다.
- **DUT 프로필(판단 D-28).** `select_duts(profiles)`, `toggle_dut(profile)`: 시뮬레이션은 하나 이상, 프로필 목록의 차례로 한 실행씩이다. 첫 프로필이 작업공간의 것이다(그 분석이 실행 입력이다). 마지막 하나는 빠지지 않는다. 벤치 실행은 하나다(`A bench run takes one DUT profile`/`벤치 실행은 DUT 프로필 하나로 돈다`). 여러 프로필의 확인은 `hbs_runs::Runs::begin_series`로 차례를 열고, 실행이 끝날 때마다 같은 세션에서 문맥을 다음 프로필로 바꿔 그 분석의 입력으로 다음 실행을 시작한다. 실행이 정지로 끝났거나 다음 입력을 짓지 못하면 남은 프로필은 돌지 않고 그 까닭이 차례에 남는다(`stop_series`). 끝나면 문맥은 첫 프로필로 돌아온다.
- **이미지(FR-FNB-27).** 행 `Image · <이름>`/`이미지 · <이름>`은 첫 프로필이 선언한 이름마다이고, 상태는 고른 파일의 경로 또는 `The DUT profile's file`/`DUT 프로필의 파일`이다. 선언이 없으면 `쓸 수 없음(DUT 프로필에 선언한 이미지 없음)`, 파일 이름이 프로필의 것이 아니면 `쓸 수 없음(DUT 프로필의 파일 이름이 아님 · <경로>)`, 사슬을 읽지 못하면 작업공간 읽기의 글이다. 뷰는 파일을 읽지 않는다(`fix.md` F5): 이름은 배경 실행기에서 작업공간의 읽기(`hbs_workspace::DutDocumentReader`, 모델의 한도 있는 사슬 읽기)가 준다. 읽기에는 그 프로필만 `extends`하고 아무것도 선언하지 않는 잎(`run_settings_image_names`, 파일 없음)을 주어, 읽는 사슬이 그 프로필과 그 부모의 저장본이다(엔진이 읽는 것). 첫 프로필이나 프로젝트의 스캔이 바뀔 때만 다시 읽는다. 행을 적용하면 고른 파일을 되돌리고(`clear_image`), 고르지 않았으면 `ImageFileWanted {name}` 사건을 낸다. 경로는 조립이 시스템 창으로 받아 `set_image(name, path)`로 준다(`hbstudio.md`). 프로필이 선언하지 않은 이름은 `The DUT profile declares no image · <이름>`/`DUT 프로필에 선언한 이미지가 아님 · <이름>`으로 거부한다. 뜻은 CLI `--image`와 같다(해시는 엔진이 머리에 적고, 프로필의 고정과 다르면 사전 점검 거절이다).
- **실제 속도(FR-GAP-14).** 행 `Real speed`/`실제 속도`, `set_real_time(on)`. 시뮬레이션에만 있다: 벤치 대상에서는 `쓸 수 없음(벤치 실행은 실제 시간)`이고 켜기를 `A bench run is in real time`/`벤치 실행은 실제 시간`으로 거부한다. 기록은 바뀌지 않는다.
- **디버그.** 디버그 실행은 테스트 파일 하나와 프로필 하나다(`A debug run takes one test file and one DUT profile`/`디버그 실행은 테스트 파일 하나와 DUT 프로필 하나로 돈다`). 이미지와 실제 속도는 디버그 실행에도 간다.
- **패널의 차례 줄.** DUT 프로필 구역 머리의 오른쪽에는 `<끝난 수> / <전체>`가, 그 아래 행에는 왼쪽에 프로필 이름, 오른쪽에 그 프로필의 상태가 보인다. 파일 이름은 행의 툴팁에 있다. 끝난 실행은 `RunSeries::worst_first` 순이며 기록이 있으면 단계와 판정별 수를 덧붙인다. 상태 아이콘은 종료 1·2에서 Error, 4에서 Warning, 0에서 Success, 3에서 Info이며 코드가 없으면 해당 실행의 수준을 따른다. 이어서 진행 중인 프로필의 상태, `아직 실행하지 않음` / `Not run yet`, 또는 `실행하지 않음 · <까닭>` / `Not run · <why>`가 프로필마다 나온다. 줄은 그 차례의 실행에만 붙는다(`fix.md` F2): 지금 실행이 차례의 실행이 아니면(`RunView::in_series` 거짓, 차례가 끝나거나 멈춘 뒤의 실행) 줄이 없고, 도는 실행의 줄은 그 실행 자신의 프로필 이름이다.
- **시험.** `tests/run/fx_start.rs`: 탭이 테스트 파일이 아닐 때의 파일 고르기와 그 범위, 두 파일의 범위·태그·이름 거부, 프로필·이미지·실제 속도의 선택과 벤치의 거부, 패널의 차례 줄(두 언어), 차례가 아닌 뒤의 실행에 차례 줄이 없음. 실제 엔진으로 도는 것과 다른 탭의 열린 글의 범위는 `hbstudio`의 `tests/fx_start`다.

## 실행 패널

RunFrame은 단계, 프로필, 실행 상태, 테스트 → 그룹 → step의 실제 프레임, 시작·정지·다시 실행의 가용성을 보존한다. 정지 요청은 요청 사건이 알려진 상태이고 끝남은 모델의 종료 사건에서 온다. 시작 거부는 엔진이 보낸 글을 보인다. 제어가 끊겨 결과를 확인할 수 없는 상태는 `결과 불명`과 Warning 아이콘을 쓴다. REPL, 벤치 무장, 일시정지 카운트다운은 해당 단계에 속한다. 이미 끝난 실행에는 정지를 요청할 수 없다. 디버그가 아닌 실행의 정지 단추는 `실행 중`과, 첫 정지만 받아들여진 `정지 요청됨`(`AcceptedStops::Cleanup`)에서 켜져 있다. `정지 요청됨`에서 누르면 두 번째 정지가 한 번 가고, 엔진은 정리를 건너뛰고 안전 순서로 간다(ux 7절, 설계 7장, 계약 36). 두 번째 정지가 받아들여진 뒤에는 `쓸 수 없음(정지가 이미 요청됨)`으로 꺼진다. 시작 중과 끝난 실행에서는 `쓸 수 없음(정지할 실행 없음)`이다. 디버그 실행의 정지는 디버그 띠의 표(계약 54)를 따른다: 두 번째 정지가 받아들여진 뒤(`AcceptedStops::SkippingCleanup`)에는 디버그 띠의 정지도 `쓸 수 없음(정지가 이미 요청됨)`으로 꺼진다(S3-C 판정 93절의 3). 꺼진 정지의 이유 `Stop already requested`/`정지가 이미 요청됨`은 두 실행에서 같다. 지정한 엔진 파일이 없거나 띄우지 못한 경우 그 시도의 원인을 남긴다. 다음 명시적 시작은 같은 자리를 다시 확인한다.

## 저장·결과를 기다리는 동안

판정 57의 차례로 작업공간이 준비한 실행 입력을 직접 받는다. 확인한 입력 가운데 저장할 열린 문서가 있으면 그 문서와 판을 하나씩 기억하고 모두의 저장 성공 사건과 새 분석을 기다린다. 저장 실패·새 편집·입력 변경은 이유를 보인다. 분석이 준 준비된 입력의 파일·프로필 사슬·다이제스트·기록 폴더로 세션을 시작한다. 세션 준비 사건에서 분석 키와 입력 다이제스트를 다시 대조하고 한 번만 실행한다. 조립이 준 한 서비스 묶음이 제 세션의 사건을 실행 모델에 전달하고 끝남을 확인하면 세션을 닫는다. 대화 상자가 실행 시작 뒤 닫혀도 이 처리는 이어진다. 마지막 실행 다시는 저장된 원래 파일·프로필·범위를 불러 같은 흐름을 거친다.

단추 세 개와 설정의 확인·취소는 키트 단추다. 범위와 DUT 목록은 배경에서 구하고 키트의 고정 높이 가상 목록에 싣는다. 한 번 누르기는 행 선택이고 Enter와 두 번 누르기가 고른 행을 적용한다. 결과 불명은 Warning 아이콘과 엔진의 종료 이유를 동반한다.

- `tests/surface`는 두 뷰의 서비스와 단계 낱말을, `tests/run`은 실제 프레임·거부 이유·정지 요청·끝 상태의 구별을 확인한다. `tests/run/second_stop.rs`는 재생 상대와 Station 세션을 상대로, `정지 요청됨`에서 켜진 정지 단추가 두 번째 정지를 한 번 보내고 그것이 받아들여진 뒤 두 언어의 이유와 함께 꺼지며 더 보내지 않는 것을 디버그가 아닌 실행과 디버그 실행(디버그 띠의 정지)에서 각각 확인한다.
- 창 없는 조립 시험은 재생 상대 프로세스가 Shift-F5와 정지 단추에서 각각 받은 정지 요청, 패널의 요청 확인과 정지 완료, 결과 모델이 읽은 손 중단 기록과 상대의 OS 종료를 확인한다. 창 닫기 시험은 정식 엔진 프로세스의 제어 EOF와 안전화 뒤 실제로 남은 중단 기록을 확인한다. 설정에서 범위와 DUT를 고르는 키, 확인 단추의 Tab·Enter와 꺼진 선택의 이유를 본다. 창 없는 설정 시험은 파일·테스트·태그·커서 안팎의 선택, 벤치 거부를 확인한다. 파일을 외부에서 바꾼 경우 저장을 거부하며 실행 세션이 한 개도 생기지 않는다.
- 한도 있는 감독기 아래의 손 제어 대화록은 편집한 문서의 저장된 판과 준비된 입력 다이제스트로 세션을 여는 것, 같은 선택의 마지막 실행 다시, 한 세션에 한 시작 지령을 확인한다.

표시명은 UX 3·7·7.1절, 동작은 설계 7·10장, EXE-8, SIM-6, UC-3.2와 UC-3.6을 따른다. 배치와 읽기 쉬움은 소유자 화면 확인표의 실행 설정·패널에서 본다.

## 5단계 · 디버그와 패널

엔진이 보고한 멈춤과 프레임에서만 한 단계 동작을 요청한다. 기록 걷기는 기록 줄·시계·원천을 사용하고, 미완 기록에 끝 프레임을 더하지 않는다.

실행 설정의 디버그 선택이 실행의 종류를 정한다. 중단점의 존재만으로 기록에 디버그 플래그를 붙이지 않는다. 벤치가 중단점·실패·일시 정지에 머무르면 엔진 시계로 정한 한계와 전원 공급 상태를 함께 보인다. 화면의 남은 시간이 0이 되어도 다음 엔진 관찰 전에는 기존 상태와 조작을 유지한다.

RunPanelError::Unavailable와 RunPanelEvent::Notice는 원인을 LocalizedText로 보관한다. 패널은 프레임을 만들 때 화면 언어로 표시한다. 조립의 알림에는 두 글을 전달하므로 이미 기록된 알림도 언어 전환 뒤에 같은 원인을 읽을 수 있다. `RunPanelError`의 글은 `text(UiLanguage)`뿐이다: 한국어를 고르던 `Display`를 지웠고(S7-LANG4) 실행 설정 대화상자의 확인·대상 거절 줄도 그 창의 언어로 쓴다. 그 줄(`RunSettingsFrame::message`)은 두 언어의 짝으로 지니고 화면 언어가 바뀌면 새 언어로 다시 쓴다. DUT 프로필의 이미지를 알 수 없는 까닭도 읽은 언어와 함께 기억해, 언어가 바뀌면 다시 읽는다(UXR-L2, 검토 I9).

### FX-LIVE · 멈춘 자리의 들여다보기 (FR-GAP-5, FR-UXB-1; 설계 8장 "실시간 들여다보기", UC-5.4 흐름 2)

- **언제.** 진행 중인 실행(끝나지 않음)의 마지막 디버그 관찰이 멈춤(`일시 정지`, `일시 정지 · 중단점`, `일시 정지 · 실패 또는 오류`)이고 들여다보기(`DebugChanged::inspection`, 계약 36의 FX-LIVE 절)를 지닐 때만 보인다. 실행 중, 정지 요청됨, 끝남에는 없다: 진행 중인 실행의 값은 그리는 순간 낡을 수 있다. 시뮬레이션과 벤치 실행이 같은 꼴이다.
- **행.** `RunPanel::inspection() -> Arc<[(SharedString, Icon)]>`. `show`가 실행 스냅숏과 Station 스냅숏이 바뀔 때 짓고 그리는 동안 계산하지 않는다. 위치 줄들 뒤에 아이콘과 글의 상태 라벨로 그린다. 차례:
  1. 잡고 있는 자원: `잡고 있는 자원 · <역할> · 상태 쌍 <쌍> · 놓는 동작 <동작> · <테스트|파일 범위|수동 조작> · <파일> · 줄 <n>`, 놓는 동작의 보유는 `… · <역할> · 놓는 동작 <동작> · …`, 핸들은 `… · 핸들 <이름> · <역할>.<스트림> · …`. 수동 조작의 보유에는 줄이 없다. 없으면 `잡고 있는 자원 없음`.
  2. 타깃 상태: 타깃이 없으면 `타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)`(Warning). 읽지 않았으면 `타깃 상태 · <역할> · 알 수 없음 · 이 실행에서 읽지 않음`, 답이 `done`이 아니면 `… · 알 수 없음 · 마지막 읽기 <수동 조작 결과 낱말>`(Warning). 읽었으면 그 값과 출처·원천·나이(아래 역할 읽기의 꼴, Info).
  3. 준비된 관측자: `준비된 관측자 · <watch always|watch never|expect|always|never|let|wait until|ask> · <역할>.<읽기> · <파일> · 줄 <n> · 판정 구간 시작 <time_text> · <시계> 시계`, 창이 열리기 전의 사건 줄은 `… · 판정 구간 시작 전`(수정 회차 1의 판단 2: ux 3절의 고정 문구 `창 이전`과 가까운 낱말을 쓰지 않는다. 영어는 `window not yet open` 그대로). 없으면 `준비된 관측자 없음`. 모드 `ask`는 base에 든 FX-ASK1의 판정 줄 모드다.
  4. 역할 읽기: 그 실행의 모니터(Station의 `monitor_of`: 시뮬레이션 실행은 엔진 세션과 실행 id(뒤에 바뀜, MON-FIX2: 실행의 시작 번호 `RunView::monitor_from`까지, 아래 「MON-FIX2」 절), 벤치 실행은 연결 세대)의 필드마다 마지막 값 `역할 읽기 · <역할>.<읽기>.<필드> · <값> · <출처> · <원천> · 나이 <time_text> · <시계> 시계`. 나이는 멈춤의 관찰 시각과 모니터의 마지막 배치 시각 가운데 늦은 것(그 값의 시계에서)까지이고, 그 시계의 시각이 없으면 `나이 알 수 없음`이다. 벤치 드라이버의 원천에는 `검증 수준 알 수 없음`이 붙는다(검증 수준은 모니터 패널이 팩의 선언으로 보인다). 값이 없으면 `역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)`(Warning).
     - 바로잡음(FU-RUN, main `db033b9`): 모니터가 보이는 수준은 팩의 선언이 아니다. 엔진의 벤치 관찰이 그 역할에 배선된 장비의 능력마다 준 `verification` 증거이고(엔진 `hbs.exe`가 이 PC의 적합성 기록에서 장비의 현재 적합성 키로 짓는다, `crates/hbs_cli/src/machine.rs`의 `session_evidence`), 팩의 선언(레지스트리의 타입)은 그 읽기가 어느 능력(그룹, 없으면 `base`)에 드는지를 정한다. 실행 패널은 레지스트리를 받지 않아 읽기의 능력을 모르므로 지금도 `검증 수준 알 수 없음`이다.
     - 뒤에 바뀜(FU-RUN, main `db033b9`): 값·출처·원천의 글(읽은 타깃의 글도)은 모니터의 행과 같은 `hbs_station::monitor::reading_text_in`이 짓는다(`hbs_station.md`의 「FU-RUN · 값의 글」). 글은 앞과 같다.
     - 뒤에 바뀜(FU-RUN2, main `9b3e1bb`): 조립이 모니터에 주는 레지스트리를 패널에도 준다(`RunPanel::set_registry`, 아래). 벤치 실행의 역할 읽기와 읽은 타깃의 값은 그 읽기 능력의 수준을 보인다: 그 실행의 연결의 관찰(`BenchSnapshot::observation`의 세션이 실행의 연결일 때)과 레지스트리를 모니터와 같은 찾기 `hbs_station::monitor::bench_readings`에 주어, 그 역할에 배선된 장비의 그 능력(읽기의 그룹, 없으면 `base`)의 증거를 `reading_text_in`에 넘긴다. 예 `역할 읽기 · psu.output.on · ON · 측정 · 벤치 드라이버 · 선언됨 · 나이 30 ns · 엔진 시계`. 레지스트리가 없거나, 그 연결의 관찰이 없거나, 그 역할이 관찰에 타입되지 않았거나, 장비에 그 능력의 증거가 없으면 앞과 같이 `검증 수준 알 수 없음`이다. 시뮬레이션 실행의 값은 앞과 같다(수준이 붙지 않는다).
       ```rust
       impl RunPanel {
           pub fn set_registry(&mut self, registry: Option<Arc<RegistrySnapshot>>, cx);   // 새것. 타입은 hbs_workspace::scenario_file::RegistrySnapshot
       }
       ```
       같은 레지스트리(내용 다이제스트와 세대가 같음)는 아무것도 바꾸지 않는다. 다른 것이면 다음 행을 그것으로 짓는다(`show`). 시험: `tests/run/fu_run2.rs`의 `each_bench_value_names_the_level_of_its_own_capability`(std 팩의 레지스트리, 두 언어: 같은 역할의 두 읽기가 다른 능력의 수준, 증거 없는 능력과 타입 없는 역할은 `검증 수준 알 수 없음`, 읽은 타깃도 제 장비의 수준), `without_the_registry_or_the_runs_observation_no_level_is_named`(레지스트리 없음, 다른 연결의 관찰, 관찰 없음). 조립의 시험은 `hbstudio`의 `tests/fu_run2`다.
- **상한.** 종류마다 `INSPECTION_ROWS_MAX`(8, [출발점]) 행이고 나머지는 엔진이 센 수(`*_omitted`)와 함께 `<머리> · 그 밖에 <n>개` 한 행이다(패널의 행은 가상 목록이 아니다, `END_FACTS_MAX`와 같다).
- 새 화면 라벨(두 언어): `Held resource`/`잡고 있는 자원`, `No held resources`/`잡고 있는 자원 없음`, `state pair {}`/`상태 쌍 {}`, `released by {}`/`놓는 동작 {}`, `handle {}`/`핸들 {}`, `test`/`테스트`, `file scope`/`파일 범위`, `manual operation`/`수동 조작`, `Target state`/`타깃 상태`, `no debugger role in this run`/`이 실행에 디버거 역할 없음`, `not read in this run`/`이 실행에서 읽지 않음`, `last read {}`/`마지막 읽기 {}`, `no state field`/`state 필드 없음`, `Armed observer`/`준비된 관측자`, `No armed observers`/`준비된 관측자 없음`, `judged from {} · {} clock`/`판정 구간 시작 {} · {} 시계`, `window not yet open`/`판정 구간 시작 전`, `Role reading`/`역할 읽기`, `no monitor values of this run`/`이 실행의 모니터 값 없음`, `Age {} · {} clock`/`나이 {} · {} 시계`, `Verification level unknown`/`검증 수준 알 수 없음`, `{} more`/`그 밖에 {}개`. 상태 낱말은 ux 3절의 고정 어휘(출처, 원천, `알 수 없음`, `쓸 수 없음(이유)`, 수동 조작 결과)뿐이다.
- **같은 멈춤의 들여다보기 다시(수정 회차 1의 F2).** 모델이 같은 토큰의 관찰에 받은 들여다보기를 바꿔 실으면(`hbs_runs.md`의 FX-LIVE 절) 패널은 다음 `show`에서 그것으로 행을 다시 짓는다. 토큰이나 받은 때로 행을 붙잡아 두지 않는다: 엔진이 더 쥐지 않은 보유를 지금의 것으로 보이지 않는다.
- **시험.** `tests/run/fx_live.rs`(손 값, 두 언어: 보유 셋, 타깃 셋(읽지 않음, 실패, 읽음), 관측자 둘과 센 수, 모니터 값과 나이, 빈 멈춤의 네 줄, 벤치의 원천, 멈춤이 아닌 상태와 끝난 실행에는 없음, 상한; 같은 벤치 멈춤에서 바뀐 들여다보기의 행: 쌍이 빠지고 타깃의 상태가 벤치 드라이버의 것), 조립 `hbstudio`의 `tests/fx_live`(실제 엔진). FU-RUN: 같은 파일의 `a_values_words_are_the_monitors_words`(여러 종류의 값·출처·원천과 이 판이 모르는 출처·원천의 역할 읽기와 읽은 타깃이 `reading_text_in`의 글 그대로임, 두 언어, 손 글).

### FX-ASK2 · 사람의 물음 (ADR 0043, GEN-R-21)

실행의 엔진이 사람의 줄을 물으면(`RunView::person`, `hbs_runs.md`의 FX-ASK2 절) 패널의 맨 위에 물음이 선다. 실행은 그것밖에 기다리지 않는다.

- **표면.** `RunPanel::person() -> Option<PersonFrame>`: 패널이 그린 물음의 실행과 토큰, 머리 `사람의 답을 기다림 · 질문`(`ask`) / `사람의 답을 기다림 · 지시`(`operator`), 실행이 보인 글, `<파일> · 줄 <n>`, 남은 시간, 답 단추들(낱말과 켜짐). `RunPanel::answer_person(answer)`는 단추와 같은 길이다. 단추의 id는 `person-yes`, `person-no`, `person-confirm`이다.
- **답.** `ask`는 [예]·[아니오], `operator`는 [확인]이다(`PersonWait::answers`). 누르면 그린 토큰의 답이 모델로 간다(`Runs::answer_person`). 답이 엔진의 답을 기다리는 동안 단추는 `쓸 수 없음(엔진 응답 대기)`이다. 모르는 줄 종류에는 단추가 없다(`이 버전이 모르는 값 <철자>`).
- **남은 시간.** 모델의 시계(`BackgroundExecutor::now`)로 잰 실제 시간이다: `남은 시간 약 <n>초 · 엔진 시계`(올림, 시계 이름은 아래 FX-ASK3의 C3). 1초마다, 물음이 바뀔 때 다시 짓는다. 시뮬레이션의 가상 시계는 묻는 동안 서므로 쓰지 않는다. 한계에 닿으면 모델이 `timeout`을 주고, 엔진이 물음을 끝내면 패널에서 사라진다.
- **정지와 일시 정지.** 단추를 바꾸지 않는다: [정지]와 디버그 조작은 지금처럼 쓸 수 있고, 엔진이 기다림을 거두면 물음이 끝난다.
- **새 화면 라벨(두 언어).** `Awaiting operator answer · {}`/`사람의 답을 기다림 · {}`, `Question`/`질문`, `Instruction`/`지시`, `About {} s left · {} clock`/`남은 시간 약 {}초 · {} 시계`(FX-ASK3 C3, 앞 판은 `· Real time`/`· 실제 시간`), `Yes`/`예`, `No`/`아니오`, `Confirm`/`확인`, `No question awaits an answer`/`답을 기다리는 물음 없음`, `The line does not take this answer`/`이 줄이 받지 않는 답`. 새 상태 낱말은 없다(`엔진 응답 대기`, `이 버전이 모르는 값`은 ux 3절의 것). 끝난 실행의 개수 줄은 `verdict_text_in`의 새 이유를 쓴다: `판정 불가(운영자 응답 시간 넘김)`.
- **시험.** `tests/run/fx_ask2.rs`(손 스냅숏, 두 언어: `ask`와 `operator`의 머리·글·자리·남은 시간·단추, 손 시계 30 s 뒤의 남은 시간, 답을 기다리는 동안 꺼진 단추와 거부, 물음이 끝난 뒤 없음; 손 기록 `answered.run.jsonl`의 개수 줄), `src/person.rs`의 남은 시간 올림, 조립 `hbstudio`의 `tests/fx_ask2`(실제 엔진, 클릭).

#### FX-ASK3 · 줄의 끝, 시계 이름, 포커스 순위 (FX-ASK2 검토의 F1, F2, F3, C2, C3)

- **시계 이름(C3).** 남은 시간 줄은 ux 3절의 시계 이름을 쓴다: `남은 시간 약 <n>초 · 엔진 시계` / `About <n> s left · Engine clock`. 모델의 시계는 이 PC의 단조 카운터이고, 그 시계 이름이 `엔진`이다(벤치 실행의 엔진이 그 카운터로 돈다, `hbs_engine.md` 17.1). 시뮬레이션의 가상 시계는 묻는 동안 서므로 쓰지 않는다. 앞 판의 `실제 시간`은 ux 3절의 시계 이름이 아니었다. 모델이 한계를 재지 못하면(`PersonWait::deadline`이 `None`, `hbs_runs.md`의 FX-ASK3) 그 줄은 `남은 시간 · 쓸 수 없음(한계를 잴 수 없음)` / `Time left · Unavailable (limit cannot be measured)`이고 다시 짓지 않는다.
- **머리(C3).** `사람의 답을 기다림 · 질문|지시`는 패널의 화면 라벨이고 상태 낱말이 아니다(실행 상태는 `실행 중` 그대로). 정보 아이콘과 함께 그린다(앞 판은 경고 아이콘이었다).
- **줄의 끝(F1, C2).** 엔진이 더 묻지 않고 그 줄이 사람의 답 없이 끝났으면(`RunView::person_end`) 물음 자리에 그 끝이 선다: 머리 `<질문|지시> · <답의 낱말>`(지금은 `질문 · 운영자 응답 시간 넘김` / `Question · Operator did not answer in time`, ux 3절의 고정 문구), 글, `<파일> · 줄 <n>`, 단추 없음, 경고 아이콘. 다음 물음과 실행의 끝이 지운다. `RunPanel::person_end() -> Option<PersonEndFrame>`(`id`, `token`, `heading`, `text`, `place`)이 그 틀이다. 모르는 답 철자는 `이 버전이 모르는 값 <철자>`다. 끝난 물음에 간 답의 거부는 알림이 아니다(모델이 제어 오류를 내지 않는다). 그래서 벤치에서 한계 뒤에 누른 [확인]은 답한 것으로 보이지 않고 그 줄의 끝(`운영자 응답 시간 넘김`)이 보인다.
- **포커스 순위(F2).** 패널의 Tab 순위는 겹치지 않는다: 패널 자신의 아홉(`tab_index + 0..8`), [결과 보기](`+ 9`), 중단점 목록과 그 단추 셋(`+ 10..13`, `breakpoints::TAB_STOPS`), 그다음 사람의 줄의 답 단추(`+ 14`, `+ 15`). 앞 판은 답 단추가 `+ 11`, `+ 12`라 중단점 단추와 같은 순위였다.
- **새 화면 라벨(두 언어).** `{} · {}`(줄의 끝 머리, 둘 다 기존 낱말), `About {} s left · {} clock`/`남은 시간 약 {}초 · {} 시계`, `Time left · Unavailable (limit cannot be measured)`/`남은 시간 · 쓸 수 없음(한계를 잴 수 없음)`. 새 상태 낱말은 없다(`엔진`, `쓸 수 없음(이유)`, `운영자 응답 시간 넘김`은 ux 3절의 것).
- **시험.** `tests/run/fx_ask3.rs`: `a_bench_line_the_engine_ended_shows_its_end_without_a_notice`(station과 재생 상대 엔진의 벤치 실행, 손 대본 `tests/run/bench-person.peer`: 남은 시간 `남은 시간 약 2초 · 엔진 시계`, 머리의 정보 아이콘, 모델의 한계에서 간 `timeout`의 거부와 클릭한 [확인]의 늦은 거부에 알림 없음, 첫 줄의 끝 `timeout`, 둘째 줄의 끝 `지시 · 운영자 응답 시간 넘김`이 두 언어로 경고 아이콘과 함께 그려짐, 실행의 끝에 없음, 보낸 줄이 대본의 줄), `the_answers_of_a_question_take_their_own_places_in_the_tab_order`(손 스냅숏: Tab이 지나는 핸들의 순위가 모두 다르고 답 단추 둘이 새 자리). `src/person.rs`의 `the_time_left_is_whole_seconds_rounded_up_on_the_engine_clock`.

### FX-BRK · 중단점 목록 (판정 96, FR-GAP-23, FR-UXB-30)

패널의 맨 아래에 중단점 목록이 있다(`ux.md` 7.1절의 「중단점 목록」). Zed 디버거 패널의 Breakpoints가 본보기다.

```rust
impl RunPanel { pub fn breakpoints(&self) -> Entity<BreakpointList>; }
pub enum BreakpointAction { GoTo, Remove, RemoveAll }
pub struct BreakpointListRow { pub document: DocumentId, pub entry: Breakpoint, pub row: Option<usize>,
    pub target: BreakpointTarget, pub mark: GutterMark, pub place: SharedString, pub text: SharedString,
    pub state: Option<(SharedString, Icon)>, pub file: Option<SharedString> }
pub struct BreakpointPrompt { pub id: SharedString, pub spec: ModalSpec }          // 사건
pub enum BreakpointListEvent { GoTo { document: DocumentId, line: LineId }, Notice(LocalizedText) }
impl BreakpointList {   // Focusable(목록의 포커스), EventEmitter<BreakpointListEvent>, EventEmitter<BreakpointPrompt>
    pub fn rows(&self) -> Arc<[BreakpointListRow]>;
    pub fn list(&self) -> Entity<VirtualList>;
    pub fn selected(&self, cx: &App) -> Option<usize>;
    pub fn confirming(&self) -> bool;
    pub fn reason(&self, action: BreakpointAction, cx: &App) -> Option<UiPhrase>;
    pub fn perform(&mut self, action: BreakpointAction, cx) -> Result<(), RunPanelError>;
    pub fn answer_remove_all(&mut self, id: &str, choice: usize, cx) -> bool;
}
pub const LINE_TEXT_CHARS_MAX: usize = 60;
```

- **한 진실**(FX-BRK 판단 1). 목록은 중단점을 두지 않는다. 열린 문서 가운데 중단점이 있는 것(`Documents::breakpoint_documents`)마다 gutter가 그리는 같은 답(`Documents::shown_breakpoints`, `hbs_workspace.md`의 FX-BRK 절)으로 행을 짓는다. 행은 중단점, 문서, 분석, 폴더, 언어의 사건 때 백그라운드에서 다시 짓고, 그리기는 지은 행만 읽는다. 행은 키트의 가상 목록(`VirtualList`)이고 높이가 고정이다.
- **행.** gutter와 같은 표식(`GutterMark`), `{파일} · 줄 {n}`, 줄의 원문 앞부분(앞 공백을 빼고 `LINE_TEXT_CHARS_MAX`자, 넘으면 `…`), 상태, 파일의 사실이다. 파일은 연 폴더 안이면 폴더에서의 경로를 `/`로 이은 것이고, 밖이면 전체 경로다.
  - 상태는 `BreakpointTarget::reason_in`의 낱말(경고 아이콘)이다. 풀 수 없어 `Pending`이면 그 오류(`BreakpointError::message_in`)가 ` · ` 뒤에 붙는다. `Moved`는 라벨 `줄 {n}에서 멈춤`/`Stops at line {n}`(정보 아이콘), `Here`는 없음이다.
  - 파일의 사실(경고 아이콘): `디스크에 파일 없음`/`File not on disk`, `프로젝트 폴더 밖의 파일`/`File outside the project folder`, `파일을 확인하지 못함 · {원인}`/`Could not check the file · {cause}`, `프로젝트 폴더를 확인하지 못함 · {원인}`/`Could not check the project folder · {cause}`. 지워진 파일의 중단점은 숨기지 않는다(판단 3).
  - 차례는 문서를 연 차례, 문서 안에서는 줄의 차례이고 위치 잃음은 끝이다. 다시 지어도 선택은 같은 중단점에 남고, 그 중단점이 없어졌으면 같은 자리의 행이다.
- **조작.** 키(목록에 포커스가 있을 때, 수식 없이), 단추, `perform`이 같은 일을 한다. 쓸 수 없으면 `reason`의 이유로 거절하고, 단추는 그 이유로 꺼진 모양이다(`Button::unavailable`).
  - `Remove`(Backspace, Delete, [지우기]): 고른 행의 중단점을 문서가 지금 쥔 모음에서 찾아 `remove_breakpoint`로 뺀다. 행은 곧바로 빠지고 다음 행이 골라진다.
  - `GoTo`(Enter, [줄로 가기]): `GoTo { document, line }` 사건. 위치 잃음은 `쓸 수 없음(중단점 위치 잃음)`이다.
  - `RemoveAll`([모두 지우기]): 지금 문서들이 쥔 모음을 세어 `BreakpointPrompt`(제목 `중단점 모두 지우기`, `중단점 {n}개를 모두 지울까요?`, 파일마다 `{파일}: {수}`, 답 `취소`·`모두 지우기`, 기본과 Escape는 `취소`)를 낸다. 호스트가 답을 `answer_remove_all`로 돌려준다. `1`이면 센 모음만 `clear_breakpoints`로 지우고, 그 사이 센 파일의 모음이 바뀌었으면 아무것도 지우지 않고 알림 `물은 뒤에 중단점이 바뀌어 아무것도 지우지 않음`을 낸다. 물은 뒤에 다른 파일에 건 중단점은 세지 않았으므로 남는다. 물음이 떠 있는 동안 모든 조작은 `중단점 모두 지우기 확인 중`이다.
  - 거절과 알림은 `BreakpointListEvent::Notice`이고 패널이 `RunPanelEvent::Notice`로 넘긴다.
- **실행 중**(판단 2). 목록이 바꾼 모음은 `BreakpointChange`를 내고, 디버그 실행의 교체(위 5단계)가 F9의 것과 같은 길로 엔진에 보낸다. 엔진이 받을 때까지 그 파일의 행은 `중단점 확인 대기`다.
- **Space가 없다.** Zed의 켜고 끄기는 꺼 둔 채 남는 중단점이 모델에 없어 두지 않았다(`ux.md` 7.1).
- 포커스 순번: 목록은 패널의 `tab_index + 10`, 단추 셋은 그 뒤 셋이다.
- 시험: `tests/run/fx_brk.rs`. 조립을 거친 것(gutter와 같은 상태, 팔레트, 셸의 물음, 디버그 실행)은 `hbstudio`의 `fx_brk`다.

### FX-REPLAY · 계획 재생 (판정 96 물결 3; FR-GAP-4, FR-UXB-2, FR-ALL-09)

실행도 기록 걷기도 없을 때 디버그 키는 테스트 파일의 계획 재생을 걷는다(설계 8장: 위치 모델은 하나, 원천은 넷; DEB-6, ux 7절). 패널이 그 재생을 지닌다. 결과 보기가 기록 걷기를 지니는 것과 같다. 재생은 조립이 연다(`hbstudio.md`의 FX-REPLAY 절).

```rust
pub struct ReplayStart { pub document: DocumentId, pub key: AnalysisKey, pub replay: Replay,
    pub files: Arc<[(DocumentId, u32, Revision)]>, pub inputs: Arc<[(Digest, Arc<Path>)]> }  // Clone, Debug
pub struct ReplayFrame { pub document: DocumentId, pub step: Option<StepRef>, pub file: Option<Arc<Path>>,
    pub stale: bool, pub position: SharedString, pub clock: SharedString,
    pub actions: [ActionState; 5], pub stop: ActionState }                                   // Clone, Debug, PartialEq, Eq
impl ReplayFrame { pub fn action(&self, command: DebugCommand) -> &ActionState; }
pub struct ReplayChanged;                                                                    // 사건
pub const PLAN_REPLAY: UiPhrase;                                                             // `Plan replay` / `계획 재생`
impl RunPanel {
    pub fn replay(&self) -> Option<ReplayFrame>;
    pub fn start_replay(&mut self, start: ReplayStart, cx) -> Result<(), RunPanelError>;
    pub fn replay_command(&mut self, command: DebugCommand, cx) -> Result<(), RunPanelError>;
    pub fn end_replay(&mut self, cx);
}
```

- **새 계산 없음.** 자리와 답은 `hbs_debug`의 것이다(계약 54의 4.2·4.4·5.3·5.4절). 패널은 재생을 배경 실행기에서 움직이고(`Replay::execute`, 움직인 뒤 여섯 조작의 `availability`), 바탕의 바뀜을 알리고(4.3절), 답을 낱말로 짓는다. 움직이는 동안 재생은 배경에 있고 조작은 `쓸 수 없음(계획 재생 위치를 찾는 중)`이다. 그동안 온 바탕의 바뀜은 재생이 돌아온 뒤 알린다.
- **`start_replay`.** 진행 중인 실행이 있으면 `다른 실행이 진행 중임`, 재생이 이미 있으면 `계획 재생이 열려 있음`으로 거절한다. 바탕의 문서가 이미 다른 판이거나 문서의 분석 키가 `key`가 아니면 곧바로 낡음이다.
- **바탕(계약 54의 4.3절).** `files`의 문서가 바뀌면(`DocumentEvent::Changed`) `Document { file, revision }`, 닫히면 `Input`이다. 재생의 문서의 분석이 `key`가 아니게 되면(`Analysis::now`와 견줌: 판이 다르면 `Document`, 레지스트리·입력·문맥이 다르면 `Input`) 알린다. 한 번 낡으면 다시 현재가 되지 않는다.
- **조작.** `replay_command`는 재생 표의 칸이다(`ReplayFrame::action`과 같은 답, 이유는 실행의 디버그 띠와 같은 낱말: `계획 끝`, `낡음`, `진행 중인 실행 없음`(Pause), `반복 횟수 알 수 없음`, `끝남`). Stop은 그 자리에서 재생을 끝낸다(`end-replay`): 패널은 재생을 버린다. 다음 디버그 키가 새 재생을 연다.
- **실행이 이긴다.** 실행이 시작되면(현재 실행이 끝나지 않음) 재생은 끝나고 위치는 실행의 것이다. 패널의 정지(Shift+F5, [정지])는 진행 중인 실행이 없고 재생이 있으면 재생의 Stop이다. 끝난 디버그 실행의 디버그 띠 대신 재생의 띠를 그린다: 한 번에 한 원천이다.
- **띠.** 위치 줄 `계획 재생 · 계획 · <파일> · 줄 <n>`(낡으면 `계획 재생 · 계획 · 낡음 · <파일> · 줄 <n>`, Refresh 아이콘), 끝에서는 `계획 재생 · 계획 · 계획 끝`, 첫 자리의 회차를 모르면 `계획 재생 · 계획 · 위치 알 수 없음 · 반복 횟수 알 수 없음`. 시각 줄 `계획 시간 · 상대 시계`(재생의 자리에는 시각이 없고 시계는 `상대`다, ux 3절). 위치 낱말 `계획`과 시계 이름 `상대`는 계획의 낱말을 짓는 한 곳 `hbs_plan::words`의 `POSITION`, `RELATIVE`이고 `hbs_workspace::plan_words`로 닿는다(꾸러미 FU3-KIT K1. 앞에는 `hbs_workspace`의 `PLAN_POSITION`, `PLAN_CLOCK`). 단추는 디버그 띠의 다섯(계속, 일시 정지, Step Over, Step In, Step Out)이고 같은 포커스 순번이다. 파일은 그 자리의 다이제스트를 가진 입력 하나의 이름이고, 없거나 둘이 다른 경로면 `파일 알 수 없음`이다.
- **`ReplayChanged`.** 재생이 열리고 움직이고 낡고 끝날 때 낸다. 조립이 `replay()`를 읽어 문서의 보기에 자리를 표시한다.
- 새 화면 라벨(두 언어): `Plan replay`/`계획 재생`, `Plan time · {clock} clock`/`계획 시간 · {clock} 시계`, `End of plan`/`계획 끝`(디버그 띠에 있던 글), `Position unknown · Iteration count unknown`/`위치 알 수 없음 · 반복 횟수 알 수 없음`, `Locating plan replay position`/`계획 재생 위치를 찾는 중`, `No plan replay`/`계획 재생 없음`, `A plan replay is open`/`계획 재생이 열려 있음`. 상태 낱말은 ux 3절의 `계획`, `낡음`, `쓸 수 없음(이유)`뿐이다.
- 시험: 패널을 띄우려면 작업공간의 분석 계획이 있어야 해서 조립의 시험이 본다(`hbstudio`의 `tests/fx_replay`).

## 7단계 · 단추는 조작의 이름이다 (S7-LANG2)

단추의 글은 조작의 이름이고 상태 낱말이 아니다(`ux.md` 3절, 7.1절의 `Continue, Pause, Stop`). 디버그 도구 막대의 일시 정지는 `Pause`/`일시 정지`다. 실행 설정의 확인 단추는 하는 일이 진행되는 동안에도 꺼진 채 그 조작(`Save and run`/`저장하고 실행`, `Run`/`실행`)을 보이고, 지금의 상태는 그 옆에 `RunSettingsFrame::confirm_status()`로 보인다: 검토 대기, `저장 중`·`세션 시작 중`(선언된 짝), 답을 기다리는 `찾는 중`.

```rust
impl RunSettingsFrame {
    pub fn confirm_label(&self) -> String;            // 조작의 이름, 또는 쓸 수 없음(이유)
    pub fn confirm_status(&self) -> Option<String>;   // 하는 일이 진행되는 동안의 상태, 아니면 None
}
```

## FX-UI2 · 실행 화면의 결함 수정 (판정 96)

- **한 테스트는 정확히 하나다(판단 D-16, FR-ALL-01).** 설정의 「테스트 · X」와 「커서 위치의 테스트 · X」는 그 테스트의 이름(설계 6.7: 첫 `id`, 없으면 제목)을 `RunScope::Test`로 보낸다. 엔진은 제목이나 `id`가 그 이름인 테스트를 모두 고르므로, 같은 파일의 다른 테스트의 제목이나 `id`도 그 이름이면 그 선택지는 `쓸 수 없음(다른 테스트도 고르는 이름 · <이름>)`이다. 첫 일치를 고르지 않는다. 표시 글은 제목이다.
- **실행이 없으면 단계 낱말이 없다(FR-ALL-11, FR-UXB-7).** 현재 실행이 없을 때 패널의 첫 줄은 다음 실행의 대상이다: `대상 · 시뮬레이션 실행`, `대상 · 벤치 실행`(설정 창과 같은 글), 고르지 않았으면 `대상을 고르지 않음`. 실행이 있으면 지금처럼 요청이나 기록의 단계다.
- **끝난 실행에는 실행 중 위치가 없다(FR-ALL-10).** 실행이 끝나면 마지막 디버그 보고의 프레임을 `실행 중`으로 보이지 않는다. 프레임은 비고, 디버그 띠의 위치 줄은 그 실행의 끝 낱말이다.
- **끝난 까닭은 한 낱말이다(FR-UXB-14).** 디버그 띠의 위치 줄과 실행 상태 줄은 끝난 실행에 같은 글(`RunOutcome::message_in`)을 쓴다: `정지 완료`, `끝남 · 제어 상실 · <이유>`, `엔진 종료 · …`.
  - **FX-UI2d · 끝난 실행의 기록 사실(판정 96, 판단 D-1, FX-STOP 요청 3).** 끝난 실행의 결과(`RunOutcome::results`)가 기록을 가지면, 실행 상태 줄 아래에 그 기록의 사실이 한 줄씩 상태 라벨로 온다. 결과 보기와 `hbs run`의 결과 줄과 같은 사실이고 그 차례다.
    - 정지가 끊은 테스트: `중단(정지) · <제목>`, `중단(두 번째 정지) · <제목>`(Warning).
    - 정지로 돌지 않은 선택 테스트: `미평가(정지) · <제목>`(Info).
    - 노드 오류: `노드 오류 · <파일> · 줄 <n> · <단계> · <원인>`(Error).
    - 받아들인 정지: `정지 · <파일> · 줄 <n>`, `두 번째 정지 · 위치 없음`(Warning).
    - 파일은 기록 머리의 입력에서 찾은 이름이다(`RunResults::input_path`). 찾지 못하면 `파일 알 수 없음`이다.
    - 패널의 줄은 가상 목록이 아니므로 앞의 셋은 종류마다 `END_FACTS_MAX`(8)줄까지 보인다. 나머지는 `외 <n>건 · 결과에 있음` / `<n> more in the results` 한 줄로 센다. 전부는 결과 보기에 있다.
    - 줄은 결과가 바뀌거나 언어가 바뀔 때 `show`에서 짓고 그리기에서 짓지 않는다. `RunPanel::end_facts()`가 그 줄과 아이콘이다.
    - 시험: `tests/run/fx_ui2d.rs`(`hbs_runs::fixtures`의 손 기록을 실행 폴더에서 읽고 `fixtures::stopped`로 끝난 실행을 보인다).
  - **FX-UI2e · 모든 끝의 낱말(판정 96; FX-UI2d 요청 2, FX-ENG4 요청 3, FX-RES 요청 2).** 실행의 끝(FX-ENG4)이 남긴 돌지 않은 테스트의 줄과 아래 판정 요약의 `미평가(<끝>)`는 그 끝의 낱말이다(`hbs_cli.md` 7.6절의 표): `미평가(안전 상태로) · <제목>`, `판정 · 미평가(포트 상실) 1 · 오류 1` / `Verdicts · Not evaluated (Port lost) 1 · Error 1`. 전에는 정지 밖의 끝이 `미평가(이 버전이 모르는 값 <철자>)`였다. 낱말은 결과 보기와 같은 `hbs_runs`의 표 하나다(계약 36의 FX-UI2e 절). 패널의 소스는 바뀌지 않았다: 이미 그 표의 함수(`not_run_verdict_in`, `verdict_counts_in`)를 불렀다. 시험: `tests/run/fx_ui2e.rs`(손 기록 `ENDS_RECORD`와 `PORT_LOST_RECORD`를 실행 폴더에서 읽고 `fixtures::finished`로 끝난 실행을 보인다. 두 언어).
  - **FX-UI3 · 끝이 끊은 테스트와 끝의 줄(판정 96; FX-END 요청 2, FX-ENG5 요청 2).** 끊긴 테스트의 줄은 그 끝을 이유로 단다: 사람의 정지는 지금처럼 `중단(정지) · <제목>`, 줄이 따로 없는 끝은 `중단(안전 상태로) · <제목>`(`hbs_runs::aborted_by_end_in`). 판정 요약도 같은 낱말이다(`판정 · 중단(안전 상태로) 1`). 정지 줄 뒤에 `RunResult::ends`마다 `<끝> · <파일> · 줄 <n>`, 위치가 없으면 `<끝> · 위치 없음`의 Warning 줄이 온다. 첫 끝과 그 뒤의 끝 모두다. 전에는 줄이 따로 없는 끝이 끊은 테스트에 줄이 없고(정지가 끊은 테스트만 보였다), 끝 자체의 줄도 없었다. 시험: `tests/run/fx_ui3.rs`(FX-END의 손 기준 `fixtures/s7/ends/make-safe.run.jsonl`과 손 기록 `LATER_END_RECORD`. 두 언어).
  - **FX-CLEAN · 끝이 판정 줄을 끊은 실행(판정 「FX-UI3의 요청에 대한 판정」 1).** 끝이 끊은 판정 줄의 `미평가(<끝>)`는 결과 보기의 행이다(`hbs_view_results.md` FX-UI3 절의 「그 뒤에 한 것」). 패널은 실행을 판정 줄이 아니라 테스트와 끝으로 말하므로 소스를 바꾸지 않았다. 판정 줄을 끊은 그 끝은 같은 표의 낱말로 보인다: `중단(안전 상태로) · <제목>`, 끝의 줄 `안전 상태로 · <파일> · 줄 <n>`, 요약 `판정 · 중단(안전 상태로) 1`. 사람의 정지가 먼저 끊고 뒤에 "안전 상태로"가 오면 테스트의 이유는 `중단(정지)`이고 끝의 줄이 둘이다. 어느 줄에도 `이 버전이 모르는 값`이 없다. 시험: `tests/run/fx_clean.rs`(FX-ENG5의 손 기준 `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`. 두 언어).
  - **FX-RES · 판정 요약과 결과로 가는 길(판정 97 1, FR-UXB-33).** 끝난 실행의 실행 상태 줄 바로 아래, 기록 사실 위에 그 기록의 테스트 판정을 센 줄이 온다: `판정 · 통과 2 · 실패 1 · 중단(정지) 1` / `Verdicts · Passed 2 · Failed 1 · Aborted (Stop) 1`.
    - 낱말은 ux 3절 판정 축의 고정 어휘와 그 이유다(`hbs_runs::verdict_counts_in`, 계약 36의 FX-RES 절). 차례는 판정 축의 차례이고, 한 판정의 이유들은 기록에 처음 나온 차례다. 정지가 끊은 테스트는 `중단(<정지>)`, 정지로 돌지 않은 선택 테스트는 `미평가(<이유>)`다. 어떤 테스트도 갖지 않은 판정은 적지 않는다(0을 적지 않는다).
    - 기록이 끝나지 않았으면 ` · 기록 미완`을 붙인다.
    - 아이콘은 가장 나쁜 것이다: 실패나 오류가 있으면 Error, 판정 불가·중단·기록 미완이면 Warning, 모두 통과면 Success, 그 밖은 Info.
    - 기록이 없거나 읽지 못한 실행은 수를 짓지 않는다: `결과 · <이유>` / `Results · <reason>`(Warning, `ResultsError::message_in`. 예: `결과 · 쓸 수 없음(알려진 실행 기록 없음)`). 테스트가 없는 기록(거부)은 이 줄이 없다. 실행 상태 줄과 단계 줄이 끝을 말한다.
    - `RunPanel::end_summary()`가 그 글과 아이콘이다. 기록 사실처럼 결과나 언어가 바뀔 때 `show`에서 짓는다.
    - **[결과 보기]**(`Show results`). 끝난 실행의 단추 줄에 있다. 누르면 패널이 `ShowResults` 사건을 낸다. 조립은 결과 패널을 포커스와 함께 앞으로 낸다(`hbstudio.md` 49.11.1.1). 결과 보기는 이미 그 실행의 기록을 보인다.
    - 시험: `tests/run/fx_res.rs`(판 1의 실패 기록과 통과 기록, 판 2의 정지 기록, 기록 없는 거부, 실행 중, 단추의 사건).
- **정지 단추의 이유(FR-ALL-23, FR-UXB-15).** 보낸 정지의 답을 기다리는 동안(`RunView::stop_pending`, 계약 36) 정지는 `쓸 수 없음(엔진 응답 대기)`이다(ux 3절 벤치 요청 축과 같은 뜻). 시작 답을 기다리는 동안은 `쓸 수 없음(시작 중)`이다. 키와 명령의 정지도 단추와 같은 이유로 거절한다(디버그 실행 포함).
- **실행 전 확인을 키보드로 끝까지 읽는다(FR-ALL-13).** 확인 화면의 줄 목록에는 줄 커서가 있다. 화면 안에 포커스가 있는 동안 위·아래, Page Up·Page Down(4줄), Home·End가 커서를 옮기고 그 줄을 보이는 자리로 스크롤한다. 커서 줄에는 `>` 표시가 붙고, `<k> / <n>줄 · 위, 아래, Page Up, Page Down, Home, End`가 보인다. 줄의 위치는 그 줄이 든 파일과 줄 번호이고, 받아들인 문서가 다르면(DUT 프로필 변경이 올린 테스트 줄) 그 문서를 뒤에 붙인다. 앞 세션의 기록을 알 수 없으면(`RunReview::record`) 그 이유가 목록 위에 보인다.
- **다시 실행의 확인은 앞으로 나온다(FR-UXB-4).** Ctrl+Shift+F5의 확인 화면이 패널에 그려질 때 패널은 `RevealReview` 사건을 낸다. 조립은 이 사건에 실행 패널을 앞으로 낸다(포커스는 패널이 이미 확인 화면의 취소에 둔다).
- `run_inputs_reason(UiLanguage, &RunInputsReason)`은 실행 입력이 없는 까닭을 설정 창과 같은 글로 준다. 벤치 허가 대화상자가 테스트 묶음을 제안하지 못하는 까닭에 쓴다.
- 시험은 `tests/run/fx_ui2.rs`에 있다.

## FX-UI2b · 실행 화면의 나머지 (판정 96)

- **실행 중 위치의 파일과 회차(FR-UXB-26, FR-GAP-20의 (3)).** 실행 중 프레임의 줄은 `실행 중 · <종류> · <제목> · <파일> · 줄 <n>`이다. 파일은 요청의 입력에서 프레임의 다이제스트로 찾은 파일 이름이고, 찾지 못하거나 이름이 다른 두 입력이 그 바이트를 가지면 `파일 알 수 없음`이다. 반복 안의 프레임은 회차마다 ` · <k>회 / <전체>회`(영어 ` · iteration <k> / <total>`)를 붙인다. 전체는 실행한 바이트의 계획이 적은 횟수다(`repeat`의 수, `for each`의 값 수). 실행이 정하는 횟수(이름에 묶인 반복)는 `모름(실행이 정하는 횟수)`, 실행한 바이트의 계획을 모르면 `모름(이 실행의 계획 없음)`이다. 0이나 빈칸으로 바꾸지 않는다.
- **`LoopRounds`와 `RunPanel::set_loop_rounds`.** 패널은 계획을 갖지 않는다. 조립이 `LoopRounds`(요청과 프레임의 줄을 받아 바깥부터 각 반복의 횟수를 주는 함수)를 준다. 조립은 실행한 테스트 파일의 열린 문서의 분석 계획을 쓰고, 그 계획의 첫 파일 다이제스트가 요청의 테스트 파일 다이제스트일 때만 답한다. 엔진이 프레임의 경로에 더한 회차(`iter:<k>`)는 빼고 견준다. 답의 길이가 프레임의 회차 수와 다르면 답이 없는 것으로 본다. `RunPanel::positions()`는 그린 프레임 줄이다.
- **디버그 띠(FR-UXB-26, FR-UXB-10).** 위치 줄은 `<상태> · 실행 중 위치 · <파일> · 줄 <n>`이다. 관찰 시각은 `관찰 시각 · <time_text의 글> · <시계> 시계`다(계약 36의 `time_text`). `벤치 일시 정지 중 · 장비 전원 공급 중`과 일시 정지 한계의 카운트다운은 Warning 아이콘의 상태 라벨이다.
- **저장하고 실행(FR-UXB-27).** `RunSettingsFrame::saves`는 [저장하고 실행]이 실행 전에 저장할 열린 문서(실행 입력 가운데 저장 안 된 것: 테스트, 가져온 파일, DUT 프로필)다. `save_list()`는 단추 곁의 `저장할 문서 · <이름>, …`이고, 그 단추가 저장하지 않을 때는 `None`이다.
- **마지막 실행 다시(FR-UXB-28).** 마지막 실행 다시는 마지막 실행의 선택으로만 돈다. 작업공간의 DUT 프로필이나 대상이 마지막 실행의 것과 다르면 단추와 키는 `쓸 수 없음(DUT 프로필 또는 대상이 마지막 실행과 다름 · 마지막 실행 · <프로필 파일> · <단계>)`이고 작업공간의 선택을 바꾸지 않는다(설계 1장 원칙 7). 전에는 시뮬레이션 실행을 다시 돌릴 때 DUT와 대상을 알림 없이 마지막 실행의 것으로 되돌렸다. 앞 절의 "마지막 실행 다시는 RunsSnapshot의 마지막 선택으로 같은 저장·분석·입력 확인을 거친다"는 이 조건 아래에서다.
- 시험은 `tests/run/fx_ui2b.rs`에 있다. 조립의 `LoopRounds`는 `hbstudio`의 `fx_ui2b`가 본다.

## AI 조작: 시작과 정지의 판단, 조작의 시작, 시작한 쪽의 행 (계약 59, 꾸러미 AIC-P)

```rust
impl RunPanel {
    pub fn start_block(&self, cx: &App) -> Option<RunStartBlock>;
    pub fn start_reason(&self, cx: &App) -> Option<LocalizedText>;   // [시작]의 판단, 두 언어
    pub fn stop_reason(&self, cx: &App) -> Option<LocalizedText>;    // [정지]의 판단, 두 언어
    pub fn start_for_operation(&mut self, start: OperationStart, cx) -> Result<(), RunPanelError>;
    pub fn cancel_operation_review(&mut self, cx);                    // 조작의 실행 전 확인만 닫음
    pub fn set_started_by_words(&mut self, words: StartedByWords, cx);
    pub fn started_by_line(&self) -> Option<(SharedString, Icon)>;
}
impl EventEmitter<OperationStep> for RunPanel {}
pub enum OperationStep { Review, Reviewed, ReviewCancelled, Failed(LocalizedText), Unavailable(LocalizedText), Started(RunId) }
pub struct OperationStart {
    pub file: Arc<Path>,
    pub selected: Arc<hbs_workspace::HeldPath>,   // 꾸러미 BB2-FIX-FN: 검사한 파일의 핸들
    pub scope: RunScope, pub debug: bool, pub who: RunChoices, pub bench: bool,
    pub project: Option<Arc<Path>>,               // 꾸러미 FU3-FIX-A: 열린 프로젝트의 뿌리(글의 자리)
}
pub type StartedByWords = Rc<dyn Fn(&RunView, UiLanguage) -> Option<(SharedString, Icon)>>;
impl RunStartBlock {
    pub fn answer_in(&self, lang: UiLanguage) -> String;
    pub fn clause_in(&self, lang: UiLanguage) -> String;
    pub fn answer_with_paths(&self, lang: UiLanguage, show: &dyn Fn(&Path) -> String) -> String;   // FU3-FIX-A
    pub fn clause_with_paths(&self, lang: UiLanguage, show: &dyn Fn(&Path) -> String) -> String;   // FU3-FIX-A
    pub fn engine(&self) -> Option<&Path>;                                                         // FU3-FIX-A 2회차
}
// 꾸러미 FU3-FIX-A: AI 조작의 글이 자리를 말하는 함수
pub fn run_inputs_reason_with_paths(lang: UiLanguage, reason: &RunInputsReason, show: &dyn Fn(&Path, Language) -> String) -> String;
pub fn engine_place(lang: Language, root: Option<&Path>, engine: Option<&Path>, path: &Path, other: [&'static str; 2]) -> String;   // 2회차, BB3-FIX-OP가 `other`를 더함
pub const RUN_INPUT: [&str; 2];                                                                            // BB3-FIX-OP: `Run input` / `실행 입력`
pub fn station_engine(error: &StationError) -> Option<&Path>;                                              // 2회차
```

`RunStartBlock`은 다른 실행 진행 중, 엔진 사용 불가, 열린 세션을 구분한다. 같은 판정에서 `answer_in(lang)`은 조작에 대한 독립 답을, `clause_in(lang)`은 꺼진 단추와 조작 카드에 쓸 이유를 준다. 예를 들어 동시 시작을 거절하면 전송은 `Another run is in progress`, 화면은 `Unavailable (another run is in progress)`이다. 엔진 경로와 운영체제 원문도 각 표기에서 그대로 보존한다. 뒤에 바뀜(꾸러미 FU3-FIX-A): AI 조작에 주는 표기(`answer_with_paths`, `clause_with_paths`)는 엔진의 원인이 말하는 자리를 `show`가 고른 이름으로 싣는다. 글은 정거장의 것이다(`EngineUnavailable::message_with_paths`, `StationError::reason_with_paths`, `hbs_station.md`). 조작은 `engine_place`로 자리를 고른다(아래 「조작의 시작: 고른 파일과 글의 자리」). 화면의 표기는 그대로다.

- **판단의 나눔.** 패널의 [시작]·[정지]의 판단을 함수로 나눴다(`plan.md` 「가용성 판단의 자리」). 단추와 키와 `shell.run.start`·`shell.run.stop`이 같은 함수를 지나고, AI 조작 `start_simulation`·`start_bench_run`·`stop_run`이 그 두 언어를 받는다. 사람의 동작은 바뀌지 않았다.
- **조작의 시작.** `start_for_operation`은 [시작]의 판단을 본 뒤 실행 설정의 길(`Launch`: 입력, 저장, 수락한 줄의 실행 전 확인, 세션, `Runs::start_with`)로 파일 하나와 작업공간의 DUT 프로필·대상을 시작한다. 실행 전 확인은 다시 실행처럼 패널에 뜨고(`confirm`이 조작의 시작이면 `review_for_rerun`을 지녀 `RevealReview`를 낸다. 수정 회차의 F1), 차례는 `OperationStep`이다. `OperationStart::bench`는 그 동작의 대상이다: 실행 바로 전의 대상이 다르면 시작하지 않고 `OperationStep::Unavailable(대상 · …)`이다(F3). `who`의 `started_by`가 시작의 `requested_by`가 된다. 사람의 시작은 지금 그대로 멤버가 없다.
- **시작한 쪽의 행.** 이 크레이트는 기록의 타입을 읽지 않으므로 그 글은 호스트가 준다(`set_started_by_words`). 행은 실행의 DUT 프로필 줄 다음이다(ux 3의 `시작 · AI 에이전트 · <이름> · <승인>`).
- **낱말.** 실행 설정이 파일을 찾지 못한 이유는 고정 어휘 `프로젝트에 없는 파일` / `No such file in the project`(`StatusWord::NoSuchFileInTheProject`)다(판정 AIC-V의 R7).
- 시험: `tests/run/aic_p.rs`의 `the_start_and_stop_judgments_are_the_buttons`. 조작의 시작과 행은 `hbstudio`의 `tests/aic_p`가 본다.

### 조작의 시작: 고른 파일과 글의 자리 (꾸러미 BB2-FIX-FN, FU3-FIX-A)

리뷰 FU3의 A-F1과 D-F1이 이 규칙을 계약에 적으라고 했다.

- **고른 파일.** `OperationStart::selected`는 조립이 검사한 파일의 핸들이다(`hbs_files.md`의 「고른 파일」). 일반 파일의 핸들이 아니면(부모만 확인한 선택) `start_operation`은 아무것도 시작하지 않고 `프로젝트에 없는 파일` / `No such file in the project`로 거부한다. 문서는 그 핸들의 최종 위치로 찾고 열며(`Documents::selected_document`, `open_selected`), 시작 줄의 파일 경로는 그 최종 이름이다(`RunChoices::selected_file`). 요청의 파일(`file`)은 작업공간의 이름 그대로다. 핸들은 시작이 엔진의 답을 받을 때까지 쥔다.
- **글의 자리(판정 J84).** 조작의 시작이 실패하면 패널은 같은 실패를 두 번 짓는다: 화면의 글은 자리를 경로로, 조작에 알리는 글(`OperationStep::Failed`와 `start_for_operation`의 `Err`)은 자리를 `operation_place`로 말한다. 열린 프로젝트(`project`, 앱이 연 폴더) 아래의 자리는 그 뿌리에서의 상대 경로이고(`hbs_workspace::relative_in`), 그 밖은 `실행 입력` / `Run input`이다. 그런 실패는 테스트 파일을 열지 못함, 고른 파일이 열리지 않음, 같은 파일을 두 번 고름, 실행 입력의 까닭(`RunInputsReason`의 저장 안 된 입력과 입력의 문제), 저장할 문서가 닫힘, 입력의 저장 실패(남은 임시 파일)다. 사람의 시작은 지금 그대로 화면의 글이다.
- **엔진의 자리(2회차, 판정 J89의 N2·N3).** 엔진을 쓸 수 없는 까닭(`EngineUnavailable`, `StationError::Unavailable`, `SessionEnd::Unavailable`, `RunStartBlock::Engine`)의 조작 글은 정거장이 자리를 받아 짓는다(`message_with_paths`, `reason_with_paths`, `hbs_station.md`). 글 속 철자를 바꿔 끼우지 않는다. 자리는 `engine_place`가 고른다: 열린 프로젝트 아래면 뿌리에서의 상대 경로, 엔진의 파일이면 `엔진 프로그램` / `Engine program`, 엔진을 띄우는 폴더(엔진 파일의 폴더 자신: 띄우기 검증이 싣는 작업 폴더, `hbs_engine_client::launch`가 프로그램의 폴더에서 띄운다, `hbs_rpc.md`)면 `엔진 폴더` / `Engine folder`, 그 밖은 부른 쪽이 준 역할 `other`다(판정 J96의 7, 꾸러미 BB3-FIX-OP: 이 크레이트의 시작은 `RUN_INPUT`). 같은 자리의 다른 철자(대소문자, 최종 이름의 `\\?\`)도 그 자리다. 그 글이 싣는 자리는 엔진 파일과 그 작업 폴더뿐임을 코드로 확인했다(`SpawnFailed`의 오류는 `ClientError::Launch`뿐이다). 그 밖의 자리가 글에서 찾아져도 `엔진 폴더`라 부르지 않는다. `start_for_operation`이 [시작]의 판단으로 거부하는 글도 그렇다. `show`가 경로 그대로이면 정거장의 글(`message_in`, `reason_in`)과 같다.
- **저장 안 된 입력(2회차, 판정 J89의 N1, 계약 59 4.4절 C4).** 조작의 시작은 사람 대신 저장하지 않는다. 실행 입력의 어느 문서에 저장 안 된 편집이 있으면(`RunInputsReason::Unsaved`가 모은 문서: 테스트 파일과 그것이 가져오는 파일, 절차 파일 같은 것) `Launch`는 저장하지 않고 `OperationStep::Unavailable(저장 안 된 편집 {자리})`로 끝낸다. 자리는 위의 `operation_place`이고 여럿이면 `, `로 잇는다. 화면의 글은 같은 까닭을 경로로 말한다. 사람의 시작은 지금 그대로 먼저 저장한다(EXE-8).
- **엔진이 쓴 글(꾸러미 FU3-FIX-E, 판정 J91).** 엔진이 쓴 글도 호스트가 지은 글이다(계약 59 7절의 「엔진이 쓴 글」). 조작의 시작을 기다리는 동안 제어 통로가 끝나거나(`SessionState::ControlEnded`) 정거장이 클라이언트 오류를 알리면(`StationEvent::ClientError`) 패널은 그 글을 두 번 짓는다(`fail_engine`): 화면의 글은 엔진의 글을 쓴 그대로(`Places::Written`, 앞과 같은 바이트), 조작에 알리는 글은 엔진의 글이 지닌 호스트 자리를 `operation_place`로(`engine_words_placed`, `EngineEnd::detail_with`·`ClientError::detail_with`): 안은 상대 경로, 밖은 `실행 입력`이다. 엔진을 쓸 수 없는 까닭의 글이 싣는 엔진의 글(시작의 오류 답)은 위 「엔진의 자리」의 `engine_place`로 말한다(`hbs_station.md`). 엔진이 시작을 거부한 끝은 패널이 짓지 않는다: 조립이 `RunOutcome::message_with_paths`로 짓는다(`hbs_runs.md`, `hbstudio.md`).
- **시작의 답.** `start_for_operation`의 `Err`는 시작이 시작되기 전의 거부다([시작]의 판단, 일반 파일이 아닌 고른 파일, 고르지 않은 DUT 프로필). 시작이 시작된 뒤의 끝(실패, 쓸 수 없음, 시작됨)은 `OperationStep`이 말하고 호출은 `Ok`다. 실행 설정의 길이 같은 갱신 안에서 끝나도 그렇다.
- **시험.** `src/lib.rs`의 `an_engines_locations_are_named_by_their_places_in_an_operations_words`(BB3-FIX-OP가 설치의 다른 파일, PC 저장소, 기록, 다른 철자를 더함), `a_run_input_is_named_from_the_open_project_or_by_its_role`, `the_engines_words_of_a_start_failure_are_told_with_their_places`(FU3-FIX-E). 배선은 `tests/run/op_failure.rs`가 지킨다(리뷰 BB3-UI F4, 꾸러미 BB3-FIX-OP): 재생 엔진으로 조작의 시작을 실패시켜, 엔진 파일이 없음(`SessionEnd::Unavailable`), 엔진의 오류 답(`ClientError`), 받을 수 없는 엔진의 줄(`ControlEnded` 또는 같은 고장의 `ClientError`) 셋 모두에서 조작에 알리는 글(`OperationStep::Failed`)에 호스트의 절대 경로가 없고 자리 이름이 있으며 패널의 알림은 경로를 쓴 그대로인지 본다. 끝에서 끝은 `hbstudio`의 `tests/aic_f/places.rs`다: UTF-8이 아닌 테스트 파일의 `start_simulation`, 가져온 파일에 저장 안 된 편집이 있는 `start_simulation`(`an_operations_run_saves_no_unsaved_input_of_the_person`).

## 내용 화면 배치 (UIX-B)

실행 설정은 테스트, 실행 대상과 프로필, 옵션을 고정 높이 가상 목록에 놓는다. 대상은 나뉜 고르기이며 파일·프로필·옵션의 선택은 체크로 보인다. 아래 확인 동작은 공용 주 단추다. 실행·디버그는 받은 위치와 검사 값을 별도 구역에 놓고 중단점 목록을 함께 보인다.

대상은 시뮬레이션·벤치를 한 줄에서 고른다. 파일 행의 체크는 선택 상태를 나타낸다. 멈춤 들여다보기는 엔진에서 받은 정지 시점의 관측을 보인다.

실행 설정 아래 오른쪽의 [취소]와 [실행]은 왼쪽부터 Tab으로 이동한다.

## 소유자 리뷰 회차의 표시

조립은 RunPanel::header_tools로 실행과 디버그 아이콘을 머리에 둔다. RunPanel::select_tab은 Inspect·Breakpoints·Output을 고르고 show_results는 기존 결과 명령을 보낸다. 실행·DUT 구역, 관측의 값·출처·원천·시계와 상태를 나누어 보인다. 실행 설정은 테스트(파일과 범위), 대상과 프로필(대상·DUT·이미지), 옵션 순이며 아래에 취소·실행과 현재 확인 상태가 있다.

살아 있는 실행에 정지 관측이 있으면 Run의 State에도 정지 원인의 고정 낱말을 보인다. 종료 요청·종료 상태에 앞서 관측된 중단점을 현재 상태로 표시하지 않는다.

실행 구역에는 종류·DUT, 상태, 시계 이름이 있는 시각과 실행 중 위치가 있다. 일시 정지 머리는 이유와 줄을 표시한다. 들여다보기 탭에서 읽지 못한 대상 상태의 값은 모름이고 이유는 툴팁에 있다. 실행 설정은 테스트, 대상과 프로필, 옵션 순서다. 범위는 단일 선택이며 프로필은 두 개씩 한 행에 표시한다.

들여다보기 표는 실제 글꼴로 읽기·값·출처·원천·시계 열의 폭을 재고 열 사이에 간격을 둔다. 좁은 도크에서는 가로 스크롤로 오른쪽 열까지 읽는다. 전체 읽기 값과 원천은 툴팁에도 있다. 열 폭은 관찰 자료·언어·글꼴 크기가 바뀔 때 다시 잰다. 실행 요약에서 상태 낱말과 시각 단위·시계 이름에 먼저 폭을 주고 DUT 이름은 필요한 경우 다음 줄로 보낸다.

종류와 실행 대상은 일반 글로 표시한다. 상태와 실행 중 위치는 같은 값 열에 놓는다. 프로필과 연속 실행은 이름과 실제 상태를 각각 표시한다. 연속 실행의 완료 수와 전체 수는 프로필 머리 오른쪽에 둔다. Inspect의 아직 읽지 않은 채널은 모르는 값을 각 열에 표시하고 원천은 현재 실행에서 얻는다. 문자열 읽기는 따옴표로 감싼다. 아래쪽 관측 설명까지 세로로 스크롤할 수 있다.

실행 설정 Tests의 파일 옆 제목은 본문 크기의 흐린 글이다. Run과 Inspect의 내용이 넘치면 해당 열의 세로 막대로 이동한다. DUT 키는 단일 실행·여러 프로필 실행·실행 전 모두 프로필 이름으로 보이고 파일은 툴팁에서 읽는다. Running의 test·step·group은 두 언어 모두 스크립트 낱말 그대로다. 중단점의 한국어 툴팁은 `25줄에서 멈춤` 꼴이다.

Inspect의 자원을 보유한 시험은 스크립트 낱말 `test`로 표시한다. 한국어에서도 같다.

## 꾸러미 FU3-UI: 여러 프로필 실행의 키 칸

DUT profiles 구역의 행은 실행이 하나이든 여럿이든 Run 구역과 같은 키 칸(58 DIP, 비례)을 쓴다(견본의 Run과 DUT profiles가 같은 키 열). 앞에는 여러 프로필의 행이 130 DIP 키 칸이라 상태가 약 72 DIP 오른쪽에서 시작했다. 시험: `tests/run/fx_start.rs`의 `the_profile_rows_of_a_series_share_the_run_sections_key_column`.

## 꾸러미 BB3-FIX-REST: 넘치는 두 곳의 막대, 계획 낱말 (판정 J102, BB3-UI F1·F6의 같은 꼴)

```rust
impl RunPanel {
    pub fn output_scrollbar(&self, cx: &App) -> Option<ScrollbarFrame>;               // Output 탭의 세로 막대
    pub fn review_scrollbar(&self, cx: &App) -> Option<ScrollbarFrame>;    // 실행 전 확인의 줄 목록의 세로 막대
}
```

- **Output 탭.** 기록 사실과 출력 줄이 탭보다 길면 키트의 세로 막대(`hbs_ui::scrollbar`)가 탭 위 오른쪽에 보인다(`ux.md` 4절, J57). 앞에는 막대 없이 넘겼다. `output_scrollbar()`는 마지막으로 그린 막대이고, 줄이 탭에 들거나 다른 탭이 앞에 있거나 실행 전 확인이 패널을 덮으면 `None`이다. 뒤에 바뀜: 기록 사실은 요약 열로 갔고(꾸러미 UXR-RUN) 출력 줄은 콘솔의 가상 목록이다(꾸러미 UXR-W3L, 아래 그 절). 이 막대를 보던 시험은 없어졌다.
- **실행 전 확인의 줄 목록.** 높이 180 DIP(UI 크기에 비례)의 상자보다 줄이 많으면 상자 위 오른쪽에 세로 막대가 보인다. 커서 키가 줄을 옮기면 막대도 따른다. `review_scrollbar()`는 확인이 그려진 곳(패널이나 실행 설정)의 막대이고, 확인이 없거나 줄이 상자에 들면 `None`이다. 시험: `tests/run/fx_ui2.rs`의 `accepted_lines_taller_than_their_box_show_the_kit_bar`(줄 30개와 1개).
- **계획 재생의 행의 키.** Run 구역의 재생 시계 행(`계획 · 계획 시간 · 상대 시계`)의 키 `계획` / `Plan`은 계획의 낱말을 짓는 한 곳(`hbs_plan::words::POSITION`, `hbs_workspace::plan_words`로 닿는다)에서 온다. 글자는 전과 같다. 행에는 선택자 `run-plan-row:<키> · <시계>`가 있다. 시험은 조립의 `tests/fx_replay`(두 언어)가 본다: 그린 행의 키가 `POSITION`의 낱말이다.

## P2-C · 실행 설정의 묶음 (계약 변경 P2-C, ADR 0058)

구현은 꾸러미 SUITE-G다.

- 실행 설정의 「무엇을」에 `실행 묶음` / `Run suite` 갈래를 더한다: 프로젝트의 `*.suite.toml`을 고른다. 고르면 테스트 파일·태그·테스트 선택 칸은 그 묶음의 항목으로 바뀌어 읽기 전용으로 보인다(항목의 `tags`, `test` 그대로).
- 묶음이 `duts`를 선언했으면 DUT 칸은 그 목록이고 `묶음이 정함` / `Set by the suite`이라고 보인다. 다른 프로필을 고르는 길은 없다.
- 실행 패널의 머리는 묶음의 이름을 단다: `실행 묶음 · nightly` / `Run suite · nightly`. 묶음 중단으로 끝난 실행의 끝 사실은 `미평가(묶음 중단)`의 돌지 않은 테스트 수다(`Info`).

**SUITE-G가 구현했다.**

- **표면.** `RunSettingsView::select_suite(Option<Arc<Path>>)`(고름, `None`은 파일을 고르는 설정으로 돌아감), `RunSettingsView::row_words()`(목록이 그리는 행의 제목과 곁의 글, 차례대로). `RunSettingsFrame`에 `suites: Option<Arc<[SuiteChoice]>>`(프로젝트의 묶음 파일과 스캔이 읽은 `hbs_workspace::ProjectSuite`), `chosen_suite: Option<Arc<Path>>`, `profiles_set_by_suite: bool`이 더해졌다. `RunFrame::suite: Option<SharedString>`은 `실행 묶음 · <이름>`이다(지금 실행이 묶음의 것일 때만).
- **행.** 프로젝트에 묶음 파일이 있으면 테스트 행 다음, 대상 앞에 구역 `실행 묶음` / `Run suites`와 묶음마다 행 `실행 묶음 · <이름>`이 선다. 곁의 글은 `항목 <n>` / `<n> entries`, 고른 것은 `선택됨`, 스캔이 읽지 못한 묶음은 그 파일 이름과 `쓸 수 없음(<줄>:<칸> · <진단>)`이다. 고르면 테스트 구역의 파일 행과 범위 행 대신 항목 행이 선다: 제목은 항목의 파일(프로젝트에서의 경로), 곁의 글은 항목의 선택 `태그 · a, b · 테스트 · <이름>`(없으면 `파일`)이다. 항목 행을 누르면 `쓸 수 없음(묶음이 정함)`이다.
- **고름.** 고른 묶음의 항목(스캔이 엔진처럼 푼 절대 경로)이 `chosen_files`이고 범위는 `RunScope::File`이다. `select_files`, `select_scope`는 `쓸 수 없음(묶음이 정함)`으로 거부한다. 묶음이 `duts`를 선언했으면 `chosen_profiles`는 그 목록(묶음의 차례)이고 작업공간의 DUT는 그 첫 것이다(사람이 고를 때와 같은 확인, 나가는 배선 포함). 그동안 `select_dut`, `select_duts`, `toggle_dut`와 프로필 행은 `쓸 수 없음(묶음이 정함)`이다. 프로젝트에 없는 프로필을 선언한 묶음과, 벤치 대상에서 프로필 둘 이상을 선언한 묶음은 고르지 않는다. 읽지 못한 묶음은 그 진단의 글로 거부한다. 다시 스캔하면 고른 묶음의 항목과 프로필이 새 읽기를 따른다.
- **확인.** 고른 묶음을 스캔이 읽지 못하면 `쓸 수 없음(<까닭>)`, 디버그를 켜면 `쓸 수 없음(실행 묶음은 디버그 실행이 없음)`이다(판단: 디버그 시작의 중단점은 한 파일의 계획에서 풀리고, 묶음 범위가 든 계획의 중단점 풀이는 이 꾸러미의 몫이 아니다). 묶음 파일이나 범위 파일이 저장 안 된 열린 문서면 확인은 `저장하고 실행`이고 그 파일이 저장할 문서에 든다.
- **시작(`launch.rs`).** 항목의 파일을 여러 파일의 실행처럼 열고 준비된 입력을 기다린다. 저장이 끝난 뒤 배경에서 `hbs_workspace::read_suite`로 묶음 파일과 범위 파일을 다시 읽고(`찾는 중`), 그 항목이 고른 때의 항목과 다르면 `고른 뒤에 실행 묶음이 바뀜` / `The run suite changed since it was chosen`으로 시작하지 않는다. 요청의 파일 경로는 묶음이 푼 항목의 경로이고(엔진이 `suite_entries`를 그 경로로 대 본다), `RunChoices::suite`는 묶음 파일과 이름과 `hbs_workspace::suite_run_digest`의 다이제스트다. 실행 입력에 묶음 파일, 범위 파일과 그 가져온 파일이 더해진다. 마지막 실행 다시는 같은 묶음을 다시 읽어 돈다.
- **끝 사실.** 묶음 중단이 남긴 돌지 않은 테스트는 한 줄 `미평가(묶음 중단) · <수>`(`Info`, `hbs_runs::suite_stopped_text_in`)이고, 다른 끝의 돌지 않은 테스트는 지금처럼 하나씩이다.
- **시험.** `tests/run/suite_g.rs`: `a_suite_is_chosen_and_its_entries_are_the_runs_files`(묶음 행과 읽지 못한 묶음, 고른 묶음의 항목·범위·선택 글, 파일과 범위의 거부, 디버그의 거부, 고름 풀기), `a_suites_declared_profiles_are_the_runs`(선언한 프로필과 그 차례, 프로필 고름의 거부), `the_panel_names_the_suite_and_counts_what_its_stop_left`(손 기록 `nightly.opened.run.jsonl`의 머리와 끝 사실, 두 언어). 실제 엔진으로 도는 것은 `hbstudio`의 `tests/suite_g`(`hbs run --suite`의 기록과 같음)다.

## 계약 변경 KEY-C: 벤치 다시 실행의 확인 (판정 J133, ADR 0065의 결정 3)

키를 사람이 바꿀 수 있게 되어(ADR 0064) 동작마다 키 정책을 정했다. 마지막 실행 다시(`shell.run.rerun`, 기본 키 `Ctrl+Shift+F5`)의 정책은 `확인이 뒤따름`이다([hbs_keymap.md](hbs_keymap.md) 12.2절). 그래서 벤치를 대상으로 한 다시 실행은 언제나 사람의 창을 연다.

- **상태.** 계약(KEY-C). 구현은 KEY-G1(별도 검토: 안전 렌즈). **KEY-G1이 구현했다**: 패널의 사건은 `RunPanelEvent::BenchRerun(BenchRerun)`(DUT 프로필, 테스트 파일, 범위, 디버그), 답은 `RunPanel::answer_bench_rerun(start)`이고, 창은 `hbs_view_bench::BenchRunConfirmation`의 `BenchRunOrigin::Rerun`(제목 `벤치에서 다시 실행`, 에이전트 줄 없음)이다. 고치기 전에는 같은 벤치 세션이 연결·무장되어 있고 마지막 실행이 그 세션의 벤치 실행이면, 수락한 줄이 없을 때 다시 실행이 창 없이 시작한다(`RunPanel::rerun` → 준비 → `Runs::start_with`). 실행이 끝날 때마다 엔진이 무장 유휴 기한을 새로 주므로 그 길은 무장 유지(`키 없음`) 없이 무장을 이어 간다. 이 절이 그 길을 닫는다.

1. **언제.** 마지막 실행 다시가 **지금 시작할 대상**이 벤치일 때, 들어온 길(단추, 팔레트, 키, 접두부의 묶음)과 상관없이 시작 요청 **바로 앞**에서 벤치 다시 실행 확인을 연다(판정 J149). 바로 앞이란 저장·분석·입력 확인과 실행 전 확인(수락한 줄이 있으면)이 끝난 뒤다. 대상은 그 시작을 위해 그때 구한 대상이고, 마지막 실행의 대상이 아니다. 그래서 다시 실행을 준비하는 사이에 대상이 벤치로 바뀌어도 창이 뜬다. 바꾼 이가 사람의 고르기든 AI 조작 `choose_target`이든 같다. 확인 창 없이 벤치에서 시작하는 다시 실행의 길은 없다. 사람이 그 창의 [시작]을 누르기 전에는 `Runs::start_with`를 부르지 않고, 엔진에 시작 요청이 가지 않는다. 다시 실행이라는 표시는 그 실행 준비 하나의 것이다. 준비가 끝나거나 취소되면 함께 없어지고, 다시 실행이 아닌 시작은 이 창을 묻지 않는다.
2. **창.** 셸의 대화 상자 층에 뜬다. 패널은 시작 요청 앞에서 사건을 내고, 조립이 창을 띄우고 답을 패널에 돌려준다(사건과 함수의 이름은 KEY-G1이 정하고 이 절에 적는다). 글은 `ux.md` 7.1절의 「벤치 다시 실행의 확인」이다: 대상(벤치와 그 상태 낱말), DUT 프로필, 테스트 파일과 선택, 디버그 여부.
   - 처음 포커스와 Escape는 [취소]다. [시작]에는 키가 없다(포커스와 Enter·Space). 확인 창 안의 답이라서 어떤 키 파일도 그 답에 키를 줄 수 없다([hbs_keymap.md](hbs_keymap.md) 5.2절).
   - [시작]은 벤치가 무장되어 있는 동안만 켜지고, 아니면 벤치 패널의 [무장 유지]와 같은 이유의 `쓸 수 없음(이유)`다. 창이 떠 있는 동안 무장이 풀리면 [시작]이 그 이유로 꺼진다.
   - [시작]을 누르면 지금의 확인을 다시 보고 시작한다. 창이 보인 시작과 같은 벤치 세션·무장·DUT인지 본다(`확인을 기다리는 사이 벤치 세션 또는 DUT가 달라짐`). 그새 달라졌으면 시작하지 않고 그 이유가 보인다.
   - [취소]와 Escape는 아무것도 시작하지 않는다. 패널은 시작 전의 상태로 돌아간다.
   - 창이 떠 있는 동안의 다시 실행 키는 아무 일도 하지 않는다(겹침 층이 떠 있으면 명령 키는 아무 일도 없다, [hbs_shell.md](hbs_shell.md) 46.8).
3. **시뮬레이션.** 대상이 시뮬레이션인 다시 실행은 장비에 닿지 않아 지금처럼 곧바로 돈다(창 없음).
4. **AI.** AI 조작의 어떤 도구도 이 창에 답하지 않는다(ADR 0045). AI가 시작하는 벤치 실행의 확인(`ux.md` 8절의 「벤치 실행 확인」)은 그대로다.
5. **시험**(KEY-G1, 창 없는 앱 시험. ACC-7.20).
   - 같은 무장된 벤치 세션에서 마지막 벤치 실행을 키, 단추, 팔레트로 다시 실행하면 창이 뜨고, [시작] 전에는 엔진의 제어 대화록에 시작 요청이 없다. [취소]와 Escape 뒤에도 없다.
   - [시작] 뒤에 시작 요청이 한 번 간다. 무장이 없으면 [시작]이 그 이유로 꺼져 있다.
   - 시뮬레이션의 다시 실행은 창 없이 지금처럼 시작한다(지금의 다시 실행 시험이 그대로 통과한다).
   - 지금의 벤치 다시 실행 시험은 창에 답하는 단계를 더해 고친다(동작 변경이다).
   - (J149) 마지막 실행이 시뮬레이션이어도, 다시 실행을 준비하는 사이 대상이 벤치로 바뀌면 창이 뜬다. 사람의 고르기와 AI 조작 `choose_target` 둘 다 본다. 실행 전 확인을 취소한 뒤의 보통 시작은 이 창을 묻지 않는다.

## 꾸러미 KEY-G2: 단추의 키 글자 (판정 J153)

- `RunPanel::set_shown_keys(stop: Option<SharedString>, rerun: Option<SharedString>, cx)`와 `shown_keys() -> &[Option<SharedString>; 2]`. [정지]와 [마지막 실행 다시]의 이름 곁 키 글자는 상수가 아니라 조립이 주는 등록된 표의 보이는 키다(`hbs_keymap.md` 9.3). 키가 없으면 이름만 보인다. 처음 부르기 전에는 키가 없다.
- 시험은 조립의 `tests/key_g2`의 `the_run_panel_buttons_show_the_registered_keys`다. 같은 꾸러미가 `tests/run/key_g1.rs`의 `Station::bench_files` 호출을 세 인자(로컬 층 `None`)로 고쳤다: 기준 커밋에서 LB-G와 KEY-G1이 함께 들어와 그 시험이 빌드되지 않았다.

## 꾸러미 MON-FIX2: 다음 실행의 첫 배치 전 (판정 J166)

- **결함.** 한 엔진 세션에서 같은 id의 다음 실행이 시작해 첫 배치를 보내기 전에 멈추면(첫 줄 중단점 같은 때), 들여다보기의 역할 읽기와 출력 탭의 콘솔 줄이 station이 가진 끝난 실행의 모니터(같은 엔진 세션, 같은 id)를 찾아 그 값을 다음 실행의 것으로 보였다(정직성 4·6).
- **고침.** 시뮬레이션 실행의 모니터는 엔진 세션, id, 실행의 시작 번호(`RunView::monitor_from`)로 찾는다(`MonitorOf::Run { generation, run, from }`, `hbs_station.md`의 「MON-FIX2」 절). 번호가 작은 모니터는 앞 실행의 것이다. 다음 실행의 첫 배치 전에는 역할 읽기가 `역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)`(Warning)이고 출력 탭에 모니터의 콘솔 줄이 없다. 첫 배치가 새 번호의 모니터를 열면 그 값과 줄을 보인다.
- **시작의 번호.** 실행 패널의 시작(`start_now`)과 엔진 세션이 준비된 뒤의 시작(`SessionReady`)은 `Runs::start_with`를 부르기 바로 앞에 `StationSnapshot::next_run_monitor`를 읽어 `StartSession`으로 준다(`hbs_runs.md`의 「MON-FIX2」 절).
- 화면 글과 공개 표면은 그대로다.
- 시험: `tests/run/fx_live.rs`의 `the_next_run_of_an_id_shows_none_of_the_ended_runs_values`(번호 1의 끝난 모니터와 번호 2로 청한 다음 실행의 멈춤: 역할 읽기는 `쓸 수 없음(이 실행의 모니터 값 없음)`, 출력에 끝난 실행의 콘솔 줄 없음, 번호 2의 첫 배치가 그 값과 줄을 보임).

## CSV 초안의 실행 (꾸러미 CSVD-G, ADR 0056)

고른 테스트 파일의 지금 글에 `unconverted` 줄이 있으면 그 파일의 실행 입력은 `RunInputsReason::Draft`이고 확인은 `쓸 수 없음(<경로> · 초안(변환 안 된 줄 <n>))` / `Unavailable (<path> · Draft (<n> unconverted lines))`이다. 저장을 묻지 않는다(저장해도 돌지 않는다). 시작, 다시 실행, 조작의 시작, 계획 재생, 벤치의 시험 묶음이 같은 이유로 거부된다. 시험: `hbstudio`의 `csvd_g::a_draft_is_marked_shown_refused_to_run_and_converted_again`.

## SLOT-G · 실행의 끝에 슬롯 시간 넘김 (ADR 0067 결정 4, 판정 J164·J192)

- 끝난 실행의 사실 행(`end_facts`)에 넘긴 슬롯마다 경고 행이 선다. `hbs run`의 결과 줄 2f(`hbs_cli.md` 「SLOT-C」)와 같은 사실이다: `슬롯 시간 넘김 · 2 ms · 줄이 늦음 · <파일> · 4줄 · <테스트 제목>` / `Slot time overrun · 2 ms · Lines late · <file> · line 4 · <title>`. 파일 범위의 슬롯(`FileResult::slot_overruns`)은 제목 대신 `파일 범위` / `File scope`다. 낱말은 결과 보기와 같은 `hbs_runs::slot_overrun_text_in`이다.
- 자리는 끊긴 테스트 행 다음, 실행하지 않은 테스트 행 앞이다. 다른 무리처럼 `END_FACTS_MAX`개까지 보이고 나머지는 `외 n건 · 결과에 있음` 한 행이다.
- 판정 줄이 없는 슬롯(동작만, 유지만)의 넘김도 선다(`TestResult::slot_overruns`). 넘김은 판정이 아니므로 판정의 수(`판정 · 통과 1`)와 그 아이콘은 그대로다.
- 시험: `tests/run/slot_g.rs`(테스트와 파일 범위의 넘김 행, 판정의 수, 두 언어).

## 꾸러미 UXR-VIS: 요약 열, 머리, 들여다보기 표

- **요약 열(L9).** 구역 둘은 키트의 `section_stack` 안이고(바깥 틈과 사이 틈), 그 아래의 시작한 쪽·끝 요약·메시지는 `status_line`으로 쌓인다. 같은 축의 위치는 키 하나에 값 줄을 쌓는다(각 위치의 선택자 `run-position:{전문}`은 그대로). 키 칸은 `KeyWidth::Short`. 열의 몫은 견본의 39%, 최소 257 DIP, 최대 32 rem.
- **머리(L11, L16).** 머리의 도구는 키트의 `header_tools`이고 상태(위치, 실행 상태 낱말)가 먼저, 동작이 뒤다. 쉬는 상태(「진행 중인 실행 없음」 같은 것)는 `StatusTone::Neutral`의 칩이다. 낱말과 아이콘은 그대로다.
- **들여다보기 표(L13).** 읽기 128, 출처 80, 원천 88, 시계 88 DIP(UI 14)의 고정 열이고 값 열이 남는 폭(최소 64)을 갖는다. 넘친 글은 줄임과 툴팁이다. 행에는 가로선이 없어 옆 요약 열의 선만 남는다. 값을 재지 않으므로 정지마다 열이 움직이지 않는다. 시험: `tests/run/fx_live.rs`의 `the_readings_columns_stay_put_when_a_value_grows`.
- **`action_reason(lang, state)`.** 패널의 동작(정지, 다시 실행, 디버그 동작)이 지금 쓸 수 없는 까닭을 단추가 보이는 글로 낸다. 조립이 더 보기의 항목에 같은 글을 쓴다.

## 꾸러미 UXR-FLOW: 디버그 켜기

- `RunSettingsView::set_debug(on, cx)`는 실행 설정의 `디버그` 행을 누른 것과 같다(끄면 실패에서 멈춤도 꺼진다). 준비 중에는 아무것도 바꾸지 않는다. 실행은 사람이 [시작]을 눌러야 돈다. 환영 쪽 안내의 [디버그…]가 부른다.

## UXR-L2 · 꺼진 이유의 두 언어 (꾸러미 UXR-L2, ADR 0070, ACC-7.24)

- **한 글 문 없음.** [정지]와 [마지막 실행 다시]의 키와 명령이 꺼진 단추에 답하는 거부는 그 이유의 두 언어다: `show`가 틀을 지을 때 두 언어의 판단으로 이유를 함께 짓고(`RunPanel`의 `off_reasons`) 거부가 그것을 싣는다(앞에는 틀의 한 언어 이유를 `LocalizedText::same`으로 두 언어에 실었다. 언어를 바꾼 뒤 키를 누르면 앞 언어의 이유가 보였다). 사람 물음의 답이 꺼진 거부는 `엔진 응답 대기` / `awaiting engine response` 하나다(`person.rs`의 `ANSWER_OFF`, 틀이 쓰는 유일한 이유). `ActionState`의 모양은 그대로다. `stop_reason`도 같은 두 언어 짓기(`off_reason`)를 쓴다.

## 꾸러미 UXR-RUN: 직행 시작, 머리의 시작 입구, 끝 사실의 자리 (계약 변경 UXR-C2, ADR 0071의 묶음 A·D)

- **직행 시작.** `RunPanel::start_direct(file, debug, cx)`는 사람의 직행 시작이다(`ux.md` 7절 「직행 시작」): 테스트 파일 하나 전체(`RunScope::File`)를 작업공간의 DUT 프로필로, 디버그(`debug`)이면 실패에서 멈춤 없이 디버그 실행으로 돈다. 먼저 [시작] 단추와 같은 판단(`start_block`)과 시뮬레이션의 대상 판단(`authorized_target`)을 지나고, 그다음 실행 설정의 [시작]과 같은 길(`Launch::confirm`: 입력, 수락한 줄의 실행 전 확인, 세션, `Runs::start_with`)이다. 옵션(실제 속도, 이미지 바꾸기, 프로필 여럿, 실패 시 멈춤)은 없다. 실행 전 확인은 열린 설정 창이 없으므로 패널에 뜬다(되풀이 실행과 같다).
  - **벤치를 시작하지 않는다.** 대상이 시뮬레이션이 아니면 `쓸 수 없음(벤치 실행은 실행 설정 창에서 시작함)`이다. 벤치의 직행 시작은 조립이 실행 설정 창을 여는 것이다(`hbstudio.md`의 「꾸러미 UXR-RUN」).
  - **저장하지 않는다.** 직행 시작의 `LaunchChoice::direct`는 저장 안 된 입력을 저장하지 않는다: 시작하는 사이에 저장 안 된 입력이 나타나면 `저장 안 된 편집 {경로}`로 시작하지 않는다(AI 조작의 시작과 같은 갈래, 이름은 화면의 경로). 조립은 저장 안 된 입력이면 미리 실행 설정 창을 연다.
  - **준비 중의 바뀜**(수정 회차 2, 주도 세션의 규칙). 직행 시작이 준비하는 동안(중단점 풀기, 분석, 실행 전 확인의 답, 세션 열기) 대상, 벤치 연결, 무장, DUT 프로필, 실행 입력이 바뀌면 그 직행 시작은 시작 요청을 보내지 않고 끝나고, 패널이 `직행 시작이 시작 요청 없이 끝남 · {까닭}`(`대상이 바뀜`, `DUT 프로필이 바뀜`, `벤치 연결이 바뀜`, `실행 입력이 바뀜`)을 알린다(`Launch::direct_moved`: 중단점 풀이 앞, 실행 전 확인 앞, 세션이 열린 때, 요청 바로 앞). 직행 시작은 어떤 경우에도 벤치 실행 요청이 되지 않는다. 벤치 실행은 실행 설정 창의 [시작]과 무장·확인의 길로만 시작한다(J149의 다시 실행 규칙과 같은 뜻).
  - **실행 전 확인**(수정 회차 2). 직행 시작의 수락한 줄 확인은 패널에 그려지고(`review_for_rerun`, 되풀이 실행·AI 조작과 같은 자리) 처음 포커스는 [취소]다. 사람이 답하거나 취소한다. 그동안 시작 입구는 [시작] 단추와 같은 판단(`실행 시작을 준비하는 중`, 꾸러미 UXR-RUN2. 전에는 `다른 실행이 진행 중임`)으로 꺼진다.
- **머리의 시작 입구.** 패널 머리의 [정지]·[마지막 실행 다시] 뒤, 끝에 [실행]과 [디버그]가 있다(`run-start-direct`, `run-debug-direct`. 좁은 머리는 끝부터 숨기므로 [정지]보다 먼저 숨고, 패널의 더 보기에도 같은 두 명령이 있다: `디버그 시작`은 메뉴 Debug에서 나눠 받은 줄, `디버그 없이 실행`은 `PanelHeader::more_commands`의 줄이다. 둘 다 메뉴가 열릴 때 셸이 판단해 단추·키·팔레트와 같은 이유로 꺼진다. 수정 회차 1). 누르면 `StartEntry { debug }`를 낸다: 패널은 직행 시작을 판단하지 않고, 조립이 그 명령(`실행: 디버그 없이 실행`, `디버그: 디버그 시작`)을 키와 같은 길로 돌린다. 꺼진 이유는 조립의 판단이다. 뒤에 바뀜(꾸러미 UXR-FIN2, 아래 절): 판단은 값(`StartReasons`)이고 조립이 그 판단이 읽는 것이 바뀔 때마다 `set_start_reasons`로 준다. 머리는 그릴 때 아무것도 묻지 않는다. 판단이 아직 없으면 `찾는 중`으로 꺼진다. 단추의 키는 `set_start_keys([실행, 디버그])`가 준 등록된 표의 키다. `start_entry_reason(debug, lang)`가 같은 이유를 읽는다.
- **끝 사실의 자리.** 깨끗하지 않게 끝난 까닭(끊긴 테스트, 돌지 않은 테스트, 노드 오류, 정지, 종료 원인, 슬롯 시간 넘김)은 왼쪽 요약 열의 판정 요약 아래에 선다. 오른쪽의 어느 탭을 보든 보인다(전에는 Output 탭 안에 있었다). Output 탭은 기록된 출력의 줄만 그린다. 요약 열이 넘치면 그 열의 세로 막대로 스크롤한다(`summary_scrollbar`).
- **깨끗하지 않은 끝.** `ended_unclean(outcome)`: 끝남(`Finished`)이 아닌 끝, 읽지 못하거나 미완인 기록, `실패`·`판정 불가`·`오류`·`중단`의 판정, 패널이 보이는 끝 사실 가운데 하나라도 있으면 참이다. 조립이 결과 패널을 앞으로 낼지 정하는 데 쓴다.

## 꾸러미 UXR-TEST: 테스트 하나의 직행 시작, 실행 설정의 미리 고름, 실패한 것만 다시 실행 (계약 변경 UXR-C2, ADR 0071의 결정 2)

- `RunPanel::start_direct(file, test: Option<TestKey>, debug, cx)`: 테스트 행, 실행 표지, 커서의 테스트가 그 테스트 하나를 고른다. 이름은 실행 설정의 범위와 같은 규칙이다(그 파일의 저장된 바이트의 색인, `id`가 있으면 `id`, 다른 테스트도 고르는 이름은 거절). 벤치와 저장 안 된 입력의 거절, 준비 중 바뀜의 규칙(`direct_moved`)은 그대로다.
- `RunSettingsView::preset(files, test, cx)`: 직행 시작이 벤치나 저장 안 된 입력으로 여는 창을 그 파일과 그 테스트로 채운다. 선택지가 지어지면 그 테스트를 고르고, 고를 수 없으면 창의 범위 그대로 메시지 줄에 `고를 수 없는 범위 · {이름}`을 보인다. 시작하지 않는다.
- `RunPanel::rerun_failed(names, line, cx)`(꾸러미 UXR-RUN2가 `line`을 더했다, 아래 그 절): 마지막 실행을 그 파일, 프로필, 대상, 선택 그대로 범위만 `RunScope::Tests(names)`로 다시 돈다. [마지막 실행 다시]의 길이다: 같은 판단, 벤치면 같은 벤치 다시 실행 확인. `rerun_reason()`이 그 단추의 꺼진 이유(두 언어)다.
- 시험: `tests/run/key_g1.rs`의 `a_bench_rerun_of_the_failed_tests_waits_for_the_persons_confirmation`.

## 꾸러미 UXR-RUN2: 준비 중의 이유, 실패한 것만 다시 실행의 줄 (UXR-RUN의 요청 2와 UXR-TEST의 남은 것의 판정)

- **준비 중.** `RunStartBlock::Preparing`: 실행이 진행 중이지 않은데 시작이 준비되는 동안(입력과 분석, 수락한 줄의 실행 전 확인, 세션 열기)의 시작 판단은 `실행 시작을 준비하는 중` / `Preparing to start the run`이다(답의 꼴. 꼴의 글은 소문자로 시작하는 `preparing to start the run`). 전에는 `다른 실행이 진행 중임`이었다: 사실과 다른 낱말이다. 진행 중인 실행(지금 실행이 끝나지 않음)과 DUT 프로필 여럿의 차례(`series`)는 그대로 `다른 실행이 진행 중임`이다. 같은 판단(`start_block`)을 패널의 [시작]과 머리의 입구, 팔레트의 시작 명령, AI 조작의 시작이 쓴다. 패널이 실행 전 확인을 앞에 낼 때(`WorkStep::Review`, 다시 실행·직행 시작·AI 조작)에도 단추의 상태를 다시 짓는다: 전에는 그 단계에서 [시작]과 `shell.run.start`가 켜진 채였다(창은 열려도 시작은 거절됐다). 실행 설정 창이 그동안 선택을 거절하는 글과 같은 글이다(`panel::PREPARING`). 패널 안의 두 번째 방어(`Launch::available`)도 같은 둘로 가른다. 위 「꾸러미 UXR-RUN」의 「실행 전 확인」 줄에서 꺼진 이유는 이제 `실행 시작을 준비하는 중`이다.
- **실패한 것만 다시 실행의 줄.** `RunPanel::rerun_failed(names, line, cx)`: 조립이 시작 앞에 말한 줄(`다시 돌릴 테스트 {n}개 · 실패 {a} · …`, 두 언어)을 받는다. 다시 실행이 벤치에서 확인을 기다리면 `BenchRerun::tests_line`으로 실어 보낸다(`Launch::rerun(request, choices, line, cx)`, `Extras::rerun_line`). [마지막 실행 다시]는 줄이 없다(`None`). 줄은 글일 뿐이고 확인의 길과 무장·시작의 규칙은 그대로다.
- 시험: 조립의 `aic_p::runs::a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent`, `tests/run/key_g1.rs`의 `a_bench_rerun_of_the_failed_tests_waits_for_the_persons_confirmation`(줄이 실림), `a_bench_rerun_waits_for_the_persons_confirmation`(줄 없음).

## 꾸러미 UXR-WORK: 요약 열의 폭 (ADR 0071의 결정 5, `ux.md` 1)

- 요약 열과 탭 열 사이의 선은 키트의 분할선(`hbs_ui::split`의 `column_extent`)이다: 끌거나 왼쪽·오른쪽 키로 요약 열의 폭을 바꾼다. 끌기 전에는 지금처럼 견본의 비율(39 %)이고, 끌기는 마지막 그림의 폭에서 시작한다. 가장 좁은 폭과 가장 넓은 폭은 지금의 값 그대로다.
- `RunPanel::summary_width() -> Option<u32>`(끌지 않았으면 `None`), `set_summary_width(Option<u32>, cx)`, `summary_split()`.
- 시험: 조립의 `tests/uxr_work`.

## 꾸러미 UXR-FIN2: 머리의 판단은 값, 프로필 여럿의 실패만 다시, 준비 중 바뀐 입력

- **머리의 판단(재진입 패닉).** `StartReasons = [Option<[SharedString; 2]>; 2]`(`[실행, 디버그]`, 꺼졌으면 단추의 글 `쓸 수 없음(이유)`의 영어와 한국어, 켜졌으면 `None`). `set_start_reasons(reasons, cx)`(같은 값이면 아무것도 바뀌지 않음), `start_entry_reason(debug, lang) -> Option<SharedString>`(판단이 없으면 `찾는 중`). 옛 `StartReason`(클로저)과 `set_start_reason`은 없다: 머리 보기(`RunTools`)가 그릴 때 그 클로저를 불러 셸을 읽었고, 셸이 고쳐지는 동안 머리가 그려지면 「cannot read hbs_shell::Shell while it is already being updated」로 패닉했다. 패널 안에 그려지는 머리도 같은 값을 보인다(전에는 늘 `찾는 중`).
- **프로필 여럿의 실패만 다시(계약 변경 UXR-C2의 [요구], `ux.md` 7).** `RunPanel::rerun_failed_series(runs: Vec<(Arc<Path>, Arc<[Arc<str>]>)>, cx)`: 프로필마다 그 기록에서 다시 돌릴 테스트의 이름. 조립이 다시 돌릴 것이 없는 프로필을 뺀다. 먼저 패널의 시작 판단(진행 중인 실행, 엔진), 그다음 `Launch::rerun_series(request, choices, runs: Vec<(Arc<Path>, RunScope)>, cx)`: 마지막 실행이나 작업공간의 대상이 벤치면 `쓸 수 없음(벤치 실행은 DUT 프로필 하나로 돈다)`, 대상이 없으면 `쓸 수 없음(대상을 고르지 않음)`이고 아무것도 시작하지 않는다(벤치 다시 실행 확인도 열지 않는다). 그 밖에는 실행 설정이 고른 프로필 여럿과 같은 묶음이다: `Runs::begin_series(그 프로필들)`, 프로필마다 한 실행, 같은 세션, 그 실행의 파일·이미지·속도. 묶음은 프로필마다 자기 범위(`Series::scopes`)를 지니고, 끝나거나 멈추면 작업공간의 DUT 프로필은 `Series::restore`로 돌아간다: 실행 설정의 묶음은 첫 프로필(지금과 같음), 실패만 다시의 묶음은 다시 돌기 전의 작업공간 프로필.
- **준비 중 바뀐 입력.** 직행 시작의 세션이 열리는 동안 실행 입력이 바뀌면 그 끝은 직행 시작의 글 `직행 시작이 시작 요청 없이 끝남 · 실행 입력이 바뀜`이다(`ux.md` 7 「준비 중의 바뀜」. 전에는 `실행 입력이 바뀜`만이었다).
- 시험: 조립의 `tests/uxr_fin2`(머리를 셸의 고침 안에서 그림, 프로필 여럿의 실패만 다시와 벤치의 거절, 준비 중 벤치 연결·실행 입력의 바뀜).

## 꾸러미 UXR-W3M: 프로젝트의 중단점 목록, 켜고 끄기, 위치를 잃은 중단점의 알림 (계약 변경 UXR-C4, ADR 0072의 묶음 M)

- **행.** `BreakpointListRow`의 자리가 `home: BreakpointHome`이다: `Set { document, entry }`(열린 문서의 모음의 항목) 또는 `Kept { file, at, kept, document }`(작업공간이 지닌 남은 중단점, `hbs_workspace.md`의 「꾸러미 UXR-W3M」). `document()`, `off()`가 그 값을 읽는다. 열린 문서의 행(줄 차례, 위치 잃음은 끝), 그 문서의 붙지 않은 남은 것(`중단점 위치 잃음`, 남은 줄 번호와 글), 그 뒤에 열리지 않은 파일의 남은 것(정규 경로의 차례, 디스크의 글에 엄격한 규칙으로 읽어 서 있는 줄 차례, 서 있지 않은 것은 끝)이다. 열리지 않은 파일의 켜진 것은 표식 `●`이고 상태 낱말이 없다(`BreakpointTarget::Kept`: 실행이 쓸 때 풀린다), 꺼 둔 것은 `중단점 꺼 둠`과 빈 표식, 서 있지 않거나 파일을 읽지 못한 것은 `중단점 위치 잃음`이다.
- **켜고 끄기.** 새 동작 `BreakpointAction::Toggle`: 목록의 `space`, 단추 [켜기] / [끄기](고른 행이 꺼져 있으면 [켜기]), 팔레트의 `중단점: 고른 중단점 켜고 끄기`. 열린 문서의 행은 `Documents::set_breakpoint_enabled`, 남은 행은 `set_kept_enabled`로 그 자리에서 바꾼다. 위치를 잃은 행은 `쓸 수 없음(중단점 위치 잃음)`이다. 단추는 넷이 되어 Tab의 자리가 하나 늘었다(`TAB_STOPS`).
- **줄로 가기.** 열리지 않은 파일의 서 있는 행은 `BreakpointListEvent::GoToFile { file, line, text }`를 낸다(조립이 그 파일을 그 줄로 연다). 위치를 잃은 행은 그대로 거절이다.
- **지우기와 모두 지우기.** 남은 행은 자리와 행을 지은 판으로 지운다. 모두 지우기의 물음은 꺼 둔 것과 남은 것도 세고, 답은 남은 것의 판이 그대로일 때만 열린 문서의 모음과 남은 것을 함께 지운다.
- **실행 중.** 남은 것이 바뀌면(`KeptBreakpointsChanged`) 실행의 모음을 F9와 같은 길로 다시 보낸다. 다시 지은 모음의 노드가 엔진이 받은 것과 같으면(실행의 입력 파일이 열려 남은 것을 받았을 뿐) 요청을 보내지 않고 그것을 받은 모음으로 둔다.
- **위치를 잃은 중단점의 알림.** 디버그 실행의 시작이 모음을 푼 뒤 `RunBreakpoints::lost`가 0보다 크면 패널이 알림 하나를 낸다: `위치를 잃은 중단점 {n}개는 멈추지 않음` / `{n} breakpoints whose location is lost will not stop`(1이면 `breakpoint`). 시작은 그대로 간다(`LaunchEvent::Notice`). 뒤에 바뀜(꾸러미 UXR-T1): 계획 재생의 시작도 같은 알림을 낸다(끝의 절).
- 시험: `tests/run/fx_brk.rs`의 `space_turns_the_selected_breakpoint_off_and_on_in_its_place`, `a_closed_files_kept_breakpoints_are_listed_and_turned_off`, `hbstudio`의 `tests/fx_brk/w3m.rs`, `tests/fx_brk/debug.rs`의 `a_closed_group_files_breakpoint_stops_and_one_turned_off_does_not`.

## 꾸러미 UXR-W3J: Inspect의 `이름`과 `멈춘 까닭` (계약 변경 UXR-C4, `ux.md` 7.2, ADR 0072의 묶음 J)

- **멈춘 까닭.** 상태가 `at-failure`이고 시작이 값을 청한(들여다보기에 `bindings`가 있는) 멈춤에서 Inspect 탭의 맨 위(읽기 표 위)에 선다. 첫 줄 `멈춘 까닭 · {실패|오류} · {파일} · {n}줄`(줄이 없으면 `줄 알 수 없음`), 판정 줄이 없으면 ` · 세부는 결과의 그 줄에 있음`. 판정 줄마다 `멈춘 까닭 · {판정과 이유} · 관측 {값} · {출처} · {원천} · {시계} · {구간} · {파일} · {n}줄`(없는 것은 `알 수 없음`). `stopped_by`가 없으면 `멈춘 까닭 · 알 수 없음(엔진이 알리지 않음)`. 판정 줄은 `INSPECTION_ROWS_MAX`까지, 넘친 수는 `멈춘 까닭 · 외 {n}개`다.
- **이름.** 들여다보기의 줄 목록에서 준비된 관측자 뒤, 역할 읽기 앞이다. 머리 `이름`(툴팁: 이름의 값에는 시각이 없다는 글), 이름마다 `이름 · {이름} · {let|for each} · {값 또는 쓸 수 없음(이유)}[ · {출처}] · {원천} · {파일} · {n}줄`. 이유: `아직 닿지 않음`, `값을 내지 못함 · 실패`, `값을 내지 못함 · 오류`, `민감한 읽기 · 값 가림`. 모름 낱말은 ` · 알 수 없음`이 곁에 붙는다. 반복 변수와 출처 없는 `let` 값(반복 변수의 복사, 수정 회차 2)의 출처는 `없음(계획이 적은 값)`, 계산 값은 `hbs_runs::origin_text_in`의 꼴. 값이 없는 상태에는 출처 칸이 없다. `NAME_ROWS_MAX`(엔진의 상한 64)까지 보이고 넘친 수는 `이름 · 외 {n}개`, 이름이 없으면 `이름 없음`, 시작이 청하지 않았으면 `이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)`.
- 멈춤이 아니면 두 구역 모두 없다(지금처럼 들여다보기 전체가 없다). 화면은 값을 계산하거나 다시 견주지 않는다: 엔진이 보낸 철자를 그대로 보인다.
- 뒤에 바뀜(꾸러미 UXR-T1): 두 구역은 칸이 있는 표이고 줄로 가기와 복사가 있다(끝의 절). 위의 줄들은 `inspection()`의 글로 남고, 판정 줄의 글에 `기대 {원문 식}`이 들었다.
- 시험: `tests/run/fx_live.rs`의 `the_names_and_the_stop_cause_are_drawn_as_the_engine_gave_them`, `what_the_engine_did_not_give_is_unknown_and_a_running_run_has_no_section`. 앞 시험 셋은 청하지 않은 멈춤의 `이름 · 알 수 없음(…)` 줄을 더해 고쳤다.

## 꾸러미 UXR-W3L: 출력 탭의 콘솔 (계약 변경 UXR-C4, `ux.md` 7.2 「콘솔」, ADR 0072의 묶음 L)

- **줄.** 출력 탭은 그 실행의 모니터가 보관한 콘솔 줄 전부다(`MonitorSnapshot::console_lines`, 앞에는 마지막 여덟 줄). 고정 높이 행의 가상 목록(`console.rs`의 `Console`)이고 보이는 행만 짓는다. 줄은 받은 원문 그대로이고 배치의 관찰 시각과 시계 이름, 벤치면 장비가 툴팁에 있다(앞에는 줄 앞에 시계와 시각이 붙었다).
- **밀려난 줄.** `console_evicted`가 0이 아니면 첫 행이 `보관 범위 밖 · 앞의 출력 {n}줄` / `Outside the kept range · {n} earlier output lines`(1이면 단수)다. 보관한 줄이 없어도 선다.
- **따라가기.** 끝을 보고 있었으면 새 줄을 따라간다. 위를 읽고 있었으면 같은 줄이 같은 자리에 남는다: 새 줄이 와도, 한도가 위의 줄을 밀어내도 그렇다. 다른 실행은 끝에서 시작한다. 끝인지는 키트의 줄 하나(1 DIP) 안에서 보고, 옮기는 높이는 목록이 마지막으로 그린 행의 높이다: 화면 배율 125·150·175 %에서 gpui가 오프셋의 한도를 반올림하고 행을 장치 픽셀에 맞추기 때문이다(수정 회차 1).
- **키.** 줄을 누르면 골라지고 Ctrl+C가 그 원문을 복사한다. 위·아래·Page Up·Page Down·Home·End가 고른 줄을 옮긴다. 고른 줄은 받은 차례의 번호로 기억해 밀려난 뒤에도 다른 줄을 가리키지 않는다. Tab 자리는 요약 열의 나눔 막대 뒤다.
- **표면.** `RunPanel::output_scrollbar(&self, cx: &App)`(콘솔이 제 엔티티가 되어 `cx`를 받는다).
- 시험: `tests/run/uxr_w3l.rs`의 여섯(`every_kept_line_is_in_the_list_and_only_those_in_view_are_drawn`, `new_lines_follow_at_the_end_and_leave_a_reader_in_place`, `the_first_row_says_how_many_lines_are_no_longer_kept`, `a_line_is_chosen_and_copied_as_received`, 화면 배율의 `the_end_is_followed_at_every_display_scale`와 `a_reader_stays_in_place_where_rows_snap_to_device_pixels`), `src/console.rs`의 `a_lines_tooltip_says_when_its_batch_was_observed_and_on_which_clock`.

## 꾸러미 UXR-T1: 멈춤의 표, 줄로 가기, 복사, 재생의 알림 (`ux.md` 7.2)

```rust
pub enum InspectRowKind { Stop, Verdict, Name }                                   // + Copy
pub struct InspectRow { pub kind: InspectRowKind, pub cells: Arc<[SharedString]>, pub text: SharedString,
    pub step: Option<StepRef> }
impl RunPanel {
    pub fn inspect_rows(&self, cx: &App) -> Arc<[InspectRow]>;
    pub fn inspect_selected(&self, cx: &App) -> Option<usize>;
    pub fn go_to_inspected(&mut self, row: usize, cx) -> Result<(), RunPanelError>;
}
// ReplayStart에 pub lost: usize
```

- **행과 칸.** `show`가 들여다보기와 함께 짓고 그리는 동안 계산하지 않는다. `Stop`은 칸 하나(까닭과 줄), `Verdict`는 일곱(판정, 기대, 관측, 출처, 원천, 시계와 구간, 줄), `Name`은 다섯(이름과 종류, 값, 출처, 원천, 줄)이다. `text`가 행 전체의 글이고 칸의 툴팁과 Ctrl+C의 글이다. 계산 값의 출처 칸은 `계산`이고 입력의 출처는 `text`에 있다(근원 값을 모르면 그 사실은 칸에도 남는다). 값이 없는 이름의 출처 칸은 비어 있다.
- **그리기.** Inspect 탭의 맨 위에 `멈춘 까닭`, `이름`의 차례로 선다(`src/inspect_rows.rs`). `멈춘 까닭 · 알 수 없음(…)`, `이름 · 알 수 없음(…)`, `이름 없음`은 지금처럼 한 줄이다. `외 {n}개`는 구역의 끝 줄이고 고를 수 없다. 행의 수는 엔진의 상한 64와 `INSPECTION_ROWS_MAX`로 묶여 있어 가상 목록이 아니다(탭의 한 세로 스크롤 안에 선다).
- **고르기.** 두 구역이 하나를 나눠 쓴다. 키트 목록의 키와 누르기다. 멈춤이 바뀌어도 같은 행(종류, 줄, 이름)에 남는다. 키로 고른 행은 탭 안에 보이게 스크롤한다. Tab 자리는 출력 탭의 콘솔 다음이다.
- **줄로 가기.** Enter와 두 번 누르기가 `go_to_inspected`다. 실행 입력 가운데 그 다이제스트의 파일 하나와 그 실행이 읽은 글로 `Navigator::request_line`을 청한다(결과의 줄로 가기와 같은 길이라 조립이 위치 이력에 쌓는다). 거절은 `쓸 수 없음(줄 알 수 없음 | 파일 알 수 없음 | 실행한 바이트 없음)`, 닿지 못한 답은 `{파일} · {n}줄 · {까닭}`의 알림이다.
- **기대.** 디버그 실행을 처음 볼 때 그 실행의 글(`hbs_workspace::RunTexts`)을 배경에서 한 번 읽어 실행이 끝날 때까지 지닌다. `기대` 칸은 그 글의 그 줄이다. 없으면 `쓸 수 없음(실행한 바이트 없음)`, 읽는 동안 `찾는 중`이다.
- **재생의 알림.** `start_replay`가 재생을 받으면 `lost`가 0보다 클 때 디버그 시작과 같은 글을 한 번 낸다.
- 목록의 표식: 꺼 둔 중단점은 `GutterMark::Off`, 위치를 잃은 것은 `Unresolved`다.
- 시험: `tests/run/uxr_t1.rs`, 조립의 `tests/uxr_t1`(줄로 가기와 위치 이력), `tests/fx_replay`의 `the_replays_start_says_the_breakpoints_whose_location_is_lost`, `tests/fx_live`(실제 엔진의 `기대`).

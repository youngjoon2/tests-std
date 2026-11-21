# S3 계약 계획, 부분 "views": G 차선 전부

뷰 여섯(단계 카드, 인자 폼과 명령 도움말, 문제, 다이어그램, 실행, 결과), 계약 36(`hbs_station`, `hbs_runs`), 셸의 3단계 추가분(하위 보기, 대화 상자 층, 고정 키), 3단계 G 넘김(작업공간, 설정 창, 원문 뷰), 조립 3부와 4부, Zed 참고서의 3단계 절, 소유자 화면 확인표 2차의 자리.

- 쓴 이: 주도 세션이 띄운 계획 에이전트(G 차선, 부분 "views"). 상태: 주도 세션이 판정할 초안이다. 아무것도 빌드하거나 돌리지 않았다. cargo, gate, gpui에 관한 문장은 모두 아래 문서와 소스를 읽은 것이고, 2.6절의 "확인할 것"은 계약 행이 탐침 시험으로 답한다.
- 기준: main `220a49f`(2026-11-22). 줄 번호는 그 커밋에서 읽었다. 계약 행의 0걸음이 자기 base에서 다시 찾는다.
- 꼴은 2단계 G 계획(`..\S2-CG\plan.md`, 부록 `part-g.md`)을 따른다. 그 계획의 관례를 그대로 쓰고 3단계 관례를 더한다(0.3절).
- 설계와 ADR이 정하지 않은 것은 **[OD-V-n]**이다(7절). 본문은 권고를 가정한다. N 차선의 다른 부분에 요청하는 것은 **[R-n]**이다(6.1절).
- 표기: [ux 7.1] = `docs\spec\ux.md`의 절, [Z 2.11] = `zed-reference.md`의 절, [D 12] = 설계 12장, [16 3.4] = 설계 16장 3.4절, [inv 5] = `S2-END\inventory.md` 5절, [CG 34.1] = `S2-CG\decisions.md` 34절의 1, [C 46.5] = `S2-C\decisions.md` 46절의 5, [kit] = 병합된 계약이 정한 것, [ours] = 문서가 말하지 않아 이 계획이 정한 출발값([ux 0]의 [출발점]). "(추론)"은 문서에 없는 이 계획의 읽기다.
- 이름: 계약 행과 꾸러미 이름은 가칭이다. 설계 16장 3.4절의 이름(S3-CGa~c, S3-G1~G5)을 쓰고, 더하는 것(S3-CGd, S3-GS, S3-GW1, S3-GW2, S3-G5a·b)은 3절과 4절에 그 까닭을 적는다(16장 3.9 #39는 주도 세션이 정한다).

## 0. 근거와 읽은 것

### 0.1 읽은 것

- 설계: 16장 1~3절 전부(3.1 끝 조건, 3.2 기능, 3.3 사용 사례, 3.4 계약 목록과 물결, 3.5 넘겨받은 일, 3.6 관문, 3.7 장비 없는 검증, 3.8 소유자 몫, 3.9 열린 결정, 3.10 위험), 12장의 3단계와 일하는 방식, 10장 전부, 11장 전부, 6.7·6.8·6.10절, 7장(프로세스 모델, 명령줄, 가드, 무장, 안전 계획).
- ADR 0026, 0030.
- `docs\architecture\interfaces.md` 1~3.6절, 4.3, 4.4, 4.10, 5절. `quality-rules.md` 1~7장(PF, R, ST, FB, ER, TS, WU, HB). `dependencies.md` 1~3장. `docs\process\lead.md` 3~5절, 11절, 12절. `tools\README.md`의 "Adding a crate", "Layer policy", "Fixture paths". `tools\policy\layers.json` 전부.
- 접점 문서: `hbs_shell.md`(표면, 고정 키 표, 46.2, 46.3의 "하위 보기", 46.13, 48.3, 48.5, 48.7, 48.10), `hbs_ui.md`(표면, 46.19), `hbs_workspace.md`(27.5, 27.6, 27.27, 27.29, 27.30, 27.38의 묻는 것, 27.40의 1), `hbstudio.md`(49.1, 49.2), `hbs_view_source.md`(목차, 2절 머리, 9.7, 9.8), `hbs_record.md`(2절 fold 표면, 14절 48), `hbs_run_store.md`(2, 3, 11절), `hbs_text.md`(6, 7절), `hbs_plan.md`(IR 표면), `hbs_script.md`(구조 편집 `EditOp`), `hbs_cli.md`(실행 입력 다이제스트의 줄), `hbs_catalog.md` 23.3절, `hbs_testkit.md` 목차.
- spec: `ux.md` 0, 1, 2, 2.1, 2.2, 3, 4.8, 5, 6, 7, 7.1, 10, 11, 12절. `zed-reference.md` 머리와 요약, 1.1, 2.11, 13.6, 18절, 그리고 "history", "signature", "toolbar"의 줄. `requirements.md`의 ACC-3.x, EDT-1~11, EXE-1~11, UI-1~13, CHK-1·4, DUT-6, DEB-1~7, SIM-6, HBT-7, CMD-7.
- coord: `S2-END\inventory.md` 전부, `S2-C\plan.md` 0절(C-1~C-7, W-1~W-7), `S2-CG\plan.md` 0~3절과 8~10절, `S2-CG\part-g.md` 머리, `S2-CG\decisions.md` 29~34절, `S2-C\decisions.md` 41절의 2와 46절, `S2-R\decisions.md`의 arch-4·5·7 행, `BOARD.md`.
- 소스(공개 표면만): `crates\hbs_shell\src\keymap.rs`(고정 키 열둘, `RESERVED_KEYS`), `src\tests.rs` 140~146행(`fixed_keymap_cannot_bind_reserved_keys`), `src\shell.rs`의 공개 메서드, `crates\hbs_ui\src\icons.rs`(아이콘 스물), `crates\hbs_schema\src\step.rs`(`StepRef`, `Digest`), `crates\hbs_plan\src`의 공개 함수 목록, `crates\hbstudio\src\assembly_tabs.rs` 254~260행(`TabEvent`의 짜 맞춤), `crates\hbs_view_source\src\outline.rs` 445~457행과 `src\view.rs` 595~608행(`AnalysisEvent`의 짜 맞춤), `crates\hbs_cli\tests\support\mod.rs` 56~110행(시험이 실행 파일과 설치 배치를 찾는 법), `fixtures\s2\example`의 파일 목록과 `tests\boot.hbt`의 머리.
- gpui(Apache-2.0, 고정 커밋 `e8bc16a`의 cargo 체크아웃): `crates\gpui\src\executor.rs`의 `allow_parking`, `run_until_parked`, `block_test`의 이름과 문서 주석만(확인할 것 V-1의 근거).
- 열지 않은 것: GPL인 Zed 크레이트의 소스, `legacy\`.

### 0.2 이 부분이 맡는 것과 맡지 않는 것

| 맡는 것 | 맡지 않는 것(누가) |
|---|---|
| G 차선의 계약 행 전부와 G 물결 꾸러미 전부 | N 차선의 계약과 물결(N 부분). 이 부분이 그것에 바라는 것은 6.1절의 R-n이다 |
| 계약 36의 표면(시뮬레이션 대상)과 결과 몫 | 묶음 C의 메시지 모양, 기준 제어 대화록, `hbs_engine_client`의 표면(S3-C2) |
| 셸 고정 키의 계약 변경, 하위 보기 전환 컨트롤, 실행 설정 화면이 뜨는 층 | "안전 상태로"의 전용 키(4단계, [ux 10]) |
| 3단계 G 계약: [inv 5] "3단계 G 계약" 여섯, [CG 34.1], [CG 34.3], 16장 3.4 "미정" 행의 G 몫 | 팩 그룹 파일 고르기, import 매핑, 저장 하나, 입력 한도 표의 N 함수(S3-CX). G는 그것을 채택한다 |
| S3-Z1이 더할 참고서 절의 목록 | 참고서를 쓰는 일(주도 세션의 문서 꾸러미) |
| 소유자 화면 확인표 2차의 항목 자리 | 확인표를 내는 일, `ux.md`에 적는 일(주도 세션, S3-D) |

### 0.3 관례

**그대로 쓰는 것.** C-1~C-7(`S1-C\plan.md` 0절, 2단계에 고친 것은 `S2-C\plan.md` 0절). G-1~G-16(`S2-CG\plan.md` 0절): 골격 본문은 그 부분의 `NotInThisStage`를 돌려주고, 골격의 `render`는 그 갈래의 `Display` 글을 그린다. 엔티티 생성자는 실패하지 않는다. fixture는 `src\fixtures\`에 기능 `fixtures` 뒤에 두고 크레이트의 통합 시험 대상 하나(`tests\<크레이트>.rs`)에서만 쓴다. 고정 표와 글은 두 번 본다(사본 시험과 근거 시험). 시험은 창이 필요 없다. 뷰 크레이트(G-8), 조립은 풀이다(G-9), 모델 엔티티(G-10), 파생 값은 키를 지닌다(G-11), 참고서 절이 먼저다(G-12), 넓힘은 main을 녹색으로 둔다(G-13), 구현된 부분 위의 계약 행(G-14), fixture는 크레이트 사이를 넘는 것만(G-15), 앞 부분은 단계 끝까지 서는 것만 단언한다(G-16). W-1, W-3(모양 바뀜은 이름으로 적는다), W-6(가벼운 절차)도 G 크레이트에 같다.

**3단계에 더하는 것.**

- **G-17 모델과 프로세스.** `hbs_station`과 `hbs_runs`는 엔진에 `hbs_engine_client`로만 닿는다(`layers.json`의 `reach` 규칙, 설계 11장 규칙 4). 엔진은 `Cooperative`로 띄우고 어떤 길로도 죽이지 않는다(HB-1, 설계 7장). 정지는 제어 메시지이고 닫기는 EOF다. 프로세스는 사람의 동작(실행 시작)에만 띄운다. 시작은 엔진을 기다리지 않는다(PF-5). 엔진이 없거나 죽으면 그 기능은 `쓸 수 없음(이유)`다(FB-4). 대체 길이 없다.
- **G-18 시뮬레이션 라벨.** 실행, 결과, 이력의 모든 값이 대상과 원천을 지닌다. 판정 낱말은 단계 라벨(`시뮬레이션 실행`)과 함께만 그린다([ux 3] 규칙, SIM-6). 라벨을 그리는 자리마다 그것을 보는 시험이 있다.
- **G-19 위치와 시계.** 화면에 보이는 모든 시각과 구간은 위치 낱말(계획 / 실행 중 / 측정 / 기록)과 시계 이름(엔진, 어댑터, 장비, 가상)을 지닌다([ux 3]). 계획 값은 측정으로 보이지 않는다.
- **G-20 파생 보기.** 단계 카드, 다이어그램, 인자 폼, 문제는 작업공간 분석의 발행 값(`AnalysisKey`)으로 그린다. 스스로 해석하지 않는다(PF-1). 층마다 `현재`/`낡음`을, 돌지 않은 층은 `쓸 수 없음(이유)`를, 첫 분석 전은 `찾는 중`을 보인다. 한계와 결합의 규칙은 순수 크레이트의 함수 하나에 있고 뷰가 다시 짓지 않는다(AGENTS 10, OD-V-14, OD-V-15).
- **G-21 G 크레이트의 실제 프로세스 시험.** 한도 있는 감독기(`hbs_testkit::supervise`) 아래에서 돌고 사건(EOF, 종료, 거부)으로 촉발한다(TS-11, TS-14). sleep이 없다. 엔진 역할의 상대는 재생 상대 `hbs-peer.exe`가 손으로 쓴 기준 제어 대화록으로 하고(설계 11장 규칙 5), 실제 `hbs.exe`와 `hbs-sim.exe`는 스크래치 설치 배치에서만 쓴다(`crates\hbs_cli\tests\support\mod.rs`의 설치 배치와 같은 꼴). 장비, COM, HID, 벤더 DLL, 바깥 네트워크를 열지 않는다(ADR 0030 결정 3). 다른 패키지의 실행 파일은 `testBins`가 짓는다(2.2절).
- **G-22 3단계 G 코드에는 벤치 길이 없다.** 3단계 G 크레이트의 어떤 값과 함수도 벤치 대상의 실행을 요청하지 않는다: `hbs_runs`의 요청에는 대상 필드가 없고 시뮬레이션뿐이다(계약 37이 넓힌다). 실행 설정 화면의 벤치는 이유와 함께 꺼 둔다(FB-3). 그래서 관문을 통과한 커밋(S3-ON) 앞에 G 쪽 우회로가 없다(HB-22, AGENTS 3). 검토가 이것을 본다.
- **G-23 셸은 여전히 도메인을 모른다.** 하위 보기, 대화 상자, 패널 활성은 등록한 쪽이 고른 id와 이름과 불투명한 보기뿐이다. 셸은 그것이 원문인지, 실행 설정인지 모른다(계약 4, 46, 48과 같다).
- **G-24 키는 명령을 돌린다.** 3단계 고정 키는 48.5의 `Ctrl+P`와 같은 규칙이다: 키는 등록한 쪽의 이름 붙은 명령을 팔레트처럼 돌리고, 명령이 없거나 지금 쓸 수 없거나 다른 층이 떠 있으면 아무 일도 하지 않는다. 셸은 키를 갖고 화면은 갖지 않는다.

### 0.4 3단계 G 끝에 있는 것

| 크레이트 | 3단계에 새것 | 계약 |
|---|---|---|
| `hbs_shell`(넓힘) | 문서 탭의 하위 보기와 전환 컨트롤, 등록한 쪽의 대화 상자 층, 등록 패널을 보이고 활성으로 하기, 고정 키 넷(`F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`), 그린 글꼴 크기의 기록 | [셸3](OD-V-1) |
| `hbs_view_steps`(새) | 단계 카드: 카드, 순서 있는 동작, 창의 레인, 반복 회차, 함께 강조, 카드 옮기기의 `reparented` | [단계] |
| `hbs_view_command`(새) | 오른쪽 패널 `명령`: 명령 도움말과 인자 폼 | [단계] |
| `hbs_view_problems`(새) | 아래 패널 `문제` | [문제] |
| `hbs_view_diagram`(새) | 하위 보기 다이어그램과 타임라인 | [문제] |
| `hbs_station`(새) | 시뮬레이션 대상의 엔진 세션 | 36 |
| `hbs_runs`(새) | 실행 제어, 실행 중 프레임, 결과(기록의 투영), 실행 이력 | 36 |
| `hbs_view_run`(새) | 아래 패널 `실행`과 실행 설정 화면의 내용 | [실행] |
| `hbs_view_results`(새) | 아래 패널 `결과`: 결과와 실행 이력, 기록에서 줄로 | [실행] |
| `hbs_workspace`(넓힘) | 4부: 분석이 내는 카드·타임라인 투영과 인자 폼 묻기. 5부: 사용자 팩 자리, 신뢰 상태, 실행 입력과 그 다이제스트, 기록 폴더 자리, 닿는 팩 그룹 파일, N 함수의 채택(저장, import, 한도), 레지스트리 빌드와 완성의 차례를 정하는 시험 수단 | 27 넓힘([단계], [넘김]) |
| `hbs_view_source`(넓힘) | 남의 선택을 함께 강조, 하위 보기 하나로 서기 | 28 넓힘([조립3]) |
| `hbs_view_settings`(넓힘) | 그린 글꼴 크기의 기록 | 49 넓힘([조립3]) |
| `hbstudio`(넓힘) | 3부: 하위 보기, 패널 `명령`과 `문제`, DUT 프로필 고르기, [CG 34.1], 넘김의 시나리오. 4부: 패널 `실행`과 `결과`, 실행의 명령과 키, 엔진 자리, 실제 프로세스를 거치는 시나리오(ACC-3.10) | 49 넓힘([조립3], [조립4]) |

크레이트 여덟이 새로 든다. `layers.json`은 여덟을 이미 적고 있다(2.2절).

## 1. 계약마다

계약마다 번호, 크레이트, 설명 문서, 공개 표면의 요지, 골격의 "이 단계에 없음" 자리, 손으로 쓴 기준과 fixture, 관례에 더할 것이다. 표면은 스케치다. 이름은 계약 작성자가 정한다. 계약 문서가 적을 동작은 번호 붙인 목록으로 적었다. 물결 꾸러미의 사례는 계약 문서의 "사례 목록"(G-15)에서 그 꾸러미가 쓴다.

### 1.0 문서: S3-Z1 Zed 참고서의 3단계 절

- **크레이트.** 없다. `docs\spec\zed-reference.md`(주도 세션의 문서 꾸러미).
- **근거.** [ux 0]: 참고서에 그 화면의 절이 없으면 화면을 만들기 전에 절을 더한다. G-12. [16 3.4] 물결 0 문서 행. 16장 3.9 #21(디버거 패널 배치는 설계 10장이 "4단계 전"이라 적었지만 `hbs_view_run`은 3단계다).
- **더할 절**(2단계 12~17절처럼 절마다 "Windows 기본 키" 표 하나와 출처 표시, 끝에 3단계 G 차선과의 대응 절 하나):

| 절 | 무엇 | 기대는 계약과 열린 결정 |
|---|---|---|
| 프로젝트 진단 보기(13.6절을 넓힌다) | 여는 동작과 상태 표시줄 단추, 파일별 묶음과 머리, 경고 켜고 끄기, 지금 파일만 보기, 위치로 가기, 키(`ctrl-shift-m`은 지금 [W]) | [문제], OD-V-5, OD-V-20 |
| 디버거 패널의 배치와 도구 막대(2.11절을 넓힌다) | 패널의 하위 영역, 도구 막대 단추의 구성과 차례(지금 "미확인", 참고서 6.1절), 새 세션 대화상자의 구성, 세션 목록 | [실행], 계약 36, OD-V-2 |
| Settings 컨트롤(3.2절을 넓힌다) | 숫자 칸과 stepper, 고르기, 켜고 끄기, 글 칸, 잘못된 값의 표시 | [단계], OD-V-16 |
| signature help(12.4절의 "서명 도움"을 넓힌다) | 뜨는 때, 자리, 닫는 키, 활성 인자의 표시 | [단계](명령 도움말) |
| 에이전트 스레드 이력(4절을 넓힌다) | 이력 목록, 열기, 항목에 보이는 것 | [실행](실행 이력) |
| (확인할 것) 문서의 하위 보기 전환의 본보기 후보 | 편집기 도구 막대의 단추와 미리보기를 여는 동작을 문서 사이트가 어떻게 적는지. 적지 않으면 "확인하지 못함" | OD-V-3 |

- **수용.** 이름 훑기와 링크 검사. 근거는 Zed의 동작과 공개 문서뿐이다. 확인하지 못한 것은 "확인하지 못함"으로 적는다(ADR 0018 결정 6).
- **차례.** 모든 절이 S3-CGa 앞에 main에 있다(OD-V-26 (a), 2단계 G-12의 전례).

### 1.1 계약 [셸3]: 셸의 3단계 추가분 (`hbs_shell`, 계약 4·46·48을 넓힌다)

- **설명 문서.** `docs\interfaces\hbs_shell.md`의 새 절 "3단계 추가".
- **덮는 것.** 문서 탭의 하위 보기와 그 전환 컨트롤([ux 10], `hbs_shell.md` 46.3의 "하위 보기"와 46.13: "전환은 셸이나 조립부에 있게 된다"), 실행 설정 화면이 뜰 층(설계 10장: "모달이 실행 설정 화면이다", OD-V-2), 등록 패널을 보이고 활성으로 하기(OD-V-6), 고정 키 `F4`, `Shift-F5`, `Ctrl-Shift-F5`(`hbs_shell.md` 46.13, [ux 7.1] 911행, OD-V-4)와 `Ctrl-Shift-M`(OD-V-5), 그린 글꼴 크기의 기록([CG 34.3], [inv 5] "3단계 G 계약"의 여섯째).
- **공개 표면의 요지.**

```rust
// 고정 키(46.2의 표를 넓힌다). 열여섯 줄
pub enum ShellAction { /* 열 */ RunStart, RunStop, RunRerun, ShowProblems }   // + Copy
pub const KEYMAP: [(&str, ShellAction); 16];
pub const RUN_START: &str; pub const RUN_STOP: &str; pub const RUN_RERUN: &str; pub const PROBLEMS_SHOW: &str;
    // 등록한 쪽 명령의 id. 48.5의 FILE_FINDER, 48.10의 SETTINGS_OPEN과 같은 자리

// 하위 보기
pub struct SubviewId(/* SharedString */);                         // + Hash
impl DocumentTab {
    pub fn subview<V: Render + Focusable>(self, id: SubviewId, label: impl Into<SharedString>, view: Entity<V>, cx: &App) -> DocumentTab;
}
impl Shell {
    pub fn set_subview(&mut self, tab: &TabId, subview: &SubviewId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn subview(&self, tab: &TabId) -> Option<SubviewId>;
}
// TabEvent에 새 갈래: SubviewChanged { id: TabId, subview: SubviewId }

// 등록한 쪽의 대화 상자 층(48.3의 다섯에 여섯째)
pub struct DialogId(/* SharedString */);                          // + Hash
// ShellOverlay에 새 갈래: Dialog { id: DialogId }
impl Shell {
    pub fn open_dialog<V: Render + Focusable>(&mut self, id: DialogId, view: Entity<V>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn close_dialog(&mut self, id: &DialogId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}

// 등록 패널을 보이기
impl Shell { pub fn activate_panel(&mut self, id: &str, focus: bool, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>; }

// 기록: ShellFrame에 새 필드 metrics: Option<UiMetrics>(render가 그린 글꼴 크기와 rem. 첫 render 전은 None),
//       subview: 활성 문서 탭의 활성 하위 보기와 그 그린 경계
```

- **설명 문서가 적을 동작.**
  1. 키의 규칙은 G-24다. 키마다 그 근거 줄: `F4` = 참고서 2.11의 `debugger::Start`, `Shift-F5` = `debugger::Stop`, `Ctrl-Shift-F5` = `debugger::RerunSession`, `Ctrl-Shift-M` = 13.6의 `diagnostics::Deploy`([W], 사이트 표기). [ux 7.1] 표에 줄이 있어야 한다(`F4`, `Shift-F5`, `Ctrl-Shift-F5`는 이미 있다. `Ctrl-Shift-M`은 S3-D가 더한다).
  2. 예약 키는 수식 없는 `F5`, `F6`, `F9`, `F10`, `F11`이다(키 뜻은 그대로다: 46.2 주석 "Unmodified reserved keys have no action"). 시험은 키의 끝 마디가 아니라 키 전체를 견준다(2.6절 V-6).
  3. **하위 보기.** 하위 보기를 단 문서 탭은 처음 것이 활성이다. 전환 컨트롤은 그 탭의 본문 맨 위 띠에 하위 보기마다 글 단추 하나다([ours], OD-V-3). 상태 라벨이 아니라 단추다. 활성 하위 보기 하나만 그리고(`frame()`의 `subview`), 바꿀 때 포커스는 새 하위 보기로 간다. 보이지 않는 하위 보기의 엔티티는 놓지 않는다. 바꾼 뒤 `SubviewChanged`가 온다. 하위 보기가 없는 탭은 1·2단계 그대로다. 탭의 제목, 저장 안 됨, 닫기는 하위 보기와 상관없다. 셸은 하위 보기의 뜻을 모른다(G-23).
  4. **대화 상자 층.** 한 번에 하나의 층 규칙(46.6, 48.3)을 여섯째 층에도 지킨다: 뿌리 수준 키 묶음을 막지 않는다(`ux.md` 2.2: 어떤 모달도 "안전 상태로"의 키를 삼키지 못한다), 떠 있는 동안 탭 키·영역 키·메뉴 키는 아무 일도 하지 않는다, 바깥 누르기는 아무것도 하지 않고 아래에 닿지 않는다(물음 층과 같다, [ours]). 셸은 스스로 닫지 않는다: 닫는 것은 `close_dialog`뿐이다. 내용은 등록한 쪽의 보기이고 키트 `overlay_layer`(`hbs_ui.md` 46.19)의 상자에 든다. 닫히면 포커스는 46.6의 규칙대로 돌아간다. 다른 층이 떠 있으면 `open_dialog`는 `OverlayOpen`이다.
  5. **패널 보이기.** `activate_panel(id, focus)`는 그 패널의 영역이 닫혀 있으면 열고, 그 패널을 그 영역의 활성으로 하고, `focus`면 포커스를 준다. 모르는 id는 오류다. 층이 떠 있으면 `OverlayOpen`이다. 이 메서드는 다른 패널을 지목하는 통로가 아니다: 부르는 것은 조립뿐이다(계약 4, 4.4).
  6. **기록.** `ShellFrame::metrics`는 render가 그린 `UiMetrics`다. 테마를 기록에 실은 S2-RF-G의 방식(48.20의 4)과 같다.
- **호출자가 가정하면 안 되는 것.** 셸이 하위 보기나 대화 상자의 뜻을 안다. 키가 부를 명령이 언제나 있다. 대화 상자가 스스로 닫힌다. `activate_panel`이 숨은 패널을 만든다. `SubviewChanged`가 포커스가 옮겨진 뒤가 아닌 때 온다.
- **골격의 "이 단계에 없음".** `ShellError::NotInThisStage`(새 갈래), `TabError::NotInThisStage`(새 갈래): `set_subview`, `open_dialog`, `close_dialog`, `activate_panel`의 본문. 고정 키 표와 그 디스패치는 진짜다(48.5와 같은 길이고 표는 사본·근거 시험이 본다). S3-GS가 표지를 없앤다.
- **손으로 쓴 기준과 fixture.** `crates\hbs_shell\src\fixtures\`의 새 파일 하나: `expected_keymap_stage3()`(열여섯 줄, 줄마다 근거), 사본 시험과 근거 시험(G-3). 하위 보기, 대화 상자, 패널 보이기는 사례 목록이다(G-15).
- **기존 줄의 모양 바뀜**(G-13, W-3. 행이 고친다): `crates\hbs_shell\src\keymap.rs`의 `KEYMAP` 길이와 `install_keymap`의 `match`, `src\tests.rs` 140~146행(`KEYMAP.len() == 12`와 끝 마디로 보는 예약 검사), `src\shell_tests.rs` 395행(예약 키 고리), 2단계 fixture `expected_keymap()`(열두 줄)과 그것을 견주는 시험, `TabEvent`의 새 갈래 → `crates\hbstudio\src\assembly_tabs.rs` 254~260행, `ShellOverlay`의 새 갈래와 `ShellError`·`TabError`의 새 갈래를 빠짐없이 짜 맞추는 곳(행의 0걸음이 base에서 찾는다).
- **관례에 더할 것.** G-23, G-24.

### 1.2 계약 [단계]: 단계 카드, 인자 폼과 명령 도움말 (`hbs_view_steps`, `hbs_view_command`), 작업공간 4부의 표면

- **설명 문서.** `docs\interfaces\hbs_view_steps.md`, `hbs_view_command.md`(새), `hbs_workspace.md`의 새 절 "계약 27 4부"(투영).
- **덮는 것.** 설계 6.10절(카드, 무손실 편집, 주석의 소속과 `reparented`), 10장의 "타입 있는 인자 폼", [ux 5](요구 아홉), EDT-2, EDT-3, EDT-4, EDT-9(S3), EDT-10, TYP-11(`벤더 고유`), CMD-7(`제공 안 됨`), ACC-3.11 앞부분, UC-3.3.
- **공개 표면의 요지.**

```rust
// hbs_view_steps(문서 탭의 하위 보기 "단계")
pub struct StepsServices { /* 비공개: Documents, Navigator, Analysis */ }   // Clone
pub fn create_steps(document: DocumentId, services: StepsServices, appearance: Entity<UiAppearance>,
    window: &mut Window, cx: &mut App) -> Entity<StepsView>;
impl StepsView { pub fn frame(&self) -> StepsFrame; pub fn document(&self) -> DocumentId; }
pub struct StepsFrame { pub state: DerivedState, pub cards: Vec<CardRecord>, pub rows_built: usize,
    pub highlighted: Option<LineId>, pub reparented: Vec<LineId> }
pub enum DerivedState { Searching, Current, Stale, Unavailable(LayerReason) }   // 찾는 중 / 현재 / 낡음 / 쓸 수 없음(이유)
pub enum StepsEvent { Notice(SharedString) }

// hbs_view_command(오른쪽 패널 "명령": 도움말과 폼, OD-V-17)
pub fn create_command(services: CommandServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<CommandView>;
pub struct CommandFrame { pub target: CommandTarget, pub help: Vec<HelpRow>, pub fields: Vec<FieldRecord> }
pub enum CommandTarget { NoSelection, NotACommand, Command { line: LineId, resolved: bool } }
pub struct FieldRecord { pub name: Arc<str>, pub kind: FieldKind, pub range: Option<RangeNote>, pub text: Arc<str>,
    pub preview: Option<Arc<str>>, pub state: FieldState }
pub enum FieldState { Set, NotSet /* 설정 안 함 */, Refused(Arc<str>) /* 칸에 남은 받지 않은 입력과 이유 */,
    Diagnosed { kind: Arc<str>, severity: Severity } }

// hbs_workspace 4부(계약 27을 넓힌다. 투영은 R-4의 순수 함수가 짓는다)
// DocumentAnalysis에 새 필드: projection: Option<Arc<hbs_plan::Projection>>   (테스트마다 카드와 타임라인)
impl Analysis {
    pub fn form(&mut self, id: DocumentId, base: Revision, line: LineId, cx: &mut Context<Self>) -> Result<FormRequest, AnalysisError>;
}
// AnalysisEvent에 새 갈래: Form(Arc<FormAnswer>)   (요청, 판, 레지스트리 세대, 문맥 세대, hbs_plan의 폼 값)
```

- **설명 문서가 적을 동작.**
  1. **카드.** `step` 블록 하나, 또는 step 밖의 줄 하나가 카드 하나다. 카드에는 순서 있는 동작이 있고, 동작마다 창의 레인(시작 표식, 실제 구간, 길이 칩)이 있다. 값은 분석이 발행한 투영에서 오고(OD-V-15) 뷰는 계획을 다시 셈하지 않는다(G-20). 길이를 계획이 모르는 동작(장비가 걸리는 시간)은 0으로 그리지 않고 모름으로 그린다(FB-5). 반복은 펼치지 않는다: 행에 반복 값과 회차가 붙는다(설계 6.8, `off_time=1 s`, `37/1000`). 행은 높이가 고정이고 가상화한다(PF-2).
  2. **풀리지 않은 명령**의 카드는 원문 토큰으로 보이고 `풀리지 않음`이 붙는다. 팩이 없는 명령에도 카드, 폼, 진단이 동작한다([ux 5]): 폼은 그 줄의 원문 인자 토큰을 글 칸으로 보이고 타입 칸을 짓지 않는다.
  3. **폼.** 레지스트리 스키마에서 생성한다. 손으로 쓴 명령별 폼이 없다. 칸마다 이름, 종류, 단위, 범위(DUT 프로필 한계로 좁힌 것과 그 한계의 출처), 지금 토큰의 글, 써 넣을 글의 미리보기, 상태다. 범위와 결합은 `Analysis::form`의 답이고(R-4), 뷰는 한계를 다시 견주지 않는다.
  4. **폼 편집.** 값을 받으면 `hbs_script::edit`(`ReplaceToken`, 없는 선택 인자는 `AddArgument`: 설계 6.10의 "줄 끝 주석 앞에 ` 이름=값`")의 패치를 `Documents::edit`로 보낸다. 패치는 정확히 그 인자 토큰의 범위 하나(또는 넣는 자리 하나)다. 원문 편집과 같은 문서, 같은 이력이고 되돌리기 한 걸음이다(EDT-2). 써 넣을 글을 먼저 보인다.
  5. **받지 않는 값과 써 넣는 값**(OD-V-16 (a)). 그 인자 타입의 토큰이 될 수 없는 입력(단위 없는 양, 차원이 다른 단위, 열거에 없는 낱말, 수가 아닌 것)은 칸에 남고 이유가 보이며 아무것도 쓰지 않는다. 토큰이 될 수 있지만 한계나 범위를 넘는 값은 쓴다. 분석의 진단이 그 칸에 보인다. 고쳐 주거나 버리지 않는다([ux 5]).
  6. **설정 안 함, 제공 안 됨, 벤더 고유.** 안 적은 선택 인자는 `설정 안 함`이다. 팩이 적지 않은 도움말과 메타데이터는 `제공 안 됨`이다(CMD-7). 벤더 동작(`역할.벤더.동작`)에는 `벤더 고유`가 붙는다(TYP-11, [ux 3]).
  7. **명령 도움말.** 공유 선택(`Navigator`)이 가리키는 줄의 명령을 따른다. 탭을 따르지 않는다(개요와 같다, [ux 4.8]). 명령의 설명, 매개변수마다 설명과 타입, 효과 등급을 레지스트리에서 보인다.
  8. **카드 옮기기.** 카드의 위아래 옮기기는 `hbs_script::edit`의 `MoveBlock`이다. 소속이 바뀐 줄은 `reparented`로 드러내고 머리 공백만 바뀐 줄은 `들여쓰기만 바뀜`으로 보인다(EDT-9, [ux 5], OD-V-19).
  9. **함께 강조.** 카드나 동작을 고르면 제 태그로 `Navigator::select`다. 남의 선택이 오면 그 줄의 카드와 동작을 강조하고 보이게 한다(EDT-10, OD-V-21).
  10. **키보드와 IME.** 카드와 동작 사이는 키로 오간다. 카드와 폼 사이는 영역 키다(OD-V-18). 칸의 글은 키트의 한 줄 입력(조합 중인 문자열은 값이 아니다, 계약 3)이다.
  11. **신선도.** G-20. 텍스트 층이 낡으면 편집은 아무것도 쓰지 않고 알린다(빠른 수정과 같은 규칙, [ux 4.8] "수정은 그 분석의 판에 속한다").
- **호출자가 가정하면 안 되는 것.** 폼이 값을 고친다. 카드의 길이가 측정이다. 투영이 지금 판의 것이다(키를 본다). 폼 답이 요청한 순서대로 온다.
- **골격의 "이 단계에 없음".** 두 뷰의 오류 열거의 `NotInThisStage`(엔티티 생성은 진짜, `render`는 그 `Display`를 그린다). `hbs_workspace`: `AnalysisError::NotInThisStage`(다시 더한다)와 `projection`이 늘 `None`인 본문. S3-G1과 S3-GW1이 없앤다.
- **손으로 쓴 기준과 fixture**(크레이트 사이를 넘는 것만). `crates\hbs_workspace\src\fixtures\`의 새 파일 `projection.rs`: 투영이 든 분석 값(`analysis_example()`의 변형)과 폼 답 값. 두 뷰의 시험이 읽는다(작업공간 → 뷰). 투영과 폼의 값은 R-4 계약의 사례 표에서 손으로 옮긴다. 폼 편집의 바이트 사례(값 바꾸기, 줄 끝 주석 앞에 선택 인자 넣기, 열거 낱말, 단위 있는 양, BOM·CRLF 문서, 한글 제목)는 사례 목록이고 S3-G1이 바이트를 쓴다.
- **기존 줄의 모양 바뀜**(행이 고친다): `DocumentAnalysis`의 새 필드 → `crates\hbs_workspace\src\analysis.rs`, `src\fixtures\analysis.rs`, 손으로 분석을 짓는 `crates\hbs_view_source\tests\**`과 `crates\hbstudio\tests\**`의 자리(0걸음이 찾는다). `AnalysisEvent`의 새 갈래 → `crates\hbs_view_source\src\outline.rs` 445~457행, `src\view.rs` 595~608행과 시험의 짜 맞춤.
- **관례에 더할 것.** G-20.

### 1.3 계약 [문제]: 문제 패널과 다이어그램 (`hbs_view_problems`, `hbs_view_diagram`)

- **설명 문서.** `docs\interfaces\hbs_view_problems.md`, `hbs_view_diagram.md`(새).
- **덮는 것.** [ux 2.1] 문제 행, [ux 3](진단의 낱말과 수의 규칙), [ux 6], 설계 6.10절(다이어그램), CHK-1, CHK-4, DUT-6, EDT-5, EDT-10, ACC-3.11 뒷부분, UC-3.4, UC-3.5.
- **공개 표면의 요지.**

```rust
// hbs_view_problems(아래 패널 "문제")
pub fn create_problems(services: ProblemsServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<ProblemsView>;
pub struct ProblemsFrame { pub scope: ProblemsScope, pub files: Vec<FileGroupRecord>, pub rows_built: usize }
pub struct FileGroupRecord { pub path: Arc<Path>, pub layers: [LayerRecord; 3], pub rows: Vec<ProblemRecord> }
pub enum LayerRecord { Counts { by_severity: Vec<(Severity, u32)>, freshness: Freshness }, Unavailable(LayerReason), Searching }
pub struct ProblemRecord { pub severity: Severity, pub layer: CheckLayer, pub kind: Arc<str>, pub message: Arc<str>,
    pub at: (u32 /* 줄 */, u32 /* 칸 */), pub stale: bool }

// hbs_view_diagram(문서 탭의 하위 보기 "다이어그램")
pub fn create_diagram(document: DocumentId, services: DiagramServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<DiagramView>;
pub struct DiagramFrame { pub state: DerivedState, pub chain: Vec<ChainRecord>, pub timeline: Vec<MarkRecord>,
    pub folded: Vec<LineId>, pub highlighted: Option<LineId>, pub rows_built: usize }
pub enum MarkKind { ActionTick, WaitGap, WindowBar, Delay, AlwaysBand, NeverHatch, HoldMark, ResourceLane }
```

- **설명 문서가 적을 동작.**
  1. **문제의 범위**(OD-V-20 (a)). 작업공간이 분석하는 문서(열린 문서)의 발견이다. 패널 머리가 그 범위를 말한다([ours] `열린 문서`). 보이지 않는 파일에 진단이 없다고 말하지 않는다.
  2. **행.** 파일별로 묶고 위치의 차례다. 행마다 심각도의 낱말과 아이콘(`문제`, `경고`, `힌트`, 심각도 `unresolved`는 `풀리지 않음`, [ux 3]), 층, 종류의 철자, 메시지의 첫 줄, 줄과 칸(칸은 유니코드 스칼라 수, 설계 6.9). 판정 축의 `오류`를 쓰지 않는다.
  3. **층과 수.** 층마다의 수는 그 층이 돌았을 때만 0을 보인다. 돌지 않은 층은 `쓸 수 없음(이유)`, 첫 분석 전은 `찾는 중`이다([ux 3]). 이유의 글은 원문 뷰의 표(`hbs_view_source.md` 9.9)와 같은 글을 쓴다(한 사실, 한 글. 그 표를 어떻게 나눌지는 계약 작성자가 정한다).
  4. **낡음.** DUT 프로필, 벤치, 대상을 바꾸면(`WorkspaceContext::set`) 그것에 기대는 층(레지스트리 층의 일부, DUT 프로필과 벤치 층)의 행과 수가 `낡음`이 되고, 새 분석이 오면 현재가 된다(CHK-4, DUT-6. 층마다의 신선도는 `hbs_workspace::freshness`).
  5. **위치로.** `enter`나 두 번 누르기가 `Navigator::go_to(NavRequest { path, target: Range { range, revision: Some(그 분석의 판) } })`다. 패널은 아무것도 열지 않는다(조립이 연다, 27.6의 4).
  6. **다이어그램.** 곧은 사슬이고 `call`, `repeat`, `for each`는 접는 상자다. 타임라인은 [ux 6]의 표 그대로다. 값은 투영에서 온다(OD-V-15). 3단계의 다이어그램은 계획만 그린다: 실행 중 위치, 측정, 기록을 겹치는 것과 그때의 `창 이전`은 기록 걷기(5단계)의 몫이다(OD-V-34). 계획 값에는 위치 낱말 `계획`과 시계 이름이 붙는다(G-19).
  7. **반복은 펼치지 않는다.** 반복 횟수가 `MAX_REPEAT`이어도 지은 행 수는 반복 횟수에 비례하지 않는다(`frame()`의 `rows_built`).
  8. **그리기.** 캔버스는 `hbs_view_diagram` 안에서만 gpui를 직접 만진다(등록부 4.3의 "키트(와 다이어그램의 캔버스)"). 색과 간격은 테마 토큰에서만 온다. 선 굵기, 색, 배치는 [출발점]이고 확인표 2차에 오른다([ux 6]).
  9. **함께 강조.** 1.2의 9와 같다.
- **골격의 "이 단계에 없음".** 두 뷰의 오류 열거. S3-G2가 없앤다.
- **손으로 쓴 기준과 fixture.** 새 fixture 없음: 1.2의 `projection.rs`와 2단계 `analysis_example()`을 읽는다. 사례 목록: 층 셋의 상태 조합, 10,000개 발견의 가상화, 접힌 상자, 반복 상한, 한 줄짜리 창, 시작 지연이 있는 창, 자원 레인이 겹치는 경우.
- **관례에 더할 것.** 없음(G-19, G-20).

### 1.4 계약 36: `hbs_station`과 `hbs_runs`의 표면, 시뮬레이션 대상

- **설명 문서.** `docs\interfaces\hbs_station.md`, `hbs_runs.md`(새).
- **덮는 것.** 설계 11장의 두 행 가운데 시뮬레이션 대상(설계 12장 3단계 계약, 등록부 3.4), 설계 7장 프로세스 모델과 기록, 설계 10장의 실행·디버그 패널과 결과, [ux 7], EXE-3, EXE-4, EXE-5, EXE-8, EXE-9, SIM-6, HBT-7, ER-8, ACC-3.10. 결과 몫: [inv 5] "결과 계약" 둘(`FileResult`의 파일 setup·teardown, 첨부의 대조).
- **공개 표면의 요지.**

```rust
// hbs_station: 시뮬레이션 대상의 엔진 세션(OD-V-8 (a): 세션은 실행 하나 동안)
pub struct EnginePlace { /* 비공개: 엔진 실행 파일의 절대 경로 */ }   // new(path) -> Option<EnginePlace>
pub enum EngineUnavailable { NoPlace, Missing { path: Arc<Path> }, SpawnFailed { path: Arc<Path>, detail: Arc<str> } }
pub enum SessionState { Idle, Starting, Ready, Ending, Ended(SessionEnd) }
#[non_exhaustive] pub enum SessionEnd { Closed, Exited { code: Option<i32> }, LostControl, Unavailable(EngineUnavailable) }
pub struct StationSnapshot { pub engine: Result<EnginePlace, EngineUnavailable>, pub session: SessionState, pub generation: u64 }
pub enum StationEvent { Changed(Arc<StationSnapshot>), SessionReady(EngineSession) }   // EngineSession: hbs_engine_client의 손잡이(R-2)
pub struct Station { /* 비공개 */ }                                    // EventEmitter<StationEvent>
impl Station {
    pub fn new(place: Option<EnginePlace>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self) -> Arc<StationSnapshot>;
    pub fn start_session(&mut self, cx: &mut Context<Self>) -> Result<(), StationError>;
    pub fn end_session(&mut self, cx: &mut Context<Self>) -> Result<(), StationError>;
}

// hbs_runs: 실행 제어, 프레임, 결과, 이력
pub enum RunScope { File, Test(TestKey), Tag(Name) }          // 파일 하나 안(OD-V-10). 커서 위치의 테스트는 뷰가 Test로 바꿔 준다
pub struct RunInputFile { pub path: Arc<Path>, pub digest: Digest }
pub struct RunRequest { pub file: Arc<Path>, pub scope: RunScope, pub dut: Arc<Path>, pub inputs: Arc<[RunInputFile]>,
    pub input_digest: Digest, pub out: Arc<Path> }             // 대상 필드가 없다: 시뮬레이션뿐(G-22)
pub struct RunId(/* u64 */);                                   // + Copy, Hash
pub enum Phase { Starting, Running, StopRequested, Ended }
pub enum FrameKind { Test, Group, Step }
pub struct Frame { pub kind: FrameKind, pub title: Option<Arc<str>>, pub step: StepRef, pub iter: Option<IterInfo> }
#[non_exhaustive] pub enum EndCause { Finished, Stopped, EngineEnded(SessionEnd), Refused(RunRefusal) }
pub struct RunView { pub id: RunId, pub request: Arc<RunRequest>, pub phase: Phase, pub frames: Arc<[Frame]>,
    pub folder: Option<Arc<Path>>, pub outcome: Option<Arc<RunOutcome>> }
pub struct RunOutcome { pub cause: EndCause, pub exit: Option<ExitCode>, pub results: Result<Arc<RunResults>, ResultsError> }
pub struct RunResults { /* 비공개 */ }   // fold의 RunResult, 머리의 사실(대상, 역할별 원천과 드라이버 검증 수준), 줄마다 증거, 파일 범위, 첨부와 그 대조
impl RunResults { pub fn new(/* 손으로 지은 값: fixture가 쓴다 */ ..) -> RunResults; /* 접근자 */ }
pub enum HistoryState { NotRead, Reading, Ready(Arc<[RunEntry]>), Failed { out: Arc<Path>, detail: Arc<str> } }
pub struct RunEntry { pub folder: Arc<Path>, pub started_utc: Arc<str>, pub state: EntryState }
pub struct RunsSnapshot { pub current: Option<Arc<RunView>>, pub last: Option<Arc<RunRequest>>, pub history: HistoryState }
pub enum RunsEvent { Changed(Arc<RunsSnapshot>), Opened { folder: Arc<Path>, results: Result<Arc<RunResults>, ResultsError> } }
pub struct Runs { /* 비공개 */ }                                       // EventEmitter<RunsEvent>
impl Runs {
    pub fn new(cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self) -> Arc<RunsSnapshot>;
    pub fn start(&mut self, session: EngineSession, request: RunRequest, cx: &mut Context<Self>) -> Result<RunId, RunError>;
    pub fn stop(&mut self, id: RunId, cx: &mut Context<Self>) -> Result<(), RunError>;
    pub fn read_history(&mut self, out: &Path, cx: &mut Context<Self>) -> Result<(), RunError>;
    pub fn open_record(&mut self, folder: &Path, cx: &mut Context<Self>) -> Result<(), RunError>;
    pub fn input_text(&self, results: &RunResults, input: &Digest) -> Option<Arc<TextDocument>>;   // 실행한 바이트(기록에서 줄로)
}
```

- **설명 문서가 적을 동작.**
  1. **엔진 세션**(OD-V-8 (a)). `start_session`은 `EnginePlace`의 엔진을 `hbs_engine_client`로 engine 모드(OD-V-9)로 띄운다: `Cooperative`, argv만, 셸 문자열 없음, PATH 없음(WU-1, WU-9, HB-1). 엔진 자리가 없거나 파일이 없으면 `쓸 수 없음(이유)`이고 대신 세우는 것이 없다(FB-4). 실행이 끝나면 뷰가 `end_session`을 부르고, 세션은 제어 통로를 닫는다(EOF). 죽이지 않는다. 한가한 세션이 없으므로 한가할 때 도는 심장박동 타이머가 없다(PF-4). 심장박동의 주기와 모양은 묶음 C의 것이다(R-1).
  2. **실행.** `start`는 `RunRequest`를 엔진의 제어 통로로 보낸다. 바이트를 보내지 않는다: 저장된 파일의 경로와 다이제스트, GUI가 지은 실행 입력 다이제스트를 보낸다(설계 7장, HB-20, OD-V-13). 엔진이 견주어 다르면 실행은 `Refused`로 끝나고 아무 판정도 없다. 한 번에 실행 하나다. 도는 실행이 있으면 `start`는 거절이다.
  3. **프레임.** 실행 중 프레임은 테스트 → 그룹 → step이다([ux 7]). 제어 통로의 진행 사건(R-1)에서 온다. 위치 낱말은 `실행 중`이다(G-19).
  4. **정지.** `stop`은 정지 메시지를 보내고 곧 `StopRequested`다. 엔진이 정리를 마치고 끝났다고 말하면 `Ended`다. 둘은 다르게 보인다([ux 7]: 요청됨과 끝남을 구분). 정지는 언제나 정리를 거친다. "안전 상태로"와 두 번째 Stop은 4단계 화면의 일이다(16장 3.6의 종료 경로 표).
  5. **결과는 기록의 투영이다**(EXE-3). 실행이 끝나면 `hbs_run_store::read_run`으로 그 실행 폴더의 `run.jsonl`을 읽고 `hbs_record::fold`로 접는다. 제어 메시지에서 판정을 짓지 않는다. 같은 기록을 다시 열면 같은 결과다. 꼬리가 없는 기록은 미완으로 보인다([ours] 글, OD-V-24). 판정 없음, 판정 불가(이유), 미평가(이유), 건너뜀(이유)는 통과가 아니다(HBT-7, ER-8).
  6. **결과의 사실.** 머리가 적은 대상, 역할마다의 원천과 드라이버 검증 수준(시뮬레이션 실행에서는 원천 `시뮬레이션`), 증거마다 값·단위·출처·원천·구간과 시계·표본 수·가장 긴 간격(EXE-4), 채널별 끝 상태표(EXE-5). 원천은 호스트가 아는 것만이다(HB-25). 결과의 어떤 값도 실장비 검증으로 보이지 않는다(ADR 0030 결정 4).
  7. **파일 범위**(OD-V-28 (a)). 파일 setup·teardown의 판정 줄과 그 안의 호출을 결과가 싣는다. 그 값은 R-6의 fold 넓힘에서 온다. 그 전에는 깃발 넷만이고 그 사실을 결과가 말한다.
  8. **첨부의 대조**([C 46.5]). 첨부를 읽을 때 첨부의 줄 번호와 원천을 기록의 `attach` 줄과 견준다. 맞지 않으면 그 첨부는 원문과 함께 결함으로 보인다([ours] 글). 고르지 않고 버리지 않는다(FB-8).
  9. **이력.** `read_history(out)`는 그 폴더의 실행 폴더를 이름(`<started_utc>-<run>`)의 차례로 나열한다(R-6의 `list_runs`). 시각은 UTC이고 그렇게 보인다(G-19). 읽지 못한 폴더는 이유와 함께 항목으로 남는다.
  10. **실행한 바이트.** `input_text`는 기록의 입력 저장소에 있는 실행한 바이트다(R-6의 `read_input`). 기록에서 줄로 잇는 일(줄 비교)은 결과 뷰가 한다(OD-V-29).
  11. **스레드.** 엔진 클라이언트의 사건은 배경 실행기의 일로 받아 전경에서 상태를 바꾼다(PF-3, G-10). 폴링하지 않는다.
- **호출자가 가정하면 안 되는 것.** `Ended`가 통과다. 세션이 끝나면 기록이 완전하다. 정지 요청이 곧 끝남이다. 결과가 제어 메시지에서 왔다. 이력의 차례가 실행의 차례다(시계가 다르면 다르다). `RunRequest`가 벤치를 고를 수 있다.
- **골격의 "이 단계에 없음".** `StationError::NotInThisStage`, `RunError::NotInThisStage`, `ResultsError::NotInThisStage`. 스냅샷과 생성자는 진짜다. S3-G3이 없앤다.
- **손으로 쓴 기준과 fixture.** 기준 제어 대화록은 S3-C2의 것이다(N 소유, R-1). 그 가운데 GUI의 경우(시뮬레이션 실행 하나의 시작부터 끝, 정지 요청과 끝남, 다이제스트가 달라 거절, 실행 중 엔진의 끝)가 든다. G가 따로 대화록을 쓰지 않는다. `crates\hbs_runs\src\fixtures\`: 뷰가 읽는 스냅샷 값(`Starting`, 프레임이 든 `Running`, `StopRequested`, 손으로 지은 `RunResults`가 든 `Ended`, 이력)과 결과 값. 결과 값은 1·2단계의 손 기준 기록(`fixtures\s1\runs\`, `fixtures\s2\runs\`, `fixtures\s2\demo\runs\`의 `*.run.jsonl`. 시험이 스크래치 실행 폴더에 옮겨 `read_run`으로 읽는다)에 대해 설계에서 손으로 셈한 값이다(fold를 부르지 않는다, C-2). 미완 기록과 첨부가 맞지 않는 기록의 바이트는 새 손 fixture다(행 c1이 쓴다).
- **관례에 더할 것.** G-17, G-18, G-21, G-22.

### 1.5 계약 [실행]: 실행 패널과 결과 (`hbs_view_run`, `hbs_view_results`)

- **설명 문서.** `docs\interfaces\hbs_view_run.md`, `hbs_view_results.md`(새).
- **덮는 것.** 설계 10장의 실행·디버그 패널과 결과 행, [ux 7], [ux 7.1], EXE-8, EXE-9, SIM-6, UC-3.2, UC-3.6, 16장 3.6 종료 경로 표의 "Stop" 행(S3-G4).
- **공개 표면의 요지.**

```rust
// hbs_view_run
pub struct RunServices { /* 비공개: Station, Runs, Documents, Analysis, Navigator, WorkspaceContext, Project */ }
pub fn create_run_panel(services: RunServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<RunPanel>;
pub fn create_run_settings(services: RunServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<RunSettingsView>;
impl RunPanel { pub fn frame(&self) -> RunFrame; pub fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>); pub fn rerun(&mut self, ..); }
pub enum RunSettingsEvent { Close }                                   // 조립이 close_dialog를 부른다
pub struct RunSettingsFrame { pub choices: Vec<ScopeChoice>, pub dut: DutChoice, pub target: TargetChoice, pub confirm: ConfirmState }
pub enum ConfirmState { Run, SaveAndRun /* 저장하고 실행 */, Unavailable(Arc<str>), Working(WorkStep) }

// hbs_view_results
pub fn create_results(services: ResultsServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut App) -> Entity<ResultsView>;
pub struct ResultsFrame { pub history: Vec<HistoryRecord>, pub shown: Option<ShownRecord>, pub rows_built: usize }
pub struct ResultRowRecord { pub stage: &'static str /* 시뮬레이션 실행 */, pub verdict: Verdict, pub title: Arc<str>,
    pub evidence: Vec<EvidenceRecord>, pub link: LinkState }
pub enum LinkState { Searching, Same(LineId), Moved(LineId), Gone }   // 찾는 중 / 같음 / 옮겨짐 / 사라짐
```

- **설명 문서가 적을 동작.**
  1. **실행 설정 화면**(OD-V-2 (a)). 셸의 대화 상자 층에 뜬다(`F4`, 명령 `RUN_START`). 고르는 것: 파일(활성 문서의 테스트 파일), 테스트 하나, 태그, 커서 위치의 테스트(공유 선택의 줄을 지금 분석의 개요에서 찾는다)([ux 7], EXE-8). 범위는 파일 하나 안이다(OD-V-10). DUT 프로필(프로젝트의 DUT 프로필 파일 가운데, 처음은 작업공간 상태의 것)을 고르면 작업공간 상태가 바뀐다(OD-V-7, ST-2). 대상은 시뮬레이션뿐이고 벤치는 이유와 함께 꺼 둔다(G-22).
  2. **저장하고 실행**(OD-V-11). 실행의 입력 가운데 저장 안 된 열린 문서가 있으면 단추는 `저장하고 실행`이다. 누르면 그 문서들을 저장하고, 분석이 저장한 판으로 현재가 되기를 기다리고(`찾는 중`), 작업공간의 실행 입력(OD-V-13)을 받아, 세션을 열고 실행을 시작한다. 저장이 실패하면 실행하지 않고 원인을 보인다(ER-7). 쓸 수 없는 이유는 `쓸 수 없음(이유)`로 단추에 붙는다(FB-3).
  3. **실행 패널.** 머리에 단계 라벨 `시뮬레이션 실행`, DUT 프로필, 상태(`실행 중`, 정지 요청, 끝남)를 보인다. 도구 막대: 시작(`F4`), 정지(`Shift-F5`), 마지막 실행 다시(`Ctrl-Shift-F5`). 쓸 수 없는 단추는 이유와 함께 꺼 둔다. 프레임은 테스트 → 그룹 → step이고 REPL은 없다([ux 7]). 일시 정지와 카운트다운은 없다(OD-V-22).
  4. **마지막 실행 다시.** 같은 선택(`RunsSnapshot::last`)으로 2의 흐름을 다시 돈다. 무장을 건너뛰는 키가 없다는 [ux 7]의 규칙은 3단계 시뮬레이션에는 무장이 없으므로 그대로 선다.
  5. **결과.** 왼쪽에 실행 이력, 오른쪽에 고른 기록의 결과다. 결과 행마다 단계 라벨, 판정의 아이콘과 낱말, 제목(반복 행은 반복 값과 회차), 증거(1.4의 6). 끝 상태표는 채널마다 `확인됨` / `지령됨(확인 불가)` / `실패` / `알 수 없음`이다. 판정 없음은 통과로 그리지 않는다. 행은 가상화한다.
  6. **기록에서 줄로**(EXE-9, OD-V-29). 결과 행의 줄(`StepRef`의 입력 다이제스트와 줄)을 실행한 바이트(`Runs::input_text`)와 지금 문서(`Documents`의 스냅샷)의 줄 비교(R-5)로 잇고 `같음` / `옮겨짐` / `사라짐`으로 보인다. 비교는 배경 실행기에서 하고 그 전에는 `찾는 중`이다. 열리지 않은 파일은 그 행에서 "줄로 가기"를 고르면 문서를 열고(`Navigator::go_to(Start)`), 열린 뒤 비교한다. `같음`과 `옮겨짐`은 그 줄로 가고(`NavTarget::Line`), `사라짐`은 가지 않고 알린다.
  7. **라벨.** G-18. `시뮬레이션 실행` 라벨을 그리는 모든 자리를 사본 시험이 본다. 결과 화면은 시뮬레이션 통과를 드라이버 검증으로 말하지 않는다.
- **골격의 "이 단계에 없음".** 두 뷰의 오류 열거. S3-G4가 없앤다.
- **손으로 쓴 기준과 fixture.** 새 fixture 없음: 1.4의 `hbs_runs` fixture와 `hbs_workspace` fixture를 읽는다. 줄 잇기의 사례(같은 줄, 위에 줄을 넣어 옮겨진 줄, 지운 줄, 한글 줄, CRLF 문서)는 사례 목록이고 기대는 R-5 계약의 표에서 온다.
- **관례에 더할 것.** 없음(G-18, G-19).

### 1.6 계약 [넘김]: 3단계 G 넘김 (`hbs_workspace` 5부, 계약 27을 넓힌다)

- **설명 문서.** `docs\interfaces\hbs_workspace.md`의 새 절 "계약 27 5부".
- **덮는 것.** [inv 5] "3단계 G 계약"의 셋째(레지스트리 빌드와 완성의 차례를 정하는 시험 수단, [CG 30.4]), 16장 3.4 "미정" 행의 `hbs_workspace` 몫(`PackPlaceInputs.user`, 신뢰 상태, 시험 수단), 16장 3.4 "3단계 G 계약"의 팩 그룹 파일을 고르는 함수 하나([CG 32.2]), S2-R arch-4·5·7의 G 쪽(S3-CX의 채택), 사용자 팩 자리(OD-62 (a)), I4의 G 쪽(제품 팩 확인을 엔진과 같은 함수로), HB-20의 G 쪽(OD-V-13), 기록 폴더의 자리(OD-V-12).
- **공개 표면의 요지.**

```rust
// 팩 자리와 신뢰(27.30을 넓힌다)
impl PackPlaceInputs { pub fn with_user(self, user: Arc<Path>) -> PackPlaceInputs; pub fn user(&self) -> Option<&Arc<Path>>; }
// Registries::new가 신뢰 기록을 읽는 값을 받는다(OD-V-30 (a): hbs_machine_store의 읽기). load_registry의 states가 비지 않는다

// 실행 입력(HB-20)
pub enum RunInputsState { Ready(Arc<RunInputs>), Unavailable(RunInputsReason) }
pub struct RunInputs { pub key: AnalysisKey, pub files: Arc<[(Arc<Path>, Digest)]>, pub dut: Arc<Path>, pub digest: Digest, pub out: Arc<Path> }
#[non_exhaustive] pub enum RunInputsReason { NotATest, Stale, Unsaved(Arc<[Arc<Path>]>), NoDutProfile, Layer(LayerReason), NoRunFolder }
impl Analysis { pub fn run_inputs(&self, id: DocumentId) -> RunInputsState; }

// 시험 수단(기능 fixtures 뒤): 레지스트리 빌드를 붙잡고 놓는 문([CG 30.4])
```

- **설명 문서가 적을 동작.**
  1. **사용자 자리와 신뢰 상태.** 사용자 팩 자리(`hbs_files`의 앱 자리, R-3)를 레지스트리에 주고, 신뢰 기록에서 읽은 상태를 `load_registry`의 `states`로 준다. 그래서 같은 입력이면 앱의 레지스트리 내용 다이제스트가 엔진의 것과 같다. 상태는 짐작하지 않는다(`hbs_catalog.md` 23.3: `Enabled`를 짐작하지 않는다). 신뢰 기록을 읽지 못하면 레지스트리 문제로 남고 상태는 없는 것으로 친다. 기록을 쓰는 일(허용)은 앱에 없다(팩 관리자는 5단계).
  2. **제품 팩 확인.** 제품 자리 팩의 상태는 엔진과 같은 함수(R-8)로 정한다. 앱이 따로 확인하지 않는다.
  3. **실행 입력.** 테스트 문서의 분석이 세 층 모두 현재이고, 그 입력 파일이 모두 저장되었고(열린 문서 가운데 저장 안 됨이 없음), DUT 프로필이 있을 때만 `Ready`다. 다이제스트는 `hbs_files`의 실행 입력 다이제스트 함수(R-10)가 분석이 읽은 바이트로 짓는다. 그 밖에는 이유가 든 `Unavailable`이다. 한 번 놓은 값은 그 분석의 키에 묶인다(G-11).
  4. **기록 폴더**(OD-V-12 (a)). `out`은 연 폴더의 프로젝트 파일 폴더 `P`(`hbs_files::find_project`)의 `.hbstudio\runs`이고, 프로젝트 파일이 없으면 연 폴더 뿌리의 `.hbstudio\runs`다. 그 규칙은 `hbs_files`의 함수 하나다(R-3). 폴더를 만드는 것은 엔진이다(기록 저장소, `hbs_run_store.md` 3절). 앱은 git에서 빼는 줄을 쓰지 않는다(설계 7장: 프로젝트를 만들 때의 일. 3단계의 한계로 적는다).
  5. **닿는 팩 그룹 파일.** 계획 입력의 팩 그룹 파일은 테스트가 닿는 것만이고, 그 고르기는 명령줄과 같은 N 함수(R-4)다. 2단계의 한계(27.40의 1, "계획 입력의 팩 그룹 파일")가 닫힌다. 그래서 한 테스트의 계획 글이 앱과 명령줄에서 같다.
  6. **S3-CX의 채택**(OD-V-31 (a)). 문서 저장은 `hbs_files`의 저장 함수 하나로, 문서 곁의 import 매핑은 `hbs_files`의 매핑 함수 하나로, 입력 크기의 한도는 한 표로 한다. 2단계의 동작과 시험의 기대값은 바뀌지 않는다(바뀌어야 하면 발견이다). `hbstudio.toml`을 읽는 한도도 그 표의 것이다([CG 27.5], 27.38의 묻는 것 3).
  7. **시험 수단.** 레지스트리 빌드를 붙잡았다 놓는 문(`fixtures` 뒤)이 있어서 시험이 레지스트리 세대가 바뀌는 순간과 완성 요청의 차례를 정할 수 있다. 제품 코드는 그것을 부르지 않는다(fixture 경로 규칙).
- **골격의 "이 단계에 없음".** `RunInputsReason`과 별도로 `AnalysisError::NotInThisStage`(1.2와 같은 갈래)와 `run_inputs`의 본문, 시험 수단의 본문. S3-GW2가 없앤다(이 크레이트의 마지막 꾸러미).
- **손으로 쓴 기준과 fixture.** 실행 입력 다이제스트의 기대값은 `hbs_cli`의 `runs.txt`처럼 해시한 글을 손으로 쓴 것(R-10 계약의 기준)을 읽는다. G가 새로 쓰지 않는다. 신뢰 기록의 바이트는 R-7 계약(PC 단위 저장)의 손 fixture를 읽는다.
- **기존 줄의 모양 바뀜.** `Registries::new`의 인자가 늘면 그것을 부르는 자리(`crates\hbstudio\src\assembly*.rs`, `crates\hbs_view_source\tests\support\scenario`의 `ScenarioHarness`, `crates\hbs_workspace\tests\**`)를 행이 고친다(0걸음이 찾는다).
- **관례에 더할 것.** 없음.

### 1.7 계약 [조립3]과 [조립4]: 조립 3부와 4부 (`hbstudio`, 계약 49를 넓힌다), 원문 뷰와 설정 창의 넓힘

- **설명 문서.** `docs\interfaces\hbstudio.md`의 새 절 "3부", "4부". `hbs_view_source.md`(계약 28의 뷰 몫)와 `hbs_view_settings.md`(계약 49)의 새 절.
- **덮는 것.** [inv 5] "3단계 G 계약"의 첫째, 둘째, 넷째, 다섯째, 여섯째, [CG 29.2], [CG 29.4], [CG 31.4], [CG 34.1], [CG 34.3], EDT-8, EDT-10, ACC-3.10, PF-5, OD-V-3, OD-V-7, OD-V-32. 16장 3.9 #14.
- **3부의 표면과 동작**(행 b2).
  1. `.hbt` 문서 탭은 하위 보기 셋(`원문`, `단계`, `다이어그램`)을 단다. TOML 문서 탭은 `원문` 하나다([ours]). 팔레트 명령 `보기: 원문`, `보기: 단계`, `보기: 다이어그램`이 활성 탭의 하위 보기를 바꾼다. 하위 보기가 없는 탭이면 `쓸 수 없음(이유)`다.
  2. 패널 `명령`(오른쪽)과 `문제`(아래)를 등록한다. 명령 `문제: 문제 보기`(`Ctrl-Shift-M`, `PROBLEMS_SHOW`)가 `activate_panel`로 문제 패널을 보이고 포커스를 준다.
  3. 명령 `작업공간: DUT 프로필 고르기`는 셸의 찾기(48.4)를 프로젝트의 DUT 프로필 파일(`FileKind`가 DUT 프로필인 항목)로 띄우고, 고르면 `WorkspaceContext::set(Some(그 파일), 지금 벤치, Some(Target::Simulation))`이다(OD-V-7). 폴더가 없으면 `쓸 수 없음(이유)`다.
  4. **[CG 34.1].** `편집기: 완성 보이기`를 편집기 밖에 포커스가 있을 때 돌리면 활성 문서의 원문 보기에 포커스를 먼저 주고 완성을 묻는다(`hbstudio.md` 49.21을 바꾼다. Zed의 팔레트가 포커스를 편집기로 돌려주는 동작). 활성 문서 탭이 원문이 아닌 하위 보기에 있으면 원문 하위 보기로 바꾼 뒤다([ours]).
  5. **시험 수단.** 조립 수준에서 `FixRefused`를 만드는 수단([CG 31.4])이 `fixtures` 뒤에 있다(분석 서비스의 손 분석 길, 2단계 S2-G9의 전례). 제품 코드는 부르지 않는다.
  6. **원문 뷰의 넓힘.** 남의 태그가 든 `SelectionChanged`가 오면 그 줄을 보이게 하고 캐럿을 그 줄의 처음에 두되 포커스를 가져가지 않는다(OD-V-21 (a)). 자기 태그의 선택은 1·2단계 그대로 무시한다. 편집 중인 조합은 깨지 않는다(조합 중이면 옮기지 않는다, [ours]).
  7. **설정 창의 넓힘.** `SettingsFrame`이 그린 글꼴 크기(`UiMetrics`)를 기록한다(테마를 실은 S2-RF-G와 같다). 조립의 시험이 설정 쓰기 → 두 창의 기록이 그 크기를 그린 것을 본다([CG 34.3]).
- **4부의 표면과 동작**(행 d2).
  1. `AppInputs`가 엔진 자리를 받는다(`with_engine(EnginePlace)`, 실제 `main`은 `AppPlaces`의 엔진 자리, R-3). 없으면 실행 명령은 `쓸 수 없음(엔진 자리를 모름)`이다([ours]).
  2. 패널 `실행`과 `결과`(아래)를 등록한다. 명령 `실행: 실행 시작`(`F4`, `RUN_START`)은 실행 설정 화면을 `open_dialog`로 띄우고, 그 화면의 `Close`에 `close_dialog`다. `실행: 정지`(`Shift-F5`, `RUN_STOP`), `실행: 마지막 실행 다시`(`Ctrl-Shift-F5`, `RUN_RERUN`)는 실행 패널의 메서드를 부른다. 시작하면 `activate_panel`로 실행 패널을 보인다(포커스는 옮기지 않는다, [ours]).
  3. 폴더를 열면 결과 패널의 이력을 그 폴더의 기록 자리로 읽는다(사람이 연 폴더에 한 번. 폴링하지 않는다. 실행이 끝나면 다시 읽는다).
  4. **PF-5.** 시작은 엔진을 띄우지 않는다. 첫 실행 전에는 어떤 프로세스도 없다. 2단계에는 `layers.json`의 띄우기 금지가 이것을 지켰지만 3단계의 조립은 `hbs_rpc`에 닿으므로 시험이 지킨다.
  5. **실행 중에 창을 닫으면**(OD-V-32 (a)). 저장 안 된 탭의 확인(48.6)은 그대로다. 닫으면 세션이 제어 통로를 닫고(EOF) 앱은 엔진을 기다리지 않고 끝난다. 엔진은 제어 쪽 EOF로 중단, 안전 순서, 기록 꼬리, 종료를 한다(설계 7장, UC-3.9의 1). 다음 시작의 이력에 그 기록이 `중단`으로 보인다.
- **골격의 "이 단계에 없음".** 새 명령의 본문은 `쓸 수 없음`이 아니라 진짜 등록이 S3-G5a, S3-G5b의 몫이다. 조립의 새 접근자는 `Option`을 돌려주고 골격에서 `None`이다. 표지가 필요한 자리(새 시작 오류 갈래 같은 것)는 `StartError::NotInThisStage`이고 S3-G5b가 없앤다(이 크레이트의 마지막 꾸러미). 원문 뷰와 설정 창의 넓힘은 표지 없이 문서와 기록 필드만 더하고(필드는 골격에서 `None`) S3-G5a가 채운다.
- **손으로 쓴 기준과 fixture.** `crates\hbstudio\src\fixtures\`: 3단계 명령의 id와 제목 표(`expected_commands_stage3()`, 사본·근거 시험), 패널 id 넷([출발점] `hbstudio.panel.command`, `hbstudio.panel.problems`, `hbstudio.panel.run`, `hbstudio.panel.results`), 단계 시나리오의 손 기대값(ACC-3.10): 설계 14장의 `tests\boot.hbt`를 `duts\ecu_a.dut.toml`로 돌린 두 테스트 `Boot banner and current`, `Marker in RAM`이 `통과`이고 라벨이 `시뮬레이션 실행`, 원천이 `시뮬레이션`인 것과, 시나리오가 칠 편집의 바이트와 그 뒤 줄 잇기의 기대(같음, 옮겨짐). 기대는 설계 14장과 2단계 끝 실행 기록(`S2-END\inventory.md` 6절의 종료 0)에서 손으로 옮긴다. 실제 기록을 기대값으로 쓰지 않는다(TS-5).
- **기존 줄의 모양 바뀜.** 4: `hbstudio.md` 49.21의 동작이 바뀐다. 그것을 단언하는 2단계 시험(`crates\hbstudio\tests\scenario\`의 완성 명령 시험, 0걸음이 찾는다)은 S3-G5a의 범위에 이름으로 든다(S2-G11의 이름 붙은 예외와 같다).
- **관례에 더할 것.** G-9 그대로: 하위 보기 전환, DUT 고르기, 실행의 흐름의 규칙은 셸, 작업공간, 실행 뷰에 있고 조립은 잇기만 한다.

## 2. 새 크레이트와 정책·매니페스트 변경

### 2.1 새 크레이트

| 크레이트 | 계층(`layers.json`) | 일반 의존(제안) | dev 의존(제안) | 들이는 행 |
|---|---|---|---|---|
| `hbs_view_steps` | ui(`@views`에 있음) | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_plan` | `gpui` test-support, `hbs_workspace`·`hbs_ui` `fixtures`, `hbs_testkit` | S3-CGa 행 a1 |
| `hbs_view_command` | ui | 위 + `hbs_catalog`, `hbs_bench` | 위 | S3-CGa 행 a1 |
| `hbs_view_problems` | ui | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_schema`, `hbs_text` | 위 | S3-CGb 행 b1 |
| `hbs_view_diagram` | ui | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_plan`, `hbs_schema`, `hbs_text` | 위 | S3-CGb 행 b1 |
| `hbs_station` | model(`@model`에 있음. deps `@pure_data`, `hbs_wire`, `hbs_engine_client`) | `gpui`, `hbs_engine_client`, `hbs_schema`, `futures` | `gpui` test-support, `hbs_testkit` | S3-CGc 행 c1 |
| `hbs_runs` | model(deps에 `hbs_run_store`도) | `gpui`, `hbs_engine_client`, `hbs_run_store`, `hbs_record`, `hbs_wire`, `hbs_schema`, `hbs_text`, `futures` | 위, `hbs_record` `fixtures` | S3-CGc 행 c1 |
| `hbs_view_run` | ui | `gpui`, `hbs_ui`, `hbs_station`, `hbs_runs`, `hbs_workspace`, `hbs_schema`, `hbs_text` | 위, `hbs_runs` `fixtures` | S3-CGc 행 c2 |
| `hbs_view_results` | ui | `gpui`, `hbs_ui`, `hbs_runs`, `hbs_workspace`, `hbs_record`, `hbs_schema`, `hbs_text` | 위 | S3-CGc 행 c2 |

- 여덟 모두 `layers.json`의 `crates`와 `sets`에 이미 있다. 계층과 deps 목록을 고칠 일이 없다(OD-V-30을 (a)로 정하면 `hbs_workspace`의 deps만 바뀐다, 2.2절).
- 크레이트마다 통합 시험 대상 하나(`tests\<크레이트>.rs`), `[features] fixtures`, `[lints] workspace = true`. 어느 것도 순수 크레이트나 띄우는 크레이트가 아니므로 `clippy.toml` 사본이 없다(`tools\README.md` "Adding a crate"의 3).
- `futures`는 모델 계층의 일반 의존으로 허용되어 있다(`dependencies.md` 1장의 `futures` 행: "IO·모델 계층. UI 크레이트는 시험과 예제의 dev 의존으로"). 새 외부 크레이트는 없다.
- 디스크: G 차선에 크레이트 여덟이 더해진다(16장 3.10의 위험). gpui worktree 둘과 단계 병합마다의 clean은 주도 세션의 일이다.

### 2.2 `tools\policy\layers.json`

| 바꿈 | 왜 | 행 |
|---|---|---|
| `testBins.map`에 `"hbs_station": ["hbs_testkit"]`, `"hbs_runs": ["hbs_testkit"]` | 엔진 역할의 재생 상대 `hbs-peer.exe`(G-21) | S3-CGc 행 c1 |
| `testBins.map`에 `"hbstudio": ["hbs_cli", "hbs_simhost", "hbs_testkit"]` | ACC-3.10의 실제 `hbs.exe`와 `hbs-sim.exe`(S3-G5b) | S3-CGc 행 c1(시험이 그 행에 생기지 않아도 맵은 그때 들인다. 4부의 시험이 그것을 쓴다) |
| (OD-V-30 (a)일 때) `crates.hbs_workspace.deps`에 `hbs_machine_store` | 신뢰 기록을 읽는다 | S3-CGd 행 d1 |
| 그 밖에 없음 | `sets.views`와 `sets.model`에 여덟이 있다. `reach` 규칙은 그대로다: 두 모델은 `hbs_engine_client`로만 `hbs_engine`에 닿는다(`hbs_engine_client`의 deps에 `hbs_engine`이 없다) | - |

### 2.3 Cargo

| 파일 | 바꿈 | 행 |
|---|---|---|
| 뿌리 `Cargo.toml` | `members`와 `[workspace.dependencies]`(path 항목)에 크레이트 여덟. 행마다 그 행이 들이는 것 | a1, b1, c1, c2 |
| `Cargo.lock` | 새 패키지와 새 간선. 1단계 방식: `--locked` 없이 `cargo metadata`, `update` 없음. 이름 댄 간선 밖이 바뀌면 멈추고 보고 | a1, b1, c1, c2, d1, d2 |
| 새 크레이트의 `Cargo.toml` 여덟 | 2.1절의 의존. 뒤의 물결이 쓸 간선을 모두 이 행에서 적는다(뒤 행과 물결이 매니페스트를 고치지 않게) | 들이는 행 |
| `crates\hbstudio\Cargo.toml` | 3부의 간선(`hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`)은 a1과 b1이, 4부의 간선(`hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`)은 d2가 더한다 | a1, b1, d2 |
| `crates\hbs_workspace\Cargo.toml` | (OD-V-30 (a)일 때) `hbs_machine_store`. 4부의 투영은 이미 있는 `hbs_plan` 간선을 쓴다 | d1 |

### 2.4 전송 필드 이름

- `tools\policy\wire-fields.txt`, `wire-keys.txt`: 바꿈 없음. 어느 G 크레이트도 전송 필드 이름을 쓰지 않는다. 모델은 `hbs_engine_client`와 `hbs_wire`의 타입 있는 값만 쓰고, 기록은 `hbs_run_store`와 `hbs_wire`로 읽는다(설계 11장 규칙 5). 엔진 역할의 대화록은 N 소유의 원문 줄이다(R-1).
- 이름 훑기(`names.json`): 새 뷰의 글은 고정 어휘와 [ours] 글뿐이고 옛 이름을 쓰지 않는다.

### 2.5 의존성 대장과 자산

- 새 외부 크레이트 없음. 대장의 "새 사용자" 줄: `gpui`(크레이트 여덟), `futures`(일반 의존: `hbs_station`, `hbs_runs`). 주도 세션이 적는다.
- 아이콘: 키트의 스물에서 고른다(OD-V-24 (a)). 새 SVG가 필요하면 그 행이 보고한다(Lucide, ISC, `quality-rules.md` LC-4).

### 2.6 확인할 것 (계약 행이 탐침으로 답한다)

| # | 무엇 | 답하는 행 | 서지 않으면 |
|---|---|---|---|
| V-1 | 창 없는 gpui 시험에서 실제 자식 프로세스(엔진 역할의 `hbs-peer.exe`)의 사건을 기다리는 길: `allow_parking`을 켜고 사건 조건을 기다린다. 한도 있는 감독기 아래에서 돌고 프로세스를 남기지 않는다. `hbs_rpc`의 읽기 스레드가 낸 사건이 배경 실행기의 일을 깨운다 | S3-CGc 행 c1 | OD-V-33 |
| V-2 | 다른 패키지의 실행 파일(`hbs.exe`, `hbs-sim.exe`, `hbs-peer.exe`)을 G 크레이트의 시험이 찾는 길: `testBins`가 지은 같은 target 폴더를 시험 실행 파일의 자리에서 찾는다(환경 변수를 읽지 않는다). 스크래치 설치 배치(`hbs.exe`, `hbs-sim.exe`, `packs\`)를 짓는다 | S3-CGc 행 c1 | 주도 세션이 `testBins`의 길을 다시 정한다 |
| V-3 | 셸의 여섯째 층: 등록한 쪽의 보기가 키트 `overlay_layer`의 상자에 서고, 포커스가 그 안에 있어도 뿌리 수준 키 묶음이 닿는다 | S3-CGa 행 a0 | OD-V-2 (b) |
| V-4 | 문서 탭 하나의 하위 보기 셋: 보이지 않는 하위 보기가 상태를 지키고, 바꿀 때 포커스가 옮겨지고, `frame()`이 그린 하나를 적는다 | S3-CGa 행 a0 | OD-V-3 (b) |
| V-5 | `hbs_view_diagram`이 gpui의 `canvas`를 쓰는 것이 gate의 `layers`, `api`, clippy를 지난다 | S3-CGb 행 b1 | 주도 세션이 정한다(등록부 4.3이 허용한 자리다) |
| V-6 | `Shift-F5`와 `Ctrl-Shift-F5`가 예약 `f5`와 부딪치지 않게 고정 키 시험의 읽기를 바꾼 뒤(1.1의 2), 1·2단계의 키 시험이 그대로 선다 | S3-CGa 행 a0 | OD-V-4 (b) |

## 3. 계약 꾸러미의 행 나눔

### 3.1 행

설계 16장 3.4의 S3-CGa~c를 받아들이고 S3-CGd를 더한다. 2단계 G 차선처럼 뒤의 행은 앞 부분을 구현한 물결 뒤에 표면을 더한다(G-14). 어느 G 꾸러미도 ADR 0026 결정 1의 목록에 없으므로 별도 검토가 없다(핵심 gate와 주도 세션의 인수 점검, 단계 전체 검토 S3-R). G-22가 벤치 길이 없음을 보이고, 단계 전체 검토가 그것을 본다.

| 꾸러미·행 | 계약 | 범위(고칠 수 있는 경로) | 수용 | 별도 검토 | 앞에 있어야 하는 것 |
|---|---|---|---|---|---|
| S3-CGa 행 a0 | [셸3] | `crates/hbs_shell/src/**`, `crates/hbs_shell/tests/**`, `docs/interfaces/hbs_shell.md`, 1.1의 "기존 줄"에 든 `crates/hbstudio/src/assembly_tabs.rs`와 짜 맞춤 자리 | 골격이 컴파일된다. 고정 키 표가 진짜이고 사본·근거 시험이 돈다. 새 메서드는 `NotInThisStage`. 탐침 V-3, V-4, V-6. 문서가 보장, 가정하면 안 되는 것, 사례 목록을 적는다. 전체 gate | 아니오 | S3-Z1 병합. 주도 세션의 답: OD-V-2~6, 23 |
| S3-CGa 행 a1 | [단계], 27 4부 | 새 크레이트 둘의 폴더, `crates/hbs_workspace/src/**`(표면, 1.2의 "기존 줄"), `crates/hbs_view_source/src/outline.rs`·`src/view.rs`와 `crates/hbs_view_source/tests/**`·`crates/hbstudio/tests/**`의 짜 맞춤 자리(0걸음이 이름으로 적는다), `docs/interfaces/hbs_view_steps.md`, `hbs_view_command.md`, `hbs_workspace.md`. `protected`: 뿌리 `Cargo.toml`, `Cargo.lock`, 새 `Cargo.toml` 둘, `crates/hbstudio/Cargo.toml` | 크레이트 둘이 작업공간에 든다. 골격, `projection.rs` fixture와 그 시험, 시험 틀(`tests\support\`), 문서. 전체 gate | 아니오 | a0. R-4의 골격(`hbs_plan`의 투영과 폼)이 main에. 주도 세션의 답: OD-V-14~19, 21. 잠금 차례(3.2절) |
| S3-CGb 행 b1 | [문제] | 새 크레이트 둘의 폴더, 그 문서 둘. `protected`: 뿌리 `Cargo.toml`, `Cargo.lock`, 새 `Cargo.toml` 둘, `crates/hbstudio/Cargo.toml` | 크레이트 둘이 든다. 골격, 시험 틀, 문서, 탐침 V-5. 전체 gate | 아니오 | S3-CGa. 주도 세션의 답: OD-V-20, 34. 잠금 차례 |
| S3-CGb 행 b2 | [조립3], 28·49 넓힘 | `crates/hbstudio/src/**`(표면, fixture), `crates/hbs_view_source/src/**`(표면과 문서만), `crates/hbs_view_settings/src/**`(기록 필드), 세 문서 | 3부의 표면, 명령 표 fixture와 사본·근거 시험, 시험 수단의 자리. 매니페스트와 lock을 고치지 않는다. 전체 gate | 아니오 | b1. 세 크레이트에 도는 물결이 없다(G-14). 주도 세션의 답: OD-V-3, 7, 27 |
| S3-CGc 행 c1 | 36 | `crates/hbs_station/**`, `crates/hbs_runs/**`, 그 문서 둘. `protected`: 뿌리 `Cargo.toml`, `Cargo.lock`, 새 `Cargo.toml` 둘, `tools/policy/layers.json`(`testBins`) | 크레이트 둘이 든다. 골격, `hbs_runs` fixture(스냅샷, 결과)와 그 시험, 손 fixture 기록(미완, 첨부 불일치), 재생 상대로 도는 시험 틀, 탐침 V-1, V-2. 전체 gate | 아니오 | S3-C2 병합(`hbs_engine_client` 크레이트, 묶음 C, 기준 제어 대화록). R-6의 골격(`list_runs`, `read_input`, OD-V-28 (a)면 `FileResult` 넓힘). 주도 세션의 답: OD-V-8~13, 22, 24, 28. 잠금 차례 |
| S3-CGc 행 c2 | [실행] | 새 크레이트 둘의 폴더, 그 문서 둘. `protected`: 뿌리 `Cargo.toml`, `Cargo.lock`, 새 `Cargo.toml` 둘 | 크레이트 둘이 든다. 골격, 시험 틀, 문서. 전체 gate | 아니오 | c1. R-5의 골격(`hbs_text` 줄 비교). 주도 세션의 답: OD-V-29 |
| S3-CGd 행 d1 | [넘김], 27 5부 | `crates/hbs_workspace/src/**`(표면), 1.6의 "기존 줄"의 자리, `docs/interfaces/hbs_workspace.md`. `protected`: `crates/hbs_workspace/Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json`(OD-V-30 (a)일 때) | 5부의 표면, 시험 수단의 자리. 전체 gate | 아니오 | S3-GW1 병합(G-14). S3-C1 병합(`hbs_machine_store` 크레이트, PC 단위 저장 계약: R-3, R-7). S3-CX의 N 몫 병합(R-9). R-8, R-10의 골격. 주도 세션의 답: OD-V-12, 13, 30, 31. 잠금 차례 |
| S3-CGd 행 d2 | [조립4], 49 넓힘 | `crates/hbstudio/src/**`(표면, 시나리오 fixture), `docs/interfaces/hbstudio.md`. `protected`: `crates/hbstudio/Cargo.toml`, `Cargo.lock` | 4부의 표면, 4부의 간선, 단계 시나리오의 손 기대값과 그 시험. 전체 gate | 아니오 | d1, c2, S3-G5a 병합(G-14). 주도 세션의 답: OD-V-32 |

- 행 하나하나가 앞 행이 병합된 main에서 시작한다. 한 꾸러미의 행은 한 작성자가 차례로 쓴다(2단계 S2-CGa의 행 0~2와 같다).
- 모든 행의 공통 수용: 골격이 컴파일된다. 진짜 함수와 fixture마다 시험이 있다. 표는 사본·근거 시험을 지난다. 2.6절의 탐침에 답한다. 문서가 보장, 가정하면 안 되는 것, 호출자의 의무, 사례 목록, 근거를 적는다. 뒤의 범위가 매니페스트, lock, 정책, fixture, 시험 틀, 문서를 고칠 일이 없다. 전체 gate가 지난다.
- 16장 3.4의 S3-CGc("계약 36, 실행 패널·결과 계약, 셸 고정 키의 계약 변경, 3단계 G 계약")를 나눈 까닭: 셸의 키와 층은 단계 카드보다 먼저 쓰이고(하위 보기), 3단계 G 넘김은 N의 PC 단위 저장과 S3-CX를 기다린다. 한 꾸러미에 두면 S3-CGc가 N 계약 셋(S3-C1, S3-C2, S3-CX)을 모두 기다린다.

### 3.2 잠금 차례 (두 차선을 통틀어)

뿌리 매니페스트나 lock을 고치는 꾸러미는 두 차선을 통틀어 한 번에 하나다(`lead.md` 4절). G에서 그런 행은 a1, b1, c1, c2, d1, d2다. 제안하는 차례(N 행의 이름은 16장 3.4):

1. S3-C1(N: `hbs_machine_store`, `hbs_link`, `hbs_transport`)
2. R-4의 `hbs_plan` 넓힘 행(N. 크레이트를 들이지 않으면 잠금이 필요 없다. 6.1절)
3. S3-CGa(a0, a1)
4. S3-C2(N: `hbs_engine_client`)
5. S3-CGb(b1, b2)
6. S3-C3(N: `hbs_adapter`, `hbs_driver_std`)
7. S3-CGc(c1, c2)
8. S3-C4(N: `hbs_debug`)
9. S3-CGd(d1, d2) — d2는 S3-G5a 뒤다

- 어긋나면 주도 세션이 다시 줄 세운다. 병합된 행은 다시 쓰지 않고, lock 충돌은 손으로 합치지 않고 그 행을 새 main에서 다시 자른다(`lead.md` 10절).
- 2와 3의 차례는 R-4를 N이 받을 때다. 받지 않으면(6.1절 R-4의 대안) S3-CGa 행 a1이 `hbs_plan`의 골격도 쓴다.

### 3.3 G worktree 둘의 차례

| 걸음 | `g1` | `g2` | 앞에 있어야 하는 것 |
|---|---|---|---|
| 1 | S3-CGa(a0, a1) | - | S3-Z1, R-4 골격, 답 |
| 2 | S3-GS | S3-G1 | S3-CGa |
| 3 | S3-CGb 행 b1 | (S3-G1) | S3-CGa, 잠금 |
| 4 | S3-G2 | S3-GW1 | b1. S3-GW1은 R-4의 N 구현 |
| 5 | S3-CGb 행 b2 | - | b1, 세 크레이트에 물결 없음 |
| 6 | S3-G5a | S3-CGc(c1, c2) | S3-G5a: S3-GS, S3-G1, S3-G2, S3-GW1, b2. S3-CGc: S3-C2, R-5·R-6 골격, 잠금 |
| 7 | S3-G3 | S3-G4 | S3-CGc. S3-G3은 S3-N4(엔진 클라이언트의 본문)도 |
| 8 | S3-CGd(d1, d2) | - | S3-C1, S3-CX(N), R-8·R-10 골격, S3-GW1, S3-G5a, c2, 잠금 |
| 9 | S3-GW2 | - | d1. S3-N3(`hbs_machine_store` 본문), S3-CX와 R-10의 본문 |
| 10 | S3-G5b | - | S3-G3, S3-G4, S3-GW2, d2. S3-N4, S3-N4w, engine 모드의 시뮬레이션 실행(R-11) |

- N 계약이 늦어도 걸음 1~5는 돈다(S3-CGa는 R-4 골격만 기다린다).
- 마지막 G 병합 뒤 3단계에 고친 G 크레이트 열셋(새것 여덟과 넓히는 `hbs_shell`, `hbs_workspace`, `hbs_view_source`, `hbs_view_settings`, `hbstudio`. `hbs_ui`는 OD-V-25 (a)면 바뀌지 않는다)에 표지가 없다. 주도 세션이 두 차선의 마지막 병합 뒤 `-Mode full -StageEnd`를 돌린다.

## 4. 물결 꾸러미가 받는 것

공통(2단계와 같다): `base`는 그 계약이 든 main 커밋이다. `protected` 항목이 없다. `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/<크레이트>.rs`, `docs/**`는 범위 밖이다. 별도 검토는 없다(핵심 gate와 인수 점검). 수용 기준은 크레이트 밖에서 관찰되는 문장이고 자동 시험으로 닫힌다. 아래는 초안이다. 지시서가 처방하지 않도록 계약의 공개 표면만 인용한다.

### 4.1 S3-GS: `hbs_shell` 3단계 (물결 1)

- 범위: `crates/hbs_shell/src/*.rs`, `crates/hbs_shell/tests/subviews/**`, `tests/dialog/**`, `tests/keys3/**`, `tests/panels/**`. 더 돌릴 크레이트: `hbstudio`.
- 수용 초안:
  1. 고정 키 `F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`마다 키 사건 시험이 있다: 등록한 쪽의 그 명령이 있고 쓸 수 있으면 한 번 돈다. 없거나 쓸 수 없거나 다른 층이 떠 있으면 아무 일도 없다. 수식 없는 `F5`, `F6`, `F9`, `F10`, `F11`은 여전히 아무 일도 없다.
  2. 하위 보기 셋을 단 문서 탭을 열면 첫 하위 보기가 그려지고(`frame()`), 전환 컨트롤의 단추를 포인터나 키보드로 고르면 그 하위 보기만 그려지고 포커스가 그리로 가고 그 뒤에 `SubviewChanged`가 온다. 보이지 않던 하위 보기로 돌아오면 그 보기의 상태(스크롤 같은 것)가 그대로다. 하위 보기가 없는 탭은 1·2단계의 시험이 그대로 지난다.
  3. `open_dialog`로 띄운 등록한 쪽의 보기 안에 포커스가 있어도 앱의 뿌리 수준 키 묶음이 돈다. 떠 있는 동안 탭 키, 영역 키, 메뉴 키는 아무 일도 없고 바깥 누르기는 아래에 닿지 않는다. 다른 층이 떠 있으면 `OverlayOpen`이다. `close_dialog` 뒤 포커스는 있던 곳으로 돌아간다.
  4. `activate_panel(id, true)`는 닫힌 영역을 열고 그 패널을 활성으로 하고 포커스를 준다. 모르는 id는 오류이고 아무것도 바뀌지 않는다.
  5. 모양의 글꼴 크기를 바꾸면 다음 `ShellFrame::metrics`가 그 크기다.
  6. 이 크레이트에 `NotInThisStage`가 없다.

### 4.2 S3-G1: `hbs_view_steps`와 `hbs_view_command` (물결 1)

- 범위: `crates/hbs_view_steps/src/*.rs`, `crates/hbs_view_steps/tests/steps/**`, `crates/hbs_view_command/src/*.rs`, `crates/hbs_view_command/tests/form/**`. 더 돌릴 크레이트: 없음(조립은 아직 이 둘을 쓰지 않는다).
- 수용 초안:
  1. **ACC-3.11 앞부분.** `hbs_view_command.md` 사례 목록의 폼 편집마다(값 바꾸기, 안 적은 선택 인자 넣기, 열거 낱말, 단위 있는 양, BOM과 CRLF 문서, 줄 끝 주석이 있는 줄): 진짜 `Documents`로 연 스크래치 파일에서 폼의 칸을 바꾸면 패치가 정확히 하나이고 그 범위가 그 인자 토큰의 범위(넣기는 줄 끝 주석 앞의 자리)이며, 저장한 파일의 바이트가 손으로 쓴 기대와 같고, 되돌리기 한 번이 원래 바이트로 돌린다.
  2. 값을 넣기 전에 써 넣을 글이 `CommandFrame`의 미리보기에 있다.
  3. 단위 없는 양, 차원이 다른 단위, 열거에 없는 낱말은 칸에 이유와 함께 남고 파일 바이트가 바뀌지 않는다. 한계를 넘는 값은 쓰이고, 손으로 지은 분석의 진단이 그 칸에 보인다.
  4. 안 적은 선택 인자는 `설정 안 함`, 팩이 적지 않은 도움말은 `제공 안 됨`, 벤더 동작은 `벤더 고유`다. 풀리지 않은 명령은 카드와 폼에 원문 토큰과 `풀리지 않음`으로 보인다.
  5. 카드 수와 순서, 동작의 차례, 창의 레인(시작 표식, 실제 구간, 길이 칩), 반복 행의 반복 값과 회차가 손으로 지은 투영의 값과 같다. 길이를 모르는 동작은 0으로 그리지 않는다. 지은 행 수는 보이는 행에 비례한다.
  6. 카드를 위아래로 옮기면 바이트가 사례의 기대와 같고, 소속이 바뀐 줄이 `reparented`로, 머리 공백만 바뀐 줄이 `들여쓰기만 바뀜`으로 보인다.
  7. 분석이 `Stale`이면 `낡음`, 첫 분석 전이면 `찾는 중`이고, 그 동안 폼 편집은 아무것도 쓰지 않고 알린다.
  8. 카드를 고르면 제 태그로 공유 선택이 바뀌고, 남의 선택이 오면 그 줄의 카드가 강조된다(`highlighted`).
  9. 칸에서 한글을 조합하는 동안 문서 바이트가 바뀌지 않고, 확정한 뒤 받을 때 바뀐다.
  10. 두 크레이트에 `NotInThisStage`가 없다.
- 단언하지 않는 것(G-16): 실제 `Analysis`가 투영을 낸다는 것(S3-GW1의 몫. 이 꾸러미는 손으로 지은 분석과 폼 답으로 시험한다).

### 4.3 S3-GW1: `hbs_workspace` 4부, 투영과 폼 묻기 (물결 2)

- 범위: `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/projection/**`. 더 돌릴 크레이트: `hbs_view_source`, `hbs_view_steps`, `hbs_view_command`, `hbstudio`.
- 앞에 있어야 하는 것: S3-CGa, R-4의 N 구현.
- 수용 초안:
  1. 예제 프로젝트의 `tests\boot.hbt`를 분석하면 발행한 분석의 투영이 같은 입력에 대한 `hbs_plan`의 투영 함수의 값과 같다(한 규칙. R-4 계약의 사례 표).
  2. `form(id, base, line)`의 답이 같은 입력에 대한 `hbs_plan`의 폼 함수의 값과 같고, 요청한 판·레지스트리 세대·문맥 세대를 지닌다. 지금 것이 아닌 답은 발행되지 않는다.
  3. DUT 프로필을 바꾸면 투영과 폼 답이 `Stale`이 되고 새 분석 뒤 현재가 된다.
  4. 2단계 작업공간 시험이 그대로 지난다. 이 부분에 `NotInThisStage`가 남지 않는다(5부의 표지는 행 d1이 더한다).

### 4.4 S3-G2: `hbs_view_problems`와 `hbs_view_diagram` (물결 2)

- 범위: `crates/hbs_view_problems/src/*.rs`, `crates/hbs_view_problems/tests/problems/**`, `crates/hbs_view_diagram/src/*.rs`, `crates/hbs_view_diagram/tests/diagram/**`. 더 돌릴 크레이트: 없음.
- 수용 초안:
  1. **ACC-3.11 뒷부분.** 진짜 작업공간 서비스로 예제 프로젝트를 열고 두 문서를 열면 문제 패널이 파일별 행(심각도의 낱말과 아이콘, 층, 종류의 철자, 메시지, 줄과 칸)을 보인다. `WorkspaceContext::set`으로 다른 DUT 프로필을 고르면 DUT 프로필과 벤치 층의 행과 수가 `낡음`이 되고 새 분석 뒤 현재가 된다. 돌지 않은 층은 `쓸 수 없음(이유)`이고 0이 아니다.
  2. 행에서 `enter`를 누르면 `NavigatorEvent::Requested`가 그 경로와 범위와 판으로 한 번 온다.
  3. 발견 10,000개에서 지은 행 수가 보이는 행에 비례한다.
  4. 다이어그램이 사례 목록의 계획마다 곧은 사슬, 접는 상자, [ux 6]의 타임라인 표지를 손으로 지은 투영의 값대로 기록하고, 계획 값마다 위치 낱말 `계획`과 시계 이름이 있다. `repeat 1000000`을 접어도 펴도 지은 행 수가 반복 횟수에 비례하지 않는다.
  5. 남의 선택이 그 줄의 상자를 강조하고 제 선택은 제 태그로 나간다.
  6. 두 크레이트에 `NotInThisStage`가 없다.

### 4.5 S3-G5a: `hbstudio` 조립 3부, 원문 뷰와 설정 창의 넓힘 (물결 2의 끝)

- 범위: `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/stage3/**`, 행 b2가 이름 댄 2단계 시험 하나, `crates/hbs_view_source/src/*.rs`, `crates/hbs_view_source/tests/highlight/**`, `crates/hbs_view_settings/src/*.rs`, `crates/hbs_view_settings/tests/fonts/**`.
- 앞에 있어야 하는 것: S3-GS, S3-G1, S3-G2, S3-GW1, 행 b2.
- 수용 초안:
  1. `.hbt` 문서를 열면 탭에 하위 보기 `원문`, `단계`, `다이어그램`이 있고, 팔레트 명령으로 바꾸면 셸의 기록이 그 하위 보기를 그렸다. TOML 문서는 `원문` 하나다.
  2. 원문에서 캐럿을 옮긴 줄이 단계 카드와 다이어그램에서 강조되고, 카드를 고르면 원문 하위 보기로 돌아왔을 때 캐럿이 그 줄에 있다. 원문이 그때 포커스를 가져가지 않았다.
  3. 인자 폼에서 고친 값이 원문의 같은 문서에 보이고, 저장한 파일의 바이트가 기대와 같다.
  4. `작업공간: DUT 프로필 고르기`로 `duts\ecu_a.dut.toml`을 고르면 원문 뷰의 진단 띠에서 DUT 프로필과 벤치 층이 `쓸 수 없음`에서 현재로 바뀐다([CG 29.4]: 레지스트리 층과 벤치 층을 이은 앱 수준 시나리오. 프로젝트 파일과 프로젝트 팩이 든 폴더로).
  5. 그 프로필로 `uses` 줄이 없는 역할을 완성으로 고르면 한 걸음에 두 줄이 들어가고 저장한 바이트가 기대와 같다([CG 29.2]).
  6. 조립 수준의 시험 수단으로 만든 `FixRefused`가 메시지 항목에 `Error` 수준으로 보인다([CG 31.4]).
  7. 포커스가 탐색에 있을 때 팔레트의 `편집기: 완성 보이기`를 돌리면 원문 보기에 포커스가 가고 완성 메뉴가 선다([CG 34.1]).
  8. 설정 창에서 UI 글꼴 크기를 바꾸면 주 창의 `ShellFrame::metrics`와 설정 창의 기록이 그 크기로 그렸다([CG 34.3]).
  9. `Ctrl-Shift-M`이 문제 패널을 보이고 포커스를 준다.
  10. `hbs_view_source`와 `hbs_view_settings`에 이 부분의 표지가 없다.
- 단언하지 않는 것(G-16): 명령과 패널의 목록이 이것뿐이다. 앱이 어떤 경우에도 프로세스를 띄우지 않는다(4부가 띄운다. 이 꾸러미는 시작할 때 띄우지 않는다는 것만 볼 수 있다).

### 4.6 S3-GW2: `hbs_workspace` 5부, 3단계 G 넘김 (물결 3)

- 범위: `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/trust/**`, `tests/run_inputs/**`, `tests/seam/**`, `tests/adopt/**`. 더 돌릴 크레이트: `hbs_view_source`, `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_view_run`, `hbs_view_results`, `hbstudio`.
- 앞에 있어야 하는 것: 행 d1, S3-N3, S3-CX(N)의 본문, R-8과 R-10의 본문.
- 수용 초안:
  1. 사용자 자리와 신뢰 기록(R-7의 손 fixture)이 있는 스크래치 PC 자리로 레지스트리를 지으면, 허용된 팩이 `Enabled`이고 레지스트리 내용 다이제스트가 같은 자리와 상태로 `hbs_files`가 지은 것과 같다. 신뢰 기록이 없거나 읽히지 않으면 짐작한 `Enabled`가 없다.
  2. 실행 입력: 세 층이 현재이고 입력이 모두 저장된 테스트 문서는 `Ready`이고 그 다이제스트가 R-10 계약의 기준과 같다. 저장 안 된 입력이 있으면 `Unsaved`와 그 파일들, DUT 프로필이 없으면 `NoDutProfile`, 낡으면 `Stale`이다.
  3. 기록 폴더 자리가 OD-V-12의 규칙이다(프로젝트 파일이 있을 때와 없을 때).
  4. 팩 그룹을 부르지 않는 테스트의 계획 입력에 팩 그룹 파일이 없고, 부르는 테스트에는 닿는 것만 있다([CG 32.2]).
  5. 저장, import 매핑, 입력 한도가 `hbs_files`의 함수를 쓴다. 2단계의 작업공간과 조립 시험이 기대값을 바꾸지 않고 지난다.
  6. 시험 수단으로 레지스트리 빌드를 붙잡은 채 완성을 부르고 놓으면, 앞 세대의 완성 목록이 지금 것으로 발행되지 않는다([CG 30.4]).
  7. 이 크레이트에 `NotInThisStage`가 없다.

### 4.7 S3-G3: `hbs_station`과 `hbs_runs` (물결 4)

- 범위: `crates/hbs_station/src/*.rs`, `crates/hbs_station/tests/session/**`, `crates/hbs_runs/src/*.rs`, `crates/hbs_runs/tests/runs/**`, `tests/results/**`. 더 돌릴 크레이트: `hbs_view_run`, `hbs_view_results`.
- 앞에 있어야 하는 것: 행 c1, S3-N4(엔진 클라이언트의 본문).
- 수용 초안(모두 한도 있는 감독기 아래, 엔진 역할은 기준 제어 대화록을 재생하는 `hbs-peer.exe`):
  1. 세션: `start_session`이 재생 상대를 띄우고 대화록의 첫 교환 뒤 `Ready`다. `end_session`이 제어 통로를 닫고 상대가 EOF를 보고 끝난다. 상대가 먼저 끝나면 `Ended(Exited)`이다. 엔진 파일이 없으면 `쓸 수 없음`의 이유가 그 경로를 든다. 어느 시험도 프로세스를 남기지 않는다.
  2. 실행: 대화록의 실행 하나에서 상태가 `Starting` → `Running`(프레임 테스트 → 그룹 → step이 대화록의 진행 사건 차례대로) → `Ended(Finished)`다.
  3. 정지: 실행 중에 `stop`을 부르면 곧 `StopRequested`이고, 대화록이 끝남을 말한 뒤에 `Ended(Stopped)`다. 둘 사이의 스냅샷이 다르다.
  4. 거절: 다이제스트가 다른 대화록에서 실행은 `Refused`로 끝나고 결과에 판정이 없다.
  5. 엔진이 실행 중에 끝나면 `EngineEnded`이고 판정을 지어내지 않는다.
  6. 결과: 1·2단계 손 기준 기록마다 `open_record`의 결과가 계약 fixture의 손으로 셈한 값과 같다. 꼬리 없는 기록은 미완이다. 첨부가 기록의 `attach` 줄과 맞지 않는 손 fixture에서 그 결함이 결과에 원문과 함께 있다. 같은 기록을 두 번 열면 같은 결과다.
  7. 파일 범위(OD-V-28 (a)): 파일 setup에 판정 줄이 있는 기록에서 그 줄들이 결과에 있다.
  8. 이력: 실행 폴더 셋(하나는 읽히지 않음)이 있는 스크래치 `out`에서 항목 셋이 이름의 차례로 있고 읽히지 않은 것은 이유를 든다.
  9. 시험은 sleep을 쓰지 않고, 심장박동은 시험 실행기의 가상 시계로 나아간다.
  10. 두 크레이트에 `NotInThisStage`가 없다.

### 4.8 S3-G4: `hbs_view_run`과 `hbs_view_results` (물결 4)

- 범위: `crates/hbs_view_run/src/*.rs`, `crates/hbs_view_run/tests/run/**`, `crates/hbs_view_results/src/*.rs`, `crates/hbs_view_results/tests/results/**`. 더 돌릴 크레이트: 없음.
- 앞에 있어야 하는 것: 행 c2. S3-G3과 나란히 돈다(계약 36의 fixture로 시험한다).
- 수용 초안:
  1. 실행 패널이 fixture 스냅샷마다 단계 라벨 `시뮬레이션 실행`, DUT 프로필, 상태, 프레임을 그리고, 쓸 수 없는 도구 막대 단추가 이유와 함께 꺼져 있다. 정지 요청과 끝남이 다르게 그려진다.
  2. 실행 설정 화면이 파일, 테스트, 태그, 커서 위치의 테스트를 보이고, 커서가 테스트 밖이면 그 고르기가 이유와 함께 꺼진다. 벤치는 이유와 함께 꺼져 있다. 저장 안 된 입력이 있으면 단추가 `저장하고 실행`이다. 그것을 누르면 그 문서들이 저장되고 실행 입력이 `Ready`가 된 뒤에만 실행이 요청된다(작업공간 fixture와 손 분석으로).
  3. 결과가 fixture의 결과마다 행의 단계 라벨, 판정의 아이콘과 낱말, 증거의 값·단위·출처·원천·구간과 시계·표본 수·가장 긴 간격, 끝 상태표를 그린다. 판정 없음, 판정 불가(이유), 건너뜀(이유)는 통과로 그려지지 않는다. 미완 기록에 그 라벨이 있다.
  4. 줄 잇기 사례마다(같은 줄, 위에 줄을 넣은 문서, 그 줄을 지운 문서) 링크가 `같음`, `옮겨짐`, `사라짐`이고 비교가 끝나기 전에는 `찾는 중`이다. `같음`과 `옮겨짐`에서 `enter`는 `NavTarget::Line`의 이동 요청을, `사라짐`은 알림을 낸다.
  5. 결과 10,000줄에서 지은 행 수가 보이는 행에 비례한다.
  6. `시뮬레이션 실행` 라벨을 그리는 자리마다 사본 시험이 있다.
  7. 두 크레이트에 `NotInThisStage`가 없다.

### 4.9 S3-G5b: `hbstudio` 조립 4부, 실제 프로세스를 거치는 단계 시나리오 (물결 4의 끝)

- 범위: `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/run/**`.
- 앞에 있어야 하는 것: S3-G3, S3-G4, S3-GW2, 행 d2. N: S3-N4, S3-N4w, engine 모드의 시뮬레이션 실행(R-11), `hbs_simhost`.
- 수용 초안(**ACC-3.10**, 한도 있는 감독기 아래, 스크래치 설치 배치의 실제 `hbs.exe`와 `hbs-sim.exe`, `packs\`는 제품 자리 fixture의 사본):
  1. 앱이 뜬 뒤 첫 실행 전까지 엔진이 없다(세션 `Idle`, PF-5).
  2. 예제 프로젝트의 사본을 열고 `tests\boot.hbt`를 연다. 원문에서 한 줄을 고쳐 텍스트 층 진단이 나타났다 사라지게 한다. DUT 프로필 `ecu_a`를 고른다. `F4`로 실행 설정 화면을 띄우고 파일을 골라 `저장하고 실행`을 누른다. 파일 바이트가 기대와 같고, 실행이 끝나면 결과에 두 테스트 `Boot banner and current`, `Marker in RAM`이 `통과`이고 라벨이 `시뮬레이션 실행`, 원천이 `시뮬레이션`이다.
  3. 결과 행 하나에서 `enter`를 누르면 원문 하위 보기의 캐럿이 그 줄에 있다. 그 줄 위에 줄을 하나 넣으면 링크가 `옮겨짐`이 되고 `enter`가 옮겨진 줄로 간다.
  4. `Ctrl-Shift-F5`가 같은 선택으로 다시 돌고 이력에 실행 둘이 있다.
  5. 저장 뒤 파일 바이트를 디스크에서 바꾸고 실행하면 엔진이 다이제스트가 다르다고 거절하고(HB-20) 결과에 판정이 없다.
  6. 실행 중에 창을 닫으면 엔진 프로세스가 끝나고 그 기록이 다음 시작의 이력에 `중단`으로 있다(OD-V-32 (a)).
  7. 시험이 끝나면 프로세스가 남지 않는다. sleep이 없다.
  8. `hbstudio`에 `NotInThisStage`가 없다.
- 단계 시나리오: 이 시험이 16장 3.9 #30의 후보다(주도 세션이 정한다).

### 4.10 G-16: 앞 꾸러미가 단언하지 않는 것

| 앞 → 뒤 | 앞 꾸러미의 시험이 단언하지 않는 것 |
|---|---|
| S3-GW1 → S3-GW2 | 실행 입력, 사용자 자리, 신뢰 상태, 기록 폴더(표면에 없다) |
| S3-G1, S3-G2 ∥ S3-GW1 | 실제 `Analysis`가 투영과 폼 답을 낸다. 뷰는 작업공간의 표지 갈래를 이름 짓지 않는다(모르는 이유는 FB-2의 꼴) |
| S3-G3 ∥ S3-G4 | 뷰는 `hbs_runs`의 표지 갈래를 이름 짓지 않고 fixture로만 시험한다 |
| S3-G5a → S3-G5b | 명령, 패널, 상태 항목의 목록이 그것뿐이다. 시작 뒤 언제까지나 프로세스가 없다 |
| 2단계 S2-G10 → S3-G5a | 완성 명령이 편집기 밖에서 아무것도 보이지 않는다(그 시험 하나가 이름 붙은 예외로 S3-G5a의 범위에 든다) |

### 4.11 소유자 화면 확인표 2차의 항목 자리

3단계 끝에 주도 세션이 낸다(ACC-3.14, `lead.md` 12절). 병합을 막지 않는다. 아래는 G 꾸러미의 보고가 채울 자리다. S3-D가 `ux.md` 12절에 "2차(3단계 끝)에 올리는 것" 목록으로 적고, 1차처럼 페이지로 낸다.

| 화면 | 항목(보고가 [출발점]으로 정한 값) | 채우는 보고 |
|---|---|---|
| 하위 보기 | 전환 컨트롤의 자리와 단추 모양, 바꿀 때 포커스, TOML 탭의 하위 보기 하나 | S3-GS, S3-G5a |
| 단계 카드 | 카드와 동작의 배치, 레인의 시작 표식·실제 구간·길이 칩, 모르는 길이의 그림, 반복 회차, `reparented`와 `들여쓰기만 바뀜`, 강조 | S3-G1 |
| 명령 패널 | 도움말과 폼의 배치, 칸의 종류, 범위와 그 출처, 미리보기, `설정 안 함`·`제공 안 됨`·`벤더 고유`, 받지 않은 입력의 칸, 실제 한글 입력기로 칸에 조합하기 | S3-G1 |
| 문제 패널 | 파일 묶음과 행, 층의 수와 `낡음`·`쓸 수 없음`, 범위의 머리 글(`열린 문서`), `Ctrl-Shift-M` | S3-G2, S3-G5a |
| 다이어그램 | 선 굵기, 색, 간격, 글자 배치([ux 6]의 [출발점]), 접는 상자, 위치 낱말과 시계 이름 | S3-G2 |
| 실행 패널 | 도구 막대의 단추와 차례, 프레임, 정지 요청과 끝남, 꺼진 단추의 이유 | S3-G4 |
| 실행 설정 화면 | 고르기의 배치, DUT 프로필 고르기, 꺼진 벤치, `저장하고 실행`, 일하는 동안의 글 | S3-G4, S3-G5b |
| 결과와 이력 | 행의 구성, 증거의 칸, 끝 상태표, 미완의 라벨, 첨부 결함의 글, 줄 잇기의 낱말, 이력의 시각(UTC) | S3-G4 |
| 키 | `F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`이 실제 Windows에서 그 일을 하는 것. 세션 밖의 `F5`, `F6`, `F11`이 아무것도 하지 않는 것 | S3-GS, S3-G5b |
| 아이콘 | 3단계 라벨마다 고른 아이콘(OD-V-24) | 모든 보고 |
| 2단계에서 바뀐 것 | 편집기 밖에서 돌린 `편집기: 완성 보이기`가 편집기에 포커스를 주는 것([ux 12]의 1차 항목이 "3단계의 G 차선 계약에서" 바뀐다고 적은 것), 원문 뷰가 남의 선택을 따라 옮기는 것 | S3-G5a |
| 실제 프로세스 | 실행 중의 응답성, 실행 중 창을 닫을 때 바로 닫히는 것 | S3-G5b |

## 5. 넘겨받은 일의 자리

[inv 5]와 16장 3.5절의 항목 가운데 G 차선에 닿는 것마다, 그리고 16장 3.9절의 열린 결정 가운데 G가 정하는 곳으로 적힌 것마다 어디서 닫히는지다.

| 항목 | 출처 | 닫는 곳(계약 · 꾸러미) |
|---|---|---|
| 빠진 `uses` 줄을 넣는 완성의 앱 수준 시나리오 | [inv 5] G 1, [CG 29.2], 16장 3.5 | [조립3](행 b2의 사례 목록) · S3-G5a 수용 5 |
| 레지스트리 층과 벤치 층을 이은 앱 수준 시나리오 | [inv 5] G 2, [CG 29.4] | [조립3] · S3-G5a 수용 4 |
| 레지스트리 빌드와 완성의 차례를 정하는 시험 수단 | [inv 5] G 3, [CG 30.4] | [넘김](행 d1) · S3-GW2 수용 6 |
| 조립 수준에서 `FixRefused`를 시험할 수단 | [inv 5] G 4, [CG 31.4] | [조립3] · S3-G5a 수용 6 |
| 편집기 밖에서 돌린 `편집기: 완성 보이기`가 포커스를 먼저 줌 | [inv 5] G 5, [CG 34.1], 16장 3.5의 457행과 468행(같은 항목) | [조립3](`hbstudio.md` 49.21 바꿈) · S3-G5a 수용 7 |
| 설정 창의 글꼴 크기가 창에 닿는지 보는 수단과 시험 | [inv 5] G 6, [CG 34.3] | [셸3](`ShellFrame::metrics`) · S3-GS 수용 5, [조립3](`SettingsFrame`) · S3-G5a 수용 8 |
| `FileResult`에 파일 setup·teardown의 판정 줄과 호출을 둘 자리 | [inv 5] 결과 1, [C 41.2], 16장 3.9 #26 | 계약 36의 결과 몫과 R-6(OD-V-28) · S3-G3 수용 7, S3-G4 |
| 첨부의 줄 번호와 원천을 기록의 `attach` 줄과 대조 | [inv 5] 결과 2, [C 46.5] | 계약 36 · S3-G3 수용 6 |
| 팩 그룹 파일을 고르는 함수 하나 | 16장 3.4 "3단계 G 계약", [CG 32.2], `hbs_workspace.md` 27.40의 1 | R-4(N 함수) · [넘김] · S3-GW2 수용 4 |
| import 매핑 하나 | S2-R arch-7, 16장 3.5 448행 | S3-CX(N 함수, R-9) · [넘김] · S3-GW2 수용 5 |
| 저장 구현 하나 | S2-R arch-5 | 같다 |
| 입력 크기 한도를 한 표로(`hbstudio.toml`의 크기 포함) | S2-R arch-4, [CG 27.5] | 같다 |
| 사용자 팩 자리 | OD-62 (a), [inv 5] 3단계 계약, 16장 3.4 "미정" | R-3 · [넘김] · S3-GW2 수용 1 |
| 신뢰 상태(`Enabled`)를 앱의 레지스트리에 | 16장 3.4 "미정"의 `hbs_workspace` | R-7, OD-V-30 · [넘김] · S3-GW2 수용 1 |
| I4 std 팩 검증의 G 쪽 | [inv 5] 관문 4, 16장 3.6 I4 | R-8 · [넘김] 2 · S3-GW2. 관문 항목 자체는 N(S3-GATE) |
| 링크한 팩 폴더의 레지스트리 문제 줄의 G 쪽 | [inv 5] 3단계 계약, [C 55.2] | 새 문제 갈래는 원문 뷰와 문제 패널에 FB-2의 꼴(`이 버전이 모르는 값`)로 보인다. 그 글을 정하는 것은 N 갈래가 든 뒤의 첫 G 꾸러미(S3-GW2나 S3-G5a)다. 새 G 계약은 없다 |
| `hbs_view_source`의 하위 보기와 함께 강조 | 16장 3.4 "미정" | [조립3] · S3-G5a 수용 1, 2 |
| `hbs_view_settings`의 글꼴 크기 | 16장 3.4 "미정" | 위의 여섯째 행 |
| HB-20의 G 쪽: GUI가 지은 입력 다이제스트 | 설계 7장, HB-20 | [넘김] 3, R-10, OD-V-13 · S3-GW2 수용 2, S3-G5b 수용 5 |
| PF-5가 3단계에도 섬(조립이 `hbs_rpc`에 닿음) | PF-5, 2단계 G 계획 1.2의 "spawn ban" 문장 | [조립4] 4 · S3-G5b 수용 1 |
| SIM-6 라벨이 모든 보기에서 | SIM-6, 16장 3.10 | G-18 · S3-G4 수용 6, S3-G5b 수용 2 |
| 16장 3.6 종료 경로 표의 "Stop" 행 | 16장 3.6 | 계약 36의 4 · S3-G3 수용 3, S3-G4 수용 1 |
| 16장 3.9 #10(번호 없는 계약의 번호, 뷰 여섯) | 16장 3.9 | OD-V-1 |
| #13 DUT 프로필을 바꾸는 수단 | 16장 3.9 | OD-V-7 |
| #14 조립 꾸러미의 자리 | 16장 3.9 | OD-V-27 |
| #15 하위 보기 전환 컨트롤 | 16장 3.9, [ux 10] | OD-V-3 |
| #16 세션 밖의 `F5`, `F6`, `F11` | 16장 3.9, [ux 10] | OD-V-23 |
| #17 셸 고정 키의 계약 변경과 근거 | 16장 3.9 | [셸3], OD-V-4 |
| #18 문제 패널을 여는 키 | 16장 3.9 | OD-V-5 |
| #19 일시 정지와 카운트다운 | 16장 3.9 | OD-V-22 |
| #20 새 상태 라벨의 아이콘 | 16장 3.9, [ux 10] | OD-V-24 |
| #21 디버거 패널 배치 절의 시점 | 16장 3.9 | OD-V-26 |
| #29 `hbs_text` 줄 비교(G는 쓰는 쪽) | 16장 3.9 | R-5, OD-V-29 |
| #34의 G 몫(`hbs_workspace`, `hbs_view_settings`, `hbs_view_source`) | 16장 3.9 | 이 표의 위 행들 |
| #35 `hbs_ui` 키트 몫 | 16장 3.9 | OD-V-25 |
| #38 기록 폴더의 자리(G 쪽) | 16장 3.9 | OD-V-12, R-3 |
| #39 물결 표의 나눔(G 쪽) | 16장 3.9 | 3절과 4절: S3-GS, S3-GW1, S3-GW2, S3-G5a·b, S3-CGd를 더한다 |
| 받지 않는 것: 설정 창과 시스템 경로 창에 "안전 상태로" 키 | 16장 3.5 469행, [CG 13] | 4단계. 3단계 G에 없다 |
| 받지 않는 것: 확인표 1차의 항목을 `ux.md`에 적는 일 | [inv 1] `ux.md` 행 | 주도 세션(S3-D나 그 전). G 계약이 아니다 |

## 6. 다른 부분과의 접점

### 6.1 N 부분에 요청하는 것

"필요한 때"까지 그 계약의 골격이 main에 있어야 G 행이 표면을 쓸 수 있다. "대안"은 N 부분이 받지 않을 때다.

| # | 받는 곳(16장의 이름) | 바라는 것 | 쓰는 G | 필요한 때 | 대안 |
|---|---|---|---|---|---|
| R-1 | S3-C2: 묶음 C의 제어 메시지와 기준 제어 대화록 | GUI가 쓰는 교환: 엔진의 첫 인사(판, job 확인의 결과), 심장박동, `run` 요청(테스트 파일 하나의 경로와 다이제스트, 고르기 `File`/`Test`/`Tag`, DUT 프로필 경로, 시뮬레이션 대상, `out`, GUI의 입력 다이제스트), 받음(실행 폴더) 또는 거절(다이제스트가 다름, 사전 점검의 거절과 그 기록), 진행 사건(범위의 들어감과 나감: `StepRef`, 종류, 제목, 회차 — 프레임 테스트 → 그룹 → step을 지을 만큼), 정지 요청과 그 받음, 실행의 끝(종료 코드, 기록의 완전함), 엔진의 끝. 대화록에 1.4의 "손으로 쓴 기준"의 GUI 경우 넷이 든다 | 계약 36, S3-G3 | 행 c1 앞 | 없다. 계약 36은 이것 없이 쓸 수 없다 |
| R-2 | S3-C2: `hbs_engine_client`의 표면 | 주어진 실행 파일 경로로 engine 모드를 `Cooperative`로 띄움(argv만). 전경을 막지 않고 사건을 받는 길(배경 실행기에서 기다릴 수 있는 future나 수신기). 보내기, 닫기(EOF), 죽이는 메서드 없음. 사건의 타입 있는 값 | 계약 36 | 행 c1 앞 | 없다 |
| R-3 | S3-C1(PC 단위 저장 계약)이나 S3-CX: `hbs_files`의 앱 자리 | `app_places`가 엔진 실행 파일의 자리(`<설치>\hbs.exe`)와 사용자 팩 자리를 준다. 프로젝트의 기록 폴더 자리 함수 하나(OD-V-12) | [넘김], [조립4] | 행 d1 앞 | G가 규칙을 쓸 수 없다(규칙은 `hbs_files`의 것, 27.27의 1) |
| R-4 | 새 N 행(계약 25를 넓힘, 16장에 없음): `hbs_plan` | 순수 함수 셋. (1) 한 명령 줄의 폼 값: 매개변수마다 이름, 타입, 단위, 열거 낱말, DUT 프로필 한계로 좁힌 범위와 그 출처, 지금 인자 토큰의 범위와 글, 설정 여부(정적 한계 검사와 같은 규칙. 설계 7장 "같은 한계를 계획에서 정적으로도 본다"). (2) 테스트마다 카드와 타임라인의 투영: 동작 순서, 대기, 창(지연, 길이, 닻), always·never·for, 자원 레인, 접는 상자, 반복 값과 회차, 모르는 길이. (3) 계획 입력에 줄 닿는 팩 그룹 파일 고르기(명령줄과 같은 함수, [CG 32.2]). 계약 문서의 사례 표가 손 기준이다 | [단계], [문제], [넘김] | 행 a1 앞(골격), S3-GW1 앞(본문) | G 행이 `hbs_plan`의 골격까지 쓰고(G worktree는 N 크레이트를 짓는다) 본문은 N 물결 꾸러미 하나. 그때 잠금 차례의 2가 없어진다 |
| R-5 | 계약 13 넓힘(16장 3.9 #29): `hbs_text` | 두 글(실행한 바이트와 지금 문서) 사이의 줄 비교: 옛 줄마다 같음/옮겨짐(새 줄의 `LineId`)/사라짐. 순수, 문서 크기의 상한 안에서 비용이 정해짐 | [실행], S3-G4 | 행 c2 앞(골격), S3-G4 앞(본문) | 없다(EXE-9, ACC-3.10이 기댄다) |
| R-6 | S3-N4r(3단계 기록 몫)와 `hbs_run_store` | (1) OD-V-28 (a)면 `FileResult`가 파일 범위의 판정 줄과 범위를 지님(Rust 표면, 바이트 불변). (2) `list_runs(out)`(실행 폴더를 이름으로 나열). (3) `read_input(out, digest)`(입력 저장소의 바이트, 다이제스트 확인). (4) 앱과 명령줄이 같은 `out`에 쓸 때의 규칙(RS-6, RS-7, `hbs_run_store.md` 11절) | 계약 36 | 행 c1 앞(골격) | (2), (3)이 없으면 `hbs_runs`가 폴더를 직접 읽는다. 폴더 꼴의 규칙이 두 곳이 되므로 권하지 않는다 |
| R-7 | S3-C1: `hbs_machine_store` | 신뢰 기록의 읽기 전용 함수 하나를 앱(`hbs_workspace`)이 부를 수 있게. 손 fixture(신뢰 기록의 바이트) | [넘김] | 행 d1 앞 | OD-V-30 (b): 읽기를 `hbs_files`에 |
| R-8 | 관문 I4의 계약 쪽(S3-C1이나 명령줄 계약) | 제품 자리 팩의 확인(설치 목록이나 기대 id와 다이제스트)을 함수 하나로. 엔진과 앱이 그것을 부른다 | [넘김] 2 | 행 d1 앞 | 앱의 제품 팩 상태가 엔진과 달라질 수 있다. 그 차이를 앱이 보일 길이 없다 |
| R-9 | S3-CX | 차선을 나눈다(OD-V-31 (a)): N 몫은 `hbs_files`의 새 함수(저장, import 매핑, 한도 표)와 `hbs_cli`의 채택이고 더하기만 한다. `hbs_workspace`의 채택은 G([넘김], S3-GW2)다. N worktree는 gpui를 짓지 않는다 | [넘김] | 행 d1 앞 | OD-V-31 (b) |
| R-10 | S3-C2나 명령줄 계약: `hbs_files`의 실행 입력 다이제스트 | 엔진이 견주는 실행 입력 다이제스트를 짓는 함수 하나를 `hbs_workspace`가 같은 바이트로 부를 수 있게(`hbs_files.md` 29.3절의 줄 규칙). 손 기준(해시한 글) | [넘김] 3 | 행 d1 앞 | 없다(HB-20) |
| R-11 | 3단계 명령줄 계약과 S3-N4 | engine 모드가 시뮬레이션 대상의 실행을 맡는다(OD-V-9). 엔진이 `hbs-sim.exe`를 띄운다. 종료 코드와 기록은 `hbs run --simulated`와 같은 뜻 | 계약 36, S3-G5b | 행 c1 앞(계약), S3-G5b 앞(본문) | GUI가 `hbs run`을 자식으로 띄우는 길. 정지와 프레임이 없어 [ux 7]을 지킬 수 없다 |
| R-12 | S3-CG와 묶음 C 동결 | 묶음 C의 제어 메시지의 실제 소비자가 `hbs_runs`와 `hbs_station`이다(16장 3.4 "묶음 C의 소비자"). S3-G3과 S3-G5b가 병합된 뒤에 동결한다 | - | 동결 전 | - |

### 6.2 N 부분이 G에 대해 가정해도 되는 것

- 어느 G 크레이트도 전송 필드 이름을 쓰지 않고, 엔진에는 `hbs_engine_client`로만 닿고, 프로세스를 직접 띄우지 않는다.
- 앱은 실행에 저장된 파일의 경로와 다이제스트만 보낸다. 테스트 바이트를 제어 통로로 보내지 않는다.
- 3단계 G 코드는 벤치 대상의 실행을 요청하지 않는다(G-22).
- G 시험은 엔진 역할을 재생 상대와 N 소유의 대화록으로 하고, 실제 `hbs.exe`와 `hbs-sim.exe`는 스크래치 설치 배치에서만 쓴다. 장비를 열지 않는다.
- G 꾸러미는 `fixtures\`, `packs\`, N 크레이트를 고치지 않는다(R-4의 대안을 고르면 G 행이 `hbs_plan`의 골격을 쓰는 것이 유일한 예외다). N 계약에서 찾은 결함은 보고서의 요청이다(AGENTS 10).
- 한계, 결합, 계획, 팩 상태, 기록 폴더의 규칙을 G가 다시 짓지 않는다(G-20). 같은 입력이면 앱의 레지스트리 내용과 계획 입력이 명령줄의 것과 같아야 하고, 다르면 그것은 결함이다.

### 6.3 시간의 접점

| G 단위 | main에 병합되어 있어야 하는 N |
|---|---|
| S3-CGa 행 a1 | R-4의 골격 |
| S3-CGa 행 a0, S3-CGb, S3-GS, S3-G1, S3-G2 | 없음(2단계 끝의 N 그대로) |
| S3-GW1 | R-4의 본문 |
| S3-CGc 행 c1 | S3-C2(R-1, R-2, R-11의 계약), R-6의 골격 |
| S3-CGc 행 c2 | R-5의 골격 |
| S3-G3 | S3-N4(엔진 클라이언트 본문) |
| S3-G4 | R-5의 본문 |
| S3-CGd 행 d1 | S3-C1(R-3, R-7), S3-CX의 N 몫(R-9), R-8과 R-10의 골격 |
| S3-GW2 | S3-N3, S3-CX의 본문, R-8과 R-10의 본문 |
| S3-G5b | S3-N4, S3-N4w, engine 모드의 시뮬레이션 실행(R-11), R-6의 본문 |

### 6.4 주도 세션과 문서 꾸러미

- S3-Z1의 절 목록(1.0절)과 그 차례(OD-V-26).
- S3-D(단계 끝 문서)가 `ux.md`에 적을 것: 7.1절의 `Ctrl-Shift-M` 줄과 911행의 문장(계약 변경이 끝남), 10절의 닫힌 칸(하위 보기 전환 컨트롤, 세션 밖의 `F5`·`F6`·`F11`), 2.1절의 Zed와 다른 점(실행 설정 화면이 셸의 층, `Ctrl-Shift-F5`가 세션 밖에서도 마지막 실행을 다시 돎(참고서 2.11은 "세션 중"), 3단계 실행 패널에 일시 정지가 없음, 다이어그램이 계획만 그림), 3절의 "라벨의 아이콘"과 새 고정 문구(OD-V-24), 1절의 패널 자리(`명령`, `문제`, `실행`, `결과`), 12절의 확인표 2차 목록(4.11절). 모두 소유자가 본 뒤의 [출발점]이다.
- 등록부 3.4: OD-V-1의 번호와 행. 계약 36의 행은 그대로다(OD-V-8 (a)).
- 설계 12장 3단계 표와 req 4장 대응 표: 3절의 꾸러미 나눔을 받아들이면 한 변경에서 고친다(16장 3.9 #39, req 4장 432행).
- 의존성 대장의 새 사용자 줄(2.5절), `layers.json`의 `testBins`(2.2절. 크레이트를 들이는 행이 고친다).

## 7. 열린 결정

"막는 것"은 그 답 없이 골격, fixture, 문서를 쓸 수 없는 단위다. 본문은 권고를 가정했다.

**OD-V-1 3단계 G 계약의 번호.** 등록부 3.4에는 31~36뿐이고 16장 3.9 #10이 주도 세션에 남겼다. 선택지: (a) 2단계처럼 화면 묶음마다 새 번호 하나: [셸3](셸의 추가분. 계약 48이 4와 46을 넓힌 전례), [단계], [문제], [실행]. [넘김]과 [조립3]·[조립4]는 새 번호 없이 "계약 27·28·49 넓힘"이다. (b) 뷰 여섯을 한 번호로. (c) 셸을 계약 변경으로만 적고 번호 없이. 영향: 번호는 문서와 지시서의 이름일 뿐이다. 2단계에 N과 G 계획이 같은 작업 번호를 썼다(ADR 0028 F). 권고: (a). 번호는 N 부분의 번호 없는 계약(PC 단위 저장, 명령줄, `hbs_debug`, `demo` 2부, 기록 몫, arch-3, 타입 키)과 함께 주도 세션이 한 번에 붙인다. 막는 것: 없음(이름으로 쓸 수 있다).

**OD-V-2 실행 설정 화면이 뜨는 자리.** 설계 10장: "모달이 실행 설정 화면이다". 셸의 층은 다섯이고 등록한 쪽의 물음은 답 셋까지의 글 상자다(`hbs_ui.md` 46.19: "글이 아닌 내용은 그 단계의 계약이 더한다"). 선택지: (a) 셸에 여섯째 층 "등록한 쪽의 대화 상자"(내용은 등록한 쪽의 보기, 키트 `overlay_layer`는 이미 아무 내용이나 받는다). (b) 셸의 찾기(picker)에 고르기를 항목으로 넣는다. DUT 프로필과 `저장하고 실행`을 담을 수 없다. (c) 모달이 아닌 실행 패널 안의 칸. 영향: (a)는 셸의 계약 변경이고 4단계 무장 대화상자도 같은 층을 쓸 수 있다(추론). 권고: (a). 막는 것: 행 a0.

**OD-V-3 하위 보기 전환 컨트롤(16장 3.9 #15, [ux 10]).** 선택지: (a) 셸의 문서 탭이 하위 보기를 담고 탭 본문 맨 위 띠에 하위 보기마다 글 단추를 그린다. 팔레트 명령 `보기: 원문`/`단계`/`다이어그램`. 새 고정 키 없음. TOML 탭은 하위 보기 하나. (b) 조립의 작은 엔티티가 하위 보기 셋을 담는다(G-9의 "규칙은 조립에 없다"에 걸린다). (c) 뷰마다 자기 단추를 그리고 모델 상태로 바꾼다(뷰는 서로를 부를 수 없다). 영향: (a)는 `hbs_shell.md` 46.3이 적은 길("전환은 셸이나 조립부")과 맞고 셸이 문서 종류를 모르는 규칙(G-23)을 지킨다. Zed에 본보기가 없을 수 있다(S3-Z1이 확인할 것). 권고: (a). 막는 것: 행 a0, b2.

**OD-V-4 셸 고정 키에 `Shift-F5`를 더하는가(16장 3.9 #17).** 16장 3.4와 `hbs_shell.md` 46.13은 `F4`와 `Ctrl-Shift-F5`만 적는다. [ux 7.1]은 `Shift-F5` 정지를 [요구]로 적고 UC-3.2가 그것을 쓴다. 지금의 고정 키 시험(`src\tests.rs` 142행)은 키의 끝 마디가 예약 `f5`이면 실패하므로 `Shift-F5`도 `Ctrl-Shift-F5`도 그대로는 들 수 없다. 선택지: (a) 셋을 모두 더하고, 예약은 수식 없는 키라는 뜻(keymap.rs의 주석 "Unmodified reserved keys have no action")대로 시험이 키 전체를 견준다. (b) `F4`와 `Ctrl-Shift-F5`만 더하고 `Shift-F5`는 실행 패널 안의 키로. 포커스가 다른 영역에 있으면 정지가 안 된다. 영향: (a)는 2단계 시험 둘의 읽기를 바꾼다(1.1의 "기존 줄"). 권고: (a). 막는 것: 행 a0.

**OD-V-5 문제 패널을 여는 키 `Ctrl-Shift-M`(16장 3.9 #18).** 참고서 13.6은 사이트 표기 [W]다. 선택지: (a) 고정 키로 더하고 등록한 쪽의 명령 `문제: 문제 보기`를 돌린다(G-24). (b) 키 없이 팔레트 명령만. 영향: 셸 계약 변경이 어차피 있으므로 (a)의 값이 작다. [ux 7.1] 끝 표("가져오지 않는 Zed의 키")의 그 줄이 바뀐다. 권고: (a). 막는 것: 행 a0.

**OD-V-6 셸이 등록 패널을 보이고 활성으로 하는 메서드.** 지금 셸에는 등록 패널을 활성으로 하는 공개 메서드가 없다(`crates\hbs_shell\src`의 공개 함수 가운데 영역에 닿는 것은 `set_open`과 `set_preferred`뿐이고, `activate_tab`은 문서 탭만 다룬다). 실행을 시작하면 실행 패널, `Ctrl-Shift-M`이면 문제 패널이 보여야 한다. 선택지: (a) `activate_panel(id, focus)`(부르는 것은 조립뿐). (b) 영역만 여는 `set_open`으로 두고 사람이 패널을 고른다. 영향: (a)는 "패널은 서로를 지목할 수 없다"(4.4)를 깨지 않는다(조립이 부른다). 권고: (a). 막는 것: 행 a0.

**OD-V-7 3단계에 DUT 프로필을 고르는 수단(16장 3.9 #13).** ACC-3.11은 DUT 전환의 낡음을, UC-3.1은 `ecu_a`로의 실행을 요구한다. ST-2는 DUT 프로필을 실행마다 실행 설정 화면이나 명령줄에서 준다고 적는다. 상태 표시줄 고르기는 4단계다. 선택지: (a) 실행 설정 화면에 DUT 프로필 고르기를 두고, 팔레트 명령 `작업공간: DUT 프로필 고르기`(셸의 찾기에 프로젝트의 DUT 프로필 파일)도 둔다. 둘 다 `WorkspaceContext::set`이다. 그래서 실행의 프로필과 분석의 프로필이 같다(HB-20의 입력 다이제스트가 견줄 수 있다). (b) 실행 설정 화면에만. 실행 없이 DUT 전환의 낡음을 보일 수 없다. (c) 상태 표시줄 고르기를 앞당긴다(4단계 범위를 당긴다). 영향: (a)의 명령은 4단계 고르기가 오면 그 곁에 남는다. 권고: (a). 막는 것: 행 b2, c2.

**OD-V-8 엔진 세션의 주인과 수명(계약 36).** 설계 7장은 "벤치를 연결하면 `hbs.exe engine`이 뜬다"고만 적고, 설계 12장은 계약 36에 `hbs_station`의 시뮬레이션 대상 표면을 둔다. `hbs_runs`는 `hbs_station`에 의존할 수 없다(`layers.json`). 선택지: (a) `hbs_station`이 세션을 갖고 시뮬레이션 실행 하나 동안만 연다(실행 뷰가 세션을 열고 `EngineSession` 손잡이를 `hbs_runs`에 준다, 끝나면 닫는다). (b) `hbs_station`이 첫 실행 때 열어 앱이 끝날 때까지 둔다. 한가한 동안 심장박동이 돈다(PF-4에 걸린다). (c) `hbs_runs`가 실행마다 스스로 띄우고 `hbs_station`은 4단계에 들어온다. 설계 12장의 3단계 계약과 다르다. 영향: (a)는 4단계의 오래 사는 벤치 세션을 더하기로 받는다(계약 37). 권고: (a). 막는 것: 행 c1.

**OD-V-9 GUI의 시뮬레이션 실행이 engine 모드인가 `hbs run`인가(UC-3.1의 5).** 정하는 것은 N의 명령줄 계약이다. G의 요청: (a) engine 모드. 정지(정리를 거침, [ux 7]), 프레임, 심장박동, ACC-3.8과 같은 통로. (b) `hbs run --simulated --out`을 자식으로. 제어 통로가 없어 정지와 프레임을 줄 수 없고 기록을 폴링해야 한다(PF-4). 권고: (a). 막는 것: 행 c1(R-11).

**OD-V-10 실행 선택의 범위.** EXE-8은 "파일, 테스트 하나, 태그, 커서 위치의 테스트"다. 작업공간의 분석은 문서 하나씩이고 HB-20은 GUI의 계획과 엔진의 계획을 견준다. 선택지: (a) 파일 하나 안: 파일, 그 파일의 테스트 하나, 그 파일 안의 태그, 커서의 테스트. 여러 파일과 프로젝트 전체의 태그는 3단계에 없다(한계로 적는다). (b) 프로젝트 전체의 태그(테스트 색인)를 여러 파일 실행으로. 작업공간이 여러 문서의 계획 하나를 지어야 한다(새 서비스). 권고: (a). 막는 것: 행 c1, c2.

**OD-V-11 "저장하고 실행"이 저장하는 문서.** 선택지: (a) 실행의 입력(테스트 파일, 그 import, DUT 프로필 사슬과 절차 파일) 가운데 저장 안 된 열린 문서 모두. (b) 활성 문서만. 다른 입력이 저장 안 됨이면 GUI의 계획과 엔진의 계획이 다르다. 권고: (a). 저장한 뒤 분석이 현재가 되기를 기다리고 실행 입력이 `Ready`일 때만 요청한다. 막는 것: 행 c2.

**OD-V-12 GUI 실행의 기록 폴더(16장 3.9 #38, G 쪽).** 설계 7장: `<프로젝트>\.hbstudio\runs\<utc>-<id>\`. 선택지: (a) `P = find_project(연 폴더)`의 `.hbstudio\runs`, 프로젝트 파일이 없으면 연 폴더 뿌리의 `.hbstudio\runs`. git에서 빼는 줄은 쓰지 않는다(프로젝트를 만드는 4단계의 일. 한계로 적는다). (b) 프로젝트 파일이 없으면 실행을 `쓸 수 없음`으로. (c) 앱이 `.gitignore`를 쓴다(사람이 하지 않은 쓰기다). 영향: 규칙은 N 함수 하나(R-3). 권고: (a). 막는 것: 행 d1.

**OD-V-13 GUI의 실행 입력 다이제스트(HB-20).** 선택지: (a) 작업공간이 현재인 분석의 입력 바이트로 `hbs_files`의 함수(R-10)를 불러 짓고, `hbs_runs`가 그것을 보낸다. 엔진이 견주어 다르면 거절이다. (b) GUI가 다이제스트를 보내지 않고 엔진만 계획한다. 설계 7장과 HB-20을 어긴다. 권고: (a). 막는 것: 행 d1.

**OD-V-14 인자 폼의 값을 짓는 자리.** 범위를 DUT 프로필 한계로 좁히는 일은 가드와 정적 한계 검사의 규칙과 같다(설계 7장). 선택지: (a) `hbs_plan`의 순수 함수(R-4)를 작업공간의 `Analysis::form`이 배경에서 부르고 뷰는 그 답만 그린다. (b) `hbs_workspace`가 직접 짓는다. 한계 규칙이 두 곳이 된다. (c) 뷰가 짓는다. 같은 결함. 영향: (a)는 2단계 완성(OD-3 (a): 계약 25가 순서와 표를 가진다)과 같은 꼴이다. 권고: (a). 막는 것: 행 a1.

**OD-V-15 카드와 타임라인의 투영 자리.** 단계 카드와 다이어그램이 같은 계획 시간(대기, 창, 자원 레인, 모르는 길이)을 쓴다. 뷰는 서로를 부를 수 없다. 선택지: (a) `hbs_plan`의 순수 투영(R-4. 설계 11장이 "자원 관계"를 `hbs_plan`에 둔다)을 분석이 발행한다. (b) `hbs_workspace`가 짓는다. (c) 뷰마다 짓는다(중복). 권고: (a). 막는 것: 행 a1, b1.

**OD-V-16 폼이 받지 않는 값과 써 넣는 값의 경계.** [ux 5]: "단위 없는 값은 받지 않는다", "틀린 값은 진단과 함께 칸에 남는다. 고쳐 주거나 버리지 않는다". 선택지: (a) 그 타입의 토큰이 될 수 없는 입력은 받지 않고 칸에 남긴다(아무것도 쓰지 않음). 토큰이 되는 값은 한계 밖이어도 쓰고 분석의 진단을 칸에 보인다. (b) 한계 밖도 받지 않는다. 사람이 거부될 테스트를 일부러 쓸 수 없다. 권고: (a). 막는 것: 행 a1.

**OD-V-17 명령 도움말과 인자 폼의 패널 수.** [ux 1]의 오른쪽 영역은 "명령 도움말 / 인자 폼"이고 [ux 2]는 "패널 하나가 뷰 크레이트 하나, 예외는 `hbs_view_source` 하나"다. 선택지: (a) 패널 하나 `명령`(위에 도움말, 아래에 폼). (b) 한 크레이트가 패널 둘을 낸다(둘째 예외, `ux.md` 2절의 변경). 권고: (a). 막는 것: 행 a1.

**OD-V-18 카드와 칸 사이의 키보드 길.** [ux 5]: "키보드만으로 카드와 칸을 오가며 편집할 수 있다". 카드는 가운데, 폼은 오른쪽 영역이다. 선택지: (a) 영역 키(`Ctrl+Alt+Right`/`Left`)와 각 보기 안의 키. 새 길 없음. (b) 카드의 키가 조립을 거쳐 `명령` 패널에 포커스를 준다(`activate_panel(id, true)`). 영향: (b)도 OD-V-6 (a)의 메서드로 선다. 권고: (a)를 [출발점]으로 하고 확인표 2차에 올린다. (b)는 소유자의 지적이 있으면 수정 꾸러미. 막는 것: 행 a1(문서의 글만).

**OD-V-19 단계 보기의 구조 편집.** 16장 3.2는 "소속이 바뀐 줄은 reparented다"라 적고, [ux 5]는 "이동 때문에 소속이 바뀐 줄은 `reparented`로 드러낸다"를 [요구]로 둔다. 카드를 옮기는 동작은 어디에도 적혀 있지 않다(추론: `reparented`가 보일 길이 필요하다). 선택지: (a) 카드의 위아래 옮기기(`MoveBlock`)만. (b) 옮기기와 지우기(`RemoveBlock`), 새 카드 넣기. (c) 구조 편집 없음. `reparented`를 보일 자리가 3단계 화면에 없다. 권고: (a). 막는 것: 행 a1.

**OD-V-20 문제 패널의 범위.** UC-3.4는 "프로젝트의 진단"이라 적고, CHK-4와 ACC-3.11은 범위를 말하지 않는다. 작업공간의 분석은 열린 문서마다다. 선택지: (a) 분석하는 문서(열린 문서)의 발견. 패널 머리가 범위를 말한다. (b) 프로젝트의 테스트 파일과 알려진 TOML 파일을 배경에서 상한까지 분석하는 새 작업공간 서비스. Zed의 프로젝트 진단에 가깝다. 영향: (b)는 작업공간 꾸러미 하나와 상한 상수를 더한다. 권고: (a)로 3단계를 닫고 (b)는 4단계 재결정 때. UC-3.4의 낱말과 다르므로 주도 세션이 정한다. 막는 것: 행 b1.

**OD-V-21 함께 강조의 길(EDT-10).** 선택지: (a) 공유 선택(`Navigator`)으로. 원문 뷰는 남의 선택이 오면 그 줄을 보이게 하고 캐럿을 두되 포커스를 가져가지 않는다(Zed outline의 한 번 누르기, 참고서 14.3). 키트를 바꾸지 않는다. (b) 키트 편집기에 캐럿이 아닌 "강조 범위" 장식을 더한다(키트 계약 변경). 영향: (a)는 사람이 원문에서 쓰던 캐럿을 옮긴다. 다른 보기에서 고른 때이므로 사람의 포커스는 거기 있다. 권고: (a). 확인표 2차에 올린다. 막는 것: 행 b2.

**OD-V-22 3단계 실행 패널의 일시 정지와 카운트다운(16장 3.9 #19).** 엔진의 일시 정지는 3단계(S3-N2)이고 카운트다운 화면의 수용은 ACC-5.1이다. 선택지: (a) 3단계 패널에 없다. `F6`은 예약 그대로. (b) 일시 정지와 카운트다운을 3단계에. 디버그 UI의 앞당김이다. 권고: (a). 막는 것: 행 c1, c2.

**OD-V-23 세션 밖의 `F5`, `F6`, `F11`(16장 3.9 #16, [ux 10]).** 선택지: (a) 3단계에도 아무 일도 하지 않는다(예약 그대로). 마지막 실행 다시는 `Ctrl-Shift-F5`다. Zed와 다른 점(세션 밖의 `F5`는 Zed에서 Rerun, `F6`은 다음 영역, `F11`은 전체 화면)으로 `ux.md`에 적는다. (b) `F5`를 세션 밖에서 마지막 실행 다시로(Zed와 같게). 5단계 디버그 키와 문맥이 겹친다. 권고: (a). 5단계 디버그 UI 계약에서 다시 본다. 막는 것: 행 a0.

**OD-V-24 3단계의 새 라벨과 문구, 그 아이콘(16장 3.9 #20).** 판정 여덟, 출처, 원천, 끝 상태, 줄 잇기는 고정 어휘가 있다. 고정 어휘에 없는 것: 기록 미완, 첨부가 기록과 맞지 않음, 엔진 자리를 모름, 실행 설정 화면의 일하는 동안의 글, 문제 패널의 범위 머리. 선택지: (a) 계약 문서가 [ours] 글로 정하고 S3-D가 `ux.md` 3절의 "그 밖에 고정해 쓰는 문구"에 옮긴다. 아이콘은 키트의 스물에서 고르고(`Success`, `Error`, `Warning`, `Info`, `Square`, `Right`, `Refresh` 같은 것) 같은 아이콘은 낱말로 가른다(2단계 결정 13절과 같다). 새 SVG는 없다. (b) 주도 세션이 계약 전에 낱말을 정한다. 권고: (a). 막는 것: 없음(출발값으로 쓸 수 있다).

**OD-V-25 `hbs_ui` 키트 몫(16장 3.9 #35).** 단계 카드, 폼, 다이어그램, 레인에 새 키트 부품이 필요한지 설계가 적지 않았다. 지금 키트: 한 줄 입력, 콤보 상자, 가상 목록, 표, 트리, 모달, 상태 라벨, 단추, 메뉴, 겹침 층. 다이어그램의 캔버스는 뷰에 허용되어 있다(등록부 4.3). 선택지: (a) 계획한 키트 몫 없음. 행이 빠진 부품(단위 칸, 켜고 끄기 같은 것)을 찾으면 그 행의 범위에 `hbs_ui`를 넣어 작은 키트 계약 변경으로 한다. (b) 2단계 S2-CGa처럼 키트 몫 계약 행을 미리 둔다. 권고: (a). 막는 것: 없음.

**OD-V-26 참고서 절의 시점(16장 3.9 #21).** 설계 10장은 디버거 패널 배치를 "4단계 전"이라 적었다. 선택지: (a) 1.0절의 절 모두를 S3-CGa 앞에. (b) 셸과 단계 카드에 필요한 절만 S3-CGa 앞에, 디버거와 스레드 이력은 S3-CGc 앞에. 영향: (b)는 G 차선의 첫 걸음을 당긴다. 권고: (a)(2단계 G-12의 전례: 키 표와 규칙을 근거보다 먼저 쓰지 않는다). 막는 것: 행 a0.

**OD-V-27 조립 꾸러미의 자리(16장 3.9 #14).** 16장은 S3-G5 하나를 물결 4에 둔다. 선택지: (a) 둘: S3-G5a(3부, 물결 2 끝: 하위 보기, `명령`·`문제` 패널, DUT 고르기, 2단계 넘김의 앱 시나리오)와 S3-G5b(4부, 물결 4 끝: 실행과 결과, ACC-3.10). (b) 하나. 영향: (a)는 소유자가 단계 카드와 폼을 실행 화면보다 먼저 앱에서 볼 수 있게 하고 꾸러미를 작게 한다. 2단계 조립 1부·2부의 전례다. 권고: (a). 막는 것: 행 b2, d2.

**OD-V-28 결과가 파일 setup·teardown의 판정 줄을 싣는가(16장 3.9 #26).** 선택지: (a) N의 기록 몫(S3-N4r)이 `FileResult`에 그 줄과 범위를 더하고(Rust 표면, 바이트 불변, 등록부 5절의 자라는 규칙), `hbs_runs`가 싣는다. (b) 깃발 넷만 보이고 "기록에 있음"을 적는다. "결과는 기록의 투영"인데 그 판정을 결과에서 볼 수 없다. (c) `hbs_runs`가 기록 사건에서 스스로 짓는다. fold가 둘이 된다(AGENTS 10). 권고: (a). 막는 것: 행 c1(R-6).

**OD-V-29 기록의 줄을 지금 문서의 줄에 잇는 자리.** `hbs_runs`는 `hbs_workspace`를 볼 수 없다(`layers.json`). 선택지: (a) `hbs_text`의 순수 줄 비교(R-5)를 결과 뷰가 배경에서 부른다(실행한 바이트는 `Runs::input_text`, 지금 글은 `Documents`). (b) 조립이 지금 문서를 `hbs_runs`에 넘긴다. 조립에 규칙이 생긴다(G-9). 권고: (a). 막는 것: 행 c2.

**OD-V-30 작업공간이 신뢰 상태와 사용자 팩 자리를 읽는 길.** 앱의 레지스트리가 엔진의 것과 같으려면 앱도 신뢰 기록을 읽어야 한다. `hbs_workspace`의 deps에 `hbs_machine_store`가 없다. 선택지: (a) `layers.json`에서 `hbs_workspace`의 deps에 `hbs_machine_store`를 더한다(모델이 IO에 의존하는 것은 설계 11장 규칙 2에 맞다. 읽기만 쓴다). (b) 신뢰 기록의 읽기를 `hbs_files`에 두고 쓰기는 `hbs_machine_store`에. 신뢰 기록의 꼴이 두 크레이트에 걸린다. 권고: (a). 막는 것: 행 d1(R-7).

**OD-V-31 S3-CX의 차선.** 16장은 S3-CX(N)에 `hbs_workspace`를 넣는다. N worktree는 gpui를 짓지 않는다. 선택지: (a) 나눈다: N은 `hbs_files`의 새 함수와 `hbs_cli`의 채택(더하기만), G는 `hbs_workspace`의 채택([넘김], S3-GW2). (b) S3-CX 전체를 G worktree에서 돌린다. 영향: (a)는 함수 하나를 두 꾸러미가 차례로 쓴다. 그 사이에 옛 구현이 남는다(W-1이 지킨다). 권고: (a). 막는 것: 행 d1(R-9).

**OD-V-32 실행 중에 창을 닫을 때.** 실장비의 "안전 상태로 만들고 닫기 / 취소"는 4단계다([ux 1]). 선택지: (a) 저장 안 된 탭의 확인만 그대로 두고, 닫으면 세션이 EOF를 보내고 앱은 기다리지 않는다. 엔진이 중단과 기록 꼬리를 스스로 한다(설계 7장). (b) "도는 실행을 멈추고 닫기 / 취소"를 묻고 끝날 때까지 기다린다. 셸의 창 닫기 흐름(48.6)에 등록한 쪽이 거부할 자리가 없어 셸 계약이 또 바뀐다. 권고: (a). 확인표 2차에 올린다. 막는 것: 행 d2.

**OD-V-33 탐침 V-1이 서지 않을 때.** (계획 OD-37이 고쳤다. 비판 처리 2번.) 창 없는 gpui 시험이 실제 프로세스의 사건을 기다릴 수 없으면. 선택지: (a) `hbs_runs`와 `hbs_station`의 핵을 gpui 없는 타입으로 두고 실제 프로세스로 시험하며, 엔티티는 얇은 감싸개로 손 사건 시험만. 앱 수준 시나리오는 재생 상대로 돈다. 이 시험들은 ACC-3.10을 닫지 않는다: ACC-3.10은 실제 `hbs.exe`와 시뮬레이터 호스트를 거치는 앱의 시나리오 하나를 요구하고, 앱 길(재생 상대)과 실제 프로세스 길(명령줄)을 합쳐 닫았다고 적을 수 없다. (b) 시험 틀에 실제 시간의 기다림을 넣는다(sleep 금지, TS-6에 걸린다). (c) ACC-3.10을 닫지 않는다: S3-END에 이름 붙은 틈 "앱 길은 재생 상대, 실제 프로세스 길은 명령줄"을 남기고 ACC-3.10은 `미확인`이다. 권고: (a)와 (c). 막는 것: 행 c1이 V-1에 답한 뒤에만 열린다.

**OD-V-34 다이어그램이 기록을 겹쳐 그리는가.** 16장 3.2는 "장벽 이전 사건은 창 이전이다"를 다이어그램의 기능에 두고, [ux 6]은 계획 위에 실행 중 위치·측정·기록을 겹칠 때의 규칙을 둔다. 기록 걷기와 재생 화면은 5단계다. 선택지: (a) 3단계의 다이어그램은 계획만 그린다. `창 이전`은 겹침이 있는 5단계 화면의 것이다(한계로 적는다). (b) 끝난 실행의 기록을 결과에서 골라 겹친다(다이어그램이 `hbs_runs`에 의존한다. 위치 원천 "기록"의 화면을 앞당긴다). 권고: (a). 막는 것: 행 b1.

열린 결정은 서른넷이다(OD-V-1~OD-V-34). 탐침의 답을 기다리는 것은 OD-V-33 하나다.

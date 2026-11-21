# S3-GS 3단계 G 물결 1: `hbs_shell` 3단계 본문 (하위 보기, 대화 상자 층, 패널 보이기, 고정 키의 남은 사례, 그린 치수)
- package: S3-GS | 단계: 3 | 차선: G

## 문제

계약 55(셸의 3단계 추가분, `docs\interfaces\hbs_shell.md`의 "계약 55 추가" 55.1~55.13절)가 꾸러미 S3-CGa 행 a0으로 병합되었다(main `877cc8d`, `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 13절). 고정 키 넷(`F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`)과 그 디스패치, 명령 id, 값 타입은 진짜다. 나머지는 골격이다(55.9절의 표).

- 하위 보기를 단 문서 탭을 열 수 없다: `open_tab`이 `InvalidTitle`, `DuplicateId`를 본 뒤 `TabError::NotInThisStage`다. `set_subview`도 그렇다. `subview()`와 `ShellFrame::subview`는 언제나 `None`이다. 그래서 문서 탭이 원문 / 단계 / 다이어그램의 하위 보기를 담지 못한다(`ux.md` 10절의 닫힌 칸, 설계 16장 3.9 #15).
- `open_dialog`, `close_dialog`가 `ShellError::NotInThisStage`이고 여섯째 층이 뜨지 않는다. 실행 설정 화면이 뜰 층이 없다(설계 10장 "모달이 실행 설정 화면이다", G 계획 OD-11 (a)).
- `activate_panel`이 `ShellError::NotInThisStage`다. 조립이 문제 패널과 실행 패널을 보일 길이 없다(OD-15 (a)).
- `ShellFrame::metrics`는 기록하지 않는다. 설정 창의 글꼴 크기가 창에 닿는지 볼 기록이 없다(`S2-CG\decisions.md` 34절의 3, 부록 V 5절의 여섯째 행).
- 고정 키의 사례 가운데 대화 상자 층에 기대는 것(55.10절의 "키")이 시험되지 않았다. `tests/keys3`는 비어 있다.
- `ux.md` 7.1절 끝에는 참고서의 2단계 키 표에서 가져오지 않는 Zed의 키만 있다. 3단계 키 표 여섯(참고서 §19.5, §20.6, §21.4, §22.5, §23.4, §24.5. `ux.md` 12절 "키" 행이 참고서의 표로 적는다)에서 가져오지 않는 키는 적혀 있지 않다(판정 13절의 3).

이 꾸러미가 본문을 채운다. 조립 3부(S3-G5a)와 4부가 하위 보기, 대화 상자 층, 패널 보이기, 그린 치수를 쓴다.

## 목표

- 부록 V(`D:\hbstudio-wt\coord\packages\S3-CG\part-views.md`) 4.1절의 S3-GS. `hbs_shell.md` 55.10절의 사례 목록이 창 없는 시험으로 서고, 55.3~55.7절의 동작이 크레이트 밖에서 관찰된다. 사용 사례 UC-3.2의 셸 몫(키와 대화 상자 층, G 계획 1.3절 표)이 닫힌다.
- `hbs_shell`의 단계 표지가 모두 사라진다. 3단계에 `hbs_shell`을 고치는 꾸러미는 이것이 마지막이다(G 계획 1.1절 표와 7.2절 표: 셸의 3단계 물결은 S3-GS 하나다). 그래서 크레이트의 모든 `.rs` 파일에서 표지가 없어진다.
- `ux.md` 7.1절 끝에 3단계 키 표에서 가져오지 않는 Zed의 키 가운데 병합된 문서가 정한 것이 적혀 있다.
- 1·2단계와 행 a0의 시험이 범위 밖에서 고치지 않은 채 통과하고, 하류 `hbstudio`가 그대로 컴파일되고 시험을 통과한다(W-1, G-13).

## 필독

- `docs\interfaces\hbs_shell.md`: "계약 55 추가" 전체(55.1~55.13). 그리고 기대는 앞 절: 46.3(문서 탭과 가운데 띠, 활성 이력), 46.4(포커스, 키트 `restore_hidden_focus`), 46.6(겹침 층, "층이 닫힐 때의 포커스"), 46.8(명령 팔레트, `Unavailable`), 46.10(등록하는 쪽의 의무), 48.3(겹침 층), 48.5(`Ctrl+P`의 규칙), 48.6(창 닫기), 48.20의 4(그린 테마의 기록).
- `docs\interfaces\hbs_ui.md`: 머리 표의 `UiStyle`, `FontSize`, `UiMetrics`, `Button`(선택·비활성), `focus_handle`·`focus_scope`·`restore_hidden_focus`와 그 절, 46.19(모달과 겹침 층, `overlay_layer`).
- `docs\spec\ux.md`: 2.1.1절, 2.2절, 3절, 7.1절(표, 글, 끝의 "2단계 키 표에서 가져오지 않는 Zed의 키"와 그 머리 글), 10절, 11절(설정 창에서 가져오지 않는 키), 12절("키" 행과 그 아래 글).
- `docs\spec\zed-reference.md`: 1.1절, 2.11절, 19.5절, 20.1·20.4·20.6절, 21.4절, 22.5절, 23.4절, 24절, 25절.
- G 계획 `D:\hbstudio-wt\coord\packages\S3-CG\plan.md`: 0절의 G-13, G-16, G-23, G-24, G-27, 1.1절, 1.3절의 UC-3.2 행, 4.2절, 7.2절(머리의 공통 규칙과 S3-GS 행), 7.3절. 부록 V: 0.3절, 1.1절, 4.1절, 4.10절, 4.11절, 5절. 계획과 부록이 다르면 계획이 맞다.
- 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md`: 1절, 13절 전체. 계획과 판정이 다르면 판정이 맞다.
- 행 a0의 보고 `D:\hbstudio-wt\coord\packages\S3-CGa\report.md` 전체(표지를 부르는 곳, 탐침 V-3·V-4의 답, [출발점], 읽기 넷).
- `docs\adr\0032-stage-3-contract-decisions.md`의 A와 B. ADR 0026 결정 3. ADR 0030 결정 3.
- `docs\architecture\quality-rules.md`의 PF-1, PF-2, FB-2, FB-5, TS-12. `AGENTS.md` 10~12절.
- 소스: `crates\hbs_shell\src\`의 `subview.rs`, `dialog.rs`, `document_tab.rs`, `command.rs`, `shell.rs`(`ShellFrame`, `ShellOverlay`, render), `shell_tabs.rs`, `shell_subview.rs`, `shell_dialog.rs`, `shell_panel.rs`, `shell_palette.rs`(`command_key`), `keymap.rs`. `tests\hbs_shell.rs`, `tests\support\`, `tests\surface\contract55.rs`(네 키의 시험, 탐침 V-3·V-4의 꼴), `tests\subviews\`, `tests\dialog\`, `tests\keys3\`, `tests\panels\`, `tests\fixture\contract55.rs`(`ux.md` 7.1절을 읽는 시험). `crates\hbstudio\src\assembly_tabs.rs`, `text.rs`, `assembly_commands.rs`(셸 오류와 사건을 받는 곳).

## 계약과 접점

- **base에 있어야 하는 것.** S3-CGa 행 a0(main `877cc8d`). 없으면 멈추고 보고한다. S3-CS와 S3-CGa1은 base에 없어도 된다: 이 꾸러미는 `hbs_workspace`와 `hbs_view_source`를 고치지 않고 실제 std 팩의 상태를 단언하지 않는다(G 계획 2절 D-25).
- **표면과 동작은 계약 55가 정한다.** 55.2절의 공개 표면, 55.3~55.7절의 동작, 55.8절의 보장과 가정하면 안 되는 것, 55.10절의 fixture와 사례 목록이다. 계약 문서, fixture(`src/fixtures/**`), 시험 틀(`tests/support/**`)을 고치지 않는다. 사례가 그 표면으로 서지 않거나 동작을 계약과 다르게 해야 하면 멈추고 보고한다(AGENTS 10절).
- **받아들인 읽기 넷**(판정 13절의 4). 계약 문서에 이미 적혀 있다: 층이 떠 있으면 `set_subview`는 `OverlayOpen`(55.4의 5), 활성이 아닌 탭의 `set_subview`는 그 탭을 먼저 활성으로 한다(55.4의 6), `activate_panel`은 `UnknownPanel`을 먼저 본다(55.6의 1), 대화 상자가 떠 있는 동안 네 키도 아무 일도 하지 않는다(55.3의 1, 55.5의 2).
- **표지의 자리**(판정 13절의 6, `hbs_shell.md` 55.9절). 갈래 `ShellError::NotInThisStage`와 `TabError::NotInThisStage`는 `src/command.rs`와 `src/document_tab.rs`(갈래와 글)에 있고, `src/shell_tabs.rs`(`open_tab`), `src/shell_subview.rs`, `src/shell_dialog.rs`, `src/shell_panel.rs`가 돌려주고, 행 a0의 표지 시험 셋(`tests/subviews/mod.rs`, `tests/dialog/mod.rs`, `tests/panels/mod.rs`)이 단언한다. 주석에도 이름이 있다(`src/subview.rs`, `src/shell_subview.rs`, `src/shell_tabs.rs`). `src/subview.rs`의 `Subview`에 붙은 `#[expect(dead_code, reason = ...)]`는 본문이 그 필드를 읽으면 채워지지 않는 기대가 되어 경고가 된다. 이 꾸러미가 지운다. 범위 밖의 파일은 표지를 부르지 않는다(행 a0의 수용 9).
- **시험의 자리.** 사례 시험은 `tests/hbs_shell.rs`에 이미 이어진 폴더 넷(`subviews`, `dialog`, `keys3`, `panels`)과 소스 안 시험(`src/*.rs`)에 둔다. `tests/hbs_shell.rs`는 범위 밖이라 최상위 시험 모듈을 더할 수 없다(폴더 안에 파일을 더하는 것은 된다). 범위 밖의 시험(`tests/surface/**`, `tests/fixture/**`, `tests/support/**`의 시험, 그 밖의 폴더)은 고치지 않은 채 통과해야 한다. 그 가운데 `fixture/contract55.rs`의 `no_shell_key_is_a_key_ux_7_1_says_is_not_taken`은 `ux.md` 7.1절에서 머리 글 `**2단계 키 표에서 가져오지 않는 Zed의 키**` 뒤의 `| §`로 시작하는 줄을 모두 읽고, 그 줄의 둘째 칸에 셸의 고정 키가 없음을 본다.
- **키트는 바뀌지 않는다**(G OD-31 (a)). 대화 상자의 상자는 키트 `overlay_layer`(`hbs_ui.md` 46.19), 전환 띠의 단추는 키트 `Button`, 숨은 보기의 포커스는 키트 `restore_hidden_focus`, 그린 치수는 `hbs_ui`의 `UiMetrics`다(55.4, 55.5, 55.7). 키트가 필요한 것을 주지 않으면 `hbs_ui`를 고치지 않고 멈추고 보고한다.
- **셸은 도메인을 모른다**(G-23). 하위 보기, 대화 상자, 패널은 등록한 쪽이 고른 id, 이름, 불투명한 보기다. 키는 등록한 쪽의 명령을 돌린다(G-24, 55.3).
- **뷰의 규칙**(AGENTS 11절). render 안에서 계산하지 않는다. 보이지 않는 하위 보기는 그리지 않는다(paint되지 않는다). 유휴 폴링이 없다.
- **시험의 환경.** 창 없는 gpui 시험(`TestAppContext`)만 쓴다. 프로세스를 띄우지 않는다. 장비, COM, HID, 벤더 DLL, 네트워크를 열지 않고 TCP도 쓰지 않는다(ADR 0030 결정 3. 이 꾸러미는 N 계획 L-4의 루프백 목록 밖이다). 데스크톱 입력 합성, GUI 띄우기, 화면을 읽는 도구를 쓰지 않는다(AGENTS 4절). 눈으로 봐야 하는 것은 보고서의 "소유자 확인 필요"에 적는다. 파일이 필요하면 이 worktree의 `target\` 아래 scratch에서만 쓴다(TS-12).
- **하류.** `hbstudio`는 그대로 컴파일되고 시험을 통과해야 한다. 조립은 행 b2 전에는 하위 보기를 단 탭, 대화 상자, `activate_panel`을 쓰지 않는다. 셸의 오류를 받는 곳(`crates/hbstudio/src/text.rs`, `assembly_commands.rs`)은 나머지 갈래를 함께 받고, `assembly_tabs.rs`는 `SubviewChanged` 갈래를 아무것도 하지 않고 받는다. `hbstudio`의 파일을 고쳐야 하면 멈추고 보고한다.
- **`ux.md` 7.1절 끝**(판정 13절의 3). 참고서의 3단계 키 표 여섯(§19.5, §20.6, §21.4, §22.5, §23.4, §24.5)에서 가져오지 않는 Zed의 키를 7.1절 끝의 자리(2단계 S2-D3가 둔 표의 자리)에 적는다. 규칙은 지금 표의 머리 글과 같다: 키가 적혀 있고 hbstudio가 받지 않는 묶음이고, 키를 확인하지 못한 줄과 묶음이 없는 줄은 들지 않는다. 받는지 받지 않는지는 병합된 문서가 정한 것만 쓴다(`ux.md`, `hbs_shell.md` 55.12절, 그 밖의 계약 문서, 판정 1절의 1이 권고대로 받은 G 계획의 열린 결정). 셸의 키 몫은 55.3절의 넷뿐이다. 지금 표의 머리 글, 표의 칸과 줄의 꼴처럼 범위 밖의 시험이 고정한 글을 바꾸지 않는다. `ux.md`의 다른 절은 고치지 않는다(3절은 곁의 꾸러미가 고친다). `ux.md`를 읽는 크레이트의 시험은 gate가 고른다(`tools\README.md`의 "readers of changed files").
- **매니페스트.** 모든 `Cargo.toml`, `Cargo.lock`, `tools/policy/`를 고치지 않는다(ADR 0032 A의 2, G-27). 새 외부 크레이트는 없다. 간선이나 기능이 모자라면 멈추고 보고한다.
- **검토.** 별도 검토가 없다(G 계획 7.2절: G 꾸러미는 ADR 0026 결정 1의 목록 밖이다). 핵심 gate, 주도 세션의 인수 점검, 병합 뒤의 전체 gate, 단계 전체 검토(S3-R)로 병합한다.

## 범위 밖

- 네 키가 부를 명령의 등록, 하위 보기를 바꾸는 팔레트 명령(`보기: 원문`, `보기: 단계`, `보기: 다이어그램`), 실행 설정 화면·문제 패널·실행 패널의 내용(행 b1, b2, c2, d2와 그 물결). 원문 뷰가 하위 보기 하나로 서기(S3-G5a). `hbs_view_settings`의 글꼴 기록과 그것이 창에 닿는 조립의 시험(행 b2, S3-G5a).
- "안전 상태로"의 전용 키(4단계). 예약 키의 뜻(계속, 일시 정지, 중단점, Step Over, Step In).
- 키트 `hbs_ui`, `hbstudio`의 소스, `docs/interfaces/**`(`hbs_shell.md` 포함), 참고서, 설계, ADR, `ux.md`의 7.1절 끝 밖. 13.7·12.6절의 이름표 차이와 판정 13절의 2가 적은 낡은 글은 S3-D(3단계 끝 문서)의 몫이다.
- `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/hbs_shell.rs`, 매니페스트.
- 고칠 것이 보이면 고치지 않고 보고서의 "리드에게 요청"에 적는다.

## 수용 기준

1. **키**(55.3, 55.10의 "키"). 창 없는 시험에서: 등록한 쪽의 대화 상자가 떠 있는 동안 `F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`은 그 명령이 등록되어 있고 쓸 수 있어도 아무 명령도 돌리지 않는다. 명령의 검사가 쓸 수 없음에서 쓸 수 있음으로 바뀐 뒤에는 그 키가 그 명령을 한 번 돌린다. 대화 상자 안의 키트 입력 칸에 포커스가 있어도 앱의 뿌리 수준 키 묶음이 돈다. 수식 없는 `F5`, `F6`, `F9`, `F10`, `F11`은 여전히 아무 명령도 돌리지 않는다.
2. **하위 보기**(55.4, 55.10의 "하위 보기"). 하위 보기 셋을 단 문서 탭을 열면 첫 하위 보기만 그려지고, `frame().subview`가 그 탭과 그 하위 보기와 본문·전환 띠의 경계를 적고, 포커스가 그 보기에 있고, 사건은 `Opened`, `Activated`뿐이다. 띠의 단추를 포인터로 누르거나 키보드로 가서 고르거나 `set_subview`를 부르면 그 하위 보기만 그려지고, 포커스가 그리로 가고, 그 뒤에 `SubviewChanged`가 온다. 보이지 않던 하위 보기로 돌아오면 그 보기의 상태(입력의 글, 스크롤 자리)가 그대로다. 활성 하위 보기를 다시 고르면 포커스만 옮기고 사건이 없다. 활성이 아닌 탭의 `set_subview`는 `Activated` 뒤 `SubviewChanged`이고, 그 하위 보기가 이미 그 탭의 활성이면 `Activated`만이다. 층이 떠 있으면 `OverlayOpen`이고 아무것도 바뀌지 않는다. `set_subview`의 `UnknownTab` → `UnknownSubview`(하위 보기가 없는 탭 포함) → `OverlayOpen`과 `open_tab`의 `InvalidTitle` → `DuplicateId` → `DuplicateSubview`가 그 차례로 보이고, 오류면 아무것도 바뀌지 않는다. 하위 보기가 하나인 탭, 다른 탭에 갔다 돌아옴, 제목·저장 안 됨·닫기 확인이 하위 보기와 상관없음, 탭을 닫으면 하위 보기의 entity를 놓음(약한 handle이 죽음), 등록 패널이 활성일 때 `frame().subview`가 `None`임을 보는 시험이 있다. 하위 보기가 없는 탭의 1·2단계 시험은 고치지 않은 채 통과한다.
3. **대화 상자**(55.5, 55.10의 "대화 상자"). `open_dialog` 뒤 `overlay()`가 `Dialog { id }`이고, 등록한 쪽의 보기가 키트 상자 안에 그려지고, 포커스가 그 보기에 있다. 떠 있는 동안 앱의 뿌리 수준 키 묶음이 돌고, 탭 키·영역 키·메뉴 키·계약 48의 두 키·55.3의 네 키는 아무 일도 하지 않고, 팔레트의 키와 다른 층을 여는 메서드는 `OverlayOpen`이고, 바깥 누르기는 아무것도 하지 않고 아래에 닿지 않고, 셸은 `escape`를 받지 않고, 셸이 스스로 닫지 않는다. 다른 층이 떠 있으면 `open_dialog`는 `OverlayOpen`이다. `close_dialog` 뒤 포커스는 46.6절의 "층이 닫힐 때의 포커스"대로 간다(있던 곳, 떠 있는 동안 활성 항목이 바뀌었으면 그 항목). 떠 있지 않은 id와 다른 id의 `close_dialog`는 `DialogNotShown`이고 대화 상자가 그대로 떠 있다. 창 닫기는 48.6절의 2대로다.
4. **패널 보이기**(55.6, 55.10의 "패널"). `activate_panel(id, true)`는 닫힌 영역을 열고, 그 패널을 그 영역의 활성으로 하고, 포커스를 그 영역에 주고, `LayoutChanged`를 하나 보낸다. 열린 영역의 다른 패널, 이미 활성인 패널(바뀜과 사건 없이 포커스만), `focus`가 거짓(포커스 그대로), 문서 탭이 활성일 때 가운데 영역의 패널(그 패널 항목이 활성이고 활성 이력의 끝), 공간이 모자라 숨은 영역(열린 채 숨고 포커스 그대로)이 55.6절대로다. 모르는 id는 `UnknownPanel`, 층이 떠 있으면 `OverlayOpen`, 둘 다면 `UnknownPanel`이고, 오류면 아무것도 바뀌지 않는다.
5. **그린 치수**(55.7). 첫 render 전 `ShellFrame::metrics`는 `None`이고, 첫 render 뒤 그린 치수이고, 모양의 글꼴 크기를 바꾸면 다음 기록이 그 크기와 그로부터의 rem이다.
6. **표지**(판정 13절의 6). `crates/hbs_shell`의 어느 `.rs` 파일에도(주석 포함) `NotInThisStage`가 없고, `src/subview.rs`에 `#[expect(dead_code)]`가 없다. 행 a0의 표지 시험 셋은 위 사례의 시험으로 바뀌었다.
7. **`ux.md` 7.1절 끝**(판정 13절의 3). 참고서 §19.5, §20.6, §21.4, §22.5, §23.4, §24.5의 표에서 키가 적혀 있고 병합된 문서가 hbstudio가 받지 않는다고 정한 묶음이 7.1절 끝에 표의 꼴로 있고, 줄마다 그것을 정한 문서가 적혀 있다. 셸의 고정 키는 그 가운데 없다. 줄마다 그 키와 동작이 인용한 참고서 표의 줄에 있다는 근거 시험이 핵심 gate에서 돈다. `ux.md`를 읽는 모든 크레이트의 시험이 고치지 않은 채 통과한다.
8. 범위 밖의 `hbs_shell` 시험과 표지 시험 셋 밖의 기존 시험이 고치지 않은 채 통과한다. 하류 `hbstudio`가 고치지 않은 채 컴파일되고 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 55절, `ux.md`, 참고서가 정하지 않은 동작, 포커스의 자리, 사건의 차례, 보이는 낱말을 만나면 지어내지 않고 보고한다. 예: 대화 상자가 떠 있는 동안 포커스가 있던 탭이 닫혔을 때 `close_dialog` 뒤의 포커스가 46.6절로 정해지지 않으면 보고한다.
- 사례가 55.2절의 공개 표면으로 서지 않으면(새 공개 항목, 갈래, 필드가 필요하면) 표면을 넓히지 않고 멈추고 보고한다(계약 변경이다).
- 키트가 필요한 것(고른 단추의 모양, 상자의 자리, 숨은 보기의 포커스 되돌림)을 주지 않으면 `hbs_ui`를 고치지 않고 보고한다.
- `ux.md` 7.1절 끝: 받는지 받지 않는지를 정한 병합된 문서가 없는 키(그 화면의 계약 56~58과 조립 3·4부가 아직 정하지 않은 것)는 표에 넣지 않고, 키, 참고서의 절, 그 화면을 정할 계약을 보고서에 목록으로 적는다. "받지 않음"을 지어내지 않는다.
- 범위 밖의 시험이나 `ux.md`를 읽는 시험이 고정한 글을 바꿔야 하면 바꾸지 않고 멈추고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-GS\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 보고서에 더 적는 것:
  - 새 시험마다 그것이 잡는 변이 하나(별도 검토가 없어 인수 점검이 읽는다).
  - 55절이 정하지 않아 이 꾸러미가 정한 것과 그 까닭, [출발점]. 소유자 화면 확인표 2차(부록 V 4.11절)의 "하위 보기"와 "키" 칸에 올릴 것, 그 가운데 이 꾸러미로 앱에서 처음 볼 수 있게 된 것(조립이 아직 쓰지 않아 없으면 "없음").
  - 표지를 없애 거짓이 된 `hbs_shell.md`의 줄(55.2절의 표지 갈래, 55.9절의 표와 글, 55.10절의 "행 a0의 표지 시험" 같은 것). 고치지 않고 위치만 적는다.
  - `ux.md` 7.1절 끝에 넣은 줄과 그 근거 문서, 넣지 않은 3단계 키의 목록(위 추측 금지).
- gpui 빌드는 느리다. 고치는 동안에는 `.\tools\cargo.ps1 check -p hbs_shell --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

## 주도 세션의 결정 (띄우기 전, 앞의 글보다 앞선다)

`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 15절. 자기 크레이트의 설명 문서(`docs/interfaces/hbs_shell.md`)를 범위에 가진다. 고칠 수 있는 것은 셋뿐이다: 본문을 채워 거짓이 된 표지·단계 상태의 문장, 계약이 자리를 남긴 곳에서 이 꾸러미가 정한 읽기, 시험 목록. 계약의 규칙은 바꾸지 않는다. `ux.md` 7.1절 끝의 표는 이 꾸러미의 몫이 아니다(S3-D로 옮겼다). `ux.md`를 고치지 않는다.

# ADR 0049: 창의 바깥 모서리도 각지다

앱이 여는 창의 바깥 모서리가 Windows 11에서 왜 각진지, 그것을 어디서 어떻게 주는지, 그 호출이 실패하거나 Windows 10처럼 그 속성을 모르는 OS에서 어떻게 되는지 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 구현은 꾸러미 WIN-CORNER | 2026-11-29 | 소유자(답), 주도 세션(판단 1~5), 꾸러미 WIN-CORNER의 구현 에이전트(버전 확인을 두지 않음, 판단 3이 맡겼다) | 주도 세션의 물음에 소유자의 답(2026-11-29). 꾸러미 WIN-CORNER의 지시(`brief.md`) "판단" 1~5 |

## 맥락

- 앱이 그리는 상자의 모서리는 각지다([ADR 0046](0046-square-corners.md), [`ux.md` 9절](../spec/ux.md#9-스타일-기준)의 「간격과 모양」).
- 창 자체의 바깥 모서리는 앱이 그리지 않는다. Windows 11의 창 관리자(DWM)가 창을 둥글게 그린다.
  - Windows 10의 창은 원래 각지다.
  - Windows 11에서도 최대화하거나 화면 가장자리에 붙인 창은 각지다. Microsoft 문서 ["Apply rounded corners in desktop apps"](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-rounded-corners)의 글: "By design, apps are not rounded when maximized, snapped, running in a Virtual Machine (VM), running in an Azure Virtual Desktop (AVD) session, or running as a Windows Defender Application Guard (WDAG) window."
- 고정한 gpui의 Windows 창 코드(`gpui_windows`의 `util.rs`, `window.rs`)도 DWM 창 속성을 준다(어두운 제목줄, 배경 재질). 모서리 속성을 주는 자리는 없다.
- 실제 창을 여는 제품 코드는 조립(`hbstudio`)의 두 곳이었다: 주 창과 둘째 창(설정 창). 다른 크레이트가 창을 여는 곳은 시험 코드뿐이다.
- 주도 세션이 물었다: 창의 바깥 모서리도 각지게 할지. 주도 세션이 적은 제안은 "앱이 창을 만들 때 DWM 창 속성 하나(모서리를 둥글게 하지 않음)를 준다. 창마다 Win32 호출 하나이고, 의존성 `windows` 크레이트에 기능 하나를 더한다"였다.
- 소유자의 답(2026-11-29, 말 그대로): "각지게(권장)".

## 결정

1. **앱이 여는 모든 창의 바깥 모서리를 둥글게 하지 않는다.** 창을 만들 때 그 창의 DWM 속성 `DWMWA_WINDOW_CORNER_PREFERENCE`(값 33)를 `DWMWCP_DONOTROUND`(값 1, Microsoft 문서의 "Never round window corners")로 준다. 창마다 `DwmSetWindowAttribute` 호출 하나다.
2. **한 곳에서.** 제품 코드에서 창을 여는 자리는 `crates/hbstudio/src/app_window.rs`의 `open` 하나다. gpui의 `App::open_window`를 부르는 곳은 거기뿐이고, 주 창과 설정 창이 그것을 지난다. 창이 더 생겨도 같은 곳을 지난다.
3. **모양만 바꾼다.** 바꾸는 것은 그 속성 하나다. 창의 크기, 테두리, 그림자, 제목줄, 배경, 색은 그대로다. 창을 앞으로 가져오거나, 보이거나, 숨기는 호출은 없다(`tools/policy/layers.json`의 `api` 규칙 `no-window-control`).
4. **이름 붙은 예외: 결과를 보지 않고 창을 연다.** 이 속성은 창의 모양일 뿐이고 사람이 판단하는 상태가 아니다. 그래서 호출이 거절되어도 창은 열리고, 그 결과는 알림도, 창을 열지 않을 까닭도 아니다. 창에 Win32 핸들이 없으면(gpui의 시험 플랫폼) 그 창에는 묻지 않는다.
5. **버전 확인은 두지 않는다.** OS의 판을 보지 않고 늘 묻는다.

## 근거

- 소유자의 답이다. ADR 0046과 같은 결이다: 소유자의 2026-11-28 지시("카드나 박스 같은 곳에 둥근 모서리 디자인은 지양하면 좋겠어. ai 느낌이 많이 나고 올드해보려")로 앱 안의 상자가 모두 각졌고, 바깥 모서리만 둥글면 각진 화면의 테두리만 둥글다.
- 결정 2: ADR 0046의 결정 4와 같은 까닭이다. 한 곳에서 주면 새 창도 같은 모양을 갖는다.
- 결정 4: 정직성 규칙(`AGENTS.md` 2절)은 사람이 판단하는 값과 상태를 위한 것이다. 창의 모서리는 그런 값이 아니다. 결과를 알림으로 보이면 속성을 모르는 OS에서 창을 열 때마다 사람이 할 수 있는 일이 없는 알림이 생긴다.
- 결정 5: 속성을 모르는 OS에서 이 호출이 거절되든 무시되든, 창은 DWM이 그리는 모서리로 열리고 그 모서리는 Windows 10에서 원래 각지다. 판을 본다고 사람이 보는 것이 달라지지 않는다. 판을 보려면 Win32 호출이 하나 더 들고, 코드가 빌드 번호(22000)를 따로 쥔다. 틀릴 수 있는 둘째 길이다.
- 고르지 않은 안은 지시에 적혀 있지 않다.

## 결과

- **호출의 자리.** `crates/hbstudio/src/app_window.rs`.
  - `open`이 gpui의 `App::open_window`를 부르고, 그 root view를 짓는 함수 안에서 view를 짓기 전에(그래서 첫 그림 전에) `corners::square`를 부른다. 주 창(`Assembly::open_main_window`)과 설정 창(`Assembly::open_settings_window`, 둘 다 `crates/hbstudio/src/assembly_window.rs`)이 `open`으로 연다.
  - `corners::square`는 창의 `raw-window-handle` 핸들이 Win32 핸들일 때만 `DwmSetWindowAttribute`를 부른다. `unsafe`는 그 호출 하나이고 안전 근거가 주석에 있다. 결과는 셋이다: `Asked`(DWM이 받음), `NoWin32Window`(Win32 핸들이 없어 묻지 않음), `Refused`(DWM이 거절함). `open`은 그 결과를 보지 않는다(결정 4).
  - Windows가 아닌 대상에서는 `corners` 모듈이 컴파일되지 않는다. 창은 그대로 열린다.
- **Windows 10에서의 동작.** Microsoft 문서([`DWMWINDOWATTRIBUTE`](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute))는 이 속성을 "supported starting with Windows 11 Build 22000"이라고 적는다. 그보다 앞선 OS가 이 호출을 거절하는지 무시하는지는 그 문서에 없고, 이 꾸러미는 Windows 10에서 확인하지 않았다. 어느 쪽이든 창은 열리고 DWM이 그리는 모서리를 갖는다. Windows 10의 창 모서리는 원래 각지다.
- **최대화와 화면 가장자리.** Windows 11은 최대화하거나 붙인 창을 원래 둥글게 그리지 않는다(맥락). 속성은 창을 만들 때 한 번 주고 다시 주지 않는다. 복원한 뒤에도 각진지는 아래의 소유자 확인 항목이다.
- **시험.** 창 없는 시험에는 Win32 창이 없다. 시험이 보는 것은 셋이다.
  - `crates/hbstudio/tests/win_corner/mod.rs`: `crates/hbstudio/src/` 아래의 `.rs`에서 gpui의 `open_window` 호출은 `app_window.rs`의 하나뿐이다.
  - `crates/hbstudio/src/app_window.rs`의 단위 시험: 주는 속성과 값이 33과 1이고 값의 크기가 4바이트다(손으로 적은 `dwmapi.h`의 값). Win32 핸들이 없는 창도 `open`으로 열리고, 그 창에는 묻지 않는다(`NoWin32Window`).
  - 실제 모양은 소유자 확인표에 오른다: Windows 11에서 주 창과 설정 창의 바깥 모서리가 각진지, 최대화했다가 복원한 뒤와 화면 가장자리에 붙였다가 뗀 뒤에도 그런지. Windows 10에서 두 창이 전과 같이 열리는지.
- **의존.** `hbstudio`의 Windows 대상 의존 `windows`(=0.62.2, 기능 `Win32_Foundation`, `Win32_Graphics_Dwm`)와 `raw-window-handle`(=0.6.2, gpui의 그래프가 이미 고정한 판). `Cargo.lock`의 바뀜은 `hbstudio`의 의존 목록 두 줄뿐이다. [의존성 대장](../architecture/dependencies.md) 1장.
- **문서.** [`ux.md` 9절](../spec/ux.md#9-스타일-기준)의 모서리 [요구], [`hbstudio.md`](../interfaces/hbstudio.md)의 「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」, 의존성 대장 1장의 `windows`와 `raw-window-handle` 행.

## 대체하는 기록

- 없음. ADR 0046이 정한 것은 앱이 그리는 상자의 모서리이고, 이 기록은 OS가 그리는 창의 바깥 모서리를 같은 결로 더한다. ADR 0046의 나머지(둥근 채 남는 점 표시와 아이콘, 토글)는 그대로다.

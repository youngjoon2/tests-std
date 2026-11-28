# WIN-CORNER 보고
- rev: 19 | package: WIN-CORNER | status: done
- branch: pkg/WIN-CORNER | commit: eeb5ace51bc1ab047b2025a0ffc96f05cafa6b6b | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더의 `report.md` 쓰기를 막았다. 보고 본문 전체를 여기에 싣는다.)

## 변경 요약

- **창을 여는 한 곳.** 새 모듈 `crates/hbstudio/src/app_window.rs`를 더했다. 크레이트 안 모듈이고 `lib.rs`가 `mod app_window;`로 들인다.
  - `open(cx, options, build)`는 제품 코드에서 gpui의 `App::open_window`를 부르는 유일한 자리다. root view를 짓는 함수 안에서 `build` 전에, 그래서 gpui의 첫 그림 전에 `corners::square(window)`를 부른다. 그 결과는 보지 않고 `build`로 이어간다. 이것이 ADR 0049의 이름 붙은 예외다.
  - `corners` 모듈은 `#[cfg(windows)]`이다. 상수는 셋이다: `ATTRIBUTE = DWMWA_WINDOW_CORNER_PREFERENCE`, `PREFERENCE = DWMWCP_DONOTROUND`, `PREFERENCE_BYTES = size_of::<DWM_WINDOW_CORNER_PREFERENCE>()`.
  - `square(window) -> Corners`는 `raw_window_handle::HasWindowHandle`로 얻은 핸들이 `RawWindowHandle::Win32`일 때만 `DwmSetWindowAttribute`를 부른다. `unsafe`는 그 호출 하나이고 안전 근거를 주석으로 달았다. 결과는 `Asked`, `NoWin32Window`, `Refused` 셋이다.
- **두 자리를 옮김.** `crates/hbstudio/src/assembly_window.rs`의 주 창(`open_main_window`)과 설정 창(`open_settings_window`)이 이제 `cx.open_window` 대신 `crate::app_window::open`으로 열린다. 닫힘(closure)의 내용과 그 뒤의 처리는 그대로다.
- **의존.** `crates/hbstudio/Cargo.toml`의 `[target.'cfg(windows)'.dependencies]`에 둘을 더했다.
  - `windows = { version = "=0.62.2", features = ["Win32_Foundation", "Win32_Graphics_Dwm"] }`
  - `raw-window-handle = "=0.6.2"`
  - `Cargo.lock`의 바뀜은 `hbstudio` 의존 목록의 두 줄뿐이다(수용 기준 3).
- **시험.** 통합 시험 모듈 `crates/hbstudio/tests/win_corner/mod.rs`를 더했다(`tests/hbstudio.rs`에 `mod win_corner;`). `app_window.rs`에는 단위 시험 둘이 있다.
- **문서.**
  - `docs/adr/0049-square-window-corners.md`(새 파일)
  - `docs/spec/ux.md` 9절 「간격과 모양」: [요구] 한 단락
  - `docs/interfaces/hbstudio.md`: 머리의 외부 크레이트 글, 49.1 표의 행, 49.15 보장 한 줄, 49.16의 시험 모듈 수(마흔셋에서 마흔넷)와 `win_corner` 행, 새 절 「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」
  - `docs/architecture/dependencies.md`: `windows` 행에 `hbstudio`, 기능 규칙의 용도, 새 `raw-window-handle` 행, 3장의 "gpui를 쓰는 데 더 필요한 크레이트" 행

## 수용 기준별 근거

1. **창을 여는 모든 자리가 한 곳을 지나고, 그것을 보는 자동 검사가 있다.**
   - 제품 코드(`crates/hbstudio/src/` 아래의 모든 `.rs`: 라이브러리, 실행 파일, fixture)에서 `open_window(`는 `app_window.rs`의 한 곳뿐이다.
   - 시험 `win_corner::every_window_the_product_opens_goes_through_the_one_place_that_squares_its_corners`가 실행 때 `src/`를 훑는다. `open_window(` 호출의 (파일, 수) 목록이 정확히 `[("app_window.rs", 1)]`인지 본다.
   - **잡는 변이:** 설정 창이나 새 창을 `app_window::open` 대신 `cx.open_window(WindowOptions::default(), …)`로 되돌리면 목록에 `assembly_window.rs`가 들어 시험이 실패한다.
   - 다른 크레이트(`hbs_ui`, `hbs_shell`, 뷰)의 `open_window`/`add_window`는 모두 `#[cfg(test)]` 모듈, `*_tests.rs`, `tests/` 안에 있다. grep으로 확인했다. 제품 창은 조립의 두 곳뿐이다.
2. **준 속성이 "둥글게 하지 않음"임을 보는 값의 시험이 있다.**
   - `app_window::tests::the_request_asks_dwm_never_to_round_the_corners`: `ATTRIBUTE.0 == 33`, `PREFERENCE.0 == 1`, `PREFERENCE_BYTES == 4`를 본다.
   - 기대값은 Microsoft `dwmapi.h`의 값을 손으로 적은 것이다: `DWMWA_WINDOW_CORNER_PREFERENCE = 33`, `DWMWCP_DONOTROUND = 1`. Microsoft Learn의 "Apply rounded corners in desktop apps"가 이 열거를 옮겨 싣는다.
   - 호출도 같은 상수를 쓴다: `DwmSetWindowAttribute(hwnd, ATTRIBUTE, &preference, PREFERENCE_BYTES)`, `preference = PREFERENCE`.
   - **잡는 변이:** 값을 `DWMWCP_DEFAULT`(0), `DWMWCP_ROUND`(2), `DWMWCP_ROUNDSMALL`(3)로 바꿈. 속성을 옆의 `DWMWA_BORDER_COLOR`(34)로 바꿈. 값의 크기를 틀림.
   - 덧붙인 시험 `app_window::tests::a_window_without_a_win32_handle_opens_and_is_left_alone`(`#[gpui::test]`): Win32 핸들이 없는 시험 플랫폼의 창이 `open`으로 열리고, root view가 있고, `square`가 `NoWin32Window`를 돌려준다.
   - **잡는 변이:**
     - 묻지 못한 창을 열지 않거나 view를 짓지 않는 `open`.
     - 핸들이 없을 때 다른 핸들(널 `HWND`)로 DWM에 묻는 대체 길. 이 변이는 실제로 넣어 돌렸고, `left: Refused, right: NoWin32Window`로 실패함을 확인한 뒤 되돌렸다.
3. **`Cargo.lock`의 바뀜이 판단 1의 둘뿐이다.**
   - 확인 방법: `git diff ea7c27f9 eeb5ace5 -- Cargo.lock`. 전체 차이는 아래와 같다.
   ```diff
   @@ -2785,6 +2785,8 @@ dependencies = [
     "hbs_view_steps",
     "hbs_view_welcome",
     "hbs_workspace",
   + "raw-window-handle",
   + "windows 0.62.2",
    ]
   ```
   - 새 `[[package]]`는 없다. `raw-window-handle` 0.6.2와 `windows` 0.62.2는 gpui 그래프로 이미 lock에 있었다.
   - lock에 `windows`가 0.57.0, 0.61.3, 0.62.2 셋이라 줄에 판이 붙는다.
4. **ADR 0049와 문서.**
   - 목표 2(ADR 0049): 소유자의 답("각지게(권장)") 그대로, 결정 1~5, 근거(ADR 0046과 같은 결, 2026-11-28 지시의 말), 결과를 적었다. 결과에는 호출과 그 자리, 실패의 다룸, Windows 10에서의 동작, 최대화와 화면 가장자리, 시험, 소유자 확인 항목, 의존, 문서가 들었다.
   - 색인 `docs/adr/README.md`는 지시대로 고치지 않았다.
   - 목표 3: `ux.md` 9절, `hbstudio.md`, `dependencies.md`를 고쳤다(변경 요약).
   - 상대 링크: 고친 네 문서의 모든 상대 링크와 절 앵커를 `<세션 scratchpad>\WIN-CORNER\links.py`로 대조했다(저장소 밖). 빠진 파일과 앵커는 0이다. 대조한 대상: `../spec/ux.md#9-스타일-기준`, `../adr/0049-square-window-corners.md`, `0046-square-corners.md`, `../interfaces/hbstudio.md`, `../architecture/dependencies.md`.
   - 바깥 링크는 Microsoft Learn 두 쪽이다.
5. **핵심 gate PASS, release 빌드.**
   - gate 출력은 아래 「gate 출력」에 있다.
   - `.\tools\cargo.ps1 build --release -p hbstudio`: `Finished release profile [optimized] target(s) in 6m 18s`, 끝 코드 0. 커밋 eeb5ace와 같은 트리에서 돌았다.
6. **소유자 확인 항목.** 화면을 띄우거나 읽지 않았으므로 모두 "소유자 확인 필요"다.
   - Windows 11에서 주 창의 바깥 네 모서리가 각진지.
   - Windows 11에서 설정 창(`Ctrl+,`)의 바깥 모서리가 각진지.
   - 두 창을 최대화했다가 복원한 뒤에도, 화면 가장자리에 붙였다가(snap) 뗀 뒤에도 각진지.
   - 창의 크기, 테두리, 그림자, 제목줄, 배경, 색이 전과 같은지. 바꾼 것은 모서리 속성 하나다.
   - Windows 10 PC가 있으면: 두 창이 전과 같이 열리는지.

## 설계 결정과 이유

- **자리를 창을 여는 함수 하나로 둠.** 속성을 주는 함수만 두면 새 창을 여는 자리가 그것을 부르는 것을 잊을 수 있다. 그래서 gpui의 `App::open_window`를 감싼 `open` 하나를 두고 그 안에서 속성을 준다. "한 곳을 지난다"는 소스 훑기 시험이 지킨다: gpui의 `open_window` 호출이 그 파일에만 있다.
- **build 닫힘 안에서 줌.** gpui의 `App::open_window`는 플랫폼 창(HWND)을 만들고, root view의 builder를 부르고, 그 뒤에 첫 `draw`를 한다. builder 안이 앱이 창을 처음 쥐는 때이고 첫 그림 전이다. 열린 뒤 `handle.update`로 주는 것보다 이르다.
- **핸들은 `raw-window-handle`의 트레이트로 얻음.** gpui `Window`의 고유 메서드 `window_handle()`(`AnyWindowHandle`을 돌려준다)와 트레이트 메서드의 이름이 겹친다. 그래서 `HasWindowHandle::window_handle(window)`로 부른다. 핸들이 `Err`이거나(gpui 시험 플랫폼은 `HandleError::NotSupported`) Win32가 아니면 묻지 않는다.
- **결과 값을 둔 까닭.**
  - `open`은 결과를 보지 않는다(이름 붙은 예외). `square`가 그래도 `Corners`를 돌려주는 것은 시험 플랫폼에서 "묻지 않음"을 볼 수 있게 하려는 것이다.
  - 세 갈래 모두 필드가 없어서 쓰지 않는 필드가 없다.
  - `Refused`는 `windows::core::Error`를 버린다. 그 값을 쓸 곳이 없고(알림이 아니다), 그것이 ADR 0049가 이름 붙인 예외다.
- **버전 확인을 두지 않음** (판단 3이 맡긴 것).
  - Microsoft 문서(`DWMWINDOWATTRIBUTE`)는 이 속성이 "supported starting with Windows 11 Build 22000"이라고만 적는다. 그 전 OS가 이 호출을 거절하는지 무시하는지는 적지 않았고, 이 꾸러미도 Windows 10에서 확인하지 않았다.
  - 어느 쪽이든 창은 DWM이 그리는 모서리로 열리고, Windows 10의 창 모서리는 원래 각지다.
  - 판을 보려면 Win32 호출이 하나 더 들고(빌드 번호 묻기, 또 하나의 `unsafe`나 `Wdk` 기능), 코드가 빌드 번호(22000)를 따로 쥐어야 한다. 사람이 보는 것은 같으므로 두지 않았다.
  - 코드 주석(`app_window.rs` 머리), ADR 0049의 결정 5와 결과, `hbstudio.md`의 새 절이 같은 말로 적는다.
- **두 의존 모두 Windows 대상 의존.**
  - `raw-window-handle`을 쓰는 코드도 `#[cfg(windows)]` 모듈 안에만 있어서 둘 다 `[target.'cfg(windows)'.dependencies]`에 두었다.
  - Windows가 아닌 대상에서는 `corners`가 컴파일되지 않고 `open`은 그대로 창을 연다. 대체 길도 빈 함수도 없다.
  - `Win32_Foundation`은 `Win32_Graphics_Dwm`이 `Win32`를 거쳐 이미 켜지만, 코드가 `windows::Win32::Foundation::HWND`를 직접 부르므로 매니페스트에 적었다. 기능 목록의 원천은 매니페스트다.
- **시험의 자리.**
  - 값의 시험과 시험 플랫폼의 창 시험은 크레이트 안 항목을 보므로 `app_window.rs`의 `#[cfg(all(test, windows))]` 단위 시험이다.
  - 소스 훑기는 `tests/win_corner`에 두었다. `src` 밖에 있어야 시험의 글(`"open_window("`)이 훑기에 들지 않는다. 앞선 예(`tests/fx_newprj/palette.rs`의 `sources`)와 같은 꼴이다.
- **모양만 바꿈.**
  - 호출은 `DwmSetWindowAttribute` 하나다. `no-window-control`의 이름(`ShowWindow`, `SetForegroundWindow` 같은 것)은 쓰지 않는다.
  - `<cargo git checkout>`에 있는 고정 gpui의 Windows 코드(`gpui_windows`, Apache-2.0)는 읽기만 했고 옮긴 코드는 없다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbstudio]; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2181 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 446 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
> cargo test -j 2 -p hbstudio -p hbs_schema -p hbs_shell -p hbs_ui -p hbs_view_diagram -p hbs_view_explorer -p hbs_view_problems -p hbs_view_settings -p hbs_view_source -p hbs_workspace -p hbs_bench --all-features --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1m 08s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 새 시험 셋이 그 실행에 들었다.
  - `app_window::tests::the_request_asks_dwm_never_to_round_the_corners ... ok`
  - `app_window::tests::a_window_without_a_win32_handle_opens_and_is_left_alone ... ok`
  - `win_corner::every_window_the_product_opens_goes_through_the_one_place_that_squares_its_corners ... ok`
- gate는 커밋 직전의 트리에서 돌았다. 커밋 eeb5ace는 그 트리 그대로다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- 창의 실제 모양은 창 없는 시험이 볼 수 없다(시험 플랫폼에는 Win32 창이 없다). 수용 기준 6의 소유자 확인 항목이 남는다.
- Windows 10에서 이 호출이 거절되는지 무시되는지는 확인하지 않았다. 그 PC가 없고 문서도 적지 않는다. 동작은 어느 쪽이든 같다: 창이 열리고 모서리는 원래 각지다.
- 시스템 대화 상자(경로 창, gpui의 네이티브 물음)는 앱이 여는 창이 아니라서 이 속성을 받지 않는다. 그 모서리는 OS가 정한다.
- 소스 훑기는 `hbstudio`의 `src/`만 본다. 키트, 셸, 뷰 크레이트는 `hbstudio`에 의존할 수 없어 `app_window::open`을 부를 수 없다. 지금 그 크레이트들의 제품 코드에는 창을 여는 곳이 없다(수용 기준 1의 grep). 나중에 그쪽에 창이 생기면 이 훑기는 보지 못한다.
- 핵심 gate는 선택된 크레이트만 돌렸다. `Cargo.lock`이 바뀌었으므로 병합 때 전체 gate가 나머지를 본다(gate의 Note).

## 의존성과 lock 변경

- `crates/hbstudio/Cargo.toml`: Windows 대상 의존 둘을 더했다. 판단 1의 승인 그대로이고 그 밖의 크레이트는 없다.
  - `windows`(=0.62.2, 기능 `Win32_Foundation`, `Win32_Graphics_Dwm`)
  - `raw-window-handle`(=0.6.2, 기본 기능, MIT OR Apache-2.0 OR Zlib)
- 뿌리 `Cargo.toml`은 바꾸지 않았다. 다른 크레이트처럼 판을 크레이트 매니페스트에 직접 적었다.
- `Cargo.lock`: `hbstudio` 항목의 두 줄 `"raw-window-handle"`, `"windows 0.62.2"`뿐이다(수용 기준 3의 차이). Windows 그래프에 새 패키지가 들지 않았다. gate의 dependencies 단계(cargo-deny 라이선스·출처)가 통과했다.

## 리드에게 요청

1. `docs/adr/README.md` 색인에 ADR 0049의 줄을 더해 주십시오(지시대로 주도 세션의 몫이다).
2. 코드 지도 `docs/architecture/code-map/app.md`의 `hbstudio` 절이 낡았다. 범위 밖이라 고치지 않았다. 낡은 곳은 아래와 같다.
   - 크레이트 표의 "파일 45개": 이제 46개다. `.rs` 수와 줄 수도 바뀌었다.
   - 의존 단락의 "외부 `gpui`, `gpui_platform`": Windows 대상 `windows`, `raw-window-handle`이 더해졌다.
   - 파일 표에 `app_window.rs` 행이 없다(창을 여는 한 곳과 DWM 모서리 속성, 대표 `open`, `corners::square`).
   - `assembly_window.rs` 행의 "주 창을 연다(`Shell::new`)": `app_window::open`을 거친다는 말이 빠졌다.
   - 「주의」: 크레이트 안 `unsafe` 하나(`DwmSetWindowAttribute`)에 대한 말이 없다.
   - 「시험」의 "폴더 마흔셋": 이제 마흔넷이고, 시험 목록에 `win_corner`가 없다.
3. 수용 기준 6의 항목을 소유자 확인표에 올려 주십시오. 이 꾸러미는 `ux.md` 12절의 목록을 고치지 않았다. ADR 0046도 같은 식으로 "소유자 확인표에 오른다"고만 적었다.

REPORT WIN-CORNER eeb5ace51bc1ab047b2025a0ffc96f05cafa6b6b gate=PASS

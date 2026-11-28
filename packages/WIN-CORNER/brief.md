# WIN-CORNER 앱 창의 바깥 모서리도 각지게 (소유자 결정, 조립, G)

## 문제

앱이 그리는 상자의 모서리는 각지다(ADR 0046, `docs/spec/ux.md` 9절 [요구]). 그러나 창 자체의 바깥 모서리는 Windows 11의 창 관리자(DWM)가 둥글게 그린다. Windows 10은 원래 각지다. 최대화하거나 화면 가장자리에 붙인 창은 Windows 11에서도 각지다.

주도 세션이 물었고 소유자가 답했다(2026-11-29): 창의 바깥 모서리를 "각지게(권장)". 주도 세션이 적은 제안은 이렇다: 앱이 창을 만들 때 DWM 창 속성 하나(모서리를 둥글게 하지 않음)를 준다. 창마다 Win32 호출 하나이고, 의존성 `windows` 크레이트에 기능 하나를 더한다.

확인된 사실(기준 커밋의 트리와 고정한 gpui):

- 실제 창을 여는 제품 코드는 조립 `crates/hbstudio/src/assembly_window.rs`의 `cx.open_window` 두 곳이다(주 창과 둘째 창). 다른 `open_window`는 시험 코드다.
- gpui의 `Window`는 `raw_window_handle::HasWindowHandle`을 구현한다(고정한 gpui의 `crates/gpui/src/window.rs`). gpui는 `raw-window-handle`을 다시 내보내지 않는다. `Cargo.lock`에는 `raw-window-handle` 0.6.2가 이미 있다(gpui 그래프).
- gpui의 Windows 창 코드도 `DwmSetWindowAttribute`를 부른다(`gpui_windows`의 `util.rs`, `window.rs`). 모서리 속성을 주는 자리는 없다.
- `hbstudio`는 `tools/policy/layers.json`에서 `layer: exe`다. `docs/architecture/dependencies.md`의 `windows` 행은 "Win32 호출이 필요한 IO·모델·실행 파일 크레이트"에 허락한다. `api` 규칙 `no-window-control`이 금지하는 이름(`SetForegroundWindow`, `ShowWindow` 등)에 DWM 속성 호출은 없다.

## 목표

1. 앱이 여는 모든 창(주 창과 둘째 창)이 Windows 11에서 바깥 모서리를 둥글게 그리지 않도록 창을 만들 때 그 창의 DWM 모서리 속성을 준다. 창을 여는 자리가 더 생겨도 같은 한 곳을 지나게 한다.
2. 결정 기록 `docs/adr/0049-square-window-corners.md`를 쓴다: 소유자의 답 그대로, 결정, 근거(ADR 0046과 같은 결, 소유자의 2026-11-28 지시), 결과(호출과 그 실패의 다룸, Windows 10에서의 동작, 눈으로 볼 확인). 색인 `docs/adr/README.md`의 줄은 주도 세션이 더한다(같은 때 다른 꾸러미가 결정 기록을 쓴다).
3. `docs/spec/ux.md` 9절의 모서리 [요구]에 창의 바깥 모서리를 더한다(ADR 0049로 링크). `docs/interfaces/hbstudio.md`에 그 호출의 자리와 보장을 적는다. `docs/architecture/dependencies.md`의 `windows` 행(`hbstudio`가 켜는 기능)과 새 의존 `raw-window-handle`의 행을 더한다.

## 판단 (주도 세션)

1. **의존성 승인.** `hbstudio`에 `windows`(=0.62.2, 기존 판 그대로)를 Windows 대상 의존으로 더하고 이 호출에 드는 기능만 켠다(DWM과, 필요하면 `Win32_Foundation`). `raw-window-handle`(=0.6.2, lock에 이미 있는 판, MIT OR Apache-2.0 OR Zlib)을 더한다. 그 밖의 크레이트를 더하지 않는다. `Cargo.lock`의 바뀜은 이 두 의존의 줄뿐이어야 한다.
2. **unsafe는 그 호출 하나다.** 호출마다 안전 근거를 주석으로 적는다. 창 핸들이 Win32 핸들이 아니면(다른 플랫폼) 그 창에는 하지 않는다.
3. **실패의 다룸.** 이 속성은 창의 모양일 뿐이고, 사람이 판단하는 상태(정직성 규칙 2절의 값)가 아니다. 호출이 실패해도 창은 연다. 그 다룸을 ADR 0049에 이름 붙은 예외로 적는다. Windows 10처럼 그 속성을 모르는 OS에서 어떻게 되는지를 코드와 문서가 같은 말로 한다. 버전 확인을 둘지는 네가 정하고 이유를 적는다.
4. **모양만 바꾼다.** 창의 크기, 테두리, 그림자, 제목줄, 배경, 색은 바꾸지 않는다. 창을 앞으로 가져오거나 보이거나 숨기는 호출을 하지 않는다(`no-window-control`).
5. **확인.** 화면을 띄우거나 읽지 않는다(AGENTS.md 4절). 창 없는 시험은 Win32 창이 없으므로, 자동으로 볼 수 있는 것(창을 여는 모든 제품 자리가 그 한 곳을 지나는지, 속성 값이 "둥글게 하지 않음"인지 같은 것)을 시험이나 gate로 보고, 실제 모양은 "소유자 확인 필요"로 보고한다.

## 필독

- `AGENTS.md`(Rev 19)
- `docs/adr/0046-square-corners.md`, `docs/spec/ux.md` 9절, `docs/interfaces/hbstudio.md`의 창 절
- `docs/architecture/dependencies.md`의 1·2장(`windows` 행과 기능 규칙, 들이는 절차), `tools/README.md`의 Layer policy와 Forbidden APIs, `tools/policy/layers.json`의 `api` 규칙
- `docs/architecture/code-map/app.md`의 `hbstudio` 절
- `crates/hbstudio/src/assembly_window.rs`, `crates/hbstudio/Cargo.toml`

## 범위

`scope.txt`의 경로다. `crates/hbstudio/Cargo.toml`, `Cargo.lock`, `docs/adr/0049-square-window-corners.md`는 `protected` 줄로 허락한다. 뿌리 `Cargo.toml`은 바꾸지 않는다(필요하면 멈추고 보고한다).

## 수용 기준

1. 제품 코드에서 창을 여는 모든 자리가 모서리 속성을 주는 한 곳을 지난다. 이를 보는 자동 검사가 있고, 그것이 잡는 변이 하나를 보고에 적는다.
2. 준 속성이 "둥글게 하지 않음"임을 보는 시험이 있다(값의 시험).
3. `Cargo.lock`의 바뀜이 판단 1의 둘뿐이다. 확인 방법(차이)을 보고에 붙인다.
4. ADR 0049와 문서가 목표 2·3대로 고쳐졌다. 고친 문서의 상대 링크가 모두 저장소의 파일과 절을 가리킨다.
5. 핵심 gate PASS. `cargo build --release -p hbstudio`가 통과한다(토큰 입구로).
6. 소유자 확인 항목(Windows 11에서 주 창과 설정 창의 바깥 모서리가 각진지, 최대화와 복원 뒤에도 그런지)을 보고에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\WIN-CORNER\report.md`

# T002 r1 리뷰
- task: T002-gpui-spike | round: 1 | reviewed_commit: 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60
- main_at_review: 3ba94e216d56b690c7faafddf65140381ba5bdcd(참고. 병합하지 않음) | merge_tree: 해당 없음: 병합하지 않는 스파이크
- gate_on_merge: 해당 없음(병합하지 않는 스파이크. 지시서 "보고" 절의 검증 명령은 PASS) | verdict: PASS

## 수행한 검증

매니저 요청(`review-notes-r1.md`)과 지시서("이 브랜치는 main에 병합하지 않는다")에 따라 시험 병합과 gate는 하지 않았다. 검증 대상은 지시서 "보고" 절의 명령과 수용 기준 1~4다.

### 커밋과 변경 범위

- review worktree가 깨끗한 것을 확인한 뒤 `git switch --detach 37f71b7`. 브랜치 `task/T002-gpui-spike` = 37f71b7, 커밋 메시지 `T002: verify pinned GPUI Windows builds and standalone launches`, 부모는 지시서 base e837931이다.
- `git diff --stat e837931 37f71b7`: 44개 파일, 모두 `spikes/gpui/` 아래다(밖의 경로 0개). 보호 경로 변경은 `spikes/gpui/Cargo.toml`, `spikes/gpui/Cargo.lock`, `spikes/gpui/.cargo/config.toml`이다. 모두 "이번에 허용하는 보호 경로" 안이다. 루트 매니페스트와 `crates\`는 바뀌지 않았다.
- `.rs`, `.ps1`, `.toml`, `.md`에 CR 바이트 없음. `measure-build.ps1`은 ASCII다(비ASCII 0바이트).
- private 값 검색(사용자 이름, `C:\Users`, IP 형식, COM 포트, 메일): 스파이크 파일에 해당 없음. `graphics.json`의 드라이버 버전이 IP 형식에 걸렸을 뿐이다.

### 수용 기준 1: 빌드 (review worktree, 지시서 명령 그대로)

`Set-Location D:\hbstudio-wt\review\spikes\gpui; D:\hbstudio\ops\env.ps1` 뒤에 실행했다. `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`. 산출물은 `.cargo/config.toml`의 `target-dir = "../../target"`을 따라 `D:\hbstudio-wt\review\target`에 놓였다.

```text
> cargo build --locked            (exit 0, 98.1초)
   Compiling gpui_platform v0.1.0 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\review\spikes\gpui)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 37s
> cargo build --locked --release  (exit 0, 113.4초)
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\review\spikes\gpui)
    Finished `release` profile [optimized] target(s) in 1m 52s
```

`Compiling` 줄은 273개다. 아래 Windows normal/build 그래프의 패키지 수(스파이크 포함 273)와 같다. 시간 측정의 자세한 조건은 `s4-build.md`에 있다.

### 수용 기준 2·3: 창

- 캡처 `window-r1.png`를 보았다. 제목 표시줄 "T002 GPUI spike", 본문 "hbstudio GPUI build spike S1", "한글 표시 확인: 테스트 케이스 편집기", "Zed v1.28.1 / Rust MSVC / S1"이 깨진 글리프 없이 보인다. SHA-256 `5046846a…eb1d5c92`가 보고서 값과 같다. 캡처만으로는 어느 exe(원본/복사본, dev/release)를 찍은 것인지 확인할 수 없다.
- 직접 실행(짧게, 띄운 PID만 종료): 커밋 원본 소스로 release를 다시 빌드한 뒤 exe 하나만 `D:\hbstudio-wt\review\target\t002-copy\release\`에 복사하고 그 폴더를 작업 디렉터리로 `Start-Process` 했다. 0.5초 안에 그 PID의 보이는 최상위 창 `T002 GPUI spike`가 생겼다(EnumWindows로 PID별 창 목록 확인). 1초 뒤 `Stop-Process -Id 48692`, 남은 스파이크 프로세스 0. 글자 렌더링은 이 실행에서 캡처하지 않았다. 앞서 한 번(PID 54128) 같은 방식으로 띄웠지만, 그때는 `MainWindowHandle`이 콘솔 창을 가리켜 gpui 창을 확인하지 못했다. 그 프로세스도 PID로 끝냈다.
- 참고 관찰(결함으로 세지 않음): 두 exe 모두 PE 서브시스템이 3(WINDOWS_CUI, 콘솔)이다. 터미널 밖에서 실행하면 gpui 창과 함께 exe 경로를 제목으로 한 콘솔 창이 같이 뜬다(위 실행에서 PID 48692의 보이는 창 두 개로 관찰). 보고서에는 이 언급이 없다. 지시서 기준(창이 뜬다)과는 충돌하지 않는다.
- dev 복사본은 실행하지 않았다. 보고서의 dev 차이 주장은 고정 커밋 소스로 확인했다. `crates/gpui_windows/src/directx_renderer.rs:1802-1832`에서 `#[cfg(debug_assertions)]`일 때 `env!("CARGO_MANIFEST_DIR")/src/{shaders,color_text_raster}.hlsl`을 실행 중에 `D3DCompileFromFile`로 읽는다. `evidence/dev-imports.txt`에는 `d3dcompiler_47.dll`이 있고 release 쪽에는 없다.

### 수용 기준 4: 보고서의 주장 대조

| 주장 | 확인 방법 | 결과 |
|---|---|---|
| 고정 커밋 e8bc16ac…, 두 직접 의존이 같은 rev | `spikes/gpui/Cargo.toml`. `Cargo.lock`의 Zed 출처 20개가 모두 `rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288` | 맞음 |
| v1.28.1 태그가 그 커밋 | `git ls-remote https://github.com/zed-industries/zed refs/tags/v1.28.1` → `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(경량 태그) | 맞음. "latest, prerelease=false"는 GitHub 릴리스 API를 보지 않아 확인 못 함 |
| upstream 툴체인 1.98.1 | cargo git 체크아웃의 `rust-toolchain.toml`: `channel = "1.98.1"` | 맞음 |
| upstream `[patch.crates-io]` 14건(git 13 + scratch 경로 1) | 체크아웃 루트 `Cargo.toml`의 patch 절: cpal, tree-sitter-language, async-process, async-task, windows-capture, calloop, livekit, libwebrtc, notify, notify-types, webrtc-sys, khronos-egl, crash-context, scratch | 맞음(14). `evidence/upstream-patches.toml`과 같다 |
| 복제한 patch 0건 | 스파이크 `Cargo.toml`에 `[patch]` 없음. `.cargo/config.toml`은 `[build] target-dir`뿐 | 맞음 |
| rustflags 0건 | `.cargo/config.toml`과 매니페스트에 rustflags·profile 설정 없음. `RUSTFLAGS`를 설정하지 않고 위 빌드가 통과 | 맞음 |
| async-task는 Windows 그래프에서 crates.io 4.7.1 | `cargo tree --locked --target x86_64-pc-windows-msvc -e normal,build`: `async-task v4.7.1` | 맞음 |
| 나머지 patch 대상 13개는 Windows normal/build 그래프에 없음 | 같은 트리에서 0건. 그중 async-process, windows-capture, calloop, khronos-egl은 다른 플랫폼 몫으로 Cargo.lock에 있다 | 맞음(주장의 범위가 Windows 그래프임) |
| Cargo.lock 외부 패키지 588 | lock `[[package]]` 589 = crates.io 551 + git 37 + 스파이크 1 | 맞음 |
| Windows normal/build 그래프 273(스파이크 포함), git 출처는 Zed 하나(14개) | 내 `cargo tree --format '{p}\|{l}'` 결과와 `evidence/windows-packages.json`을 (이름, 버전, 라이선스)로 대조: 273 대 273, 차이 0 | 맞음 |
| lock 전체 git 출처 6개와 rev | lock의 source 줄: zed(20), gfx-rs/wgpu(13), zed-industries/font-kit·oo7·scap·wasm_thread(각 1) | 맞음 |
| release exe 10,411,008바이트, dev 26,809,856바이트 | review worktree에서 빌드한 exe | 크기는 바이트 단위로 같음. SHA-256은 다르다(release `4bd5d33a…`). 빌드 경로가 달라서 생기는 차이로 보이고, 원인은 확인하지 않았다 |
| 빌드 시간 | S4에서 따로 측정: dev 98.1/113.4초(전체 dev/release), 한 줄 수정 4.46/4.27초 | 보고서 119.0/137.3, 4.36/2.66초와 같은 규모. 조건은 `s4-build.md` |
| 글꼴 | `src/main.rs:20` `.font_family("Malgun Gothic")` | 코드는 주장과 같다. 실제 face는 보고서도 미확정으로 두었고 나도 확인하지 않았다 |

### 제약 위반 검사

- GPL인 Zed 크레이트: Cargo.lock에 `ui, theme, editor, rope, text, fuzzy, markdown, picker, menu, settings, workspace, debugger_ui, dap, icons, assets` 이름 0건. lock 전체의 Zed 패키지 20개는 모두 Apache-2.0이다(`s5-licenses.md`).
- 제3자 gpui 패키지: `gpui-kit`, `gpui-component`, `gpui-pre` 0건. 이름이 `gpui`로 시작하는 패키지 12개(gpui, gpui_apple, gpui_ios, gpui_linux, gpui_macos, gpui_macros, gpui_platform, gpui_shared_string, gpui_util, gpui_web, gpui_wgpu, gpui_windows)는 전부 Zed git 고정 rev 출처다.
- gpui 소스 수정: `[patch]`도 저장소 안의 gpui 사본도 없다. cargo가 쓰는 공용 체크아웃 `~\.cargo\git\checkouts\zed-a70e2ad075855582\e8bc16a`에서 `git status --porcelain` = `?? .cargo-ok`(cargo 표시 파일)뿐이다. HEAD도 e8bc16ac다.
- `src/main.rs`에 `unwrap`, `expect`, `dbg!`, `todo!` 없음. 창 생성 실패는 stderr와 종료 코드 FAILURE로 드러낸다.
- Apache-2.0 고지: `LICENSE-GPUI-APACHE` 보존, README에 출처 링크(아래 F1 참조).

## 수용 기준 대조

1. 확인됨. review worktree에서 dev·release `cargo build --locked` 모두 exit 0(위 출력).
2. 확인됨(캡처로). 캡처에 한글·영문이 깨짐 없이 보이고 해시가 보고서와 같다. 직접 실행에서는 창이 생기는 것만 확인했고 글자 렌더링은 캡처하지 않았다.
3. 확인됨(release). exe 하나만 있는 다른 폴더에서 실행하자 0.5초 안에 창이 생겼다. dev는 실행하지 않았다. 보고서의 dev 차이(셰이더 소스 경로 의존)는 고정 소스로 확인했다.
4. 확인됨. 고정 커밋과 근거, patch 목록과 복제 여부, rustflags·feature·시스템 구성요소, 시간과 크기, git 출처, 글꼴이 모두 보고서에 있고, 대조한 항목은 위 표와 같다.
5. 해당 없음(빌드 성공).

## 결함

F1 [경미] spikes/gpui/src/main.rs:1. 어긴 요구: quality-rules.md LC-3(Apache-2.0 출처를 고쳐 쓴 코드는 저장소, 커밋, 파일 경로, 라이선스를 파일 머리 주석과 고지문 **양쪽에** 남긴다).
   실패 방식: 보고서와 README는 창 설정과 닫힘 후 종료 패턴을 고정 GPUI의 `examples/hello_world.rs`, `examples/on_window_close_quit.rs`에서 고쳐 썼다고 밝힌다. 그런데 `src/main.rs`는 첫 줄부터 `use gpui::{...}`이고 출처 머리 주석이 없다. README에는 출처가 있다. 병합하지 않는 스파이크라 지금 영향은 없다. 이 파일을 다른 곳으로 옮기면 출처 표시가 따라가지 않는다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 글자 렌더링과 실제 글꼴 face: 직접 실행에서는 캡처하지 않았다. 캡처는 개발자가 만든 것 하나뿐이다. 한글 IME, 포커스, 후보 창은 이 작업 범위 밖이고 사람이 확인한다(계획 8장).
- 정상 닫기(Alt+F4, 제목 표시줄): 보고서도 미검증으로 두었다. 나는 PID로 강제 종료만 했다.
- dev 복사본 실행: 하지 않았다(위 소스 확인으로 대신).
- Zed patch 없이 실행기 의미가 같은지(async-task fork의 waker 수정 등): 최소 창이 뜬 것 말고는 확인하지 않았다. 보고서도 같은 한계를 적었다.
- 다른 PC에서의 실행(VCRUNTIME140 등 시스템 DLL): 이 PC에서만 확인했다.
- v1.28.1이 GitHub에서 "latest, prerelease=false"인지: 태그→커밋만 확인했다.
- 개발자가 GNU 툴체인을 쓰지 않았는지, 시스템에 아무것도 설치하지 않았는지: 저장소로 확인할 수 없다. 이 PC에서 내 빌드는 설치 없이 통과했다.
- gpui 컴파일 feature(`evidence/gpui-compile-settings.json`)는 다시 뽑지 않았다.

## gate 출력

해당 없음: 병합하지 않는 스파이크(지시서 "보고" 절). 지시서의 검증 명령 출력은 위 "수용 기준 1"에 있다.

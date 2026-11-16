# T002 r1 보고
- Instruction-Rev: 2
- task: T002-gpui-spike | round: 1 | status: done
- branch: task/T002-gpui-spike | commit: 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 | gate: PASS

## 변경 요약

결론은 **예**다. Zed 안정 릴리스 v1.28.1의 동일 커밋에 고정한 gpui와 gpui_platform을 Rust 1.98.1 MSVC로 dev·release 모두 빌드했고, 각각 한글·영문 창과 별도 폴더의 exe 복사본 실행을 확인했다. 추가 patch와 rustflags는 0건이다.

`spikes/gpui/`에만 독립 워크스페이스, 최소 창, lock, 측정 스크립트와 근거를 추가했다. 루트 Cargo.toml, crates, 공용 설정과 문서는 변경하지 않았다. 이 작업 브랜치는 main 병합 대상이 아니다. 실행했던 스파이크 프로세스는 모두 종료했고 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1. dev·release locked 빌드 | PASS. `cargo build --locked`, `cargo build --locked --release` 모두 exit 0. 전체 출력은 `spikes/gpui/evidence/{dev,release}-no-patch.log`, 종료 요약은 아래 gate 출력에 수록 |
| 2. 한글·영문 창, PNG | PASS. 원본 dev·release와 복사본에서 `한글 표시 확인: 테스트 케이스 편집기`, 영문 제목을 눈으로 확인. 최종 release 복사본 캡처: `D:\hbstudio-wt\coord\tasks\T002-gpui-spike\window-r1.png` |
| 3. 다른 폴더의 exe | PASS. exe 하나만 `target\t002-portable\release\` 및 `target\t002-portable\dev\`에 복사하고 각 폴더를 작업 디렉터리로 실행. 두 프로필 모두 창과 텍스트 확인. 아래의 dev 셰이더·시스템 DLL 제한은 별도 |
| 4. 재현 조건·시간·크기·출처·글꼴 | 아래 설계 결정과 의존성 절 및 `evidence/`에 기록 |
| 5. 실패 시 기록 | 빌드 실패 없음. 시도한 Zed 커밋은 1개, patch 조합은 빈 집합 1개. 창 제어 도구의 실패는 아래 남은 것에 기록 |

PNG SHA-256: `5046846A1C8E4CA5CE39D172878956E5FEC3B20828DFF07D6478D160EB1D5C92`.

실행 관찰의 PID·경로·출력 여부와 종료 방식은 `evidence/runtime-observations.json`에 있다. 관찰한 실행들의 stdout/stderr는 모두 0바이트였다. 원본/복사본 exe SHA-256도 복사 시점에 일치했다. dev는 나중에 측정 스크립트 출력 형식 점검으로 같은 Rust 소스에서 다시 링크되었으므로, 이 JSON의 dev 해시는 화면을 확인했던 복사본의 해시다.

## 설계 결정과 이유

### 고정 커밋과 빌드 조건

- 선택: `e8bc16acee5ae1937600d571d441c4b5d7b0d288`.
- 근거: 조사 시 GitHub `releases/latest`의 안정 태그가 v1.28.1이었고 `prerelease=false`, 게시 시각은 2026-11-11T19:08:27Z였다. 태그가 위 커밋을 직접 가리키며 gpui_platform이 존재하고 upstream 툴체인도 1.98.1이다. [안정 릴리스](https://github.com/zed-industries/zed/releases/tag/v1.28.1), [고정 툴체인](https://github.com/zed-industries/zed/blob/e8bc16acee5ae1937600d571d441c4b5d7b0d288/rust-toolchain.toml).
- 두 직접 의존의 `rev`를 동일한 전체 해시로 고정했다. 레지스트리 전이 의존은 이 독립 워크스페이스에서 생성한 Cargo.lock으로 고정한다. upstream Cargo.lock을 복제하지 않았다.
- 직접 의존 feature는 upstream 기본값이다. 실제 gpui 컴파일 fingerprint의 feature는 `default`, `font-kit`, `wayland`, `windows-manifest`, `x11`, rustflags는 빈 배열이었다(`evidence/gpui-compile-settings.json`). 플랫폼 feature 이름이 있다고 Linux 코드를 Windows에서 빌드했다는 뜻은 아니다.
- `.cargo/config.toml`에는 `target-dir = "../../target"`만 있다. 산출물은 `D:\hbstudio-wt\dev-b\target`에 놓인다. CARGO_TARGET_DIR 또는 RUSTUP_TOOLCHAIN을 설정하지 않았다.

확인한 PC 조건:

| 항목 | 관찰 |
|---|---|
| OS | Windows 11 Pro, 10.0.26200 |
| Rust | rustc 1.98.1 (48a229cea 2026-09-01), x86_64-pc-windows-msvc |
| Visual Studio | Community 2022 17.8.6, installationVersion 17.8.34525.116 |
| MSVC 도구 | 14.38.33130 디렉터리, dumpbin 14.38.33135.0 |
| SDK | 10.0.22621.0, x64 rc.exe·fxc.exe 파일 존재 확인 |
| Spectre | 해당 MSVC toolset의 `lib\spectre\x64` 경로 없음. 이 상태에서 두 빌드가 통과했음 |
| CMake | 3.29.3 설치되어 있음. 이번 최소 빌드에서 필수라는 사실은 입증하지 않았음 |
| 그래픽 장치 목록 | NVIDIA GeForce RTX 4060 Ti (32.0.16.1088), AMD Radeon(TM) Graphics (32.0.21030.2001). 실제 선택한 어댑터는 계측하지 않음 |

시스템 설치·설정 변경은 없었다. gpui의 Windows manifest는 embed-resource를 사용하며, gpui_windows의 release build.rs는 fxc로 셰이더를 컴파일한다. 이 경로가 실제 빌드에서 통과했다. SDK 도구 프로세스의 개별 실행 추적은 하지 않았다. 전체 Zed의 시스템 요구사항을 최소 GPUI의 필수 요구사항으로 일반화하지 않는다. [고정된 Windows 빌드 스크립트](https://github.com/zed-industries/zed/blob/e8bc16acee5ae1937600d571d441c4b5d7b0d288/crates/gpui_windows/build.rs).

### patch와 rustflags

| 실제 시도 | dev | release | 창 | 복제한 patch |
|---|---|---|---|---|
| v1.28.1 / 위 커밋 / upstream 기본 feature / 추가 rustflags 없음 | 성공 | 성공 | 한글·영문 확인 | 없음 |

고정 커밋의 루트 `[patch.crates-io]`는 **14건: git 13건 + scratch 로컬 경로 1건**이다. 지시서의 조사 당시 숫자 13과 다르다. 원문 목록은 `evidence/upstream-patches.toml`에 기록했다. 이 파일은 Cargo 설정에 포함되지 않는다.

- async-task: Windows 실행 그래프에는 crates.io **4.7.1**이 들어갔다. patch 없이 빌드·창 표시가 성공하여 복제하지 않았다.
- cpal, tree-sitter-language, async-process, windows-capture, calloop, livekit, libwebrtc, notify, notify-types, webrtc-sys, khronos-egl, crash-context, scratch: 실제 Windows normal/build 그래프에 해당 package가 없었으며 복제하지 않았다.
- 미복제 상태에서 확인된 빌드 오류는 없었다. 각 patch를 켠 경우와 비교한 실행기 회귀 시험은 수행하지 않았다.
- async-task의 fork에는 task waker identity 관련 수정이 있다. 최소 창이 성공했다는 사실로 upstream과 fork의 전체 비동기 실행 의미가 같다고 보장하지 않는다. [fork 변경](https://github.com/zed-industries/async-task/commit/015845a19fc31752c02367567d3b8900a406f9da).
- Zed의 `symbol-mangling-version=v0`, `tokio_unstable`, `windows_slim_errors`, `target-feature=+crt-static`는 모두 복제하지 않았다. 위 최소 구성의 빌드·실행에는 필요하지 않았다. 이 결론은 전체 Zed나 앞으로 추가될 기능에 대한 결론이 아니다. [고정 upstream 설정](https://github.com/zed-industries/zed/blob/e8bc16acee5ae1937600d571d441c4b5d7b0d288/.cargo/config.toml).

### 측정 방법과 결과

`measure-build.ps1`이 환경 확인 후 cargo 호출 직전에 Stopwatch를 시작하고, stdout/stderr를 기록한 후 멈춘다. 따라서 출력 기록 비용을 포함한 벽시계 시간이다. JSON의 시작 시각은 KST다. 최초 lock 생성 및 git 의존 내려받기 시간은 별도 측정하지 않았고 아래 값에 포함되지 않는다. dev 최초 빌드에는 필요한 crates.io 소스 다운로드가 포함되어 있다. release는 다운로드 캐시를 재사용하지만 release 산출물은 없는 상태에서 빌드했다.

| 측정 | 시간 | Cargo 마지막 출력 |
|---|---:|---|
| dev 최초 전체 | 119.012초 | 1m 58s |
| release 최초 전체 | 137.336초 | 2m 17s |
| dev 한 줄 수정 | 4.362초 | 4.23s |
| release 한 줄 수정 | 2.659초 | 2.54s |

순서는 최초 dev → 최초 release → 문자열 한 줄 수정 → dev → release다. 수정은 `.child("hbstudio GPUI build spike")`를 `.child("hbstudio GPUI build spike S1")`로 바꾼 것이다. 최종 소스에는 S1이 남아 있다. 정식 격리 성능 실험은 아니며, 최초 release 빌드 중 짧은 dev 창 확인이 겹쳤다. S4에서 같은 커밋으로 별도 측정할 수 있다.

release exe는 **10,411,008바이트(약 9.93 MiB)**, dev exe는 26,809,856바이트다. 기본 Cargo 프로필을 사용했고 LTO·strip·profile 최적화는 추가하지 않았다.

측정 스크립트는 재현 로그를 UTF-8/LF로 저장하도록 마무리했다. 출력 형식 변경 검증을 위한 추가 dev 빌드도 exit 0이었고 3.739초였다. 이 값은 위의 한 줄 수정 시간에 섞지 않았다.

### 복사 실행과 글꼴의 범위

두 프로필 모두 복사 폴더에 exe 외의 파일을 배치하지 않고 실행했다. 하지만 이 PC에서 다른 폴더로 옮긴 시험이며, 새 Windows PC 배포 검증은 아니다.

- dev는 upstream `directx_renderer.rs`에서 컴파일 시점의 CARGO_MANIFEST_DIR 아래 `src/shaders.hlsl` 및 `src/color_text_raster.hlsl`을 런타임에 읽는다. Cargo 캐시 소스가 존재한 상태에서 복사 실행했다. 소스 경로를 제거한 시험은 하지 않았고, dev exe 하나의 독립 배포를 주장하지 않는다.
- release는 빌드된 셰이더 바이트를 포함한다. 같은 소스 경로 의존이 없다. [해당 renderer 소스](https://github.com/zed-industries/zed/blob/e8bc16acee5ae1937600d571d441c4b5d7b0d288/crates/gpui_windows/src/directx_renderer.rs).
- dumpbin `/dependents`에서 두 프로필 모두 VCRUNTIME140.dll 및 Windows/CRT DLL 의존이 확인됐다. dev에는 d3dcompiler_47.dll도 있다. 목록은 `evidence/{dev,release}-imports.txt`에 있다. 런타임 DLL을 번들하지 않았고 다른 PC에서 그 DLL이 제공되는지는 미검증이다.
- 글꼴은 코드에서 **Malgun Gothic(맑은 고딕)**을 지정했고 이 PC의 `C:\Windows\Fonts\malgun.ttf` 존재를 확인했다. 한글 표시를 눈으로 확인했지만 각 glyph의 실제 font face/fallback 선택을 계측하지 않았으므로 실제 사용 face의 완전한 확인은 미확정이다. 글꼴 파일을 복사하거나 번들하지 않았다.

재현 빌드 명령은 worktree 루트에서 다음과 같다.

```powershell
. .\ops\env.ps1
Set-Location spikes\gpui
cargo build --locked
cargo build --locked --release
```

창 관찰에는 computer-use 스킬을 사용했다. 캡처 자동화 스크립트를 제품에 추가하지 않았다. S2·S3·S8, 입력 위젯과 한글 IME 조합은 수행하지 않았다.

## gate 출력

이 기준 커밋에는 gate가 없으므로 지시서가 정한 수용 기준 1~3으로 PASS를 판정했다. 다음은 각 실행의 실제 마지막 출력이다. 전체 컴파일 출력은 해당 log에 보존했다(저장 인코딩과 줄바꿈만 UTF-8/LF로 정규화).

```text
> cargo build --locked
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\gpui)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 58s
{"command":"cargo build --locked","started":"2026-11-16T21:17:27.7418023+09:00","seconds":119.012,"exit_code":0}

> cargo build --locked --release
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\gpui)
    Finished `release` profile [optimized] target(s) in 2m 17s
{"command":"cargo build --locked --release","started":"2026-11-16T21:20:53.4452005+09:00","seconds":137.336,"exit_code":0}

> cargo build --locked
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\gpui)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.23s
{"command":"cargo build --locked","started":"2026-11-16T21:25:16.9785926+09:00","seconds":4.362,"exit_code":0}

> cargo build --locked --release
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\gpui)
    Finished `release` profile [optimized] target(s) in 2.54s
{"command":"cargo build --locked --release","started":"2026-11-16T21:25:33.7216445+09:00","seconds":2.659,"exit_code":0}

> cargo build --locked
   Compiling hbstudio-gpui-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\gpui)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.62s
{"command":"cargo build --locked","started":"2026-11-16T21:30:26.8192752+09:00","seconds":3.739,"exit_code":0}

remaining_spike_processes=0
```

추가 확인: `cargo fmt --check`, 최종 `git diff --cached --check` exit 0, 변경 경로 전부 `spikes/gpui/`, Rust·PowerShell·매니페스트·Cargo 설정 LF, PowerShell 스크립트 ASCII. 증빙의 초기 CRLF로 diff 검사가 실패했으나 UTF-8/LF로 정리한 뒤 통과했다. 소스·빌드 오류를 숨긴 실패는 없다.

## 접점

없음. 제품 모듈 접점을 제안하거나 변경하지 않았다.

## 지시서와 다른 점, 남은 것

- 빌드와 표시 기준은 충족했다. 일반적인 창 닫기와 정상 종료는 이번 도구로 검증하지 못했다. Alt+F4와 제목 표시줄 닫기 입력 후 프로세스 종료가 확인되지 않았고, 겹친 창에서는 도구가 `point ... is over ... not target window ...`, `failed to activate captured window`를 반환했다. 도구 문제인지 앱 문제인지는 미확정이다. 반드시 프로세스를 종료하라는 지시를 지키기 위해, 실행 경로를 확인한 자기 스파이크 PID만 Stop-Process로 종료했다. hilbench는 탐색·실행하지 않았다.
- 초기 숨김 시작 PID 23052는 창을 관찰하기 전에 종료하고 Normal 창 스타일로 다시 시작했다. 시작 지연 또는 숨김 여부의 원인은 판정하지 않았다.
- 일부 비활성/초기 캡처는 배경만 보였다. 창을 활성화하고 다시 관찰하면 한글·영문이 보였다. 저장 PNG는 실제 텍스트가 보이는 최종 release 복사본이다. 창 캡처 안정성 자체는 S8에 남긴다.
- 코드에서 마지막 창 닫힘에 quit하도록 연결했지만, 위 사유로 이 코드의 정상 종료 동작을 수동 검증 완료라고 주장하지 않는다.
- 시스템 설치 없음, 다른 Zed 커밋이나 patch 조합 시도 없음. 전체 실행기 동작·IME·목록 성능·새 PC 배포·전체 라이선스 감사는 이 스파이크의 결론 밖이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

직접 의존은 gpui와 gpui_platform 두 개뿐이다. 모두 위 동일 Zed commit의 Apache-2.0이다. 새 Cargo.lock은 588개의 외부 package를 고정했다. `cargo tree --locked --target x86_64-pc-windows-msvc --edges normal,build`의 실제 그래프에는 스파이크 자신 포함 273개 package가 있고, 그 그래프의 git 출처는 Zed 1개다. 트리와 name/version/license/source 목록을 `evidence/windows-dependencies.txt`, `evidence/windows-packages.json`에 기록했다.

Cargo.lock 전체의 git 출처는 다음 6개다. 나머지 5개는 이 Windows normal/build 트리에는 없으며, 플랫폼·선택 의존까지 해결하는 lock에 포함됐다. registry 출처는 crates.io다.

| git 저장소 | 고정 revision | Windows normal/build |
|---|---|---|
| https://github.com/zed-industries/zed | e8bc16acee5ae1937600d571d441c4b5d7b0d288 | 포함 |
| https://github.com/gfx-rs/wgpu | cddb2f5d80dc0009b2ef6767635140cacf90a007 | 없음 |
| https://github.com/zed-industries/font-kit | 94b0f28166665e8fd2f53ff6d268a14955c82269 | 없음 |
| https://github.com/zed-industries/oo7 | 731c1215edb6905876c6137ab300428c7b8d7c13 | 없음 |
| https://github.com/zed-industries/scap | b5c86ec58dd4b6b7732bf6ac8be03d6b1f190a82 | 없음 |
| https://github.com/zed-industries/wasm_thread | 0cf96c7708dfb97ccf3da50347e25edcf75d6937 | 없음 |

실제 그래프의 Zed package는 gpui, gpui_platform, gpui_windows, gpui_macros, gpui_shared_string, gpui_util, collections, http_client, sum_tree, refineable, derive_refineable, **scheduler, ztracing, ztracing_macro**다. 매니페스트 라이선스는 전부 Apache-2.0이며 GPL Zed 크레이트는 해당 트리에 없다. 마지막 세 이름은 초기 AGENTS 나열에 없으므로 제품 도입 전에 대장 반영 여부를 확인해 달라는 요청을 아래에 남긴다. 이 결과는 S5 전체 라이선스 검토를 대체하지 않는다.

최소 창 설정과 창 닫힘 후 quit 패턴은 고정 GPUI의 `examples/hello_world.rs`, `examples/on_window_close_quit.rs`를 참고·변형했다. 원본은 Apache-2.0이고 두 파일 링크를 README에 기록했다. 이 스파이크는 자체 텍스트/스타일, 오류 종료 처리와 측정 스크립트를 작성했다. gpui 소스는 수정하지 않았다. GPL 소스는 읽어 복사하지 않았다. GPUI의 LICENSE-APACHE 링크가 가리키는 Zed 루트의 실제 Apache 라이선스 전문을 `LICENSE-GPUI-APACHE`로 보존했다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관하며 assumed-contract 제안은 없다. 일반 종료·font face·다른 PC 실행처럼 확인하지 않은 사항은 위에서 미확정/미검증으로 구분했다.

## 매니저에게 요청

1. S1 결론과 이 고정 커밋을 다음 UI 작업의 기준으로 검토해 달라. 이 브랜치를 main에 병합하지 않는다.
2. 제품 도입 시 필수 전이 의존 scheduler, ztracing, ztracing_macro(모두 Apache-2.0)를 허용 명칭 목록에 반영할지 확인해 달라. 직접 의존 추가는 하지 않았다.
3. S5에서 위 6개 git 출처의 lock 포함 범위와 실제 Windows 링크 범위를 구분해 출처 대장을 검토해 달라. 이번 스파이크는 추가 patch 출처를 사용하지 않았다.
4. dev exe는 소스 캐시의 셰이더 경로에 의존한다는 점, release도 시스템 CRT/Windows DLL은 필요하다는 점을 이후 배포 조건에 반영해 달라. 정상 닫기와 캡처 안정성은 후속 UI/S8 검증 항목으로 남긴다.

## 사용자 지시

> [dev-b] 세션 시작 확인: 작업 폴더, 현재 브랜치 또는 커밋, rustc 호스트, AGENTS.md의 Instruction-Rev를 READY로 시작하는 한 줄로 답하라. 다른 작업은 하지 않는다.

위 요청은 앞선 세션 확인 턴에서 완료했다.

> [dev-b] T002 r1: D:\hbstudio-wt\coord\tasks\T002-gpui-spike\brief.md를 읽고 수행

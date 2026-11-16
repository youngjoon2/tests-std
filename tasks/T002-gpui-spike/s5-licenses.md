# S5 gpui 의존 그래프의 라이선스·출처 조사 (M0)

- 조사자: reviewer-hbstudio | 일시: 2026-11-16
- 대상: `task/T002-gpui-spike` 커밋 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60의 `spikes\gpui`(`Cargo.lock` 589개 = 스파이크 1 + 외부 588)
- 허용 목록(dependencies.md 5장): Apache-2.0, MIT, BSD, ISC, Zlib, Unicode. OR 표현은 하나라도 허용이면 통과로 셌다. SPDX 수준에서는 T001 커밋(2ead586) `deny.toml`의 목록(Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-DFS-2016, Unicode-3.0)으로 판정했다. 허용 목록 밖 항목은 실패로 끝내지 않고 아래에 목록으로 남긴다.

## 요약

| 그래프 | 외부 패키지 | 허용 목록 밖 | GPL 계열만 허용하는 것 | GPL 계열이 OR 대안으로만 나오는 것 | git 출처 |
|---|---:|---|---|---|---|
| Windows(x86_64-pc-windows-msvc) normal+build, 실제 feature | 272 | **0** | 0 | 0 | Zed 하나(14개) |
| 모든 대상 normal+build, 실제 feature | 515 | MPL-2.0 3개 | 0 | 3개 | 5개 저장소 |
| Cargo.lock 전체 | 588 | MPL-2.0 3개 + `(MIT OR Apache-2.0) AND NCSA` 1개 | 0 | 3개 | 6개 저장소 |

- Windows 그래프에는 허용 목록 밖 라이선스가 없고, GPL 계열 식별자도 한 번도 나오지 않는다.
- 허용 목록 밖 4개는 모두 Windows 그래프 밖에 있다(macOS/iOS 전용 3개, lock에만 있는 1개).
- 어느 그래프에도 GPL 계열만 허용하는 패키지는 없다. GPL 계열이 나오는 3개는 모두 허용 라이선스와의 OR이다(로드맵 S5 기준 "GPL 계열 0건"을 어떻게 읽을지는 아래 "여쭐 것" 1).

## 1. Windows normal+build 그래프 (실제 빌드가 컴파일하는 것)

`cargo tree --locked --target x86_64-pc-windows-msvc -e normal,build --prefix none --no-dedupe --format '{p}|{l}'`의 고유 줄 273개(스파이크 포함). 실제 dev·release 빌드의 `Compiling` 줄 수(273)와 같고, T002 `evidence/windows-packages.json`(273개)과 (이름, 버전, 라이선스)가 하나도 다르지 않다.

| 패키지 수 | 라이선스 표현 |
|---:|---|
| 131 | MIT OR Apache-2.0 |
| 40 | MIT |
| 23 | Apache-2.0 OR MIT |
| 22 | Unicode-3.0 |
| 14 | Apache-2.0 |
| 12 | MIT/Apache-2.0 |
| 5 | BSD-3-Clause |
| 4 | MIT OR Apache-2.0 OR Zlib |
| 4 | Unlicense OR MIT |
| 2 | Apache-2.0/MIT |
| 2 | BSD-2-Clause OR Apache-2.0 OR MIT |
| 2 | BSD-3-Clause OR Apache-2.0 |
| 2 | MIT OR Zlib OR Apache-2.0 |
| 2 | Zlib |
| 2 | Zlib OR Apache-2.0 OR MIT |
| 1 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| 1 | 0BSD OR MIT OR Apache-2.0 |
| 1 | Apache-2.0 OR BSL-1.0 |
| 1 | BSD-2-Clause |
| 1 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| **272** | 합계(외부). 라이선스 필드가 없는 패키지 0 |

- 허용 목록 밖: 없음.
- 목록 밖 식별자가 OR 대안으로만 나오는 것(허용 대안이 있어 통과로 셈): Unlicense(4), 0BSD(1), BSL-1.0(1), CC0-1.0·MIT-0(1).
- `Unicode-3.0` 단독 22개와 AND 1개가 있다. "Unicode"를 Unicode-3.0으로 읽는지 확인이 필요하다(아래 "여쭐 것" 3).
- 출처: crates.io 258개, `https://github.com/zed-industries/zed` rev e8bc16acee5ae1937600d571d441c4b5d7b0d288 14개: collections, derive_refineable, gpui, gpui_macros, gpui_platform, gpui_shared_string, gpui_util, gpui_windows, http_client, refineable, scheduler, sum_tree, ztracing, ztracing_macro. 14개 모두 Apache-2.0이다.

## 2. Cargo.lock 전체

`cargo metadata --format-version 1 --locked --all-features`의 패키지 588개(외부). 다른 플랫폼과 선택 의존까지 담는다. 아래 표는 그중 "실제 feature로 어느 대상에서든 빌드될 수 있는 것"(`cargo tree --target all -e normal,build`, 515개)과 lock에만 있는 것(73개)을 함께 센다.

| 패키지 수 | 라이선스 표현 | 판정 |
|---:|---|---|
| 279 | MIT OR Apache-2.0 | 허용 |
| 106 | MIT | 허용 |
| 54 | Apache-2.0 OR MIT | 허용 |
| 26 | Apache-2.0 | 허용 |
| 25 | MIT/Apache-2.0 | 허용 |
| 22 | Unicode-3.0 | 허용(여쭐 것 3) |
| 16 | Zlib OR Apache-2.0 OR MIT | 허용 |
| 8 | BSD-3-Clause | 허용 |
| 6 | Unlicense OR MIT | 허용(OR) |
| 5 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 허용(OR) |
| 5 | MIT OR Apache-2.0 OR Zlib | 허용 |
| 4 | Apache-2.0/MIT | 허용 |
| 4 | BSD-2-Clause | 허용 |
| 3 | **MPL-2.0** | **목록 밖** |
| 3 | Zlib | 허용 |
| 2 | Apache-2.0 OR MIT OR Zlib | 허용 |
| 2 | BSD-2-Clause OR Apache-2.0 OR MIT | 허용 |
| 2 | BSD-3-Clause OR Apache-2.0 | 허용 |
| 2 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 허용(OR, GPL 계열 포함) |
| 2 | MIT OR Zlib OR Apache-2.0 | 허용 |
| 2 | Unlicense/MIT | 허용(OR) |
| 1 | **(MIT OR Apache-2.0) AND NCSA** | **목록 밖** |
| 1 | (MIT OR Apache-2.0) AND Unicode-3.0 | 허용 |
| 1 | 0BSD OR MIT OR Apache-2.0 | 허용(OR) |
| 1 | Apache-2.0 OR BSL-1.0 | 허용(OR) |
| 1 | Apache-2.0 OR GPL-2.0-only | 허용(OR, GPL 계열 포함) |
| 1 | BSD-2-Clause OR MIT OR Apache-2.0 | 허용 |
| 1 | CC0-1.0 OR Apache-2.0 | 허용(OR) |
| 1 | CC0-1.0 OR MIT-0 OR Apache-2.0 | 허용(OR) |
| 1 | ISC | 허용 |
| 1 | MIT / Apache-2.0 | 허용 |
| **588** | 합계. 라이선스 필드가 없는 패키지 0 | |

### 허용 목록 밖 (사용자에게 여쭐 재료)

| 패키지 | 라이선스 | 어디서 오나(`cargo tree --target all -i`) | Windows 그래프 |
|---|---|---|---|
| cbindgen 0.28.0 | MPL-2.0 | gpui_apple의 의존(macOS·iOS). 빌드 도구다 | 없음 |
| dwrote 0.11.5 | MPL-2.0 | zed-font-kit ← gpui_apple ← gpui_ios / gpui_macos | 없음 |
| option-ext 0.2.0 | MPL-2.0 | dirs-sys ← dirs ← zed-font-kit ← gpui_apple | 없음 |
| libfuzzer-sys 0.4.13 | (MIT OR Apache-2.0) AND NCSA | lock에만 있다. rav1e 0.8.1의 선택 의존이고 지금 feature로는 어느 대상의 그래프에도 없다 | 없음 |

### GPL 계열 식별자가 나오는 것 (모두 OR 대안)

| 패키지 | 라이선스 | 어디서 오나 | Windows 그래프 |
|---|---|---|---|
| r-efi 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | getrandom 0.3.4 ← gpui(UEFI 대상 조건 의존) | 없음 |
| r-efi 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | getrandom 0.4.3 ← ashpd / oo7(Linux) | 없음 |
| self_cell 1.3.0 | Apache-2.0 OR GPL-2.0-only | cosmic-text 0.19.0 ← gpui_wgpu ← gpui_web(wasm) | 없음 |

GPL·LGPL·AGPL만 허용하는 패키지는 lock 전체에 0개다. AGENTS.md 3절의 GPL Zed 크레이트(ui, theme, editor, rope, text, fuzzy, markdown, picker, menu, settings, workspace, debugger_ui, dap, icons, assets)는 lock에 이름으로 0개다.

## 3. git 출처

| 저장소 | 고정 rev | lock | 모든 대상 그래프 | Windows 그래프 | dependencies.md 6장 |
|---|---|---:|---:|---:|---|
| https://github.com/zed-industries/zed | e8bc16acee5ae1937600d571d441c4b5d7b0d288 | 20 | 20 | 14 | 허용 |
| https://github.com/gfx-rs/wgpu | cddb2f5d80dc0009b2ef6767635140cacf90a007 | 13 | 13 | 0 | 목록에 없음 |
| https://github.com/zed-industries/font-kit | 94b0f28166665e8fd2f53ff6d268a14955c82269 | 1 | 1 | 0 | 목록에 없음 |
| https://github.com/zed-industries/oo7 | 731c1215edb6905876c6137ab300428c7b8d7c13 | 1 | 1 | 0 | 목록에 없음 |
| https://github.com/zed-industries/wasm_thread | 0cf96c7708dfb97ccf3da50347e25edcf75d6937 | 1 | 1 | 0 | 목록에 없음 |
| https://github.com/zed-industries/scap | b5c86ec58dd4b6b7732bf6ac8be03d6b1f190a82 | 1 | 0(lock에만. gpui의 선택 의존) | 0 | 목록에 없음 |

- Zed 출처 20개: collections, derive_refineable, gpui, gpui_apple, gpui_ios, gpui_linux, gpui_macos, gpui_macros, gpui_platform, gpui_shared_string, gpui_util, gpui_web, gpui_wgpu, gpui_windows, http_client, refineable, scheduler, sum_tree, ztracing, ztracing_macro. 모두 Apache-2.0이다. gpui 하나를 빼면 `publish = false`다.
- wgpu 출처 13개(naga, naga-types, wgpu, wgpu-core, wgpu-core-deps-apple/-emscripten/-linux-android-bsd/-wasm/-windows, wgpu-hal, wgpu-naga-bridge, wgpu-sync, wgpu-types)는 모두 MIT OR Apache-2.0이다. font-kit(zed-font-kit) MIT OR Apache-2.0, oo7 MIT, wasm_thread Apache-2.0 OR MIT, scap(zed-scap) MIT.
- crates.io 출처: lock 551개, Windows 그래프 258개.

## 4. T001 정책(deny.toml, 2ead586)으로 돌린 결과 (참고)

`cargo deny --manifest-path spikes\gpui\Cargo.toml --all-features --locked --offline --config <변형> check licenses sources`. 정책 파일의 변형은 review worktree의 `target\` 아래에서만 만들었다.

| 변형 | 결과 |
|---|---|
| T001 그대로(대상 필터 없음 = 모든 대상) | exit 12. `licenses FAILED`: `error[rejected]` 3건(cbindgen, dwrote, option-ext의 MPL-2.0). `sources FAILED`: `error[source-not-allowed]` 16건(wgpu 13, font-kit 1, oo7 1, wasm_thread 1) |
| T001 + `[graph] targets = ["x86_64-pc-windows-msvc"]` | exit 0. `licenses ok, sources ok` |
| T001 + `ignore = false`(모든 대상) | exit 12. 위 첫 줄과 같은 오류 + 스파이크 자신의 `warning[no-license-field]` |
| T001 + `ignore = false` + Windows 대상 | exit 0. `licenses ok, sources ok`(스파이크 자신의 경고 1건) |

- T001 그대로 쓰면 `[licenses.private] ignore = true` 때문에 `publish = false`인 Zed 크레이트 19개(Windows 그래프에서는 13개)가 라이선스 검사에서 빠진다(T001 리뷰 r1의 F1). 이번 그래프에서는 빼지 않고 검사해도(`ignore = false`) 결과가 같다. 지금 이 크레이트들의 라이선스는 모두 Apache-2.0이다.
- cargo-deny의 판정은 위 1·2절의 내 계산과 같다. 허용 목록 밖 MPL-2.0 3개를 똑같이 찾았고, Windows 대상에서는 0건이다.

## 5. 여쭐 것 (매니저 → 사용자)

1. **"GPL 계열 0건"의 범위.** GPL 계열만 허용하는 패키지는 0이다. OR 대안으로 GPL·LGPL이 붙은 패키지(r-efi ×2, self_cell)는 Windows 그래프 밖에만 있다. 이것을 0건으로 보는지.
2. **검사 범위를 Windows 대상으로 한정할지.** T001 정책은 대상 필터가 없어 lock 전체 그래프를 본다. 그대로 gpui를 루트 워크스페이스에 넣으면 gate가 MPL-2.0 3개(macOS/iOS 전용)와 허용되지 않은 git 출처 4개 저장소(16개 패키지, Windows 그래프에는 없음) 때문에 실패한다. Windows 대상으로 한정하면 둘 다 그래프에서 빠진다. 한정하지 않는다면 MPL-2.0 3개(cbindgen, dwrote, option-ext)와 git 출처 4개(gfx-rs/wgpu, zed-industries/font-kit·oo7·wasm_thread)를 허용할지 정해야 한다. lock에만 있는 libfuzzer-sys(NCSA)와 zed-industries/scap은 지금 feature로는 어느 그래프에도 없다.
3. **SPDX 대응.** 허용 목록의 "BSD", "Unicode"를 BSD-2-Clause·BSD-3-Clause, Unicode-3.0(·Unicode-DFS-2016)으로 읽는지. Windows 그래프에 Unicode-3.0 단독 22개, BSD-3-Clause 5개, BSD-2-Clause 1개가 있다. 0BSD, Unlicense, CC0-1.0, MIT-0, BSL-1.0, `Apache-2.0 WITH LLVM-exception`은 모두 허용 라이선스와의 OR로만 나와 지금 판정에는 영향이 없다.
4. **허용 명칭 목록.** AGENTS.md 3절이 이름을 든 Zed 크레이트(`gpui` 계열, sum_tree, collections, util, refineable, http_client) 밖의 것이 Windows 그래프에 있다: derive_refineable, gpui_macros, gpui_shared_string, gpui_util, gpui_windows, gpui_platform, scheduler, ztracing, ztracing_macro. 모두 Apache-2.0이다. `gpui` 계열로 볼 수 있는 것을 빼면 scheduler, ztracing, ztracing_macro, derive_refineable가 남는다. T002 보고서의 요청 2와 같은 내용이다.

## 방법과 한계

- 라이선스는 각 패키지 매니페스트의 `license` 필드다(cargo metadata, cargo tree `{l}`). 라이선스 파일의 본문은 확인하지 않았다. 필드가 비어 있는 외부 패키지는 0개라 파일 탐지에 기대는 경우는 없다.
- "실제 feature" 그래프는 `cargo tree`(빌드와 같은 feature 해석)를 썼다. `cargo metadata --filter-platform`의 resolve로 계산하면 Windows 그래프가 333개로 크게 나온다(feature를 대상 구분 없이 합치기 때문으로 보인다. 확인하지 않음). 실제 빌드의 `Compiling` 273줄과 맞는 쪽은 `cargo tree`다.
- lock 전체를 보려고 다른 플랫폼 전용 크레이트의 소스를 crates.io에서 cargo 홈으로 내려받았다(`cargo metadata --locked`, lock은 바뀌지 않음).
- dev 의존은 그래프에 영향이 없었다(`--target all -e normal,build,dev`도 516줄로 같다).
- 이 조사는 스파이크 하나의 그래프다. 제품에 serde 등 다른 허용 크레이트가 들어오면 다시 해야 한다.
- 계산 스크립트와 중간 파일은 review worktree의 `target\` 아래에서 쓰고 지웠다.

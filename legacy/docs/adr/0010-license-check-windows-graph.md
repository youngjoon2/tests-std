# ADR 0010: 라이선스·출처 검사의 범위는 Windows 대상 그래프다

제품 책임자의 결정(2026-11-17)을 기록한다. gate의 라이선스·출처 검사가 어느 의존 그래프를 보는지 확인할 때 읽는다. 유지 담당은 매니저다. 승인된 ADR은 고치지 않고 새 ADR로 대체한다(`README.md`).

| 상태 | 결정자 | 날짜 | 출처 |
|---|---|---|---|
| 승인 | 제품 책임자 | 2026-11-17 | 사용자 결정("4가", 조율 폴더 `BOARD.md`의 결정 대기 4번), 조율 폴더 `tasks\T002-gpui-spike\s5-licenses.md`(S5 조사) |

## 배경

- `docs\architecture\dependencies.md` 5장은 허용 라이선스(Apache-2.0, MIT, BSD, ISC, Zlib, Unicode)와 그 SPDX 대응을 정한다. 어느 그래프에 그 목록을 적용할지는 결정 대기였다. 그 전에는 gpui를 루트 워크스페이스에 넣는 작업을 보내지 않았다.
- S5 조사(gpui 최소 창, 2026-11-16)의 결과는 다음과 같다. 라이선스는 각 패키지 매니페스트의 `license` 필드다.

  | 그래프 | 외부 패키지 | 허용 목록 밖 | GPL 계열만 허용 | GPL 계열이 OR 대안으로만 | git 출처 |
  |---|---:|---|---:|---:|---|
  | Windows(`x86_64-pc-windows-msvc`) normal·build, 실제 feature | 272 | 0 | 0 | 0 | Zed 하나(14개) |
  | 모든 대상 normal·build, 실제 feature | 515 | MPL-2.0 3개 | 0 | 3개 | 5개 저장소 |
  | `Cargo.lock` 전체 | 588 | MPL-2.0 3개와 NCSA가 든 1개 | 0 | 3개 | 6개 저장소 |

- 허용 목록 밖의 넷은 모두 Windows 그래프 밖이다.
  - MPL-2.0 3개(cbindgen, dwrote, option-ext)는 macOS·iOS 전용이다.
  - NCSA가 든 1개(libfuzzer-sys)는 lock에만 있다.
- Windows 그래프는 실제 빌드가 컴파일하는 것과 같다. 고유 줄 273개가 실제 빌드의 `Compiling` 줄 수와 같다(S5 1절).
- 정책 파일(`deny.toml`)에는 대상 필터가 없어서 lock 전체의 그래프를 본다.
  - 그대로 gpui를 루트에 넣으면 gate가 실패한다. 원인은 MPL-2.0 3개와 허용되지 않은 git 출처 넷(gfx-rs/wgpu, zed-industries의 font-kit·oo7·wasm_thread, 16개 패키지)이다.
  - 같은 정책에 Windows 대상 필터만 더하면 같은 그래프에서 `licenses ok, sources ok`다(S5 4절).

| 선택지 | 판단 |
|---|---|
| (가) Windows 대상 그래프로 한정한다 | 고른 것 |
| (나) lock 전체를 보고, 목록 밖 항목을 건별로 허용한다 | 빌드되지 않는 패키지를 하나씩 허용해야 하고, gpui 고정 커밋을 올릴 때마다 그 목록이 바뀐다 |

## 결정

1. gate의 라이선스·출처 검사는 Windows 대상(`x86_64-pc-windows-msvc`)의 의존 그래프만 본다.
2. 그 그래프 안에서는 지금의 규칙이 그대로다. `dependencies.md` 5장의 허용 라이선스와 SPDX 대응, 6장의 허용 출처, GPL 계열 0건이다. dev 의존과 build 의존에도 같은 목록을 적용한다.
3. Windows 그래프 밖의 패키지는 검사하지 않는다. 그렇다고 허용 목록이나 허용 출처에 드는 것도 아니다. 제품 빌드에 들어가지 않을 뿐이다.
4. 정책 파일을 이 범위로 바꾸는 일은 gpui를 루트 워크스페이스에 넣는 작업에서 한다. 그 작업이 이 범위의 그래프를 실제 빌드의 그래프와 대조한다.

## 근거

- 제품의 대상은 Windows 하나다(`AGENTS.md` 1절). 설치본에 들어가는 것은 Windows 그래프의 패키지뿐이다.
- S5에서 Windows 그래프의 목록 밖 항목과 GPL 계열은 0건이고, cargo-deny의 판정이 S5의 계산과 같았다.
- (나)의 건별 허용은 빌드되지 않는 코드에 대한 결정을 늘리고, 고정 커밋을 올릴 때마다 다시 해야 한다.

## 결과

- **바뀌는 문서**: `dependencies.md` 5장의 "검사 범위는 사용자 결정 대기" 문장과 6장의 마지막 문단, ADR 색인.
- **위험**
  - Windows 그래프 밖의 패키지는 `Cargo.lock`에 남지만 라이선스를 검사하지 않는다. 의존성 고지문(M8)은 Windows 그래프로 만든다.
  - 대상 필터를 쓰는 도구의 그래프가 실제 빌드의 그래프와 다를 수 있다. S5는 `cargo metadata --filter-platform`의 결과가 실제 빌드보다 크게(333개) 나온 것을 적었다. 결정 4의 대조가 그래서 필요하다.
- **다시 여는 조건**
  - 다른 OS를 지원하게 되면 다시 본다(사용자 결정의 단서).
  - Windows 그래프에 목록 밖 항목이 들어오면 `dependencies.md` 5장의 표대로 건별로 여쭌다.

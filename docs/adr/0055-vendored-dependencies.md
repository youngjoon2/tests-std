# ADR 0055: 외부 패키지의 소스를 저장소에 담는다

빌드가 쓰는 외부 패키지(crates.io와 git 출처)의 소스를 저장소의 `vendor\`에 담고, cargo가 그곳만 읽게 한다. 왜 그 꼴인지, 무엇을 담고 무엇을 담지 않는지, gate가 무엇을 보고 무엇을 못 보는지 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 구현은 꾸러미 VENDOR | 2026-12-01 | 소유자(지시), 주도 세션(판정 J98) | 소유자 지시(2026-12-01). 지시 `D:\hbstudio-wt\coord\packages\VENDOR\brief.md`의 판정 J98, J99 |

## 맥락

- 소유자 지시(2026-12-01, 말 그대로): "되도록 최대한 로컬 레포에 서드파티로 포함해서 깃에 올리면 좋겠어. 사용자는 github 사용하지 못할 수 있어"
- 그때까지 cargo는 외부 패키지를 처음 빌드할 때 받았다. `Cargo.lock`의 외부 패키지 636개는 crates.io에서 598개, git 저장소 여섯(`zed-industries/zed` 21개, `gfx-rs/wgpu` 13개, `zed-industries`의 `font-kit`, `oo7`, `scap`, `wasm_thread` 하나씩)에서 38개가 온다. gate의 `cargo metadata`는 `--offline` 없이 돌아 PC에 없는 소스를 받았다(검토 FN-F18).
- `Cargo.lock`에는 다른 OS의 패키지도 있다. 그 가운데 MPL-2.0이 셋(`cbindgen`, `dwrote`, `option-ext`), GPL이나 LGPL을 고를 수 있는 것이 둘(`r-efi`, `self_cell`)이다. 다섯 모두 Windows 빌드에 들지 않는다.
- cargo의 디렉터리 소스(`cargo vendor`가 쓰는 꼴)는 폴더마다 `Cargo.toml`과 `.cargo-checksum.json`을 읽는다. cargo는 `Cargo.lock` 전체를 해석하므로 다른 OS의 패키지도 매니페스트가 있어야 한다. 대상 경로 없이 출판된 매니페스트(이때 56개)는 그 자리의 파일로 타깃을 찾고, 없으면 "no targets specified"로 멈춘다.
- 이 PC의 cargo 캐시에서 lock의 모든 패키지를 풀면 약 0.9 GB다. 큰 것은 다른 OS의 `windows` 두 판과 `winapi-*-gnu`다.

## 결정

판정 J98의 1~8을 따른다. 꾸러미가 구현에서 정한 것은 그 아래에 적는다.

1. **담는 것.** `Cargo.lock`의 외부 패키지마다 `vendor\<이름>-<판>\`. 작업공간 전체를 `x86_64-pc-windows-msvc`로 빌드할 때(normal·build·dev 의존, 모든 기능) 컴파일되는 패키지(309개)는 `cargo vendor`가 복사한 소스를 바이트 그대로 담는다. 그 집합은 `cargo tree --workspace --target x86_64-pc-windows-msvc -e normal,build,dev --all-features`가 이름 대는 것이다.
2. **Windows 빌드에 쓰이지 않는 패키지**(327개)는 `Cargo.toml`과, 타깃마다 소스 자리의 빈 파일(대역 파일, 1249개)만 둔다. cargo는 같은 패키지를 같은 타깃으로 읽고, 그 코드는 저장소에 없다. `Cargo.lock`은 바뀌지 않는다.
3. **cargo는 `vendor\`만 읽는다.** `.cargo\config.toml`이 crates.io와 lock의 git 출처 여섯을 디렉터리 소스 `vendor`로 바꿔 쥐고 `[net] offline = true`로 돈다. 그 글은 `tools\vendor.ps1`이 lock의 git 출처로 짓는다.
4. **`tools\vendor.ps1`이 짓는다.** `cargo vendor --locked --offline --versioned-dirs`로 cargo의 캐시에서 복사하고, `cargo metadata`와 `cargo tree`로 각 패키지의 타깃과 빌드 집합을 읽어 위의 꼴로 쓰고, gate와 같은 확인으로 끝낸다. 손으로 고치지 않는다. `Cargo.lock`을 바꾸는 꾸러미는 같은 꾸러미에서 다시 짓는다.
5. **gate.** 새 단계 `vendor`(`links` 다음, `layers` 앞)가 오프라인으로 확인한다: lock과 폴더의 집합, 각 `.cargo-checksum.json`의 꼴과 lock의 패키지 체크섬, 파일마다 SHA-256, 매니페스트만 담는 꼴(cargo가 읽는 타깃과 대역 파일), `.cargo\config.toml`의 글, git이 숨기는 파일과 링크가 없음. 형식, 링크, 이름, private 값, 줄 끝 같은 검사는 `vendor\`를 건너뛴다. `vendor\`는 보호 경로이고, 범위 파일의 `path vendor/**` 그 자체로만 허락된다(파일이 수천이라 정확한 경로로 적을 수 없다).
6. **바이트.** 담은 파일은 `cargo vendor`가 복사한 바이트다. 예외 셋: git 출처의 `Cargo.toml`은 `cargo vendor`가 `cargo package`의 정규화한 꼴로 쓴다(원본은 자기 작업공간을 물려받는다). git의 심볼릭 링크(Windows에서 cargo의 체크아웃은 링크의 글을 파일로 둔다)는 같은 커밋에서 그것이 가리키는 파일의 바이트를 담고, git이 기록한 blob id로 확인한다. `.cargo-checksum.json`은 스크립트가 쓴다(아래 7). 100 MB를 넘는 파일은 없다(가장 큰 것은 다른 OS 패키지의 13 MB).
7. **라이선스.** 패키지는 자기 라이선스 파일을 그대로 지닌다. `third-party\`는 그대로 두고 원천만 `vendor\`로 바꿨다(바이트가 같다). 링크였던 라이선스 파일을 목록이 계속 밝히도록, `.cargo-checksum.json`에 `links`(그 파일이 가리키던 저장소 경로)를 적는다. cargo는 그 항목을 읽지 않고 지나간다. 담은 코드는 모두 cargo-deny가 검사하는 Windows 그래프(5장의 범위) 안에 있다.
8. **툴체인과 MSVC는 담지 않는다.** 네트워크 없는 PC의 길은 `docs\process\setup.md` 12절에 적었다. rustup 툴체인 폴더를 옮기는 길은 `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`가 받아들이고, 단독 설치본은 받아들이지 않는다.
9. **`vendor\.gitignore`**(꾸러미의 결정). 저장소의 `.gitignore`는 `target`이라는 모든 폴더를 숨기는데 `cc`가 `src\target\`을 지닌다. `vendor\.gitignore`의 `!*`가 `vendor\` 아래에 저장소의 무시 규칙이 닿지 않게 한다. 자기 `.gitignore`나 `.gitattributes`를 지닌 패키지는 스크립트가 거부하고 gate가 실패시킨다(지금은 없다).

## 근거

- 판정 1~8은 주도 세션이 지시에 적은 그대로다. 지시가 든 이유: 툴체인 설치본은 GitHub의 파일 한도를 넘고 Git LFS는 GitHub를 거치며 MSVC와 SDK는 Microsoft 라이선스다(8). lock 전체를 담으면 MPL-2.0 소스가 들어가므로 소유자의 허락이 먼저다(2).
- **대역 파일(꾸러미의 결정, 주도 세션의 확인을 청한다).** 판정 2는 "매니페스트만"이고 cargo가 그 꼴로 해석하지 못하면 멈추라고 한다. 매니페스트만 두면 cargo는 56개 패키지에서 "no targets specified"로, `[lib]`에 경로가 없는 10개에서 "can't find library"로 멈췄다. 고른 안은 타깃마다 소스 자리에 빈 파일을 두는 것이다. 코드가 아니고(0 바이트), cargo는 원본과 같은 패키지와 같은 타깃을 읽는다(꾸러미가 캐시의 원본으로 본 것과 견주었다: `cargo tree`의 출력은 같았고, `cargo metadata`의 패키지, 의존, 기능, 라이선스도 같았다. 타깃이 다른 것은 git 패키지 둘뿐이었는데, `cargo vendor`가 정규화하며 패키지 밖을 가리키는 벤치와 시험을 뺀 탓이다). 고르지 않은 안: 필요한 패키지에만 두기(타깃 경로를 TOML로 읽어 가려야 하고 gate도 같은 해석이 필요하다), `Cargo.toml`에 경로를 더해 쓰기(담는 유일한 원본 파일의 바이트가 바뀐다), lock 전체 담기(판정 2가 막는다).
- **집합.** `cargo metadata --filter-platform`의 resolve는 모든 대상과 dev 의존의 기능을 합쳐 400개를 이름 대지만, 빌드가 컴파일하는 것은 기능 해석기를 거친 309개다(`cargo tree`). 소스는 컴파일되는 것만 담는다. cargo-deny는 400개를 검사하므로 담은 코드의 라이선스는 그 검사 안에 있다. 부분 빌드(`-p`, 기본 기능, release)는 같은 해석의 부분집합이다.
- **디렉터리 소스, 압축본이 아니라.** `.crate` 압축본을 담는 로컬 레지스트리라면 바이트를 `Cargo.lock`의 체크섬에 묶을 수 있다. 그러나 `cargo metadata`가 모든 패키지의 압축본을 읽으므로 다른 OS 패키지(MPL 포함)의 코드가 들어가고, 라이선스 파일이 트리에 드러나지 않는다(판정 7). 그래서 판정대로 풀어 담았다.
- **링크를 따라간다.** 링크의 글(`../../LICENSE-APACHE`)을 그대로 담으면 Zed 크레이트의 라이선스 파일이 본문이 아니게 되고 `third-party\`가 바뀐다. 링크를 지원하는 시스템에서 `cargo package`도 가리키는 파일을 담는다.

## 결과

- 새 파일: `vendor\`(636 패키지 폴더와 `.gitignore`, 14,110 파일, 269.5 MB), `tools\vendor.ps1`, 이 기록. 바뀐 것: `.cargo\config.toml`(스크립트가 짓는다), `tools\gate.ps1`(`vendor` 단계, 다른 단계의 `vendor\` 제외, 보호 규칙, 원천이 `vendor\`인 라이선스 파일), `tools\third-party.ps1`(원천), `tools\test-gate.ps1`, `ops\setup.cmd`(J99: 빈 인자 거부), 문서(`tools\README.md` "Vendored sources", `docs\process\setup.md` 6절과 12절, `docs\architecture\dependencies.md` 6장과 7장, `docs\architecture\quality-rules.md` LC-7과 LN-5).
- git에 넣는 크기는 꾸러미 VENDOR의 보고에 있다.
- 받은 트리와 툴체인·MSVC만으로 네트워크 없이 빌드, 시험, gate, 앱 실행 폴더가 된다. 꾸러미가 빈 cargo 홈으로 확인했다(보고).
- **의존성을 바꾸는 꾸러미.** cargo는 `vendor\`로 해석하므로 새 패키지를 찾지 못한다. 그 꾸러미는 매니페스트와 lock을 바꾸고 새 패키지를 받는 동안만 `.cargo\config.toml`의 `[net]`과 `[source...]`를 빼고 네트워크를 쓴다. 그다음 `tools\vendor.ps1`(설정을 되돌려 쓴다), `tools\third-party.ps1`, gate 순서다. 범위에 `vendor/**`, `.cargo/config.toml`, `third-party/**`를 넣는다.
- **gate가 못 보는 것.** 파일의 바이트가 crates.io 압축본이나 git 커밋의 것인지는 오프라인으로 알 수 없다. lock은 압축본의 SHA-256을 갖고 트리는 압축본이 아니라 파일을 갖는다. 한 바이트를 바꾸면 실패하지만(목록의 SHA-256), 파일과 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과한다. cargo의 캐시가 있는 PC에서 `tools\vendor.ps1`을 다시 돌리면 git이 차이를 보인다.
- "어느 폴더도 예외가 아니다"(ACC-7.1)에 예외 하나가 생긴다: `vendor\`. 저자의 글 그대로라서 우리 규칙(LF, ASCII, 옛 이름, private 값, 링크)을 맞출 수 없다.
- cargo는 `vendor\`를 써도 cargo 홈의 패키지 캐시 잠금을 잡는다. 다른 worktree의 cargo와 잠깐 기다릴 수 있다("Blocking waiting for file lock on package cache").

## 대체하는 기록

없다. ACC-7.1(예외 폴더 없음)과 `AGENTS.md`의 보호 목록에 `vendor\`를 더하는 것은 주도 세션이 고친다.

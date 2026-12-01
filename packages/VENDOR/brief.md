# VENDOR 외부 패키지 소스를 저장소에 (구현 에이전트, n5)

- **소유자 지시(2026-12-01, 말 그대로).** "되도록 최대한 로컬 레포에 서드파티로 포함해서 깃에 올리면 좋겠어. 사용자는 github 사용하지 못할 수 있어"
- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/VENDOR`, base는 `scope.txt`의 `base`다.
- **공통.** `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`의 「하지 않는 것」 「보고」 「환경의 주의」를 따른다. 「문서 꾸러미의 몫」은 이 꾸러미에 해당하지 않는다. 이 꾸러미는 자기 범위의 문서를 직접 고친다.
- **판정.** 이 지시의 판정은 J98(아래)이다.

## 지금 (주도 세션이 확인, main e63f52ee)

- **외부 소스.** `Cargo.lock`의 외부 패키지는 두 출처에서 온다.
  - crates.io에서 598개
  - GitHub git 저장소: `zed-industries/zed`(커밋 `e8bc16ac`, 21개), `gfx-rs/wgpu`(13개), `zed-industries/font-kit`, `oo7`, `scap`, `wasm_thread`
- **Windows에 링크되는 것.** `x86_64-pc-windows-msvc`에 링크되는 것은 263개다. crates.io가 249개, zed가 14개다(`third-party/README.md`).
- **gate의 확인.**
  - gate는 라이선스와 출처를 그 대상의 normal·build·dev 의존으로 본다(`deny.toml`의 `[graph] targets`, `tools/gate.ps1`의 `cargo deny check licenses sources`).
  - 어드바이저리 DB는 받지 않는다.
- **lock 안의 MPL-2.0.** `Cargo.lock`에는 MPL-2.0 패키지 셋(`cbindgen`, `dwrote`, `option-ext`)이 있다. Windows 빌드에는 들지 않는 것으로 보인다.
- **크기.** 이 PC의 cargo 캐시에서 lock의 crates.io 패키지를 풀어 두면 약 822 MB다. 큰 것은 `windows` 세 판(약 110 MB씩)과 `winapi-*-gnu` 둘(약 50 MB씩)이다.
- **gate의 `cargo metadata`.** `--offline`이 없다(FN-F18). BB3-FIX-TOOL이 고친 판이 base다.

## J98 판정

1. **담는 것.** 빌드에 쓰이는 외부 패키지의 소스를 저장소의 `vendor/`에 담아 커밋한다.
   - 빌드: 워크스페이스 전체, `x86_64-pc-windows-msvc`, normal·build·dev 의존, 모든 기능. gate가 시험과 clippy에 쓰는 것을 포함한다.
   - 클론(또는 복사)한 트리와 설치된 툴체인·MSVC만으로 바깥 네트워크 없이 빌드, 시험, gate, 앱 실행 폴더가 된다.
2. **Windows 빌드에 쓰이지 않는 패키지.** lock에는 남으므로 cargo의 해석에 필요한 매니페스트만 둔다. 코드는 담지 않는다.
   - 그래서 `Cargo.lock`은 바뀌지 않는다. MPL·GPL 코드도 저장소에 들지 않는다.
   - cargo가 그 꼴로 해석하지 못하면 멈추고 보고한다. lock 전체를 담으려면 MPL-2.0 소스가 들어가므로 소유자의 허락이 먼저다.
3. **cargo는 `vendor/`만 본다.**
   - `.cargo/config.toml`이 crates.io와 git 출처를 `vendor/`로 바꿔 쥐고 오프라인으로 돈다.
   - `vendor/`에 없는 패키지가 필요하면 cargo의 오류로 실패한다. 네트워크로 되돌아가는 길은 없다.
4. **`vendor/`는 스크립트가 짓는다.**
   - `tools\` 아래의 스크립트 하나가 `Cargo.lock`과 cargo의 캐시에서 오프라인으로 짓는다. 손으로 고치지 않는다.
   - gate는 `vendor/`가 그 스크립트가 지을 것과 같은지 오프라인으로 확인한다. 어긋나면 원인이 보이는 실패다.
   - cargo 자신도 빌드 때 `.cargo-checksum.json`과 lock의 해시를 본다.
   - `Cargo.lock`을 바꾸는 꾸러미는 같은 꾸러미에서 `vendor/`를 다시 짓는다.
5. **gate의 트리 검사.** 형식, 옛 이름, private 값, ASCII·LF, 줄 끝 같은 검사는 `vendor/`를 건너뛴다. `vendor/`에는 4의 확인과 라이선스·출처 확인만 닿는다. `vendor/`는 보호 경로다.
6. **바이트.** 담은 파일의 바이트는 원본과 같다(`.gitattributes`의 `* -text`).
   - git이 거부하는 크기의 파일(100 MB 넘음)이 있으면 멈추고 보고한다.
   - 담은 크기(파일 수, 바이트, git 압축 뒤의 크기)를 보고에 적는다.
7. **라이선스.**
   - `vendor/`의 패키지는 저마다 자기 라이선스 파일을 그대로 지닌다.
   - `third-party/`(앱 실행 폴더의 고지문)는 그대로 두고, `vendor/`를 원천으로 읽게 바꾼다.
   - `vendor/`에 든 코드의 라이선스가 모두 `deny.toml`의 허용 갈래로 충족되는지 gate가 본다.
8. **툴체인과 MSVC는 담지 않는다.**
   - Rust 툴체인의 오프라인 설치본은 GitHub의 파일 크기 한도를 넘는다. Git LFS는 GitHub를 거친다.
   - MSVC와 Windows SDK는 Microsoft 라이선스다.
   - 그래서 둘 다 저장소 밖이다. 이 꾸러미는 네트워크 없는 PC가 Rust 1.98.1 MSVC를 갖추는 길을 조사해 `docs\process\setup.md`에 적는다. 예: 오프라인 설치본과 rustup의 관계, `ops\env.ps1`·`ops\setup.cmd`가 그 설치를 받아들이는지.
   - 받아들이지 않으면 바꿀 곳과 까닭을 「리드에게 요청」에 적는다. 툴체인을 설치하거나 지우지 않는다.

## 더 하는 것 (J99, BB3-FIX-TOOL 보고의 요청)

- **`ops\setup.cmd`의 빈 인자.** `ops\setup.cmd ""`와 `ops\setup.cmd apply ""`가 빈 인자를 인자로 보고 2로 거부한다(`build-app.cmd`와 같은 꼴, `packages/BB3-FIX-TOOL/report.md`). 자체 시험이 `setup-cmd-argument` 옆에서 본다.
- **`docs\process\setup.md` 169행.** 외부 소스가 어디서 오는지 적는 그 줄을 J98 뒤의 사실(`vendor/`)로 고친다.

## 수용 기준

1. **네트워크 없이 빌드된다.** 아래를 보고에 적는다.
   - 깨끗한 cargo 홈에서 네트워크 없이 빌드됨을 보인 방법과 결과. 예: `CARGO_HOME`을 `target\` 아래 빈 폴더로 둔 빌드. 환경 변수는 스크립트 실행에서만 쓰고, 제품과 gate는 읽지 않는다.
   - 시험과 앱 실행 폴더(`ops\build-app.ps1`)도 네트워크 없이 됨
2. **gate가 `vendor/`를 지킨다.** `vendor/`의 한 바이트를 바꾸면 실패하고, 빠진 패키지를 넣지 않아도 실패한다. 자체 시험이 이것을 본다.
3. **문서.** `docs\process\setup.md`, `docs\architecture\dependencies.md`, `tools\README.md`, 결정 기록(ADR 0055)이 J98을 적는다.
4. **gate.** 핵심 gate PASS와 자체 시험 PASS.

## 하지 않는 것

- 의존성을 더하거나 빼거나 판을 바꾸지 않는다. `Cargo.lock`과 `Cargo.toml`은 그대로다.
- 바깥 네트워크로 받지 않는다. 캐시에 없는 패키지가 있으면 멈추고 보고한다.

## 보고

공통의 「보고」대로 한다(자기 worktree의 `target\vendor\report.md`에도 둔다). 마지막 줄은 `REPORT VENDOR <커밋> gate=PASS|FAIL`이다.

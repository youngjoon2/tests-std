# VENDOR 보고
- rev: 21 | package: VENDOR | status: done
- branch: pkg/VENDOR | commit: 46da8423eccc4e956c6f6d676a9badfb5e165148 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다. 에이전트는 `target\vendor\report.md`를 쓰지 못했다(하네스가 거절).

## 변경 요약
- **J98-1 담는 것.** `vendor/`에 `Cargo.lock`의 외부 패키지 636개가 있다. crates.io에서 598개, git 출처 여섯에서 38개다.
  - 소스를 통째로 담은 것은 309개다. Windows 빌드(normal·build·dev, 모든 기능)가 컴파일하는 집합이고, `cargo tree --workspace --target x86_64-pc-windows-msvc -e normal,build,dev --all-features`로 잡았다.
  - 빈 cargo 홈으로 네트워크 없이 빌드, 시험, 앱 실행 폴더가 되는 것을 확인했다(수용 1).
- **J98-2 매니페스트만 담는 것.** 나머지 327개는 `Cargo.toml`과 타깃마다 빈 대역 파일만 둔다(대역 파일은 모두 1249개).
  - MPL·GPL 코드는 들어오지 않는다(`cbindgen`, `dwrote`, `option-ext`, `r-efi`, `self_cell`).
  - `Cargo.lock`과 `Cargo.toml`은 그대로다.
- **J98-3 cargo는 `vendor/`만 본다.** `.cargo/config.toml`이 crates.io와 git 출처 여섯을 `vendor`로 바꿔 쥐고 `[net] offline = true`로 돈다. 그 글은 스크립트가 짓는다. `[build] jobs = 2`는 그대로다.
- **J98-4 새 스크립트 `tools/vendor.ps1`(인자 없음).** 하는 일:
  1. `cargo vendor --locked --offline --versioned-dirs`
  2. `cargo metadata`와 `cargo tree`로 타깃과 빌드 집합을 읽는다
  3. 폴더 꼴을 쓰고 config를 쓴다
  4. gate와 같은 확인을 한다

  한 번 도는 데 약 90초다. 다시 돌리면 `0 file(s) written`이다.
- **gate의 새 단계 `vendor`(`links` 다음, `layers` 앞).**
  - `Test-VendorFiles`(cargo 없이):
    - lock과 폴더의 집합
    - `.cargo-checksum.json`의 꼴과 lock 체크섬
    - 파일마다 SHA-256, 목록 밖 파일 없음
    - `vendor/.gitignore`, 링크 없음, git이 숨기는 파일 없음, config 글
  - `Test-VendorShape`(`cargo metadata --offline`과 cargo tree): 각 패키지를 그 폴더에서 읽는지, 매니페스트만 담은 꼴이 맞는지.
  - FN-F18이 닫혔다. gate의 metadata에 `--offline`이 붙었다.
- **J98-5 트리 검사와 범위.**
  - format, links, `layers`의 파일 검사, scans, compiled-sources는 `vendor/` 밖만 읽는다.
  - `vendor/` 아래의 변경은 범위 파일에 `path vendor/**`가 그대로 있을 때만 허락된다.
  - core 모드는 그 변경을 작업공간 전체 변경으로 노트에 적는다.
- **J98-6 바이트.** `cargo vendor`가 복사한 바이트 그대로다. 예외는 셋이다:
  - git 패키지의 `Cargo.toml`: `cargo vendor`의 정규화
  - git 심볼릭 링크 14개: 가리키는 파일의 바이트로 담고, blob id로 확인했다
  - `.cargo-checksum.json`: 스크립트가 쓴다

  100 MB를 넘는 파일은 없다.
- **J98-7 라이선스.**
  - `third-party/`는 원천이 `vendor/`로 바뀌었고 바이트는 그대로다.
  - 링크였던 라이선스 파일의 원래 경로는 `.cargo-checksum.json`의 `links`에 적었다(cargo는 읽지 않는다).
  - 담은 코드는 모두 cargo-deny가 보는 Windows 그래프 안에 있다(309개 ⊂ 400개).
- **J98-8.** `docs/process/setup.md`에 12절 「네트워크 없는 PC」를 새로 썼다.
  - rustup 툴체인 폴더(768 MB)를 옮기는 길은 `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`가 받아들인다.
  - 단독 설치본은 받아들이지 않는다. rustup이 표준 이름의 링크 툴체인을 거부한다.
  - 해 보지 않은 것은 그렇게 표시했다.
- **J99.**
  - `ops\setup.cmd`는 `""`와 `apply ""`를 2로 거부한다. 시험은 셋이다: `setup-cmd-refuses-an-empty-argument`, `…-after-apply`, `setup-cmd-empty-argument-changes-nothing`.
  - `setup.md`의 그 줄을 고쳤다.
- **문서.**
  - `tools/README.md`: 새 절 「Vendored sources」 등
  - `setup.md` 3·6·10·12절
  - `dependencies.md` 5·6·7장
  - `quality-rules.md`: LC-7 새로, LN-5 고침
  - ADR 0055(새로)와 그 색인
- **자체 시험.**
  - 새로 약 45개: `vendor-*`, `vendor-shape-*`, `vendor-stage-*`, `paths-vendor-needs-its-own-entry`
  - 기존 fixture를 맞췄다.

## 수용 기준별 근거
1. **네트워크 없이 빌드된다.** 실행마다 `CARGO_HOME`을 `target\cargo-home-empty`의 빈 폴더로 두고 확인했다.
   - 실행 뒤 그 홈에는 잠금 파일과 `CACHEDIR.TAG`만 있었다. 인덱스, 캐시, 소스, git은 생기지 않았다.
   - 전체 gate 세 번: tests 앞 단계는 모두 통과했다. tests 단계는 세 번 모두 서로 다른 기존 시험 하나에서 멈췄다(요청 6).
   - 같은 빈 홈으로 `cargo test --workspace --all-features --locked --no-fail-fast`를 돌렸다: 시험 바이너리 159개, 6817 통과, 0 실패.
   - `ops\build-app.ps1`도 같은 빈 홈에서 OK다.
2. **gate가 `vendor/`를 지킨다.**
   - fixture gate 사례: `vendor-stage-one-byte-changed`, `vendor-stage-package-missing`(둘 다 FAIL [vendor]), 그 밖 셋
   - 단위 사례: 스물
3. **문서.** `setup.md`, `dependencies.md`, `tools/README.md`, ADR 0055.
4. **gate.** 핵심 gate PASS(4.2분), 자체 시험 `[test-gate] PASS (488 passed, 0 failed)`.

## 설계 결정과 이유
- **디렉터리 소스, 풀어 담기.** 라이선스 파일이 트리에 보인다. `.crate`로 담으면 metadata가 다른 OS 압축본까지 요구해 MPL 코드가 들어온다.
- **빌드 집합은 cargo tree(309)다.** `metadata --filter-platform`(400)은 컴파일되지 않는 판까지 이름 댄다. 대신 그 집합이 deny 검사의 범위다.
- **`vendor/.gitignore`의 `!*`.** 뿌리 `.gitignore`의 `target/`이 `cc-1.11.2/src/target/`을 숨긴다.
- **보호는 폴더 단위다.** 파일이 1만 4천 개다.

## gate 출력
```
[gate] Vendored sources: vendor/ holds the 636 external package(s) of Cargo.lock (598 from crates.io, 38 from 6 git source(s)): 309 with their sources (what a build of the workspace compiles for x86_64-pc-windows-msvc: normal, build and dev dependencies, all features), 327 with their manifest and 1249 empty stand-in(s) for their targets' sources; 13473 file(s), 269.5 MB, each with the SHA-256 its .cargo-checksum.json lists; .cargo/config.toml takes every source from there, offline
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_view_settings (docs/architecture/quality-rules.md), hbs_workspace (docs/architecture/quality-rules.md)]; unresolved readers [hbs_bench]
[gate] Note: workspace-wide files changed (.cargo/config.toml, 14110 file(s) below vendor/); core mode still checks only the selection; the full gate covers the rest
[gate] Compiled sources: 1198 file(s) from 21 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 334 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: `[test-gate] PASS (488 passed, 0 failed)`

## 계약과 다른 점, 남은 것
1. **판정 2의 꼴.** 「매니페스트만」으로는 cargo가 해석하지 못했다.
   - 멈춘 것: 대상 경로 없는 56개는 「no targets specified」, `[lib]` 경로 없는 10개는 「can't find library」.
   - 그래서 타깃마다 0바이트 대역 파일을 두었다.
   - cargo가 읽는 것은 캐시 원본과 같았다: cargo tree, metadata의 의존·기능·라이선스.
2. **gate가 못 보는 것.** 파일과 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과한다. 원본 압축본이나 커밋과의 대조는 오프라인으로 할 수 없다. README와 ADR에 적었다.
3. **의존성을 바꾸는 절차.** 순서는 다음과 같다(README, ADR):
   1. 받는 동안만 `[net]`과 `[source…]`를 뺀다.
   2. `vendor.ps1`을 돌린다.
   3. `third-party.ps1`을 돌린다.
   4. gate를 돌린다.
4. **크기.** 파일 14,110개, 283,875,119 바이트다. vendor의 트리와 blob만 `git pack-objects`로 묶으면 45,379,325 바이트다. 커밋 뒤 git의 자동 gc가 돌았다(에이전트가 부른 것은 아님).
5. **보고 파일.** `target\vendor\report.md`는 쓰지 못했다.
6. **조사 중 연 것.** zed 체크아웃에서 `git ls-files`를 한 번 돌려 GPL 크레이트의 경로 이름이 출력에 나왔다. 소스는 열지 않았다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/architecture/code-map/README.md`.**
  - 1절 표: `vendor/` 행
  - `tools/` 행의 `vendor.ps1`
  - `.cargo/config.toml` 행
  - 「외부 의존이 바뀌면」과 gate 행
- **`docs/spec/functional-spec.md`(FS-QLT).** 오프라인 빌드, gate의 `vendor` 단계.
- **`docs/process/handover.md`.** VENDOR 닫힘과 열린 것.
- **`docs/manual/README.md` 124행.** 소스 빌드에 네트워크가 필요 없다.
- **`docs/architecture/runtime.md` 6.3·6.4절.** 외부 소스는 `vendor\`다.

## 리드에게 요청
1. 판정 2의 대역 파일을 판정해 달라.
2. `AGENTS.md` 7절 보호 목록에 `vendor/`, 6절에 오프라인 빌드를 적어 달라.
3. `lead.md` 4절 J79 문단: `Cargo.lock`을 바꾸는 꾸러미의 범위에 `path vendor/**`와 `protected .cargo/config.toml`을 넣고, `vendor.ps1`을 먼저 돌린다.
4. ACC-7.1(「폴더 예외 없음」, `requirements.md`)과 설계에 `vendor/` 예외를 넣어 달라.
5. 단독 Rust 설치본도 받아들일지 정해 달라(`env.ps1`, `env.cmd`, `setup.cmd`를 바꿔야 한다).
6. **기존 시험.**
   - **결함 하나.** `hbs_plan` 속성 시험 `every_generated_file_of_the_full_grammar_keeps_the_properties`다.
     - 원인: 시험의 `KINDS`(68개, `crates/hbs_plan/tests/scenarios/binding/properties/mod.rs`)에 `PlanKind::SourceNotSampled`가 없다.
     - 그래서 무작위 입력이 그 진단을 내면 실패한다.
     - 최소 실패 입력은 에이전트 메시지에 있다(`uses supply main / uses console uart / group k (param psu supply, psu.off) / test Calls …`).
   - **흔들린 시험 셋.** 각각 한 번 실패했고 다시 돌리면 통과했다.
     - `hbs_cli` `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`
     - `hbs_assist` `a_long_answer_the_server_does_not_read_ends_with_the_close`
     - 자체 시험 `tokens-vanishing-slot-file-is-busy`
7. `cargo vendor`가 빌드 자리를 잡지 않게 하려면 `tools/lib/tokens.ps1`과 `TokenNative.cs`를 바꿔야 한다. 선택 사항이다.

REPORT VENDOR 46da8423eccc4e956c6f6d676a9badfb5e165148 gate=PASS

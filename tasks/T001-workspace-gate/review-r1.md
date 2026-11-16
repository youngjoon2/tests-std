# T001 r1 리뷰
- task: T001-workspace-gate | round: 1 | reviewed_commit: 2ead586b308f7e817835ffc2bca3c33e8c28d18b
- main_at_review: 3ba94e216d56b690c7faafddf65140381ba5bdcd | merge_tree: 2197b51e80db02e6584dfdec2e4653a5ed4586e9
- gate_on_merge: PASS | verdict: 수정 필요

## 수행한 검증

### 0~4단계: 시험 병합

- review worktree `git status --porcelain` 출력 없음(시작 전 detached@e837931).
- `git -C D:\hbstudio rev-parse main` = 3ba94e2. 지시서 base(e837931) 뒤로 main에 커밋 두 개(951d1ac, 3ba94e2)가 있다. 보고 커밋의 merge-base는 e837931이다.
- `git switch --detach 3ba94e2` 뒤 `git merge --no-ff --no-edit 2ead586`: 충돌 없음, 커밋 훅에 막히지 않음(setup.md 3.4 (2)의 관측: review worktree의 시험 병합은 훅에 막히지 않았다). 병합 커밋 4b479b0(버리는 커밋), `HEAD^{tree}` = 2197b51e80db02e6584dfdec2e4653a5ed4586e9.
- 변경 21개 경로(`git diff --stat 3ba94e2...2ead586`): Cargo.lock, Cargo.toml, clippy.toml, rustfmt.toml, deny.toml, crates/hbs_{agent,catalog,debug,doc,hilbench,plan,rpc}/{Cargo.toml,src/lib.rs}, tools/gate.ps1, tools/test-gate.ps1. 모두 지시서의 수정 가능 경로 안이다. 보호 경로 변경(Cargo.toml 전부, Cargo.lock, deny.toml, tools/**)은 모두 "이번에 허용하는 보호 경로"에 있다. `.cargo/`는 바뀌지 않았다.
- 커밋 메시지 `T001: add core workspace and task validation gate`, 브랜치 `task/T001-workspace-gate` = 2ead586.

### 5단계: gate

main에 gate가 아직 없다. 그래서 reviewer.md 3절과 workflow.md 2절에 따라 후보 커밋의 `tools\gate.ps1`(250줄)과 `deny.toml`을 처음부터 끝까지 읽은 뒤, 시험 병합 트리에 있는 그 사본을 실행했다. 정책 파일(deny.toml)도 같은 후보 사본이다. 호출:

```
Set-Location D:\hbstudio-wt\review; D:\hbstudio\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio-wt\review\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md -ChangeBase 3ba94e216d56b690c7faafddf65140381ba5bdcd
```

`hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review`, gate 종료 코드 0. 출력은 맨 아래에 있다.

### 문서에서 미리 계산한 기대값 (구현을 읽기 전)

| 항목 | 문서가 요구하는 것 | 근거 |
|---|---|---|
| 모듈 | 순수: hbs_doc, hbs_catalog, hbs_plan, hbs_debug / IO: hbs_rpc, hbs_hilbench, hbs_agent | overview.md 4장, AGENTS.md 4절 |
| 내부 의존 | debug→plan, plan→doc·catalog, hilbench→rpc, agent→rpc만. 위 계층(IO)으로 가는 순수 모듈의 의존 없음. agent→hilbench 없음(권장 초안) | overview.md 5장과 보충 |
| R1 | 순수 모듈의 일반 의존에 워크스페이스 밖 패키지 0. dev 의존(proptest)은 허용 | overview.md R1과 보충, dependencies.md 1장 |
| 라이선스 | Apache-2.0, MIT, BSD, ISC, Zlib, Unicode. OR는 하나라도 허용이면 통과. 표기 없음은 목록 밖. dev·빌드 의존에도 같은 목록. GPL 계열 0건 | dependencies.md 5장 |
| 출처 | crates.io, `https://github.com/zed-industries/zed`(한 커밋 고정). 그 밖의 git·레지스트리 불허 | dependencies.md 6장 |
| lint | clippy 경고 0. 테스트 밖 unwrap/expect/dbg!/todo! 거부 | quality-rules.md LN-2·LN-3 |
| 호스트 | 빌드 전에 MSVC 호스트와 1.98.1 확인 | quality-rules.md LN-6, 지시서 "그 밖의 제약" |
| 보호 경로 | 모든 Cargo.toml, Cargo.lock, deny.toml, rust-toolchain.toml, .cargo/, tools/, ops/, AGENTS.md, CLAUDE.md, .gitattributes, docs/ | AGENTS.md 6절 |

구현 대조: `cargo metadata --format-version 1 --locked --offline`의 내부 의존은 `hbs_agent->hbs_rpc, hbs_debug->hbs_plan, hbs_hilbench->hbs_rpc, hbs_plan->hbs_catalog,hbs_doc`이고 나머지 셋은 의존이 없다. 기대값과 같다. 외부 패키지는 0개, Cargo.lock은 내부 패키지 7개뿐이다. gate의 방향 표(gate.ps1:121-126)는 위 기대값과 같다. 순수→IO와 agent→hilbench는 거부하고 IO→순수는 허용한다. deny.toml의 SPDX 목록은 문서의 BSD·Unicode를 BSD-2/3-Clause, Unicode-DFS-2016·Unicode-3.0으로 좁혔다. S5 확정 전이라는 이유를 보고서에 적었으므로 결함으로 보지 않는다.

### 7단계: 찔러 보기 (임시 변경, 커밋하지 않음, 경우마다 HEAD로 되돌림)

시험 병합 트리(4b479b0)에서 실행했다. 시험 스크립트와 로그는 review worktree의 `target\` 아래에 두었고 리뷰를 마친 뒤 지웠다. 외부 크레이트 fixture는 `target/review-probe/ext`(이름 `probe_ext`, 내용 없는 lib)이고 루트 `[workspace]`에 `exclude = ["target/review-probe"]`를 넣은 뒤 `cargo generate-lockfile --offline`로 lock을 만들었다. 개발자의 `tools\test-gate.ps1`은 실행하지 않고 경우마다 따로 만들었다. 기본 호출은 위 5단계와 같다(-ChangeBase 3ba94e2).

| 경우 | 입력 | 결과 | 기대와 |
|---|---|---|---|
| unwrap | hbs_doc lib.rs에 `pub fn probe(v: Option<u32>) -> u32 { v.unwrap() }` | exit 1, `FAIL [clippy]`, `error: used unwrap() on an Option value` | 맞음 |
| expect / dbg / todo | 같은 자리에 `v.expect("x")` / `dbg!(v)` / `todo!()` | 각각 exit 1, `FAIL [clippy]`, 해당 lint 오류 | 맞음 |
| 경고 | `let x = 1;`(쓰지 않는 변수) | exit 1, `FAIL [clippy]`, `error: unused variable` | 맞음 |
| rustfmt | `pub fn probe( )->u32{1}` | exit 1, `FAIL [format]: cargo failed (exit 1)` | 맞음 |
| CRLF toml | crates/hbs_doc/Cargo.toml을 CRLF로 | exit 1, `FAIL [format]: LF required; CR byte found in source: crates/hbs_doc/Cargo.toml`, clippy 진입 없음 | 맞음 |
| 비ASCII ps1 | tools/test-gate.ps1 끝에 `# 한` | exit 1, `FAIL [format]: PowerShell 5.1 scripts must be ASCII: tools/test-gate.ps1` | 맞음 |
| 범위 밖 새 파일 | 루트에 untracked `notes.txt` | exit 1, `FAIL [paths]: Outside allowed paths: notes.txt` | 맞음 |
| 보호 경로 삭제 | `docs\plan.md` 삭제(작업 트리) | exit 1, `Outside allowed paths: docs/plan.md` + `Protected path not authorized by brief: docs/plan.md` | 맞음 |
| 보호 경로 staged | rust-toolchain.toml 수정 후 `git add` | exit 1, 범위 밖 + 보호 경로 두 줄 | 맞음 |
| 보호 허용 "없음" | 지시서 사본(`target\review-probe\리뷰 시험\brief.md`, 한글·공백 경로)에서 "이번에 허용하는 보호 경로"를 `- 없음`으로. 트리는 그대로 | exit 1, Cargo.lock, Cargo.toml, crates/*/Cargo.toml 7개, deny.toml, tools/gate.ps1, tools/test-gate.ps1 각각 `Protected path not authorized`. lib.rs·clippy.toml·rustfmt.toml은 걸리지 않음 | 맞음 |
| 보호 허용 빈 절 | 같은 사본에서 그 절을 비움 | exit 1, `FAIL [toolchain]: Brief section '이번에 허용하는 보호 경로' has no entries` | 실패는 맞음. 단계 이름은 F2 |
| -ChangeBase 생략 | 시험 병합 트리에서 -ChangeBase 없이 | exit 1, main 쪽 변경(docs/process/herdr.md, docs/process/setup.md, ops/dispatch.ps1)이 범위 밖·보호 경로로 거부됨 | 맞음(fail closed). 시험 병합에서는 -ChangeBase가 필수 |
| GNU 호스트 | 개발자와 다른 경로: gate 프로세스에 `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` | exit 1, `FAIL [toolchain]: Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu ... No build started.`, `START format` 없음 | 맞음 |
| 순수 target 의존 | hbs_doc `[target.'cfg(windows)'.dependencies] probe_ext`(MIT) | exit 1, `FAIL [dependencies]: R1: pure module hbs_doc has an external normal dependency: probe_ext` | 맞음 |
| 순수 optional 의존 | hbs_doc `probe_ext = { ..., optional = true }`(MIT) | exit 1, 위와 같은 R1 | 맞음 |
| 순수 dev 의존 | hbs_doc `[dev-dependencies] probe_ext`(MIT) | exit 0 PASS | 맞음(R1은 일반 의존 기준) |
| 순수→IO | hbs_catalog → hbs_rpc | exit 1, `Dependency direction: hbs_catalog -> hbs_rpc is not allowed` | 맞음 |
| agent→hilbench | hbs_agent → hbs_hilbench | exit 1, `Dependency direction: hbs_agent -> hbs_hilbench is not allowed` | 맞음 |
| lock 낡음 | hbs_rpc → hbs_doc 추가, lock 갱신 없음 | exit 1, `FAIL [clippy]`, `cannot update the lock file ... because --locked was passed` | 맞음 |
| GPL 일반 의존 | hbs_rpc → probe_ext `license = "GPL-3.0-only"`(publish 키 없음) | exit 1, `error[rejected]`(아래 "정책 사본 우선" 경우의 입력이 이것이다) | 맞음 |
| GPL dev 의존 | hbs_rpc `[dev-dependencies]`, GPL-3.0-only | exit 1, `error[rejected]`, `FAIL [dependencies]` | 맞음 |
| GPL build 의존 | hbs_rpc `[build-dependencies]`, GPL-3.0-only | exit 1, `error[rejected]`, `FAIL [dependencies]` | 맞음 |
| MPL | hbs_rpc 일반 의존, `MPL-2.0` | exit 1, `error[rejected]` | 맞음 |
| 라이선스 없음 | license 필드 없음 | exit 1, `error[unlicensed]: probe_ext = 0.0.0 is unlicensed` | 맞음 |
| OR 표현 | `MIT OR GPL-3.0-only` | exit 0 PASS | 맞음(dependencies.md 5장: 하나라도 허용이면 된다) |
| **GPL + publish=false** | hbs_rpc 일반 의존, `license = "GPL-3.0-only"`, `publish = false` | **exit 0, `licenses ok, sources ok`, `[gate] PASS`** | **틀림 → F1** |
| 정책 대조 | 위와 같은 입력, 정책 사본 deny.toml에서 `ignore = true`만 `false` | exit 1, `error[rejected]` GPL-3.0-only(워크스페이스 멤버 7개도 unlicensed로 나옴) | F1의 원인 위치 확인 |
| 예외 파일 | 루트에 `deny.exceptions.toml` | exit 1, `FAIL [dependencies]: Unapproved cargo-deny license exception file` | 맞음 |
| 정책 사본 우선 | gate와 deny.toml을 `target\review-probe\정책 사본\`에 복사하고 cwd `C:\`(GNU 기본값 폴더)에서 실행. 트리의 deny.toml에는 `GPL-3.0-only`를 허용 목록에 넣고 GPL 의존 추가 | exit 1, `--config ...\정책 사본\deny.toml`, `error[rejected]` | 맞음(트리의 정책이 아니라 gate 사본 쪽 정책을 쓴다) |
| 다른 위치·다른 cwd | 위 정책 사본, cwd `C:\`, 변경 없음 | exit 0 PASS, rustc 확인은 -Tree 기준 MSVC | 맞음 |
| allow 속성 | `#[allow(clippy::unwrap_used)]`(이유 없음)를 붙인 제품 함수의 `v.unwrap()` | exit 0 PASS | 참고: 지시서 기준 밖. "확인하지 못한 것" 참조 |

모든 경우 뒤 `git status --porcelain` 출력 없음을 확인했다.

## 수용 기준 대조

1. 확인됨. 시험 병합 트리에서 env.ps1 뒤 gate PASS, exit 0(아래 출력).
2. 확인됨. GNU 호스트(RUSTUP_TOOLCHAIN 경로)에서 toolchain 단계 exit 1, 이유를 출력하고 format 단계에 들어가지 않음. 보고서의 PATH 경로 시험과 다른 경로로 확인했다.
3. 대부분 확인됨, 라이선스 항목은 미충족(F1).
   - 범위 밖 변경: 확인됨(untracked, 삭제, staged).
   - 허용 안 된 보호 경로: 확인됨.
   - 순수 계층 외부 의존: 확인됨(일반, target 조건, optional).
   - 허용 목록 밖 라이선스: **미충족.** GPL(일반·dev·build), MPL, 라이선스 없음은 거부된다. `publish = false`인 GPL 의존은 통과한다(F1).
   - 테스트 밖 unwrap: 확인됨(expect, dbg!, todo!, 경고도).
   - CRLF 소스: 확인됨(.toml로 확인. .rs는 보고서 시험과 같은 검사 경로).
4. 확인됨. 통과 0, 실패 1, `[gate] FAIL [단계]: 이유`. 단계 이름이 실제 실패 지점과 다른 경우가 있다(F2, 경미).
5. 확인됨. cargo metadata의 내부 의존이 overview.md 5장 화살표와 같다.
6. 확인됨. 보고서에 사용법, 단계별 명령, 3번 시험의 출력 발췌가 있다. 다만 "unpublished workspace 멤버만 라이선스 검사에서 제외하며, 외부 path 의존은 제외하지 않는다. GPL 시험으로 이 구분을 확인했다"는 서술은 사실과 다르다(F1).

## 결함

F1 [주요] deny.toml:22-25 (`[licenses.private]` `ignore = true`). 어긴 요구: 수용 기준 3의 넷째 항목("허용 목록에 없는 라이선스의 의존 추가"에서 gate 실패), 목표 3, dependencies.md 5장(GPL 계열 0건, 표기 없음은 목록 밖), quality-rules.md LC-1.
   실패 방식: 워크스페이스 멤버가 아닌 의존이라도 `publish = false`이면 라이선스 검사에서 빠진다. 재현 입력: `target/review-probe/ext/Cargo.toml` = `[package] name = "probe_ext" / version = "0.0.0" / edition = "2024" / license = "GPL-3.0-only" / publish = false` + 빈 `[workspace]`, 내용 없는 `src/lib.rs`. 루트 `[workspace]`에 `exclude = ["target/review-probe"]`. `crates/hbs_rpc/Cargo.toml`에 `[dependencies] probe_ext = { path = "../../target/review-probe/ext" }`. `cargo generate-lockfile --offline` 뒤 gate를 돌린다. 관찰: dependencies 단계가 `licenses ok, sources ok`, 전체 `[gate] PASS`, exit 0. 기대: `FAIL [dependencies]`와 GPL-3.0-only 거부. 같은 입력에서 정책 사본의 `ignore = true`만 `false`로 바꾸면 GPL-3.0-only가 `error[rejected]`로 거부된다. 그래서 제외가 이 설정에서 온다는 것을 확인했다.
   영향: 허용된 git 출처에서 오는 크레이트는 `publish = false`인 경우가 많다. T002 커밋 37f71b7의 `spikes\gpui`에서 `cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-pc-windows-msvc`로 보면 git 출처 패키지 15개 가운데 13개가 `publish = false`다(collections, derive_refineable, gpui_macros, gpui_platform, gpui_shared_string, gpui_util, gpui_windows, http_client, refineable, scheduler, sum_tree, ztracing, ztracing_macro. 지금은 모두 Apache-2.0). 이 정책이 그대로면 gpui가 들어오는 순간 이 크레이트들의 라이선스는 검사되지 않는다. 같은 출처의 `publish = false` 크레이트가 허용 밖 라이선스여도 gate는 `licenses ok`로 통과시킨다.
   보고서와 어긋나는 점: 보고서는 외부 path 의존은 제외되지 않는다고 했고, GPL 시험으로 그 구분을 확인했다고 적었다. 그 시험의 fixture(tools/test-gate.ps1:89-99 `Set-ExternalLicense`)에는 `publish` 키가 없어서 이 경우를 시험하지 않았다.
   심각도 메모: 지금 병합 트리에 허용 밖 라이선스는 없다. 그래서 "라이선스 위반"(차단)이 아니라 수용 기준 미충족(주요)으로 적었다. 결과는 라이선스 위반이 통과 표시를 받는 것이다. 매니저가 차단으로 올려 판단할 수 있다. 어느 쪽이든 병합을 막는다.

F2 [경미] tools/gate.ps1:188-212. 어긴 요구: 수용 기준 4("실패한 단계를 말한다").
   실패 방식: 지시서 해석 오류와 -Tree 확인 오류가 `Start-Stage 'toolchain'`(188줄) 뒤에 나와서 `[toolchain]` 단계 실패로 표시된다. 재현: "이번에 허용하는 보호 경로" 절을 비운 지시서 사본을 -Brief로 주면 `[gate] FAIL [toolchain]: Brief section '이번에 허용하는 보호 경로' has no entries; use an explicit none entry.`가 나온다. -Brief를 빠뜨리면 `[inputs]`로 나온다. 툴체인은 정상인데 단계 이름은 toolchain이다. 메시지 본문으로 원인은 알 수 있고, 보고서 단계표가 "toolchain/입력"을 한 단계로 적었으므로 경미로 둔다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 출처 검사의 실제 동작: T001에는 외부 크레이트가 없다. 그래서 crates.io(`allow-registry`의 URL 표기와 sparse 인덱스의 대응), Zed git 허용, `required-git-spec = "rev"`, 허용 밖 git·레지스트리 거부를 실제 의존으로 확인하지 못했다. 네트워크 없이 만들 수 없는 입력이다. 외부 의존이 처음 들어오는 작업에서 확인된다.
- "모든 gpui 계열이 같은 커밋"(dependencies.md 6장): gate는 rev 지정만 요구한다. 같은 커밋인지는 기계로 검사하지 않는다. 지금은 해당 의존이 없다.
- gate가 기계로 잡지 않아 리뷰어가 diff로 봐야 하는 것(관찰. 지시서가 gate에 요구하지 않았으므로 결함으로 세지 않았다):
  - 이유 없는 `#[allow(clippy::unwrap_used)]`를 붙인 제품 코드 unwrap은 통과한다(위 시험). LN-4(allow에는 이유)는 gate가 검사하지 않는다. `#[rustfmt::skip]`도 같은 성격이다(시험하지 않음).
  - gate는 `clippy.toml`과 `rustfmt.toml`을 검사 대상 트리에서 읽는다(gate.ps1이 설정 경로를 넘기지 않는다. 코드를 읽어 확인했고 시험하지는 않았다). 이 두 파일은 AGENTS.md 6절의 보호 경로가 아니다. 크레이트 폴더 안의 같은 이름 파일은 `crates/**`를 허용한 지시서에서 경로 검사를 통과한다.
  - 코드 의미 수준의 계층 규칙(순수 계층의 std 파일·프로세스 호출, R2의 그리기, R3 문자열 위치)과 `#[ignore]`. 보고서도 범위 밖이라고 적었다.
- 개발자의 `tools\test-gate.ps1`은 review worktree에서 실행하지 않았다. 같은 성질은 위 표의 경우들로 따로 확인했다.
- 실제 창, hilbench, 벤더 에이전트, 성능 목표: 이 작업과 관계없다.
- main 경로(`D:\hbstudio\tools\gate.ps1`)의 사본으로 실행하는 형식은 병합 전이라 그대로 해 보지 못했다. 대신 다른 위치(한글·공백 폴더)에 둔 사본과 다른 cwd로 동작을 확인했다(위 표).

## gate 출력

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
> git merge-base --is-ancestor e837931fd927a175d2c7202d7269a06e968946de HEAD
> git merge-base --is-ancestor 3ba94e216d56b690c7faafddf65140381ba5bdcd HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md; change-base=3ba94e216d56b690c7faafddf65140381ba5bdcd
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\review\crates\hbs_catalog)
    Checking hbs_rpc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_rpc)
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\review\crates\hbs_hilbench)
    Checking hbs_agent v0.1.0 (D:\hbstudio-wt\review\crates\hbs_agent)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.00s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
   Compiling hbs_catalog v0.1.0 (D:\hbstudio-wt\review\crates\hbs_catalog)
   Compiling hbs_rpc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_rpc)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
   Compiling hbs_hilbench v0.1.0 (D:\hbstudio-wt\review\crates\hbs_hilbench)
   Compiling hbs_agent v0.1.0 (D:\hbstudio-wt\review\crates\hbs_agent)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.22s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-919cee1b7e64148b.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_doc-2de3d97a45d799e9.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --workspace --all-features --locked --config D:\hbstudio-wt\review\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

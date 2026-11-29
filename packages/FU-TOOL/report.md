# FU-TOOL 보고
- rev: 19 | package: FU-TOOL | status: done
- branch: pkg/FU-TOOL | commit: c5e845fda27681933e4e9b62424571b8f00c0a31 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **목표 1, Markdown 링크.** 새 gate 단계 `links`(`format` 뒤, `layers` 앞)와 새 파일 `tools/lib/links.ps1`. 읽기는 C# 5 클래스 `HbsGate.Markdown`(Add-Type, 처음 쓸 때 컴파일)이다: GitHub(CommonMark)가 링크로 그리는 것(인라인 링크와 이미지, 참조 정의, HTML 태그의 `href`·`src`)을 펜스 코드 블록, 코드 스팬, HTML 주석, 자동 링크 밖에서 읽고, 머리 앵커를 github-slugger 꼴(중복은 `-1`, `-2`)로 짓는다. 대상은 트리의 파일(추적과 추적 안 됨, 무시 안 됨: 훑기와 같은 집합)이고 대소문자를 그대로 견준다(GitHub이 견준다). 전체 gate는 모든 Markdown 파일의 모든 링크, 핵심 gate는 바뀐 Markdown 파일의 모든 링크와 다른 Markdown 파일에서 바뀐 경로(그 경로, 지운 경로, 그것을 담은 폴더)로 가는 링크를 본다. 바깥 URL은 따라가지 않는다. 실패는 `links: <파일>:<줄>: '<링크>': <까닭>`.
- **목표 2, 앱 실행 폴더.** `tools/test-gate.ps1`의 `Find-SourceName`·`Get-CodeLayout`을 `tools/gate.ps1`로 옮겼다(`Get-AppLayout`, 입력을 모두 인자로 받는다). gate의 `layers`가 모든 모드에서(정책 `appFolder`가 있으면) 코드가 짓는 배치와 두 스크립트의 목록(`.ps1`의 `$executables`·`$folders`, `.cmd`의 `_hbs_bins`·`_hbs_packages`·`_hbs_folders`)을 견준다: 이름, bin 대상의 패키지, 같은 이름 폴더의 복사, 제품 팩의 `pack.toml`, `with_file_name`의 실행 파일 이름. 자체 시험은 같은 규칙을 다시 짓지 않고 `gate.ps1`의 글에서 함수 넷을 정의해(AST) 쓴다.
- **목표 3, invoke 길.** `layers.json`의 `api` 규칙 `invoke-path`: `hbs_link`, 정의하는 `hbs_wire`·`hbs_engine`, 받는 쪽(`hbs_adapter`, `@drivers`, `hbs_simhost`) 밖의 모든 크레이트에서 `hbs_wire::device::Invoke`, `hbs_wire::device::Method::DeviceInvoke`, 식별자 `into_parts`를 거부한다. 새 규칙 키 `testsFolder`(`skip`|`scan`, 다른 값은 `layers` 실패)로 이 규칙만 크레이트의 `tests\` 폴더를 읽지 않는다(아래 "계약과 다른 점" 1).
- **목표 4, testBins.** `testBins.map`: `hbs_station`에 `hbs_cli`, `hbs_simhost`를 더함(`hbs_testkit`은 있었다), `hbs_view_run: [hbs_testkit]`, `hbs_view_bench: [hbs_cli, hbs_driver_std]`. 핵심 모드의 빌드를 `--bins --examples`로 했다: `hbs_view_bench`의 `approval` 시험은 `hbs_cli`의 example `approval_session.exe`를 쓰는데, `--bins`만으로는 그것이 지어지지 않는다.
- **목표 5, `hbs_rpc` 시험.** 파일 이동: `tests/contract.rs`→`tests/contract/mod.rs`, `tests/mcp.rs`→`tests/mcp/mod.rs`, `tests/mcp_support/peer.rs`→`tests/mcp/peer.rs`, `tests/transport.rs`→`tests/transport/mod.rs`. 새 뿌리는 `tests/hbs_rpc.rs`이고 모듈 `contract`, `mcp`, `support`, `transport`를 묶는다.
  - `support`는 뿌리 모듈이 되어 `mcp`와 `transport`가 함께 쓴다. 전에는 `mcp`가 `support/kit.rs`를 `#[path]`로 따로 넣었다.
  - 시험의 몸은 그대로다. 바뀐 것은 모듈 경로와 시험의 전체 이름 문자열뿐이다: `supervised("<이름>")` 59곳에 `mcp::`/`transport::`를 붙였고, MCP 상대의 `--exact peer::entry`가 `mcp::peer::entry`가 되었다(`support::peer::entry`는 그대로).
  - `integrationTests.exempt`를 비웠다.
- **목표 6, 문서.**
  - `tools/README.md`: 파일 표, 단계 표, 새 "Markdown links" 절, Executables for tests, Layer policy의 `integrationTests`·`testsFolder`·`testBins`·`appFolder`, Forbidden APIs의 invoke-path, App folder의 "Kept in step", Self-tests의 Covered, 정책 결정 20 고침과 37~40 새로.
  - `docs/process/workflow.md`: 1절의 문서 꾸러미 링크 검사, 8절 gate 표에 `links`, `layers`의 앱 폴더, `tests`의 example.
  - `docs/architecture/quality-rules.md` HB-11 확인 칸: 이전 글을 두고 "뒤에 바뀜"을 덧붙였다.
- **자체 시험.** `tools/test-gate.ps1`에 새 사례를 더했다(아래 표). 복사하는 파일에 `tools\lib\links.ps1`, 고정 정책에 `invoke-path` 꼴의 규칙, 통과 줄의 단계 목록에 `links`를 넣었다.

## 수용 기준별 근거

**1. 목표마다 그것이 잡는 변이를 넣어 실패를 보고 되돌렸다.** 모두 이 worktree에서 돌리고 `git checkout`이나 지우기로 되돌렸다(마지막에 `git status`가 비었다). 범위 밖 파일의 변이는 범위 파일 사본(`target\fu-tool\scope-mutation.txt`: 이 꾸러미의 범위에 경로 둘을 더함)으로 돌렸다.

| 목표 | 넣은 변이 | gate의 줄 |
|---|---|---|
| 1 | `docs/process/workflow.md`의 앵커 `#markdown-links-links-stage-liblinksps1`을 `#markdown-links`로 | `[gate]   links: docs/process/workflow.md:29: '../../tools/README.md#markdown-links': no heading #markdown-links in tools/README.md` / `[gate] FAIL [links]: 1 broken link(s) in 1 Markdown file(s) (listed above)` |
| 1 (실제 트리) | 변이 없이 main의 트리 그대로, 전체 모드 | 아래 2의 9줄. 손 검사가 링크로 세지 않은 9곳이다 |
| 2 | 크레이트만: `crates/hbs_cli/src/install.rs`의 `SIM_HOST`를 `"hbs-simulator.exe"`로(핵심 gate) | `[gate]   app folder: no bin target of the workspace builds hbs-simulator.exe, which the code finds as the simulator host beside hbs.exe (Install::sim_host)` / `[gate]   app folder: ops/build-app.ps1 does not lay out hbs-simulator.exe, ...` / `[gate]   app folder: ops/build-app.ps1 lays out hbs-sim.exe, which the code does not find in the app folder` / 같은 둘이 `ops/build-app.cmd`로 / `[gate] FAIL [layers]: 5 layer violation(s) (listed above)` |
| 3 | `crates/hbs_cli/src/main.rs` 끝에 `const _PROBE: hbs_wire::device::Method = hbs_wire::device::Method::DeviceInvoke;`(핵심 gate) | `[gate]   hbs_cli: crates/hbs_cli/src/main.rs:585: [invoke-path] uses hbs_wire::device::Method::DeviceInvoke (forbidden: hbs_wire::device::Method::DeviceInvoke)` / `[gate] FAIL [layers]: 1 layer violation(s) (listed above)` |
| 4 | `testBins.map`에서 `"hbs_view_run": ["hbs_testkit"]` 줄을 빼고 `target\debug\hbs-peer.exe`를 지운 뒤 `crate hbs_view_run`을 더한 범위로 핵심 gate | 실행 파일 빌드(`> cargo build`)가 0번, `built replay peer: 지정된 파일을 찾을 수 없습니다. (os error 2)`, `test run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice ... FAILED` 외 셋, `[gate] FAIL [tests]: cargo test failed (exit 101)` |
| 5 | `crates/hbs_rpc/tests/extra.rs`(`#[test] fn extra() {}`)를 더함 | `[gate]   hbs_rpc has 2 integration test targets (extra, hbs_rpc); the artifact policy allows 1 per crate` / `[gate] FAIL [layers]: 1 layer violation(s) (listed above)` |

**목표 4의 확인 방법(깨끗한 target).**
- 출발 상태: 이 worktree의 `target\`은 처음에 없었다. 이 꾸러미의 핵심 gate를 돌린 뒤에도 `target\debug\`에는 실행 파일이 없었다(목록 줄 `before: `가 비었다).
- 돌린 것: 그 상태에서 이 꾸러미의 범위에 `crate hbs_station`, `crate hbs_view_run`, `crate hbs_view_bench`를 더한 사본(`target\fu-tool\scope-testbins.txt`)으로 핵심 gate를 돌렸다.
- 실행 파일이 나오는 길: 시험 전의 빌드는 `> cargo build -j 2 -p hbs_cli -p hbs_simhost -p hbs_testkit -p hbs_driver_std --bins --examples --all-features --locked` 하나뿐이다. 세 크레이트의 `cargo test -p`는 다른 패키지의 bin이나 example을 짓지 않는다.
- 결과: `[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)`. 시험 줄:
  - `hbs_station`: `test probes::test_binaries_and_pack_can_form_the_scratch_install ... ok`(`hbs.exe`, `hbs-sim.exe`, `hbs-peer.exe`)
  - `hbs_view_bench`: `test approval::tests::live::product_engine_evidence_is_painted_before_and_after_protection_readback ... ok`(`examples/approval_session.exe`, `hbs-driver-std.exe`). 이 시험은 `src/approval.rs`가 넣는 단위 시험(34개) 가운데 하나다.
  - `hbs_view_run`: `test run::second_stop::... ok`와 `run::saved_current_input_opens_one_session_and_reuses_the_selection ... ok`(`hbs-peer.exe`)
- 반대 사례: 위 표의 4다.

**2. 지금 main 트리에서 새 검사.** 전체 gate `-Mode full -Tree D:\hbstudio-wt\n2`(보고한 커밋)의 `links` 단계는 **실패한다**. GitHub은 아래 9개를 링크로 그리는데, 가리키는 파일이 없다. 고치지 않았다(지시의 판단 2, 범위 밖).

```text
[gate] Links: every one of 140 Markdown file(s); 4019 relative link(s) checked, 2032 with an anchor; 78 external link(s) not followed (no network)
[gate]   links: docs/interfaces/hbs_control_mcp.md:141: '`허용됨`': no file or folder docs/interfaces/`허용됨` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_control_mcp.md:141: '`거부됨(사람)`': no file or folder docs/interfaces/`거부됨(사람)` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_shell.md:1608: 'OD-12': no file or folder docs/interfaces/OD-12 in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_shell.md:1881: 'OD-12': no file or folder docs/interfaces/OD-12 in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_view_bench.md:69: '`bench-page-discover`': no file or folder docs/interfaces/`bench-page-discover` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_view_bench.md:69: '`bench-page-identify`': no file or folder docs/interfaces/`bench-page-identify` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/interfaces/hbs_view_bench.md:69: '`bench-page-connect`': no file or folder docs/interfaces/`bench-page-connect` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/spec/zed-reference.md:2267: '`Z:docs/src/multibuffers.md:39`': no file or folder docs/spec/`Z:docs/src/multibuffers.md:39` in the tree (tracked and untracked, not ignored)
[gate]   links: docs/spec/zed-reference.md:2330: '`Z:docs/src/running-testing.md:27`': no file or folder docs/spec/`Z:docs/src/running-testing.md:27` in the tree (tracked and untracked, not ignored)
[gate] FAIL [links]: 9 broken link(s) in 4 Markdown file(s) (listed above)
```

- **까닭.** 대괄호 낱말 바로 뒤의 괄호가 목적지로 읽힌다.
  - ``[허용](`허용됨`)``은 목적지가 `` `허용됨` ``인 링크다. CommonMark는 `]`에서 목적지를 먼저 읽으므로 그 뒤의 백틱은 코드 스팬이 되지 않는다. ``[W](`Z:docs/...`)``도 같은 꼴이다.
  - `[출발점](OD-12 (a))`는 목적지 `OD-12`, 괄호 제목 `a`인 링크다.
- **손 검사와의 대조.** 이 9개를 빼면 링크 수가 4007개로 지시의 손 검사 수와 같다.
- **나머지 단계의 확인.** 이 9곳의 `](`를 작업 트리에서만 `]\(`로 막고 전체 gate를 다시 돌렸다(커밋하지 않고 되돌림). 새 검사의 단계 줄:

```text
[gate] Links: every one of 140 Markdown file(s); 4010 relative link(s) checked, 2032 with an anchor; 78 external link(s) not followed (no network)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 844 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout
[gate] Scans: 3320 files (3308 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] START clippy
```

`invoke-path`와 `integrationTests`(예외 없음)는 `layers`를 통과했다. 이 전체 gate는 `clippy`가 시작될 때 멈췄다. 새 검사의 단계는 그 앞에서 끝나고, 전체 모드의 `clippy`와 `tests` 길은 이 꾸러미가 바꾸지 않았다. 링크 9개가 남는 동안 main의 전체 gate는 `links`에서 실패한다.

**3. `hbs_rpc`의 시험 수.** `.\tools\cargo.ps1 test -p hbs_rpc --all-features --locked`.

```text
전: Running tests\contract.rs ... test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
    Running tests\mcp.rs ... test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
    Running tests\transport.rs ... test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
    (단위 시험 50 passed, 문서 시험 0)
뒤: Running tests\hbs_rpc.rs ... test result: ok. 70 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
    (단위 시험 50 passed, 문서 시험 0)
```

9 + 14 + 47 = 70이다. 핵심 gate의 시험 단계에서도 같은 70이다.

**4. 핵심 gate PASS, 자체 시험 PASS.** 핵심 gate는 아래 "gate 출력". 자체 시험은 `[test-gate] PASS (393 passed, 0 failed)`(보고한 커밋의 트리)이다.

**새 시험과 각 시험이 잡는 변이(공통 규칙 5).**

| 시험 | 잡는 변이 |
|---|---|
| `links-heading-anchors` | 앵커를 지을 때 `_`를 지우거나 `²` 같은 숫자 아닌 수를 남기는 것 |
| `links-heading-repeats-and-forms` | 중복 머리의 `-1`, `-2`를 붙이지 않거나 펜스 안의 `#`을 머리로 세는 것 |
| `links-read-forms` | 코드 스팬보다 목적지를 먼저 읽지 않는 것(``[n](`n`)``을 빼먹음), 참조 정의를 읽지 않는 것 |
| `links-good-tree-passes`, `-counts` | 퍼센트 디코딩이나 `/`로 시작하는 뿌리 기준을 빼는 것, 바깥 링크를 세어 검사하는 것 |
| `links-bad-tree-fails-by-line` | 대소문자를 무시하고 견주는 것(`Other.md`가 지나감) |
| `links-core-checks-what-the-change-reaches`, `links-core-counts` | 핵심 모드가 링크하는 문서의 모든 링크를 보는 것(`nope.md`가 보고됨) |
| `links-full-checks-every-link` | 전체 모드가 바뀐 것만 보는 것 |
| `links-core-anchor`, `links-full-every-file`, `links-core-pass` | gate가 `links` 단계를 빼거나 핵심/전체 모드를 바꿔 넘기는 것 |
| `app-folder-copies-pass` | 검사가 지금의 코드와 스크립트를 거짓으로 거부하는 것 |
| `app-folder-code-renames-an-executable` | 스크립트 목록을 코드의 이름과 견주지 않는 것 |
| `app-folder-code-changes-a-read-line` | 읽는 줄이 사라져도 지나가는 것 |
| `app-folder-code-forms-another-executable` | `with_file_name` 훑기를 빼는 것 |
| `app-folder-ps1-lacks-an-executable` | `.ps1` 목록을 읽지 않는 것 |
| `app-folder-cmd-names-another-package` | bin 대상의 패키지를 견주지 않는 것 |
| `app-folder-cmd-lacks-a-folder` | 폴더 목록을 견주지 않는 것 |
| `app-folder-product-pack-not-in-the-tree` | 제품 팩의 `pack.toml`을 보지 않는 것 |
| `app-folder-in-the-core-gate`, `app-folder-entry-names-both-scripts` | gate가 `appFolder` 정책을 읽지 않거나 핵심 모드에서 검사를 건너뛰는 것 |
| `api-invoke-path` | `testsFolder` `skip`이 `src`까지 빼는 것 |
| `api-invoke-path-skips-the-tests-folder` | `skip`이 `tests\`를 그대로 읽는 것, `except`를 무시하는 것 |
| `api-tests-folder-mode-unknown` | `testsFolder`의 모르는 값을 `scan`으로 받아들이는 것 |
| `layers-two-integration-test-targets` | `integrationTests.max`를 보지 않는 것 |
| `tests-build-examples-of-test-packages` | 핵심 모드 빌드에서 `--examples`를 빼는 것 |
| `core-pass`의 새 무늬 둘 | `links` 줄이나 `App folder` 줄을 찍지 않는 것 |

자체 시험의 사례는 `[test-gate] PASS` 실행에서 통과를 보았다. 실패 쪽은 위 표 1~5의 실제 트리 변이로만 보았다. 자체 시험 사례를 일부러 망가뜨려 돌려 보지는 않았다.

## 설계 결정과 이유

1. **`links`는 새 단계다.** `scans`는 모드와 상관없이 트리 전체를 보는데, 링크 검사는 핵심 모드에서 보는 범위가 다르다. cargo가 필요 없고 1~2초라 `format` 뒤, `layers` 앞에 두었다. 통과 줄에 `links`가 보여 문서 꾸러미가 보고에 붙이기 쉽다.
2. **"링크"는 GitHub이 그리는 것이다.** 사람이 뜻한 것을 짐작하지 않는다(정직성 규칙 1). 그래서 위 9개가 걸린다.
   - 들여쓴 코드 블록, HTML 블록, 표 칸은 모델로 두지 않았고 README에 적었다. 지금 트리에서 그 탓에 생기는 오탐은 없다.
   - 앵커도 글자 그대로 견주고, 대소문자만 다르면 그 사실을 찾은 줄에 적는다.
3. **핵심 모드는 바뀐 것이 깨뜨릴 수 있는 것만 본다.** 지시의 "바뀐 문서와 그 문서로 링크하는 문서"를, 링크하는 문서에서는 바뀐 경로로 가는 링크로 읽었다. 그 문서의 다른 링크는 꾸러미가 바꾼 것과 관계가 없고 전체 gate가 본다. 링크 대상은 `.md`에 한정하지 않았다: 지운 `.rs` 파일로 가는 링크도 깨진다.
4. **앱 폴더 검사는 정책 키 `appFolder`로 켜고, 켜지면 모든 모드에서 돈다.**
   - 읽는 파일이 바뀔 때만 돌리려면 바뀌는 모든 길(매니페스트의 bin 이름, 아무 곳의 새 `with_file_name`)을 알아야 한다. 검사는 1초 남짓이다.
   - 자체 시험의 고정 트리(제품 소스가 없음)에는 키가 없어 "not checked"를 찍고 지나간다. 제품 정책에 키가 있는데 파일이 없으면 실패한다.
   - 읽는 줄(정규식)은 전처럼 코드(`gate.ps1`)에 두었다.
5. **같은 규칙을 두 곳에 두지 않는다.** 범위가 허락한 새 lib 파일은 `links.ps1`뿐이다. 그래서 자체 시험이 `gate.ps1`을 AST로 읽어 함수 넷(`Find-SourceName`, `Get-AppLayout`, `Read-AppScripts`, `Test-AppFolder`)을 그 글 그대로 정의해 쓴다. 그 함수들은 gate의 다른 것에 기대지 않는다. 스크립트 실행 사례(`build-app-*`)는 그대로 두고, 기대하는 배치를 그 함수에서 받는다.
6. **invoke 길의 대상.**
   - `hbs_cli.md` 9절의 목록 가운데 크레이트 경계에서 invoke 길에만 속하는 셋을 거부한다: 본문 `hbs_wire::device::Invoke`, 메서드 `DeviceInvoke`, 확인된 호출 열기 `into_parts`.
   - 연결과 띄우기 이름(`connect_device`, `Connection`, `LaunchSpec`, `.request(`)는 다른 크레이트가 자기 프로토콜에 쓰므로 넣지 않았다. CLI의 소스 시험이 그대로 본다.
   - `into_parts`는 경로가 아니라 식별자로 막는다. 경로로 막으면 `use hbs_engine::*;`(`hbs_cli/src/fixtures/console_tests.rs`)가 glob 규칙에 걸려 오탐이 된다. 지금 트리에서 그 식별자를 쓰는 크레이트는 `hbs_link`와 `hbs_engine`뿐이다.
   - 계약 34c의 터널 호출(`TunnelCall`)은 `hbs_link`의 비공개 타입이라 따로 적을 것이 없다.
   - 문자열 `device.invoke`는 이 규칙이 보지 못한다(README에 적음).
7. **`testBins`는 example까지 짓는다.** 짓는 범위를 패키지 단위로 두는 가장 작은 바꿈이다. 값은 example을 지을 때 그 패키지의 dev 의존도 지어진다는 것이다(README 정책 결정 40). 지도의 꼴(`"crate": ["package"]`)은 그대로다.
8. **`hbs_rpc`의 `support`는 뿌리 모듈이다.** 그래야 상대의 이름 `support::peer::entry`가 그대로 남고 `kit`을 두 번 컴파일하지 않는다. 전에는 `support`에 `transport.rs`의 크레이트 수준 `allow`가 걸렸으므로, 같은 `allow`를 그 선언에 둔다.

## gate 출력

핵심 gate, 보고한 커밋(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\FU-TOOL\scope.txt`)의 마지막 요약부:

```text
[gate] START links
[gate] Links: 22 of 140 Markdown file(s): every link of the 3 changed, and the links to a changed path in 19 other(s); 146 relative link(s) checked, 21 with an anchor; 0 external link(s) not followed (no network)
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 844 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3320 files (3308 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 864 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_rpc]; crate entries []; readers of changed files [hbs_view_settings (docs/architecture/quality-rules.md), hbs_workspace (docs/architecture/quality-rules.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1213 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 331 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

자체 시험(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1`): `[test-gate] PASS (393 passed, 0 failed)`.

## 계약과 다른 점, 남은 것

1. **invoke 길의 훑기는 각 크레이트의 `tests\` 폴더를 읽지 않는다(문서가 정하지 않은 것).**
   - `hbs_cli`의 시험은 본 호출을 해석하려고 `hbs_wire::device::Invoke`와 `Method::DeviceInvoke`를 40곳에서 이름으로 부른다. `tests/gate/crash.rs`는 어댑터 리그에 날 `device.invoke`를 직접 보낸다.
   - `hbs_cli.md` 9절은 소스에 대해서만 정했다. 시험 코드가 invoke 길에 드는지는 어느 문서도 정하지 않는다.
   - 그래서 시험을 고치지 않고 이 규칙만 `tests\`를 빼고 읽는다. `src` 안의 `#[cfg(test)]` 모듈은 읽는다.
   - 다른 모든 API 규칙은 시험도 읽으므로 이것이 유일한 예외다(README 정책 결정 38). 주도 세션의 판단이 필요하다.
2. **받는 쪽의 예외(문서의 읽기).** `hbs_adapter`, 드라이버 셋, `hbs_simhost`는 `device.invoke`를 받아 해석하느라 같은 이름을 쓴다(제품 코드 33곳). 문서의 "invoke 길"을 호스트가 장비 호출로 가는 길로 읽고 예외로 두었다. 그렇게 읽지 않으면 지금 트리가 실패한다.
3. **main 트리의 깨진 링크 9개**(위 수용 기준 2). 이 꾸러미를 병합하면 main의 전체 gate가 `links`에서 실패한다. 핵심 gate는 그 문서나 그 문서가 가리키는 경로를 바꾸는 꾸러미에서만 걸린다.
4. **범위 밖에서 낡아진 글.** 모두 코드 스팬 안의 글이라 링크 검사에는 걸리지 않는다.
   - `docs/interfaces/hbs_rpc.md` 65, 161, 194, 348, 415, 581, 721행: `tests/contract.rs`, `tests/transport.rs`, `tests/mcp.rs`, `tests/mcp_support/peer.rs`의 경로와 MCP 상대의 이름 `peer::entry`(지금은 `mcp::peer::entry`).
   - `docs/architecture/code-map/io.md` 158, 203, 206행: `hbs_rpc` 예외와 시험 대상 셋.
   - `docs/architecture/code-map/app.md` 280행(`hbs_station`의 testBins가 `hbs_testkit`뿐), 1264행(`hbs_view_run`이 testBins에 없음).
   - `docs/architecture/runtime.md` 427행: 어긋남을 자체 시험만 확인한다고 적었다.
   - `docs/spec/functional-spec.md` 246행: `crates/hbs_rpc/tests/contract.rs`.
   - `docs/process/handover.md` 3.4절의 129, 161, 163, 164행: 이 꾸러미가 닫은 항목. 161행의 "아홉 단계"도 낡았다.
   - 설계 16장, `hbs_cli.md` 9절, 요구 ACC-0.2는 지시대로 두었다.
5. `tests\` 폴더를 빼고 읽기 때문에, `hbs_cli`의 시험이 장비 호출을 새로 지어 보내도 gate는 모른다. `hbs_cli`의 `link` 시험도 `src/`만 본다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 바꾸지 않았고 새 외부 도구도 없다(PowerShell 5.1과 Add-Type의 C# 5).

## 리드에게 요청

1. 위 1(시험 폴더를 빼는 것)과 2(받는 쪽의 예외)의 판단. 시험도 읽기로 하면 `layers.json`의 `"testsFolder": "skip"` 한 줄을 지우고 `hbs_cli` 시험 40곳을 정리하는 꾸러미가 필요하다.
2. 깨진 링크 9개를 고치는 문서 꾸러미(FU-DOC가 맞을 것이다). CommonMark에서 링크가 되지 않게 하는 꼴(대괄호 이스케이프 `\[`, 또는 괄호 앞에 다른 글)은 그 꾸러미가 고른다. 이 꾸러미와 그 고침의 병합 차례도 정해야 한다: 고침이 먼저 들어가지 않으면 병합 뒤 main의 전체 gate가 `links`에서 실패한다.
3. 위 4의 낡은 글을 FU-DOC의 범위에 넣기.
4. 확인 방법의 기록은 이 worktree의 `target\fu-tool\`에 있다: 범위 파일 사본 셋과 gate·cargo 로그(`core-final.log`, `core-testbins.log`, `mut-*.log`, `full-final-a.log`, `full-final-b.log`, `test-gate-1.log`, `rpc-before.log`, `rpc-after.log`).

REPORT FU-TOOL c5e845fda27681933e4e9b62424571b8f00c0a31 gate=PASS

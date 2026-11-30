# FU3-LIC 보고
- rev: 21 | package: FU3-LIC | status: done
- branch: pkg/FU3-LIC | commit: f2fc173317572eee2ea62a7edc298013770cebfd | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다. 로그는 `D:\hbstudio-wt\n4\target\fu3\`의 `gate-2.log`(최종 PASS), `test-gate-2.log`(최종 PASS), `gate-mutated.log`, `gate-mutated-2.log`, `gate-mutated-3.log`, `test-gate-mutated.log`다.

## 변경 요약

- **L1 의존성의 라이선스 본문: 고침.**
  - 근거: 새 폴더 `third-party/`가 생겼다.
    - `README.md`: 패키지마다 이름, 판, 출처, 매니페스트의 라이선스 식, 라이선스 파일(본문으로 가는 링크)이 한 줄씩 있다.
    - `texts/<SHA-256 앞 16자리>.txt`: 각 본문을 한 번씩 둔다.
  - 수: 패키지 263개(crates.io 249, Zed 저장소 `e8bc16a…` 14), 묶은 본문 161개(패키지와 파일의 쌍 471개), 526,005바이트.
  - 두 스크립트 `ops\build-app.ps1`, `ops\build-app.cmd`가 이 폴더를 통째로 `target\app\notices\third-party\`에 복사한다. 지우기 전에 폴더가 있는지 먼저 본다.
  - 확인한 시험:
    - `third-party-repository-holds-what-the-script-writes`
    - `third-party-git-link-read-as-the-file-it-names`
    - `build-app-{ps1,cmd}-lays-out-what-the-code-finds`: `notices\third-party\`가 저장소의 폴더와 파일 하나하나 같다.
    - `build-app-both-shells-lay-out-the-same-files`, `build-app-{ps1,cmd}-missing-third-party-leaves-the-folder`
- **L2 어긋나면 gate가 실패한다: 고침.**
  - 근거: `appFolder.notices`가 검사되는 자리와 같은 곳인 gate의 `layers` 단계에서 본다.
    - 앱 배치에서 루트 패키지 여섯을 읽는다.
    - `cargo tree --offline --locked`로 링크되는 패키지를 다시 구한다.
    - 스크립트가 쓸 내용을 지어(`Get-ThirdParty`) 트리의 폴더와 견준다(`Test-ThirdParty`).
  - 자체 시험 21건을 더했다. 앱 폴더 사례 4건과 build-app 사례 2건도 더했다.
- **L3 다시 짓는 길: 고침.**
  - 근거: `tools/third-party.ps1`을 더했다. 사람이 돌리고 인자를 받지 않는다.
    - `cargo metadata --offline --locked`와 `cargo tree --offline --locked`를 쓰고, git은 cargo가 받아 둔 작업 트리를 읽기만 한다.
    - gate의 함수를 gate의 글에서 정의해 쓰므로 규칙은 한 곳에 있다.
  - 쓰는 법은 `tools/README.md`의 새 절 「Third-party licenses」와 Commands에 적었다.
- **바뀐 파일:**
  - 고침: `tools/gate.ps1`, `tools/test-gate.ps1`, `tools/policy/layers.json`, `tools/README.md`, `ops/build-app.ps1`, `ops/build-app.cmd`(ASCII와 CRLF를 지킴), `docs/architecture/dependencies.md`(2장 한 줄, 5장 고지문 줄)
  - 새로 둠: `tools/third-party.ps1`, `third-party/**`

## 수용 기준별 근거

1. **패키지마다 이름, 판, 라이선스 식, 본문이 저장소와 `target\app\notices\`에 든다.**
   - 패키지 263개, 묶은 본문 161개다.
   - 대상: 루트 패키지 6개(`hbs_cli`, `hbs_control_mcp`, `hbs_driver_std`, `hbs_knowledge_mcp`, `hbs_simhost`, `hbstudio`)가 빌드될 때 컴파일되는 외부 패키지다. `x86_64-pc-windows-msvc`, 보통 의존, 그 빌드가 켜는 기능이고, 판은 `Cargo.lock`의 것이다.
   - 본문은 cargo가 받아 둔 소스의 파일을 바이트 그대로 옮겼다.
   - Zed 크레이트 14개의 `LICENSE-APACHE`는 git에서 심볼릭 링크다. cargo가 Windows에서 그 경로만 든 20바이트 파일로 꺼내 둔다.
     - git이 기록한 대로(mode 120000) 같은 커밋의 저장소 뿌리 `LICENSE-APACHE`를 따라갔다. 이 바이트는 blob id로 확인했다.
     - 그 본문은 `crates/hbs_ui/assets/LICENSE-GPUI-APACHE`와 바이트가 같다(시험 `third-party-git-link-read-as-the-file-it-names`).
   - 앱 폴더에 드는 것은 스탠드인 실행으로 확인했다(`build-app-*`). 실물 `target\app\`은 꾸리지 않았다.
   - **라이선스 파일이 없는 패키지 14개**(「추측 금지」의 대로):
     - 해당 패키지: accesskit, accesskit_consumer, accesskit_windows, lyon, lyon_algorithms, lyon_geom, lyon_path, lyon_tessellation, profiling, profiling-procmacros, seahash, svg_fmt, taffy, zune-inflate.
     - 소스에 LICENSE·COPYING 류의 파일이 없다. 행에 「none in the package source; borrowed:」와 매니페스트의 식을 그대로 적었다.
     - 본문은 같은 라이선스인 다른 링크 패키지 serde 1.0.229의 바이트로 채웠다.
       - serde의 `LICENSE-MIT`에는 저작권자 줄이 없어 누구도 잘못 표기하지 않는다.
       - serde의 `LICENSE-APACHE`는 Apache-2.0 조항이다.
     - 12개는 Apache-2.0과 MIT 두 본문을, MIT 단독인 seahash와 taffy는 MIT 본문을 싣는다.
     - 이 대응은 정책 `appFolder.notices.thirdParty.borrowed`에 선언했다. gate는 선언한 라이선스가 빌리는 쪽과 빌려 주는 쪽 매니페스트의 식 모두에 있는지 본다.
2. **패키지를 빼거나, 판을 바꾸거나, 본문을 빼면 gate와 자체 시험이 실패한다.**
   - 고치기 전: 실제 worktree를 잠시 바꿨다. `target\fu3\mutate.ps1`로 adler2 행을 빼고 serde 판을 1.0.229에서 1.0.228로 바꾸고 본문 `texts/7e12e5df4bae12cb.txt`를 지웠다. 커밋하지 않았다.
     - 본문을 지운 상태의 핵심 gate: README의 링크가 먼저 깨져 `links` 단계에서 멈춘다.
       ```
       [gate]   links: third-party/README.md:16: 'texts/7e12e5df4bae12cb.txt': no file or folder third-party/texts/7e12e5df4bae12cb.txt in the tree (tracked and untracked, not ignored)
       ... (같은 링크 4줄)
       [gate] FAIL [links]: 4 broken link(s) in 1 Markdown file(s) (listed above)
       ```
     - 본문을 되돌리고 행 빼기와 판 바꾸기만 둔 핵심 gate, 그리고 본문 하나에 1바이트를 더한 경우:
       ```
       [gate]   third-party: the product executables link adler2 2.0.1 (crates.io) (Cargo.lock), which third-party/README.md does not list
       [gate]   third-party: third-party/README.md lists serde 1.0.228 (crates.io); Cargo.lock has serde 1.0.229 for the product executables
       [gate]   third-party: third-party/texts/7e12e5df4bae12cb.txt is not the bytes of UNLICENSE of aho-corasick 1.1.5; UNLICENSE of byteorder 1.5.0; UNLICENSE of byteorder-lite 0.1.0; UNLICENSE of memchr 2.8.3 in the package source
       [gate] FAIL [layers]: 3 layer violation(s) (listed above)
       ```
     - 세 가지 변이를 함께 건 자체 시험:
       ```
       [test-gate] FAIL third-party-repository-holds-what-the-script-writes -- problems: the product executables link adler2 2.0.1 (crates.io) (Cargo.lock), which third-party/README.md does not list | third-party/README.md lists serde 1.0.228 (crates.io); Cargo.lock has serde 1.0.229 for the product executables | third-party/texts/7e12e5df4bae12cb.txt, the text of UNLICENSE of aho-corasick 1.1.5; UNLICENSE of byteorder 1.5.0; UNLICENSE of byteorder-lite 0.1.0; UNLICENSE of memchr 2.8.3, is not in the tree; packages 263, texts 161, rows without a text 0, files 161 of 162
       [test-gate] FAIL (414 passed, 1 failed)
       ```
       저장소 사례가 실패하면 그 뒤의 third-party 사례는 건너뛴다.
   - 고친 뒤: `tools\third-party.ps1`을 다시 돌렸다(「2 file(s) written」). 작업 트리는 깨끗하고 커밋 `f2fc1733`과 같다.
     - 그 커밋에서 `[test-gate] PASS (435 passed, 0 failed)`(FU3-TOOL 때 408).
     - 아래 「gate 출력」의 `[gate] PASS`.
   - 같은 변이를 사본에서 거는 고정 사례도 자체 시험에 있다. 모두 ok다.
     - 목록 쪽: `third-party-list-lacks-a-package`, `-list-names-another-version`, `-list-gives-another-license`, `-row-names-no-text`
     - 본문 쪽: `-text-taken-out`, `-text-changed`, `-file-more`
     - `Cargo.lock` 쪽: `-lock-links-a-package-less`, `-lock-links-a-package-more`, `-lock-has-another-version`
     - 정책 쪽: `-no-license-file-and-no-declaration`, `-declaration-for-a-package-with-license-files`, `-declaration-of-another-license`, `-declaration-from-a-package-not-linked`, `-entry-shape`
     - 쓰기: `-writer-writes-what-the-check-accepts`, `-writer-refuses-a-link`, `-script-takes-no-argument`
3. **네트워크 없이 두 번 돌려 바이트가 같다.**
   - `third-party\`를 지우고 스크립트를 돌렸다: `[third-party] OK: 162 file(s) written, 0 removed`.
   - 다시 돌렸다: `0 file(s) written, 0 removed`. 파일 162개의 SHA-256이 같다. `README.md`의 SHA-256은 `C271FB8F4D5D7CE43B8E21F4773C8547EE28E462DB033D814CB4E8018591772C`다.
   - cargo는 두 호출 모두 `--offline`이다.
   - 자체 시험 `third-party-writer-writes-what-the-check-accepts`도 본다:
     - 남은 파일과 폴더가 있는 곳에 써서 그 둘을 지운다.
     - 저장소와 같은 바이트를 쓰고, 두 번째에는 아무것도 쓰지 않는다.
4. **핵심 gate PASS(기본 설정)와 `tools\test-gate.ps1` PASS:** 아래 「gate 출력」과 `[test-gate] PASS (435 passed, 0 failed)`.

## 설계 결정과 이유

- **링크되는 집합은 `cargo tree`로 구한다.**
  - 명령: `cargo tree --locked --offline --target x86_64-pc-windows-msvc -e normal --prefix none --format {p} -p <루트>…`
  - 각 줄을 `cargo metadata`의 패키지(이름, 판, 출처)에 대응시킨다.
  - 지시는 `cargo metadata`를 들었다. 그러나 metadata의 resolve는 dev 의존이 켜는 기능(gpui `test-support` 같은 것)까지 합친다. 보통 의존만 걸으면 382개이고, 제품 빌드가 컴파일하는 263개보다 119개 많다(criterion, proptest, windows-capture 등).
  - `cargo tree`는 cargo에 든 하위 명령이다. 도구를 설치하거나 크레이트를 들이지 않았다. `tools\cargo.ps1`의 빌드 자리가 필요 없는 목록에도 이미 있다.
- **절차적 매크로도 포함한다.**
  - 지시의 정의(보통 의존)에 든다. 빠지는 쪽보다 더 드는 쪽이 안전하다.
  - 263개 중 31개는 절차적 매크로와 그것만 쓰는 패키지다. `-e normal,no-proc-macro`이면 232개다(「리드에게 요청」 1).
- **루트는 배치에서 읽는다.** 루트는 `Get-AppLayout`의 실행 파일을 빌드하는 패키지다. 배치에 문제가 있으면 목록은 검사하지 않고 그 사실을 오류로 적는다. 루트가 틀릴 수 있기 때문이다.
- **라이선스 파일의 정의:**
  - 패키지 폴더 바로 아래에서 이름이 LICENSE, LICENCE, COPYING, COPYRIGHT, NOTICE, UNLICENSE로 시작하는 파일(대소문자 무관)과 매니페스트의 `license-file`이다.
  - 그런 이름의 폴더가 있으면 실패해서 눈에 띄게 한다. 지금은 없다.
  - git 소스의 심볼릭 링크는 git의 mode로만 판단하고 내용으로 추측하지 않는다.
- **본문 파일 이름:**
  - 본문은 SHA-256 앞 16자리 이름에 확장자 `.txt`로 둔다. 다른 본문이 같은 이름이 되면 실패한다.
  - 위쪽 패키지의 `LICENSE.md`가 트리의 Markdown이 되면 `links` 단계가 고칠 수 없는 링크를 보게 되기 때문이다.
- **목록 형식:**
  - `README.md` 표다. GitHub와 앱 폴더에서 사람이 읽을 수 있다.
  - 본문 링크는 gate의 `links` 단계가 본다(이번에 472건).
  - gate는 행을 읽어 무엇이 다른지 문장으로 말한다. 그런 문장이 없는데 바이트가 다르면 「is not what tools\third-party.ps1 writes」를 낸다.
- **함수는 한 곳에 둔다.** 규칙 함수는 `tools/gate.ps1`의 새 절 「third-party licenses」에 있다. `tools/third-party.ps1`과 자체 시험은 그 글에서 AST로 정의해 쓴다(기존 앱 폴더 방식). 쓰기 함수 `Write-ThirdParty`는 스크립트에 있고, 자체 시험이 그 글에서 정의한다.
- **스크립트 쪽 기록:** 스크립트의 폴더 이름은 `.ps1`의 `$thirdParty`, `.cmd`의 `_hbs_third_party`다. gate가 정책 `appFolder.notices.thirdParty.folder`와 견준다. 다른 고지문이 그 폴더 안에 놓이면 실패한다.
- **Windows PowerShell 5.1 함정:** PSObject를 든 `List[object]`를 `@()`에 넣으면 「Argument types do not match」로 실패한다. 그 자리는 `.ToArray()`로 썼다.

## gate 출력

```
[gate] Paths: 170 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Links: 24 of 146 Markdown file(s): every link of the 3 changed, and the links to a changed path in 21 other(s); 554 relative link(s) checked, 18 with an anchor; 0 external link(s) not followed (no network)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 871 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them, and notices\ with the 10 license and notice file(s) of the policy entry appFolder.notices; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout; 174 compile-time read(s) under crates/*/src/: 123 of files in the repository's own places, the others of 51 third-party file(s), each with its notices
[gate] Third-party licenses: third-party/ lists the 263 external package(s) that a build of [hbs_cli, hbs_control_mcp, hbs_driver_std, hbs_knowledge_mcp, hbs_simhost, hbstudio] links (Cargo.lock; x86_64-pc-windows-msvc, normal dependencies, the features of that build): 249 from crates.io, 14 from https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288; 161 license text(s), each the bytes of a file of a package source, 162 file(s) compared; 14 package(s) without a license file carry the texts the policy declares
[gate] Compile-time reads: 1596 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Scans: 3576 files (3561 text, 15 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

자체 시험: `[test-gate] PASS (435 passed, 0 failed)`(커밋 `f2fc1733`).

## 계약과 다른 점, 남은 것

- **집합을 구하는 명령.** 지시가 든 `cargo metadata`에 더해 `cargo tree`를 쓴다(「설계 결정」 첫 항목). 둘 다 cargo에 든 명령이고 오프라인으로 돈다.
- **gate가 보지 못하는 것:**
  - 빌린 본문이 정말 선언한 라이선스의 본문인지는 모른다. 선언과 검토가 본다.
  - 패키지 하위 폴더에 있는 본문(`LICENSES/MIT.txt` 같은 것)은 읽지 않는다. 지금은 없다.
  - `AUTHORS` 파일은 라이선스 파일로 보지 않는다.
- **gate가 cargo의 로컬 소스를 요구한다.** 오프라인이므로 로컬에 소스가 없으면 `cargo tree`가 실패한다. 다만 gate의 기존 `cargo metadata`(`--offline` 없음, 바꾸지 않음)가 먼저 돌며 소스를 받아 두므로 gate 안에서는 새 실패가 생기지 않는다. 스크립트는 빌드나 metadata가 소스를 받아 둔 PC에서 돈다(README에 적음).
- **`crates/hbs_ui/NOTICE.md`의 낡은 두 줄**(FU3-TOOL 요청 2)은 범위 밖이라 그대로다.
- **가져온 글의 출처와 라이선스:** `third-party/texts/`의 본문은 각 패키지 소스의 라이선스 파일이다. 출처는 `README.md`의 각 행이다(crates.io의 판, Zed는 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`). GPL 계열 본문은 없다. 그래프는 deny가 이미 본다.
- **private 값:** 목록과 gate 문장에 로컬 소스 경로(사용자 경로)는 쓰지 않는다. scans 단계가 PASS했다.
- **소유자 확인 필요:** 없음. 창을 띄우지 않았고 실물 `target\app\`도 꾸리지 않았다.

## 의존성과 lock 변경

없음. 크레이트, `Cargo.lock`, `deny.toml`을 바꾸지 않았다. 외부 도구도 쓰지 않았다(cargo의 `tree`와 `metadata`, git의 읽기 명령만).

## 문서에 고칠 것

1. **`docs/architecture/runtime.md` 6.3절.**
   - 배치 글 상자의 `notices\`에 `third-party\`를 더한다: 트리의 `third-party\` 사본, 링크되는 외부 패키지의 목록과 라이선스 본문.
   - 「차례」: 지우기 전에 `third-party\`가 트리에 있는지도 본다.
   - 「어긋남의 확인」: gate `layers`가 `cargo tree --offline`으로 링크되는 패키지를 다시 구해 `third-party\`와 견준다. 패키지, 판, 라이선스 식, 본문 바이트, 남는 파일을 본다.
2. **`docs/manual/README.md`(「처음 띄우면」의 폴더 내용).** `notices\`에 저장소 라이선스, 제3자 고지문, 그리고 링크되는 패키지의 라이선스 본문(`notices\third-party\`)이 든다.
3. **`README.md`, `README.ko.md`(「Running a build」).** 위 2와 같은 사실을 적는다.
4. **`docs/process/setup.md` 6절(앱 실행 폴더).** 꾸리는 것에 `notices\third-party\`가 든다. `Cargo.lock`이 바뀌면 `tools\third-party.ps1`을 돌린다.
5. **`docs/process/workflow.md`.**
   - `layers` 줄에 third-party 목록 검사를 더한다.
   - 계약 꾸러미의 절차에 적는다: `Cargo.lock`이 링크되는 패키지나 판을 바꾸면 `tools\third-party.ps1`을 돌리고, 범위 파일에 `path third-party/**`를 둔다.
6. **`docs/process/handover.md` 3.4절.** 「의존성 라이선스 본문」 열림 줄은 닫힘(FU3-LIC, 판정 J77)이다.
7. **`docs/architecture/code-map/README.md`.** 뿌리 폴더 표에 `third-party/`(생성물, 손으로 고치지 않음)를, tools 쪽에 `tools/third-party.ps1`을 더한다.
8. **`docs/architecture/dependencies.md` 5장.** 이 꾸러미에서 고쳤다. FU3-TOOL 「문서에 고칠 것」 6도 함께 반영했으므로 FU3-DOC은 고칠 필요가 없다.

## 리드에게 요청

1. **판단 둘을 확인해 주세요.**
   - (a) 절차적 매크로와 그것만 쓰는 패키지 31개를 포함했다. 빼려면 `Get-ThirdPartyCommand`의 `-e normal`을 `-e normal,no-proc-macro`로 한 군데 바꾸고 스크립트를 다시 돌린다.
   - (b) 라이선스 파일이 없는 14개 패키지에 serde의 본문을 빌려 실었다. 지시의 「추측 금지」가 허용한 방법이다. 정책 `borrowed` 항목을 두고 README 행에 그 사실을 적었다. 소유자 판단이 필요하면 그 항목을 빼면 된다. 그러면 gate가 「holds no license file … names no text for it」로 멈춘다.
2. **절차 문서(보호 경로) 갱신을 부탁합니다.** 의존성을 바꾸는 계약 꾸러미는 범위 파일에 `path third-party/**`를 두고 `tools\third-party.ps1`을 돌려야 한다. `docs/architecture/dependencies.md` 2장에는 적었다. `docs/process/lead.md`와 `workflow.md`는 이 꾸러미의 범위 밖이다.
3. **보고 파일:** 이 본문을 `packages/FU3-LIC/report.md`로 옮겨 주세요.

REPORT FU3-LIC f2fc173317572eee2ea62a7edc298013770cebfd gate=PASS

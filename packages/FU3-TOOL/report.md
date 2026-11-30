# FU3-TOOL 보고
- rev: 21 | package: FU3-TOOL | status: done
- branch: pkg/FU3-TOOL | commit: ff74534b7e5515a018d82ff2f0422595729926c1 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다(쓰기 도구가 하위 에이전트의 보고 파일 쓰기를 막았다). 로그는 `D:\hbstudio-wt\n4\target\fu3\`의 `gate-1.log`, `test-gate-1.log`, `gate-mutated.log`, `test-gate-mutated.log`다.

## 변경 요약

- **T1 앱 실행 폴더의 고지문(UIX 판정 J8): 고침.**
  - 근거: 두 스크립트가 `target\app\notices\`에 파일 열 개를 트리의 경로 그대로 복사한다.
    - 저장소 라이선스 둘: `LICENSE-MIT`, `LICENSE-APACHE`.
    - `crates/hbs_ui/NOTICE.md`, `crates/hbs_ui/assets/LICENSE-ONE-MIT`, `crates/hbs_ui/assets/LICENSE-GPUI-APACHE`.
    - `crates/hbs_ui/assets/fonts/OFL-IBM.txt`, `crates/hbs_ui/assets/fonts/OFL-D2Coding.txt`, `crates/hbs_ui/assets/lucide/LICENSE`.
    - `crates/hbs_shell/NOTICE.md`, `crates/hbs_shell/LICENSE-GPUI-APACHE`.
  - 무엇을 복사하는지는 정책 `tools/policy/layers.json`의 `appFolder.notices`가 적는다. gate의 `layers` 단계(`Get-AppNotices`)가 두 스크립트의 목록, 트리, 제품 소스가 컴파일 때 읽는 파일을 그 항목에 견준다.
  - 확인한 시험(`tools\test-gate.ps1`):
    - `app-folder-notice-*`, `app-folder-asset-*`, `app-folder-crate-notice-not-laid-out`, `app-folder-cmd-notices-elsewhere`, `app-folder-no-notices-entry`, `app-folder-notices-entry-shape`.
    - `build-app-{ps1,cmd}-lays-out-what-the-code-finds`: 꾸린 `notices\`의 이름과 바이트를 본다.
    - `build-app-both-shells-lay-out-the-same-files`, `build-app-{ps1,cmd}-missing-notice-leaves-the-folder`.
    - 게이트 사례 `app-folder-in-the-core-gate`, `app-folder-entry-names-the-notices`.
- **T2 문서: 고침.** 바꾼 곳은 `tools/README.md`다.
  - 「App folder」: 배치 표의 `notices\` 줄, 지금 든 고지문과 그것이 덮는 것의 표, 차례 3, 끝 줄, 「Notices kept in step」.
  - 「Layer policy」의 `appFolder`, 「Gate stages」 표의 `layers`, 「Self-tests」의 다루는 것, 「Policy decisions to confirm」 41.
  - 설명서와 실행 구조의 고칠 줄은 「문서에 고칠 것」에 적었다.
- **바뀐 파일:** `ops/build-app.ps1`, `ops/build-app.cmd`(ASCII와 CRLF를 지켰다), `tools/gate.ps1`, `tools/test-gate.ps1`, `tools/policy/layers.json`, `tools/README.md`.

## 수용 기준별 근거

1. **실린 자산마다 고지문이 있고, 두 길이 같은 배치다.**
   - 자산과 고지문의 대응:

     | 실린 것 | 고지문 |
     |---|---|
     | 글꼴 셋(`hbs_ui` `src/fonts.rs`의 `include_bytes!`) | `OFL-IBM.txt`(IBM Plex Sans KR 둘), `OFL-D2Coding.txt`(D2Coding) |
     | Lucide SVG 48개(`src/icons.rs`) | `lucide/LICENSE` |
     | One 색 값(`src/theme.rs`) | `LICENSE-ONE-MIT` |
     | GPUI API를 옮긴 코드 | `LICENSE-GPUI-APACHE`(hbs_ui, hbs_shell 각각) |
     | 출처 전부 | 두 `NOTICE.md` |
     | 저장소 | `LICENSE-MIT`, `LICENSE-APACHE` |

   - 두 스크립트를 stand-in으로 돌린 결과는 이렇다.
     - `build-app-ps1-lays-out-what-the-code-finds`, `build-app-cmd-lays-out-what-the-code-finds`: `notices\`의 목록이 정책의 파일 열 개와 같고, 바이트(SHA-256)가 저장소 파일과 같다.
     - `build-app-both-shells-lay-out-the-same-files`: 두 셸의 전체 목록이 같다.
   - 두 스크립트의 출력(로그 `build-app-cmd.log`) 끝:
     ```
     [build-app] target\app\templates\ (a copy of templates\)
     [build-app] target\app\notices\ (the licenses and notices, each at its path in the tree)
     [build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe
     ```
   - 트리에 고지문이 없으면 두 셸 모두 `target\app\`을 건드리지 않고 멈춘다(`build-app-*-missing-notice-leaves-the-folder`):
     ```
     [build-app] FAILED: this tree has no file crates\hbs_ui\assets\lucide\LICENSE; target\app\ was not changed.
     ```
2. **고지문 하나를 빼거나 실린 자산 하나를 더하면 gate 자체 시험이 실패한다.**
   - 고치기 전: 실제 worktree를 잠시 바꿔서 확인했다.
     - 변이 ①: `ops\build-app.ps1`의 `$notices`에서 `'crates/hbs_ui/assets/fonts/OFL-IBM.txt'` 줄을 뺐다.
     - 변이 ②: `crates/hbs_ui/src/fonts.rs` 끝에 `include_bytes!("../assets/fonts/Extra.ttf")` 한 줄을, `assets/fonts/`에 그 파일을 더했다.
     - 확인 뒤 되돌렸다. 커밋하지 않았고 작업 트리는 깨끗하다.
   - 핵심 gate(변이 ①만. ②는 범위 밖 경로라 `paths` 단계가 먼저 막는다):
     ```
     [gate]   app folder: ops/build-app.ps1 does not lay out crates/hbs_ui/assets/fonts/OFL-IBM.txt, a notice of the app folder (policy appFolder.notices)
     [gate] FAIL [layers]: 1 layer violation(s) (listed above)
     ```
   - 자체 시험(①과 ②를 함께):
     ```
     [test-gate] FAIL build-app-layout-read-from-the-code -- layout [...], notices in notices\ [...], third-party files read 51; crates/hbs_ui/src/fonts.rs:191: include_bytes! reads crates/hbs_ui/assets/fonts/Extra.ttf, which no notice of the app folder covers (policy appFolder.notices.assets) and which is in no place of the repository's own (appFolder.notices.own) | ops/build-app.ps1 does not lay out crates/hbs_ui/assets/fonts/OFL-IBM.txt, a notice of the app folder (policy appFolder.notices)
     [test-gate] FAIL (371 passed, 1 failed)
     ```
   - 고친 뒤(커밋 `ff74534b`의 내용): `[test-gate] PASS (408 passed, 0 failed)`와, 아래 「gate 출력」의 `[gate] PASS`.
   - 같은 변이를 사본에서 거는 고정 사례도 자체 시험에 있다. 모두 ok다.
     - 고지문을 뺀 곳: `.ps1`(`app-folder-notice-ps1-lacks-one`), `.cmd`(`app-folder-notice-cmd-lacks-one`), 트리(`app-folder-notice-not-in-the-tree`), 정책 항목(`app-folder-notice-entry-lacks-a-font`).
     - 더한 것: 덮이지 않은 글꼴(`app-folder-asset-without-notice`), 이름을 못 짓는 읽기(`app-folder-asset-read-not-named`).
     - 덮이는 경우: Lucide 폴더의 아이콘 하나는 그 항목이 덮어 통과한다(`app-folder-asset-covered-by-its-entry`).
3. **핵심 gate PASS(기본 설정):** 아래 「gate 출력」.

## 설계 결정과 이유

- **대응은 정책에 적는다. 이름에서 읽지 않는다.**
  - `appFolder.notices`의 키는 `folder`, `repository`, `sources`, `assets`, `own`이다.
    - `sources`: crate의 `NOTICE.md`와, 그것이 소스 안의 제3자 코드·값에 대해 적은 라이선스.
    - `assets`: `{ files, notices }`의 목록.
    - `own`: 파일이 저장소 자신의 것인 자리. `conformance/`, `docs/`, `fixtures/`, `packs/`, `templates/`, `crates/*/src/`, `crates/*/tests/`다.
  - 지시가 「같은 자리」로 정책 `appFolder`를 가리켰다. 정책은 리드가 고치는 보호 경로다.
- **"실린 것"은 코드에서 읽는다.**
  - gate의 토큰 기반 스캔 `Get-CompileReads`를 쓴다. `crates/*/src/` 아래 `.rs`의 `include_str!`/`include_bytes!`이고, `src/fixtures/`는 뺀다(`layers`가 제품 빌드에서 이미 막는다).
  - 각 읽기는 `assets`에 덮이거나 `own` 자리에 있어야 한다. 아니면 실패다.
  - `assets`의 파일이나 패턴마다 그것을 읽는 곳이 있어야 한다. 낡은 고지 항목도 실패다.
  - 이름을 짓지 못하는 읽기(`concat!`, `macro_rules!` 안)도 실패다. 어떤 고지가 필요한지 알 수 없기 때문이다.
- **실행 파일 여섯이 링크하는 크레이트만 보지 않았다.** 모든 crate의 `src/`를 본다. 이미 있는 `with_file_name` 훑기와 같은 정의이고, 좁아지는 일은 없다(작업공간 51개 가운데 48개가 링크된다).
- **모든 `crates/*/NOTICE.md`는 고지문 목록에 있어야 한다.** 코드에서 볼 수 없는 One 색 값과 GPUI 개작은 `sources`의 선언으로만 덮인다. README 41에 이 한계를 적었다.
- **고지문은 트리 경로 그대로 둔다.** `LICENSE-GPUI-APACHE` 둘의 이름이 부딪치지 않는다. `NOTICE.md`의 상대 링크(`assets/fonts/OFL-IBM.txt` 같은 것)가 앱 폴더 안에서도 맞는다. 본문은 저장소 파일을 바이트 그대로 복사하고, 새 글은 짓지 않았다.
- **스크립트의 형식과 확인.**
  - `.ps1`은 `$noticeFolder = 'notices'`와 `$notices = @( ... )`(경로는 `/`)이다.
  - `.cmd`는 `set "_hbs_notice_folder=notices"`와 `set "_hbs_notices=..."`(경로는 `\`)이다.
  - gate가 두 목록과 폴더 이름을 읽어 정책과 견준다. `.cmd` 경로에 `/`가 있으면 실패다.
  - 두 스크립트는 `target\app\`을 지우기 전에 고지문이 모두 있는지 먼저 본다.
- **`Resolve-RepoPath`와 `Get-CompileReads`를 손봤다.** `$script:Ordinal`을 지역 값으로 바꿔 스크립트의 다른 것에 기대지 않게 했다. 자체 시험이 gate의 글에서 그대로 정의해 쓰므로 규칙은 한 곳에 있다. 동작은 같다(gate의 `Compile-time reads` 줄이 전과 같은 형태다).
- **`appFolder`에 `notices`가 없으면 `layers`가 실패한다.** 앱 폴더에 고지문이 없게 되기 때문이다.

## gate 출력

```
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Links: 17 of 145 Markdown file(s): every link of the 1 changed, and the links to a changed path in 16 other(s); 48 relative link(s) checked, 16 with an anchor; 0 external link(s) not followed (no network)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 870 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them, and notices\ with the 10 license and notice file(s) of the policy entry appFolder.notices; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout; 173 compile-time read(s) under crates/*/src/: 122 of files in the repository's own places, the others of 51 third-party file(s), each with its notices
[gate] Compile-time reads: 1594 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

자체 시험: `[test-gate] PASS (408 passed, 0 failed)`

## 계약과 다른 점, 남은 것

- **의존성 라이선스는 앱 폴더에 없다.**
  - `dependencies.md` 5장은 「고지문(의존성 라이선스, …)은 설치본에 포함한다」고 적는다.
  - crates.io와 Zed 저장소에서 링크되는 크레이트(`gpui`와 그 전이 의존, `serde`, `windows` 같은 것)의 라이선스 본문은 저장소에 없다. 지시의 「추측 금지」대로 짓지 않았다. 「리드에게 요청」 1이다.
  - GPUI의 Apache-2.0 본문은 저장소에 있고, 개작한 코드의 고지로 들어간다.
- **`own` 자리에 둔 제3자 파일은 가려내지 못한다.** 예를 들어 `crates/x/src/`나 `templates/`에 넣은 것이다. `own` 밖이면 어디든 실패한다.
- **`src/` 안의 시험 모듈의 읽기도 센다.** 스캔이 구분하지 못한다. 그 파일들은 `own`에 든다.
- **앱 폴더에 실리는 `crates/hbs_ui/NOTICE.md`에 낡은 줄이 둘 있다.** 22행은 「All 45 SVG files」인데 지금 48개다. 83행은 「no font is bundled」인데 글꼴 셋을 싣는다. 범위 밖이라 고치지 않았다(「리드에게 요청」 2).
- 소유자 확인 필요: 없음. 창을 띄우지 않았고, 실물 `target\app\`도 꾸리지 않았다. 검증은 stand-in 실행으로 했다.

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

1. **`docs/architecture/runtime.md` 6.3절.**
   - 배치 글 상자에 `notices\` 줄을 더한다: 저장소 라이선스와, 실행 파일이 싣는 제3자 코드·값·파일의 고지문. 정책 `appFolder.notices`가 이름을 적고, 파일마다 트리 경로 그대로 들며, 코드는 읽지 않는다.
   - 「차례」: 지우기 전에 고지문이 트리에 모두 있는지도 본다.
   - 「어긋남의 확인」: gate `layers`가 이것을 본다(main `ff74534b`).
     - 두 스크립트의 고지문 목록이 정책 항목과 같다.
     - `crates/*/src/`(`src/fixtures/` 제외)의 컴파일 때 읽기가 모두 `assets` 항목이나 `own` 자리에 든다.
     - `assets` 항목마다 그것을 읽는 곳이 있다.
     - 모든 `crates/*/NOTICE.md`가 고지문에 든다.
     - 자체 시험 `build-app-*`가 꾸린 `notices\`의 바이트를 본다.
2. **`docs/manual/README.md` 124행(「처음 띄우면」).** 폴더 내용 목록에 `notices\`(라이선스와 제3자 고지문)를 더한다.
3. **`README.md`, `README.ko.md` 「Running a build」.** 폴더가 `notices\`에 라이선스와 제3자 고지문을 담는다고 적는다.
4. **`docs/process/setup.md` 6절(「앱 실행 폴더」 첫 항목).** 꾸리는 것 목록에 `notices\`를 더한다.
5. **`docs/process/workflow.md` 259행(`layers` 줄).** 「고지문이 정책 `appFolder.notices`와 같은지, 제품 소스가 컴파일 때 읽는 파일마다 고지문이나 저장소 자리가 있는지」를 더한다.
6. **`docs/architecture/dependencies.md` 5장 고지문 줄.** One의 MIT, Lucide의 ISC, 글꼴 둘의 OFL 1.1, GPUI의 Apache-2.0, 두 `NOTICE.md`는 앱 폴더 `notices\`에 든다(`ff74534b`). 의존성 라이선스는 아직 들지 않는다.
7. **`docs/process/handover.md` 3.4절.** J8(앱 폴더의 고지문)은 닫힘(`ff74534b`)이다. 의존성 라이선스 본문은 열림 줄로 둔다.
8. **`docs/architecture/code-map/app.md` 413행.** 「Lucide 0.577.0 SVG 28개」는 지금 48개다. `assets/fonts/`(TTF 셋과 OFL 둘)도 적는다.
9. **`crates/hbs_ui/NOTICE.md` 22행과 83행.** 「리드에게 요청」 2.

## 리드에게 요청

1. **의존성 라이선스를 앱 폴더에 넣을지 정해 주세요.** 넣으려면 본문을 받는 길이 필요하다: 고정한 판의 레지스트리 소스에서 저장소로 옮기는 계약 꾸러미, 또는 허용 의존성 밖의 도구(cargo-about 같은 것). 본문이 저장소에 들어오면 이 꾸러미의 `assets`·`sources` 방식으로 바로 이어 붙일 수 있다.
2. **`crates/hbs_ui/NOTICE.md`를 고쳐 주세요(FU3-UI 또는 FU3-DOC).** 22행 「All 45 SVG files」는 지금 48개다. 83행 「no font is bundled」는 글꼴 셋을 싣는 지금과 맞지 않는다. 이제 이 파일이 사용자에게 가는 앱 폴더에 실린다.
3. **보고 파일.** 쓰기 도구가 하위 에이전트의 보고 파일 쓰기를 막아 `target\fu3\report.md`를 쓰지 못했다. 이 본문을 꾸러미 폴더의 `report.md`로 옮겨 주세요.

REPORT FU3-TOOL ff74534b7e5515a018d82ff2f0422595729926c1 gate=PASS

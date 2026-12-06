# UXR-MAN 보고
- rev: 24 | package: UXR-MAN | status: done
- branch: pkg/UXR-MAN | commit: ff3df6b9e807cc70f31a35677a2740d744b0dd9d | gate: PASS

(주도 세션이 옮김: 에이전트가 보고 파일을 쓰지 못해 마지막 메시지의 본문을 줄여 옮겼다.)

## 변경 요약
- **U28(UXR-FLOW 판정 2) 고침.** `ops\build-app.ps1`과 `.cmd`가 `docs\manual\`을 통째로 `target\app\manual\`에 옮긴다(`README.md`와 그림 아홉). 트리에 `docs\manual\README.md`가 없으면 `target\app\`을 건드리지 않고 `[build-app] FAILED: this tree has no file docs\manual\README.md; target\app\ was not changed.`로 끝난다. `ops\package-app.*`는 고치지 않았다(ZIP은 `target\app\` 통째).
- 앱이 찾는 자리는 `crates/hbstudio/src/assembly_flow.rs`의 `MANUAL_IN_APP_FOLDER = ["manual", "README.md"]`와 `manual_in`(엔진 폴더)이고, gate가 그 줄을 앵커로 읽는다.
- **gate.** `tools/policy/layers.json`의 `appFolder`에 `"manual": { "from": "docs/manual" }`. `tools/gate.ps1`의 `Test-AppManual`(정책 항목의 꼴, 두 스크립트의 값 셋 `$manualFrom`·`$manualFolder`·`$manualFile` / `_hbs_manual_*`이 정책·코드와 같음, 트리에 `docs/manual/README.md`, 폴더 이름 겹침 없음, 설명서가 보이는 그림이 모두 `docs/manual/` 안·트리에 있음). `[gate] App folder:` 줄 끝에 설명서 폴더, 원본, 그림 수, 원본 밖 링크 수(지금 6).
- **자체 시험.** `build-app-both-shells-lay-out-the-manual-and-its-pictures`, `build-app-{ps1,cmd}-lays-out-what-the-code-finds`(바이트까지), `package-app-{ps1,cmd}-packs-a-release-build-and-checks-the-zip`(ZIP 안 설명서와 그림), `build-app-{ps1,cmd}-missing-manual-leaves-the-folder`, `app-folder-manual-shows-the-pictures-of-its-folder`, 변이 사례 열(`app-folder-no-manual-entry` 등), `app-folder-manual-entry-missing-in-the-core-gate`.
- **문서.** `tools/README.md`(App folder 표, 실패 줄, "The manual kept in step", Layer policy, 자체 시험), `docs/process/setup.md` 6절, `docs/manual/README.md`「처음 띄우면」.

## 수용 기준별 근거
1. 배치 계산 시험과 두 셸 stand-in 시험(위).
2. 변이: 실제 `layers.json`에서 `manual` 항목을 지우자 핵심 gate `FAIL [layers]`(`app folder: the policy entry appFolder has no manual entry …`), 되돌림. 두 셸의 복사 줄을 지우자 `tools\test-gate.ps1` `FAIL (681 passed, 11 failed)`, 되돌림(`.cmd` CRLF 361/361 확인).
3. 핵심 gate PASS, `tools\test-gate.ps1` `PASS (692 passed, 0 failed)`.

## 설계 결정과 이유
- 앱 폴더 안의 이름은 코드에서 읽고 원본 폴더만 정책에 둔다. 원본과 대상 이름이 달라 `$folders` 목록에 넣지 않았다.
- 통째 복사(`.cmd`에서 링크 해석이 어려움). gate가 「보이는 그림은 모두 그 폴더 안」을 지킨다.
- 원본 밖 링크 여섯은 실패로 하지 않고 gate 줄에 수로 드러낸다.
- `Test-AppManual`은 `tools\lib\links.ps1`의 파서를 쓴다.

## gate 출력
```
[gate] App folder: … the manual manual\, a copy of docs/manual/ (policy appFolder.manual): README.md, which the app opens, and the 9 picture(s) it shows; 6 of its links lead out of docs/manual/ and do not resolve in the app folder
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
`[test-gate] PASS (692 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- 계약·제품 코드 변경 없음. UXR-L2가 `MANUAL_IN_APP_FOLDER`·`manual_in` 줄의 꼴을 바꾸면 gate의 앵커가 실패한다(의도). 실제 release 빌드와 ZIP은 돌리지 않았다(stand-in).

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/architecture/runtime.md` 6.2·6.3절, `docs/spec/functional-spec.md`(「도움말: 설명서」, FS-QLT-5), 코드 지도(`Test-AppManual`, `appFolder.manual`), `docs/manual/README.md` 메뉴 표의 「설명서」, `docs/process/handover.md`의 U28.

## 리드에게 요청
1. 설명서에서 저장소 다른 문서로 가는 링크 여섯(`../interfaces/scenario-csv.md` 셋, `../interfaces/hbs_driver_gdb.md`, `../interfaces/hbs_driver_t32.md`, `../process/setup.md`)의 처리.
2. 통째 복사라 `docs/manual/`에 그림이 아닌 파일이 더해지면 실린다. 막는 규칙이 필요한지.

REPORT UXR-MAN ff3df6b9e807cc70f31a35677a2740d744b0dd9d gate=PASS

# BB3-FIX-TOOL 보고
- rev: 21 | package: BB3-FIX-TOOL | status: done
- branch: pkg/BB3-FIX-TOOL | commit: a8abfd7ad4f67572eb2e977040d45a03e6afceaa | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 에이전트는 `target\bb3fix\report.md`를 쓰지 못했다고 적었다. 그 실행 환경의 파일 도구가 쓰기를 거부했다.

## 변경 요약
- **FN-F17 고침.**
  - `tools/third-party.ps1`의 `Write-ThirdParty`는 무엇을 바꾸기 전에, 쓸 이름과 그 이름을 담는 폴더를 대소문자 없이 견준다.
  - 대소문자만 다른 이름이 있으면 두 이름을 말하고 거부한다. 대상은 파일(`README.MD`), 아래 폴더(`Texts\`), 폴더 자신(`THIRD-PARTY\`)이다.
  - 그때 스크립트는 1로 끝나고 폴더는 그대로다. 거부 글: `[third-party] FAILED: writing third-party\ failed: third-party/README.MD differs only in letter case from third-party/README.md, a name it writes (Windows opens the two names as one): rename or remove it, then run again`
  - **고치기 전.** `README.MD`를 `README.md`로 보고 건너뛴 뒤 여분으로 지웠다. 시험의 기록은 `OK: 0 file(s) written, 1 removed`, 종료 0, 빈 폴더였다. 폴더(`Texts\`)일 때는 본문 파일도 같은 길로 지워졌다.
  - **시험.**
    - `third-party-writer-refuses-a-file-in-another-letter-case`
    - `third-party-writer-refuses-a-folder-in-another-letter-case`
    - `third-party-writer-refuses-a-top-folder-in-another-letter-case`
    - `third-party-script-refuses-another-letter-case`(스크립트 전체, fixture 트리)
- **FN-F18 고침(문서 쪽).**
  - `tools/README.md`의 「No network」 문단을 「Network」로 고쳐 썼다. 그 문단이 이제 말하는 사실 셋:
    - 스크립트는 cargo를 `--offline`으로만 돌린다.
    - gate의 확인은 같은 `cargo tree --offline`을 `layers` 단계의 메타데이터 위에서 돌린다.
    - 그 메타데이터를 짓는 `cargo metadata --format-version 1 --all-features --locked`는 빌드처럼 `--offline` 없이 돌고, PC에 없는 소스를 받는다.
  - `tools/gate.ps1`의 주석 두 곳(셋째 갈래 머리의 「Both run offline」, `layers`에서 그 호출 위)을 같은 사실로 맞췄다.
  - gate의 동작은 바꾸지 않았다. 새 네트워크 길은 없다.
  - **시험.** `third-party-network-as-the-readme-says`. 두 스크립트의 AST에서 cargo 인자를 읽어 셋을 본다:
    - 스크립트의 cargo 호출 둘이 모두 `--offline`이다.
    - gate의 `cargo metadata`는 하나이고 `--offline`이 없다.
    - README가 그 두 명령을 글자 그대로 적는다.
- **FN-F19 고침.**
  - `ops/build-app.cmd`는 `%~1` 확인 뒤에 두 줄을 더했다: `set "_hbs_argument=%1"`, `if defined _hbs_argument goto :argument`. 그래서 `""`도 인자로 보고 2로 거부한다.
  - `ops/build-app.ps1`은 이미 그랬다. 동작은 그대로고, 두 머리 주석만 같은 말로 맞췄다.
  - **시험.** `build-app-cmd-takes-no-empty-argument`, `build-app-ps1-takes-no-empty-argument`.
    - 두 입구에 `""`를 준다: cmd.exe로 `.cmd`를, powershell.exe `-File`로 `.ps1`을.
    - 보는 것: 종료 2, REFUSED 줄, cargo와 rustc가 시작하지 않음, `target\app\` 그대로.
- **바꾼 파일.**
  - 동작: `tools/third-party.ps1`, `tools/test-gate.ps1`, `tools/README.md`, `ops/build-app.cmd`
  - 주석만: `tools/gate.ps1`, `ops/build-app.ps1`

## 수용 기준별 근거
1. **항목마다 고침과 자체 시험.**
   - **고치기 전.** 새 자체 시험을 base의 다섯 파일(`third-party.ps1`, `build-app.cmd`, `build-app.ps1`, `README.md`, `gate.ps1`)로 돌렸다. 442 통과, 6 실패였다. 실패한 여섯은 모두 새 시험이다:
     - F17의 넷
     - `third-party-network-as-the-readme-says`
     - `build-app-cmd-takes-no-empty-argument`
   - **고치기 전에도 통과한 것.** `build-app-ps1-takes-no-empty-argument`다. ps1은 처음부터 맞았고, 이 시험은 두 입구가 같게 다루는지를 지킨다.
   - **고친 뒤.** `[test-gate] PASS (448 passed, 0 failed)`.
2. **gate.** 커밋한 트리 그대로 핵심 gate PASS, 자체 시험 PASS.

## 설계 결정과 이유
- **F17: 거부하고, 고쳐 쓰지 않는다.**
  - 지시가 「원인이 보이는 실패」를 요구한다. 그래서 이미 있는 링크 거부와 같은 자리, 곧 무엇이든 바꾸기 전에 멈춘다.
  - 이름을 고쳐 쓰는 일은 사람에게 남긴다. 숨은 상태를 만들지 않는다.
  - 쓸 이름 둘이 대소문자만 다를 때도 같은 규칙으로 거부한다. 지금의 이름으로는 생기지 않는다.
  - gate의 `Test-ThirdParty`는 바꾸지 않았다. 이미 잡는다: git이 디스크의 대소문자로 이름을 내고, gate가 서수로 견준다.
- **F18: gate에 `--offline`을 붙이지 않고 문서를 고쳤다.** 까닭:
  - `cargo metadata`는 `--no-deps` 없이 의존성을 받는다.
  - 이 PC의 cargo 캐시에 macOS 전용 크레이트(`cocoa`)가 있다. 그 메타데이터가 받아 둔 것으로 보인다(추론).
  - 붙이면 `Cargo.lock`이 바뀐 뒤 누가 손으로 받기 전까지 gate와 스크립트가 둘 다 실패할 수 있다.
- **F18 시험.**
  - 결함이 「문서와 코드가 같은 사실을 말하는가」이므로 둘을 함께 본다. 인자는 상수 배열에서 `Ast.SafeGetValue()`로 읽는다.
  - 잡는 변이:
    - 스크립트 호출에서 `--offline` 빼기
    - gate의 메타데이터 인자만 바꾸고 README는 그대로 두기
    - README에서 문구 지우기
- **F19.**
  - 더한 둘째 줄은 `%~1`이 빈 경우에만 닿는다. 그때 `%1`은 빈 것, `""`, `"` 셋뿐이라 펼쳐도 특수 문자가 없다.
  - `%*`는 쓰지 않았다. 따옴표 밖의 `&` 같은 것을 펼친다.
- **F17 시험의 자리.**
  - 쓰는 함수의 시험 셋은 저장소의 실제 기대값(`Get-ThirdParty`)으로 fixture 폴더에 쓴다.
  - 스크립트 전체 시험 하나는 fixture 트리에서 돈다(`Test-ThirdPartyTreeCases`).
  - 잡는 변이:
    - 대소문자 비교를 서수로 되돌리기
    - 폴더 자신의 이름 확인 빼기
    - 거부를 쓰기 뒤로 옮기기

## gate 출력
```
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```
자체 시험(`tools\test-gate.ps1`): `[test-gate] PASS (448 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- **`ops/setup.cmd`의 같은 꼴(범위 밖).**
  - 41~42행이 `if "%~1"==""`로 인자를 본다.
  - 그래서 `ops\setup.cmd ""`는 확인으로, `ops\setup.cmd apply ""`는 apply로 돈다(코드를 읽은 추론).
- **gate의 네트워크.** gate 전체는 전부터 `layers`의 `cargo metadata`와 빌드에서 네트워크에 닿을 수 있다. 이번에는 문서가 그 사실을 말한다.
- **거부의 감싸는 말.** 이 거부도 `writing third-party\ failed: ...`로 감싸진다. 실제로 쓴 것은 없다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/spec/functional-spec.md` 빌드와 gate의 「규칙과 한계」(1385행 근처).** 더할 사실 셋:
  - `third-party\`에 쓸 이름과 대소문자만 다른 파일이나 폴더(폴더 자신 포함)가 있으면, 스크립트는 바꾸지 않고 두 이름을 말하며 1로 끝난다.
  - `build-app` 두 입구는 빈 인자(`""`)도 2로 거부한다.
  - 스크립트는 cargo를 오프라인으로만 돌린다. gate `layers`의 `cargo metadata`는 `--offline` 없이 돈다.
- **`docs/architecture/runtime.md` 6.3절 「끝」.** 「인자를 주면 2다」에 빈 인자(`""`)도 인자임을 더한다.
- **`docs/process/handover.md`.** FN-F17~F19의 닫힘을 적는다.
- **설명서와 코드 지도.** 고칠 줄 없음.

## 리드에게 요청
- **`ops/setup.cmd`의 빈 인자.** 같은 고침과 자체 시험이 필요하다. 시험은 `setup-cmd-argument` 옆에 `""`와 `apply ""`를 둔다.
- **`docs/process/setup.md` 169행(보호 경로).** 「네트워크 없이 cargo가 받아 둔 소스를 읽는다」는 맞다. 다만 그 소스는 gate 한 번이 받아 둔다는 순서를 더하면 좋다: gate 먼저, 그다음 스크립트.

REPORT BB3-FIX-TOOL a8abfd7ad4f67572eb2e977040d45a03e6afceaa gate=PASS

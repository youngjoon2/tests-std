# ADR 0069: AllSigned PC의 gate는 Rust 네이티브 gate다

그룹 정책이 PowerShell 스크립트를 막는(`AllSigned`) PC에서 `cmd.exe`로 gate를 돌리는 길을 정한다. `tools\gate.cmd`와 `hbs-gate.exe`(크레이트 `hbs_gate`)가 왜 있는지, 단계가 어떻게 옮겨 가는지, 옮기는 동안 gate가 무엇을 말하는지, 무엇이 PowerShell에 남는지 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 계약과 비계는 꾸러미 E-C, 단계의 이전은 E-1~E-4 | 2026-12-03 | 소유자(J123, J161의 Q5·Q6), 주도 세션(J161의 Q7: Rust) | 설계 초안 `coord\packages\DRAFT\DRAFT-REV.md` 8절, 리뷰 요청 R-13(`coord\packages\REV\plan.md`), 판정 J123·J161 |

관련: [ADR 0044](0044-build-from-cmd.md)(cmd.exe만 있는 PC의 준비와 빌드), [ADR 0055](0055-vendored-dependencies.md)(외부 소스는 `vendor\`), [tools/README.md](../../tools/README.md)의 "Gate stages", "cmd.exe entries", "Layer policy", [setup.md](../process/setup.md) 11절, [설계 11장](../design/11-modules.md), [의존성 대장](../architecture/dependencies.md).

## 맥락

- gate와 그 자체 시험은 Windows PowerShell 5.1이다: `tools\gate.ps1`(약 3300줄, 함수 87개쯤, 단계 열하나: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests), `tools\test-gate.ps1`(약 6000줄), `tools\lib\links.ps1`, `tools\lib\tokens.ps1`, 그리고 `Add-Type`으로 올리는 C# 5 `tools\lib\RustScan.cs`, `tools\lib\TokenNative.cs`(DRAFT-REV 8절이 센 수).
- ADR 0044의 cmd 길(`ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`, `ops\build-app.cmd`, `ops\package-app.cmd`)은 실행 정책과 관계없이 돈다. 그 결정 2가 gate와 자체 시험을 PowerShell에 두었다. 그래서 `AllSigned` PC에서는 빌드, 시험, 실행은 되지만 gate는 다른 PC에서 돌려야 했다.
- `tools\cargo.cmd`는 빌드 자리 규칙을 그 트리에서 지은 네이티브 도우미 `target\hbs-tools\hbs-cargo.exe`에 맡긴다. 저장소가 그 PC에서 지은 서명 없는 실행 파일이 규칙을 지키는 선례다.
- 실행 정책이 막는 것은 스크립트다. 서명 없는 실행 파일을 막는 것은 AppLocker나 WDAC이고, 그런 PC에서는 cargo가 지은 시험 실행 파일도 돌지 않아 빌드와 시험 자체가 안 된다.
- 소유자 판정 J123: 서명 인증서는 쓰지 않는다. 「cmd로 가능하게」: gate가 PowerShell 실행 정책에 기대지 않고 돈다. 스크립트 글을 PowerShell에 흘려 넣어 정책을 피하는 길은 택하지 않는다(회사 정책의 우회이고 제한 언어 모드에서는 돌지도 않는다).
- 소유자 판정 J161: Q5는 온전한 핵심 gate(꾸러미의 인수에 쓰는 `-Mode core`의 모든 단계, E-1~E-4 전부). Q6은 「cmd 길이 되는 PC」(그 PC에서 cargo가 지은 서명 없는 실행 파일이 돈다는 전제. AppLocker나 WDAC가 막는 PC는 대상이 아니다). Q7(Rust인가 C# 5인가)은 주도 세션이 Rust로 정했다.
- `AGENTS.md` 10절: 중복 구현을 남기지 않는다. 「PowerShell gate는 두고 다른 gate를 하나 더」는 길이 아니다.

## 결정

1. **도구 크레이트 `hbs_gate`.** 작업공간의 크레이트 `hbs_gate`가 실행 파일 `hbs-gate.exe`를 짓는다. `tools/policy/layers.json`의 새 계층 `tool`(집합 `@tool`)이다: gpui 없음, 다른 `hbs_*`에 의존하지 않음(`deps` 비어 있음), 어느 크레이트도 그것에 의존하지 않음(`reach` 규칙), 제품 실행 파일이 아니어서 앱 실행 폴더에 실리지 않는다.
2. **프로세스 띄우기의 명시 예외.** 설계 11장 규칙 3(프로세스는 `hbs_rpc`만 띄운다)의 예외로, api 규칙 `spawn`이 `@tool`을 뺀다. gate가 돌리는 프로그램(cargo, git, cargo-deny, `hbs-cargo.exe`)을 argv로 띄운다. `.cmd`·`.bat`를 띄우지 않고 셸 문자열을 짓지 않으며 PATH 탐색은 지금의 gate만큼만 한다. `ffi`와 `device` 규칙은 그대로 받는다. clippy의 spawn-ban 목록이 없는 크레이트 사본 `crates/hbs_gate/clippy.toml`은 옮긴 단계가 처음 프로그램을 띄우는 꾸러미(E-1)가 들인다. 그 전까지는 뿌리 `clippy.toml`의 금지가 그대로 걸린다.
3. **진입점 `tools\gate.cmd`.** ASCII, CRLF. 트리 안의 현재 폴더에서 `ops\env.cmd`, `tools\cargo.cmd build -p hbs_gate --locked`(그 트리의 `Cargo.toml`), 그다음 `target\debug\hbs-gate.exe`에 인자를 그대로 넘긴다. 인자는 `gate.ps1`의 것(`-Mode core -Scope <범위 파일> [-Tree <경로>]`, `-Mode full [-StageEnd] [-Tree <경로>]`)이고 정책과 훑개는 gate를 지은 트리의 것이다(신뢰 사본). 앞의 두 걸음이 실패하면 gate는 시작하지 않는다: `[gate.cmd] REFUSED: <이유>`, 끝 코드 3.
4. **빌드 자리는 다시 쓰지 않는다.** 옮긴 cargo 단계는 cmd 길의 도우미 `hbs-cargo.exe`를 argv로 불러 자리 규칙을 받는다. `tools\lib\tokens.ps1`은 PowerShell 쪽 진입점의 것으로 남는다.
5. **단계별 이전, 한 단계 한 구현.** 단계는 꾸러미마다 옮긴다. 옮긴 단계는 `gate.ps1`에서 지우고 그 자리에서 `hbs-gate.exe`를 부른다. 어느 커밋에서도 한 단계의 구현은 한 곳이다. 옮기는 꾸러미는 옛 구현과 새 구현을 같은 결함 트리에 대고 같은 단계 이름과 이유의 FAIL 줄이 나는지 본 뒤 옛 것을 지운다. 마지막 꾸러미(E-4) 뒤 `gate.ps1`은 `gate.cmd`와 같은 얇은 진입점이거나 없어진다. `AGENTS.md` 6·8절의 명령 줄과 `Instruction-Rev`는 그때 주도 세션이 고친다.
6. **중간 상태의 정직성.** 모드의 단계 가운데 아직 옮기지 않은 것이 있으면 `hbs-gate.exe`는 옮긴 단계만 돌리고 `[gate] INCOMPLETE (not run here: <단계들>)`과 끝 코드 2로 끝낸다. `PASS`를 내지 않는다. 끝 줄과 끝 코드는 `[gate] PASS (...)` 0, `[gate] FAIL [<단계>]: <이유>` 1, INCOMPLETE 2다. 인자와 범위 파일의 잘못은 확인한 잘못이므로 `[gate] FAIL [inputs]: <이유>`(범위 파일은 줄마다의 세부가 위에)다. E-C에서는 아무 단계도 옮기지 않았다: 줄은 그 모드의 모든 단계를 적는다.
7. **PowerShell catch 절 규칙.** `format` 단계의 이 확인은 PowerShell의 파서로 구문 트리를 센다. Rust에서 그 파서를 부를 수 없고 인라인 PowerShell은 택하지 않는다. 그래서 이 확인이 필요한데(`tools\`나 `ops\` 아래의 `.ps1`이 범위 안에서 바뀜) 파서를 쓸 수 없는 PC에서는 그 단계가 까닭(「PowerShell이 도는 PC에서 gate를 돌린다」)과 함께 FAIL이다. 바뀐 `.ps1`이 없으면 해당 없음이다. 손으로 PowerShell 구문을 세는 흉내는 만들지 않는다.
8. **자체 시험.** `test-gate.ps1`의 사례는 그 단계와 함께 Rust 시험(`cargo test -p hbs_gate`)으로 옮긴다. 남는 `.ps1`과 `.cmd` 진입점의 자체 시험은 PowerShell에 남는다. `gate.cmd`의 시험(`cmd.exe`로 돌고 PowerShell을 띄우지 않음을 덫으로 확인)도 거기에 있다.
9. **PowerShell에 남는 것.** 꾸러미 worktree(`ops\worktree.ps1`), `vendor\`를 짓는 `tools\vendor.ps1`, `third-party\`를 짓는 `tools\third-party.ps1`(둘은 주도 세션의 PC에서 돈다), PowerShell 쪽 빌드 자리(`tools\cargo.ps1`, `tools\lib\tokens.ps1`), hook의 설치(`ops\worktree.ps1 -Action Hook`), 셸 확인과 앱 폴더의 `.ps1` 짝(`ops\env.ps1`, `ops\build-app.ps1`, `ops\package-app.ps1`. cmd 짝이 이미 있다). 전체 gate(`-Mode full`)를 사내 PC의 요구로 삼지 않는다.
10. **외부 의존.** 도구 계층은 의존성 대장의 허용 크레이트 `serde_json`, `toml_edit`, `sha2`를 쓸 수 있다(JSON 정책과 cargo 메타데이터, `Cargo.lock`과 매니페스트, `vendor\`의 SHA-256). 들이는 것은 그것이 필요한 꾸러미이고 E-C는 의존을 들이지 않는다.

## 근거

- **Rust(A)를 고른 까닭.** gate가 지키는 규칙(unwrap 금지, clippy, 시험 규칙)을 gate 자신에게 적용할 수 있다. 자체 시험이 `cargo test -p hbs_gate`가 되어 사내 PC에서도 돈다. 필요한 것(JSON, TOML, SHA-256)은 이미 허용 의존성에 있다. 약점: gate를 돌리려면 먼저 gate를 지어야 한다. 의존이 작아 작업공간의 다른 크레이트가 깨져도 따로 지어지고, 못 지으면 그것이 원인이 보이는 거부다. 툴체인 확인은 `ops\env.cmd`가 먼저 한다.
- **고르지 않은 길.**
  - B. C# 5 도우미로 옮김(`hbs-cargo.exe`처럼 Windows의 `csc.exe`로 짓는다): 있는 C# 2천 줄 남짓(`RustScan.cs`, `TokenNative.cs`, Markdown 읽개)을 그대로 쓰지만 새 C# 4천~5천 줄과 자체 시험 6천 줄을 따로 옮겨야 하고, C# 5에는 시험 틀이 없으며 이 팀의 일상 언어가 아니다. Q7에서 주도 세션이 버렸다.
  - C. 그대로(사내 PC는 빌드·시험·실행만, gate는 다른 PC): J123이 바꾸라고 했다.
  - D. 싼 단계만 네이티브(paths, format, links, scans, layers): A의 중간 상태로만 뜻이 있다. Q5의 답(온전한 핵심 gate)과 맞지 않는다.
  - 서명, 스크립트 글을 PowerShell에 흘려 넣기: J123이 버렸다.
  - PowerShell gate를 두고 네이티브 gate를 하나 더: 중복 구현이다(`AGENTS.md` 10절).
- **이 꾸러미(E-C)가 정한 것.** 초안이 정하지 않은 세부다.
  - 끝 코드: INCOMPLETE는 2(FAIL 1과 가른다), `gate.cmd`의 거부는 3. 사람과 도구는 끝 줄을 읽고, 0이 아닌 코드는 모두 「PASS가 아님」이다.
  - INCOMPLETE 줄 바로 위에 한 줄(`[gate] Stages that have not moved to hbs-gate.exe run in tools\gate.ps1, ...`)이 옮기지 않은 단계가 어디서 도는지 말한다.
  - 비계가 인자와 범위 파일을 읽는 것은 진입점의 확인이고 `inputs` 단계로 세지 않는다(`inputs`의 git 확인, `-Tree`가 작업 트리의 꼭대기인지는 아직 `gate.ps1`의 몫이라 INCOMPLETE 줄에 `inputs`가 있다). 그동안 범위 파일의 해석은 `gate.ps1`의 `Read-ScopeFile`과 `hbs_gate`의 `scope` 모듈 두 곳에 있다. E-1이 `inputs`를 옮길 때 `Read-ScopeFile`을 지워 하나가 된다.
  - 인자의 이름은 PowerShell처럼 글자 크기를 가리지 않고 `-Mode:core`도 받는다. 줄인 이름(`-M`)과 이름 없는 값은 받지 않는다(모르는 인자로 FAIL).
  - 범위 파일의 `base`는 문서대로 소문자 40자리만 받는다. `gate.ps1`의 `-notmatch '^[0-9a-f]{40}$'`는 글자 크기를 가리지 않아 대문자도 받는다. E-1이 옮길 때 문서와 맞춘다.
  - 실패 세부의 금지어 가리기(`?`)는 `names.json`을 읽는 훑기와 함께 E-2가 옮긴다. 그 전의 `hbs-gate.exe`는 세부를 그대로 찍는다.

## 결과

- 새 파일: `crates\hbs_gate\`(`Cargo.toml`, 인자, 범위 파일, 단계 표, 실행), `tools\gate.cmd`, 이 기록. 바뀐 것: 뿌리 `Cargo.toml`과 `Cargo.lock`(작업공간 멤버 하나, 외부 패키지는 그대로라 `vendor\`와 `third-party\`는 바뀌지 않음), `tools\policy\layers.json`(계층 `tool`, 집합 `@tool`, `reach` 규칙 하나, api 규칙 `spawn`의 예외), `tools\test-gate.ps1`(`gate.cmd`의 cmd.exe 사례, cmd 진입점 목록), 문서(`tools\README.md`, `docs\process\setup.md` 11절, 설계 11장, 의존성 대장, 코드 지도).
- 꾸러미 E-1~E-4가 단계를 옮긴다(DRAFT-REV 8절의 표): E-1 인자·범위 파일·inputs·toolchain·paths·format(catch 절 제외 규칙은 결정 7), E-2 links·scans·Rust 토큰 훑개, E-3 vendor·layers·dependencies, E-4 clippy·tests·`gate.ps1` 정리·문서. 각 꾸러미는 별도 검토를 받는다: gate는 병합의 신뢰 근거다. gate를 바꾸므로 E 꾸러미 동안 다른 꾸러미의 gate도 바뀐다. 주도 세션이 단계마다 병합 창을 잡는다.
- E-4까지 `AllSigned` PC의 `tools\gate.cmd`는 INCOMPLETE로 끝나고 꾸러미의 인수 gate는 지금처럼 PowerShell이 도는 PC의 `gate.ps1`이다. E-2 뒤에는 그 PC에서 싼 단계가 돈다.
- 안고 가는 위험: AppLocker나 WDAC가 서명 없는 실행 파일을 막는 PC는 대상이 아니다(그런 PC에서는 빌드와 시험도 안 된다). gate의 빌드가 깨지면 gate를 돌릴 수 없다(`[gate.cmd] REFUSED`). catch 절 확인은 PowerShell이 도는 PC에만 있다.

## 대체하는 기록

[ADR 0044](0044-build-from-cmd.md)의 결정 2 가운데 「gate(`tools\gate.ps1`)는 PowerShell에 남는다」를 대체한다: 핵심 gate는 단계가 옮겨지는 만큼 `tools\gate.cmd`로도 돈다. 같은 결정의 나머지(자체 시험 가운데 PowerShell 진입점의 것, `ops\worktree.ps1`, 꾸러미 절차)는 그대로다.

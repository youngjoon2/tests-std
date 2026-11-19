# S1-T2 검토
- reviewed_commit: f7447f5b2feeb2bbc243e877dec6d4c7e7c9dc90 | base: 7c71a739503073f36cadfdcc38c07cd3152a97f8 | verdict: PASS

## 수행한 검증
- `AGENTS.md`(Rev 14), `brief.md`, `scope.txt`를 읽었다. 검토 시점에 `report.md`는 없었다(아래 "확인하지 못한 것").
- `git diff 7c71a73...f7447f5`를 끝까지 읽었다. 바뀐 파일은 `tools/test-gate.ps1`, `tools/gate.ps1`, `tools/README.md` 셋이고 셋 다 `scope.txt`의 `protected` 줄에 있다. `tools/policy/` 아래는 바뀌지 않았다. 작업 트리는 깨끗하다.
- 사례 이름 대조: base와 커밋의 `Record`/`Assert-Gate*` 글자 이름을 비교했다. 빠진 이름은 없고, 더해진 이름은 넷이다(`fixture-features-renamed-dependency`, `fixture-features-renamed-dependency-by-package-name`, `full-default-build-fixtures-on-no-claim-before-build`, `other-lists-differ-from-the-repository`). 옮긴 사례(`paths-case`, `legacy-*`, `compiled`, `clippy-spawn/allow/pure/warning`은 `Test-GateCases`로, 단계 끝 표지는 `Test-ListCases`의 `stage-end`로)는 내용이 같다.
- 정적 확인: `test-gate.ps1`에서 저장소의 `tools\policy\`를 읽는 곳은 `New-OtherListsSource`뿐이다(대역 원천을 만들고 다른지 견주는 데만 쓴다). 틀은 `$script:CopiedFiles`(gate, cargo, `lib\` 셋, `deny.toml`, `rustfmt.toml`, `.gitattributes`)만 복사하고 정책은 `Write-FixturePolicy`가 쓴다. 스캐너 단위 시험의 규칙(`New-RuleFromPolicy`)도 손으로 만든 정책에서 온다.
- `tools\test-gate.ps1`을 n1 worktree에서 돌렸다(brief가 허락함, `.\ops\env.ps1` 확인: 1.98.1 MSVC). 마지막 줄 `[test-gate] PASS (249 passed, 0 failed)`. 기록: `D:\hbstudio-wt\n1\target\review-s1t2-test-gate.log`.
- 탐침(기준 1을 그대로): `D:\hbstudio-wt\n1\target\rp\`에 `tools\`, `ops\`와 루트 설정 파일을 복사하고 그 정책 파일 넷을 바꿨다. `wire-fields.txt`에 `id`, `value`, `probe_field`와 이름 16개를 더함, `wire-keys.txt`에서 `except hbs_rpc`를 빼고 `type`, `kind`, `message`를 더함, `names.json`에서 첫 항목을 빼고 항목 하나를 더함, `layers.json`의 `reach`를 비움. 그 복사본의 `tools\test-gate.ps1`을 돌린 결과도 `[test-gate] PASS (249 passed, 0 failed)`였다. 기록: `D:\hbstudio-wt\n1\target\review-s1t2-probe-lists.log`.
- 구현 에이전트가 남긴 변이 기록(`target\s1t2-mutation\run.log`, 커밋되지 않음)을 읽었다. 틀이 원천의 목록 넷을 복사하게 바꾼 변이에서는 `.other-lists` 사례 15개가 실패한다. 나는 이 변이를 다시 돌리지 않았다.
- `gate.ps1`의 경로 출력 코드(`Get-FeatureSteps`, 718~731행)와 README 133~139행의 문장을 견줬다. 출발 크레이트의 기능은 이름만, 선택적 의존은 `dep:<키>`, 다른 크레이트의 단계는 패키지 이름을 앞에 붙인다(`$step.Crate`는 `cargo metadata`의 패키지 이름이다). 문장과 같다.
- 바뀐 `.ps1` 둘은 ASCII만 쓰고 CR이 없다. README의 ASCII 밖 문자는 base에도 있던 3줄뿐이다. private 값은 없다(주소는 기존의 192.0.2.1, 사용자 경로는 기존처럼 조각으로 만든다).

새 시험과 그 시험이 잡는 변이:
- `fixture-features-renamed-dependency`: 다른 크레이트의 기능을 매니페스트의 키로 찍는 것(`txt/extras`), 또는 선택적 의존을 패키지 이름으로 찍는 것(`dep:hbs_text`).
- `fixture-features-renamed-dependency-by-package-name`: 출력 어디에든 `txt/`가 나오는 것.
- `full-default-build-fixtures-on-no-claim-before-build`: 빌드 앞 줄에 "so without fixtures"를 되살리는 것, 또는 출력 어디에든 "without fixtures"를 단정하는 줄이 생기는 것.
- `other-lists-differ-from-the-repository`: 대역 원천의 목록 하나가 저장소 것과 같아지는 것(그러면 두 번째 실행은 아무것도 바꾸지 않는다).
- `.other-lists` 두 번째 실행: 틀이 원천의 목록을 복사하거나 덧붙이는 것(위 변이 기록에서 실패 15건).

## 수용 기준 대조
1. 충족. 사례 판정에 저장소 목록을 읽는 곳이 없다(정적 확인). 목록 넷을 바꾼 트리에서도 249건이 모두 통과했다(탐침). 확인하는 사례도 있다. `Test-ListCases`가 목록 내용이 다른 원천(`New-OtherListsSource`: 두 전선 목록에 이름을 더하고 `except`를 빼고, `names.json`과 `layers.json`도 다름)에서 만든 틀로 한 번 더 돌고, 원천의 목록이 저장소와 다른지도 `other-lists-differ-from-the-repository`가 확인한다. 같은 식으로 고친 다른 정책 파일은 `names.json`, `layers.json`, `clippy.toml`, `clippy-pure.toml`, `crates/hbs_rpc/clippy.toml`이다. 보고서에 나열했는지는 보고서가 없어 확인하지 못했다(아래).
2. 충족. `gate.ps1` 1212행은 `Executables to build with default features (no --all-features): ...`로 요청 방식만 말한다. `full-default-build-fixtures-on-no-claim-before-build`는 `full-fixtures-on` 출력에서 그 줄이 정확히 이 글이고 "without fixtures"라는 줄이 없음을 확인한다. `full-pass`, `full-required-features`, `full-default-features-build`의 기대 글도 바뀌었다. README 표(66행)와 설명(117~122행)도 같다.
3. 충족. README 133~139행이 출력 규칙과 이름 바꾼 의존의 예(`default -> hbs_text/extras -> hbs_text/fixtures`)를 적고, `fixture-features-renamed-dependency`가 같은 출력과 `dep:txt`를 확인한다.
4. 충족. `[test-gate] PASS (249 passed, 0 failed)`로 221건보다 많다. 핵심 gate는 내가 다시 돌리지 않았다(아래). 구현 에이전트의 기록 `target\s1t2-gate-core.log`는 `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`로 끝난다.

## 결함
F1 [경미] `tools/gate.ps1` 719~720행 주석. brief 문제 3이 README에서 고친 "매니페스트가 쓴 대로 찍는다"는 서술이 코드 주석에 남아 있다: "The route, each step named as the manifests write it: ... another crate's as crate/name".
   실패 방식: `txt = { package = "hbs_text", ... }`와 `default = ["txt/extras"]`인 매니페스트에서 주석대로라면 경로의 단계는 `txt/extras`로 찍혀야 한다. 실제 출력(그리고 README와 새 사례)은 `hbs_text/extras`다. 주석이 실제 출력이나 README와 같아야 한다.

## 계약의 문제
- brief의 목표(자체 시험이 저장소 목록의 내용에 기대지 않음)를 따르면서 자체 시험이 저장소 정책 자체를 검사하던 몫이 빠졌다. 전에는 저장소 `names.json`의 hex 이름과 인용 꼴 정규식, `layers.json`의 API 규칙과 reach 규칙, `clippy-pure.toml` 항목이 실제로 잡는지(그리고 resolve되는지)를 사례가 확인했다. 이제 사례는 gate의 장치를 손으로 만든 같은 꼴에 대고만 확인한다. 예를 들어 저장소 `names.json`의 정규식이 아무것도 맞추지 못하게 잘못 고쳐지면 자체 시험도 gate도 실패하지 않는다(일치가 없으면 발견도 없다). `clippy-pure.toml`의 resolve 안 되는 항목은 순수 크레이트를 고르는 core나 full gate의 clippy 단계에서만 드러난다. 이렇게 두어도 되는지, 저장소 목록을 따로 확인할지는 주도 세션이 정한다.
- 두 번째 실행의 원천이 바꾸는 것은 목록 넷뿐이다. `clippy.toml` 셋은 바꾸지 않으므로 틀이 그 셋을 서로 맞는 묶음으로 저장소에서 복사하게 되는 변경은 이 실행이 잡지 못한다. 지금 코드는 셋을 손으로 만들므로 결함은 아니다.

## 확인하지 못한 것
- `report.md`: 검토 시점에 `D:\hbstudio-wt\coord\packages\S1-T2\`에 없었다. brief는 쓰기가 막히면 마지막 메시지에 넣으라고 한다. 그래서 기준 1이 요구하는 "같은 식으로 고친 사례의 나열", 붙여야 하는 `test-gate.ps1` 마지막 30줄, gate 출력을 보고서와 대조하지 못했다. 대조용으로 base에서 저장소 목록에 기대던 곳을 적는다. `names.json`은 `Get-OldRunnerName`(hex 이름, 표지, 항목)을 거쳐 `paths-hide-banned-term-in-path`, `scans-names-wire-private`(항목의 why 글), `scans-text-*`(여러 낱말 항목과 인용 꼴의 why), `scans-ordinal-*`, `sources-legacy-path`, `full-*` 표지 사례가 썼다. `layers.json`은 스캐너 표(`New-RuleFromPolicy`), `layers-violations`(reach), `api-*`, `clippy-pure-lists`(복사본의 글 꼴 치환)가 썼다. 전선 목록 둘은 `scans-wire-keys`(개수 줄, `except hbs_rpc`가 없으면 throw)가 썼다. clippy 파일 셋은 `clippy-config-files`(`Command::status` 줄 제거), `clippy-config-warning`, `clippy-pure-lists`, `core-pass`, `full-pass`가 썼다.
- 이 커밋의 핵심 gate: 다시 돌리지 않았다. 검토 에이전트의 cargo는 주도 세션이 시킬 때만 돌리고, brief가 허락한 것은 `test-gate.ps1`과 탐침이다. 위의 구현 에이전트 기록만 봤다.
- 탐침과 기록 파일은 `D:\hbstudio-wt\n1\target\` 아래에만 있다(`rp\`, `review-s1t2-*.log`). `target\gate-selftest\`는 내 `test-gate.ps1` 실행이 다시 만들었다.

REVIEW S1-T2 f7447f5b2feeb2bbc243e877dec6d4c7e7c9dc90 verdict=PASS

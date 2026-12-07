# GATE-SLIM gate의 되풀이 컴파일 둘을 없애기 (도구, G 차선, Opus)

## 문제

소유자: 「gate 너무 오래걸려」(2026-12-07). 진단은 `packages\GATE-BUILD\report.md`다. 컴파일 가운데 둘은 같은 것을 되풀이한다.

1. 시험 단계는 실행 파일을 두 번 짓고(모든 기능, 기본 기능) 시험 빌드가 모든 기능의 것을 또 짓는다. 첫 빌드의 결과는 쓰이지 않는다.
2. clippy 두 번이 서로의 캐시를 무효로 만들어, 하나만 바뀌어도 작업공간 전체를 두 번 검사한다.

진단이 잰 값: 둘을 없애면 `hbs_wire`가 바뀐 때 284 → 212초, `hbs_view_bench`만 바뀐 때 139 → 74초(시험을 돌리지는 않고 짓기까지만 잼).

## 목표

두 되풀이가 없다. gate가 검사하는 것은 줄지 않는다.

## 지켜야 할 것

1. **검사의 뜻.** 제품 코드에서 unwrap 계열을 `allow`로 끌 수 없다. 모든 대상의 clippy. 기본 기능으로 지은 실행 파일에 `fixtures`가 들지 않는다는 확인. 시험마다 필요한 실행 파일(다른 패키지의 것과 예제 포함, `testBins`)이 **그 gate가 본 소스로** 지어져 있다: 없거나 낡은 실행 파일로 시험이 통과하거나 건너뛰지 않는다. 이것이 이 꾸러미에서 가장 위험한 곳이다.
2. 핵심 gate와 전체 gate 모두에 해당한다. 빌드 자리, 작업 수 4, 30 GB 문턱, 오프라인 vendor, `CARGO_INCREMENTAL=0`은 그대로다.
3. 컴파일 원본의 확인(「Compiled sources」)과 같은 뒤 단계가 보는 것이 그대로다(어느 폴더의 산출물을 읽는지까지).
4. 산출물은 자기 worktree의 `target\` 아래다. 늘어나는 디스크를 재어 적는다.

「모든 기능, dev 의존 없음」 조합의 빌드가 없어지는 것은 주도 세션이 받아들인다(그 조합으로 파는 것도 시험하는 것도 없다). 그 밖에 잃는 것을 찾으면 멈추고 보고한다.

## 필독

`AGENTS.md` 4·6·7·8절, `packages\GATE-BUILD\report.md`, `tools/README.md`의 clippy, tests, testBins, 「Build tokens」, 「Artifact policy」, `tools/gate.ps1`과 `tools/lib`, `tools/test-gate.ps1`, `tools/policy/layers.json`의 `testBins`, ADR 0055·0069·0073·0074.

## 범위 밖

작업 수, 증분 컴파일, 프로필, `windows` 기능의 통일, clippy 앞의 단계, 시험의 내용.

## 수용 기준

1. 「지켜야 할 것」 1의 문장마다 그것이 깨지면 실패하는 자체 시험이 있다(있는 것이면 이름). 특히 낡거나 없는 실행 파일: 실행 파일을 짓지 않게 하거나 옛것을 남기는 변이에서 gate가 실패한다.
2. 실행 파일이 하나도 없는 `target`에서 시작한 핵심 gate(한 크레이트의 범위)와, 전체 gate의 시험 단계가 통과한다. 실제로 돌려 보고 적는다.
3. 앞뒤의 시간을 진단과 같은 두 경우(`hbs_wire`, `hbs_view_bench`의 바뀜)로 재어 조건과 함께 적는다. 줄지 않으면 넣지 않고 그렇게 보고한다.
4. `tools/README.md`가 새 동작과 같다.
5. 핵심 gate PASS와 `tools\test-gate.ps1` PASS.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\p3n3w-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 코드 읽기와 쓰기는 한다. cargo가 필요해졌는데 아직 없으면 턴을 `WAIT GATE-SLIM`으로 끝낸다. 그 뒤에도 주도 세션이 같은 멈춤을 청할 수 있다. 다른 빌드가 조용해지기를 스스로 기다리며 턴을 붙잡지 않는다.

## 보고

본문을 worktree의 `target\gate\report.md`에 쓰고(앞 꾸러미의 파일은 덮는다. 쓰지 못하면 마지막 메시지만) 마지막 메시지에도 낸다. 형식은 `AGENTS.md` 8절이다. 마지막 줄 `REPORT GATE-SLIM <커밋> gate=PASS|FAIL`.

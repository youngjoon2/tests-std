# BB3-FIX-PROP hbs_plan 속성 시험의 진단 목록 (구현 에이전트, n1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/BB3-FIX-PROP`, base는 `scope.txt`의 `base`다. VENDOR가 병합된 main이다.
- **이 main의 빌드.** cargo는 외부 소스를 저장소의 `vendor\`에서 오프라인으로 읽는다(ADR 0055).
- **원천.** VENDOR 보고(`D:\hbstudio-wt\coord\packages\VENDOR\report.md`)의 「리드에게 요청」 6과 판정 J108이다.

## 문제
- `hbs_plan`의 속성 시험 `every_generated_file_of_the_full_grammar_keeps_the_properties`가 무작위 입력에 따라 실패한다.
- 시험이 아는 진단 종류의 손 목록 `KINDS`(`crates/hbs_plan/tests/scenarios/binding/properties/mod.rs`)에 `PlanKind::SourceNotSampled`가 없다.
- 그래서 생성된 입력이 그 진단을 내면 실패한다. 최소 실패 입력은 VENDOR 보고에 있다.

## 고칠 것
1. 그 시험이 제품의 진단 종류를 모두 안다. 빠진 종류 때문에 실패하지 않는다.
2. 앞으로 `PlanKind`에 종류가 더해질 때 이 목록이 빠지면 그 자리에서 실패하는 확인이 있다. 무작위 입력이 우연히 닿기를 기다리지 않는다.
   - 방법은 네가 정한다. 제품에 공개 표면을 더하면 `hbs_plan.md`에 적는다.
3. VENDOR 보고의 최소 실패 입력을 고정 사례로 둔다.

## 수용 기준
1. 위 셋마다 고침과 시험이 있다. 고치기 전 트리에서 2·3의 시험이 실패한다.
2. 핵심 gate PASS.

## 보고
공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-PROP <커밋> gate=PASS|FAIL`이다.
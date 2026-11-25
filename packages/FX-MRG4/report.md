# FX-MRG4 보고
- rev: 16 | package: FX-MRG4 | status: done
- branch: pkg/FX-MRG4 | commit: 1fd05b7b13b4307edd9ce1593ca546225c985420 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약
- D:\hbstudio-wt\n3\crates\hbs_engine\tests\stage_two\guard.rs의 `the_engine_binds_the_identity_by_the_rule_preflight_holds`가 이제 `hbs_plan::identity_refusals`에 넷째 인자 `&Selection::default()`를 넘긴다. `Selection`은 `use hbs_plan::{ImageFact, ImageState, Selection}`으로 들여온다.
- 같은 원인의 다른 자리는 없다. 이 한 자리를 고친 뒤 워크스페이스 전체 `check --all-targets --all-features`가 오류 없이 끝났다. `hbs_plan/tests/preflight/mod.rs`의 두 호출은 원래 `&Default::default()`를 넘기고 있었고, `hbs_cli/src/check.rs`의 호출도 원래 인자가 넷이다.

## 수용 기준별 근거
1. 핵심 gate PASS. 범위 파일의 `crate hbs_engine` 줄이 엔진 시험을 고른다. gate에서 엔진 통합 시험 바이너리가 358개 모두 통과했다(0 failed, 0 filtered out). 고친 시험만 이름으로 돌린 것도 통과다. 명령은 `.\tools\cargo.ps1 test -p hbs_engine --all-features --locked '--' the_engine_binds_the_identity_by_the_rule_preflight_holds`이고 결과는 `test stage_two::guard::the_engine_binds_the_identity_by_the_rule_preflight_holds ... ok`다. (`--all-features` 없이 돌리면 엔진 시험 크레이트의 `compile_error!`가 그 플래그를 요구한다.)
2. `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 통과했다. 출력의 마지막 줄은 다음과 같다.
   `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 34s`

## 설계 결정과 이유
- 빈 선택(`Selection::default()`)을 넘긴다. 목록이 비어 있으면 모든 테스트가 골라진다. 이 시험은 엔진에 주는 계획 전체에서 사전 점검과 엔진의 `[identify]` 묶음 규칙이 같은지를 본다. 엔진은 선택 없이 계획 전체를 받는다. 그래서 짝이 되는 사전 점검도 선택 없음(모든 테스트)이어야 시험의 뜻이 지금과 같다(`hbs_plan.md` 6.4, FX-GEN2 `report-r1.md` 판단 9). 이 뜻을 한 줄 주석으로 적었다.

## gate 출력
```
test result: ok. 358 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.75s

   Doc-tests hbs_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_engine

running 9 tests
test crates\hbs_engine\src\guard.rs - guard::CheckedCall (line 45) - compile fail ... ok
test crates\hbs_engine\src\guard.rs - guard::CheckedCall (line 69) - compile fail ... ok
test crates\hbs_engine\src\guard.rs - guard::CheckedCall (line 61) - compile fail ... ok
test crates\hbs_engine\src\guard.rs - guard::CheckedCall (line 53) - compile fail ... ok
test crates\hbs_engine\src\engine.rs - engine::Engine (line 76) - compile fail ... ok
test crates\hbs_engine\src\guard.rs - guard::RecoverySession (line 1158) - compile fail ... ok
test crates\hbs_engine\src\target.rs - target::RunTarget (line 9) - compile fail ... ok
test crates\hbs_engine\src\port.rs - port::Effect (line 276) - compile fail ... ok
test crates\hbs_engine\src\target.rs - target::SessionShape (line 59) - compile fail ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
없음

## 의존성과 lock 변경
없음

## 리드에게 요청
- 이 보고를 D:\hbstudio-wt\coord\packages\FX-MRG4\report.md에 옮겨 적어 달라(하네스가 서브에이전트의 그 파일 쓰기를 막았다).

REPORT FX-MRG4 1fd05b7b13b4307edd9ce1593ca546225c985420 gate=PASS

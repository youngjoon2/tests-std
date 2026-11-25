# FX-MRG4 FX-GEN2와 FX-BENCH 병합 뒤의 엔진 시험 컴파일

## 문제

FX-GEN2(main `0e56bfaa`)가 `hbs_plan::identity_refusals`에 넷째 인자 `selection: &Selection`을 더했다(FX-ENG3 요청 5, 사전 점검의 적용 범위). FX-GEN2의 핵심 gate는 `hbs_engine`의 시험을 고르지 않아 이것을 보지 못했다.

실패 방식: main `9c87637f`의 전체 gate가 clippy(모든 대상)에서 실패한다.
- 오류: `crates/hbs_engine/tests/stage_two/guard.rs` 1173행의 `hbs_plan::identity_refusals(plan.plan(), &case.registry, &case.dut)`가 `E0061: this function takes 4 arguments but 3 arguments were supplied`다.
- 기대: 그 시험이 컴파일되고 지금의 뜻(선택 없음 = 모든 테스트)으로 통과한다.

## 목표

main의 전체 gate가 통과한다. 이 꾸러미는 그 한 자리만 고친다. 같은 원인의 다른 자리가 있으면 함께 고친다.

## 필독

- `AGENTS.md`
- `docs/interfaces/hbs_plan.md`의 `identity_refusals`(6.2)
- `packages/FX-GEN2/report-r1.md`의 판단 9

## 수용 기준

1. 핵심 gate PASS. 범위 파일의 `crate` 줄이 `hbs_engine`의 시험을 고른다.
2. 워크스페이스 전체 `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 통과한다. 출력의 마지막 줄을 보고에 붙인다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MRG4\report.md`

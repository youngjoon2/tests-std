# P2-C 보고 (수정 회차 1)
- rev: 23 | package: P2-C | status: done
- branch: pkg/P2-C | commit: 09aed7ab10167edec8a0b406519d372f3ed86f57 | gate: PASS(공식 범위)

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`. 커밋: 811eda0c(main 7cdbb496 합침, 충돌 없음), 09aed7ab(N3 문서).

## 변경 요약
- **N1.** 공식 범위로 핵심 gate PASS.
- **N2.** main 합침, 충돌 없음.
- **N3.** `docs/design/README.md`(표와 「2단계 개선의 계약」 묶음), `AGENTS.md`(Rev 23, 5절 표에 `cmd_calc`, 규칙 9: text·schema·rpc·wire·adapter에만 의존, 정규식은 `cmd_calc`에만), 설계 11장 규칙 9를 정책과 같게, `tools/README.md`(reach의 `hbs_cmd_calc`, api 규칙 `regex-only-in-calc`), `interfaces.md` 3.8절(새 번호 없이 앞 계약을 넓히는 표, 판 메모), `runtime.md` 1.2·6.1(계약만 있는 실행 파일 `hbs-cmd-calc.exe`, `packs\calc\bin\`).

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: 552 통과, 1 실패(`tokens-vanishing-slot-file-is-busy`, TOK 조사 중).

## 남은 것
- 골격 `NotInThisStage` 15곳은 LB-N·SUITE-N1이 지운다. 손 바이트 시험은 구현 꾸러미. `hbs_cmd_calc`·`packs/calc`·regex·vendor는 CALC-N2. 요구 행은 리드. ADR 색인 0056은 나중 병합 쪽.

## 리드에게 요청
1. `interfaces.md` 3.8절 상태 칸에 병합 커밋.
2. 이어받기 안내.

REPORT P2-C 09aed7ab10167edec8a0b406519d372f3ed86f57 gate=PASS

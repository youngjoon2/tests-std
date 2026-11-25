# FX-MRG5 기록 판 3과 전송 크레이트의 고정 시험

## 문제

FX-GEN2(main `0e56bfaa`)가 기록 판을 3으로 올렸다(`hbs_record::RECORD_VERSION`, `packages/FX-GEN2/report-r1.md`). FX-GEN2의 핵심 gate는 `hbs_wire`의 시험을 고르지 않아 이것을 보지 못했다.

실패 방식: main `81fe5542`의 전체 gate에서 `hbs_wire`의 `pin::the_protocol_is_version_1_and_the_record_version_2`가 실패한다. 그 시험은 `RECORD_VERSION == 2`를 손 값으로 박아 두었다(ACC-1.8, 동결된 표면을 손 값과 견줌). 기대는 그 시험이 기록 판 3을 손 값으로 보는 것이다. 이름과 문서 주석도 그 사실에 맞춘다.

워크스페이스 전체 시험(`--no-fail-fast`)에서 실패는 이 하나뿐이다.

## 목표

main의 전체 gate가 통과한다. 이 꾸러미는 그 시험 하나만 고친다.

## 필독

- `AGENTS.md`(12절: 기준 파일과 동결 표면)
- `docs/interfaces/hbs_record.md`의 「기록 판 3」, `hbs_wire.md`

## 수용 기준

1. 핵심 gate PASS. 범위 파일의 `crate` 줄이 `hbs_wire`의 시험을 고른다.
2. 시험의 손 값이 `PROTOCOL == 1`, `RECORD_VERSION == 3`이다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MRG5\report.md`

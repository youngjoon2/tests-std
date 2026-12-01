# CSVD 보고
- rev: 22 | package: CSVD | status: done
- branch: pkg/CSVD | commit: 2fc97627289402ead9894fcf635a9b6522df9f68 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- **hbs_script: 줄 `unconverted REASON '원문'`.**
  - 표면: `NodeKind::Unconverted`, `UnconvertedReason`(닫힌 낱말 여덟과 `ALL`·`as_str`·`parse`), 머리 낱말 `UNCONVERTED`(`Keyword`가 아님).
  - 쓰는 곳: 테스트 본문, step, 준비, 정리, 반복 본문. 창과 그룹 안은 `child-not-allowed`다.
- **hbs_catalog: 대응표 판 2.**
  - 키: `kind = "call"`(`role = "none"`뿐), `const`, `words`, `unit`, `expected_min`/`expected_max`.
  - 판 1은 그대로 읽는다. `params`는 (키, 대상) 짝 꼴을 지킨다.
- **hbs_plan.**
  - 초안: `scenario_csv::draft`
  - 다시 변환: `reconvert`(`patches`, `ReconvertRefusal`)
  - 그 밖의 표면: `unconverted_lines`·`_line`·`_reason`·`_label`
  - 진단 `unconverted-line`(unresolved)은 파일의 모든 자리에 선다.
  - `.hbt`→CSV는 자리를 `Structure`로 거부한다.
  - 엄격한 변환의 슬롯 코드를 나눴다. 바이트와 거절은 그대로다.
- **hbs_cli: 새 명령 `hbs convert <test.csv> <new.hbt> [--draft]`.** 끝 코드 0/1/2, 덮어쓰지 않음, 새 파일 자리의 레지스트리, 도움말 13줄.
- **fixture `fixtures/s7/csv/draft/`.**
  - 판 2 대응표 `bench-map.toml`
  - 이유 짝: strict, unresolved, param, conflict, structure, timing, declaration, slot, hold
  - 판 2 규칙 짝: words, unit, const, range, call
- **문서.**
  - ADR 0056, 설계 6.2·6.4·6.6, 13장
  - 계약: `scenario-csv.md`, `hbs_script.md` 31절, `hbs_plan.md`, `hbs_catalog.md`, `hbs_cli.md` 23절, `hbs_view_source.md`(CSVD-G가 쓸 표면)
  - `ux.md` 3절의 근거 칸, FS-EDT-15, 용어집, 요구, 설명서, 코드 지도

## 수용 기준별 근거
1. **엄격 변환과 바이트가 같다.** `a_file_the_strict_conversion_converts_is_its_own_draft`, 속성 시험 `the_draft_of_a_file_that_converts_is_the_strict_conversion`, CLI 시험.
2. **자리의 원문이 행과 같다.** 속성 시험 `the_original_of_an_unconverted_line_is_its_row`. 따옴표, `,`, `#`, 한글, LF/CRLF를 덮는다.
3. **실행을 막는다.** `a_plan_with_an_unconverted_line_does_not_run`이 본다. 이유마다, 건너뛴 테스트와 고르지 않은 테스트, 파일 setup에서 막는다. 새 종류를 `PlanKind::ALL`에 넣었다.
4. **슬롯을 통째로 다룬다.** `a_slot_reason_leaves_every_row_of_the_slot`.
5. **다시 변환은 국소적이다.** `converting_again_changes_only_the_lines_of_its_slot`, 속성 시험 `converting_again_is_local`.
6. **판 2의 양방향.** `every_rule_of_version_2_converts_both_ways`, `what_version_2_cannot_say_is_refused_with_its_cause`, `tests/csv_map`.
- 핵심 gate PASS.

## 설계 결정과 이유
- **`unconverted`는 `Keyword`가 아니다.** 31개는 사람이 쓰는 낱말이고, 범위 밖 `form/author.rs`가 그것을 빠짐없이 짝짓는다.
- **이유 낱말은 여덟이다.** `declaration`(팩 항목이 선언과 맞지 않음)과 `slot`(같은 슬롯의 다른 행이 안 바뀜)을 더했다.
- **슬롯을 통째로 바꾼다.** 슬롯의 시간은 모든 행의 성질이다. 그래야 다시 변환의 결과가 처음부터 변환한 것과 같다.
- **hold 줄.** 테스트 끝에 `unconverted hold '역할.해제'`를 둔다. 다시 변환은 더하기만 하고 지우지 않는다.
- **초안이 없는 경우.** 행 꼴 오류, `Params` 문법 오류, 한도, 대응표를 못 읽음은 엄격 변환과 같이 거부한다.
- **명령줄.** 변환 명령이 없었다. 그래서 `hbs convert`를 더했다.
- **판 2의 꼴.** 범위 밖 시험 둘이 쓰는 필드 집합을 지켰다. const는 `CsvSource::Constant`다.
- **call.** `role = "none"`만 받는다. `.hbt`→CSV는 대응표가 그 이름의 call을 가질 때만 판 2로 본다.
- **고르기와 단위.** const가 맞는 항목을 고르고, 여럿이 남으면 대응 충돌이다. unit은 거꾸로 정확히 바꾼다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **초안 4.3과 다른 점.** 이유 여덟, 슬롯 통째로, `hbs convert`, 대응 충돌. 근거는 ADR 0056이다.
- **`ux.md` 3절.** `StatusWord::ALL` 견줌 시험 때문에 행을 더하지 않았다. 근거 칸에만 적었다.
- **화면.** CSVD-G의 몫이다.
- **다시 변환의 한계.** 사람이 슬롯을 고친 뒤의 결과는 보장하지 않는다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- **고정 어휘 넷.** `변환 안 된 줄`, `초안(변환 안 된 줄 <n>)`, `슬롯의 다른 행`, `놓지 않은 보유`를 `ux.md` 3절 행으로 올릴지 정해 달라. 올리려면 `hbs_schema::StatusWord`를 바꿔야 한다.

REPORT CSVD 2fc97627289402ead9894fcf635a9b6522df9f68 gate=PASS
# FX-MRG5 보고
- rev: 16 | package: FX-MRG5 | status: done
- branch: pkg/FX-MRG5 | commit: 5dbe9a09865d96181d27ae0c6cd61d140d49e6fb | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- `crates/hbs_wire/tests/pin/mod.rs`: 고정 시험 `the_protocol_is_version_1_and_the_record_version_2`를 `the_protocol_is_version_1_and_the_record_version_3`으로 바꿨다. 손 값은 `PROTOCOL == 1`, `RECORD_VERSION == 3`이다. 문서 주석은 FX-STOP이 판을 2로, FX-GEN2가 3으로 올렸다는 것(머리의 `procedure` 입력이 실행에 쓰인 절차 파일 모두를 적는다, `hbs_record.md` "기록 판 3")과 프로토콜은 그대로라는 것을 적는다. 이 시험이 잡는 변이를 적은 `Catches:` 줄을 더했다.
- 다른 파일은 바꾸지 않았다(base 이후 바뀐 경로 1개).

## 수용 기준별 근거

1. 핵심 gate PASS. gate의 선택 줄은 `crate entries [hbs_wire]`이고, `cargo test -p hbs_wire`가 돌았다. `pin::the_protocol_is_version_1_and_the_record_version_3 ... ok`, 255개 통과, 0개 실패.
2. 시험의 손 값: `assert_eq!(PROTOCOL, 1);`, `assert_eq!(RECORD_VERSION, 3);`.

## 설계 결정과 이유

- 시험 이름의 숫자를 판에 맞췄다. 브리프가 이름과 문서 주석도 그 사실에 맞추라고 했다. 저장소에서 옛 이름을 부르는 곳은 없다(검색함).
- 손 값은 상수 3을 그대로 쓴다. `RECORD_VERSIONS_READ`나 다른 표면에서 끌어오지 않는다. ACC-1.8의 고정 시험은 동결된 표면을 손 값과 견주기 때문이다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_wire]; readers of changed files []; unresolved readers []
[gate] Note: unresolved readers [hbs_bench] not selected: every changed file is a .rs file, and no crate compiles a .rs file outside its own directory (compiled sources)
[gate] START clippy
...
[gate] START tests
> cargo test -j 2 -p hbs_wire --all-features --locked
...
test pin::the_protocol_is_version_1_and_the_record_version_3 ... ok
...
test result: ok. 255 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 없음. 아래는 참고 사항이다. `docs/interfaces/hbs_wire.md`의 14절(377, 381행)은 "`PROTOCOL`, `RECORD_VERSION`, 판 줄은 오르지 않는다"는 2단계 규칙을 지금 시제로 적는다. FX-STOP(판 2)과 FX-GEN2(판 3)가 그 뒤에 판을 올렸다. 판 3은 `hbs_record.md` "기록 판 3" 절에 적혀 있다. 이 꾸러미의 범위는 시험 하나이므로 문서는 고치지 않았다.

## 의존성과 lock 변경

없음

## 리드에게 요청

- report.md를 조율 폴더에 옮겨 주기 바란다(위 본문 그대로).

REPORT FX-MRG5 5dbe9a09865d96181d27ae0c6cd61d140d49e6fb gate=PASS

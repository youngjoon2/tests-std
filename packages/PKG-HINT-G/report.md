# PKG-HINT-G 보고 (수정 회차 1)
- rev: 24 | package: PKG-HINT-G | status: done
- branch: pkg/PKG-HINT-G | commit: 4e65bf5e4c3b65706b2664f7702083fbbd292768 | gate: PASS

## 변경 요약
- **F1: 이의. 고치지 않았고 새 커밋도 없다.** 같은 조건에서 견주면 이 꾸러미의 코드와 main의 코드에서 이 시험의 시간이 같다. 늦어진 것은 PC 부하 때문이다. 근거:
  - **같은 조건의 A/B.** 같은 worktree, 같은 `target\`, 같은 `hbs-sim.exe`·`hbs-driver-std.exe`로 견줬다.
    - 이 꾸러미의 트리: `finished in` 35.80 s, 38.21 s, 36.32 s.
    - main의 코드: 바뀐 소스 다섯(`hbs_cli`의 `packs/command.rs`, `packs/next_step.rs`, `packs/next_step/tests.rs`, `hbs_files/src/project.rs`, `hbs_schema/src/lib.rs`)을 잠시 base `d7f66696`의 것으로 되돌리고 `hbs.exe`를 다시 지었다. 결과는 35.87 s, 34.99 s.
    - 그 뒤 `git checkout HEAD --`로 되돌렸고 작업 트리는 깨끗하다.
    - 차이가 없다. 같은 base 코드가 리드의 측정에서는 73 s였고 여기서는 35 s다. 리드의 측정도 부하 아래에서 잰 것이다.
  - **코드 경로.** 이 시험(`hbs_cli::pack_test`, 템플릿 아홉)이 지나는 곳에서 이 꾸러미가 바꾼 것은 둘뿐이다.
    - `declared_argv`의 `"python"`을 같은 값의 상수 `hbs_schema::next_step::INTERPRETER`로 바꿨다.
    - `hbs_files`의 `PROJECT_PACKS`를 같은 값의 `hbs_schema` 상수로 바꿨다.
    - 다음 할 일의 글은 거부될 때만 짓는다. 이 시험의 템플릿은 모두 통과하므로 그 길을 타지 않는다.
  - **리드의 실패 기록.** g1의 `target\testkit`에 남은 두 사례 폴더에서 템플릿마다의 시간이 크게 흔들린다.
    - `case-68436-367`(11:26, 같은 프로세스의 사례 367번째. hbs_cli 시험 전체를 돌리던 중): hex_relay 44 s.
    - `case-52604-0`(11:31, 따로 돌린 것): 같은 hex_relay가 9 s, scpi_supply 6 s 대 11 s, hid_relay 30 s. asymmetric_hid와 demo에 이르기 전에 120 s에 닿았다.
    - 같은 바이너리로 템플릿 하나가 다섯 배 흔들리는 것은 코드가 아니라 부하의 모양이다.
    - 그 무렵과 지금의 빌드 슬롯 보유자(로그에 남은 것): main 사본 `D:\hbstudio`의 `cargo test --workspace --all-features`, `n4`의 `--workspace --no-run`, `n5`와 `g2`의 시험. 이 시험의 하위 프로세스(엔진, 드라이버, 시뮬레이터)는 다른 worktree의 시험 프로세스와 CPU를 나눈다. 빌드 슬롯은 cargo만 세고 시험 실행 파일의 프로세스는 세지 않는다.
- **내 gate가 통과한 까닭.** 두 번 모두 이 시험이 120 s 안에 끝났다.
  - 첫 gate(11:05 무렵): 60 s를 넘었고(`has been running for over 60 seconds`) 통과했다. hbs_cli 통합 시험 508개가 249.84 s.
  - 이번 회차의 gate: 역시 60 s를 넘고 통과했다. 508개가 266.43 s. 이 gate가 도는 동안에도 `D:\hbstudio`의 `--workspace` 시험과 `n4`, `n5`가 돌았다.
  - 이 시험은 부하 아래에서 60~120 s 사이에 있어, 그때의 PC 부하에 따라 한도를 넘거나 넘지 않는다. 이것은 main에서도 같다. 리드가 잰 73 s도 그 범위다.

## 수용 기준별 근거
첫 보고와 같다. 이 회차에는 코드와 문서를 바꾸지 않았다.

## 설계 결정과 이유
- 시험의 한도와 성질은 바꾸지 않았다. 이 꾸러미에는 고칠 원인이 없어서 커밋을 더하지 않았다. 부하에 민감한 이 시험을 어떻게 할지는 이 꾸러미 범위 밖이다. `hbs_cli` 시험 지원과 `hbs_testkit`의 감독 한도, 또는 운영(동시 실행) 문제다.

## gate 출력
```
test pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator has been running for over 60 seconds
test pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator ... ok
test result: ok. 508 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 266.43s
...
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 이 시험은 다른 worktree의 시험·빌드와 겹치면 120 s 한도를 넘을 수 있다. main의 코드에서도 그렇다. 편히 쉬는 PC에서는 약 36 s, 부하 아래에서는 60~120 s다.
- 첫 보고의 소유자 확인 항목은 그대로다: 이유 줄과 툴팁의 길이와 잘림.

## 의존성과 lock 변경
없음

## 리드에게 요청
- F1의 판정을 부탁한다. 검증은 부하가 적을 때 다시 하면 된다. 같은 조건의 A/B는 위와 같다.
- 이 시험이 부하로 실패하는 것을 막으려면 따로 꾸러미가 필요하다. 길은 셋이다:
  - 감독기가 이 시험을 PC 단위로 홀로 돌리기
  - 동시 시험 실행을 운영에서 막기
  - 시험을 나누기

REPORT PKG-HINT-G 4e65bf5e4c3b65706b2664f7702083fbbd292768 gate=PASS

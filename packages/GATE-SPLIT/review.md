# GATE-SPLIT 검토
- reviewed_commit: ea8bb54b3c47a07052d92c5a804e7fba46160e51 | base: 504dd113c1d0ae83ee8a1d4fcc950ff70218679a | verdict: PASS

## 수행한 검증

cargo와 gate는 돌리지 않았다. 차이 전부, 바뀐 시험이 부르는 제품 코드, `target\gate\split\`의 원자료를 읽었다.

- **옮긴 코드.** `Client`와 `method_of`(`support/control.rs`)는 `pub`, 상수 이름, 줄 나눔 말고는 앞과 같다. `bad_descriptors_…`의 본문은 이름 문자열만 다르다. 나머지 파일은 이름 문자열, `use`, 차례의 종류만 바뀌었다. 빠진 단언은 없다.
- **이름.** `fin-base1.txt`와 `fin-after1.txt`의 통과한 549개를 짝지었다. 바뀐 것은 30개이고 함수 이름의 모음은 같다.
- **격리.**
  - 혼자 사례는 27개에서 25개가 되었다. 준 둘은 보고의 S5 둘이다. `turn_alone`으로 바꾼 영어 둘은 앞과 같은 `supervise_alone(…, LIMITS)`이다.
  - `taps-ahead1.log`, `taps-ahead2.log`를 다시 계산했다. 혼자 사례 25개와 다른 사례의 겹침은 0이다. 첫 사례부터 마지막 혼자 사례의 끝까지 77.8초, 75.8초다(앞 `base1`은 189.6초).
  - 차례의 규칙(`turns.rs`)은 그대로다. 순서는 시간에만 걸리고 판정에는 걸리지 않는다.
- **S5 둘.** 코드로 확인했다.
  - `rsp::the_trace32_…`: `packs/testing.rs`의 `run`이 매니페스트를 읽고 바로 거부한다. 띄우는 것은 60초로 묶인 `hbs.exe` 하나다.
  - `calc::a_product_…`: `command_test::run`의 첫 일인 `pinned_for_test`가 거부한다. 명령을 띄우는 곳(5초 기한)은 그 뒤다. calc에는 드라이버가 없다.
- **변이.** `mut-A/B/C.txt`의 실패한 이름(4, 16, 7개)이 보고의 표와 맞는다. S5 둘은 C에서 실패한다.
- **부하.** `load-s5.txt`: 83개씩 10회, 실패 0.
- **시간.** 네 실행의 `finished in`과 gate의 141.69초가 보고와 같다.
- **병합.** main `9fe95c17c`(SIM-REAP)와 충돌 없음(`git merge-tree`). SIM-REAP은 이 시험 대상에서 주석 하나만 바꿨다.
- **범위, 3·4절.** 바뀐 14개는 범위 안이다. 보호 경로, private 값, `allow`, `#[ignore]`, 한도 변경, 재시도 없음. 커밋 메시지는 규칙대로다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 보는 것과 변이 | 충족 | 나눈 사례 없음. 옮긴 30개의 본문과 이름 대조, 일곱 무리 모두 변이에서 실패 |
| 2 혼자가 아니게 한 것 | 충족 | 까닭이 보고에 있고 코드와 맞음. 부하 10회 실패 0 |
| 3 시간 | 충족 | 앞뒤 두 번씩, 다른 worktree의 상태와 함께. 조건은 아래 「확인하지 못한 것」 |
| 4 시험의 수 | 충족 | 549 → 549 |
| 5 핵심 gate | 충족 | `gate.txt`의 마지막 줄 PASS |

## 결함

F1 [경미] `crates/hbs_cli/tests/support/mod.rs`의 `supervised_alone` 설명. 까닭이 코드에 없다.
   실패 방식: 설명은 `hbs pack test`를 돌리는 시험이 `supervised_alone`을 쓴다고 한다. S5 둘은 `hbs pack test`를 돌리는데 `supervised`를 쓰고, 그 자리에 까닭(제품의 기한에 닿기 전에 거부됨)이 없다. 읽는 사람은 둘을 잘못으로 보고 되돌리거나, 기한이 걸린 다른 사례도 나란히 돌려도 된다고 볼 수 있다. 까닭은 보고에만 있다.

F2 [경미] `crates/hbs_cli/tests/support/mod.rs`의 `turn_alone`, `hbs_cli.rs`의 `ahead` 주석. 지키는 것이 절반이다.
   실패 방식: `ahead::`보다 이름이 앞서는 모듈(예: `adc`)에 긴 사례가 들어오면 혼자 사례가 다시 그것을 기다리는데, 아무것도 실패하지 않는다. `hbs_testkit::supervise_alone`을 바로 부르는 사례(이 꾸러미 전에 둘이 그랬다)도 확인을 지나지 않는다. 잃는 것은 시간뿐이다.

F3 [경미] `crates/hbs_cli/tests/hbs_cli.rs` 머리글. 사실과 다르다.
   실패 방식: 머리글은 모듈이 `mod.rs`가 있는 폴더라고 한다. `ahead`는 `pack_commands/ahead.rs`이고 `calc`, `fx_conf`, `bench_run/interactive`의 파일을 `#[path]`로 가져온다. 시험 이름 `ahead::fx_conf::…`에서 폴더를 찾는 사람이 `tests/ahead/`를 찾지 못한다.

## 계약의 문제

- `hbs_testkit.md` 18절은 「혼자 사례의 순서나 시작 시각이 정해진다」고 가정하지 말라고 한다. 이제 `hbs_cli`는 시간을 위해 libtest의 이름 순서에 기댄다. 판정은 기대지 않으므로 어긴 것은 아니지만, 문서에 그 구분이 없다.
- 구현 에이전트가 요청한 옛 이름(`hbs_testkit.md` 18절 「쓰는 곳」, `hbs_cli.md`의 LOAD-7, `code-map/io.md` 840행)은 실제로 낡았다.

## 확인하지 못한 것

- **시간의 조건.** 앞의 두 번은 모두 g1의 빌드와 겹쳤고 뒤 1은 겹치지 않았다. 둘 다 겹친 짝은 뒤 2와 앞 2(150.7 대 188.8초)뿐이다. 준 것은 분명하고 크기는 그 짝이 더 공정하다. 겹침 없는 앞의 값은 없다.
- **부하의 세기.** 부하 10회는 16 스레드 PC에서 시험과 burner 8개가 모두 Idle이었고 실행마다 15.9~17.6초로 고르다. 센 부하는 아니다. S5 둘은 코드의 까닭으로 받았다.
- **합친 나란한 구간의 흔들림.** 혼자 무리가 앞으로 가서 나머지 사례가 끊김 없이 함께 돈다. 549개 전체의 성공은 다섯 번(`ahead1`, `ahead2`, `fin-after1`, `fin-after2`, gate)이고 센 부하에서는 보지 않았다.
- **S6의 판단.** 나눈 것과 나누지 않은 것을 한 번씩 잰 것이다(153.6 대 153.5초). 커밋에 없어 코드는 보지 못했다.
- 보고의 「`rehearsal.rs`의 사례는 시각을 적지 않았다」는 격리의 빈틈이 아니다. 그 파일은 `src/bench/mod.rs`가 가져오는 lib 시험이고 다른 프로세스에서 돈다.

REVIEW GATE-SPLIT ea8bb54b3c47a07052d92c5a804e7fba46160e51 verdict=PASS

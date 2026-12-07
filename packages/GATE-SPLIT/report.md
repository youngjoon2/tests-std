# GATE-SPLIT 보고
- rev: 25 | package: GATE-SPLIT | status: done
- branch: pkg/GATE-SPLIT | commit: ea8bb54b3c47a07052d92c5a804e7fba46160e51 | gate: PASS

(주도 세션이 구현 에이전트의 마지막 메시지를 옮겼다.)

## 변경 요약

`hbs_cli` 통합 시험이 **189~195초에서 142~151초**로 줄었다. 시험은 549개 그대로이고 제품 코드는 바꾸지 않았다.

- **S4 무리 모으기(넣음).** 혼자 도는 사례를 새 모듈 `ahead`(`pack_commands/ahead.rs`) 하나에 모았다. libtest는 이름 순서로 시작하므로 이 사례들이 맨 앞에 온다. 다른 사례가 끝나기를 기다리던 시간이 사라진다.
  - 파일은 제자리에 있고 모듈 경로만 바뀌었다(`bad_descriptors_…` 하나만 `ahead.rs`로 옮김).
  - `supervised_alone`은 이름이 `ahead::`로 시작하지 않으면 실패한다. 이 확인의 변이는 돌리지 않았다.
  - `conformance.rs`가 `bench_run` 밖에서도 쓰도록 `interactive.rs`의 `Client`를 `support/control.rs`로 옮겼다.
- **S5 나란히(둘만).** 아래 2.
- **S6 나누기(넣지 않음).** 돌려 보니 줄지 않았다. 아래 「설계 결정」.

## 수용 기준별 근거

**1. 보는 것과 변이.** 나눈 사례는 없다. 바뀐 이름은 30개다. 앞뒤 전체 이름을 짝지어 보니 함수 이름이 모두 같고 빠진 것이 없다. 단언도 그대로다.

| 앞 | 뒤 | 수 |
|---|---|---|
| `bench_run::interactive::conformance::` | `ahead::conformance::` | 6 |
| `calc::product::` | `ahead::calc::` | 4 |
| `fx_conf::` | `ahead::fx_conf::` | 4 |
| `pack_commands::external::` | `ahead::external::` | 3 |
| `pack_commands::rsp::` | `ahead::rsp::` | 3 |
| `pack_commands::shipped::` | `ahead::shipped::` | 9 |
| `pack_commands::bad_descriptors_…` | `ahead::bad_descriptors_…` | 1 |

제품을 잠시 고쳐 `ahead::` 30개를 돌리고 되돌렸다. 일곱 무리 모두 하나 이상에서 실패한다.

| 변이(고른 까닭) | 실패한 무리 |
|---|---|
| A 쌍둥이와 달라도 통과(틀린 팩을 놓침) | `fx_conf` 2, `rsp` 1, `conformance` 1 |
| B 쌍둥이와 같으면 실패(맞는 팩의 판정) | `shipped` 9, `fx_conf` 3, `rsp` 2, `conformance` 2 |
| C 응답 유실 뒤 재호출을 받음, 실패한 손 사례를 통과로 씀, 제품 팩 확인을 뺌, 상대 없는 드라이버의 거부를 뺌(넷을 한 번에) | `external` 2, `calc` 2, `rsp` 1, `bad_descriptors` 1, `conformance` 1 |

`wrong_sim`도 보는 `bad_descriptors`는 A에서 실패하지 않았다. 본문은 앞과 같다.

**격리.** 시각을 적은 두 번의 실행에서 혼자 사례 25개는 시각을 적은 다른 사례와 한 번도 겹치지 않았다. `tests/gate/rehearsal.rs`의 사례는 시각을 적지 않았다.

**2. 혼자가 아니게 한 것.**

| 사례 | 까닭(코드) |
|---|---|
| `calc::a_product_calc_pack_whose_declarations_changed_is_not_run` | `command_test.rs`의 제품 팩 확인이 프로그램을 띄우기 전에 거부한다. 띄우는 것이 없다 |
| `rsp::the_trace32_template_is_refused_…` | `testing.rs`의 `run`이 맨 앞에서 거부한다. 띄우는 것은 `hbs.exe` 하나이고 제품의 기한이 판정하지 않는다 |

부하(시험 트리와 burner 8개를 Idle로, 다른 시험 81개와 함께) 10회에서 실패 0. 나머지는 4~5초 기한이 판정에 걸려 혼자 둔다.

**3. 시간.** 같은 조건으로 앞뒤를 번갈아 쟀다. 감시기는 약 3초마다 봤다.

| | 시간 | 다른 worktree |
|---|---|---|
| 뒤 1 | 142.3 s | 없음 |
| 앞 1 | 195.2 s | g1 빌드(표본 79 중 44) |
| 뒤 2 | 150.7 s | g1 빌드(60 중 24) |
| 앞 2 | 188.8 s | g1 빌드(78 중 27) |
| 뒤, gate 안 | 141.7 s | 재지 않음 |

이보다 먼저 잰 것은 앞 194.2, 201.0초, 뒤 153.5, 152.3초다. 그때는 감시기가 고장이었다. g1의 파일 시각으로 보면 194.2초인 때만 흔적이 없고 나머지 셋에는 g1의 시험이 돌았다.

**4.** 549개 그대로. **5.** 핵심 gate PASS.

## 설계 결정과 이유

- **S6을 뺀 까닭.** `protection_faults` 열, `exchange_faults` 셋, `opening` 둘을 결함마다 나눠(594개) 한 번 돌렸다. S4만은 153.5초, 나눈 것은 153.6초였다(둘 다 g1의 시험과 겹침). 합친 일의 양이 같고, S4 뒤에는 긴 사례 앞에서 기다리는 것이 없다.
- **이름 `ahead`.** `alone`은 `aic_cli` 뒤에 와서 그 사례들을 기다린다.

## gate 출력

```
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
test result: ok. 549 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 141.69s
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 남은 시간의 절반쯤(약 76초)은 혼자 도는 사례 자체다(S2, 범위 밖).
- 시험의 끝에서 12~17초는 `gate::runs::real_engine_fault_simulator_never_passes_…`(22초) 하나만 돈다. SIM-REAP의 파일이라 두었다.

## 의존성과 lock 변경

없음

## 리드에게 요청

1. SIM-REAP 뒤에 위 `gate::runs` 사례를 결함마다 나누는 것. 잰 사례 시간으로 어림하면 약 15초가 더 준다(실제로 돌리지 않음).
2. 범위 밖 문서의 옛 이름: `hbs_cli.md`의 「꾸러미 LOAD-7」(`pack_commands::shipped::…`), `hbs_testkit.md` 18절 「쓰는 곳」, `code-map/io.md` 840행 근처.

REPORT GATE-SPLIT ea8bb54b3c47a07052d92c5a804e7fba46160e51 gate=PASS

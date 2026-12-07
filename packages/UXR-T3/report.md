# UXR-T3 보고
- rev: 25 | package: UXR-T3 | status: done
- branch: pkg/UXR-T3 | commit: 1332838b890be23bd6b4cf401c7408185959f3b1 | gate: PASS

## 변경 요약

| 목표 | 한 일 | 확인 |
|---|---|---|
| 1 섞인 언어 | `bench/connection.rs`의 `finish`가 콘솔 언어로 지은 글 하나를 두 언어의 이유에 넣던 것을 고쳤다. 끝 확인 실패, 뒤에 붙는 작업의 실패, `…, 잠금 해제: …`가 모두 언어마다 제 글이다 | `connection::tests` 둘, `bench::reap` 둘 |
| 2 `1 stop bits` | 값 1은 `1 stop bit`. 같은 글의 `{n} data bits`도 1에서 단수다. `grammar.rs`의 예외를 지웠다 | `the_refused_bits_are_singular_at_one`, 언어 원본 시험 15개 |
| 3 날짜 계산 | `hbs_schema::UtcTime` 하나로 모았다. 네 자리가 이것을 쓴다 | `hbs_schema`의 시험 둘과 네 자리의 앞 시험 |
| 4 `hbs_cli` 시험 | 결함을 도는 한 사례를 일곱으로 나눴다. GATE-SPLIT F1(까닭을 `support`와 두 자리에)과 F3(`hbs_cli.rs` 머리글)의 주석을 고쳤다 | 아래 기준 4 |

F2(GATE-SPLIT)는 지시에 없어 두었다.

## 수용 기준별 근거

**1.** `an_unconfirmed_end_is_said_in_each_language_s_own_words`가 남은 구성원, 도는 드라이버, 회수의 오류에서 앱의 이유(`control_reason`)의 영어와 한국어를 손 글과 견준다. 작업의 실패가 붙은 것도 본다. 두 콘솔의 글이 그 이유와 같은지도 본다. 콘솔의 글은 앞의 글자 그대로다. 앞의 둘은 `bench::reap`이 실제 프로세스와 잠금으로도 본다. 회수의 오류는 만든 값으로만 본다.

**2.** 정지 비트 1, 1.5, 2와 데이터 비트 1, 5, 7, 8의 두 언어. 예외 줄 없음.

**3.** 앞의 네 자리의 시험 값은 고치지 않았고 모두 통과한다. `hbs_schema`의 시험이 1970년 앞, 윤년(2000, 2024, 2100), 10000년, `i64`의 두 끝을 본다. `permits.rs`에 시험 하나를 더했다(시스템 시각이 담지 못하는 값은 앞처럼 날짜가 없다). 남긴 것:
- `permits.rs`의 범위 확인: 받는 범위를 그대로 두려고.
- `hbs_assist`의 `now_utc`: 날짜 계산이 아니라 시계 읽기다. 1970년 앞의 올림이 `hbs_cli`와 달라 합치면 값이 바뀐다.

**4. 대조표.** 새 사례는 모두 앞과 같은 함수 `exercise`를 같은 인자로 부른다. 단언은 바꾸지 않았다. 모듈 이름이 앞의 시험 이름이라 `safety-gate.md`의 이름으로 거르면 일곱이 다 돈다.

| 앞(한 사례의 차례) | 뒤(`…::`) |
|---|---|
| `power` + `reject` | `reject` |
| `power` + `no_reply` | `no_reply` |
| `power` + `late_reply` | `late_reply` |
| `power` + `exit` | `exit` |
| `power` + `out_of_limit` | `out_of_limit` |
| `power` + `safe_exit` | `safe_exit` |
| `parallel` + `safe_exit` | `parallel_safe_exit` |

**시간**(`hbs_cli` 통합 시험의 `finished in`, 빌드 뺌). 다른 worktree의 빌드나 시험이 돈 표본의 수를 약 5초마다 셌다.

| | 시간 | 이 사례만 남아 돈 끝 구간 | 다른 worktree |
|---|---|---|---|
| 앞 1 | 145.7 s | 재지 않음 | 표본 29 중 5(gate) |
| 앞 2 | 155.4 s | 10.2 s | 29 중 24(빌드) |
| 앞 3 | 152.3 s | 13.0 s | 30 중 16(시험) |
| 뒤 1 | 145.3 s | 2.0 s | 28 중 28(`hbs_cli` 시험) |
| 뒤 2 | 134.8 s | 1.0 s | 29 중 5 |
| 뒤, gate 안 | 140.1 s | 재지 않음 | 재지 않음 |

앞뒤의 범위는 맞닿는다(앞 1과 뒤 1). 부하가 비슷한 짝으로 보면 조용할 때 앞 1 → 뒤 2, 바쁠 때 앞 2·3 → 뒤 1이고 7~11초 준다. 끝 구간이 준 것이 더 분명한 근거다. 앞 3은 새 코드에 앞의 `runs.rs`만 되돌려 쟀다.

**5. 시험의 수와 변이.** `hbs_cli` 통합 549 → 555, `hbs_cli` lib 231 → 234, `hbs_schema` lib 6 → 8, `hbs_transport` lib 22 → 23. 변이는 돌리고 되돌렸다.

| 변이 | 실패한 시험 |
|---|---|
| 드라이버의 끝과 잠금 해제의 글을 콘솔 언어로 | `connection::tests` 둘, `bench::reap` 둘 |
| 붙는 작업의 실패를 콘솔 언어로 | `connection::tests` 둘 |
| `1 stop bits` | `the_refused_bits_are_singular_at_one` |
| 시스템 시각의 범위 확인을 뺌 | `an_expiry_has_a_date_only_when_…` |
| `UtcTime`의 날을 0쪽으로 나눔, 400년 규칙을 뺌 | `hbs_schema` 1, `hbs_cli` 5, `hbs_view_bench` 1, `hbs_assist` 1 |
| 결함이 있어도 종료 코드 `Clean`(`hbs_record`) | 나눈 일곱 모두와 `real_simulator_…` |

`every_count_of_seconds_has_a_date`의 변이(초를 `i64`로 자름)는 돌리지 않았다. 변이 뒤에 바뀐 것은 `connection::tests`의 이름 도우미 하나다(첫 gate의 `layers`가 시험의 `fixtures` 사용을 거부했다).

**6.** 핵심 gate PASS.

## 설계 결정과 이유

- **`hbs_schema`에 둠.** 네 자리가 모두 이미 의존하는 순수 크레이트다. 시계를 읽지 않고 초를 받는다.
- **잠금과 판정.** `finish`의 갈래는 그대로다: 모든 드라이버가 `Exited`일 때만 잠금을 푼다. 글 짓기만 두 함수로 뗐다.

## gate 출력

```
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_assist, hbs_cli, hbs_schema, hbs_transport, hbs_view_bench]; crate entries [hbs_cli, hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
test result: ok. 555 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 140.10s
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **회수의 오류에 원문 표지가 없다.** `ux.md` 13.1절은 `hbs_rpc`의 산문에 `엔진 원문` 표지를 요구한다. 지시의 「콘솔의 글은 지금과 같다」와 부딪친다(콘솔과 앱의 이유가 같은 글이다). 수용 기준을 따라 앞처럼 표지 없이 두었다.
- **기록의 글 하나가 바뀐다.** 벤치를 여는 데 실패한 기록의 `open_failed` 세부는 앞부터 한국어 글이다. 영어 콘솔에서 섞이던 영어가 이제 한국어다.

## 의존성과 lock 변경

없음

## 문서에 고칠 것

- `docs/architecture/code-map/pure.md`의 `hbs_schema`: 새 파일 `utc.rs`(`UtcTime`, UTC 날짜 계산).
- `docs/interfaces/safety-gate.md` G1: `real_engine_fault_simulator_never_passes_and_names_every_opened_channel`은 이제 모듈이고 사례 일곱이다. 이름은 그대로 맞다.

## 리드에게 요청

1. 회수의 오류에 원문 표지를 붙일지(콘솔의 글도 바뀐다) 정하는 것. 탐색의 같은 글(`bench/discovery.rs`)도 표지가 없다.

REPORT UXR-T3 1332838b890be23bd6b4cf401c7408185959f3b1 gate=PASS

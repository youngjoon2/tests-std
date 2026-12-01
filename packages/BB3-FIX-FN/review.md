# BB3-FIX-FN 검토

- reviewed_commit: df284be9aada45a123d2205c4c6a0f6d4d258ebe | base: e63f52eea2dec2fee5c80bcfa70f404e3369680e | verdict: PASS
- 수정 회차 1을 포함한다(첫 회차 25b22d63 + N1). 소스·문서 변경 없음, 커밋 없음. 생성물은 `D:\hbstudio-wt\n1\target\bb3review\` 아래뿐이다.

> 주도 세션이 옮김: BB3-FN을 검토한 Fable 5.2 검토 에이전트의 별도 검토(J95), 마지막 메시지 본문이다.

차단과 주요는 없다. 원 지적 열하나는 모두 해결이고, 새 경미가 셋이다. 엔진의 끝 코드 표(J73·J75·J76)에서 바뀐 줄은 없다.

## 수행한 검증

- **읽은 것.** `brief.md`, `scope.txt`, `fix.md`, `report-1.md`, `report.md`, `packages/BB3/judgment.md`의 J95·J96·J100.
- **차이.** `git diff e63f52ee...df284be9`의 38파일 가운데 소스와 계약 문서는 전부 읽었다.
  - 시험: `tests/bb3_fn` 전체, `hbs_plan`·`stage_options`·`pack_commands`·`hbs_control_mcp`의 새 시험, `control/mod.rs`, `support/lease.rs`
  - 읽지 않은 것: `fx_*`의 `Lease` 사본 지우기(통계로만 확인), `hbs_testkit/tests/cases/run_bounded.rs`
- **범위.** 바뀐 파일은 모두 `scope.txt` 안이다. `Cargo.toml`, `tools/`, 정책은 그대로다.
- **엔진 끝 코드.** `Ending`의 모든 입력 길을 따라갔다.

  | 경우 | 코드 | 근거 |
  |---|---|---|
  | 쥔 것 없는 입력 끝 | 0 | `lose`가 `held`도 `awaiting`도 세우지 않는다 |
  | 답한 실행이나 열린 벤치를 쥔 상실 | 2 | `lose`가 `held`를 세운다 |
  | 답하지 않은 시작 동안의 `eof`, 폴더가 생김 | 2(접힌 4면 4) | `started()`가 `held`로 옮기고, `finished(4)`가 먼저다 |
  | 답하지 않은 시작 동안의 `eof`, 폴더 전 거부 | 0 | `rejected()`가 `awaiting`을 지운다(J96의 2) |
  | 같은 때의 심장박동 만료, 통로 고장, 출력 실패 | 2 | `expired`·`fault`가 남는다 |
  | 답이 오지 않은 채 끝남 | 2 | `code()`가 `awaiting`을 쥔 것으로 친다(안전 쪽) |
  | 마지막 답을 쓰지 못함(쥔 것 없음) | 2 | 닫는 갈래가 `finish_output`의 실패를 `OutputFailed`로 센다. 4가 먼저다 |

  - 심장박동 갈래는 그대로다. `holds`가 걸린 시작도 재는 경계에 넣는다(J75).
  - 이미 출력 고장으로 잃은 세션에서 같은 원인을 두 번 말하지 않는다.
- **돌린 시험.** n1에서 `tools\cargo.ps1`로 돌렸다. gate는 돌리지 않았다.
  - `hbs_cli --lib ending_tests`: 4 통과
  - `hbs_cli --test hbs_cli -- control:: bb3_fn::`를 두 번 돌렸다.
    - 첫 번째: 20 통과
    - 두 번째: `control::an_unread_control_pipe_cannot_block_the_run_safety_worker`만 실패했다(받는 큐가 넘쳐 `protocol_fault`)
  - 그 시험만 다섯 번 돌렸다. 모두 통과했다.

## 수용 기준 대조

| 기준 | 결과 |
|---|---|
| 1. 항목마다 고침과 그것을 잡는 시험 | 충족. 13·14는 문서 |
| 2. 엔진 종료 코드 표에서 바뀐 줄 없음 | 충족(위 표) |
| 3. 핵심 gate PASS | 보고의 출력으로만 확인. 첫 gate의 실패 둘은 부하 시험이고, 내 실행에서도 하나가 한 번 떨어졌다 |
| `fix.md` N1 | 해결 |

## 결함

**원 지적의 상태: 모두 해결, 이견 없음**

| 지적 | 상태 | 근거 |
|---|---|---|
| F1 `대응 없음` 오분류 | 해결 | `values::declared`가 `reverse_map` 앞에서 선언을 본다. 시험이 넷을 손 값으로 가른다: 선언 없는 동작(대응 있음·없음), 선언 없는 인자, 선언 있으나 대응 없음, 읽기의 선언 없는 인자 |
| F2 마지막 쓰기 실패의 삼킴 | 해결 | 실제 `hbs.exe engine` 시험이 두 차례 모두에서 2와 원인 한 번을 본다 |
| F6 `hbs help extra` | 해결 | 세 언어 선택과 두 낱말 |
| F7 export의 절대 경로 | 해결 | 준 철자의 경로로 읽는다. `parent_as_given`의 `.`·`..`·이름 하나·뿌리를 확인했다 |
| F8 `pack list <없는 폴더>` | 해결 | 프로젝트를 찾기 전에 `폴더 없음`으로 거부한다 |
| F9 16진 앞의 ` · ` | 해결 | `said.rs`, 단위·실제 엔진 시험, `hbs_rpc.md`, `hbs_assist`(N1) |
| F10 조작 서버의 `Debug` 꼴 | 해결 | 사람 글과 사용법 줄, 1(J100) |
| F13 닿지 않던 진단 갈래 | 해결 | 단위 시험만 있다. 프로세스로는 그 사건을 홀로 만들 수 없다는 까닭을 받아들인다 |
| F15 낱말 없는 차원 | 해결 | 두 언어 손 값 시험 |
| F16 시험의 질 | 해결(이 꾸러미 몫) | `hbs_engine_client`의 사본은 J100이 열어 두었다 |
| `unencodable` 중복 | 해결 | 하나만 남았다 |

**새 지적**

N1 [경미] `docs/interfaces/hbs_cli.md` 22.5의 새 줄 「쥔 것 없이 읽기 고장으로 끝난 제어 입력」. 계약 글이 코드보다 넓다.
- 그 줄의 말: 읽는 스레드가 멈춘 끝이 `protocol_fault`라 2이고, 「입력의 끝(`EndReason::Fault`)으로만 올 때도 같은 줄」이다.
- 코드: `control_loss`는 `Event::Ended(_)`를 모두 `eof`로 친다.
- 실패 방식: 그 고장이 `Ended(Fault)`로만 오고 쥔 것이 없으면, 줄은 같지만 끝 코드는 0이다. 「같은 줄」이 stderr 줄만인지 코드까지인지 글로는 갈리지 않는다.
- 그 분류는 이 차이 앞부터 있었다.

N2 [경미] `crates/hbs_cli/src/engine_control.rs`의 출력 실패 줄. 한 줄이어야 할 진단 안에 LF가 든다.
- 실패 방식: 쓰지 못한 프레임을 발췌로 싣는다. 그래서 `)`가 다음 줄에 선다.
- 보고와 22.5 표가 이 사실을 적었고, 열린 줄로 두었다. 앞의 `Event::Fault(Write)` 길도 같다.

N3 [경미] `control::an_unread_control_pipe_cannot_block_the_run_safety_worker`가 부하에서 판정이 바뀐다. 이 차이가 들인 것은 아니다.
- 실패 방식: 다른 시험과 함께 돌린 두 번 가운데 한 번, `output_failed` 대신 `protocol_fault`로 끝났다. 혼자 돌린 다섯 번은 모두 통과했다.
- 병합 뒤 전체 gate에서 다시 떨어질 수 있다.

## 계약의 문제

- **`Lease`의 첫 박동.** 모은 `Lease::new`는 첫 박동이 곧바로다. 옛 `control/mod.rs` 사본은 0.5 s 뒤였다.
  - 간격과 엔진의 3 s 기한은 그대로다.
  - 박동은 대화록 대조 밖이라 기준 바이트도 그대로다.
- **`pack list <파일>`.** 동작이 바뀌었다. 계약 22.6에 적혔고, 설명서 몫은 BB3-FIX-DOC다.
  - 앞: 제품 줄을 쓰고 2로 끝났다.
  - 지금: `폴더 없음`으로 아무것도 쓰지 않고 2로 끝난다.

## 확인하지 못한 것

- gate와 전체 시험.
- `fx_*` 여섯 파일의 `Lease` 바꿔 끼우기, `hbs_testkit`의 새 시험.
- J96의 2 시험에서 입력 끝의 `Signal::Lost`가 적재 거부보다 먼저 닿을 때의 답. 두 번의 실행에서는 통과했다.
- 고치기 전의 실패. base에서 다시 돌려 보지 않았다.
- 실장비, 열린 벤치의 끝(J75), 실제 에이전트가 띄운 조작 서버.

REVIEW BB3-FIX-FN df284be9aada45a123d2205c4c6a0f6d4d258ebe verdict=PASS

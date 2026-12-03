# LOAD-8 보고
- rev: 24 | package: LOAD-8 | status: done
- branch: pkg/LOAD-8 | commit: cc3304ac160c9259804eb33458689630cf3ed260 | gate: PASS

## 변경 요약
- **원인 1(모든 실제 엔진 시험, 시험이 실시간을 가정함).** J184 실패의 기록에는 첫 멈춤 줄에 `control_lost`가 `reason=heartbeat_expired`로 남아 있다. 기록은 main의 `target\testkit\fx-brk-debug-61812-0`에 남아 있다.
  - 시험들은 실행 사건마다 `advance_clock`으로 심장박동을 밀었다. 그래서 사건과 사건 사이에 시험이 일하는 동안(그리기, 목록에서 지우기, 배경 작업)에는 시험 시계가 멈춰 박동이 가지 않았다.
  - 부하로 그 틈이 3 s를 넘으면 엔진이 실행을 끝냈다. 실행이 사라진 묶음 파일의 줄은 그 파일 자체의 분석으로 풀리고 결과가 `Unavailable`이다. 이 마지막 부분은 코드를 읽고 추론한 것이고 따로 확인하지 않았다.
  - `fx_live`, `fx_replay/run`, `aic_f/facts`의 실행하는 둘, `fx_start`(그리고 같은 `launch`를 쓰는 `suite_g`), `fx_ask2`도 같은 방식이었다.
  - 고침: 세션이 열리기 전에 `keep_lease`와 `pulse`를 부르고, 사건마다 부르던 `advance_clock` 박동을 없앴다.
    - `fx_brk/debug.rs`에는 `launch_held`를 새로 두었다.
    - `aic_f/facts.rs`에서는 박동이 함께 하던 `settle`이 필요한 세 자리에 `settle`만 남겼다.
- **원인 2(`fx_ask2`, 제품의 경합, `hbs_runs`).** 부하에서 옛 코드와 새 코드가 같은 때 똑같이 사례 한도 90 s에 걸려 멈췄다. 두 기록 모두 넷째 물음에 들어간 뒤 답이 없다.
  - `Runs::apply`가 물음 한계의 타이머를 spawn한 작업 **안에서** 만들었다. 그래서 한계를 받은 때가 아니라 작업이 처음 돈 때부터 쟀다.
  - 시험이 시계를 한계 1 ms 앞으로 한 번에 옮기는데, 이 옮김이 그 작업의 첫 차례보다 먼저 오면 타이머가 1분 뒤로 밀리고 `timeout`이 가지 않았다.
  - 고침: 타이머를 받은 그 차례에 만들어 spawn 안으로 옮긴다(`crates/hbs_runs/src/control.rs`). 이제 공개한 `deadline`에 끝난다. 계약(기한에 `timeout`)은 그대로다.
- **혼자 도는 사례.** 실행을 멈춰 쥔 동안 시험이 일하는 여섯은 `supervise_alone`으로 감독한다. LOAD-3이 넷에 한 것과 같은 방식이다.
  - 대상: `fx_brk` 실제 엔진 시험, `fx_live`, `fx_replay::run`, `fx_ask2` 물음 시험, `aic_f::facts`의 둘.
  - `fx_start`, `suite_g`, 재생 상대 시험은 나란히 돈다.
- **`Lease::keep`의 확인.** 세션이 이미 `Starting`, `Ready`, `Ending`이면 panic한다. 「세션 전에 잡는다」를 강제하기 위해서다.
- **문서.** `docs/interfaces/hbstudio.md`에 「꾸러미 LOAD-8」 절을 새로 쓰고, LOAD-3 「남은 것」에 「뒤에 바뀜」을 달았다. `docs/interfaces/hbs_runs.md`의 FX-ASK2 절(한계, 시험)에 「한계의 타이머가 서는 때」를 더했다.

## 수용 기준별 근거
- **부하 조건(J122).** 실행기와 그 자식 프로세스는 모두 Idle이다. burner 8개, 한 번 9분 이하. 스크립트는 `target\load8\load.ps1`이고 커밋하지 않았다.
  - r1, 가벼운 부하(옛 코드 하나): 16회 실패 0. 재현하지 못했다.
  - r2, 짝 실행(옛 코드 둘 + 새 코드 둘. 새 코드는 임대만 있고 혼자 돌기와 hbs_runs 고침 없음):
    - 옛 코드 12회에서 실패 14: `fx_brk` 6, `fx_live` 3, `aic_f` 2, `fx_replay` 2, `fx_ask2` 1(멈춤).
    - 새 코드 12회에서 실패 2: `fx_live` 1(`heartbeat_expired`), `fx_ask2` 1(멈춤, 옛 코드와 같은 때). 이 둘을 보고 혼자 돌기와 hbs_runs 고침을 더했다.
  - r3, 최종 짝 실행:
    - 옛 코드 19회에서 실패 14: `fx_brk` 9, `aic_f` 3, `fx_ask2` 1, `fx_live` 1.
    - 새 코드 6회에서 실패 0. 혼자 돌기 때문에 회당 시간이 길어 횟수가 적다.
- **기제 재현(커밋하지 않음).** 첫 멈춤 뒤 시험 스레드가 50 ms 배경 작업을 하나씩 90번(약 5 s) park 없이 돌리게 했다.
  - 옛 시험은 `heartbeat_expired`로 떨어졌다.
  - 새 시험은 두 번 다 통과했다.
  - 같은 작업 90개를 한꺼번에 쌓으면 새 시험도 떨어졌다. 아래 「남은 것」 참고.
- **변이.**
  - `control.rs`를 옛 타이머 자리로 되돌리면 `runs::person::the_model_answers_each_asking_and_times_out_at_the_limit`이 `no timeout at the limit: Some((4, None))`로 떨어진다.
  - `keep_lease`를 빼면(옛 시험) 위 기제 재현이 떨어진다.
- **새·바뀐 시험이 잡는 변이.**
  - `hbs_runs` `tests/runs/person.rs`: 모델이 물음을 받은 바로 그 차례에, 어떤 작업도 돌기 전에 pump가 시계를 한계 1 ms 앞으로 옮긴다. 1 ms 뒤에 `timeout`이 가야 한다. 잡는 변이: 타이머가 받은 때가 아니라 작업이 처음 돈 때부터 재는 것.
  - `Lease::keep`의 확인. 잡는 변이: 세션이 시작된 뒤에 임대를 잡는 것.
- **핵심 gate PASS.** `hbstudio` 441개가 123 s에 통과했다.

## 설계 결정과 이유
- LOAD-3의 시험 표면(`keep_lease`, `pulse`, `supervise_alone`)을 그대로 썼다. 시험 스레드 밖에서 박동을 보내는 길은 계약 33d 변경이라 하지 않았다.
- `fx_ask2`의 손 시계 옮김(`clock.advance`)은 그대로 두었다. 박동이 실시간이 되어 시계를 옮겨도 박동이 몰리지 않는다. 주석을 고쳤다.
- **혼자 돌기의 비용.** 부하 없이 hbstudio 전체를 같은 조건으로 재면 옛 93 s, 새 117~119 s다. 둘 다 복사한 exe를 직접 돌린 것이라 배치 때문에 7개가 실패한 상태의 비교다. 혼자 돌기를 빼려면 `supervise_alone`을 `supervise`로 한 줄씩 바꾸면 된다. 그러면 r2와 같은 수준이 된다.

## gate 출력
```
test result: ok. 441 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 123.03s
...
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 계약 표면은 바뀌지 않았다. 제품이 바뀐 것은 `hbs_runs`의 타이머가 서는 때 하나뿐이다.
- **남은 것.**
  - 시험 스레드가 약 2.5 s 넘게 전경을 돌리지 못하면 임대가 끝난다. 제품과 같은 경계다.
  - gpui 시험 실행기는 배경 작업도 시험 스레드에서 돌리고 돌 수 있는 작업 가운데 하나를 무작위로 고른다. 그래서 오래 걸리는 배경 작업이 많이 쌓이면 박동이 늦는다. 제품에서는 배경 작업이 다른 스레드에서 돈다.
- **확인하지 않은 것.** 같은 위험이 있을 수 있는 다른 실제 엔진 실행 시험(`fx_newprj`, `stage6::author` 등)은 목록 밖이라 보지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. `fx_brk`, `fx_live`, `fx_replay::run`, `fx_ask2`, `aic_f::facts`의 둘을 혼자 돌게 한 것을 받을지 정해 달라. 비용은 hbstudio 단계에 약 25 s다.
2. 제품 고침(`hbs_runs`의 사람 물음 타이머)을 받아 달라.
3. 목록 밖의 실제 엔진 실행 시험을 같은 방식으로 옮길 후속을 정해 달라.

REPORT LOAD-8 cc3304ac160c9259804eb33458689630cf3ed260 gate=PASS

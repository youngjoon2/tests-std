# KEY-G1 보고
- rev: 23 | package: KEY-G1 | status: done
- branch: pkg/KEY-G1 | commit: dab96238cd1a45ba465fce2bd7c6bf7b459b2420 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- **hbs_ui.** `replace_key_bindings`는 원자적이다.
  - 보호하는 것: 조합 중의 앱 키와 chord 접두부(passing은 뺀다), 편집 키, 편집기 표.
  - 편집기 동작 선언은 65개다.
  - `ToggleComment`(ctrl-k ctrl-c)를 더했다.
- **hbs_workspace::Keymap.** `keymap.toml`을 백그라운드에서 읽어 해독하고 유효 표를 짓는다. 쓰지는 않는다.
- **hbs_shell.**
  - 셸 동작 13개를 잇고, 명령은 `RunCommand { id }`로 보낸다.
  - `KeyTable`의 `shown_keys`는 한 번만 계산한다(C4).
  - `Command::key`와 옛 설치 함수는 지웠다.
  - 대기 칸 `Slot::Keys`를 더했다.
- **조립 `assembly_keys.rs`.**
  - 정책 표는 107줄이다. 키 명령 셋을 더했다.
  - `apply_registration`의 차례:
    1. 한 차례로 바꾼다.
    2. `locked_key_check`로 모든 묶음을 본다. 키트의 `NoAction`도 든다.
    3. 실패하면 앞의 표를 다시 등록한다.
    4. 그것도 실패하면 `KeysLost`를 내고 `quit`한다.
  - 처음 적용이 실패하면 `StartError::Keymap`이다. 거절된 표는 알림으로만 보인다.
- **기본 chord.** `ctrl-k ctrl-s`는 지금은 설정 창을 연다(편집기는 KEY-G2). `ctrl-k ctrl-o`는 키 파일 열기, `ctrl-k ctrl-c`는 주석 전환이다.
- **벤치 다시 실행 확인.** 시작 바로 앞에서 창 `hbstudio.run.bench-rerun`을 연다. [시작]을 누르면 세션, 무장, DUT를 다시 확인한 뒤 `start_with`를 한 번 부른다. 시뮬레이션은 곧바로 돈다.
- **편집기 키(KEY-G3 전까지).** 카탈로그에 고정으로 넣었다. 편집기 동작에 사용자 키를 묶으면 적용이 거절된다.

## 수용 기준별 근거
- **계약 시험.** `key_g1/apply.rs`, `hbs_shell` `key_c`, `hbs_ui`, `hbs_workspace` `keymap`.
- **잠긴 키 네 경우.** `key_g1/locked.rs`가 (가)~(라)를 fixture 16개와 접두부 파일로 돈다.
- **바이트부터의 시험.** 4000 사례. ``syntax``와 ``literal``도 든다.
- **hbs_keymap 보강.** 속성 시험 둘.
- **손 사본.** `key_g1/catalog.rs`(12.2, 12.3, 명령과 정책의 짝).
- **적합성.** 키 이름이 gpui와 같다.
- **다시 실행 확인.**
  - 앱 수준 `key_g1/rerun.rs`. 가로채기를 끄는 변이로 실패하는 것을 확인했다.
  - 패널 수준 시험 둘.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 남은 것
- Help의 [키 편집기 열기]는 모달의 두 번째 단추다.
- `stored`·`changed_on_disk`는 KEY-G2의 몫이다.
- 대기 칸과 툴팁의 실물은 소유자가 확인해야 한다.

## 안전 검토가 볼 곳
- `assembly_keys.rs`: `register`, `apply_registration`, `locked_key_check`, `start_keys`, `apply_registration_over`, `keys_refused`, `confirm_bench_rerun`, `bench_rerun_answered`
- `hbs_ui/src/input_keymap.rs` `replace_key_bindings`
- `hbs_view_run/src/launch.rs`: `rerun`, `advance`의 가로채기, `start_now`, `answer_bench_rerun`
- `hbs_view_bench/src/run_confirm.rs` `BenchRunOrigin`
- 시험: `hbstudio/tests/key_g1/{locked,apply,rerun}.rs`, `hbs_view_run/tests/run/key_g1.rs`

REPORT KEY-G1 dab96238cd1a45ba465fce2bd7c6bf7b459b2420 gate=PASS
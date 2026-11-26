# FX-SAFE3 보고 (수정 회차 1)
- rev: 16 | package: FX-SAFE3 | status: blocked
- branch: pkg/FX-SAFE3 | commit: e96dcd7509b40d000fd27afbab7c993046e7bba1 | gate: FAIL

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **F1 요청(범위 밖).** 고치지 않았다. 이 회차에는 아무 파일도 고치지 않았고 새 커밋이 없다. 작업 트리는 깨끗하다.
  - 팔레트의 이유를 바꾸려면 `crates/hbstudio/src/assembly_register.rs`를 고쳐야 한다. 이 파일은 새 범위 파일에도 없다.
  - 그 파일이 하는 일:
    - 팔레트의 [벤치: 안전 상태로] 줄의 가용성을 짓는다(`wave2_availability`).
    - 705행에서 `action.unavailable(bench)`를 부른다.
    - 그 답을 635행의 닫힘 `|phrase: hbs_ui::UiPhrase|`로 받는다. 그 닫힘은 `OneLine::bilingual(phrase.english, phrase.korean)`을 만든다.
  - 그래서 `hbs_view_bench`만 고칠 수는 없다.
    - 한 판단의 이유 `통전 기록부를 읽지 못함: <글>`에는 바뀌는 `<글>`이 든다.
    - `UiPhrase`는 `&'static str` 둘이라 그 글을 실을 수 없다.
    - 그래서 `BenchAction::unavailable`의 반환 꼴을 바꿔야 하는데, 바꾸면 범위 밖의 `assembly_register.rs`가 빌드되지 않는다.
  - 반환 꼴을 두고 벤치 패널과 벤치 쪽만 다른 함수로 옮기는 길도 있다. 그러나 그러면 같은 판단이 두 벌이 된다. 팔레트는 여전히 `연결 안 됨`이어서 F1의 기대(다섯 곳)도 채우지 못한다. 그래서 하지 않았다.
  - 공통 규칙 3절의 「범위 밖의 변경이 꼭 필요하면 그 지적은 고치지 않는다」를 따랐다.

## 수용 기준별 근거

없음(이 회차에 고친 것이 없다). 회차 0의 근거와 시험은 커밋 e96dcd75에 그대로 있고, 그 커밋의 핵심 gate는 PASS였다.

## 설계 결정과 이유

범위가 넓어지면 이렇게 할 생각이다. 리드가 판단하도록 적는다.

- **`hbs_view_bench`**(범위 안)
  - `BenchAction::unavailable`이 소유한 두 언어 글을 낸다. 예: `text(lang) -> &str`이 있는 작은 타입이나 `LocalizedText`.
  - MakeSafe 갈래는 `BenchSnapshot::make_safe_unavailable()`이다. 다른 갈래는 지금 글 그대로 옮긴다.
  - 패널(`lib.rs`의 `safe_label`과 꺼진 단추의 이유)과 벤치 쪽(`editor.rs`)을 거기에 맞춘다.
  - `MakeSafe`의 `enabled`(`can_request_safety`)는 그대로다. 켜짐 판정은 이미 두 창과 같다.
- **`hbs_shell`**(범위 안)
  - `OneLine`의 영어 몫이 `Option<&'static str>`이다(`command.rs` 85행). 소유한 영어 글을 받는 생성자를 더하기만 한다. 예: `OneLine::bilingual_owned(english, korean)`. 지금의 `bilingual`과 `pair`는 그대로 둔다.
- **`hbstudio/src/assembly_register.rs`**(범위 밖, 요청)
  - 팔레트의 벤치 줄이 새 반환 꼴로 그 `OneLine`을 짓는다.
- **시험**
  - `tests/fx_safe/`(범위 안)에 새 하위 모듈을 둔다.
  - 연결 없이 읽지 못한 기록부에서 다섯 곳이 같은 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`을 말하는지 본다: 상태 표시줄, 설정 창, Ctrl+Shift+F12 알림, 벤치 패널 단추, 팔레트 줄.
  - `hbs_view_bench`의 패널 시험에도 같은 경우를 더한다.
  - `tests/fx_wiz/reasons.rs`(범위 밖)는 `action.unavailable(bench).map(|reason| reason.text(UiLanguage::Korean) …)`만 쓴다. 새 타입에 같은 `text`가 있으면 고치지 않아도 빌드된다.

## gate 출력

없음(이 회차에는 고친 것이 없어 돌리지 않았다). 지금 커밋 e96dcd75는 회차 0의 핵심 gate에서 `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`였다.

## 계약과 다른 점, 남은 것

- F1이 그대로 남았다. 연결이 없고 기록부를 읽지 못했을 때, 벤치 패널과 팔레트는 `쓸 수 없음(연결 안 됨)`이고, 상태 표시줄·설정 창·Ctrl+Shift+F12는 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`이다.
- `hbstudio.md` 새 항목의 「벤치 패널」 줄도 F1과 함께 고칠 것이라 그대로 두었다.
- 절차: 이 회차에는 어떤 파일도 고치지 않았고, cargo도 돌리지 않았다. 하위 에이전트는 띄우지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **범위를 더해 주기 바란다:** `path crates/hbstudio/src/assembly_register.rs`.
   - 까닭은 위 「변경 요약」과 같다. 팔레트의 [벤치: 안전 상태로] 줄의 이유를 짓는 곳이 이 파일 하나다(`wave2_availability`, 635·705행). 반환 꼴이 바뀐 `BenchAction::unavailable`을 받아야 한다.
   - 다른 범위 밖 파일은 필요 없다고 본다. `tests/fx_wiz/reasons.rs`는 새 타입에 `text(lang)`을 두면 그대로 빌드된다. 다만 그 시험의 행 표에 읽지 못한 기록부의 경우를 더하려면 그 파일도 필요하다. 지금은 `tests/fx_safe/`에 새 시험을 두려 한다.
2. 범위가 넓어지면 위 「설계 결정과 이유」대로 F1을 고치고 핵심 gate를 다시 통과시키겠다.

REPORT FX-SAFE3 e96dcd7509b40d000fd27afbab7c993046e7bba1 gate=FAIL

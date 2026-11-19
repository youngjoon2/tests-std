# S1-T1 도구: fixture 경로 규칙, 전송 필드 키 훑기, 서수 비교
- package: S1-T1 | 단계: 1 | 물결: 계약과 병행 | 차선: N

## 문제

1. **fixture가 제품 경로에 섞일 수 있다.** 1단계 크레이트는 손으로 만든 fixture를 cargo 기능 `fixtures` 뒤의 `src\fixtures\`에 둔다(계약 계획 `D:\hbstudio-wt\coord\packages\S1-C\plan.md` C-2, 결정 OD-24). gate의 cargo 단계는 모두 `--all-features`로 돈다. 그래서 gate가 만든 `hbs.exe`와 `hbs-sim.exe`에는 fixture 코드가 링크되고, 제품 코드가 fixture를 불러도(계획기가 거부할 계획을 실행 가능한 것으로 만드는 fixture도 있다) 기계가 잡지 못한다. 지금은 검토만 본다.
2. **전송 필드 훑기가 흔한 이름을 다루지 못한다.** 지금 규칙은 `tools\policy\wire-fields.txt`의 이름과 같은 Rust 문자열 리터럴, 또는 그 이름을 따옴표 친 키로 담은 리터럴을 `crates\hbs_wire\` 밖에서 거부한다. 묶음 A의 필드 이름에는 `id`, `type`, `value`, `in`, `step` 같은 흔한 낱말이 있어서, 목록에 넣으면 다른 뜻의 정당한 리터럴이 걸린다. 그래서 목록에는 구별되는 이름 16개만 들어가고(결정 OD-10) 나머지 이름은 훑기 밖이다. 설계 11장의 규칙 5("전송 필드 이름은 `hbs_wire`에만 있다")가 그 이름들에는 지켜지지 않는다.
3. **경로 판정의 문자열 비교가 문화권을 따른다.** `tools\gate.ps1`의 경로 판정에 문화권을 따르는 `StartsWith`·`EndsWith`가 남아 있다(예: `legacy/` 판정, `.rs` 판정, `crates/hbs_wire/` 판정). 이 PC(ko-KR)에서 `('leg' + [char]0x00AD + 'acy/x.md').StartsWith('legacy/')`는 True다. 이름에 무시되는 문자를 넣은 경로가 `legacy\`로 판정되어 훑기에서 빠진다.
4. **문서의 틀린 문장 셋.**
   - `tools\README.md` 정책 결정 5는 순수 크레이트에서 `std`, `core`, `alloc`을 이름으로 쓸 수 없다고 적는다. `alloc`은 거부되지 않는다(같은 문서의 Forbidden APIs 절이 그렇게 적는다).
   - `tools\README.md` Scans 절은 BOM 없는 UTF-16이 "NUL 바이트를 담으므로 이진"이라고 적는다. NUL이 없는 UTF-16 글도 있다(한글 세 글자의 UTF-16 LE `5C D5 6D AD B4 C5`). 그 파일은 `not valid UTF-8`로 이름이 찍히며 실패한다.
   - `tools\lib\tokens.ps1`의 머리 주석은 "자리를 쥔 동안 그 프로세스가 job 안에 있다"고 적는다. 실제로는 처음 자리를 잡은 뒤로 계속 job 안에 있다(README의 Build tokens 절이 적은 대로).

## 목표

- 제품 코드가 fixture를 부르면 gate가 실패한다. fixture 없이도 실행 파일이 빌드된다는 것을 전체 gate가 확인한다.
- 묶음 A의 필드 이름 전부를 훑기 대상에 넣을 수 있다. 흔한 낱말이 다른 뜻으로 쓰인 리터럴은 걸리지 않는다.
- 경로 판정이 문자 그대로(서수) 비교한다.
- 위 문서 셋이 실제 동작을 말한다.

## 필독

- `tools\README.md` 전체. 특히 "Forbidden APIs", "Scans", "Gate stages", "Self-tests", "Policy decisions to confirm".
- `D:\hbstudio-wt\coord\packages\S1-C\plan.md`의 C-2(fixture 규칙), 3.9절(전송 필드 이름), 6장의 "What the gate builds", 8장의 OD-10과 OD-24. `D:\hbstudio-wt\coord\packages\S1-C\decisions.md`.
- 설계 11장의 의존 규칙 5.
- `AGENTS.md` 6절.

## 계약과 접점

- gate의 단계 이름과 순서, 마지막 줄의 형식, 종료 코드, 범위 파일의 형식을 바꾸지 않는다.
- `tools\policy\layers.json`과 `tools\policy\wire-fields.txt`는 이 꾸러미가 고치지 않는다. 계약 꾸러미 S1-C가 같은 때에 고치고 있다. `wire-fields.txt`의 뜻(목록의 이름과 같은 리터럴도 거부)은 그대로 둔다.
- 새 목록이 필요하면 `tools\policy\wire-keys.txt` 하나를 쓸 수 있다(범위 파일에 있다). 이 꾸러미는 형식과 머리 주석만 넣고 이름은 넣지 않는다. 이름은 묶음 A의 계약이 병합된 뒤 주도 세션이 채운다.
- fixture 경로 규칙은 계획 OD-24의 (b)다: `hbs_` 크레이트의 `fixtures` 경로는 `tests\` 아래와 `src\fixtures\` 안에만 나올 수 있다. fixture 모듈을 선언하는 줄(기능 뒤의 `pub mod fixtures;`)은 허용한다.
- 새 외부 도구나 모듈을 들이지 않는다.
- 동작이 달라진 곳은 `tools\README.md`의 해당 절과 "Policy decisions to confirm"을 같은 꾸러미에서 고친다.

## 범위 밖

- 부분집합 경계 표지(`NotSupportedYet`)의 단계 끝 검사(결정 OD-45). 2단계 앞의 꾸러미가 한다.
- serde로 직렬화되는 구조체의 필드 식별자를 `hbs_wire` 밖에서 찾는 일.
- 금지 API 정책의 내용, 계층 정책, clippy 목록.

## 수용 기준

1. `hbs_` 크레이트의 fixture 모듈 경로(다른 크레이트의 `<크레이트>::fixtures`, 자기 크레이트의 `crate::fixtures`와 그 별칭)가 `tests\` 아래와 `src\fixtures\` 밖의 `.rs` 파일에 나오면 gate가 실패하고 파일과 줄을 찍는다. `src` 안의 `#[cfg(test)]` 모듈도 예외가 아니다. 기능 뒤에서 fixture 모듈을 선언하는 줄은 지나간다. 사례가 `tools\test-gate.ps1`에 있다: 제품 경로에서 부른 경우(실패), 별칭으로 부른 경우(실패), `tests\`에서 부른 경우(통과), `src\fixtures\` 안에서 위쪽 크레이트의 fixture를 부른 경우(통과).
2. 전체 gate에는 작업공간의 실행 파일을 기능 없이(기본 기능으로) 빌드하는 확인이 있다. 실행 파일이 `fixtures` 기능이 켜져야만 빌드되면 전체 gate가 실패한다. 사례가 있다. 지금의 main 트리는 계속 통과한다.
3. 전송 필드 이름에는 두 갈래가 있다: (가) 리터럴 전체가 이름과 같아도 거부하는 이름(지금의 `wire-fields.txt`), (나) JSON 키 꼴로 나올 때만 거부하는 이름. (나)에 `id`, `type`, `value`를 넣은 fixture에서, `hbs_wire` 밖의 리터럴 `"id"`와 `"type"`은 지나가고, 그 이름을 따옴표 친 키로 담은 리터럴(JSON 객체를 손으로 조립한 문자열)은 실패한다. `hbs_wire` 안에서는 둘 다 지나간다. 사례가 있다.
4. 경로 판정이 서수 비교다: 이름에 U+00AD를 넣어 `legacy/`처럼 보이게 한 경로의 파일에 든 금지 낱말을 `scans`가 잡는다. `.rs`와 `crates/hbs_wire/` 판정도 같다. 사례가 있다.
5. 문제 4의 문서 셋이 실제 동작과 같다.
6. `tools\test-gate.ps1`의 마지막 줄이 `[test-gate] PASS (...)`이고 통과 건수가 지금(177)보다 줄지 않는다. 핵심 gate가 통과한다.

## 추측 금지

- (나) 목록에 넣을 실제 이름을 지어내지 않는다. 사례는 fixture 저장소 안의 목록으로 시험한다.
- 기준 2의 확인이 gpui 크레이트의 빌드를 늘리는지, 얼마나 늘리는지를 재지 않았으면 쟀다고 적지 않는다. 전체 gate는 이미 작업공간의 실행 파일을 빌드한다(`cargo build --workspace --bins --all-features`). 같은 대상을 기능 없이 한 번 더 빌드하는 값이 얼마인지는 이 꾸러미가 main 트리에서 한 번 재서 보고한다(이 가지에서 전체 gate를 한 번 돌린다. gpui 빌드가 든다).
- 기준 1의 판정에 이름 추측을 쓰지 않는다: `fixtures`라는 이름의 지역 변수나 필드는 경로가 아니다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-T1\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 핵심 gate 밖에 `tools\test-gate.ps1`의 마지막 30줄과, 이 가지에서 돌린 전체 gate의 요약부를 원문 그대로 붙인다.
- 검토 에이전트는 꾸러미 worktree에서 `tools\test-gate.ps1`과 자기 탐침을 돌려도 된다(주도 세션의 허락). 탐침 파일은 그 worktree의 `target\` 아래에만 만든다.

# S3-N8 3단계 물결 1: `hbs_script` `kind.rs` `message()`의 `unreachable!` 갈래
- package: S3-N8 | 단계: 3 | 차선: N

## 문제

`hbs_script`는 진단의 종류마다 사람이 읽는 문장 하나를 코드에 둔다(`hbs_script.md` 20절과 그 절이 인용한 계획 OD-24 (b)). `window-not-attached`만은 예외다. 그 문장은 창 바로 위 줄의 머리를 이름으로 넣으므로 따로 짓는다(`kind.rs`의 `window_not_attached`). 해석기는 이 종류를 그 길로만 만든다. 그래서 `kind.rs`의 `message()`가 종류마다 문장을 고를 때 `ScriptKind::WindowNotAttached` 갈래는 `unreachable!`이다(`crates/hbs_script/src/kind.rs` 198행).

이 꼴은 2단계 단계 전체 검토의 arch-8에서 왔다. 그 지적은 닿을 수 없는 둘째 문장이 `message()`에 남아 있다는 것이었다. 수정 회차 S2-RF-N이 둘째 문장을 지우고 그 갈래를 `unreachable!`로 바꿨다. 주도 세션은 이것을 2단계에 한해서만 받아들였다(S2-C 결정 55절의 3). 편집기의 분석이 이 함수를 지나므로, 3단계에는 이 panic을 타입으로 보장하는 길이나 panic하지 않는 길로 바꾼다(설계 16장 3.5절의 그 행). 품질 규칙 ER-5는 panic을 깨진 내부 불변식에만 허락한다.

계약은 필요 없다. 크레이트 안의 일이다(계획 OD-82, 부록 3의 OD-adapter-23, 권고 (a). 판정 1절에 따라 권고대로다). 물결 1이고 base는 main이다.

## 목표

- 시험 밖의 `hbs_script` 코드에는 `ScriptKind`의 문장을 짓다가 panic하는 길이 없다.
- `window-not-attached`의 문장은 지금처럼 하나뿐이다. 윗줄을 이름으로 넣는 설계 6.9절의 문장이다. `fixtures\s2\errors\boot.messages`가 고정한 줄은 바이트 그대로 나온다.
- `hbs_script`의 공개 표면과 그 밖의 모든 진단(종류, 층, 심각도, 범위, 차례, 문장)은 바뀌지 않는다.
- 두 길 가운데 무엇을 골랐는지와 그 이유가 보고서에 있다.

## 필독

- `D:\hbstudio-wt\coord\packages\S3-C\plan.md`: 7.4절의 S3-N8 행, 9절 표의 17행, 10절의 OD-82.
- `D:\hbstudio-wt\coord\packages\S3-C\part-adapter.md`: 1.7절의 셋째 항목(`hbs_script` `kind.rs` `message()`의 `unreachable!`), 4절의 S3-N8, 5절 표의 그 행, 7절의 OD-adapter-23.
- `D:\hbstudio-wt\coord\packages\S3-C\decisions.md`: 1절, 3절의 걸음 1.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md`: 55절의 3(arch-8을 받아들인 범위와 3단계로 넘긴 것).
- `D:\hbstudio-wt\coord\packages\S2-R\review.md`의 arch-8(기대: 한 종류에는 기준 문장 하나뿐이고, 닿을 수 없는 둘째 문장이 없다). `D:\hbstudio-wt\coord\packages\S2-RF-N\report.md`의 arch-8 소절과 그 시험 행.
- `docs\interfaces\hbs_script.md`: 2절(공개 표면, `ScriptKind`), 7절, 16절, 20절(종류 표와 `window-not-attached` 문장의 꼴), 27.4절.
- 설계 6.9절(흔한 실수와 메시지). 설계 16장 3.5절의 `hbs_script` `unreachable!` 행.
- `docs\architecture\quality-rules.md`: ER-5, TS-1, TS-5. `AGENTS.md` 10절(쓰지 않는 코드), 12절.
- `fixtures\s2\errors\boot.messages`.

## 계약과 접점

- **계약 22**(`hbs_script.md` 2절, 16절, 20절)가 정하는 것: `ScriptKind`의 갈래 스물아홉과 그 차례, `as_str()`의 이름, 층, 심각도. `ScriptKind`는 `#[non_exhaustive]`가 아니다. 공개 표면을 바꾸는 것은 계약 변경이고 이 꾸러미의 일이 아니다.
- **문장.** `message`는 계약이 아니다. 다만 설계 6.9절의 줄은 계약 25의 `boot.messages`가 글자 그대로 고정한다. `window-not-attached` 문장의 꼴은 20절 둘째 문단이 정한다. 윗줄의 머리를 넣는데, 동작은 `ROLE.VERB`, 벤더 동작은 `ROLE.VENDOR.VERB`, `call`은 `call 이름`, `start`는 `start ROLE.STREAM`이다.
- **크레이트 안의 함수.** `message()`, `diagnostic`, `window_not_attached`는 공개 표면이 아니다(부록 3 1.7절. 추론으로 적혀 있으니 worktree에서 확인한다). 그래서 바꿔도 공개 표면은 그대로다.
- **지금의 시험 가운데 이 일이 닿는 것.**
  - `kind.rs`의 단위 시험 `window_not_attached_has_no_sentence_without_the_line_above`는 `should_panic`으로 panic에 기댄다. 이 시험이 잡던 변이가 있다: 윗줄을 이름으로 넣지 않는 둘째 문장이 `message()`에 되살아나는 것이다(S2-RF-N 보고의 arch-8 행). 이 꾸러미 뒤에도 그 변이를 잡는 시험이 있어야 한다.
  - 다음 시험은 기대를 바꾸지 않고 통과한다.
    - 같은 파일의 표 시험 `every_kind_has_the_layer_and_severity_of_the_table_of_section_20`
    - `crates/hbs_script/tests/rules`의 `a_window_not_attached_names_the_line_above_it`
    - `tests/kind`
    - `tests/s2_diag`
    - `tests/properties`(임의의 글을 읽는 속성 시험)
    - 하류 `hbs_plan`의 `tests/checks` `the_corpus_findings_say_the_words_of_boot_messages`
- **순수 크레이트**(AGENTS 5절): IO, 시계, 스레드를 쓰지 않는다. 매니페스트, `src\fixtures\`, `fixtures\`, 계약 문서는 고치지 않는다. 승인된 의존성 변경은 없다.
- **장비 없음**(ADR 0030): 이 꾸러미의 시험은 프로세스, 포트, 네트워크를 열지 않는다. 루프백 TCP도 쓰지 않는다. 이 꾸러미는 계획 11절 L-4의 루프백 목록에 없다.

## 범위 밖

- 다른 종류의 문장. 진단의 종류, 범위, 차례, 빠른 수정(`hbs_script.md` 24절), 표준 표기 같은 그 밖의 `hbs_script` 동작.
- 다른 크레이트의 `unreachable!`과 panic 길(예: `hbs_files.md` 6절의 `digest`).
- `ScriptKind`와 공개 표면의 변경. 계약 문서와 `fixtures\`의 변경.
- 설계 16장 3.5절 표의 이 행을 닫는 글. 주도 세션과 문서 꾸러미의 일이다.

## 수용 기준

1. 시험 밖의 `hbs_script` 코드에서는 어떤 입력과 어떤 길로도 `ScriptKind`의 문장을 짓다가 panic하지 않는다(S2-C 결정 55절의 3, ER-5). 그 갈래를 타입으로 막았다면 그것을 보이는 시험이 있다. panic하지 않는 길이라면 그 갈래를 직접 부르는 시험이 있다. 그 시험은 `should_panic`이 아니고 핵심 gate에서 돈다.
2. `window-not-attached`의 문장은 어느 길로 지어도 윗줄의 머리를 이름으로 넣는 20절의 그 하나다. 윗줄을 이름으로 넣지 않는 둘째 문장은 나오지 않는다(S2-R arch-8의 기대). 그런 둘째 문장을 되살리면 실패하는 시험이 있다.
3. `fixtures\s2\errors\boot.messages`의 `window-not-attached` 줄(`boot.hbt:16:3`)이 바이트 그대로 나온다. 그것을 고정한 `hbs_plan`의 시험이 기대를 바꾸지 않고 통과한다. 윗줄이 동작, 벤더 동작, `call`, `start`일 때의 문장을 보는 `hbs_script`의 기존 시험도 기대를 바꾸지 않고 통과한다.
4. `hbs_script`의 공개 표면(`hbs_script.md` 2절, 16절)이 바뀌지 않는다. `ScriptKind`의 갈래, 차례, 이름, 층, 심각도(20절)도 그대로다. 모든 진단의 종류, 범위, 차례, 문장도 그대로다. `crates/hbs_script/tests/` 아래의 기존 시험(임의의 글을 읽는 속성 시험 포함)과 하류 `hbs_plan`의 시험이 기대를 바꾸지 않고 통과한다.
5. 새 시험이나 바꾼 시험마다 그것이 잡는 변이 하나의 이름이 보고서에 있다. 핵심 gate가 통과한다.

## 추측 금지

- 그 갈래에서 panic하지 않으려면 `window-not-attached`에 윗줄 없이 쓸 문장이나 대신 내놓을 값이 필요해 보일 수 있다. 계약과 설계는 그런 것을 정하지 않았다. arch-8의 기대가 "둘째 문장 없음"이다. 지어내지 않고 멈추고 보고한다.
- `ScriptKind`나 다른 공개 표면을 바꾸지 않고는 막을 수 없어 보이면 고치지 않고 보고한다. 그것은 계약 22의 변경이다.
- 범위 밖에서 같은 꼴의 panic 길을 만나면 고치지 않고 보고서에 적기만 한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-N8\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 별도 검토는 없다(계획 7.4절, ADR 0026). 주도 세션이 인수 점검을 한다.
- 핵심 gate 밖에 더 돌릴 검사는 없다.

## 주도 세션의 결정 (띄우기 전, 앞의 글보다 앞선다)

`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 6절. 이 꾸러미에 닿는 것:

1. **차례.** S3-C0(`g1`)과 S3-CB(N)와 S3-N8(N)이 곁에 돈다. S3-CS(`g2`)는 S3-C0과 S3-CB가 병합된 뒤에 시작한다(I8의 `[image]` 선언 키를 S3-CS가 읽는다). 걸음 2의 S3-C1 b·d, S3-C2a, S3-C2f, S3-C1b의 base에는 S3-CS가 있다(같은 `hbs_cli`·`hbs_simhost`·`hbs_record`·`hbs_wire`·`hbs_engine` 파일의 다른 자리를 고친다).

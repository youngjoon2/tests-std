# AIC-DOC 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-DOC | status: done
- branch: pkg/AIC-DOC | commit: 843282b7717fd81529b408411d5c4d287d5fecb9 | gate: PASS

## 변경 요약

글만 고쳤다. 동작, 계약의 뜻, 기준 바이트는 바꾸지 않았다. 고친 파일은 범위의 여섯이다.

- **`docs/manual/README.md`**
  - 새 장 「AI에게 앱 조작 시키기」(AI 도우미 묶음, 「AI와 대화하기」와 「변경 검토」 사이)를 두었다. 절은 열두 개다: 무엇을 시킬 수 있나, 사람만 하는 것, 조작 카드, 늘 허용 목록과 거두기, 설정 11, AI가 시작하는 실행, AI가 시작하는 벤치 실행, 새 프로젝트를 시킬 때, 사람이 수락했거나 쓴 내용으로만, 기록에 남는 시작한 쪽, 턴과 차례, AI 조작을 쓸 수 없을 때.
  - 다른 장을 맞췄다.
    - 앞부분: 판 줄(main `45b9cc5`, 2026-11-28), 「이 설명서에 대해」, 목차, 사진의 설명.
    - 「위에 뜨는 층과 확인 창」: 벤치 실행 확인을 더했다.
    - 「AI 도우미 준비」: 하는 일과 하지 않는 일을 다섯으로 적었다. 앞 판의 "장비에 닿지 않습니다"는 지금 동작과 맞지 않아 "무장과 확인은 사람이 합니다"로 고쳤다. `hbs_control_mcp.exe`가 없을 때의 글도 적었다.
    - 「AI와 대화하기」: 머리 아래 줄, 카드의 자리, 복사, 「AI 조작의 답을 보내지 못함」 행, 턴 멈추기와 대화 닫기가 카드에 하는 일.
    - 「변경 검토」: 새 절 「AI가 제안한 새 파일」. 장 머리의 "저장은 일어나지 않습니다"에 새 파일의 예외를 더했다.
    - 「새 프로젝트」: 에이전트가 마법사를 연 경우.
    - 「옛 CSV를 가져와 새 테스트 만들기」: AI의 가져오기는 제안이다.
    - 「실행하기」 > 「패널 둘러보기」: 시작한 쪽 행.
    - 「결과 보기」: 이력의 보조 글, 문맥 줄, AI의 내보내기.
    - 「벤치 연결 확인과 무장」: AI의 연결과 AI 벤치 실행.
    - 「설정 창」: 설정 11의 항목, 토글, 잘못된 값.
    - 「단축키」: 조작 카드의 키, 벤치 실행 확인의 키.
    - 「상태 낱말」: 새 절 「AI 조작」, 라벨의 아이콘.
    - 「문제 해결」: 새 항목 둘.
    - 「용어 풀이」: AI 조작, 늘 허용, 벤치 실행 확인, 조작 카드를 더하고 에이전트, 가져오기를 고쳤다.
    - 「번역하지 않는 글」.
    - 화면 글 대조표: 환영 탭, 실행과 디버그, 결과, 벤치 연결 확인과 무장, 대화, 검토, 설정 창의 묶음에 짝을 더했다. 새 묶음 「AI 조작」을 두었다.
    - 「지금 판의 한계」: 넷을 더했다.
- **`docs/spec/ux.md`**
  - 3절
    - 「AI 조작(축)」의 근거 칸에서 영어를 코드에 맞췄다: `The target already exists {path}` → `Target already exists {path}`.
    - 「시작 · AI 에이전트」의 쓰는 곳: 이력 행에는 글로만 붙는다.
    - 새 단락 「AI 조작의 이유 글」을 두었다. 표가 아니라 목록이다.
    - 라벨의 아이콘 「설정 창」 행에 설정 11의 줄 둘을 더했다.
  - 8.1절
    - 「AI 조작 카드」 행: 기록 끝에 카드의 차례로 놓인다(R4). 결과는 상태 줄이고 사실의 줄은 없다(R5).
    - 「벤치 실행 확인」 행: 줄의 글, [시작]이 꺼지는 때.
    - 「새 프로젝트 마법사」 행: `입력 오류 · <이유>`.
    - 새 행 「새 파일의 제안」.
- **`docs/interfaces/hbs_view_results.md`**
  - 「행」: 이력 행에는 글로만 붙는다. 이력 행의 아이콘은 기록의 상태 하나다.
  - 「내보내기 판단의 나눔」: 이유는 `고른 기록 없음`과 `기록을 내보내는 중`이다. `기록 미완`은 이유가 아니다.
- **`docs/interfaces/hbs_runs.md`**: `StartedByRecord`를 다시 내보낸다는 한 줄을 더했다. AIC-F는 적지 않았다.
- **`docs/interfaces/hbs_view_review.md`**: "문서 꾸러미가 옮긴다"를 옮긴 자리로 바꿨다(ux 8.1, ux 3절, 설명서).
- **`docs/interfaces/hbs_control_mcp.md`**
  - 3.2절 `export_record`의 쓸 수 없는 이유 예: `기록 미완` → `기록을 내보내는 중`. 판정 AIC-R의 R1과 같은 결함이다.
  - 7절 「크기」의 "문서 꾸러미가 옮긴다"를 옮긴 자리로 바꿨다.
  - 상태 줄에 이 꾸러미를 한 문장으로 더했다.

## 수용 기준별 근거

### 1. 목표 1의 항목마다 설명서의 자리

| 목표 1의 항목 | 설명서의 자리 |
|---|---|
| 시킬 수 있는 것: 조회, 바꿈, 실행, 벤치, 안전 쪽(계약 59 3절, 사용자 말로) | 「AI에게 앱 조작 시키기」 > 「무엇을 시킬 수 있나」(등급 표, 동작 서른다섯의 제목·English·하는 일·이름 표). 「AI 도우미 준비」 > 「하는 일과 하지 않는 일」 |
| 사람만 하는 것(3.6절) | 같은 장 > 「사람만 하는 것」(3.6절의 행과 3.7절) |
| 조작 카드: 상태와 승인의 낱말 | 같은 장 > 「조작 카드」(줄 표, 상태 낱말 표, 승인 낱말 표). 「상태 낱말」 > 「AI 조작」, 「라벨의 아이콘」 |
| [허용]·[이 대화에서 늘 허용]·[거부], 키 | 「조작 카드」 > 「허용과 거부」. 「단축키」 > 「대화와 검토」 |
| 늘 허용 목록과 [거두기] | 같은 장 > 「늘 허용 목록과 거두기」. 「AI와 대화하기」 > 「대화 화면과 단추」(머리 아래 줄) |
| 설정 11: 켜면 바뀌는 것과 그대로인 것 | 같은 장 > 「설정 11: AI 조작을 승인 없이 진행」(주의 상자 포함). 「설정 창」 > 「값 바꾸기」·「항목」·「잘못된 값과 알림」 |
| AI 벤치 실행마다 사람의 확인(무장 대화상자, 벤치 실행 확인) | 같은 장 > 「AI가 시작하는 벤치 실행」(차례, 창의 줄 표, 단추, 주의 상자). 「벤치 연결 확인과 무장」 > 「벤치 연결 확인」과 「무장」의 끝 단락. 「위에 뜨는 층과 확인 창」 |
| 사람이 수락했거나 쓴 내용으로만(대화 폴더 경로 거부, 가져오기는 새 파일 제안, 폴더 열기는 최근 폴더만, 덮지 않는 내보내기) | 같은 장 > 「사람이 수락했거나 쓴 내용으로만」(받지 않는 것의 표, 주의 상자), 「AI가 시작하는 실행」(저장된 파일로만, 그 동작의 대상으로만). 「변경 검토」 > 「AI가 제안한 새 파일」. 「실행 기록 내보내기」의 AI 내보내기 항목. 「옛 CSV를 가져와 새 테스트 만들기」 |
| 기록과 결과 보기의 `시작 · AI 에이전트 · …` 행 | 같은 장 > 「기록에 남는 시작한 쪽」. 「패널 둘러보기」의 시작한 쪽 행. 「결과 보기」 > 「실행 이력」·「기록의 문맥 줄」 |
| 쓸 수 없을 때의 글과 사용자가 할 일 | 같은 장 > 「AI 조작을 쓸 수 없을 때」(통로 이유와 할 일의 표, 카드의 쓸 수 없음 표와 수행하지 못함 표, 대화 알림), 「턴과 차례」. 「문제 해결」의 새 항목 둘. 「에이전트 경로 적기」(`hbs_control_mcp.exe`) |
| 실제 에이전트로 확인하지 않은 것(판단 3) | 장 머리의 주의 상자, 설정 11의 권한 요청 항목, 「사람이 수락했거나…」의 주의 상자, 「지금 판의 한계」 > 「AI 조작과 실제 에이전트」. 모두 "아직 확인하지 않았습니다"로 적었다. 재생 시험의 통과를 실제 에이전트의 동작처럼 쓴 곳은 없다 |

### 2. 목표 2의 맞춤마다 고친 자리

| 맞춤 | 고친 자리 |
|---|---|
| ux 8.1 「AI 조작 카드」(R4 자리, R5 결과는 상태 줄) | `docs/spec/ux.md` 8.1절의 「AI 조작 카드」 행 |
| ux의 변경 검토 글(새 파일 행, 출처 줄, 수락 거부의 두 언어, 조작 거부 `테스트 파일이 아님`, `이미 제안된 새 파일`) | `ux.md` 8.1절의 새 행 「새 파일의 제안」. 3절 「AI 조작의 이유 글」의 「쓰기와 변환」과 「대화 알림」. `hbs_view_review.md`의 「AI 조작: 새 파일의 제안」 끝 항목 |
| `hbs_view_results.md` 「내보내기 판단의 나눔」(이유 둘, `기록 미완`은 이유가 아님) | 같은 문서의 그 항목. 같은 결함이 있던 `hbs_control_mcp.md` 3.2절 `export_record`의 이유 칸도 고쳤다 |
| 이력 행은 글로만 붙임(아이콘은 기록의 상태 하나) | `hbs_view_results.md`의 「행」 항목. `ux.md` 3절 「시작 · AI 에이전트」 행의 쓰는 곳 |
| `hbs_runs.md`: `StartedByRecord` 다시 내보내기 | `hbs_runs.md` 「AI 조작: 시작한 쪽」의 「구현」 아래 첫 항목. AIC-F는 이 줄을 적지 않았다 |
| 조작의 이유 낱말을 ux로(AIC-P 보고 셋의 「새 낱말」, AIC-A의 「계약과 다른 점」 1) | `ux.md` 3절의 새 단락 「AI 조작의 이유 글」(목록, 표의 행은 더하지 않음, 새 `StatusWord` 필요 없음). 「AI 조작(축)」 근거 칸의 영어 맞춤. 계약 59 7절의 자리 글 |
| 코드의 글이 바뀌어 설명서의 다른 장과 어긋난 곳 | 대조표 「실행과 디버그」: `File not in the project` → `No such file in the project`(`hbs_view_run`이 이제 `StatusWord::NoSuchFileInTheProject`를 씀, AIC-V의 R7). 「AI 도우미 준비」의 "장비에 닿지 않습니다"와 용어 풀이 「에이전트」의 "연결하거나 무장하거나 실행하지 못합니다"를 지금 동작에 맞췄다. 「변경 검토」 머리의 새 파일 예외. 벤치 패널과 팩 관리자의 보이는 글은 이 판에서 바뀌지 않았다(아래 표본) |

### 3. 설명서의 화면 글과 코드의 글

- 범위 밖 코드를 읽어 영어와 한국어의 짝을 뽑았다. 읽은 곳은 아래 표의 코드 칸이다. `assembly_operate*.rs`에서만 짝 51개가 나왔다.
- 설명서에 더한 표의 두 칸 행 135줄을 스크립트로 쪼갰다. 값 자리 `{…}`를 뺀 고정 글을 제품 소스(`crates/*/src`, 시험 모듈 밖)에서 찾았다.
- 찾지 못한 조각은 모두 코드가 `format!`으로 이어 붙이는 글이었다. 그 넷은 손으로 확인했다(표의 맨 아래 넷).

| 설명서의 글(한국어 / English) | 코드 |
|---|---|
| 「AI 조작 · 쓸 수 없음({이유})」 / AI operations · Unavailable ({reason}) | `StatusWord::AiOperationsUnavailable`, `hbs_view_conversation/src/operations.rs`의 `with_reason`·`head_lines` |
| 「조작 서버 없음 {경로}」 / No operation server {path}, 「통로를 만들지 못함: {시스템의 글}」 / Could not make the channel: {system text} | `hbs_assist/src/peer.rs`의 `no_server`, `could_not_make` |
| 「통로 인증 실패」 / Channel authentication failed, 「통로 규약 오류 {이름}」 / Channel protocol error {name} | `operations.rs`의 `end_text` |
| 「조작 {n} · {제목}」 / Operation {n} · {title}, 「등급 · {등급}」 / Grade · {grade}, 조회·바꿈·실행·벤치·안전 쪽 / Look·Change·Run·Bench·Safe side | `operations.rs`의 `card_lines`, `grade_text` |
| 카드 제목 서른다섯(예: 「실행: 시뮬레이션 실행 시작」 / Run: Start simulation run, 「시뮬레이션 벤치에서 예제 열기」 / Open the example on the simulation bench) | `operations.rs`의 `TITLES` |
| [허용] / Allow, [이 대화에서 늘 허용] / Always allow in this conversation, [거부] / Refuse, [거두기] / Revoke | `hbs_view_conversation/src/lib.rs` |
| 「생략된 조작 카드 · {n}」 / Omitted operation cards · {n}, `거부됨`의 이유 다섯 | `operations.rs`의 `dropped_text`, `refusal_text` |
| 「조작 카드 {n} 없음」, 「조작 카드 {n}는 이 답을 기다리지 않음」, 「이 대화에서 늘 허용하지 않은 동작: {동작}」 | `hbstudio/src/assembly_assist.rs`의 `operate_refusal` |
| 「AI 조작의 답을 보내지 못함」, 「카드 {n} · {시스템의 글}」 | `hbs_assist/src/operate/cards.rs`의 `Delivery::NotAnswered` |
| 「AI 조작을 승인 없이 진행」 / Proceed with AI operations without approval, 설명 글, 「꺼짐으로 다룸」 / Treated as off, 「승인 없이 진행」 / Proceeded without approval | `hbs_view_settings/src/items.rs`(`APPROVAL_NOTE`, `APPROVAL_ENGLISH_NOTE`), `text.rs`, `prepare.rs` |
| 「AI가 시작하는 벤치 실행」 / Bench run an AI operation starts, 창의 줄 다섯, [시작] / Start | `hbs_view_bench/src/run_confirm.rs`의 `BENCH_RUN_TITLE`, `rows_in`, `render` |
| 「입력 오류 · {이유}」 / Input error · {reason} | `hbs_view_dut/src/new_project.rs`의 `fill_names` |
| 「새 파일 {경로}」 / New file {path}, 「AI 조작 카드 {n} · 가져오기 {원본 경로}」 | `hbs_view_review/src/lib.rs`의 `new_file_text`, `new_file_source_text` |
| 「파일이 이미 있음」, 「파일이 이미 있음 {경로}」 / File already exists {path}, 「경로를 확인하지 못함」 | `hbstudio/src/assembly_assist_review.rs`의 `exists_message`, `exists_refusal`, `assess_new` |
| 「쓸 수 없음(검사할 수 없음)」 / Unavailable (analysis unavailable) | `hbs_assist/src/review_state.rs` |
| 조작의 이유(「원격 경로를 받지 않음 {경로}」, 「대상이 이미 있음 {경로}」 / Target already exists {path}, 「연결 검토 취소」, 「배선 변경」, 「벤치를 닫지 않음」, 「결과가 줄 한도를 넘음 ({n}바이트)」, 「사실을 쓰지 못함: {글}」, 「명령 없음」 같은 것) | `hbstudio/src/assembly_operate.rs`, `_act.rs`, `_run.rs`, `_paths.rs`, `_look.rs`, `_check.rs` |
| 「벤치 연결 중. 파일: 새 문서는 먼저 묻습니다」 / bench connected; File: New document asks first | `hbstudio/src/assembly_commands.rs`의 `new_test_reason` |
| 「고른 기록 없음」 / No record selected, 「기록을 내보내는 중」 / Exporting a record | `hbs_view_results/src/view/actions.rs`의 `NO_RECORD`, `EXPORTING`, `export_reason` |
| 「프로젝트에 없는 파일」 / No such file in the project(대조표 고침) | `StatusWord::NoSuchFileInTheProject`, `hbs_view_run/src/settings.rs`의 `scopes` |
| 이어 붙인 글: 「시작 · AI 에이전트 · {이름} · {승인}」, 「시작 · 이 버전이 모르는 값 {원문}」 | `hbs_view_results/src/words.rs`의 `started_by`, `hbstudio/src/assembly_operate.rs`의 `started_by_row` |
| 이어 붙인 글: 「AI 조작 · 늘 허용(이 대화) · {제목}」 | `operations.rs`의 `head_lines` |
| 이어 붙인 글: 「통로가 닫힘: {시스템의 글}」 | `operations.rs`의 `end_text` |
| 이어 붙인 글: 「☑ AI 조작을 승인 없이 진행」, 「☐ …」 | `hbs_view_settings/src/text.rs`의 `toggle_text_in` |

- 벤치 패널(`hbs_view_bench/src/rows.rs`)과 팩 관리자(`hbs_view_packs`)는 BB-DOC 병합(`b4858535`) 뒤 보이는 글이 바뀌지 않았다. 바뀐 것은 공개 표면과 `observed_rows`뿐이다.

### 4. 핵심 gate PASS

아래 출력.

## 설계 결정과 이유

- **새 장으로 두었다.** 등급, 카드, 설정 11, 벤치의 확인, 경로 규칙, 기록, 쓸 수 없을 때를 다 담으면 「AI와 대화하기」의 한 절로는 길다. 같은 「AI 도우미」 묶음에 장을 하나 두었다. 다른 장은 짧게 적고 그 절로 잇는다.
- **이유 낱말은 ux 3절에 표가 아닌 목록으로 두었다.**
  - 지시대로 근거 칸처럼 나열하는 글이다.
  - `규칙 [요구]`와 `**라벨의 아이콘**` 사이에는 표가 없다. `hbs_schema`의 시험 `no_table_of_words_stands_outside_the_two_compared_tables`가 그것을 본다.
  - 새 `StatusWord`가 필요한 낱말은 없었다. 이 글들은 메시지다.
- **에이전트에게만 가는 모름 글도 적었다**(`머리를 읽지 못함`, `기다림을 재지 않음`, `이름 알 수 없음`). AIC-P 회차 2의 목록에 들어 있다. 카드에는 보이지 않는다고 함께 적었다. `이 판에서 지을 수 없는 사실: {멤버}`는 AIC-F 뒤 트리에 없어서 그렇게만 적었다.
- **확인하지 않은 것은 설명서의 기존 표기 "아직 확인하지 않았습니다"로 적었다.** 계약 59 12절의 항목만 들었다.
- **대조표는 장 차례를 따랐다.** 벤치 실행 확인 창의 글은 그 창을 처음 말하는 「벤치 연결 확인과 무장」 묶음에 두었다. 카드, 머리 아래 줄, 이유는 새 묶음 「AI 조작」에 두었다. 시작한 쪽 행은 처음 나오는 「실행과 디버그」 묶음에 두었다.
- **`hbs_control_mcp.md` 3.2절을 고친 것.** 판정 AIC-R의 R1이 `hbs_view_results.md`에서 고치라고 한 것과 같은 결함이다. 범위 안의 문서이고, 코드의 판단(`export_reason`)에 글을 맞춘 것이라 계약의 뜻은 바뀌지 않는다.

## gate 출력

```
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2171 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 446 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **계약 59 4.1절과 ADR 0045 판단 4의 "결과" 글.** 계약 59 4.1절은 "카드에는 … 상태, 승인, 결과가 있다"이고 그대로 두었다. ADR 0045 판단 4의 "카드에는 동작, 인자, 결과 … 가 보인다"는 보호 경로라 고치지 않았다. 결과가 상태 줄이라는 것은 `ux.md` 8.1과 `hbs_view_conversation.md`가 적는다. 그래도 결과의 줄이 따로 있다고 읽힐 수 있다.
- **소유자 확인 필요.** 설명서의 글은 코드에서 읽었다. 실제 창에서 카드, 머리 아래 줄, 벤치 실행 확인 창이 그렇게 보이는지는 보지 않았다(화면을 읽는 도구는 쓰지 않는다). 사진도 없고, 「사진에 대해」에 그렇게 적었다.
- **설명서에 쓰지 않은 것.** 사실의 꼴(JSON 멤버)과 통로의 규약(파이프 이름, 표, 오류 코드)은 사용자가 할 일이 없어 쓰지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 조율 폴더에 `report.md`를 쓰지 못했다(도구가 보고 파일 쓰기를 막음). 이 본문을 그 자리에 옮겨 달라.

REPORT AIC-DOC 843282b7717fd81529b408411d5c4d287d5fecb9 gate=PASS

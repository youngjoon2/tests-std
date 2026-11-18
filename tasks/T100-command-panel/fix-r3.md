# T100 r3 수정 전달
- task: T100-command-panel | round: 3 | based_on: review-r2.md
- rebase: 필요 없음. r2 커밋(`a7e43b57ee55ddff69249b1615473fef3ea7aca8`)은 main 67b7a6c 위에서도 충돌 없이 시험 병합된다(`review-r2.md`). 브랜치 위에 이어서 커밋한다.

- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 가벼운
- 지시서: `brief-v2.md`(gate도 이 파일로 돌린다)

리뷰는 reviewer-hbstudio-3. 리뷰 깊이는 매니저가 정한다. 리뷰어의 제안은 "가벼운"이다: 한 패키지 안의 고침과 시험이고 공개 표면이 바뀌지 않는다. 고친 결함마다 변이를 하나 한다.

## 반드시 고칠 결함

`review-r2.md`에서 그대로 옮긴다.

> F1 [주요] `crates/hbs_view_command/src/presentation.rs`의 `physical_lines`와 `crates/hbs_view_command/src/lib.rs`의 `make_list`(본문 행을 `TruncatedLabel`로 그림).
>    어긴 요구: 수용 기준 7("본문이 받은 글자 그대로 물리 줄마다 보인다(CRLF·한글 포함)"), 결정 4("물리 줄마다 고정 높이 한 행이고, 긴 줄은 잘림과 툴팁이다"), `AGENTS.md` 2절 5.
>    실패 방식: 본문의 마지막이 아닌 모든 줄이 말줄임표가 붙은 잘린 줄로 그려진다.
>    - 원인: 행 글자에 그 줄의 줄끝(`\r\n`, `\n`, `\r`)이 들어 있다. 키트의 `TruncatedLabel`은 줄바꿈이 든 글자를 "첫 줄과 말줄임표"로 그린다. 키트 접점 문서 `docs\interfaces\hbs_ui.md` 155줄이 그렇게 정하고, `crates/hbs_ui/src/label_text.rs`의 `request_layout`과 `prepaint`가 그렇게 한다.
>    - 예: 견본의 받은 카드 본문 `"가짜 첫 줄\r\n둘째 줄\n끝\r"`은 `가짜 첫 줄…`, `둘째 줄…`, `끝…`으로 그려진다. 1만 줄 본문은 모든 줄이 `…`로 끝난다. 빈 줄(`\n`)은 `…` 하나로 그려진다.
>    - 사용자는 짧은 줄과 실제로 잘린 긴 줄을 구분할 수 없다. 화면이 없는 글자가 더 있다고 알린다.
>    - 시험은 준비한 문자열만 본다: 연결한 바이트와 줄 수다. 그린 글자를 보는 단정이 없어 이 결과를 잡지 못한다.
>    - 확인 방법: 코드와 키트 계약으로 확인했다. 이 패키지의 시험에서는 키트의 그리기 기록(`PAINTED_LABELS`, 키트 안의 `cfg(test)`)을 읽을 수 없다. 그래서 그린 글자를 이 리뷰에서 직접 관찰하지는 않았다.
>    - 기대: 줄 나누기가 넣은 표시만큼은 잘림으로 보이지 않는다. 너비를 넘는 줄만 잘림과 툴팁이다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 후속 후보 둘(이유 문구의 Debug 꼴, 지식 없음 상태 줄의 시험 빈틈)도 이번 회차에 함께 고친다(매니저 결정). 같은 패키지이고 작다. Debug 꼴은 사용자에게 보이는 글자라 T079와 같은 꼴로 사람이 읽는 문구로 바꾸고, 시험 빈틈은 그 줄이 깨지면 실패하는 시험으로 메운다.
- 리뷰 깊이: 가벼운(리뷰어의 제안대로. 고친 결함마다 변이 하나).

## 후속 후보(이번에 고치지 않는다)

- F2 [경미] `presentation.rs` 126·143·327·411·424줄: Params 미확정 이유, 명령 칸 미확정 이유, 카드 실패의 종류, UTF-8이 아닌 발췌의 바이트 목록이 Rust Debug 꼴로 보인다(T065 F3, T079와 같은 종류).
- F3 [경미] `tests.rs`의 `empty_catalog_and_unavailable_failed_supply_stay_distinct`: 빈 지식의 공급 상태 줄이 지식 없음의 문구로 바뀌어도 시험이 통과한다(변이 T8). 행을 고르지 않은 동안에는 그 줄만 두 상태를 구분한다.

## 범위

- 위 결함 하나만 고친다. 그 밖의 변경은 하지 않는다.
- 수정 가능 경로와 보호 경로는 `brief-v2.md` 그대로다. 키트(`hbs_ui`)는 바꾸지 않는다. 필요해 보이면 멈추고 보고한다.
- 고친 동작이 깨지면 실패하는 시험을 둔다. 줄끝이 CRLF·LF·CR인 본문 줄, 빈 줄, 너비를 넘는 긴 줄을 함께 다룬다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T100-command-panel\report-r3.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md`
- 보고서에 고친 것과 그것을 지키는 시험 이름을 적는다.
- 창의 마지막 줄: `REPORT T100 r3 <커밋> gate=PASS|FAIL`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.

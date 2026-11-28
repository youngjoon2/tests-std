# AIC-DOC2 AI 조작 후속의 설명서와 문서 맞춤 (글만, N)

## 문제

AI 조작의 후속 꾸러미 셋이 병합되었다: AIC-TGL(키트의 토글, 설정 11과 무장 대화상자의 표시 둘, 설정 창의 설정 11 줄), AIC-STALE(새 파일 제안 행의 낡음과 다시 분석, 본 분석으로만 수락), AIC-CLI(`hbs export`가 stderr에 시작한 쪽을 알림). 세 꾸러미는 사용자 설명서 `docs/manual/README.md`를 고치지 않았고(지시가 막음), AIC-STALE의 화면 글은 `docs/spec/ux.md`에 없다. AIC-TGL이 새 파일 `crates/hbs_ui/src/toggle.rs`의 출처 줄을 `crates/hbs_ui/NOTICE.md`에 넣지 못했다(범위 밖).

## 목표

1. 설명서를 세 꾸러미의 화면 글과 동작에 맞춘다. 옮길 글과 자리는 각 보고의 「리드에게 요청」 1이다:
   - `D:\hbstudio-wt\coord\packages\AIC-TGL\report.md`(무장 대화상자의 장비별 승인과 워치독 예외, 설정 11 토글과 그 줄, 대조표의 행)
   - `D:\hbstudio-wt\coord\packages\AIC-STALE\report.md`(변경 검토의 「AI가 제안한 새 파일」: 낡음, 다시 분석, 수락이 꺼진 이유, 본 분석으로만 수락의 알림)
   - `D:\hbstudio-wt\coord\packages\AIC-CLI\report.md`(「hbs export」의 시작한 쪽 줄, 「기록에 남는 시작한 쪽」)
   보고가 든 행 번호는 그 보고를 쓸 때의 것이다. 자리는 글로 찾는다.
2. `docs/spec/ux.md` 8.1절의 「새 파일의 제안」에 AIC-STALE의 낡음과 본 분석으로 수락을 적고, 3절의 「AI 조작의 이유 글」에 새 이유 글(`분석이 낡음` / `Stale analysis`)을 더한다. 낱말 표에 새 행을 더하지 않는다(더해야 하면 멈추고 보고한다).
3. `crates/hbs_ui/NOTICE.md`의 GPUI 표에서 `src/button.rs` 행에 `src/toggle.rs`를 더한다(AIC-TGL 보고 「리드에게 요청」 2).
4. 설명서의 판 줄을 이 꾸러미의 기준 main으로 고친다.

## 판단 (주도 세션)

1. 글만 고친다. 동작, 계약의 뜻, 기준 바이트를 바꾸지 않는다.
2. 설명서의 화면 글은 코드의 글과 같아야 한다. 보고의 글을 그대로 믿지 말고 코드를 읽어 맞추고, 대조한 표본을 보고에 적는다. 두 언어의 짝을 설명서의 화면 글 대조표에 더하거나 고친다.
3. 소유자가 눈으로 보지 않은 모양(스위치의 크기와 색, 낡은 행의 모양)은 설명서에 지어 쓰지 않는다. 코드가 정한 것(손잡이의 자리와 채움, 아이콘 이름)만 쓴다.
4. private 값을 쓰지 않는다. 예시는 `D:\example` 같은 가짜 경로다.

## 필독

- `AGENTS.md`(Rev 18)
- 위 세 보고
- `docs/manual/README.md`의 「AI에게 앱 조작 시키기」, 변경 검토, 설정, 벤치와 무장, `hbs export`, 화면 글 대조표, 판 줄
- `docs/spec/ux.md` 3절, 8.1절, 11절
- 바뀐 코드의 글: `crates/hbs_view_settings`, `crates/hbs_view_bench/src/approval.rs`, `crates/hbs_view_review/src/lib.rs`, `crates/hbstudio/src/assembly_assist_review.rs`, `crates/hbs_cli/src/export.rs`

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 목표 1의 항목마다 설명서의 고친 자리가 보고의 표에 있다.
2. 목표 2·3·4의 고친 자리가 보고에 있다.
3. 설명서의 화면 글이 코드의 글과 같다. 대조한 표본을 보고에 적는다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-DOC2\report.md`

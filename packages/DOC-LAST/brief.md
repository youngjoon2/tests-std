# DOC-LAST 문서 정리의 남은 끝 (글과 도구의 주석, N, 물결 3)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`를 본다. 물결 2의 두 꾸러미가 병합됐다(DOC-HAND main `65182af`, DOC-ALIGN main `7e4c32e`). 그 보고들이 남은 끝을 적었다(`D:\hbstudio-wt\coord\packages\DOC-HAND\report.md`의 "리드에게 요청", `DOC-ALIGN\report.md`의 "계약과 다른 점, 남은 것"). DOC-ALIGN이 계약과 요구를 고쳐서 지도 문서의 메모 몇 줄이 낡았고, 이어받기 안내의 상태 사진도 물결 2 전의 것이다.

## 목표 (주도 세션의 판정)

**A. DOC-ALIGN으로 낡은 지도의 글**
1. `docs/spec/functional-spec.md` 2절의 D1(ENG-1)과 D4(UI-9): 요구가 이제 코드와 같다. 그 두 항목을 "맞춤(main `7e4c32e`)"으로 적는다. 403행 근처의 설계 7장 옛 글 옮김을 지금 글(ADR 0047)대로 고친다.
2. `docs/architecture/code-map/pure.md`의 `hbs_record` 절 주의 칸(계약과 다르다는 메모)과 `docs/architecture/code-map/app.md`의 `hbs_ui` 절(설계 11장의 옛 줄을 옮긴 곳): 지금 계약과 설계에 맞춘다.
3. `docs/process/handover.md`: 기준을 main `7e4c32e`로 올리고, 2.1의 표에 물결 2(DOC-HAND, DOC-ALIGN)의 줄을 더하고 "같은 때 도는 것"의 문장을 지운다. 3절의 경미한 후속 후보 표를 DOC-ALIGN·DOC-HAND의 보고에서 새로 나온 것과 이 꾸러미가 닫는 것으로 고친다(닫으면 "닫힘(이 꾸러미)"이 아니라 병합 뒤에 주도 세션이 커밋을 적을 수 있게 "닫힘: DOC-LAST"로 적는다).

**B. DOC-ALIGN이 남긴 글(목록 밖이라 고치지 않은 것)**
4. "다음 시작"의 같은 뜻(ADR 0047의 결과가 적은 곳): `docs/design/16-stages-3-to-7.md` 3.2절 표의 「엔진과 안전」 행과 UC-3.10, `docs/interfaces/hbs_rpc.md`의 「프로세스 신원과 기록된 프로세스 끝내기 (OD-19, OD-88)」. ADR 0047대로 장비를 잠그기 전의 길로 고치고 그 기록을 링크한다. 16장은 4~7단계가 끝난 계획이므로 이력의 글은 두고 "뒤에 바뀜"이나 "바로잡음" 꼴(DOC-ALIGN의 보고 "설계 결정 1")을 쓴다.
5. `docs/design/07-engine.md` 「장비 소유와 통전 기록부」의 차례: 코드의 `before_lock`은 남은 의도를 알리고, `hbs safe --bench <파일>`을 제안하고, 그다음에 고아 어댑터를 끝낸다. 글을 그 차례로 고친다(ADR 0047의 결정 1이 덮는 같은 문장이다).
6. `docs/architecture/dependencies.md` 1장 `futures` 행: `hbs_driver_std`를 `executor`를 켠 일반 의존으로 적지만 `crates/hbs_driver_std/Cargo.toml`에 `futures`가 없다. 코드대로 고친다.
7. `docs/interfaces/hbs_view_bench.md` 14행 근처의 "조립에 따로 짓던 `bench_reason`은 없다": `hbstudio.md`의 같은 곳처럼 "뒤에 바뀜"(main `15fa57c`, AI 조작용 `Assembly::bench_reason`이 `BenchAction::unavailable`을 감쌀 뿐).
8. `docs/interfaces/hbstudio.md` 49.11.1의 "`COMMANDS_WAVE2`는 28개다": 코드는 29개다(FX-AUTH, main `0f3cc0b`). "뒤에 바뀜".
9. 뷰 계약 2절 골격에 빠진 공개 항목: `StepsFrame::rows`(`hbs_view_steps.md`), `ProblemRecord`의 `line_id`(`hbs_view_problems.md`), `SourceView::set_plan_position`과 `plan_position`(`hbs_view_source.md`), `SettingsItem`의 비공개 필드 `english_label`, `english_note`(`hbs_view_settings.md`, 비공개라 크레이트 밖에서 구조체 식으로 짓지 못한다는 사실). 코드의 시그니처 그대로.
10. `docs/spec/ux.md` 11절의 Tab 차례에 설정 창의 모르는 키 목록의 자리(코드 `TAB_UNKNOWN = 60`, 끝)를 더한다. 절 제목은 바꾸지 않는다.

**C. DOC-HAND가 남긴 것**
11. `tools/cargo.ps1`(4~6행)과 `tools/cargo.cmd`(5~6행)의 머리 주석의 예 `test -p hbs_text`, `clippy -p hbs_text --all-targets`: 기능 없이는 멈춘다. `--all-features`를 붙인다. 주석만 고친다. `.ps1`은 ASCII, `.cmd`는 ASCII와 CRLF다(AGENTS.md 6·7절).
12. 뿌리 `README.md`와 `README.ko.md`의 clippy 예(`.\tools\cargo.ps1 clippy -p hbs_text --all-targets '--' -D warnings`): `--all-features`를 붙인다. 두 파일은 같은 사실이다. 그 줄 말고는 바꾸지 않는다.
13. `docs/spec/requirements.md` ACC-7.5 상태 칸의 "남은 경미: 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어": main `a124294`가 닫았다(DOC-HAND가 코드에서 확인). 그 몫을 "닫힘(main `a124294`)"으로 적는다. 상태 값은 바꾸지 않는다.

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다. 기준은 `scope.txt`의 `base`(main `7e4c32e`)다.
2. 고치기 전에 항목마다 코드의 사실을 기준 트리에서 다시 확인한다. 다르면 고치지 않고 보고한다.
3. 절 제목을 바꾸지 않는다(다른 문서가 앵커로 링크한다). 코드와 시험은 고치지 않는다(11의 주석만 예외).
4. 목록 밖은 고치지 않는다. 더 찾은 것은 보고에 적는다.

## 필독

- `AGENTS.md`(Rev 19), 공통 판단 `DOC-SET\common.md`
- `D:\hbstudio-wt\coord\packages\DOC-HAND\report.md`, `DOC-ALIGN\report.md`
- `docs/adr/0047-containment-and-orphan-check-at-bench-binding.md`
- 목록이 가리키는 문서와 코드

## 범위

`scope.txt`의 경로다. `docs/process/handover.md`, `docs/design/07-engine.md`, `docs/design/16-stages-3-to-7.md`, `tools/cargo.ps1`, `tools/cargo.cmd`는 `protected` 줄로 이 꾸러미에 허락한다(목록의 몫만).

## 수용 기준

1. 목록 1~13마다 고친 자리와 확인한 코드의 자리를 보고의 표에 적었다. 고치지 않은 항목은 이유가 있다.
2. 절 제목이 바뀌지 않았다. 확인 방법과 결과를 보고에 적는다.
3. 고친 파일의 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 고친 글의 식별자가 기준 트리에 있다.
4. 11·12의 고친 명령을 하나(`.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings`) 실제로 돌려 통과한 출력의 끝을 보고에 붙였다.
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-LAST\report.md`

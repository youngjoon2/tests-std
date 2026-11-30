# FU3-DOC 문서 정리: BB2와 FU3 뒤의 코드에 맞춤 (구현 에이전트)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 이 꾸러미는 GUI를 띄우지 않는다. 코드는 고치지 않는다(문서 꾸러미).
- **worktree와 base.** `scope.txt`의 `base`(물결 1·2가 모두 든 main)다. worktree와 가지는 띄우는 글에 있다.
- **소유자 요청(2026-12-01).** "문서정리해주고". 코드가 바뀐 뒤 문서가 그 사실과 같아야 한다(소유자 지침 "문서들도 같이 업데이트 필요함").

## 문제와 목표

1. **D1 꾸러미 보고의 「문서에 고칠 것」을 모두 반영한다.**
   - 원천: 조율 가지의 `packages/<id>/report.md`. 그 절이 없는 꾸러미는 「계약과 다른 점, 남은 것」에서 문서 몫을 읽는다.
     - FU3-TOOL, FU3-UI, FU3-PLAN
     - FU3-ENG: 현재 판과 git 이력의 첫 회차 판 `7c326327`, 둘 다
     - FU3-KIT, FU3-LIC
     - BB2-FIX-FN, BB2-FIX-UI
   - 항목마다 지금 코드에서 사실을 다시 확인하고 고친다. 보고의 말을 그대로 옮기지 않는다(정직성 1).
   - 항목이 이미 맞거나 코드와 다르면 고치지 않고 보고에 적는다.
2. **D2 이어받기 안내(`docs/process/handover.md`)를 새 기준 커밋으로.**
   - 머리의 기준 커밋을 이 꾸러미의 base로 바꾼다.
   - 2.1절 표에 그 뒤에 끝난 일을 더한다. 근거는 판정 파일의 절이다.
     - 화면 다듬기 UIX·UIX-B와 소유자 리뷰 회차(ADR 0051~0054)
     - 설명서 사진 MAN-SHOT
     - 두 번째 블랙박스 BB2와 그 고침
     - FU3
   - 2.2절의 검증 수준은 수용 체크리스트(`docs/spec/requirements.md` 4장)의 지금 칸과 맞춘다.
   - 3.1절의 소유자 확인을 지금 것으로 맞춘다.
     - 끝난 것은 뺀다. 설명서 사진 다시 찍기는 MAN-SHOT이 했다.
     - 새로 생긴 것을 더한다. 보고들의 「소유자 확인 필요」가 그것이다. 예: FU3-UI의 펼침표 흐린 색, 비교 줄 바탕, 권한 카드 간격.
   - 3.4절의 줄마다 지금 상태(열림, 닫힘(커밋), 하지 않기로 함)와 근거를 맞춘다.
     - 이번에 닫힌 줄과 새로 열린 줄을 반영한다.
     - 판정 J73~J78이 정한 것을 따른다. 예: J75의 200 ms `bench_run` 시험, J78의 적합성 기한 시험, FU3-UI의 gpui 15 s 멈춤 한도.
   - 판정의 원천은 조율 가지의 `packages/FR/judgment.md`다.
3. **D3 지도 문서.** 기능 사양서(`docs/spec/functional-spec.md`), 실행 구조(`docs/architecture/runtime.md`), 코드 지도(`docs/architecture/code-map/`)를 BB2와 FU3 뒤의 코드에 맞춘다.
   - 새 파일, 없어진 함수, 바뀐 끝 코드, 새 사유 낱말, 앱 폴더의 `notices\`가 여기에 든다.
4. **D4 설명서(`docs/manual/README.md`).** 바뀐 화면 글과 명령줄 동작을 고친다.
   - 창 표기 J74, CSV의 `대응 없음`, 엔진 끝 코드 J73, 문제 패널 행 글, 팩 관리자의 이유 줄, 전송 글의 예, 앱 폴더의 `notices\`가 여기에 든다.
   - 사진은 바꾸지 않는다(사진의 판은 MAN-SHOT이 적었다). 사진과 글이 어긋나는 곳이 생기면 그 사실을 보고에 적는다.
5. **D5 설계 목차(`docs/design/README.md`)의 D3 행.**
   - 문장이 끊겼다(「…했다 화면 다듬기」).
   - 구현을 누가 했는지를 지금 사실로 맞춘다:
     - UIX, UIX-B, BB2-FIX: 소유자 지시의 Codex 세션
     - FU3: 주도 세션의 Opus 에이전트
   - 근거는 보드의 소유자 지시 줄과 ADR이다. D3의 결정 내용은 바꾸지 않는다.
6. **D6 그 밖의 손볼 곳.**
   - 뿌리 `README.md`, `README.ko.md`의 「Running a build」(앱 폴더의 `notices\`)
   - `docs/process/setup.md` 6절, `docs/process/workflow.md`의 `layers` 줄
   - `docs/README.md`, `docs/README.ko.md`의 목차(새 문서나 폴더가 생겼다면)
   - 계약 문서의 이력 줄: `hbs_files.md` FU-LIM, `hbs_cli.md`의 `read_profile_chain_in`, `scenario-csv.md`의 사유, `hbs_station.md`의 끝 코드
   - 의존성을 바꾸는 계약 꾸러미의 절차(판정 J79): `Cargo.lock`이 링크되는 패키지나 판을 바꾸면 `tools\third-party.ps1`을 돌리고 범위에 `path third-party/**`를 둔다. `docs/process/lead.md` 4절과 `docs/process/workflow.md`에 적는다

## 필독

- worktree의 `AGENTS.md` 전체(특히 2·10·13절).
- 위 D1의 보고들, 조율 가지의 `packages/FR/judgment.md`의 「BB2」와 「FU3」 절.
- `docs/process/handover.md` 전체, `docs/spec/requirements.md` 4장.

## 수용 기준

1. D1의 항목마다 고침 또는 이유가 보고에 있다(항목 번호와 원천 보고).
2. 이어받기 안내의 기준 커밋, 2.1절, 3.1절, 3.4절이 위 목표대로다. 3.4절의 줄마다 근거 위치(파일, 함수, 커밋)가 있다.
3. 문서 안의 코드 이름(파일, 함수, 타입, 시험 이름)이 base의 트리에 있다. 보고에 확인한 방법(예: `git grep`)을 적는다.
4. 핵심 gate PASS(`links` 단계 포함).

## 추측 금지

- 코드에 없는 동작을 문서에 쓰지 않는다. 문서와 코드가 다르고 어느 쪽이 맞는지 판정이 없으면 고치지 말고 보고한다.
- 결정 기록(`docs/adr/`)의 승인된 본문은 고치지 않는다.

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-DOC <커밋> gate=PASS|FAIL`.

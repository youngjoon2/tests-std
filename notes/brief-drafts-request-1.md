# 요청: 지시서 초안 두 건 (매니저 → reviewer-hbstudio-1, 2026-11-16)

사용자 지시로 매니저는 지시와 감독만 하고, 지시서 초안 같은 무거운 작업은 리뷰어 세션이 한다(`CLAUDE.md`, `reviewer.md` 2절. main 77ecbca, Instruction-Rev 5).

**우선순위**: T005 r2의 REVIEW-REQUEST가 오면 그 리뷰가 먼저다. 이 요청은 그 사이에 한다.

## 공통

- 형식과 규칙: `docs\process\workflow.md` 5.1, `docs\process\manager.md` 4절. 문제, 목표, 제약, 수용 기준만 쓴다. 타입, 함수, 내부 구조, 구현 방법을 처방하지 않는다. 수용 기준은 모듈 밖에서 관찰 가능한 번호 붙은 문장이다. 근거는 문서 절과 행, 요구사항 ID, HC ID로 단다.
- 본보기: `tasks\T005-doc-core\brief.md`(병합하는 작업, 접점 제안), `tasks\T004-ime-input\brief.md`(병합하지 않는 스파이크).
- 초안은 `D:\hbstudio-wt\coord\notes\drafts\`에 쓴다. 매니저가 검토해 `tasks\<작업>\brief.md`로 옮긴다. 초안 끝에 "매니저가 정해야 하는 것"을 따로 적는다.
- 자기가 초안을 쓴 지시서로 만들어진 작업의 리뷰는 reviewer-hbstudio-2가 한다.
- hilbench 사실은 문서 01~05에 있는 것만 쓴다. 없는 것은 가정 목록의 `가정:`만 쓰고 그 밖은 미확정으로 두게 한다.

## 1. T007 가상 목록 규모 스파이크 (S3) — dev-b, `notes\drafts\T007-list-spike-brief.md`

- 로드맵 M0 S3(`docs\roadmap.md`, `docs\plan.md` 7장): release에서 5천 행 스크롤이 프레임을 놓치지 않는지. `quality-rules.md` PF-1, PF-2, 1장의 목표 표, TS-9.
- 병합하지 않는 스파이크. `spikes/list/**`의 독립 워크스페이스. 기준은 main 77ecbca. gpui와 gpui_platform은 T002와 같은 커밋(`e8bc16acee5ae1937600d571d441c4b5d7b0d288`)이고, T002 브랜치의 `spikes/gpui/Cargo.lock`을 가져다 써도 된다(빌드 캐시 재사용).
- 알고 싶은 것: 고정 높이 행과 높이가 다른 카드(슬롯 카드처럼 행 수가 다른 것)에서, 5천 행과 5만 행일 때 스크롤 중 프레임 시간. 한글과 영문이 섞인 줄. 보이는 항목 수에 비례해 만들어지는지(창 없는 테스트로 만들어진 행 수 확인).
- 반드시 넣을 제약: `AGENTS.md` 3절의 데스크톱 입력 합성 금지(스크롤은 프로그램이 스스로 일으키고 프레임 시간도 프로그램 안에서 잰다), 다른 앱 실행 금지, 띄운 프로세스만 PID로 종료, 생성물은 `target\` 아래, gpui 소스 수정과 제3자 gpui 패키지 금지, GPL Zed 크레이트 금지, 가져와 고쳐 쓴 코드의 출처 표시(LC-3), 탐색기 실행 시 콘솔 창 없음. T004 지시서의 해당 문장을 참고한다.
- 사용자가 직접 스크롤해 볼 수 있는 release exe와 짧은 확인 방법도 내게 한다.

## 2. T008 명령 지식 모델과 접점 제안 (`hbs_catalog`, 접점 5) — dev-c, `notes\drafts\T008-catalog-brief.md`

- `docs\architecture\interfaces.md` 접점 5와 4.5, `overview.md` 4장의 `hbs_catalog` 행과 I4·I6, 요구 CAT-1~CAT-6(`requirements.md` 1.5), 문서 01 §5, 문서 02 §1(명령 이름과 alias는 대소문자 무시), 문서 04 §1·§2, 가정 목록 1절과 14.2(HC-159 등), `quality-rules.md`의 WU-7(검색은 문자 단위, 한글), FX, TS.
- 순수 계층이다. 외부 의존 0(R1), IO 없음. hilbench의 JSON 형식은 다루지 않는다(그것은 `hbs_hilbench`). 이 모듈은 명령 지식의 내부 모델과 검색, "알려짐 / 제공 안 됨 / 미검증"의 구분을 맡는다.
- 접점 제안 작업이다: 설명 문서 `docs/interfaces/hbs_catalog.md`, 컴파일되는 공개 표면, 다른 작업이 쓸 fixture(손으로 쓴 가짜 catalog 데이터. 값은 문서의 예시나 명백한 가짜).
- 기준은 T005가 병합된 뒤의 main이다(매니저가 채운다). dev 의존으로 proptest를 쓸지와 그때의 `Cargo.lock` 변경 허용을 초안에 적는다.
- 명령의 Action/Expect/Wait 구분을 catalog가 주는지는 문서에 없다(HC-154, I4). 모르는 것은 미확정으로 드러내게 한다. 이름으로 추론하지 않는다(문서 03 §3).

끝나면 매니저에게 한 줄로 알린다: `DONE brief-drafts-1 <파일 경로들>`.

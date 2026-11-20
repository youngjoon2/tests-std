# S2-N8 2단계 물결 2b: `hbs_files` (프로필 사슬, 팩 발견과 적재, 범위 패치, 이미지 구간, import, 앱 자리)
- package: S2-N8 | 단계: 2 | 물결: 2b | 차선: N

## 문제

계약 23과 26(그리고 그 변경 S2-C2 수정 회차, S2-C4)이 `hbs_files`의 표면, fixture, 자료 파일과 함께 병합되었다. 복호기(`hbs_bench` S2-N7, `hbs_catalog` S2-N6)는 본문이 있다. `hbs_files`의 적재 쪽은 아직 골격(`NotInThisStage`)이다. 이 꾸러미가 본문을 채운다. 작업공간 1부 b(S2-G3b), 계획(S2-N9a), 시뮬레이터 호스트와 명령줄의 적재가 이것을 기다린다.

## 목표

- 계약 23과 26이 `hbs_files`에 준 동작이 진짜 본문이다: 프로필 사슬 읽기(`read_profile_chain`), 팩 발견(`discover_packs`), 레지스트리 적재(`load_registry`), 범위 패치(`patch_*`, 규칙 (a)~(d)), 이미지 구간(`image_segments`), import 하나(`read_import`), 그리고 오류마다의 발췌.
- 크레이트의 `NotInThisStage`와, `hbs_catalog`의 `PlaceProblem::NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_files.md` 전체(특히 14~29절, 16.1절의 발췌 표, 21절의 규칙 (a)~(d), 27절과 29.5절의 S2-N8 사례 목록), `hbs_bench.md`(층과 사슬, 17절, 30절), `hbs_catalog.md`(23절, 조각의 모양), `demo-pack.md`.
- `D:\hbstudio-wt\coord\packages\S2-C\part-data.md`(부록 B): D-2.3, D-2.5의 둘째 항목, D-4.4, D-4.5의 마지막 항목, D-5.2. 부록의 `S2-D3`이 이 꾸러미다.
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N8 행. `S2-C\decisions.md` 23~30절.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(수정 회차), `S2-N6\report.md`, `S2-N7\report.md`, `S2-C4\report.md`.

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 fixture와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 표지, 이 꾸러미가 정한 읽기를 `hbs_files.md`에 적는다. `PlaceProblem::NotInThisStage`를 없애면서 `hbs_catalog.md` 머리의 그 문장과 23.1절 표면의 주석도 고친다(결정 28절의 7).
- 넘어온 것:
  - `hbs_files/tests/skeleton`을 동작의 시험으로 바꾼다(결정 23절).
  - 사슬은 층마다 `hbs_bench::decode_dut_layer`로 읽고 `resolve_profile(&layers)`로 푼다. 층의 지적은 그 층 파일의 범위이고 `resolve_profile`의 지적은 잎 파일의 범위다. 발췌는 그 범위가 속한 파일의 바이트로 짓는다(결정 27절, S2-N7 요청 7).
  - 데모 파일은 `rpm`이 든 단위 표로 읽어야 값이 나온다.
  - S2-C4가 정한 것(결정 30절): 적재 문제가 그 파일의 바이트를 지니고 `TypeFilePart::text`가 있다. 매니페스트와 타입 파일이 UTF-8이 아니면 `NotText`다(`hbs_files.md` 29.1절). 범위 패치는 21절의 규칙 (a)~(d)다. 앱 자리 `app_places`는 S2-C4의 본문이다(이 꾸러미가 고치지 않는다).
  - 팩 다이제스트, 레지스트리 내용 다이제스트, 실행 입력 다이제스트의 줄은 `fixtures\s2\digests\registry.txt`와 같다.
- 경로: 팩 폴더에서 읽는 파일은 매니페스트가 나열한 파일뿐이다(계약 23의 경로 규칙). 그 밖을 읽지 않는다. 링크를 따라가지 않는 규칙이 계약에 있으면 그대로 지킨다.
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. 한글과 빈칸이 든 경로를 쓴다(WU-4). 실제 사용자 폴더의 경로를 fixture와 단언에 넣지 않는다.
- 하류(`hbs_run_store`, `hbs_simhost`, `hbs_cli`, `hbs_catalog`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). G 차선의 `hbs_workspace`도 `hbs_files`를 읽는다: 표면을 바꾸지 않는다.

## 범위 밖

- 복호기(`hbs_bench`, `hbs_catalog`), 명령줄의 적재(S2-N16a), 작업공간(S2-G3b).

## 수용 기준

1. 부록 B D-2.5의 둘째 항목: 생성한 문서에서 범위 패치의 국소성 속성(이 부의 스키마마다); 이미지 세 꼴의 바이트 사례와 거절; `Syntax`, 사슬 오류, 적재 문제의 발췌; 한글과 빈칸이 든 scratch 폴더 위의 발견(자리 셋, 충돌, 폴더 이름 어긋남, 사용자 판 둘); 자료 파일마다 `decode(parse_toml(bytes))`의 같음.
2. `hbs_files.md` 21절의 규칙 (a)~(d)마다 바이트 사례가 있다.
3. `load_registry`가 저장소의 std 팩과 예제 프로젝트에서 계약 26의 기대(레지스트리 fixture와 `registry.txt`의 내용 다이제스트)를 내고, 데모 프로젝트에서 데모 팩을 `Project` 자리로 낸다. `read_import`의 사례가 있다. 매니페스트가 없는 제품 자리 폴더는 문제다.
4. 크레이트와 `hbs_catalog`에 `NotInThisStage`가 없다(`PlaceProblem`의 것 포함). 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 경로 규칙, 패치 규칙, 발췌의 자리를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N8\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

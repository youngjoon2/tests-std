# S2-G8 2단계 G 물결 3(처음): `hbs_workspace` 2부 (레지스트리 공급, 분석, 빠른 수정, 완성)
- package: S2-G8 | 단계: 2 | 물결: G 3(처음) | 차선: G

## 문제

작업공간 2부의 표면(계약 27 행 b, S2-CGb3)이 병합되었다: 레지스트리 공급, 분석(`Text` 층과 `Registry`·`Bench` 층의 자리), 빠른 수정, 완성. 본문은 골격이다. N 차선의 해석, 카탈로그, 벤치, 파일, 계획의 결합과 완성(S2-N4a, N4b, N6, N7, N8, N9a, N9b)이 병합되었다. 이 꾸러미가 2부의 본문을 채운다. 원문 뷰 2부(S2-G9)와 조립 2부(S2-G10)가 이것을 기다린다.

## 목표

- 계획 1.2절의 "contract 27, part 2": 옮겨 둔 std 팩과 프로젝트 팩에서의 레지스트리 공급(깨진 매니페스트는 그 팩만 끈다; 복호하지 못한 프로젝트 파일은 상태이고 핀 없는 판에 묶지 않는다; 내용 다이제스트가 바뀔 때만 새 세대; 팩 파일의 `Saved`에 다시 짓기), 리비전을 열쇠로 한 분석(문서마다 하나가 돌고 하나가 기다림; 옛 리비전의 결과를 내지 않음; 입력이 바뀌면 `Stale`; 층마다의 신선도 표), 찾은 것마다의 고침, 같은 입력에 계약 25의 표와 같은 완성(모듈 `registry`, `analysis`).

## 필독

- `docs\interfaces\hbs_workspace.md` 전체(행 b의 절과 그 사례 목록), `hbs_script.md`(진단, `quick_fix`, `Keyword`), `hbs_catalog.md`(레지스트리, 엔진 키워드의 표), `hbs_files.md`(발견과 적재, `find_project`, 프로젝트 팩 자리), `hbs_plan.md`(`complete`, 완성 표). 설계 5장, 6.9절, 6.10절.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 1.2절의 "contract 27, part 2" 행, 4.3절(레지스트리 공급과 분석), 4.5절, 10.2절의 S2-G8 행과 G-16 표. `S2-CG\decisions.md`(특히 21절 뒤의 S2-CGb3 판정).
- `D:\hbstudio-wt\coord\packages\S2-CGb3\report.md`, `S2-G3\report.md`, `S2-G3b\report.md`, `S2-N9b\report.md`.

## 계약과 접점

- 표면과 동작은 계약 문서가 정한다. 계약 문서와 fixture를 고치지 않는다. 다르게 해야 하면 멈추고 보고한다. 결정 17절(G 차선에도): 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_workspace.md`에 적는다.
- G-16(계획 10.2절의 표): 이 꾸러미의 시험은 `plan`, `inputs`, `unsaved_inputs`, `Registry`·`Bench` 층의 상태를 단언하지 않는다(S2-G11의 몫). `Text` 층, 열쇠, 일정, 완성을 단언한다.
- 1 ms를 넘는 일(적재, 해석, 결합, 완성)은 백그라운드 executor로 간다(AGENTS 11절). 유휴 폴링이 없다.
- 프로세스를 띄우지 않는다. 창 없는 시험(`TestAppContext`)으로만 시험한다(AGENTS 4절). 사용자 팩 자리를 읽지 않는다.
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. N 차선의 자료 파일(`fixtures\s2\`)은 scratch에 복사해 쓰고 고치지 않는다.
- 하류(세 뷰, `hbstudio`)가 그대로 컴파일되고 시험을 통과해야 한다.

## 범위 밖

- 3부(계획, `Registry`·`Bench` 층, 문서 곁의 파일: S2-G11), 뷰와 조립(S2-G9, S2-G10). N 차선 크레이트.

## 수용 기준

1. 계획 1.2절 "contract 27, part 2"의 사례마다 시험이 있다(`tests\registry\`, `tests\analysis\`).
2. 같은 입력에서 완성이 계약 25의 완성 표(`completion_cases()`)와 같다(OD-3: 표는 하나).
3. 크레이트의 2부 골격이 없다(3부의 것은 S2-G11의 몫으로 남는다). 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서, 계획, `ux.md`가 정하지 않은 규칙, 상한, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G8\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

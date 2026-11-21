# S2-G11 2단계 G 물결 4: `hbs_workspace` 3부 (계획, `Registry`·`Bench` 층, 문서 곁의 파일)
- package: S2-G11 | 단계: 2 | 물결: G 4 | 차선: G

## 문제

작업공간 2부(S2-G8)가 병합되었고, 계획의 결합 2부(S2-N9b)가 병합되었다. 분석의 `Registry`와 `Bench` 층은 아직 `Unavailable(NotInThisStage)`이고, 문서에서 파생한 계획과 문서 곁의 파일(닫힘의 파일, 프로필 사슬)이 없다. 이 꾸러미가 3부의 본문을 채운다.

## 목표

- 계획 1.2절의 "contract 27, part 3": 파생한 계획과 진단의 `Registry`·`Bench` 층; `duts` 줄이 부르는 프로필마다 공급되거나 층이 무엇이 없는지 말함; 문맥이 바뀌면 그 층들이 낡음이 되었다가 다시 현재가 됨; 입력이 없는 층은 `Unavailable(이유)`(모듈 `derived`).
- `LayerReason::NotInThisStage`와 크레이트의 마지막 단계 표지가 사라진다.

## 필독

- `docs\interfaces\hbs_workspace.md` 전체(3부의 절과 사례 목록), `hbs_plan.md`(입력, `build`, 진단의 데이터와 층), `hbs_files.md`(닫힘, 프로필 사슬, import). 설계 5장, 6.9절.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 1.2절의 "contract 27, part 3" 행, 4.3절의 분석, 10.2절의 S2-G11 행과 G-16 표. `S2-CG\decisions.md`(S2-CGb3, S2-G8 판정).
- `D:\hbstudio-wt\coord\packages\S2-G8\report.md`, `S2-N9b\report.md`.

## 계약과 접점

- 표면과 동작은 계약 문서가 정한다. 계약 문서와 fixture를 고치지 않는다. 다르게 해야 하면 멈추고 보고한다. 결정 17절(G 차선에도): 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_workspace.md`에 적는다.
- G-16(계획 10.2절의 표): `hbs_view_source`는 `LayerReason::NotInThisStage`를 이름으로 부르지 않는다. 이 꾸러미가 그 갈래를 없애도 원문 뷰는 고치지 않는다. 원문 뷰나 조립을 고쳐야 풀리면 멈추고 보고한다.
- 없는 입력은 `Unavailable(이유)`이고 "문제 없음"으로 보이지 않는다(AGENTS 2절의 6).
- 1 ms를 넘는 일은 백그라운드 executor로 간다(AGENTS 11절). 유휴 폴링이 없다.
- 프로세스를 띄우지 않는다. 창 없는 시험(`TestAppContext`)으로만 시험한다(AGENTS 4절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. N 차선의 자료 파일(`fixtures\s2\`)은 scratch에 복사해 쓰고 고치지 않는다.
- 하류(`hbs_view_source`, `hbstudio`)가 그대로 컴파일되고 시험을 통과해야 한다.

- 목록의 프로필(`duts` 줄이 부르는 이름)을 파일로 찾는 것은 S2-N16a가 `hbs_files`에 둔 함수를 쓴다(S2-CG 결정 27절의 6). 이 꾸러미는 S2-N16a가 병합된 뒤에 시작한다.
- **S2-G8에서 넘어온 것**(S2-CG 결정 28절의 1, 2): (1) 내용과 프로젝트 파일이 같아도 `problems()`가 달라진 짓기는 새 값을 낸다(27.30절의 6을 넓히는 계약 변경, 이 꾸러미가 `hbs_workspace.md`와 본문에 쓴다). (2) 완성이 입력 세대마다 쥐는 import 표를 레지스트리 층의 닫힘이 나눠 쓸지는 이 꾸러미가 정해 문서에 적는다.
- **S2-CGc2에서 넘어온 것**(S2-CG 결정 29절의 2): 빠진 `uses` 줄을 한 걸음에 함께 넣는 완성(계약 25의 `a_role_without_uses`, 프로필 `EcuA`)을 작업공간 수준의 사례로 시험한다.
## 범위 밖

- 뷰와 조립, N 차선 크레이트. 고칠 것이 보이면 보고서에 요청한다.

## 수용 기준

1. 계획 1.2절 "contract 27, part 3"의 사례마다 시험이 있다(`tests\derived\`).
2. 크레이트에 단계 표지가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서, 계획, `ux.md`가 정하지 않은 규칙, 이유의 낱말, 보이는 글을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G11\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

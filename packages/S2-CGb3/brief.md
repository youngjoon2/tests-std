# S2-CGb3 2단계 계약(G 차선): 계약 27 행 b (`hbs_workspace` 2부의 표면: 레지스트리 공급, 분석, 빠른 수정, 완성)
- package: S2-CGb3 | 단계: 2 | 물결: 계약(G) | 차선: G

## 문제

작업공간 서비스 1부와 1부 b가 병합되었다(S2-G3, S2-G3b). G 물결 3(분석과 완성: S2-G8, 원문 뷰 2부 S2-G9, 조립 2부 S2-G10)은 행 b의 표면에 기댄다: 레지스트리 공급, 분석(`Text` 층과 `Registry`·`Bench` 층), 빠른 수정, 완성. 행 b는 N 차선 3부(계약 25)와 2부(계약 23, 24, 26)에 기댄다. 이 꾸러미가 그 계약 행이다. 병합되어야 S2-G8과 행 c2(S2-CGc2)가 시작한다.

## 목표

- 계획 4절이 행 b에 준 표면(4.3절의 "Registry supply (row b)", "Analysis (row b)", 4.5절 표의 행 b fixture `analysis.rs`)이 설명 문서, 컴파일되는 골격, fixture, 문서의 사례 목록과 함께 이 가지에 있다.
- S2-G8이 계획 10.2절의 범위만 고쳐서 끝낼 수 있다.
- 아래 "행 b가 함께 닫는 것"이 문서와 표면에 있다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md`: 0절(G-1~G-16), 4절 전체(특히 4.3절의 레지스트리 공급과 분석, 4.5절), 8절, 9절(행 b의 매니페스트 줄), 10.1~10.2절, 11절(OD-3, OD-32, OD-34, OD-35, OD-39, OD-41, OD-45, B-4, B-5). 부록 `S2-CG\part-g.md`의 계약 27 부분.
- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 전체(특히 1절의 OD 답, 21~25절).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 23절(12: `ProductUnverified`의 낱말, 14: 엔진 키워드), 28~35절(`group_command`의 새 표면, 팩 그룹의 줄, 프로젝트 팩 자리, 완성의 차례).
- 병합된 계약과 본문: `docs\interfaces\hbs_workspace.md`, `hbs_catalog.md`(23절, 레지스트리와 `group_command`), `hbs_files.md`(29절 적재, `find_project`, `project_pack_place`), `hbs_plan.md`(계약 25: `build`, `complete`, `completion_cases()`, 검사), `hbs_script.md`(`Keyword`, `quick_fix`), 설계 5장, 6.2절, 6.6절, 6.9절.
- `D:\hbstudio-wt\coord\packages\S2-G3b\report.md`, `S2-CGb2\report.md`.

## 계약과 접점

- 표면, 동작, fixture, 사례 목록은 계획 4절과 부록이 정한다. 이름은 계약을 쓰는 네가 정한다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다. 1부와 1부 b의 시험은 그대로 통과해야 한다(G-13, G-16).
- **행 b가 함께 닫는 것:**
  1. **엔진 키워드의 정의**(S2-C 결정 23절의 14, 부록 B OD-D-39 (a)): `hbs_catalog`의 `CommandKind`에 키워드 갈래와, `hbs_script::Keyword`를 열쇠로 한 상수 표(한국어 제목과 도움말 한 줄)를 더한다. 글은 설계 6.2절과 6.6절의 뜻에서 옮기고 새 뜻을 지어내지 않는다. 표의 글을 계약 문서(`hbs_catalog.md`)에 표로 적고, 문서와 상수를 견주는 근거 시험을 둔다. 주도 세션이 수락할 때 글을 본다.
  2. **완성의 차례**(S2-C 결정 29절의 7, 35절의 4): 줄 머리 키워드와 `$name` 후보(`CandidateKind::Reference`)의 차례를 계약 25의 규칙에 더하고 `completion_cases()`에 그 경우를 더한다(`hbs_plan`의 완성 표와 문서. 그 둘만 고친다).
  3. **`PackState::ProductUnverified`의 낱말**(S2-C 결정 23절의 12): `제품 자리(미검증)`. `docs\spec\ux.md` 3절의 팩 관리자 행과 10절의 미정 행에 적는다.
  4. **이름 무늬가 없는 TOML 파일의 종류**(계획 B-3 b, S2-CG 결정 21절의 8): `settings.toml`처럼 이름 무늬가 없는 TOML 파일이 `FileKind::Other`다. 분석이 그 파일에 무엇을 하는지(하지 않는지) 정하고 문서에 적는다. N 차선의 `kind_of`를 바꿔야 하면 멈추고 보고한다.
  5. 넘어온 N 차선의 표면: `group_command`는 노드를 해석한 `&TextDocument`를 받고 `Param`, `NotInDocument` 갈래가 있다(S2-C 결정 30절). 팩 그룹의 줄은 `PlanInput::pack_groups`로 계획에 준다(결정 29절의 2). 프로젝트 팩 자리는 그 폴더가 있을 때만 적재기에 준다(결정 32절의 2). 발견은 링크를 따라가지 않고 `TooMany`인 자리는 팩을 주지 않는다(결정 32절의 6).
- 매니페스트: `crates\hbs_workspace\Cargo.toml`(보호)에 행 b의 의존(`hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_plan`; `fixtures`는 그 순수 크레이트의 `fixtures` 기능으로 넘긴다)만 더한다(계획 9절). `Cargo.lock`은 `update` 없이 바뀌고, `hbs_workspace` 항목 밖이 바뀌면 멈추고 보고한다.
- 단계 표지를 보는 시험은 S2-G8의 시험 폴더(`tests/registry/**`, `tests/analysis/**`)에만 둔다(결정 9절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래에서만 쓴다. N 차선의 자료 파일(`fixtures\s2\`)은 scratch에 복사해 쓰고 고치지 않는다.

## 범위 밖

- 본문(S2-G8, S2-G11), 뷰와 조립(S2-G9, S2-G10), 행 c2(S2-CGc2). N 차선 크레이트의 본문.

## 수용 기준

1. 골격이 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, real인 함수와 fixture마다 시험이 있다.
2. `hbs_workspace.md`가 행 b의 표면, 보장, 호출자가 가정하면 안 되는 것, 호출자의 의무, 4.5절의 행 b 사례 목록(레지스트리와 분석), 출처를 적고, 위 "행 b가 함께 닫는 것" 1~5가 문서와 표면에 있다.
3. S2-G8이 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.
4. 1부와 1부 b의 시험이 고치지 않은 채(또는 보고서가 적은 자리만 고친 채) 통과한다. 세 뷰와 조립의 시험도 통과한다(범위의 `crate` 줄).
5. 핵심 gate가 통과한다.

## 추측 금지

- 계획, 결정, 설계가 정하지 않은 규칙, 상한, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CGb3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

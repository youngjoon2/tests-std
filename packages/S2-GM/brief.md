# S2-GM 2단계 G 측정 예: 큰 문서에서의 타자와 넘기기
- package: S2-GM | 단계: 2 | 물결: G(S2-G2 뒤) | 차선: G

## 문제

원문 뷰(`hbs_view_source`)가 동작한다(S2-G2). 문서 크기의 한도(`DOCUMENT_MAX_BYTES`)와 아주 긴 줄의 한도를 그대로 둘지 주도 세션이 정해야 한다(GD-15, GD-21). 그 판단의 근거는 측정값이다. 시간으로 수용을 판정하지 않는다(`docs\architecture\quality-rules.md` 1장, OD-25 (a)). 이 꾸러미가 측정 예를 쓴다.

## 목표

- `crates\hbs_view_source\examples\measure\` 아래의 예가 창 없이 돌며, 큰 문서에서 글자 하나를 친 일과 한 프레임 넘기기의 시간을 재어 `quality-rules.md` 1장이 보고에 요구하는 꼴로 찍는다.
- 주도 세션이 그 예를 돌려 얻은 값으로 GD-15와 GD-21을 정할 수 있다.

## 필독

- `docs\architecture\quality-rules.md` 1장(측정 보고의 필드), `docs\spec\ux.md` 4.6~4.7절, `docs\interfaces\hbs_view_source.md`(특히 측정 예의 문단과 1부의 표면), `hbs_ui.md`의 편집기 원천.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 10.2절의 S2-GM 행, OD-25(11절), 12절의 측정 줄. `S2-CG\decisions.md` 13절(시험 플랫폼의 글자 체계로 잰다).

## 계약과 접점

- 매니페스트의 `[[example]]` 항목(`test = true`)은 행 c1이 썼다. 매니페스트는 고치지 않는다. 고칠 것은 `examples\measure\**`뿐이다.
- 재는 것: 글자 하나를 친 일, 한 프레임의 넘기기. 문서 둘: 1만 줄 문서와 `DOCUMENT_MAX_BYTES` 크기의 문서(아주 긴 줄 하나가 든 변형 포함). 문서는 예 안에서 만든다(fixture를 고치지 않는다).
- 찍는 것: 빌드(프로필과 커밋), 배치한 창의 크기(행과 칸), 표본 수, 중앙값, p95, p99, 최댓값, 부하를 통제했는지(무엇이 함께 빌드되고 있었는지는 돌린 사람이 적는 칸). 시험 플랫폼의 글자 체계는 Windows의 것이 아니라는 문장도 찍는다.
- 예의 창 없는 시험(`test = true`)은 위 필드가 모두 찍히는지 본다. 시간을 단언하지 않는다. sleep을 쓰지 않는다.
- 창을 띄우지 않는다. 실제 플랫폼(`gpui_platform`)을 쓰지 않는다(결정 13절).

## 범위 밖

- 원문 뷰와 키트의 코드, 매니페스트, 문서, fixture.

## 수용 기준

1. 예가 창 없이 돌고 위의 필드를 모두 찍는다. 그 시험이 핵심 gate에서 돈다.
2. 보고서에 이 worktree에서 한 번 돌린 값(test 프로필)과 돌린 명령, 그때의 부하를 적는다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-GM\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

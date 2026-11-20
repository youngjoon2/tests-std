# S2-CGc1 2단계 계약(G 차선): 계약 28의 뷰 몫 1부와 계약 49 1부 (네 크레이트를 들임)
- package: S2-CGc1 | 단계: 2 | 물결: 계약(G) | 차선: G

## 문제

2단계의 첫 실행 가능한 앱은 새 크레이트 넷으로 조립된다: `hbs_view_source`(원문 뷰), `hbs_view_explorer`(탐색), `hbs_view_settings`(설정 창), `hbstudio`(조립과 실행 파일). 크레이트는 계약 커밋으로만 작업공간에 들어온다(`docs\process\lead.md` 4절). 이 꾸러미가 그 계약 커밋이다: S2-CGc 행 c1(`D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 10.1절). 이 꾸러미가 병합되어야 G 물결 1의 S2-G2와 물결 2의 뷰 꾸러미가 시작한다.

## 목표

- 네 크레이트가 작업공간에 들어와 있다: 뿌리 `Cargo.toml`의 `members`와 `[workspace.dependencies]`, 네 매니페스트, `Cargo.lock`(계획 9절의 표). `tools\policy\layers.json`은 이미 네 크레이트를 적고 있다. 맞는지 확인만 한다.
- 계획 10.1절이 행 c1에 준 표면이 있다: `hbs_view_source` 1부의 표면, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio` 1부. 각각의 fixture, 창 없는 시험 틀, 설명 문서. 확인할 것 1과 3의 탐침. S2-GM의 `[[example]]` 항목.
- 뒤의 꾸러미(S2-G2, S2-G5, S2-G6, S2-G7, S2-GM)는 계획 10.2절의 범위만 고쳐서 끝낼 수 있다. 행 c2(S2-CGc2)는 매니페스트와 lock을 고치지 않는다(계획 9절: 2부가 쓰는 의존도 이 행이 선언한다).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md`: 0절(G-1~G-16), 1~3절, 5.3~5.5절(뷰 몫), 7절 전체(계약 49), 8절, 9절(매니페스트 표와 확인할 것 1, 3), 10.1~10.3절, 11절, 12절. 부록 `S2-CG\part-g.md`의 해당 부분.
- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 전체. 특히 2절(OD-2, OD-35/39: `허용 안 됨`), 6절(Zed와 다른 곳), 8절(OD-46 (b): 키트 트리는 행 원천을 받는다), 9절(**단계 표지를 보는 시험의 자리**: 계획 4.6절과 5.5절의 문장을 대신한다).
- 병합된 계약: `docs\interfaces\hbs_ui.md`(46, 28, 그리고 S2-CGa2의 트리 원천), `hbs_shell.md`(46, 48), `hbs_workspace.md`(45와 S2-CGb1의 행 a), `hbs_text.md`, `hbs_script.md`, `hbs_schema.md`, `hbs_catalog.md`.
- `docs\spec\ux.md`(1, 2.1~2.1.3, 3, 4~4.8, 7.1, 9~12절), `docs\spec\zed-reference.md`의 12~18절, 설계 10장과 11장, ADR 0024(D: 앱을 띄우는 것은 소유자), ADR 0025, 0028.
- `tools\README.md`의 "Adding a crate"와 fixture 경로 규칙, `tools\policy\layers.json`, `AGENTS.md` 4~5절, 10~12절.

## 계약과 접점

- 표면, 동작, 키 표, fixture, 시험 틀은 계획 5.3~5.5절, 7절, 8절과 부록이 정한다. 이름은 계약을 쓰는 네가 정한다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 크레이트를 들이는 순서는 `tools\README.md`의 "Adding a crate"다. `Cargo.lock`은 계획 9절의 방법(`cargo metadata`, `update` 없이)으로 바뀐다. 네 크레이트의 항목과 그 의존 말고 다른 것이 바뀌면 멈추고 보고한다. 새 외부 크레이트는 없다.
- 탐색 화면은 키트 트리의 행 원천을 쓴다(결정 8절, `hbs_ui.md`의 트리 절). 행은 백그라운드에서 만들고 render 안에서 계산하지 않는다(계획 7.2절 5, AGENTS 11절).
- 확인할 것 1(`gpui_platform`이 `layer: exe, gpui: all` 크레이트의 normal 의존으로 `layers` 단계를 통과하는가)과 3(`TestAppContext`에서 둘째 창을 열고 다룰 수 있는가; 아니면 OD-17은 (b)로 간다)을 이 꾸러미의 탐침 시험으로 답한다.
- 앱의 실행 파일은 빌드만 한다. 띄우지 않는다(AGENTS 4절). 시험은 창 없는 gpui 시험으로 한다.
- 단계 표지(`NotInThisStage`)는 계약 절이 적은 자리에만 있고, 그것을 보는 시험은 그 표지를 지울 물결 꾸러미의 시험 폴더에만 있다(결정 9절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래에서만 쓴다. fixture에 실제 경로, 사용자 이름, 이 PC의 폴더를 넣지 않는다.

## 범위 밖

- 행 c2(S2-CGc2): `hbs_view_source` 2부의 표면, `scenario` fixture, `hbstudio` 2부.
- `hbs_ui`, `hbs_shell`, `hbs_workspace`의 표면 변경. 필요하면 보고서에 요청한다.
- `ux.md`, 참고서, 설계, 결정 기록.

## 수용 기준

1. 네 크레이트가 작업공간에 있고 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일된다. real인 함수와 fixture마다 시험이 있고, 키 표와 고정 문구는 G-3 시험(사본과 근거)을 통과한다.
2. 확인할 것 1과 3이 답해졌고 그 근거 시험과 결과가 문서와 보고서에 있다.
3. 네 설명 문서(`docs\interfaces\hbs_view_source.md`, `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md`)가 표면, 보장, 호출자가 가정하면 안 되는 것, 호출자의 의무, 사례 목록, 출처(참고서의 절, `ux.md`의 절)를 적는다.
4. 뒤의 범위(S2-G2, S2-G5, S2-G6, S2-G7, S2-GM)와 행 c2가 매니페스트, lock, 정책을 고칠 필요가 없고, 물결 꾸러미가 fixture, 하네스, 문서를 고칠 필요가 없다.
5. 1단계와 앞 계약의 시험이 그대로 통과한다.
6. 핵심 gate가 통과한다. 주도 세션이 병합 뒤 전체 gate를 돌린다.

## 추측 금지

- 계획, 결정, 참고서, `ux.md`가 정하지 않은 보이는 동작이나 키, 낱말을 만나면 지어내지 않고 보고한다. 실제 창의 모양은 확인할 수 없다(소유자 화면 확인표로 간다).

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CGc1\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.

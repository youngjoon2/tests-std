# S2-G3 2단계 G 물결 1: `hbs_workspace` 1부 (문서 추가, 프로젝트 훑기, 설정 읽기, UI 상태)
- package: S2-G3 | 단계: 2 | 물결: G 1 | 차선: G

## 문제

계약 27 행 a(`docs\interfaces\hbs_workspace.md` 27절, 꾸러미 S2-CGb1)가 작업공간 서비스 1부의 표면을 병합했다: 문서의 만들기·다시 읽기·덮어쓰기, 프로젝트 폴더 훑기, 설정 읽기, UI 상태의 읽기와 쓰기. 그 가운데 여러 자리가 단계 표지(`NotInThisStage`)로 답한다. 이 꾸러미가 그 본문을 채운다. 탐색 화면, 설정 창, 앱 조립(S2-G5~S2-G7)이 이것에 기댄다.

## 목표

- 행 a가 단계 표지로 둔 자리(`Documents::create`, `save_with`, `reload`, `Project::open_folder`, `rescan`, `Settings::reload`, `UiStateStore::load`, `save`와 그 밖에 27절이 적은 곳)가 본문을 갖고, 행 a의 표지가 크레이트에서 사라진다.
- `hbs_workspace.md`의 행 a 사례 목록(프로젝트 훑기, 문서, 설정 읽기, UI 상태)이 시험으로 닫힌다.

## 필독

- `docs\interfaces\hbs_workspace.md` 전체(특히 27절과 그 사례 목록, 27.10, 27.12, 27.13), `hbs_files.md`의 1단계 절, `docs\architecture\quality-rules.md` 2장과 PF·ST·RS 규칙.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 4절, 10.2절의 S2-G3 행과 G-16 표(S2-G3 → S2-G3b). `S2-CG\decisions.md` 1~2절, 8~11절(특히 11절: 링크의 시험, 판의 계산, `BrokenFile`).
- `D:\hbstudio-wt\coord\packages\S2-CGb1\report.md`.
- 1단계 계약 45의 시험(`crates\hbs_workspace\tests\documents\**` 등): 읽기 전용 문맥이다.

## 계약과 접점

- 표면과 동작은 `hbs_workspace.md`가 정한다. 계약 문서, fixture(`src\fixtures\**`), `tests\surface\**`, `tests\fixture\**`, `tests\support\**`, `tests\hbs_workspace.rs`는 고치지 않는다. 다르게 해야 하면 멈추고 보고한다.
- 시험은 범위의 다섯 폴더(`tests\project`, `documents2`, `settings`, `ui_state`, `navigate`)에 쓴다. 행 a가 그 폴더에 둔 단계 표지 시험은 새 동작의 시험으로 다시 쓴다(S2-CG 결정 9절).
- 뒤의 S2-G3b(행 a2의 파일 종류, 테스트 색인, `unsaved`, 설정 쓰기, 줄 옮기기, 앱 자리)가 바꿀 것을 시험이 단언하지 않는다(G-16 표).
- IO는 백그라운드 executor에서, 상태 변경은 전경에서 한다. 서비스는 `notify`를 부르지 않고 사건으로 알린다(G-10, OD-15). 늦게 온 결과가 지금 상태와 맞지 않으면 버린다.
- 판(파일 전체의 다이제스트)은 전경 밖에서, 파일 전체를 메모리에 쥐지 않고 계산한다(결정 11절).
- 링크는 따라가지 않는다. 링크의 규칙은 디렉터리 항목을 `EntryKind`로 옮기는 크레이트 안의 함수로 시험하고, 실제 링크를 만드는 시험은 쓰지 않는다(결정 11절, 문서 27.10). 이 PC의 권한에 기대는 시험을 쓰지 않는다.
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. fixture와 시험에 실제 경로, 사용자 이름, 이 PC의 폴더를 넣지 않는다.

## 범위 밖

- 행 a2와 b의 표면(S2-G3b, S2-G8), 뷰와 앱, `hbs_files`. 매니페스트, lock, 정책, 문서.

## 수용 기준

1. 행 a의 단계 표지 자리가 모두 본문을 갖고, 그 표지가 크레이트에서 사라졌다(행 a2와 b의 표지는 남는다).
2. `hbs_workspace.md` 행 a의 사례 목록마다 시험이 있다: 훑기의 차례 규칙(한글, 빈칸, 대소문자, 같음), 점 폴더와 `target`, `runs`, 빈 폴더, 읽지 못하는 폴더, 링크(함수 수준), 항목과 깊이 상한, 훑는 중의 둘째 요청과 `Scanning`; 문서의 만들기·다시 읽기·디스크에서 바뀜·덮어쓰기·저장 단계의 실패와 한글·빈칸 경로, BOM, CRLF, 섞인 줄 끝, 끝 줄바꿈 없음, UTF-8 아님, 한도 넘음; 설정 파일의 모든 상태; UI 상태의 세 글과 너무 큰 글, 빠른 저장 둘, `SaveRefused`.
3. 1단계 계약 45의 시험이 고치지 않은 채 통과한다.
4. 핵심 gate가 통과한다.

## 추측 금지

- 문서, 계획, `quality-rules.md`가 정하지 않은 상한, 기본값, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

# S2-CGb2 2단계 계약(G 차선): 계약 27 행 a2 (`hbs_workspace` 1부 b의 표면)
- package: S2-CGb2 | 단계: 2 | 물결: 계약(G) | 차선: G

## 문제

작업공간 서비스 1부(행 a의 표면과 S2-G3의 본문)가 병합되었다. 탐색 화면, 설정 창, 앱 조립이 더 필요로 하는 표면이 행 a2다: 파일 종류, 테스트 색인, 저장 안 된 입력(`unsaved`), 설정 쓰기, 줄 옮기기, 앱 자리. 행 a2는 N 차선의 1부(스크립트 문법, 줄 옮기기)와 2부(TOML 스키마와 `hbs_files`의 넓힘)에 기댄다(`D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 10.1절). 이 꾸러미가 그 계약 행이다. 병합되어야 S2-G3b가, 그다음 S2-G5와 S2-G6이 시작한다.

## 목표

- 계획 4절이 행 a2에 준 표면(4.7절의 "S2-G3b (part 1b, row a2)" 목록)이 설명 문서, 컴파일되는 골격, 행 a2의 fixture(4.5절 표의 `settings.rs` 행 a2: `set_cases()`와 깨진 글 둘의 기대 줄·칸·발췌), 문서의 사례 목록과 함께 이 가지에 있다.
- S2-G3b가 계획 10.2절의 범위만 고쳐서 끝낼 수 있다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md`: 0절(G-1~G-16), 4절 전체, 8절, 9절(행 a2의 매니페스트 줄), 10.1~10.2절, 11절(OD-9, OD-43, B-3). 부록 `S2-CG\part-g.md`의 계약 27 부분.
- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 전체. 특히 9절(단계 표지 시험의 자리), 11절(행 a의 판정), 13절(`hbs_view_explorer`와 `hbs_view_settings`가 행 a2에서 읽는 이름), 14절(행 a2로 넘어온 빈 자리).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 a의 8(줄 옮기기: `usize`/`isize`, `hbs_text.md` 4.8), 16절, 19절(G 차선에 넘길 것).
- 병합된 계약과 본문: `docs\interfaces\hbs_workspace.md`(27절), `hbs_files.md`(2단계 절: 범위 패치, 종류, 자리), `hbs_script.md`(테스트, `id`, `tags`), `hbs_text.md` 4.8, `hbs_view_explorer.md` 49.3, `hbs_view_settings.md` 49.5~49.6.
- `D:\hbstudio-wt\coord\packages\S2-CGb1\report.md`, `S2-G3\report.md`.

## 계약과 접점

- 표면, 동작, fixture, 사례 목록은 계획 4절과 부록이 정한다. 이름은 계약을 쓰는 네가 정한다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 행 a와 S2-G3의 시험은 그대로 통과해야 한다(G-13, G-16). 행 a2가 넓히는 표면 때문에 그 시험이 바뀌어야 하면 그 자리를 보고서에 적는다.
- **행 a2가 함께 닫는 것**(결정 13절, 14절):
  1. 탐색과 설정 창이 읽는 이름: `FileKind`(계획 4.2의 다시 내보내기), `FileIndex`, `Tags`, `TestEntry`, `kind`, `index`, `unsaved`(`hbs_view_explorer.md` 49.3대로), `Settings::set`/`reset`, `SettingsError`, `BrokenFile`의 발췌(`hbs_view_settings.md` 49.5, 49.6대로).
  2. 다시 읽기를 버퍼가 거절할 때(`EditError::Exhausted`)의 갈래가 `ReloadFailed`에 생긴다. S2-G3b가 지금의 `panic!`을 그 갈래로 바꾼다.
  3. UI 상태의 둘째 원인(ER-4): 거절한 파일을 옮기지 못한 원인(`Rejected { kept_as: None }`의 원인), 쓰기의 실패한 걸음과 남은 임시 파일(`UiStateSaveFailure::Io`)을 실을 자리.
  4. `BrokenFile`의 같음이 행 a2에서 자리(줄, 칸)를 견준다(계획 4.5).
  5. 설정 fixture의 머리 주석("no test asks the disk about them")과 `tests/hbs_workspace.rs`의 머리 주석을 지금의 상태로 고친다.
  6. `hbs_workspace.md` 222행과 273행의 측정 문서 문장: 측정 예는 같은 크기의 문서를 예 안에서 만든다(결정 19절).
- **줄 길이의 한도(GD-21, 결정 20절).** 문서를 여는 줄 길이의 한도 `LINE_MAX_BYTES = 64 KiB`를 코드 상수로 더한다. 그보다 긴 줄이 든 파일은 열지 않고 자기의 열기 실패(줄 번호, 그 길이, 한도)로 보인다(`TooLarge`와 같은 꼴). 표면(상수, `OpenError`의 갈래, 그 글)과 문서(`hbs_workspace.md`)를 쓰고, 본문은 S2-G3b가 쓴다. 이 결정은 규칙(ER-6)과 화면 기준을 바꾸므로 결정 기록 초안 `docs/adr/0029-line-length-limit.md`(상태 제안: 배경은 S2-GM과 주도 세션의 릴리스 측정값, 결정, 영향)를 쓰고, `docs/architecture/quality-rules.md` ER-6의 문장과 `docs/spec/ux.md` 4.7절에 그 한도를 적는다. ADR은 `docs/adr/README.md`의 형식을 따른다.
- 매니페스트: `crates\hbs_workspace\Cargo.toml`(보호)에 행 a2의 의존(`hbs_script`; OD-43 (a)이므로 `windows` 없음)만 더한다(계획 9절). `Cargo.lock`은 계획 9절의 방법(`update` 없이)으로 바뀌고, `hbs_workspace` 항목 밖이 바뀌면 멈추고 보고한다.
- 단계 표지를 보는 시험은 S2-G3b의 시험 폴더(`tests/index/**`, `tests/settings_write/**`, `tests/places/**`)에만 둔다(결정 9절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래에서만 쓴다. fixture에 실제 경로, 사용자 이름, 이 PC의 폴더를 넣지 않는다.

## 범위 밖

- 행 b(레지스트리, 분석, 완성: S2-CGb3), 뷰와 앱, `hbs_files`와 N 차선의 크레이트. 고칠 것이 보이면 보고서에 요청한다.
- `ux.md`, 참고서, 설계, 결정 기록.

## 수용 기준

1. 골격이 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, real인 함수와 fixture마다 시험이 있다. `set_cases()`의 바이트는 `hbs_files.md`의 패치 규칙에서 손으로 쓴 것이다(CRLF, 끝 줄바꿈 없음 포함).
2. `hbs_workspace.md`가 행 a2의 표면, 보장, 호출자가 가정하면 안 되는 것, 호출자의 의무, 4.5절의 행 a2 사례 목록(색인과 쓰기), 출처를 적고, 위 "행 a2가 함께 닫는 것" 1~5가 문서와 표면에 있다.
3. S2-G3b가 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.
4. 행 a와 S2-G3의 시험이 고치지 않은 채(또는 보고서가 적은 자리만 고친 채) 통과한다. `hbs_view_explorer`, `hbs_view_settings`, `hbstudio`의 시험도 통과한다(범위의 `crate` 줄).
5. 핵심 gate가 통과한다.

## 추측 금지

- 계획, 결정, `hbs_files.md`가 정하지 않은 패치 규칙, 상한, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CGb2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

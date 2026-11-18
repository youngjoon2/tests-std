# 설정 접점 — hbs_project::settings (T067 제안)

설정 파일의 읽기·값 검증·원문 보존·조건부 저장·경로 관찰을 모델 계층이 맡는다.
화면과 모양 객체 연결은 `hbs_view_settings`다. TC 저장과 독립된 사용자 설정이며,
설정 화면의 변경이 저장 지시다(ST-6). 실제 프로그램은 실행하거나 탐색하지 않는다.

## 표면과 호출 순서

| 표면 | 계약 |
|---|---|
| `SettingsLocations` | 설정 파일을 담는 폴더와 기본 hilbench 위치의 Local AppData 바탕. 각각 `Result<PathBuf, SettingsProblem>`. 오류를 경로로 대체하지 않음 |
| `known_folders()` | 백그라운드에서 호출. Roaming AppData/hbstudio와 Local AppData를 known folder API로 얻음. 환경 변수·파일 생성·실행 없음 |
| `SettingsService::new(locations,cx)` | 포그라운드 entity 생성. 파일을 읽지 않고 `Loading` 게시. 파일당 한 service를 유지 |
| `submit(SettingsCommand)` | 즉시 FIFO에 넣고 완료 future 반환. future를 버려도 이미 보낸 요청은 유지. 완료는 포그라운드 게시 뒤 |
| `Reload` | 시작, 패널 열기, 명시적 다시 읽기 때 호출. 파일·경로를 백그라운드에서 다시 관찰. 쓰기 없음 |
| `Set(key, Some(value))` / `Set(key,None)` | 검증한 값을 넣거나 키를 제거. 해당 경로만 다시 관찰. 모양을 적용한 `Saving` 게시를 확인한 뒤 쓰기 시작 |
| `StepFont(key,±1)` | 앞의 요청이 적용된 글꼴 값에서 한 걸음. 빠른 연속 클릭을 잃지 않음. 잘못된 값에서 시작하거나 범위를 넘으면 거절 |
| `snapshot()` | 읽기 전용 `Arc<SettingsSnapshot>`. IO 없는 상태 조회. `cx.observe`로 변경 관찰 |

조립부는 known folder 결과를 얻어 service를 만들고 `Reload`의 완료를 기다린 뒤
최초 창을 만든다. 이 최초 창의 순서는 후속 작업의 범위다. 실제 사용자 폴더를 쓰는
제품 조립은 이번 변경에 없다. 패널을 닫아도 service를 보관해야 진행 중인 저장이
취소되지 않는다. 다른 service로 같은 파일을 동시에 쓰지 않는다.

`SettingsAppearance::new(service,appearance,cx)` 연결은 패널 없이도 유지할 수 있다.
`SettingsPanel::new(service,appearance,banner,window,cx)`는 그 연결을 내부에 소유하며
패널 자체로는 읽기나 쓰기를 요청하지 않는다. `SettingsStatus::new`는 셸의 상태
표시줄 등록 콜백에서 생성할 수 있는 Render entity다.
`hbs_view_settings::install_keymap(cx)`는 `HbsSettings` 문맥의 창 안 키를 등록한다.
앱은 창을 만들기 전에 이 함수를 포함한 모든 앱 바인딩을 등록하고, 마지막에
`install_text_input_keymap`을 호출한다. 생성자와 render는 바인딩을 등록하지 않는다.
실행 파일에서 이 함수를 부르는 연결은 조립 3차의 범위다. 견본은 직접 등록한다.
`SettingsPanel`의 `Focusable::focus_handle`은 패널의 포커스 영역을 돌려주며, 창을 열거나 앞으로 가져올 때 진입한 뒤 Tab으로 내부 컨트롤에 이동할 수 있다.

## 설정 뷰의 짜임과 조작 (T106)

위에는 검색 칸과 파일·저장 상태 및 오류 배너가 있다. 배너는 깨진 파일, 잘못된
항목, 위치 조회 실패와 저장 실패의 원문·이유를 범주와 무관하게 표시한다.
왼쪽 범주는 모양, 연동, 파일과 모르는 설정이다. 오른쪽에는 선택한 범주의
항목을 표시한다. 파일 범주에는 파일 경로, 다시 읽기, 모르는 설정의 가상 목록을
둔다. 기존 항목 값과 상태 문구를 유지하며 별도의 변경 여부 배지는 추가하지 않는다.

검색은 알려진 아홉 항목의 이름과 설명에 대한 부분 문자열 비교다. ASCII
대소문자만 무시하고 한글을 포함한 나머지 글자는 그대로 비교한다. 항목 값과
모르는 키·값은 검색 대상이 아니다. 검색어가 있으면 범주와 무관하게 일치하는
항목만 보이고, 비우면 선택한 범주로 돌아간다. 일치 항목이 없으면 빈 결과 문구를
보인다. 검색 결과와 문구는 사건·모델 갱신 때 준비하며 render에서 검색하지 않는다.
모르는 설정은 별도 가상 목록으로 보이는 범위에 비례하는 행만 만든다.

테마는 키트 `Menu`, 글꼴 둘은 숫자 입력과 −/+ 한 걸음 버튼, 경로 여섯은
`TextInput`을 쓴다. 항목마다 `Set(key, None)`을 보내는 기본값으로 버튼이 있다.
글꼴 정수 입력은 `Set(key, Some(Font(n)))`, 한 걸음 버튼은 `StepFont`를 보낸다.
범위 밖 숫자를 잘라 맞추지 않는다. `abc`처럼 정수 변환이 안 되는 원문은
기존 공개 값 타입의 문자열(`SettingValue::Path`)로 숫자 키에 보내 모델의
"항목과 값의 종류가 다름" 거절을 그대로 표시한다. 모델에 원문 숫자 입력
명령이 없기 때문에 사용하는 뷰의 전달 방식이며, 파일이나 적용된 글꼴은 바뀌지
않는다. 경로의 확정·취소, 경로 상태, Codex 세 칸 판정과 적용 시점은 그대로다.

| 키 | 설정 창 안의 동작 |
|---|---|
| `Escape` | 확정하지 않은 입력을 먼저 취소하거나 열린 메뉴만 닫음. 그 밖에는 `window.remove_window()`로 창을 닫음 |
| `Ctrl+W` | 창을 닫음. 확정하지 않은 입력을 버림 |
| `Ctrl+F` | 검색 칸으로 이동 |
| `Tab` / `Shift+Tab` | 검색 칸 → 범주 → 표시된 항목의 순서와 역순으로 패널 안에서 순환. 열린 메뉴 안에서는 키트의 항목 순환 |
| `Ctrl+,` | 설정 창에는 셸 문맥이 없으므로 반응하지 않음 |

입력 조합 중 `Escape`·`Enter`와 포커스 이전은 키트의 기존 계약을 따른다.
부모에서 조합 키를 가로채지 않는다. 창 닫기 뒤 서비스 수명과 창 핸들 정리는
조립부가 맡는다. 실제 Windows 입력과 DPI에서의 시각 확인은 사용자 확인 대상이다.

## 파일 형식

UTF-8 JSON 객체 하나. 첫 UTF-8 BOM은 허용하고 보존한다. 주석·끝 쉼표는 거절한다.
모든 객체에서 escape 해제 후 중복 키를 거절한다. 알려진 키는 아래 아홉 개뿐이며
schema/version·프로젝트/OS 설정층은 없다. UI 상태를 넣지 않는다.

```json
{
  "theme": "system",
  "ui_font_size": 16,
  "buffer_font_size": 15,
  "hilbench_path": "C:\\FAKE-ONLY\\가짜 폴더\\hilbench.exe",
  "claude_path": "C:\\FAKE-ONLY\\claude.exe",
  "codex_node_path": "C:\\FAKE-ONLY\\node.exe",
  "codex_entry_path": "C:\\FAKE-ONLY\\entry.js",
  "copilot_path": "C:\\FAKE-ONLY\\copilot.exe",
  "codex_cli_path": "C:\\FAKE-ONLY\\codex.exe"
}
```

`theme`는 정확히 system/light/dark인 문자열. 글꼴은 12~24의 JSON 정수이며 소수·지수
표기는 거절한다. 12~24는 키트 범위이며 두 패키지의 일치 시험이 있다. 경로 값은
문자열 절대 경로이며 파일 접점 1절의 금지 성분을 받지 않는다. 빈 문자열·주변
따옴표를 제거하거나 상대 경로를 고치지 않는다. 입력창을 비우고 확정하는 조작은
키 삭제지만, 파일에 직접 쓴 빈 문자열은 잘못된 값이다.
9번 키는 `codex_cli_path`이며 다른 실행 경로처럼 `.exe`가 아닌 절대 경로도 값으로
받아 저장한다. 확장자는 경로 상태에서 ASCII 대소문자를 무시해 확인하며, `.exe`가
아니면 설정 오류가 아닌 사용 불가(".exe 파일만 허용 · .cmd/.bat 실행 안 함")다.
기존 여덟 키의 인덱스는 그대로이고 `CodexCli`를 끝에 더했다.
키가 없는 기존 파일은 CLI 항목 Empty로 읽으며 이주·자동 쓰기·기본 위치는 없다.

`MAX_SETTINGS_BYTES`는 1 MiB다. 아홉 항목보다 충분히 크고 모르는 항목 수천 개를
보존하면서 읽기·해석 메모리를 제한하려는 ST-3 상수다. 초과는 깨진 파일이다.
JSON 중첩 깊이는 재귀 스택 보호를 위해 128로 제한하며 초과 원문은 덮어쓰지 않는다.
모르는 값의 큰 숫자는 부동소수로 변환하지 않고 원문으로 보존한다.

## 상태와 오류

항목은 `Loading / Empty / Value / Invalid(raw,problem) / FileError`다. Empty는 키가
없다는 뜻이다. 파일은 `Loading / Missing / Ready / Broken / Unavailable /
LocationUnavailable`. 처음 읽기 전에는 Loading이며 화면도 읽는 중으로 보인다.
상태 표시줄은 Missing의 "설정 파일 없음"과 LocationUnavailable의 "사용 불가(위치를 알 수 없음)" 및 원인을 보이며, 현재 비어 있는 모양 항목의 기본값 사용도 함께 알린다(메모리에 적용된 변경값을 기본값이라고 표시하지 않는다).

`SettingsProblem`은 `ProblemKind`, 원인 문구, 가능한 줄·발췌를 가진다. 종류는
구문/UTF-8/상한/중복 키/최상위 형식/잘못된 값/모르는 값/경로/IO/일반 파일 아님/
위치/닫힘/조작 차단을 구분한다. IO 원인은 작업·경로·OS 원인을 포함한다.

깨진 파일과 읽을 수 없는 파일은 변경을 비활성화한다. 설정 파일 자리에 있는 폴더,
reparse 링크, hard link가 여러 개인 파일도 거절한다. 모양은 ADR 0009 M4의 명시적
예외로 system/16/15를 사용하며, 오류·원문과 기본값으로 그리는 사실을 계속 보인다.
경로는 설정 오류로 사용 불가다. 위치 조회 실패는 항목 Empty로 시작하며 변경은
메모리에 적용되지만 저장 안 됨이다. 다른 폴더로 옮겨 쓰지 않는다.

모르는 키는 `UnknownSetting { key, raw }`로 제공한다. 전체 원문은 유지되고 뷰의
가상 목록은 표시 범위만 만든다. 폴링·파일 감시·유휴 작업은 없다.

## 바꾸는 바이트의 범위

- 기존 키의 값 변경: JSON 값 토큰의 시작~끝만 교체. 키의 escape 표기·공백·이웃
  쉼표·순서·줄바꿈·BOM은 그대로다.
- 중간/첫 키 삭제: 그 키의 여는 따옴표부터 다음 키의 여는 따옴표 직전까지 삭제.
  뒤 쉼표와 그 뒤 공백이 삭제 범위에 포함된다.
- 마지막 키 삭제: 앞 키 값의 끝부터 지울 값의 끝까지 삭제. 앞 쉼표를 포함한다.
  유일한 키는 키의 여는 따옴표부터 값 끝까지 삭제한다. 바깥 공백은 보존한다.
- 추가: 마지막 값 바로 뒤에 `,\n  "key": value`를 삽입한다. 빈 객체는 `{` 바로
  뒤에 `\n  "key": value`를 삽입한다. 새로 쓰는 토큰 이외의 CRLF 등은 유지한다.
- 새 파일: `{\n  "key": value\n}\n`. 사용자에게서 확정된 한 항목만 넣는다.
  없는 파일의 이미 빈 항목을 초기화하는 것은 파일을 만들지 않는다.

새 문자열은 한글을 UTF-8 문자 그대로 쓴다. JSON에 필요한 따옴표·역슬래시·제어 문자만
escape한다. 잘못된 다른 항목과 모르는 키를 재직렬화하지 않는다.

## 저장 순서와 실패

백그라운드 작업자 하나가 요청 순서대로 읽기·편집·저장을 한다. 값/Saving을 먼저
포그라운드에 게시하고, 게시 확인 후 디스크 IO를 한다. 상태 변경은 포그라운드 entity
에서만 일어난다. 완료된 앞 저장 뒤에 다음 요청을 처리하므로 앞 저장이 나중에
끝나 뒤 값을 덮는 경로가 없다. 저장 완료 future는 해당 요청의 snapshot을 준다.

쓰기 직전 마지막 읽기 바이트와 현재 바이트를 비교한다. 임시 작성 뒤 교체 직전에도
다시 비교한다. 다르면 쓰지 않고 파일을 다시 읽어 `ExternalChange`를 해당 항목과
상태 표시줄에 게시한다. 모양도 다시 읽은 값을 따른다. 비교는 시각이 아닌 바이트다.

같은 폴더에 GUID 임시 파일을 배타 생성하고 전부 쓰고 flush한 뒤 rename으로
교체한다. 지우고 다시 만드는 경로는 없다. 실패 때 원본은 유지되고 임시는 정리한다.
정리 자체가 OS에서 거절되면 경로와 원인을 오류에 추가하며 성공으로 표시하지 않는다.
일반 파일을 백업 의도로 열지 않는다. 다른 프로세스를 실행하거나 권한을 조절하지 않는다.

쓰기 실패 시 적용된 값은 유지되고 `NotSaved(problem)`이다. 다시 읽기가 그 변경을
버리면 `ReloadDiscarded`를 보인다. `Saved`는 이 서비스가 디스크에 쓴 상태만 뜻하며
읽기만 한 파일이나 없는 파일을 저장됨이라고 부르지 않는다.

보장하지 않는 것: 마지막 비교와 rename 사이 외부 변경에 대한 원자적 CAS, 조상
폴더 교체에 대한 잠금, 전원 차단 복구, 이전 파일의 파일 ID·ACL·ADS 보존. 사용자
설정 JSON의 바이트를 보존하는 계약이며 TC 파일 저장 접점의 메타데이터 계승 계약은
아니다. 여러 hard link는 거절한다. 외부에서 같은 바이트를 쓰고 되돌린 이력은
감지하지 않는다. 폴더/link symbolic 생성이 권한에 의존하므로 실제 symlink 시험은
별도 사용자 환경 확인 대상이고 reparse 거절 분기는 코드로 확인한다.

## 경로 상태

읽기/다시 읽기에는 여섯 경로를, 변경에는 그 항목만 관찰한다. 나머지 항목 변경으로
외부 파일의 삭제가 자동 반영되지 않는다. .exe(다섯 항목)와 .js(Codex 진입 파일)의
확장자는 ASCII 대소문자를 무시한다. 일반 파일인지 확인하며 실행 검사는 없다.
`FilePresent`는 정체·실행 가능성·MCP/ACP 호환·대역 여부를 보장하지 않는다.

hilbench만 Empty일 때 Local AppData/hilbench/bin/hilbench.exe를 사용한다(문서 04
머리말). 환경 변수 표기와 known folder가 같다는 것은 **연동 미검증**이다. 실제
사용하는 경로와 그 이유를 화면에 보인다. 사용자 경로가 틀리면 기본 위치를 쓰지 않는다.
다른 경로는 Empty일 때 사용 불가다. PATH·진입 파일 옆 node·어댑터 패키지의 CLI·
다른 에이전트를 찾지 않는다. `SettingsSnapshot::codex_availability()`가 node·entry·CLI
세 상태를 판정한다. 모두 FilePresent일 때만 `CodexAvailability::FilesPresent`이며,
그 밖에는 `Unavailable { paths }`에 해당 키와 기존 PathState를 빠짐없이 준다(node,
entry, CLI 순서). 읽는 중도 Checking 그대로다. IO 없는 최근 관찰의 판정이며 실행
가능성이나 도구 정체·어댑터 호환을 보장하지 않는다. 화면은 이 판정을 표시한다.
`SettingKey::PATHS`와 snapshot의 paths는 hilbench, Claude, node, entry, CLI, Copilot
순서이며 `path(key)`로 조회할 수 있다. 화면의 CLI 줄과 Tab도 3·4·9 순서다.
T097의 `conversation::launch::LaunchService`가 이 snapshot에서 실행 요청을 만든다
(접점 2의 17.7절, 접점 9의 13절). Codex는 설정 3·4로 어댑터를 띄우고 설정 9를
`CODEX_PATH`로 넘긴다. 전용 `CODEX_HOME`도 함께 주며 실제 어댑터 동작과 격리 효과는
**연동 미검증**이다(HC-243). Claude의 설정 2는 네이티브 claude-agent-acp 어댑터다.
CLI 선택은 어댑터에 맡기며 Studio는 CLI를 찾거나 확인하지 않는다(HC-241).
Copilot의 설치 형태와 실행 줄은 미정이어서 설정 5가 있어도 요청을 만들지 않는다
(HC-244). 적용 시점은 hilbench 다음 연결, 에이전트 다음 실행이며 진행 중인 대화를
바꾸지 않는다. 화면과 제품 조립은 해당 후속 작업의 책임이다.

## 소비자용 fixture와 검증

`hbs_project::settings::fixtures::ALL`은 CLI를 포함한 아홉 항목과 가짜 한글 경로를 담은 손작성
fixture다. 모델 시험은 `src/settings/tests.rs`, UI 사건·IME·Tab·가상화 시험은
`crates/hbs_view_settings/src/tests.rs`다. 견본은 `examples/settings.rs`이며 실제
사용자 폴더를 읽지 않고 exe 아래 `t067-settings-example`만 사용한다. 견본의 창
제목·머리에는 실제 설정 파일이 아니라는 문구와 폴더가 표시된다.
견본은 설정 뷰 키를 입력 보호보다 먼저 등록하고 패널 영역에 최초 포커스를 둔다.
범주·검색·메뉴·숫자 입력·경로 입력·기본값으로·배너와 창 안 키를 함께 확인할 수 있다.

UI 테스트는 시험 플랫폼의 사건이다. 실제 Windows IME·OS 밝기 알림·높은 DPI·
글리프·툴팁 시각 확인과 제품 등록은 검증했다고 주장하지 않는다.

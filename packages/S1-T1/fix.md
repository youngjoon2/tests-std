# S1-T1 수정 전달
- package: S1-T1 | reviewed_commit: b9396f5cbe9208844f99968c3c34c9a470485729

## 고칠 결함

F1 [주요] `tools/gate.ps1` 1237-1254(full 모드의 기본 기능 빌드)와 `Test-FixtureFeatures` 588-649. 어긴 요구: 수용 기준 2, `AGENTS.md` 2절 6("없는 것은 없다고 보인다").
   실패 방식: 작업공간 크레이트의 `[[bin]]`에 `required-features = ["fixtures"]`가 있고, 그 bin이 `#[cfg(feature = "fixtures")]` 뒤의 함수를 부른다고 하자. cargo는 이름을 대지 않고 `--bins`로 고른 대상의 required-features가 꺼져 있으면 그 대상을 건너뛴다. 그래서 `cargo build --workspace --bins --locked`는 그 bin을 빌드하지 않고 0으로 끝난다. gate는 metadata의 bin 목록을 그대로 `[gate] Executables with default features (no fixtures): <bin> (<crate>)`로 찍고, `Executables build with default features too`를 찍고 PASS한다. `layers`의 `Test-FixtureFeatures`는 target의 `required-features`를 보지 않는다.
   기대: `fixtures`가 켜져야만 빌드되는 실행 파일이 있으면 전체 gate가 실패한다. 빌드하지 않은 실행 파일을 기본 기능으로 빌드했다고 찍지 않는다.

F2 [주요] `tools/gate.ps1` `Test-FixtureFeatures` 588-649. `tools/README.md` 103행("Executables without fixture code")과 664행(결정 30)의 주장도 같은 문제다. 어긴 요구: 수용 기준 2.
   실패 방식: `hbs_text`에 `[features] extras = ["fixtures"]`가 있다. `hbs_link`는 `hbs_text = { path = "../hbs_text", features = ["extras"] }`로 의존한다(또는 `[features] default = ["hbs_text/extras"]`). `hbs_link`의 bin은 `hbs_text`의 `#[cfg(feature = "fixtures")]` 함수를 부른다. 의존 선언 검사는 `features` 목록에 글자 그대로 `fixtures`가 있을 때만 거부한다. 기본 기능 탐색은 자기 기능과 `<작업공간 의존>/fixtures` 항목만 따라가고, 의존 크레이트 쪽 기능 그래프로는 들어가지 않는다. 그래서 `layers`가 통과한다. 기본 기능 빌드에서도 `hbs_text`의 `fixtures`가 켜진다. 빌드가 성공하고 gate는 "(no fixtures)"라고 찍고 PASS한다.
   기대: 기본 기능 빌드에서 작업공간 크레이트의 `fixtures`가 켜지는 경로가 있으면 실패한다. 의존 크레이트의 다른 기능을 거치는 경로도 포함한다.

F3 [경미] `tools/README.md` 328-331행(Scans 절 "Text files"의 BOM 없는 UTF-16 문장). 어긴 요구: 수용 기준 5.
   실패 방식: 문서는 NUL이 없는 BOM 없는 UTF-16(한글만)이 UTF-8로 읽혀 `not valid UTF-8 and no byte order mark`로 실패한다고 적는다. 실제로는 그런 글 중 일부의 바이트가 유효한 UTF-8이다. 예: U+ACC3 세 글자는 `C3 AC C3 AC C3 AC`이고 U+00EC 세 글자로 읽힌다. 그런 파일은 text로 세어져 통과한다. 내용은 엉뚱한 글자로 훑어지므로 그 안의 금지 낱말은 보이지 않는다.
   기대: 이 경우에도 문서가 실제 동작과 같다.

## 기각하거나 보류한 것과 이유

- 없음. 검토가 낸 셋을 모두 받아들인다.
- 구현 에이전트의 요청 2(`Test-FixtureFeatures`를 남길지): 남긴다. 기능 없는 빌드가 뜻을 가지려면 필요하다. F2가 그 검사의 빈 곳이다.
- 구현 에이전트의 요청 3(정책 결정 29~32): 그대로 받아들인다.

## 범위

위 결함과 아래 보완만 한다. `scope.txt`는 바꾸지 않았다.

**수용 기준 3의 보완(주도 세션의 결정).** 구현 에이전트의 탐침에서, 묶음 A의 이름을 (나) 목록에 넣으면 `hbs_rpc`에서 89건이 걸렸다. `hbs_rpc`는 JSON-RPC 봉투와 MCP의 필드(`id`, `code`, `message`, `name`, `version` 등)를 자기 어휘로 쓰는 전송 계층이다. 설계 11장의 규칙 5가 말하는 전송 필드는 `hbs_wire`의 프로토콜 모양이고 봉투가 아니다. 그래서:

- (나) 목록 파일은 키 꼴 검사에서 빼는 크레이트를 적을 수 있다. `hbs_wire`는 적지 않아도 늘 빠진다.
- 빠지는 것은 그 파일에 적힌 크레이트뿐이다. 파일은 보호 경로이고 주도 세션이 채운다. 이 꾸러미는 형식과 머리 주석만 넣고, 예외에 `hbs_rpc`를 적어 둔다(이유를 주석으로 적는다).
- (가) 목록(`wire-fields.txt`)의 뜻과 예외는 그대로다: `hbs_wire` 밖 어디서나 거부한다.
- 사례: 예외에 적힌 크레이트의 키 꼴은 지나가고, 적히지 않은 크레이트의 같은 키 꼴은 실패한다.
- `tools\README.md`의 해당 절과 정책 결정에 이 예외를 적는다.

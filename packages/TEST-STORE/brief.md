# TEST-STORE 시험이 소유자의 앱 자료에 닿지 않기 (G 차선, Opus, 별도 검토)

## 문제

시험이 띄우는 진짜 `hbs.exe`는 시험이 준 임시 자리를 모르고 이 PC의 `%LOCALAPPDATA%\hbstudio`(PC 저장소 `station`, 사용자 팩 자리 `packs`)를 쓴다(`crates/hbs_cli/src/main.rs`, `hbs_files::app_places`). 꾸러미 UXR-T2가 장면 도구에서 찾았고(`packages\UXR-T2\report.md`의 목표 5와 요청 2), 코드로만 보았다.

- 소유자가 제품을 쓰는 PC에서 시험이 소유자의 허용 기록과 팩을 읽는다. 시험의 결과가 그 내용에 따라 달라질 수 있다: 지금도 「사용자 팩 자리가 비어 있어야 프로세스 시험이 선다」는 운영 규칙이 있다.
- 시험이 벤치나 팩 작업을 진짜 `hbs.exe`로 하면 소유자의 저장소에 쓸 수 있다. 그런 시험이 있는지 확인하지 않았다.

## 목표

1. 자동 시험이 소유자의 앱 자료(`%LOCALAPPDATA%`, `%APPDATA%`의 hbstudio 폴더)를 읽거나 쓰지 않는다. 제품 `hbs.exe`와 앱이 쓰는 자리는 지금과 같다.
2. 그 자리에 무엇이 있든 시험의 결과가 같다.
3. 다시 그렇게 되면 드러난다.

## 먼저 할 것

작업공간의 시험 가운데 진짜 `hbs.exe`(와 그 자리를 스스로 정하는 다른 실행 파일)를 띄우는 것을 모두 찾아, 명령마다 소유자의 자리에서 무엇을 읽고 쓰는지 코드로 가른 표를 만든다. **확인하느라 그 폴더를 열거나 목록을 보거나 쓰지 않는다.** 쓰는 시험이 있으면 그 사실을 보고의 맨 앞에 적는다.

## 필독

`AGENTS.md` 3·4·5·8·12절, `docs/interfaces/hbs_cli.md` 4절과 engine의 절, `hbs_files.md`의 앱 자리, `hbs_machine_store.md`의 자리, `hbs_testkit.md`, `crates/hbs_cli/examples/approval_session.rs`와 그것을 쓰는 `hbs_view_bench`의 시험, `crates/hbstudio/tests/support/engine.rs`, `tools/policy/layers.json`(읽기만), `tools/README.md`의 testBins.

## 지켜야 할 것

1. 제품에 새 설정, 환경 변수 읽기, 명령줄 선택, 대체 자리를 만들지 않는다(`AGENTS.md` 4절). 시험 전용인 것은 제품의 실행 파일에 들지 않는다.
2. 제품의 `hbs.exe` 자체를 보는 시험(명령줄의 해석, 끝 코드, 자리의 계산)은 지금처럼 제품을 본다. 제품을 보아야 하는데 자리를 피할 수 없는 시험이 남으면 이름과 까닭, 무엇에 닿는지를 적는다.
3. 시험을 빼거나 단언을 느슨하게 하지 않는다.

## 수용 기준

1. 위의 표. 고친 뒤 남은 것과 까닭.
2. 시험이 쓰는 엔진의 PC 저장소와 사용자 팩 자리가 worktree의 `target\` 아래임을 보는 시험이 있고, 제품의 자리로 되돌리는 변이에서 실패한다.
3. 제품의 자리 계산이 바뀌지 않았음을 보는 시험이 있다(이미 있으면 이름).
4. `hbs_cli`와 `hbstudio` 시험의 시간을 앞뒤로 재어 조건과 함께 적는다.
5. 핵심 gate PASS.

## 별도 검토의 초점

남은 시험 가운데 소유자의 자리에 닿는 길이 있는가. 제품에 시험의 길이 새로 열렸는가. 시험이 보던 것이 줄었는가.

## 추측 금지

보호 경로(`Cargo.toml`, `layers.json` 등)나 범위 밖의 파일이 필요하면 멈추고 보고한다.

## 보고

본문을 worktree의 `target\gate\report.md`에 쓰고(쓰지 못하면 마지막 메시지만) 마지막 메시지에도 낸다. 형식은 `AGENTS.md` 8절이다. 마지막 줄 `REPORT TEST-STORE <커밋> gate=PASS|FAIL`.

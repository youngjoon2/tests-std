# S3-CX 입력 한도 표, 저장 하나, import 매핑 하나, 앱 자리와 실행 입력 짓기(계약 변경, 구현 포함. N 몫)
- package: S3-CX | 단계: 3 | 차선: N

## 문제

2단계 단계 전체 검토가 3단계로 넘긴 중복과 빈틈 셋(S2-R 판정의 arch-4, arch-5, arch-7과 계약의 문제 15. 설계 16장 3.1절 넘겨받은 일 표의 세 행, N 계획 9절의 12~14행)이 남아 있고, 앱이 엔진을 띄워 실행하려면 필요한 자리 셋(N 계획 2절 14, 18행, 3.1절, views 6.1절의 R-3, R-10)이 `hbs_files`에 없다.

- **입력 크기 한도(arch-4).** `hbs_files::read_input`에 상한이 없다(`crates/hbs_files/src/input.rs:43-69`가 통째로 읽는다). 한도는 계약마다 따로다: 매니페스트 `MANIFEST_BYTES_MAX`(1 MiB), 이미지 `IMAGE_BYTES_MAX`(64 MiB), 편집기가 여는 문서 `DOCUMENT_MAX_BYTES`(2 MiB)와 줄 `LINE_MAX_BYTES`(64 KiB, ER-6, ADR 0025의 GD-15, ADR 0029의 GD-21). import, 프로필 사슬, 절차 파일, 팩이 나열한 파일, `hbstudio.toml`, 명령줄의 테스트 파일에는 한도가 없다. 그래서 3 MiB이거나 한 줄이 100 KiB인 `.hbt`를 편집기는 열지 않는데 `hbs check`는 진단을 내고 `hbs run`은 돌린다. 큰 입력은 원인이 보이는 거절 대신 통째로 메모리에 오른다(RS-5, RS-9, ST-3).
- **저장 둘(arch-5).** `hbs fmt`의 저장(`crates/hbs_cli/src/save.rs:57-105`)과 편집기의 저장(`crates/hbs_workspace/src/disk.rs:204-231`, `:301-308`)이 같은 걸음(임시 파일 `.hbs-save-<프로세스>-<n>.tmp`, 배타 생성, 쓰기와 동기화, 교체, 실패 때 지우고 남은 파일을 보고)을 따로 구현한다. 한쪽만 고치면 같은 파일 상태에서 두 저장이 다르게 끝난다(ER-7, WU-10, AGENTS 10절). 임시 파일 이름은 한 프로세스의 쓰기끼리 겹치지 않아야 한다(arch-6. 편집기 쪽은 S2-RF-G가 `crates/hbs_workspace/src/temporary.rs`로 고쳤다, `hbs_workspace.md` 27.42절의 1).
- **import 매핑과 사슬 복호 둘(arch-7).** `ImportRead`를 `hbs_plan::ImportSource`로 옮기는 일(`crates/hbs_cli/src/loader.rs:1111-1131`, `crates/hbs_workspace/src/beside.rs:174-189`)과 프로필 사슬을 층마다 복호하는 일(`loader.rs:1184-1229`, `crates/hbs_workspace/src/derived.rs:156-208`)이 두 크레이트에 따로 있다. 둘은 이미 다르다: 사슬의 한 층이 복호되지 않으면 명령줄은 그 층에서 멈춰 뒤 층의 진단을 보이지 않고, 작업공간은 모든 층을 복호해 층마다 진단을 보인다. 같은 저장된 파일에서 `hbs check`와 편집기의 진단 목록이 다르다.
- **앱 자리와 실행 입력(CX-d).** 앱이 엔진 실행 파일을 찾는 자리(`<설치>\hbs.exe`, `hbstudio.exe` 옆, OD-53), 앱의 기본 기록 폴더 `<P>\.hbstudio\runs`(OD-51, 설계 16장 3.9 #38), 엔진이 견주는 실행 입력 다이제스트의 입력(`RunInputs`)을 `hbs_cli`와 같게 짓는 함수(OD-83, HB-20)가 없다. `run_inputs_digest`는 있지만(V-f) 어느 파일을 어느 목록에 어떤 차례로 넣는지는 계약 50의 규칙이고 `hbs_cli`의 `src/run_inputs.rs`에만 있다. 앱이 그 규칙을 다시 지으면 HB-20의 견줌이 두 구현을 견준다(T-7).

## 목표

N 계획 4절 "계약 변경 S3-CX"와 7.2절의 S3-CX 행이 이 가지에 있다. 계약 23·26(`hbs_files`)과 계약 50(`hbs_cli`)을 바꾸고 구현과 문서까지 하는 계약 변경이다(S2-CX 전례). **N 몫만이다**(N OD-4 (a), G OD-5 (a), views R-9): `hbs_files`에 새 표면을 더하고 `hbs_cli`가 그것으로 바꾼다. `hbs_workspace`의 채택과 `hbs_workspace.md`의 문장은 G 행 d1과 S3-GW2의 것이고, 그때까지 G에 옛 구현이 남는 것은 W-1이 받아들인다(N 계획 2절 10행, 2단계 S2-N16a·b 전례).

끝났을 때 크레이트 밖에서 보이는 것:

- `hbs_files`에 파일 종류마다의 입력 한도 표 하나가 있고, `hbs check`, `hbs plan`, `hbs run`, `hbs fmt`가 읽는 입력이 그 표로 거부된다.
- 파일 하나를 바꾸는 저장이 `hbs_files`의 함수 하나이고 `hbs fmt`가 그것으로 저장한다.
- import 하나의 답을 계획의 읽개 답으로 옮기는 것과 프로필 사슬을 층마다 복호하는 것이 N 함수 하나씩이고 `hbs_cli`의 적재기가 그것을 부른다. 사슬의 한 층이 깨져도 다른 층의 진단이 보인다(OD-4의 둘째 물음 (i): 작업공간의 답이 기준).
- `hbs_files`가 엔진 실행 파일의 자리와 프로젝트의 기록 폴더 자리를 주고, `RunInputs`를 계약 50의 규칙대로 짓는 함수를 `hbs run`이 부른다. 해시한 글의 손 기준 하나가 `fixtures/s3/digests/`에 있다.
- `hbs_cli`에 저장, import 매핑, 사슬 복호, `RunInputs` 짓기의 따로 된 구현이 남지 않는다(AGENTS 10절).
- 1·2단계의 시험 기대와 기준 바이트가 그대로다.

## 필독

- N 계획 `D:\hbstudio-wt\coord\packages\S3-C\plan.md`: 0.2절(W-1, W-2, W-3, W-6), 0.4절의 T-5, T-7, T-13, T-14, 2절의 10, 14, 18, 31행, 3.1절의 "엔진 실행 파일의 자리", "기록 폴더의 자리", "실행 입력" 행, 4절의 "계약 변경 S3-CX", 7.2절 머리의 공통 수용, S3-CX 행, 범위 요지의 `# S3-CX`, 그 아래 문서 차례, 7.3절의 걸음 2와 "곁에 도는 꾸러미의 겹침", 8절의 views R-3, R-9, R-10 행과 "G가 가정해도 되는 것", 9절의 12, 13, 14, 21행, 10절의 OD-4, OD-51, OD-53, OD-83, 11절의 L-4.
- 부록 1 `D:\hbstudio-wt\coord\packages\S3-C\part-engine.md`: 1.8절, 4절의 "S3-CX". 이 부록 3.4절의 차선(gpui worktree 하나)과 차례(S3-CX 다음 S3-CS)는 N 계획 2절 10행과 31행이 바꿨다.
- G 계획 `D:\hbstudio-wt\coord\packages\S3-CG\plan.md`(읽기만): 2절의 D-6, D-7, D-8, D-22, 3절의 "엔진 자리", "실행 입력과 그 다이제스트", "기록 폴더 자리" 행, 4.8절의 바꾼 것 2, 3, 4, 6, 10절의 OD-5, OD-6, OD-7. 부록 `D:\hbstudio-wt\coord\packages\S3-CG\part-views.md`(읽기만): 1.6절의 동작 3, 4, 6, 6.1절의 R-3, R-9, R-10 행.
- `D:\hbstudio-wt\coord\packages\S3-C\step0.md`: 2.5절, 4절의 "S3-CX", 1.3절의 C5. 계획과 Step 0이 다르면 Step 0이 맞다.
- `D:\hbstudio-wt\coord\packages\S3-C\decisions.md`: 1절, 3절, 4절의 1과 12, 6절의 1.
- `D:\hbstudio-wt\coord\packages\S2-R\review.md`의 arch-4, arch-5, arch-6, arch-7과 계약의 문제 15. 같은 폴더 `decisions.md`의 그 행들.
- `docs/adr/0032-stage-3-contract-decisions.md`의 A(특히 2). ADR 0025의 GD-15, ADR 0029.
- 설계 16장 3.1절 넘겨받은 일 표의 세 행(입력 크기 한도, 저장 구현, import 매핑), 3.9 #38.
- 계약 문서: `hbs_files.md` 1, 4, 7, 9, 14, 17, 18, 19, 22, 23, 25, 29, 30절. `hbs_cli.md` 4절, 8.2절, 19절(특히 19.2, 19.3, 19.8), 20.4절(A1~A12와 그 아래 글머리), 20.8절, 20.9절, 20.10절, 20.12~20.15절. 읽기만: `hbs_workspace.md` 3.7절, 27.27절, 27.40절의 3과 7, 27.42절의 1. `hbs_run_store.md` 3절. `hbs_plan.md`의 `close_imports`와 `ImportSource` 절.
- `fixtures/README.md`: 규칙 1~8, 2단계 절의 "다이제스트 파일의 두 꼴", base에서 S3-CS가 쓴 3단계 절의 머리.
- `docs/architecture/quality-rules.md`의 ER-6, ER-7, WU-10, RS-5, RS-9, ST-3, HB-20, TS-1, TS-5, TS-16, FX-2. `tools/README.md`의 "Fixture paths".

## 행

행은 넷이고 행마다 커밋 하나, 차례는 CX-a, CX-b, CX-c, CX-d다. 한 작성자가 차례로 쓴다. 네 행은 한 번에 병합된다(병합 단위는 꾸러미 전체 하나). 핵심 gate는 마지막 행의 커밋에서 통과해야 한다. 별도 검토는 마지막 행 뒤에 꾸러미 전체를 보는 하나다.

| 행 | 몫 | 근거 |
|---|---|---|
| CX-a | 입력 한도 표. `hbs_cli`의 채택: 적재기(A1, A2, A4~A9)와 `hbs fmt`의 읽기 | 부록 1 1.8절 행 CX-a, N 계획 9절 12행 |
| CX-b | 저장 함수 하나. `hbs_cli`의 채택: `hbs fmt`의 저장 | 부록 1 1.8절 행 CX-b, 9절 13행 |
| CX-c | import 매핑 함수 하나와 사슬 복호 함수 하나. `hbs_cli`의 채택: 적재기의 A4, A7, A8 | 부록 1 1.8절 행 CX-c, 9절 14행, OD-4 (i) |
| CX-d | 엔진 실행 파일의 자리, 기록 폴더 자리 함수, `RunInputs`를 짓는 함수와 해시한 글의 손 기준. `hbs_cli`의 채택: A12 | N 계획 4절의 "더한 것", 2절 14·18행, OD-51, OD-53, OD-83 |

- 문서(`hbs_files.md`의 새 절, `hbs_cli.md`의 채택 문장)는 행마다 그 행의 몫을 쓴다.
- 행 CX-b가 고른 저장 함수의 이름은 계약 51의 문서(같은 걸음의 S3-C1 행 g, "S3-CX의 저장 함수 하나를 이름으로 가리킨다")와 S3-N3이 쓴다. 보고서의 "리드에게 요청" 맨 앞에 그 이름을 적는다.

## 계약과 접점

- **성격.** 병합된 계약 23·26(`hbs_files.md`)과 계약 50(`hbs_cli.md`)을 바꾸고 본문과 문서까지 쓰는 계약 변경 꾸러미다(S2-CX 전례). 이 꾸러미가 더한 표면에는 `NotInThisStage`가 없다. G 행 d1의 base에 이 꾸러미가 있다(G 계획 7.1절): G의 채택이 쓸 표면이다.
- **base에 있어야 하는 것.** S3-C0(비계), S3-D0과 ADR 0032의 승인, S3-CS(같은 `hbs_files`·`hbs_cli` 파일을 먼저 고쳤다: 사용자 팩 자리와 `app_places`, 제품 팩 확인, 적재기, 다시 낸 `fixtures/s2/digests/runs.txt`. 그 base에 S3-CB가 있다). 하나라도 없으면 시작하지 말고 멈추고 보고한다. 차례 S3-CS 다음 S3-CX는 Step 0 2.5절이 확인했다: CX-c (i)과 CX-d는 1·2단계 기준 바이트를 바꾸지 않는다.
- **더하기만(N OD-4 (a), G OD-5 (a), views R-9).** 새 함수와 표를 더한다. G 크레이트와 곁의 꾸러미가 이름 부르는 `hbs_files`의 기존 표면은 모양(타입, 갈래, 필드, 시그니처)을 바꾸지 않는다. 기존 함수의 보이는 동작이 바뀌면 그 사실과 그 함수를 부르는 G의 자리를 문서와 보고서에 적는다. G의 옛 구현(저장, import 매핑, 사슬 복호, 문서 한도)은 이 꾸러미 뒤에도 남는다.
- **모양 바뀜(W-3)의 사실.** 줄 번호는 `b1900cc` 기준이다. S3-CS가 같은 파일을 고쳤으므로 base에서 다시 찾아 보고서에 적는다.
  - `hbs_files::InputError`는 `#[non_exhaustive]`가 아니다. 빠짐없는 `match`는 `crates/hbs_cli/src/text.rs:79-92`(같은 걸음에 S3-C2a 행 r1이 고치는 파일), `crates/hbs_cli/src/loader.rs:606-611`, `:645-650`, `:1251-1257`, `crates/hbs_simhost/src/start.rs:212-225`(같은 걸음에 S3-C1이 고치는 크레이트)다.
  - `ImportRead`도 아니다. 빠짐없는 `match`는 `crates/hbs_cli/src/loader.rs:1115-1131`과 `crates/hbs_workspace/src/beside.rs:174-187`(G)이다.
  - `ChainError`도 아니다. 빠짐없는 `match`는 `crates/hbs_cli/src/load_text.rs:108-170`이다. G가 그 값을 짓는 자리는 `crates/hbs_workspace/src/derived.rs:186`, `:228-236`이다.
  - `AppPlaces`(`crates/hbs_files/src/places.rs:51`)도 아니다. 다른 크레이트의 리터럴은 `crates/hbs_workspace/src/folders.rs:97-102`(G의 시험 모듈)다. S3-CS가 사용자 팩 자리를 어떤 꼴로 더했는지 base에서 본다(판정 4절의 12).
  - `RunInputs`(`crates/hbs_files/src/digests.rs:60`, `Copy`)도 아니다. 리터럴은 `crates/hbs_cli/src/run_inputs.rs:255`, `crates/hbs_cli/tests/run_digests/mod.rs:365`, `crates/hbs_files/tests/digests/mod.rs:20`, `tests/registry_digests/mod.rs`의 여섯(82~239행)이다. 그 함수를 부르는 `crates/hbs_cli/src/run.rs:96`은 S3-C2a 행 r1의 파일이다.
  - 거부를 실을 수 있는 다른 크레이트의 타입: `hbs_plan::ImportSource`(`crates/hbs_plan/src/closure.rs:24`, non_exhaustive 아님. `hbs_plan`은 같은 걸음의 S3-C4가 가진다), `hbs_catalog::PartProblem`(`crates/hbs_catalog/src/parts.rs:117`. 팩이 나열한 파일의 읽기 실패가 여기로 간다, `crates/hbs_files/src/load.rs:250-278`).
- **간선.** base의 `crates/hbs_files/Cargo.toml`은 `hbs_text`, `hbs_schema`, `hbs_catalog`, `hbs_bench`(그리고 `toml_edit`, `sha2`, `windows`)에 의존하고 `hbs_plan`에는 의존하지 않는다. 계층 정책은 그 간선을 허용하지만(`layers.json`의 `hbs_files`는 `@pure_data`) S3-C0의 간선 표에 없다. 이 꾸러미는 매니페스트, `Cargo.lock`, `tools/policy/`를 고치지 않는다(T-13, ADR 0032 A의 2). 추측 금지의 1을 본다.
- **합칠 두 구현과 기준 답**(G 쪽은 읽기만).
  - 한도: `crates/hbs_workspace/src/documents.rs:21`, `:28`(두 상수)과 ER-6의 셈법(줄의 길이는 줄바꿈과 1번 줄의 BOM을 뺀 내용의 바이트, 크기는 바이트를 읽기 전에, 줄은 UTF-8을 본 뒤에). 읽는 자리: `crates/hbs_files/src/input.rs:43-69`, `import.rs:88`, `load.rs:265`, `chain.rs:85`, `crates/hbs_cli/src/loader.rs:405`, `:433`, `:615`, `:654`, `:1241`, `crates/hbs_cli/src/fmt.rs:68`. 이미 있는 한도는 `crates/hbs_files/src/discover.rs:17`, `src/image.rs:15`다.
  - 저장: `hbs_cli.md` 19.2절의 2(읽은 바이트와 같을 때만 쓰고, 없어진 파일은 쓰지 않는다)와 `hbs_workspace.md` 3.7절의 4~5(마지막으로 읽었거나 쓴 바이트와 견주고, 없는 파일은 새로 쓰고, 바뀌었으면 그때의 판을 알린다). 비교의 기준만 다르다(S2-R arch-5). `hbs_machine_store`(S3-N3)도 이 함수로 쓴다.
  - 사슬: 기준은 작업공간의 답이다(OD-4 (i)): `hbs_workspace.md` 27.40절의 3과 `derived.rs:156-208`. 모든 층을 복호하고, 진단이 있는 파일마다 그 진단, 풀이의 진단은 잎의 것, 경고뿐인 프로필은 쓴다.
  - import: `hbs_cli.md` 20.4절 A7(경로의 글과 바이트와 다이제스트, 나머지는 같은 이름의 갈래)과 `beside.rs:174-187`.
- **한도의 값.** 표의 테스트 파일 종류는 편집기의 두 한도와 같고(2 MiB = 2 097 152바이트, 64 KiB = 65 536바이트) 줄은 ER-6의 셈법으로 센다. 표가 매니페스트와 이미지에 `MANIFEST_BYTES_MAX`, `IMAGE_BYTES_MAX`와 다른 값을 주지 않는다. 그 밖의 값은 작성자가 정하고 이유를 `hbs_files.md`에 적는다(T-14, ST-3). 상한은 코드 상수다(RS-5). 넘는 입력은 거부하고 자르지 않는다.
- **자리의 꼴.** 엔진 실행 파일의 자리는 실행 파일 옆의 `hbs.exe`다(`hbs_cli.md` 4절의 설치 배치, `hbs_files.md` 30절의 `product_packs`와 같은 꼴, G 계획 D-7). 기록 폴더 자리는 `project_pack_place`(18절) 곁의 `<P>\.hbstudio\runs`다(G 계획 D-8, N OD-51 (a)). 둘 다 경로를 짓기만 한다: 엔진이 없을 때의 `쓸 수 없음(이유)`(OD-53)는 엔진을 띄우는 쪽의 것이고, 기록 폴더는 엔진의 기록 저장소가 만든다(`hbs_run_store.md` 3절, views 1.6절 동작 4). git에서 빼는 줄은 4단계다.
- **실행 입력의 규칙.** `hbs_cli.md` 20.4절 A12, 20.8절의 `inputs` 차례, `hbs_files.md` 29.3절의 줄이다. 기준은 base의 `fixtures/s2/digests/runs.txt`의 `run <id>` 블록(S3-CS가 다시 낸 열일곱)이다. 앱은 분석이 읽은 바이트로 이 함수를 부른다(views 1.6절 동작 3).
- **손으로 쓴다(W-6, TS-5, `fixtures/README.md` 규칙 2).** 해시한 글의 손 기준은 크레이트를 넘는다(`hbs_cli`의 시험과 G의 S3-GW2가 읽는다, views 1.6절의 "손으로 쓴 기준"). 꼴은 "다이제스트 파일의 두 꼴"의 해시한 글의 블록이고 판 줄은 `hbs-digests 1`이다. 값은 두 독립 도구(`sha256sum`, `Get-FileHash -Algorithm SHA256`)로 따로 계산하고 시험 대상 코드가 낸 값을 옮기지 않는다. 3단계 기준이므로 S3-CS 뒤의 바이트로 쓴다(T-6). `fixtures/README.md`의 3단계 절에 그 파일의 줄 하나를 더한다(S3-CS가 쓴 소절 머리 아홉에는 이 파일의 자리가 없다). 다른 소절의 본문은 고치지 않는다.
- **철자와 글.** 새 함수, 타입, 표, 파일의 이름은 작성자가 정하고 이유를 문서에 적는다(T-14). 옛 어휘(`tools/policy/names.json`)를 쓰지 않는다. 새로 보이는 글(한도를 넘은 입력)은 `hbs_cli.md`의 글 표(8.2절, 19.8절, 20.9절)에 고정 꼴로 쓴다.
- **장비와 자리.** 시험은 COM, HID, 벤더 DLL, 네트워크를 열지 않는다. 이 꾸러미는 TCP를 쓰지 않는다(N 계획 L-4의 허용 목록 밖). 시험은 이 PC의 `%LOCALAPPDATA%\hbstudio\`와 `%APPDATA%\hbstudio\` 아래에 쓰지 않는다. 스크래치는 이 worktree의 `target\` 아래이고 이름에 한글과 공백을 둔다. 자리를 다루는 시험은 지은 경로로 꼴만 보고, 이 PC의 값을 단언하거나 실패 글에 찍지 않는다(`hbs_files.md` 30절, S2-R private-1). 자리를 고르는 선택, 환경 변수 읽기, 설정, 대체 자리는 없다(T-5, AGENTS 4절).
- **곁의 꾸러미.** 같은 걸음에 다른 worktree에서 S3-C1(`crates/hbs_rpc`, `crates/hbs_testkit`, `crates/hbs_sim`, `crates/hbs_simhost`, `crates/hbs_machine_store`, `crates/hbs_cli/src/link.rs`, `docs/spec/ux.md`), S3-C2a(`crates/hbs_wire`, `crates/hbs_record`, `crates/hbs_run_store`, `crates/hbs_engine_client`, `crates/hbs_cli/src/run.rs`, `src/output.rs`, `src/text.rs`), S3-C4(`crates/hbs_text`, `crates/hbs_plan`, `crates/hbs_debug`), G의 S3-CGa(`crates/hbs_shell`, `crates/hbs_view_steps`, `crates/hbs_view_command`, `crates/hbs_workspace`, `hbstudio`의 자리)가 돈다(N 계획 7.2절의 범위 요지, G 계획 7.1절. 정확한 범위는 그 지시서다). 이 꾸러미는 그 경로를 고치지 않는다. 그 가운데 `hbs_run_store`, `hbs_simhost`, `hbs_machine_store`는 시험만 돌린다(범위 파일의 `crate`).
- **고칠 파일.** 정확한 경로는 `scope.txt`다. `hbs_cli`는 W-3 맞춤과 채택의 정확한 파일만 가진다(N 계획 7.2절의 범위 꼴). 목록 밖을 고쳐야 하면 멈추고 보고한다.

## 범위 밖

- `hbs_workspace`의 채택(저장, 문서 곁 import 매핑, 사슬 복호, 한도 표, 엔진 자리, 기록 폴더, 실행 입력)과 `hbs_workspace.md`의 문장: G 행 d1과 S3-GW2(G OD-5, OD-6, OD-7). 엔진이 없을 때 앱의 `쓸 수 없음(이유)`와 `AppInputs`의 엔진 자리: G 행 d2, S3-G5b.
- `hbs_simhost`가 표를 쓰는 일: 계획에 없다. 필요해 보이면 보고한다.
- PC 단위 저장의 파일과 그 읽기·쓰기(이 함수와 표를 쓰는 것): S3-C1 행 g(계약 51), S3-N3.
- 기술 파일, 벡터, 템플릿의 한도 줄: 그 파일 종류를 들이는 S3-C3a 행 d(N 계획 4절의 CX-a 문장, 9절 12행). `kind_of`의 새 갈래도 그 행이다.
- 팩 그룹 파일 고르기를 `hbs_plan`의 함수로 바꾸는 일: S3-N6(S3-C4 p, S3-N9p 뒤).
- `.hbstudio\runs`를 git에서 빼는 줄: 4단계.
- 매니페스트, `Cargo.lock`, `tools/`(T-13). 설계, ADR, `quality-rules.md`(ER-6가 문서 한도를 `hbs_workspace`의 상수로 적는 글 포함), `ux.md`: 주도 세션.
- `crates/hbs_cli/src/text.rs`, `src/run.rs`, `src/output.rs`(S3-C2a 행 r1), `src/link.rs`(S3-C1 행 b), `crates/hbs_simhost/**`, `crates/hbs_plan/**`, `crates/hbs_catalog/**`, G 크레이트 전부.

## 수용 기준

1. **표(CX-a).** `hbs_files`에 입력 한도 표 하나가 있다. 부록 1 1.8절 행 CX-a의 파일 종류 열둘(테스트, import, 절차, DUT 프로필 층, 시뮬레이션 모델, 벤치, 프로젝트, 매니페스트, 타입 파일, 명령 파일, 이미지, PC 단위 저장 파일)마다 바이트 상한과 줄 상한(줄이 뜻이 없는 종류는 그렇다고 적힌 값)이 코드 상수로 있고, 시험이 그 값을 `hbs_files.md`의 표에서 손으로 옮긴 값과 견준다. 테스트 파일의 두 값은 2 097 152바이트와 65 536바이트이고, 매니페스트와 이미지의 바이트 상한은 `MANIFEST_BYTES_MAX`, `IMAGE_BYTES_MAX`와 같다.
2. **명령줄의 거부(CX-a).** `hbs check`, `hbs plan`, `hbs run`이 읽는 입력(테스트 파일, `hbstudio.toml`, 실행 프로필과 목록 프로필의 사슬의 층, 모델, 절차 파일, import한 파일, 팩이 나열한 파일, 이미지)과 `hbs fmt`가 읽는 테스트 파일마다, 그 종류의 바이트 상한보다 한 바이트 큰 파일은 그 파일, 크기, 한도를 든 글로 거부되고, 상한과 같은 크기의 파일은 읽힌다. 줄 상한도 같다: 넘은 첫 줄의 번호, 그 길이, 한도를 든 글이다. 적재를 멈추는 입력이면 종료 2이고 실행 폴더가 없으며, 진단이나 레지스트리 문제나 목록 프로필의 `NotLoaded`로 보이는 입력이면 그 자리에서 보인다. 한도를 넘고 UTF-8도 아닌 테스트 파일은 크기의 글이다(ER-6의 차례).
3. **저장 하나(CX-b).** `hbs fmt`의 저장이 `hbs_files`의 저장 함수 하나로 한다. 같은 대상 상태(읽은 그대로, 읽은 뒤 바뀜, 없어짐, 다른 프로그램이 공유 없이 연 파일, 읽기 전용 속성)에서 `hbs fmt`의 답(19.3절의 코드, 19.8절의 줄)이 그 함수의 답과 맞는다는 시험이 있다. 실패한 저장은 대상의 옛 바이트를 남기고 반쯤 쓴 파일과 임시 파일을 남기지 않으며, 지우지 못했으면 남은 파일의 이름과 둘째 원인을 든다(ER-7, WU-10). 1·2단계의 `hbs fmt` 시험이 기대를 바꾸지 않고 통과한다.
4. **임시 파일의 이름(CX-b, arch-6).** 임시 파일은 대상 옆의 `.hbs-save-<프로세스>-<n>.tmp` 꼴이다(ER-7). 한 프로세스에서 같은 폴더에 두 저장을 하면 둘 다 성공한다: 앞선 실패가 임시 파일을 남긴 뒤에도 뒤의 저장이 그 이름을 쓰지 않는다.
5. **저장의 세 부르는 쪽(CX-b).** `hbs_files.md`가 그 함수가 `hbs fmt`(읽은 바이트와 같을 때만, 없어진 파일은 쓰지 않음), 편집기 저장(`hbs_workspace.md` 3.7절의 4), PC 단위 저장(S3-N3)의 요구를 어떻게 받는지 사례 표로 적고, 명령줄 쪽 사례마다 시험이 있다.
6. **import 매핑 하나(CX-c).** `read_import`의 답을 계획의 읽개 답(`hbs_plan::ImportSource`)으로 옮기는 것이 N 차선 함수 하나다. `ImportRead`의 갈래마다(`File`, `Missing`, `CaseMismatch`, `NotText`, `PathForm`, `Unreadable`) 그 답이 `hbs_cli.md` 20.4절 A7과 `crates/hbs_workspace/src/beside.rs:174-187`의 지금 답과 같다는 시험이 있다. `hbs_cli`의 적재기가 그것을 부르고 A7의 기대(계획의 진단, 기록 머리의 `inputs`, 실행 입력 다이제스트)가 그대로다.
7. **사슬 복호 하나(CX-c, OD-4 (i)).** 프로필 사슬을 층마다 복호하는 것이 N 차선 함수 하나다(층마다 `decode_dut_layer`, 그다음 `resolve_profile`. `hbs_cli.md` 20.4절 A4). 사슬의 한 층이 복호되지 않아도 다른 모든 층을 복호해 진단이 있는 파일마다 그 진단을 낸다. 손으로 쓴 사례(가운데 층이 깨짐, 잎이 깨짐, 두 층이 깨짐, 풀이의 오류, 경고뿐)마다 그 답이 `hbs_workspace.md` 27.40절의 3이 적은 작업공간의 답과 같다. `hbs check`는 가운데 층이 깨진 사슬에서 모든 층의 진단을 7.3절의 진단 줄로 쓰고 종료 2로 멈춘다. 진단 없이 복호되는 사슬과 목록 프로필(A8)의 출력은 그대로다.
8. **엔진 실행 파일의 자리(CX-d, OD-53).** `hbs_files`가 실행 파일 경로(예: `C:\EXAMPLE\install\hbstudio.exe`)에 대해 그 옆의 `hbs.exe`(`C:\EXAMPLE\install\hbs.exe`)를 엔진 실행 파일의 자리로 준다. 파일이 있는지 보지 않고 짓기만 하며, 앱 폴더를 얻지 못해도 지어진다(30절의 `product_packs`와 같다). 같은 실행 파일 경로에 같은 답이다.
9. **기록 폴더 자리(CX-d, OD-51).** 지은 절대 경로 폴더 `P`에 대해 기록 폴더 자리 함수가 `<P>\.hbstudio\runs`를 준다. 폴더를 만들거나 찾아보지 않는다. 프로젝트 파일이 없을 때의 `P`(연 폴더, G OD-21)를 누가 고르는지 `hbs_files.md`가 적는다.
10. **실행 입력 짓기(CX-d, OD-83).** `RunInputs`를 계약 50의 규칙대로 짓는 함수 하나가 `hbs_files`에 있고 `hbs run`(A12)이 그것을 부른다. base의 `runs.txt`의 `run <id>` 블록마다, 그 실행이 읽는 파일로 그 함수가 지은 실행 입력 다이제스트가 그 블록의 값과 같다. `hbs run`이 쓰는 기록 머리의 `input_digest`는 그대로다. `fixtures/s3/digests/`의 해시한 글의 손 기준 하나(`runs.txt`의 블록에 없는 `import` 줄을 담은 실행)를 그 함수가 같은 값으로 내고, 그 파일의 자기 시험(판 줄, 블록의 값이 해시한 글의 SHA-256)이 있다.
11. **기대는 그대로.** 1·2단계의 모든 시험(`hbs_files`, `hbs_cli`, 범위 파일의 `crate` 크레이트)이 기대를 바꾸지 않고 통과한다. 바뀐 출력은 수용 2의 거부와 수용 7의 깨진 사슬 출력뿐이다(1·2단계의 입력은 모두 한도 아래이고, 깨진 사슬의 출력은 기준에도 시험에도 없다, Step 0 2.5절). 그 밖에서 기대가 바뀌어야 하면 고치지 않고 발견으로 보고한다. 1·2단계 기준 파일의 바이트가 그대로다.
12. **G와 곁의 꾸러미.** 이 가지는 범위 파일 밖을 바꾸지 않는다. 주도 세션의 전체 gate에서 G 크레이트가 고치지 않은 채 컴파일되고 시험이 통과한다.
13. **문서.** `hbs_files.md`의 새 절이 넷의 표면, 표의 값과 그 이유, 보장, 호출자가 가정하면 안 되는 것, 사례 표, 출처를 적는다. "파일을 쓰지 않는다"는 지금의 보장(문서 머리의 "하지 않는 일", 7절의 6, 25.1절의 1)과 29.3절, 30절을 바뀐 표면에 맞춘다. `hbs_cli.md`의 19.2절, 20.4절(바뀐 행과 그 아래 "읽는 것"), 20.8절, 8.2·19.8·20.9절의 새 글, 20.10절이 바뀐 동작을 적는다. `fixtures/README.md`에 새 손 기준의 줄이 있다.
14. **gate.** 핵심 gate가 통과한다(범위 파일의 `crate` 크레이트 포함). 주도 세션의 전체 gate가 통과한다.

## 추측 금지

설계와 계약이 정하지 않은 것을 만나면 지어내지 않고 보고한다. 이 꾸러미에서 만날 것:

1. **간선.** import 매핑 함수(수용 6)가 `hbs_plan::ImportSource`를 이름 부르려면 `hbs_files` → `hbs_plan` 간선이 있어야 하는데 base의 매니페스트에 없다(계약과 접점의 "간선"). base에도 없으면 매니페스트와 lock을 고치지 않고, 그 행을 시작하기 전에 멈추고 보고한다(ADR 0032 A의 2: 주도 세션이 다음 잠금 자리를 정한다). 다른 크레이트에 같은 함수를 두거나 매핑을 둘로 두어 넘기지 않는다.
2. **거부를 싣는 자리.** 한도를 넘은 입력의 거부를 범위 밖 타입의 새 갈래(`hbs_plan::ImportSource`, `hbs_catalog::PartProblem`)로만 보일 수 있거나, 그 거부가 곁의 꾸러미나 G가 가진 파일의 빠짐없는 `match`를 깨는 모양 바뀜(계약과 접점의 W-3 목록: `text.rs`, `start.rs`, `beside.rs`, `folders.rs`)을 요구하면 고치지 않고 보고한다. 기존 갈래의 글 칸(`detail` 같은 것)에 싣는다면 그 판단과 이유를 보고서에 적는다(크기와 한도가 글에 보여야 한다).
3. **한도의 값.** 테스트 파일 밖 종류의 값, 줄이 뜻이 없는 종류(이미지)의 줄 상한, PC 단위 저장 파일의 값은 작성자가 정하고 이유를 적는다(T-14). PC 단위 저장 파일의 꼴은 같은 걸음의 계약 51(S3-C1 행 g)이 정하므로 그 꼴에 기대는 값이 필요하면 보고한다. 테스트 파일 밖의 `.hbt` 종류(import, 절차, 명령 파일)가 편집기의 두 한도와 같아야 하는지 읽기가 갈리면 정하지 않고 보고한다. 표에 부록의 열둘 밖의 종류(설정 파일, UI 상태 파일)를 더할지는 정하지 않는다.
4. **저장의 두 비교 기준.** 편집기 저장의 비교(마지막으로 읽었거나 쓴 바이트, 없는 파일은 새로 씀, 바뀌었을 때 그때의 판)를 G의 타입 없이 함수 하나가 받을 수 없으면 보고한다. `hbs_cli.md` 19.2절의 임시 파일 번호("그 호출이 시작한 저장의 차례")가 바뀌면 그 문장을 고치고 이유를 적는다.
5. **잠긴 대상과 읽기 전용 대상을 시험이 만드는 수단.** 시험 코드 안의 표준 라이브러리나 이미 쓰는 `windows` 기능으로 만든다. `.cmd`·`.bat`과 셸 명령은 쓰지 않는다(AGENTS 4절). 만들지 못한 시험이 말없이 통과하는 길을 두지 않는다. 쓸 수단이 없으면 보고한다.
6. **사슬이 깨졌을 때의 멈춤 글.** 모든 층을 복호한 뒤 `hbs check`의 멈춤 글(8.2절의 `Decode` 행)이 어느 파일을 이름 짓는지는 계약에 없다. 작성자가 정해 `hbs_cli.md`에 적고 이유를 보고한다. 작업공간의 답과 다른 진단 목록이 필요해지면 보고한다.
7. **기록 폴더의 `P`.** 프로젝트 파일이 없을 때 연 폴더를 `P`로 고르는 일을 함수가 할지 부르는 쪽이 할지는 G OD-21이 "고름은 계약 36"으로 적었다. 함수가 하면 `find_project`(18절, 파일의 경로를 받는다)와 연 폴더의 관계를 지어내지 말고 문서에 적거나 보고한다.
8. **엔진 자리의 표면.** 엔진 실행 파일의 자리를 더하는 꼴이 G가 짓는 리터럴(`crates/hbs_workspace/src/folders.rs`의 `hbs_files::AppPlaces`)을 깨면 G 파일을 고치지 않고 보고한다.
9. **새 글.** 한도를 넘은 입력의 글은 `hbs_cli.md`의 글 표에 고정 꼴(`쓸 수 없음(이유)`, 7.3절과 8.2절의 줄 꼴)로 설계의 낱말에서 새 뜻 없이 쓴다. `ux.md` 3절에 없는 상태 문구가 필요하면 짓지 않고 보고한다(T-14).
10. **범위 밖의 깨짐.** 표, 저장, 매핑, 사슬 복호, 실행 입력 짓기 때문에 목록 밖의 시험이나 크레이트(`hbs_simhost`, `hbs_run_store`, `hbs_machine_store`, `hbs_driver_std`, G, `crates/hbs_cli/src/text.rs`·`run.rs`)가 깨지거나 고쳐야 하면 고치지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-CX\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 보고서에 더 적을 것: 행마다의 커밋. 고친 파일을 크레이트마다. base에서 다시 찾은 W-3 자리(줄 번호). 더한 표면의 이름과 그 이유, 표의 값과 그 이유. 기존 함수의 보이는 동작이 바뀐 곳과 그것을 부르는 G의 자리. 손 기준의 다이제스트를 계산한 명령(두 도구). 기대를 바꾼 시험마다 근거(수용 11의 어느 칸인지). 추측 금지에서 정하거나 남긴 것. "리드에게 요청"의 맨 앞에 저장 함수의 이름(계약 51과 S3-N3이 쓴다)과, `quality-rules.md` ER-6이나 설계 11장의 `hbs_files` 행처럼 이 꾸러미 뒤에 사실이 아니게 된 글.
- 이 꾸러미에는 별도 검토가 하나 있다(`hbs_cli`, ADR 0026 결정 1, N 계획 7.2절). 검토가 볼 초점: 한도는 코드 상수이고 넘는 입력은 크기와 한도를 든 글로 거부되며 자르거나 일부만 읽지 않는다. 저장이 반쯤 쓴 파일을 남기지 않고 임시 파일 이름이 한 프로세스 안에서 겹치지 않는다. 저장, import 매핑, 사슬 복호, `RunInputs` 짓기가 `hbs_cli`에 따로 남지 않는다. 기대가 수용 11 밖에서 바뀌지 않았다. 손 기준이 손 계산이다. 시험이 이 PC의 앱 데이터 자리에 쓰지 않고 그 값을 찍지 않는다. G와 곁의 꾸러미 파일이 그대로다.
- 핵심 gate 밖에 더 돌릴 검사는 없다. 전체 gate는 주도 세션이 돌린다.

## 주도 세션의 결정 (띄우기 전, 앞의 글보다 앞선다)

`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 8절. 이 꾸러미에 닿는 것:

1. **N 차례.** 겹치는 경로(`crates/hbs_cli/src/link.rs`, `text.rs`, `hbs_simhost`의 파일)는 차례로 푼다.
   - S3-C1 1부(b, c, d): base에 S3-C0, S3-CS.
   - S3-C2a(a2, r1, a3): base에 S3-C1 1부. a2가 `Method`, `SafeChannel`, `Initialized`, `WireError`, `StoreError`를 넓혀 깨지는 하류 자리(`hbs_simhost`, `hbs_cli`의 `link.rs` 시험 모듈, `why.rs`, `text.rs`)는 S3-C2a의 범위다.
   - S3-CX: base에 S3-C2a와 S3-C4p. `crates/hbs_cli/src/text.rs`를 정확한 경로로 범위에 둔다(S3-C2a 뒤이므로 겹치지 않는다).
   - S3-C1 2부(g): base에 S3-CX(저장 함수의 이름을 이름으로 가리킨다)와 S3-CGa(a0이 `ux.md`를 먼저 고친다).
   - S3-C4(행 t, d): base에 S3-C0. 곁에 돈다(겹침 없음).
   - **S3-C4p**(행 p를 따로 자른 꾸러미): base에 S3-C0, S3-CB, S3-CS. 범위에 `hbs_catalog`의 타입 낱말 문법을 공개하는 몫(`crates/hbs_catalog/src/lib.rs`, `src/forms.rs`, `tests/**`, `hbs_catalog.md`의 한 절)을 넣는다. 문법을 옮겨 쓰지 않는다(AGENTS 10절). settings·target 검사의 본문은 S3-N9p이고, 부르는 쪽은 벤치 길의 사전 점검(S3-N6, S3-ON)이다. `resolve_wiring`의 `TargetInvalid`는 배선 수준의 target 오류로 남고, 스키마에 대는 검사는 새 검사가 낸다. S3-CGa1이 쓸 손 값(`벤더 고유`가 참인 폼 값, 길이를 모르는 동작, 풀리지 않은 명령, 반복 회차, 범위와 그 출처)을 `hbs_plan::fixtures`가 공개 표면으로 지닌다.
3. **S3-C0에 더할 매니페스트 몫**(같은 가지의 둘째 행, S3-C0이 돌아온 뒤): `hbs_files` → `hbs_plan`의 간선(S3-CX의 import 매핑이 `hbs_plan::ImportSource`를 부른다, `@pure_data`), `hbs_workspace`의 `fixtures` 기능이 `hbs_plan/fixtures`를 켜는 줄(S3-CGa1이 S3-C4p의 손 값을 쓴다). 이 둘 말고 걸음 2의 지시서가 든 매니페스트 몫은 없다.
7. **S3-CX.** `fixtures/README.md` 3단계 절에 S3-CX의 손 기준 파일 줄 하나를 더한다(받는다). `quality-rules.md` ER-6과 설계 11장 `hbs_files` 행의 글은 S3-CX 병합 뒤 주도 세션이 고친다(보고서가 문장을 준다). 기록 폴더 `P`를 고르는 규칙은 작성자가 N OD-51과 G OD-21 (a)에 맞춰 함수 안에 두고 문서에 적는다.

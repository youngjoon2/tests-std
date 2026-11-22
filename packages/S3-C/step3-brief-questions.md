# 걸음 3 지시서 초안의 물음 (띄우기 전에 판정한다)


---

S3-CGb의 지시서와 범위 파일을 썼습니다. 저장소(main)는 읽기만 했고 다른 꾸러미 폴더는 고치지 않았습니다. 빌드나 gate는 돌리지 않았습니다.

**쓴 파일**
- D:\hbstudio-wt\coord\packages\S3-CGb\brief.md
  - 절: 문제, 목표, 필독, 행, 계약과 접점, 범위 밖, 수용 기준(b1 1~7, b2 8~13), 추측 금지(1~21), 보고.
  - 머리 줄: `- package: S3-CGb | 단계: 3 | 차선: G`
- D:\hbstudio-wt\coord\packages\S3-CGb\scope.txt
  - `base BASE`이고 b1의 줄만 열려 있습니다. b2의 줄은 주석으로 적었습니다(S3-CGa의 꼴).
  - `protected` 줄은 없습니다. 매니페스트, lock, policy를 고치지 않습니다.
  - `crate` 줄: hbstudio, hbs_shell, hbs_ui, hbs_view_explorer, hbs_view_settings, hbs_view_source, hbs_workspace.

**행과 병합 단위**
- **b1(계약 57, 1부, 혼자 병합).** 범위는 다음과 같습니다. 병합되면 S3-G2가 시작할 수 있습니다.
  - `crates/hbs_view_problems/src/**`, `tests/**`
  - `crates/hbs_view_diagram/src/**`, `tests/**`
  - 새 문서 둘(`hbs_view_problems.md`, `hbs_view_diagram.md`)
  - `docs/spec/ux.md`(3절의 새 줄만)
  - 몫: 표면과 골격(본문 자리는 각 크레이트 오류의 NotInThisStage), 고정 표의 사본·근거 시험, 시험 틀, 탐침 V-5, 문서. fixture는 새로 두지 않습니다.
- **b2(계약 49·28 넓힘 [조립3], 2부).** 1부가 병합된 main에서 시작합니다. 주도 세션이 base를 다시 채우고 주석의 줄을 엽니다. 병합되면 S3-G5a가 시작할 수 있습니다.
  - 범위: `crates/hbstudio/src/**`, `tests/**`, `crates/hbs_view_source/src/**`, `tests/**`, `crates/hbs_view_settings/src/**`, `tests/**`, 문서 셋(`hbstudio.md`, `hbs_view_source.md`, `hbs_view_settings.md`), `ux.md`(3절의 새 줄만).
  - 몫: 3부의 명령 표, 패널 id 둘, `expected_commands_stage3()`, FixRefused 시험 수단, 기록 필드(골격에서 None), 시험 틀과 물결 폴더 셋의 이음, 문서.

**base에 있어야 하는 것**
- **b1:** S3-CGa1 병합. 그 base인 S3-CGa a0, S3-CS, S3-C4p(그 base의 S3-CB), S3-C0, S3-D0, S3-Z1도 함께 듭니다. S3-GS는 이미 main(b2f3c86)에 있습니다.
- **b2:** b1 병합과 그 base 전부, S3-GS. 그리고 hbstudio, hbs_view_source, hbs_view_settings에 도는 물결이 없어야 합니다(G-14).

**계획과 어긋나 판단한 곳**
1. **b1 범위에 ux.md를 넣었습니다.** G 계획 7.1절 b1 행에는 ux.md가 없습니다. 4.4절과 OD-30 (a)를 따라 3절의 새 줄로만 넣었고, b2도 같습니다.
2. **b2 범위에 두 뷰의 `tests/**`를 더했습니다.** 7.1절은 hbs_view_source와 hbs_view_settings를 `src/**`로만 적습니다. 그런데 S3-G5a는 `tests/<크레이트>.rs`와 `tests/support/**`를 고칠 수 없어서, 물결 폴더 `tests/highlight/`와 `tests/fonts/`를 b2가 이어야 합니다. 그래서 기존 시험은 나열한 줄 밖에서 고치지 않는다는 수용으로 묶었습니다. Step 0은 part2 시험을 "시험만 돈다"로 적었습니다.
3. **물결이 자기 문서를 고칠 수 있게 적었습니다.** 부록 4.4·4.5절은 물결에 `docs/**`가 없다고 적지만, 판정 15절의 1이 앞서므로 S3-G2와 S3-G5a가 자기 크레이트 문서의 세 몫을 가진다고 적었습니다.
4. **S3-G5a가 깨뜨릴 시험을 찾아 적게만 했습니다.** 부록 4.10절은 49.21의 완성 명령 시험 하나만 이름 붙은 예외로 둡니다. 그런데 `crates/hbstudio/tests/scenario/commands.rs`의 `the_part2_commands_and_part1_are_every_registered_command`는 팔레트의 행 수를 1부+2부+셸 넷으로 고정합니다. S3-G5a가 3부 명령을 등록하면 이 시험이 깨지는데, 그 파일은 S3-G5a의 범위 밖입니다. b2는 이런 시험을 찾아 이름만 적고 고치지 않게 했습니다(추측 금지 18).
5. **3부의 표지는 계획대로 두고 조건만 달았습니다.** 부록 1.7절은 `StartError::NotInThisStage`를 S3-G5b가 지운다고 적습니다. 3부에 표지가 필요하면 S3-G5a가 지울 수 있는 자리에 두고, 4부까지 남으면 까닭을 적게 했습니다(추측 금지 16).
6. **TOML 탭의 하위 보기는 작성자가 고르게 했습니다.** 부록 1.7절은 "원문 하나"라고 적고, S3-CGa 보고는 OD-12 (a)를 "하위 보기 없이 연다"로 읽었습니다. 고른 것은 확인표 2차에 올립니다(추측 금지 14).
7. **판정 16절의 (4)(한도 글 `쓸 수 없음(비교 한도를 넘음)`)는 범위 밖에 두었습니다.** 행 c2의 것이고, 이 꾸러미의 화면은 줄 비교를 쓰지 않습니다.
8. **지시서에 함께 실은 판정:** 13절(a0의 명령 id `PROBLEMS_SHOW`, 읽기 넷, 7.1 끝 표는 15절의 2에 따라 S3-D), 18절(S3-GS의 읽기), 7절의 1(`prepare.rs:68`의 `unreachable!`은 S3-G5a의 것이니 b2는 고치지도 고정하지도 않는다), 11절의 K3·K5(gate가 block_on을 보지 못함, `-Tree` 사본 탐침 금지), 9절 R7과 10절 K8(거부 이유의 문구는 그것을 보이는 행이 ux.md에 더함).

**곁에 도는 꾸러미와 겹치는 경로**
- **b1과 S3-G1, S3-GW1:** 겹침 없음.
- **b1과 S3-C1 2부(행 g):** `docs/spec/ux.md`가 겹칩니다. S3-C1의 scope.txt 24행에 있고, 그 base(S3-CX, S3-CGa, S3-CGa1)가 b1의 base와 같은 때에 찰 수 있습니다.
- **b2와 S3-CGc c1, S3-G2, S3-GW1:** 겹침 없음.
- **b2와 S3-CGc c2:** `docs/spec/ux.md`가 겹칩니다(c2가 3절에 새 문구를 더합니다).

**주도 세션이 정할 것**
1. **ux.md 차례.** b1·b2와 S3-C1 2부(g), c2 가운데 한 번에 하나만 돌게 차례를 정해야 합니다. 아니면 새 고정 문구가 실제로 필요할 때만 ux.md를 범위에 남기는 길도 있습니다.
2. **S3-G5a가 깨뜨릴 1·2단계 시험.** 명령·패널의 수를 고정하는 시험을 S3-G5a의 이름 붙은 예외로 범위에 넣을지, 다른 길로 처리할지입니다. b2 보고의 목록을 보고 정하면 됩니다.
3. **b2 범위.** 두 뷰의 `tests/**`를 연 것을 그대로 받을지입니다(위 어긋남 2).
4. **base 채우기.** BASE 두 번(b1 전, b2 전)과, b2 앞에 범위 파일을 바꾸는 일입니다.
5. **`StartError::NotInThisStage`.** 3부에서 표지가 생기면 S3-G5a가 지울지 S3-G5b가 지울지입니다(위 어긋남 5).

---

S3-C2f 지시서 작성 끝.

**쓴 파일**
- D:\hbstudio-wt\coord\packages\S3-C2f\brief.md (UTF-8, LF, 약 35 KB. 절: 문제, 목표, 필독, 행, 계약과 접점, 범위 밖, 수용 기준 1~16, 추측 금지 1~15, 보고)
- D:\hbstudio-wt\coord\packages\S3-C2f\scope.txt (`base BASE`. path: `fixtures/s3/control/**`, `fixtures/s3/transcripts/**`, `fixtures/s3/runs/**`, `crates/hbs_record/src/fixtures/**`, `crates/hbs_wire/tests/**`, `crates/hbs_record/tests/**`, `fixtures/README.md`. protected는 없고 주석으로 이유를 적음. crate: hbs_wire, hbs_record, hbs_run_store, hbs_cli, hbs_engine, hbs_files, hbs_link)
- 저장소(main)는 고치지 않았다. 조율 worktree에는 커밋하지 않았다.

**행과 병합 단위**
- a4(33e): 제어 대화록 다섯(`c_handshake`, `c_s1_boot`, `c_digest`, `c_refused`, `c_stop`. `c_safe`는 없음), 대본 셋(`held_sim.script`, `c_engine_lost.script`, `c_outcome_unknown.script`), `control/variants.lines`, `transcripts/variants.lines`, 자기 시험, README의 control·transcripts 소절과 3단계 절 머리의 "읽는 크레이트" 칸 뜻 한 문장.
- r2(53의 기준, a4 뒤): `runs/variants.lines`, `s3_limit_static.run.jsonl`, `s3_demo_fan_limit.run.jsonl`(한계 4의 사례는 조건부), `hbs_record::fixtures`의 사건·결과·종료 코드, 자기 시험, README의 runs 소절.
- 한 가지에서 행마다 커밋 하나. 별도 검토 PASS 뒤 한 번에 병합한다.

**base에 있어야 하는 것**
- S3-C2a 2부(a2, r1, a3)와 S3-CS(CS-a~c). 이 둘의 base를 거쳐 S3-C1 1부(`hbs_testkit.md` 12절), S3-C0, S3-CB, S3-D0도 있어야 한다.
- 차례는 판정 8절의 1을 따른다: S3-C1 1부 → S3-C2a → (S3-CX, S3-C1 2부).

**계획과 어긋나 내가 판단한 곳**
1. `c_safe`를 뺐다(판정 5절 1의 (3)). 시작 요청에서 이미지 대체도 뺐다(판정 8절의 5).
2. 묶음 C 변형 줄에 탐침의 제어선 보고 멤버를 넣었다. 계획 5.1절 목록에는 없는 멤버다(근거: ADR 0032 I의 1, 판정 2절의 2).
3. 기록 변형 줄에 R12, 끝 상태 줄의 지령되지 않은 이유, R-6 낱말, 검증 수준을 넣었다. 부록 2 1.4절은 "R1~R4, R6~R9"만 적었다(근거: 계획 4절 계약 53의 더한 것 3~5, S3-C2a 수용 9).
4. 자기 시험을 둘 자리로 `crates/hbs_wire/tests/**`와 `crates/hbs_record/tests/**`를 범위에 넣었다. 계획 7.2절의 "가지는 것"에는 시험 경로가 없지만 같은 절이 자기 시험을 요구한다. 2단계 j1·j2의 전례를 따랐다.
5. 설명 문서는 범위에 넣지 않았다. README 소절과 보고서가 문서 몫을 한다. 낡는 문장이 생기면 보고서에 적게 했다.
6. `s3_limit_static`과 `s3_demo_fan_limit`의 원천을 S3-CS 뒤의 `a_limit_static`과 `demo_fan_limit`로 읽었다. 두 기록이 원천과 다른 곳은 r1 문서가 적은 자리뿐이어야 한다.
7. "읽는 크레이트" 칸의 뜻은 계획 9절의 권고대로 a4가 3단계 절 머리에 쓰게 했다. 절 머리의 주인은 S3-CS(T-11)다.
8. G OD-40 권고 글에 나오는 "(b)의 대본"과 심장박동 지시가 든 대본은 넣지 않았다. N 5.1절 목록에 없다. 추측 금지 5로 두었다.
9. crate 줄에 hbs_engine, hbs_files, hbs_link를 더했다. 계획 요지는 hbs_wire, hbs_record, hbs_run_store, hbs_cli 넷이다. 더한 셋은 `hbs_record::fixtures`를 컴파일하는 N 크레이트다.

**곁에 도는 꾸러미와 겹치는 경로**
- `fixtures/README.md` 하나만 겹친다.
  - S3-C1b h(gate 소절. 초안 brief에서 확인)
  - S3-C3a d(descriptors 소절)
  - S3-CX가 함께 돌면 3단계 절의 한 줄
- 위 셋은 T-11의 소절 자리 줄로 나뉘어 있다. 지시서는 자기 소절과 머리의 한 문장 밖을 고치지 말라고 적었다.
- 그 밖의 경로는 겹치지 않는다. S3-C1b 초안의 범위 밖 목록에 hbs_record와 hbs_wire가 있고, S3-CGb는 G 크레이트와 ux.md만 갖는다.

**주도 세션이 정할 것**
1. **`c_digest`의 엔진 글.** 글 표는 계약 52(S3-C2b b2, 걸음 4)의 것인데 a4는 걸음 3이다. 지시서는 base의 `hbs_cli.md`에 그 글이 있으면 그대로 쓰고, 없으면 `c_digest`만 쓰지 않고 보고하게 했다. 고를 길은 셋이다:
   - 지금 주도 세션이 글을 정한다.
   - `c_digest`를 b2 뒤로 옮긴다.
   - 문서의 시나리오가 파일 하나의 불일치라면 8.2절의 `Input(DigestMismatch)` 줄을 받는다.
2. **`c_stop`과 `c_refused`의 끝남 값.** 종료 코드와 기록이 온전한지가 32a(S3-C1b e, 곁에 돈다)에 달려 있다. S3-C2a의 교환이 그 값을 정하지 않으면 S3-C1b e를 base에 둘지 정해야 한다.
3. **`c_s1_boot`의 진행 줄 수.** credit 1 아래 합침이라 시각에 따라 줄 수가 달라질 수 있다. 문서가 결정적으로 정하지 않으면 a4는 보고만 한다.
4. **심장박동이 든 대본.** S3-N4c 수용 4와 S3-G3 (14)가 S3-F1 전에 쓸 길이 없다(추론). G OD-40의 "(b)의 대본"을 a4에 넣을지 정해야 한다.
5. **README 칸의 뜻과 곁의 꾸러미.** a4가 정한 "읽는 크레이트" 칸의 뜻을 곁에 도는 S3-C1b h와 S3-C3a d의 소절도 따라야 한다. 차례나 맞춤을 정해야 한다.
6. **병합 단위.** G 행 c1에는 a4만 있으면 된다. a4를 먼저 병합하는 부 나눔은 계획에 없다.
7. **r1에 없는 기록 낱말.** S3-C1b e의 요청으로 작은 계약 변경이 S3-C2f 중에 들어오면 r2의 변형 줄에 그 낱말이 빠진다. 차례나 후속을 정해야 한다.
8. 지시서에 "주도 세션의 결정" 절은 넣지 않았다. 위 물음의 답을 띄우기 전에 그 절로 더하면 된다.

---

S3-C1b의 지시서와 범위 파일을 썼다. 그 폴더 밖은 아무것도 고치지 않았다. 아무것도 빌드하거나 돌리지 않았다.

**쓴 파일**
- `D:\hbstudio-wt\coord\packages\S3-C1b\brief.md` (약 47 KB)
- `D:\hbstudio-wt\coord\packages\S3-C1b\scope.txt`
  - `base BASE`
  - path:
    - `crates/hbs_engine/src/**`, `crates/hbs_engine/tests/**`
    - `docs/interfaces/hbs_engine.md`
    - `crates/hbs_cli/src/session.rs`, `crates/hbs_cli/src/text.rs`
    - `docs/interfaces/hbs_cli.md` (한 줄만 고친다)
    - `docs/interfaces/safety-gate.md`
    - `fixtures/s3/gate/**`
    - `fixtures/README.md` (gate 소절만 고친다)
  - protected: 없음
  - crate: `hbs_engine`, `hbs_cli`, `hbs_link`

**행과 병합 단위**
- 행 e(계약 32a, 1부): `hbs_engine` 골격(세션 모양, 연습 세션 표면, 단계 표지), `hbs_engine.md` 새 17절부터, W-3 맞춤.
  - 1부를 병합하면 S3-N2와 S3-C2b b1이 시작할 수 있다.
  - 마지막 줄은 `REPORT S3-C1b <e 커밋>`이다.
- 행 h(2부): `safety-gate.md`, `fixtures/s3/gate/**`와 그 자기 시험, README의 gate 소절 본문.
  - 2부를 병합하면 S3-GATE가 시작할 수 있다.
  - 보고서는 1부 소절을 남기고 다시 쓴다.
- 별도 검토는 부마다 하나로 적었다.

**base에 있어야 하는 것**
- 행 e: S3-C1 1부, S3-C2a 2부, S3-CS, S3-CB. 판정 8절의 1 차례상 S3-C2a 2부가 있으면 나머지도 있다.
- 행 h: 위에 더해 행 e와 S3-C1 2부. S3-C1 2부의 base에는 S3-CX, S3-C4p, S3-CGa, S3-CGa1이 있다.
- 한 가지에서 이어 쓰면 처음 base에 S3-C1 2부가 있어야 한다. 없으면 에이전트는 1부만 하고 보고하도록 적었다.
- S3-D0과 ADR 0032(`d060386`)는 이미 main에 있다.

**계획과 어긋나 판단한 곳**
1. **병합 단위.** 계획 7.2절 표에는 e와 h 사이에 병합 줄이 없다. 7.4절이 S3-N2의 base를 "S3-C1b e", S3-GATE의 base를 "S3-C1b h"로 적어서 두 부로 나눴다(S3-C1과 판정 8절 4의 전례).
2. **h의 base.** 이 작업 글은 e의 base만 들었다. 계획 7.2절대로 h에 S3-C1 2부를 더했다.
3. **`localhost`.** 계획 5.1절은 관문 주소로 `localhost`를 든다. S3-CB가 거부하는 꼴이라(판정 6절 4, 9절 R6) 뺐다. 관문 벤치는 `hbs_bench.md` 31.2절의 받는 꼴로 쓴다.
4. **`hbs_cli` 파일.** 계획의 "hbs_cli 정확한 파일" 대신 Step 0의 목록을 따랐다: `src/session.rs`, `src/text.rs`(차이 5), `hbs_cli.md` 207행. `hbs_cli.md`는 base에 S3-CX가 있을 때만 고친다.
5. **h의 자기 시험.** 계획 7.2절의 공통 수용은 데이터 자기 시험을 요구한다. 그런데 h의 "가지는 것"에는 시험 경로가 없다. 범위 안의 `crates/hbs_engine/tests/**`만 허용하고, 다른 크레이트가 필요하면 멈추고 보고하게 했다. 결함 계획과 새 지시가 든 대본은 S3-F1 전까지 읽는 쪽이 단계 표지다. 그래서 볼 수 있는 데까지만 보고 한계를 적게 했다.
6. **`crate hbs_link`.** 계획 요지(`hbs_engine`, `hbs_cli`)에 더했다. S3-C0 이후 `hbs_engine`에 의존한다.
7. **"안전 상태로"와 일시 정지·다시 감·유지.** 부록 1 1.2.2절에는 엔진 입력으로 있다. 그런데 ADR 0032 I의 2와 4로 3단계 33c에는 그 메시지가 없다. 생산자를 지어내지 말고 적게 했다(추측 금지 6).
8. **`개발 중` 허가 규칙.** 1.2.3절 6의 "개발 중 팩은 허가로 쓸 수 없음"은 ADR 0032 M 때문에 짓지 않게 했다.
9. **이 꾸러미 몫이 아닌 판정 항목.** F1~F4는 S3-C3a d, K2의 본문은 S3-N2, 판정 14절 R1의 닿지 않는 갈래 제거도 S3-N2의 몫이다. "범위 밖"에 적었다. 32a의 가드 표는 OD-35 (a)와 R4의 규칙만 적는다.

**판정이 넘긴 것의 반영**
- 2절의 6: Step 0 4절의 네 규칙을 넣었다(`fixtures` 기능, `hbs_engine::fixtures` 아래의 이름, 밖은 `pub(crate)`, cfg 갈래 없음). 이것이 틈 (b)를 닫는다.
- 4절의 1과 13: `text.rs`.
- 9절 R6(관문 벤치는 31.2절의 꼴), R8(`ReportedIdentity`로 짓는 표).
- 10절 K1(신원 원문 보존), K5(`NotDeclared`와 `Unverifiable`을 따로 정함), K2와 K8(가드 표).
- 14절 R4(너비 없는 `destructive` 동작의 부름은 거부), R3·R6(`released_by`).

**곁에 도는 꾸러미와 겹치는 경로**
- `fixtures/README.md`: 걸음 3의 S3-C2f(control·transcripts·runs 소절)와 S3-C3a d(descriptors 소절)도 같은 파일을 쓴다. 소절이 달라 T-11이 받아들인 겹침이지만, 이웃 줄 충돌이 날 수 있으니 병합 차례가 필요하다.
- S3-C3a d의 W-3 정확한 파일은 아직 정해지지 않았다. `hbs_bench` 모델이 바뀌면 `hbs_engine`이나 `hbs_cli`의 `session.rs`·`text.rs`에 닿을 수 있다. 그 지시서를 쓸 때 대조해야 한다. S3-C2f와 S3-C3a의 폴더가 아직 없어서 두 꾸러미의 경로는 계획 7.2절에서 읽었다.
- `hbs_cli.md`: base에 S3-CX가 없으면 겹친다. 지시서는 그때 고치지 않게 했다.
- 그 밖의 걸음 3 꾸러미(S3-N3, N4w, N4r, N5a, N5d), 물결 1의 나머지, G 차선과는 겹치지 않는다.

**주도 세션이 정할 것**
1. **병합 단위.** 두 부로 둘지 한 번에 병합할지, 그리고 검토 파일의 이름(S3-C1처럼 `review-1.md`, `review-2.md`로 할지).
2. **base 시점.** 가장 긴 사슬(S3-C2a → S3-C1b e → S3-N2) 때문에 e를 S3-C1 2부보다 먼저 띄울지 정해야 한다. 먼저 띄우면 h는 같은 가지에서 할 수 없으므로 새 id로 따로 자르거나 기다려야 한다(`pkg/S3-C1b`는 이미 생긴다).
3. **`NotDeclared`와 `Unverifiable`이 무장에 갖는 뜻(K5).** 설계는 불일치만 막는다고 적는다. 띄우기 전에 정하면 blocked를 피할 수 있다.
4. **"정격 이상"과 "정격 하한 미만"이 무엇의 하한인지**(L-4, K8).
5. **FX-5 주소 검사.** h 전에 기계화할지(L-6, 계획 9절 15행), K6의 시험 주소 목록을 어느 쪽으로 따를지.
6. **h 자기 시험의 자리.** `hbs_engine` 시험이면 되는지.
7. **`hbs_cli.md` 8.4절 글.** e가 보고할 행을 S3-C2b b2에 넘기는 것.
8. **계약 53에 없는 기록 낱말.** e가 보고하면 작은 계약 변경으로 더할지(계획 2절 5행).
9. **gate 폴더의 경로 함수.** S3-GATE의 프로세스 시험에 `fixtures/s3/gate/` 폴더를 경로로 주는 Rust fixture가 필요해지면 그 자리(이 꾸러미 범위 밖).
10. **지시서 끝의 "주도 세션의 결정" 절.** 다른 지시서처럼 띄우기 전에 붙일지.

---

S3-C3a의 지시서(brief.md)와 범위 파일(scope.txt)을 썼습니다. 판정에서 이 꾸러미로 넘어온 것을 모두 brief에 넣었습니다: 4절의 7, 9절 R5, 10절 F1~F4·K2, 12절의 (12), 15절의 6. 저장소 main은 읽기만 했고, 아무것도 짓거나 돌리지 않았습니다.

**쓴 파일**
- D:\hbstudio-wt\coord\packages\S3-C3a\brief.md (절: 문제, 목표, 행, 필독, 계약과 접점, 범위 밖, 수용 기준 1~20, 추측 금지 1~24, 보고)
- D:\hbstudio-wt\coord\packages\S3-C3a\scope.txt (ASCII, LF)
  - `base BASE`
  - protected 없음
  - path: 세 크레이트(hbs_transport, hbs_adapter, hbs_driver_std)의 `src/**`·`tests/**`, hbs_bench·hbs_files·hbs_plan·hbs_catalog의 `src/**`·`tests/**`, 문서 일곱, `fixtures/s3/descriptors/**`, `fixtures/s3/digests/descriptors.txt`, `fixtures/README.md`
  - crate: 바뀐 크레이트를 읽는 N 크레이트 열여섯. G 크레이트는 전체 gate가 봅니다.

**행과 병합 단위**
- 한 가지에서 b → c → d 차례로 씁니다. 행마다 커밋 하나이고, 그 커밋에서 핵심 gate가 통과해야 합니다.
  - b: 계약 32c, hbs_transport.md
  - c: 계약 34r, hbs_adapter.md, 시험 전용 실행 파일 `hbs-adapter-rig`의 골격
  - d: 계약 35와 hbs_bench에 남은 것(F1~F4, K2, TargetInvalid)
- 병합은 한 번입니다. 마지막 행 뒤의 별도 검토가 PASS이면 병합합니다. 받아들인 결함은 수정 회차 한 번으로 고칩니다. 별도 검토는 하나이고 d의 hbs_bench 몫도 봅니다.

**base에 있어야 하는 것**
- S3-C0, S3-CB
- S3-C2a 2부(그 base에 S3-C1 1부)
- S3-CS, S3-CX, S3-C4p
- S3-N9p(행 d 때문)
- S3-D0와 ADR 0032 승인(`d060386`)

**계획과 어긋나 판단한 곳**
1. **`conformance.md`를 범위에서 뺐습니다.** 계획 7.2절의 범위 요지는 이 꾸러미에 적었지만, 4절·2절 30행·문서 차례 글머리는 이 문서를 S3-C2b b1 → S3-C3b e로 둡니다. 그래서 넘겨받은 어댑터 몫 둘의 글은 hbs_adapter.md에 쓰게 했습니다.
2. **`hbs_files.md`를 범위에 넣었습니다.** 요지에는 없지만 문서 차례가 S3-CS → S3-CX → 이 행입니다.
3. **OD-43, 66, 72의 "막는 것"에 적힌 S3-C3a c는 낡은 글로 읽었습니다.** 2절 30행 뒤로 그 일은 34c(S3-C2b b1)의 것입니다.
4. **제어선 읽기를 1부에 넣었습니다.** OD-77 (a)는 "제어선은 4단계"라고 쓰지만, 계획 4절의 32c, 7.4절의 S3-N5a 행, ADR 0032 D의 잠정 (b)는 1부에 둡니다. 뒤쪽을 따랐습니다.
5. **부록 1의 `listen_loopback`, DLL 적재, hbs_transport 안의 주소 규칙은 쓰지 않았습니다.** 계획 4절이 고친 대로입니다.
6. **hbs_files는 `src/**`로 열었습니다.** 계획은 kind.rs와 한도 줄을 이름 댔지만, 한도 표의 파일은 S3-CX가 병합되기 전이라 모릅니다. F1 때문에 image.rs도 닿을 수 있습니다. brief에 몫을 한정해 적었습니다.
7. **`crate` 목록을 넓혔습니다.** 계획 목록에 읽는 N 크레이트 다섯(hbs_record, hbs_link, hbs_machine_store, hbs_run_store, hbs_debug)을 더했습니다(W-1).
8. **c에 rig의 계약과 표지 시험(감독기 아래)을 넣었습니다.** OD-44 (a)와 S3-C1 d의 전례를 따랐고, 계획 4절에는 이름이 없습니다.

**곁에 도는 꾸러미와 겹치는 경로**
- `fixtures/README.md`: S3-C1b h(gate 소절), S3-C2f(control·transcripts·runs 소절)와 겹칩니다. T-11의 소절 전례로 받고, brief는 descriptors 소절만 고치라고 적었습니다.
- `crates/hbs_plan/src/**`: S3-N2가 정확한 경로로 가지는 `crates/hbs_plan/src/identity.rs`(판정 14절 R1)를 덮습니다. S3-N2가 같은 때에 돌면 겹치므로 brief에 "고치지 않는다"로 적었습니다.
- 그 밖에는 겹치지 않습니다. S3-CX의 `fixtures/s3/digests/**`는 base에 이미 병합되어 같은 때에 돌지 않습니다.

**주도 세션이 정할 것**
1. **병합 단위.** 한 번에 병합할지, 아니면 b·c를 1부로 먼저 병합할지 정해야 합니다. 1부로 나누면 S3-N5a가 S3-N9p를 기다리지 않습니다.
2. **ADR 0032 D의 소유자 답.** 답이 (a)면 DLL 적재가 3단계로 돌아오고, S3-C0이 켜지 않은 `Win32_System_LibraryLoader`가 듭니다. 띄우기 전에 확인이 필요합니다. brief는 그 경우 행 b를 멈추고 보고하게 했습니다.
3. **hbs_driver_std에 `hbs_plan` 간선이 없습니다.** 부록 3 OD-adapter-2 (a)는 `hbs-driver-std.exe`가 타입에 대는 검사를 부른다고 적었는데, T-13 때문에 뒤 행은 매니페스트를 고칠 수 없습니다.
4. **주인이 없는 몫 둘.**
   - 기술 파일에서 레지스트리의 드라이버 요약을 채우는 적재기 몫(OD-75 (b))을 맡을 물결 꾸러미가 7.4절에 없습니다.
   - 터널의 드라이버 쪽 끝을 어느 크레이트가 지니는지 계획에 없습니다.
5. **S3-N2와의 차례.** 같은 때에 돌면 차례를 두거나, d의 hbs_plan 범위를 새 파일과 정확한 경로로 좁혀야 합니다.
6. **brief에 넣은 홀로 빌드 확인.** 판정 12절 (12)의 `check -p hbs_transport`와 `-p hbs_adapter`를 에이전트도 행 b·c 커밋에서 돌려 보고서에 붙이게 했습니다. 원하지 않으면 지우면 됩니다.
7. **미리 정해 둘지 고를 것 둘.**
   - `hbs-driver-std.exe` 골격이 `initialize`에 단계 표지를 묶음 A 오류의 어느 `kind`로 싣는지.
   - 열기가 `0.0.0.0`·브로드캐스트·멀티캐스트 주소에 무엇을 하는지(S3-CB 검토가 확인하지 못한 것).
8. **설계 14장 고침 후보.** `desk3` relay1의 `settings`가 고침 후보로 보고될 것입니다. 설계 14장이나 `fixtures/s2`의 바이트를 고쳐야 하는 답이 나오면 그 처리(A-6, T-6)를 주도 세션이 정해야 합니다.

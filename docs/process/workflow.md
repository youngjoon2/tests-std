# 꾸러미의 흐름과 파일 형식

꾸러미 하나가 지시에서 main 병합까지 가는 절차, 꾸러미 파일의 형식, gate의 단계를 정한다. 주도 세션이 고친다.

- 근거는 [설계 12장](../design/12-migration.md)과 [ADR 0017](../adr/0017-single-lead-session.md)이다. 다르면 설계가 맞다. 꾸러미의 확인을 언제 무엇으로 하는지는 [ADR 0073](../adr/0073-faster-package-checks.md)이, 전체 gate를 조용할 때 돌리는 것은 [ADR 0074](../adr/0074-quiet-full-gate.md)가 정했다.
- 도구의 동작은 [tools/README.md](../../tools/README.md)와 스크립트가 원천이다. 이 문서와 다르면 도구가 맞고, 이 문서를 고친다.
- 에이전트의 규칙은 [AGENTS.md](../../AGENTS.md), 주도 세션의 절차는 [lead.md](lead.md), 이 PC의 배치는 [setup.md](setup.md)에 있다. 용어는 [glossary.md](../spec/glossary.md) 5장에 있다.

## 1. 수명주기

| # | 누가 | 하는 일 | 남는 것 |
|---|---|---|---|
| 1 | 주도 세션 | 꾸러미를 쓴다: `brief.md`와 `scope.txt` | 꾸러미 폴더. 상태 `ready` |
| 2 | 주도 세션 | 꾸러미 worktree를 만들거나 따뜻한 worktree를 돌려쓴다. 구현 에이전트를 띄운다 | 가지 `pkg/<id>`. `running` |
| 3 | 구현 에이전트 | 범위 안에서 구현한다. 핵심 gate를 통과시킨다. 커밋한다. `report.md`를 쓴다. 마지막 줄로 `REPORT <id> <커밋> gate=PASS\|FAIL`을 낸다(수정 회차는 핵심 gate 없이 `gate=NOT-RUN`, 7절) | 커밋과 `report.md`. `reported` |
| 4 | 주도 세션 | 보고를 디스크에서 확인한다(보고서, 커밋, 깨끗한 worktree). 별도 검토가 붙는 꾸러미면 검토 에이전트를 띄운다 | `in_review` |
| 5 | 검토 에이전트 | 지시, 범위, 보고서, 기준 커밋부터의 차이를 읽는다. `review.md`를 쓴다. 마지막 줄로 `REVIEW <id> <커밋> verdict=<판정>`을 낸다 | `review.md` |
| 6 | 주도 세션 | 인수 점검을 하고 지적을 판정한다. 받아들인 결함이 있으면 `fix.md`를 써서 한 번 돌려보낸다(7절) | `fix` 또는 `approved` |
| 7 | 주도 세션 | `--no-ff`로 main에 병합하고, 다른 worktree의 cargo와 시험이 돌지 않을 때 전체 gate를 돌린다. 병합을 몇 개 모아 한 번에 돌려도 된다. 병합한 커밋에서 다음 꾸러미를 띄워도 된다. 전체 gate가 PASS면 push한다([lead.md](lead.md) 10절) | 병합 커밋. `merged` |

규칙:

- **gate를 바꾼 꾸러미.** gate(네이티브 gate `crates\hbs_gate` 포함)나 그 정책(`tools\policy\`, `deny.toml`), `tools\`, `ops\` 가운데 하나라도 바꾼 꾸러미다. 이 꾸러미는 인수에서 main의 사본으로 핵심 gate를 다시 돌리고, 수정 회차에도 핵심 gate를 돌리고, 자체 시험(8절)을 지닌다. 그 밖의 꾸러미는 main 사본 핵심 gate 없이 병합한 뒤 전체 gate 한 번으로 판정한다([ADR 0073](../adr/0073-faster-package-checks.md)).
- 별도 검토는 장비 안전과 프로토콜에 닿는 크레이트(`hbs_engine`, `hbs_rpc`, `hbs_wire`, `hbs_cli`, `hbs_simhost`, `hbs_link`, `hbs_adapter`, `hbs_transport`, `hbs_driver_*`, `hbs_machine_store`)와 3단계 안전 관문의 시험에만 붙는다. 그 꾸러미가 main에 들어가는 것은 보고된 커밋의 판정이 `PASS`일 때(`PASS`는 커밋을 명시한다), 또는 수정 회차의 커밋이면 주도 세션이 7절의 확인을 했을 때뿐이다. 수정 회차 뒤에는 재검토가 없다. 그 밖의 꾸러미는 검토 에이전트를 띄우지 않고(4번의 뒤 절반과 5번이 없다) 구현 에이전트의 핵심 gate와 인수 점검으로 병합한다. 단계 끝마다 단계 전체를 보는 검토 하나를 둔다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)).
- **전체 gate가 도는 동안**([ADR 0074](../adr/0074-quiet-full-gate.md)). 다른 worktree의 에이전트는 새 cargo와 gate를 시작하지 않는다(시작할 때 이미 돌던 시험 하나는 전체 gate의 컴파일 단계와 겹쳐도 된다). 글은 이어 쓰고, cargo가 필요해지면 `WAIT <id>`로 턴을 끝낸다. 전체 gate가 끝나면 주도 세션이 깨운다. 주도 세션은 그동안 `D:\hbstudio`에 병합하거나 커밋하지 않는다. 전체 gate가 실패하면 원인이 된 꾸러미를 가려 고침을 열고, 고쳐질 때까지 다음 것을 병합하지 않는다.
- 구현 에이전트와 검토 에이전트는 서로 다른 에이전트다. 검토 에이전트는 주도 세션의 결론을 받지 않는다.
- 완료는 에이전트의 마지막 줄이 아니라 디스크에서 읽는다: 보고서, 커밋, gate 출력. 에이전트가 보고서나 검토 파일을 쓰지 못했으면 주도 세션이 마지막 메시지를 옮긴 것이다([lead.md](lead.md) 7절).
- 물결 안의 꾸러미는 범위가 겹치지 않는다. 크레이트는 계약 커밋으로만 작업공간에 들어온다. 뿌리 매니페스트, lock 파일, gate의 계층 정책은 계약 꾸러미의 에이전트가 그 커밋에서 고치고(범위 파일이 그 파일들을 `protected`로 정확히 적는다) 주도 세션이 수락해 병합한다. 그런 꾸러미는 한 번에 하나만 돈다([lead.md](lead.md) 4절). `Cargo.lock`을 바꾸는 꾸러미는 같은 꾸러미에서 `.\tools\vendor.ps1`(`vendor\`와 `.cargo\config.toml`을 다시 짓는다), `.\tools\third-party.ps1`(`third-party\`를 다시 쓴다), gate 순서로 돌린다. 그 꾸러미의 범위 파일에는 `path vendor/**`, `protected .cargo/config.toml`, `path third-party/**`를 둔다. 그러지 않으면 gate의 `vendor` 단계나 `layers` 단계가 실패한다(판정 J79, J98, [lead.md](lead.md) 4절, [tools/README.md](../../tools/README.md) 「Vendored sources」, 「Third-party licenses」).
- 수용에는 사람, 장비, 스크린샷, 합성 입력, sleep이 필요 없다. 눈으로 봐야 하는 것은 소유자 확인 지점으로 간다([lead.md](lead.md) 12절).
- 경미한 결함은 병합을 막지 않는다. 주도 세션이 후속 꾸러미로 넘긴다.
- 문서 꾸러미도 같은 흐름이다. 자체 검사는 이름 훑기(gate의 `scans` 단계)와 링크 검사(gate의 `links` 단계)다. 핵심 gate의 `links`는 바뀐 Markdown 파일의 모든 상대 링크와, 다른 Markdown 파일에서 바뀐 경로로 가는 링크를 본다. 전체 gate는 모든 Markdown 파일의 링크를 본다. 무엇을 링크로 읽고 앵커를 어떻게 짓는지는 [tools/README.md](../../tools/README.md#markdown-links-links-stage-liblinksps1)의 「Markdown links」다. 보고서에는 gate의 `[gate] Links:` 줄을 붙인다. 뒤에 바뀜(꾸러미 FU-TOOL): 그 전에는 링크 검사가 gate에 없어 문서 꾸러미가 스스로 검사하고 방법과 결과를 보고서에 적었다.

보드에 쓰는 상태:

| 상태 | 뜻 |
|---|---|
| `draft` | 지시를 쓰는 중이다 |
| `ready` | 지시와 범위 파일이 끝났다. worktree나 빌드 자리를 기다린다 |
| `running` | 구현 에이전트가 돌고 있다 |
| `reported` | 보고서와 커밋이 있다. 검토 전이다 |
| `in_review` | 검토 에이전트가 돌고 있다 |
| `fix` | `fix.md`를 써서 돌려보냈다 |
| `approved` | 판정이 `PASS`이고 인수 점검을 통과했다. 병합 전이다 |
| `merged` | main에 병합했다 |
| `blocked` | 소유자 결정, 계약 변경, 다른 꾸러미를 기다린다. 이유를 보드에 적는다 |
| `recut` | 다시 잘랐다. 뒤를 잇는 꾸러미의 id를 보드에 적는다 |
| `dropped` | 버렸다. 이유를 보드에 적는다 |

## 2. 꾸러미 폴더

꾸러미 파일은 제품 저장소 밖, 조율 worktree(`coord` 가지)에 있다. 모든 세션과 에이전트가 같은 절대 경로를 읽는다.

```text
D:\hbstudio-wt\coord\
  BOARD.md                     보드. 주도 세션
  packages\<id>\brief.md       지시. 주도 세션
  packages\<id>\scope.txt      범위 파일. 주도 세션. gate가 읽는다
  packages\<id>\report.md      보고서. 구현 에이전트
  packages\<id>\review.md      검토. 검토 에이전트
  packages\<id>\fix.md         수정 전달. 주도 세션. 수정 회차에만 있다
  tasks\                       피벗 전의 작업 기록. 고치지 않는다
  notes\                       주도 세션의 메모
```

- 꾸러미 id는 `S<단계>-<번호>` 꼴이다(예: `S1-3`). 영문, 숫자, `.`, `_`, `-`만 쓰고 영문이나 숫자로 시작한다. 폴더 이름은 id 그대로이고 가지는 `pkg/<id>`다.
- 한 파일에 쓰는 것은 하나뿐이다. 다른 쪽의 파일은 읽기만 한다. 예외는 에이전트가 쓰지 못한 `report.md`나 `review.md`를 주도 세션이 옮기는 것이다([lead.md](lead.md) 7절).
- 조율 worktree에 커밋하는 것은 주도 세션뿐이다. 이 가지도 원격에 올라간다. 그래서 꾸러미 파일에 사용자 경로, 사용자 이름, 실제 장비 값을 적지 않는다.
- 에이전트가 도는 동안에는 `brief.md`와 `scope.txt`를 고치지 않는다. 회차 사이에 고쳤으면 이유를 보드에 적는다.
- 보드는 파생물이다. 보드가 `packages\`나 git 상태와 다르면 그쪽이 맞다.

## 3. brief.md (주도 세션)

지시 하나와 `AGENTS.md`만으로 일할 수 있어야 한다. 절 이름은 그대로 쓴다. 해당 없는 절은 지우지 않고 "없음"이라고 쓴다.

```markdown
# <id> <제목>
- package: <id> | 단계: <N> | 물결: <N> | 차선: N | G

## 문제
## 목표
## 필독
- <문서와 절>
## 계약과 접점
## 범위 밖
## 수용 기준
1. <크레이트 밖에서 관찰되는 문장>
## 추측 금지
## 보고
- 파일: D:\hbstudio-wt\coord\packages\<id>\report.md
```

| 절 | 쓰는 것 | 쓰지 않는 것 |
|---|---|---|
| 문제 | 무엇이 없거나 틀렸는가. 도메인 용어로 쓴다. 근거는 설계의 장과 절, 요구 ID | 해결 방법 |
| 목표 | 끝났을 때 크레이트 밖에서 관찰되는 결과 | 구현 단계 |
| 필독 | 이 꾸러미에 필요한 문서와 절: 설계의 장, 계약 문서, 규칙 ID | 저장소 전체 |
| 계약과 접점 | 지켜야 하는 병합된 계약(설명 문서와 골격의 위치), 쓸 fixture, 이 꾸러미가 본문을 채울 골격, 승인된 의존성 변경 | 계약에 없는 타입, 시그니처, 내부 구조 |
| 범위 밖 | 하지 않을 것과 다음 꾸러미로 넘긴 것 | |
| 수용 기준 | 번호 붙은 문장. 크레이트 밖에서 관찰되고 자동 시험으로 닫힌다 | 타입이나 함수 이름, 사람이 봐야 닫히는 기준 |
| 추측 금지 | 이 꾸러미에서 만날, 설계와 계약이 정하지 않은 것. 만나면 지어내지 않고 보고하라고 쓴다 | 그럴듯한 값으로 채운 가정 |
| 보고 | 보고서의 경로. 핵심 gate 밖에 더 돌릴 검사가 있으면 그 명령 | |

- 고칠 수 있는 경로와 기준 커밋은 `scope.txt`에만 적는다. 지시에 되풀이하지 않는다.
- worktree의 경로와 역할은 에이전트를 띄우는 글에 적는다([lead.md](lead.md) 7절).

## 4. scope.txt (주도 세션, gate가 읽는다)

UTF-8 텍스트다. 한 줄에 항목 하나이고 `#`부터 줄 끝까지는 주석이다. 형식의 원천은 `tools\gate.ps1`이다.

```text
# S1-1 hbs_text
base 0123456789abcdef0123456789abcdef01234567
path crates/hbs_text/**
path docs/interfaces/hbs_text.md
protected crates/hbs_text/Cargo.toml
crate hbs_schema
```

| 항목 | 뜻 |
|---|---|
| `base <40자리 16진수>` | 정확히 하나. 꾸러미 가지가 시작하는 커밋의 전체 id(소문자). HEAD의 조상이어야 한다 |
| `path <glob>` | 꾸러미가 만들고, 고치고, 지울 수 있는 경로. 저장소 루트에서의 상대 경로이고 `/`를 쓴다. `*`는 한 구간 안, `**`는 구간을 넘어, `?`는 한 글자다. `/`로 끝나면 `/**`로 읽는다. 대소문자를 가린다 |
| `protected <정확한 경로>` | 보호 집합에 든 경로 가운데 이 꾸러미가 고칠 수 있는 것. glob은 받지 않는다. `path`의 glob은 보호 경로를 덮지 못한다 |
| `crate <이름>` | 없어도 된다. 바뀐 파일의 크레이트 말고도 핵심 gate가 clippy와 시험을 돌릴 작업공간 크레이트 |

보호 집합(대소문자를 가리지 않는다): 모든 `Cargo.toml`, `Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `rustfmt.toml`, 모든 `clippy.toml`, `.cargo/**`, `tools/**`, `ops/**`, `AGENTS.md`, `CLAUDE.md`, `.gitattributes`, `docs/process/**`, `docs/design/**`, `docs/adr/**`, `vendor/**`.

- `vendor/`는 폴더 단위로 보호한다(판정 J98). `tools\vendor.ps1`이 그 아래에 파일 수천 개를 한꺼번에 쓰므로 `protected` 줄로 적지 않는다. 그 아래의 변경(대소문자 상관없이)은 범위 파일의 `path vendor/**` 그 자체(또는 `path vendor/`)로만 허락된다. `path **` 같은 넓은 glob은 덮지 못한다. `Cargo.lock`을 바꾸는 꾸러미는 `tools\vendor.ps1`을 돌리고 범위에 `path vendor/**`와 `protected .cargo/config.toml`을 둔다([lead.md](lead.md) 4절).
- 경로에는 앞의 `/`, 드라이브, `.`이나 `..` 구간, 공백, 대괄호와 중괄호를 쓰지 않는다.
- gate가 예외로 두는 폴더는 `vendor/` 하나다. 외부 패키지의 소스를 저자의 글 그대로 담으므로 `vendor` 단계만 그 폴더를 읽는다([ADR 0055](../adr/0055-vendored-dependencies.md)). 그 밖의 모든 단계가 트리의 다른 모든 파일을 같은 규칙으로 본다(S7-T).
- 화면 크레이트를 고치는 꾸러미에는 `crate hbs_cli`와 `crate hbstudio`를 늘 넣는다. `hbs_cli`의 언어 원본 시험은 다른 크레이트의 소스를 읽는데, 핵심 gate는 소스가 바뀌었다고 그 시험을 고르지 않는다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 2). `hbstudio`의 시험은 화면을 조립해서 돌리는데, 핵심 gate는 하류 크레이트를 고르지 않는다(주도 세션의 결정, [lead.md](lead.md) 5절).
- `crate` 항목이 작업공간 크레이트가 아니면 `layers` 단계에서 실패한다.
- 범위 파일의 오류는 한꺼번에 나열되고 gate는 빌드 전에 `inputs` 단계에서 멈춘다.

## 5. report.md (구현 에이전트)

머리 두 줄의 키와 절 이름은 그대로 쓴다. 해당 없는 절은 "없음"이라고 쓴다.

```markdown
# <id> 보고
- rev: <Instruction-Rev> | package: <id> | status: done | blocked
- branch: pkg/<id> | commit: <전체 해시> | gate: PASS | FAIL | NOT-RUN

## 변경 요약
## 수용 기준별 근거
## 설계 결정과 이유
## gate 출력
## 계약과 다른 점, 남은 것
## 의존성과 lock 변경
## 리드에게 요청
```

| 자리 | 내용 |
|---|---|
| `rev` | 읽은 `AGENTS.md`의 Instruction-Rev |
| `status` | `done`: 수용 기준을 다 닫았다. `blocked`: 막혀서 멈췄다. 질문을 "리드에게 요청"에 적는다 |
| `commit` | worktree의 HEAD. 보고한 뒤에는 다시 쓰지 않는다 |
| `gate` | 그 커밋에서 마지막으로 돌린 핵심 gate의 결과. 돌리지 못했으면 `FAIL`. 핵심 gate를 돌리지 않는 수정 회차(7절)는 `NOT-RUN`이고 `PASS`로 적지 않는다 |
| 변경 요약 | 무엇을 더하고 바꾸고 지웠는가. 수정 회차에서는 `fix.md`의 결함 번호마다 한 일(고침, 또는 이의와 근거)을 맨 앞에 적는다 |
| 수용 기준별 근거 | 기준 번호 → 시험 이름이나 관찰 방법. 닫지 못한 기준은 그렇다고 쓴다 |
| 설계 결정과 이유 | 고른 구조와 버린 안. 검토 에이전트가 목표와 계약에 비추어 본다 |
| gate 출력 | 원문 그대로. 마지막 요약부(`[gate] START` 줄들과 마지막 줄)와, 실패했으면 실패한 단계의 `[gate]   ...` 줄. `NOT-RUN`이면 돌린 시험, clippy, fmt의 명령과 결과 줄 |
| 계약과 다른 점, 남은 것 | 계약이나 설계와 맞지 않아 지어내지 않고 남긴 것, 닫지 못한 것, "실장비 미검증"과 "소유자 확인 필요"로 둔 것 |
| 의존성과 lock 변경 | 매니페스트와 lock의 변경, 가져온 코드의 출처와 라이선스. 새 의존성 요청은 "리드에게 요청"에 적는다 |
| 리드에게 요청 | 주도 세션에게 묻거나 요청하는 것: 계약 변경, 새 의존성, 범위 밖에서 고쳐야 할 것, 결함에 대한 이의, 질문 |

## 6. review.md (검토 에이전트)

```markdown
# <id> 검토
- reviewed_commit: <전체 해시> | base: <전체 해시> | verdict: PASS | 수정 필요 | 판단 불가

## 수행한 검증
## 수용 기준 대조
## 결함
F1 [차단|주요|경미] 위치. 어긴 요구.
   실패 방식: 어떤 입력이나 상태에서 무엇이 관찰되고 무엇이 기대되는가.
## 계약의 문제
## 확인하지 못한 것
```

| 자리 | 내용 |
|---|---|
| `reviewed_commit` | 보고서의 `commit`. 검토 대상은 가지 이름이 아니라 이 커밋이다 |
| `base` | `scope.txt`의 `base`. 읽은 차이는 이 커밋부터 `reviewed_commit`까지다 |
| 수행한 검증 | 읽은 것, 실행한 명령과 결과, 구현을 읽기 전에 설계에서 계산한 기대값 |
| 수용 기준 대조 | 기준 번호 → 확인됨 \| 미충족 \| 확인 못 함, 근거 |
| 결함 | 번호(F1, F2 …), 심각도, 위치(파일과 줄), 어긴 요구(수용 기준 번호, 규칙 ID, 계약이나 설계의 절), 실패 방식. 고치는 방법은 문장으로도 코드로도 쓰지 않는다. 수정 회차에서는 `fix.md`의 결함 번호마다 상태(해결 \| 미해결 \| 이견)를 맨 앞에 적는다 |
| 계약의 문제 | 지시나 계약 자체의 문제: 관찰할 수 없는 기준, 설계와의 충돌, 서로 모순되는 계약. 구현의 결함으로 세지 않는다 |
| 확인하지 못한 것 | 비워 두지 않는다. 비우면 전부 확인했다는 뜻이 된다. 실제 창에서의 표시, 실장비, 재지 않은 성능, 돌리지 않은 시험이 여기에 든다 |

판정:

| 판정 | 조건 |
|---|---|
| `PASS` | 차단 0건, 주요 0건 |
| `수정 필요` | 차단이나 주요가 하나라도 있다 |
| `판단 불가` | 판정할 수 없다: 보고된 커밋이 없거나 worktree가 더럽다, 지시나 계약이 모순된다, 소유자 결정이 필요하다 |

심각도:

| 심각도 | 정의 | 병합 |
|---|---|---|
| 차단 | 데이터 손실(원문 바이트 훼손 포함), 장비 안전 규칙 위반, 숨은 상태, 라이선스 위반, private 값 노출 | 막는다. 면제는 소유자만 한다 |
| 주요 | 수용 기준 미충족, 동작을 잡지 못하는 시험, 계층 규칙이나 계약 위반, 숨은 fallback이나 새 설정, 정직성 규칙 위반, 허용 없는 보호 경로 변경 | 막는다 |
| 경미 | 위에 들지 않는 것. 동작과 규칙에 영향이 없는 흠 | 막지 않는다 |

같은 종류라도 결과로 등급을 정한다. 지적의 판정은 주도 세션이 한다.

## 7. 수정 회차

- 주도 세션은 `review.md`의 결함을 하나씩 판정한다: 받아들임, 기각(이유), 보류(후속 꾸러미). 차단은 사실이 아닐 때만 기각한다.
- 받아들인 결함이 있으면 첫 회차의 `report.md`와 `review.md`를 조율 worktree에 커밋한 뒤 `fix.md`를 쓴다.

```markdown
# <id> 수정 전달
- package: <id> | reviewed_commit: <검토한 커밋>

## 고칠 결함
## 기각하거나 보류한 것과 이유
## 범위
```

| 절 | 내용 |
|---|---|
| 고칠 결함 | `review.md`의 결함을 번호와 함께 그대로 옮긴다: 결함과 실패 방식. 고치는 방법은 쓰지 않는다 |
| 기각하거나 보류한 것과 이유 | 번호와 이유. 없으면 "없음" |
| 범위 | 위 결함만 고친다. `scope.txt`를 바꿨으면 무엇을 왜 바꿨는지 적는다 |

- 구현 에이전트는 같은 worktree와 가지에서 커밋을 더한다. 보고한 커밋을 다시 쓰지 않는다. `report.md`를 새로 쓴다.
- 수정 회차에는 핵심 gate를 돌리지 않는다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 4). 구현 에이전트는 바꾼 크레이트와 범위 파일의 `crate` 크레이트의 시험과 clippy, 그리고 `fmt --check`를 토큰 스크립트로 통과시키고(명령은 [AGENTS.md](../../AGENTS.md) 8절), 보고의 gate 칸과 마지막 줄에 `NOT-RUN`을 적는다. gate를 바꾼 꾸러미(1절)는 예외다: 핵심 gate와 자체 시험을 다시 통과시킨다.
- 수정 회차 뒤에는 재검토가 없다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)). 주도 세션이 `fix.md`와 이전 커밋부터의 차이를 읽고, 기준 커밋부터 바뀐 경로가 모두 범위 파일 안인지 본 뒤 병합한다(핵심 gate의 `paths` 단계가 돌지 않았고 전체 gate에는 그 단계가 없다). 판정은 병합 뒤의 전체 gate가 한다. gate를 바꾼 꾸러미는 핵심 gate를 main의 사본으로 다시 돌린 뒤 병합한다. 앞 회차의 파일은 조율 worktree의 git 이력에 있다.
- 수정 회차는 한 번뿐이다. 같은 꾸러미가 두 번째로 `수정 필요`를 받으면 지시가 잘못된 것으로 본다. 주도 세션이 꾸러미를 다시 자른다: 새 id, 새 지시, 새 범위. 옛 가지는 지우지 않는다.
- 구현 에이전트가 결함이 사실이 아니라고 보면 근거를 보고서에 적는다. 주도 세션이 판정한다.

## 8. gate

gate는 스크립트 하나다(`tools\gate.ps1`). 새 셸에서는 먼저 검사할 worktree 안에서 `.\ops\env.ps1`을 실행한다.

```powershell
# 꾸러미(핵심 gate). 구현 에이전트가 자기 worktree에서 돌린다(수정 회차는 7절)
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\<id>\scope.txt

# 같은 검사를 main의 gate 사본으로 다른 worktree에 한다. gate를 바꾼 꾸러미(1절)의 인수에서 주도 세션이 D:\hbstudio에서 돌린다
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\<id>\scope.txt -Tree D:\hbstudio-wt\n1

# 작업공간 전체(전체 gate). 주도 세션이 병합한 뒤 다른 worktree의 cargo와 시험이 돌지 않을 때 돌린다(1절). -StageEnd는 단계의 마지막 병합에서 쓴다
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full -StageEnd
```

- 마지막 줄은 `[gate] PASS (<모드>: <돈 단계들>)`이거나 `[gate] FAIL [<단계>]: <이유>`다. 종료 코드는 통과 0, 실패 1이다. 실패의 세부는 바로 위의 `[gate]   ...` 줄이다.
- `-Mode core`에는 `-Scope`가 있어야 한다. `-Mode full`은 `-Scope`를 받지 않는다. `-StageEnd`는 `-Mode full`에만 쓴다. `-Tree`가 없으면 현재 폴더를 검사한다. `-Tree`는 git 작업 트리의 최상위 폴더여야 한다.

단계는 싼 것부터 돈다. 경로나 계층의 문제는 빌드 전에 몇 초 안에 드러난다.

| 순서 | 단계 | 핵심 | 전체 | 검사 |
|---|---|---|---|---|
| 1 | `inputs` | 한다 | 한다 | 인자, `-Tree`가 작업 트리의 최상위인지, 범위 파일의 해석, `base`가 커밋이고 HEAD의 조상인지 |
| 2 | `toolchain` | 한다 | 한다 | cargo가 PATH에 있는지, `rustc -vV`가 1.98.1과 `x86_64-pc-windows-msvc`인지, `CARGO_TARGET_DIR`·`RUSTUP_TOOLCHAIN`·`CLIPPY_CONF_DIR`이 비어 있는지 |
| 3 | `paths` | 한다 | 안 한다 | `base`부터 바뀐 모든 경로(커밋, index, 작업 트리, untracked)가 범위 파일에 맞는지. `vendor/` 아래의 경로는 `path vendor/**` 그 자체가 있어야 한다 |
| 4 | `format` | 한다 | 한다 | `vendor/` 밖의 `.rs .toml .ps1 .psm1 .psd1 .cs`, `tools/policy/*`, `ops/hooks/*`의 LF. PowerShell과 C# 소스의 ASCII. 링크 파일 금지. `cargo fmt --all -- --check` |
| 5 | `links` | 바뀐 Markdown 파일의 모든 링크와, 다른 Markdown 파일에서 바뀐 경로로 가는 링크 | `vendor/` 밖의 Markdown 파일 전부 | 상대 링크가 트리의 파일이나 폴더(`vendor/` 아래는 아님)를 그 대소문자로 가리키는지, 앵커가 그 Markdown 파일의 제목(GitHub의 앵커 꼴)인지. 바깥 URL은 따라가지 않는다(네트워크 없음) |
| 6 | `vendor` | 트리 전체 | 트리 전체 | `vendor/`와 `.cargo/config.toml`을 `Cargo.lock`과 견준다: 패키지 폴더의 집합, 폴더마다 `.cargo-checksum.json`의 꼴과 lock의 체크섬, 파일마다의 SHA-256과 목록 밖 파일, 설정의 글. 그다음 `vendor/`를 읽는 `cargo metadata --offline`과 `cargo tree`로, 빌드가 컴파일하는 패키지는 소스를, 나머지는 매니페스트와 빈 대역 파일만 담았는지(꾸러미 VENDOR, [ADR 0055](../adr/0055-vendored-dependencies.md), `tools\README.md`의 "Vendored sources") |
| 7 | `layers` | 트리 전체 | 트리 전체 | `vendor` 단계의 `cargo metadata`를 `tools\policy\layers.json`에 견준다. clippy 설정 파일의 짝. 금지 API 훑기. 앱 실행 폴더(`ops\build-app.*`)의 배치가 코드의 자리와 같은지. 두 스크립트의 고지문 목록이 정책 `appFolder.notices`와 같고 제품 소스가 컴파일 때 읽는 파일마다 고지문이나 저장소 자신의 자리가 있는지(꾸러미 FU3-TOOL). 트리의 `third-party\`가 실행 파일이 링크하는 외부 패키지(`cargo tree --offline`)의 목록·판·라이선스 식·본문과 같은지(꾸러미 FU3-LIC) |
| 8 | `scans` | `vendor/` 밖의 트리 전체 | `vendor/` 밖의 트리 전체 | 이름 훑기, 전송 필드 훑기, private 경로, 단계 골격 표지(`NotInThisStage`) |
| 9 | `dependencies` | 트리 전체 | 트리 전체 | cargo-deny의 라이선스와 출처(Windows 대상 그래프. `vendor/`가 소스를 담은 패키지는 모두 이 그래프 안에 있다) |
| 10 | `clippy` | 고른 크레이트 | 작업공간 | `--all-targets --all-features --locked`, 경고 0, 시험 밖의 `unwrap`·`expect`·`dbg!`·`todo!` 거부 |
| 11 | `tests` | 고른 크레이트 | 작업공간 | 시험에 필요한 실행 파일을 먼저 빌드한 뒤(핵심: `testBins.map` 패키지의 bin과 example) `cargo test --all-features --locked` |

- **고른 크레이트(핵심).** 바뀐 파일을 가진 작업공간 크레이트와 범위 파일의 `crate` 항목이다. 고른 것이 없으면 clippy와 tests는 "no crate selected"를 찍고 지나간다.
- **작업공간 전체에 걸친 파일.** `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `deny.toml`, `.cargo/`, `vendor/` 아래의 파일이 바뀌면 핵심 gate가 알림을 찍는다. 핵심 gate는 그래도 고른 크레이트만 본다. 나머지는 전체 gate가 본다.
- **단계 골격 표지.** `scans`는 `.rs` 파일의 `NotInThisStage`를 매번 센다. `-Mode full -StageEnd`는 하나라도 남아 있으면 실패한다.
- **정책의 출처.** 계층 정책, `deny.toml`, 훑기 도구는 실행한 `gate.ps1`이 든 저장소의 것을 쓴다. `-Tree`는 검사할 작업 트리만 정한다. 그래서 gate를 바꾼 꾸러미(1절)는 주도 세션이 인수 점검에서 main의 사본으로 다시 돌린다. 그 밖의 꾸러미는 병합 뒤의 전체 gate가 main의 gate로 판정한다.
- **폴더 예외는 `vendor/` 하나.** `format`, `links`, `layers`의 파일 검사, `scans`, 컴파일된 파일 검사는 `vendor/` 아래를 건너뛰고, 그 폴더는 `vendor` 단계가 본다. 그 밖의 폴더는 어느 단계도 건너뛰지 않는다. 작업공간 크레이트는 훑기가 덮지 않는 파일(저장소 밖, git이 무시하는 것, `target\` 아래, `vendor\` 아래)을 자기 소스로 컴파일하지 못한다(S7-T, [ADR 0055](../adr/0055-vendored-dependencies.md)).
- **`vendor` 단계가 못 보는 것.** 파일과 그 폴더 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과한다. 오프라인으로는 crates.io의 압축본이나 git 커밋과 견줄 수 없다(`tools\README.md`의 "What the check cannot see").
- **빌드.** gate의 cargo 단계는 모두 빌드 토큰을 거친다: 자리 둘, 작업 수 4, 디스크 여유 확인, `CARGO_INCREMENTAL=0`. 자리가 없으면 기다린다.
- **gate 자체 시험.** gate를 바꾼 꾸러미(1절)는 아래도 돌린다. gpui를 빌드하지 않는다. 마지막 줄은 `[test-gate] PASS (...)`이거나 `[test-gate] FAIL (...)`이다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1
```

- gate가 기계로 보지 않는 것(render 안의 일, 스냅샷 비용, 정직성 낱말, 시험의 질)은 별도 검토가 붙는 꾸러미에서 검토 에이전트가 본다([AGENTS.md](../../AGENTS.md) 9절). 그 밖의 꾸러미에서는 단계 끝의 단계 전체 검토가 본다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)).

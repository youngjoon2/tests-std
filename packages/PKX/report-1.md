# PKX 보고 (1회차)
- rev: 22 | package: PKX | status: blocked(범위 파일 7행)
- branch: pkg/PKX | commit: 58664a77a63ef931ecc6aaa27853a2d4772e3823 | gate: FAIL [inputs]

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- **계약·설계.**
  - ADR 0060을 새로 썼다(0039 결정 3을 대체). 0039의 상태 칸과 색인을 고쳤다.
  - 설계 4·10장.
  - 계약: `hbs_cli.md`, `hbs_files.md`(팩 zip 설치), `hbs_wire.md`(`expected_digest`, `digest_match`), `hbs_view_packs.md`, `hbs_machine_store.md`, `hbs_control_mcp.md`.
  - `ux.md`, 용어집, PCK-10, 기능 사양서, 설명서, 코드 지도, `dependencies.md`, `fixtures/README.md`.
- **hbs_files.**
  - `executable_pack::archive`: `stage`, `archive_digest`, `Staged`, `ArchiveError`, `Refusal`, 상한 상수.
  - fixtures: 손 zip 빌더(DEFLATE 비트와 CRC).
  - `miniz_oxide` =0.9.1, 기본 기능 없이.
- **hbs_wire.** `PackAction.expected_digest`, `PackReport.digest_match`. 손 대화록 `pack-digest.transcript`.
- **hbs_cli.**
  - `pack.manage`: 폴더면 기대 다이제스트를 견준다. zip은 `from_archive`가 맡는다(기대값 필수 → 준비 폴더 → 같은 길 → 지우기).
  - 새 명령 `pack digest | install --expect | dev | disable`.
- **hbs_machine_store.** `disable_pack_everywhere`.
- **hbs_schema.** StatusWord 셋: `다이제스트 일치`, `다이제스트 불일치`, `쓸 수 없음(기대 다이제스트 없음)`.
- **hbs_view_packs.**
  - [팩 설치…]: 폴더 [찾아보기…], [zip 찾아보기…], 인터프리터 [찾아보기…]
  - 기대 다이제스트 칸
  - 「다이제스트 일치 · … · 값」과 「서명이 아니다」
- **정책.** `layers.json` api 규칙 `inflate-in-files`(`miniz_oxide`는 `hbs_files`에서만).

## 수용 기준별 근거
1. **N 1~4.**
   - `pkx.rs`: `development_is_recorded_only_for_a_project_pack_on_its_exact_id`, `development_survives_an_edit_and_disable_takes_every_grant_away`, `the_stated_digest_binds_what_is_installed_and_a_mismatch_leaves_nothing`
   - `fx_simcmd`: `a_pack_in_development_runs_its_host_only_command_after_an_edit`
   - `management/tests.rs`
   - 스크래치 PC 저장소로 돌렸다.
2. **zip 거부.** `tests/archive`의 `each_refused_archive_names_its_reason_and_writes_nothing`이 손 바이트 사례 40개를 본다:
   - 경로: `..`, `/`, `C:`, `\`, 장치 이름
   - 나열: 나열 밖, 빠짐
   - 암호와 방식
   - 크기: 크기 차, 폭탄, 짧은 스트림과 깨진 스트림, 상한
   - 무결성: CRC
   - 항목 종류: 링크, 재분석 지점, FIFO, 중복, 철자
   - 형식: ZIP64, 레코드의 겹침·빈틈·앞붙음, 이름 어긋남, 매니페스트

   그리고 `the_stated_digest_is_checked_first_and_names_both_values`.
3. **G.** `manager/tests.rs`의 넷이다. 시스템 경로 창은 `simulate_path_prompt_response`로 본다. 실물은 소유자 확인 필요다.
4. **`vendor\`·`third-party\`.**
   - 고른 크레이트와 의존(`adler2`)이 이미 lock에 있었다.
   - `vendor.ps1`과 `third-party.ps1` 모두 `0 file(s) written`이다. 받기 단계는 쓰지 않았다.
5. **gate.**
   - 공식 범위로는 `scope line 7 … not in the protected set` → FAIL [inputs].
   - 고친 사본으로는 format까지 통과했다. links의 7곳은 58664a77에서 고쳤다. 다시 돌리는 것은 권한 시스템이 거부했다.
   - 손으로 돌린 clippy와 크레이트별 시험은 통과했다.

## 설계 결정과 이유
- **크레이트.** `miniz_oxide` 0.9.1, 기본 기능 없음이다. 라이선스는 MIT OR Zlib OR Apache-2.0이고 `forbid(unsafe_code)`다. 새 패키지가 0이다. zip 레코드 해석과 CRC는 직접 썼다. `zip` 크레이트는 쓰기를 끌 수 없어 쓰지 않았다.
- **역슬래시를 `/`로 읽는다(초안과 다름).** PowerShell 5.1 `Compress-Archive`가 `\`를 쓴다. 그 출력 fixture가 통과한다. 모든 경로 검사는 바꾼 뒤에 한다.
- **엄격한 읽기.** 끝 레코드가 하나이고, 레코드가 빈틈과 겹침 없이 이어지고, 로컬과 중앙 레코드가 일치한다. 데이터 서술자는 받는다.
- **두 벌 풀기.** 모두 풀어 검사한 뒤에야 준비 폴더를 만든다.
- **CLI `--expect`는 늘 필수다.** 명령줄에는 확인 단계가 없다.
- **`pack disable <id>`는 모든 판·자리를 거둔다.**
- **앱 [적합성 시험]은 넣지 않았다.** 지금 없고, 넣으려면 큰 작업이다(ADR 0060 결정 5).

## 의존성과 lock 변경
- 뿌리 `Cargo.toml`과 `hbs_files/Cargo.toml`에 `miniz_oxide`를 더했다.
- `Cargo.lock`은 한 줄만 바뀌었다. 새 패키지 0.
- `dependencies.md`에 승인 행을 더했다.

## 별도 보안 검토가 볼 곳
- **`hbs_files/src/executable_pack/archive.rs`.** `read_archive` → SHA-256 → `end_record` → `central` → `locals` → `read_pack`(중복·개수·크기·`top`·`listed`·`content`의 inflate와 CRC) → `write_staging` → `discard`·Drop.
- **`hbs_cli/src/packs/management.rs`.** `stated`, `mismatch`, `apply` → `from_archive`, `act`의 Install.
- **위험.** 같은 사용자의 프로세스가 풀기와 `for_install` 사이에 준비 폴더를 바꿀 수 있다. 설치는 검사한 pin에 묶인다.

## 리드에게 요청
1. 범위 파일 7행을 `path`로 고친다.
2. `wire-fields.txt`·`wire-keys.txt`에 `expected_digest`, `digest_match`, `subject`를 올린다. `tools/README.md`에 `inflate-in-files` 설명을 더한다.
3. `runtime.md` 4.9를 고친다.
4. 앱 [적합성 시험]을 다음 꾸러미로 할지 정한다.
5. CSVD·P2-C와 `StatusWord`·`ux.md`의 차례를 맞춘다.

REPORT PKX 58664a77a63ef931ecc6aaa27853a2d4772e3823 gate=FAIL
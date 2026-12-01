# ONB-2 보고
- rev: 22 | package: ONB-2 | status: done
- branch: pkg/ONB-2 | commit: df7d183af0456a80e4ff2aa1d47bb7a65a6ea436 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다. 커밋은 둘이다: 48fc75ce(본 작업), df7d183a(자체 시험의 SHA-256 도우미 이름 겹침).

## 변경 요약
1. **개발 빌드 앱 폴더(IMP-013).**
   - `ops\build-app.ps1`·`.cmd`는 인자 없음이나 소문자 `dev` 하나를 받는다. 그 밖의 인자는 종료 코드 2다.
   - `dev`는 `build --locked`(dev 프로필)로 짓고 `target\debug\`에서 꾸린다. 그리고 `DEV-BUILD.txt`(ASCII, CRLF 세 줄)를 쓴다.
2. **포터블 ZIP(결정 C).** 새 명령 `ops\package-app.ps1`·`.cmd`(인자 없음)가 차례로 한다:
   1. 인자 없는 `build-app`으로 release를 짓는다. 그래서 dev 빌드는 묶이지 않는다.
   2. 판을 읽는다. 뿌리 `Cargo.toml`의 `[workspace.package] version`이고, git에는 묻지 않는다.
   3. `target\dist\hbstudio-<판>.zip`과 `.zip.sha256`을 쓴다.
   4. `target\dist\check\`에 다시 풀어 경로와 바이트를 견준다.
   5. 그 폴더의 `hbs.exe help`가 0으로 끝나는지 본다.

   두 셸의 도구는 다르다. `.ps1`은 .NET `System.IO.Compression`을 쓴다. `.cmd`는 `%SystemRoot%\System32`의 `tar`, `certutil`, `fc`를 쓴다.
3. **디버거 팩(IMP-003).**
   - 템플릿 `templates/rsp_debugger/`와 `templates/t32_debugger/`를 넣었다(각각 `pack.toml`, `target.toml`).
   - `build-app`이 `hbs_driver_gdb`·`hbs_driver_t32`를 짓고, 그 실행 파일을 템플릿 폴더에 넣는다.
4. **화면 안내.**
   - `StatusWord::NoDebuggerPack`(`디버거 팩 없음` / `No debugger pack`)을 더했다. `ux.md` 3절, 아이콘 표, 용어집에도 넣었다.
   - 벤치 설정 마법사: `debugger@1`인데 그 타입의 드라이버를 선언한 팩이 없으면 경고와 두 언어의 설치 길을 보인다. [다음]은 `드라이버 · 쓸 수 없음(디버거 팩 없음)`이다.
5. **문서.** 설명서(개발 빌드, ZIP, 새 장 「디버거 팩」, 마법사), `setup.md`, `tools/README.md` 「Portable ZIP」, `runtime.md` 6.2~6.4, 기능 사양서, 계약 `hbs_driver_gdb.md`·`hbs_driver_t32.md`·`hbs_view_bench.md`·`hbs_schema.md`, 코드 지도.

**기본 `build-app`에서 바뀌는 것은 이것뿐이다.**
- `templates\rsp_debugger\`의 셋: `pack.toml`, `target.toml`, `hbs-driver-gdb.exe`
- `templates\t32_debugger\`의 셋: `pack.toml`, `target.toml`, `hbs-driver-t32.exe`
- 빌드 명령에 `-p hbs_driver_gdb -p hbs_driver_t32 --bin hbs-driver-gdb --bin hbs-driver-t32`가 더해진다.

## 수용 기준별 근거
1. **시험.**
   - 1: `build-app-*-dev-*`, 두 셸의 같은 바이트, 인자 거부 다섯
   - 2: `package-app-*`(release를 묶음, 이름의 판, 판 거부, 빌드 실패, `hbs.exe help` 실패, 인자)
   - 3: `build-app-debugger-drivers-*`, 그리고 드라이버의 `tests/template`(매니페스트, 빈 배치, 기본값 없는 설정, T32의 DLL 다이제스트)
   - 4: `hbs_view_bench`의 `the_driver_step_says_no_debugger_pack_and_how_to_install_one`과 둘
2. **기본 배치.** 위의 목록 밖은 같다.
3. **gate.**
   - 핵심 gate PASS.
   - 자체 시험은 523 통과, 1 실패(`tokens-vanishing-slot-file-is-busy`)다. 기준 커밋의 test-gate로 돌려도 이 PC에서 똑같이 실패한다.

## 설계 결정과 이유
- **디버거 팩은 제품 팩이 아니라 템플릿이다.**
  - 팩 다이제스트가 빌드마다 바뀌는 exe를 덮는다. 게다가 `hbs_files` 표는 그 드라이버 안에 링크되므로 순환이다.
  - 그래서 제품의 몫과 프로젝트·PC의 몫을 나눴다.
    - 제품: exe, 선언, 빈 배치
    - 프로젝트·PC: 배치, 장비, `api_sha256`, 허용
- **템플릿 값은 안전 쪽이다.** `target.toml`은 아무것도 선언하지 않는다. `byte_order`와 `api_library`에는 기본값이 없다. `api_sha256`은 자리 표시이고, 적기 전에는 DLL을 적재하지 않는다.
- **안내의 조건은 선언이다.** `DEBUGGER_TYPE = "debugger@1"`. `Registry::packs()`의 모든 드라이버로 판정한다.
- **dev 표시는 `DEV-BUILD.txt` 하나다.**
- **gate는 고치지 않았다(범위 밖).** 디버거 목록은 gate가 읽지 않는 새 꼴에 두고, 일관성은 자체 시험이 본다.

## 계약과 다른 점, 남은 것
- **마법사.** 실행 드라이버를 고르지 않는다. 디버거 장비는 벤치 파일에 손으로 적는다. 설명서를 그렇게 고쳤다.
- **시험하지 못한 것.**
  - 풀린 사본의 비교 실패
  - 실제 release로 돌린 `package-app`
  - 실장비

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- 뿌리 `README.md`·`README.ko.md`의 빌드 절(`dev`, `package-app`, 디버거 템플릿)
- `fixtures/README.md`의 templates 절
- `handover.md`의 `Install::templates` 행

## 리드에게 요청
- ONB-1과 겹치는 파일의 정리
- 디버거 목록과 `DEV-BUILD.txt`를 gate의 `layers`가 볼지
- `tokens-vanishing-slot-file-is-busy`의 조사
- 마법사가 실행 드라이버를 고르게 할지

REPORT ONB-2 df7d183af0456a80e4ff2aa1d47bb7a65a6ea436 gate=PASS
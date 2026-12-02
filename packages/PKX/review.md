# PKX 검토 (별도 보안 검토, Fable 5.2)
- reviewed_commit: 94d9426b8769afb7970fce0a156af37382198300 | base: 6fb47d9a6fdcfc4454df962cdbc1702c5eefe1b0 | verdict: PASS

> 주도 세션이 옮김(요약). 차단과 주요는 없다. 경미 여섯.

## 수행한 검증
- **읽은 것.** `archive.rs` 전체를 비롯해 차이의 보안 관련 파일을 끝까지 읽었다: management, install, trust, `disable_pack_everywhere`, `bodies/packs.rs`, `manager.rs`, `layers.json`.
- **의심 입력.** 따로 둔 시험 크레이트(`target\pkxreview\probe`)로 돌렸다. 거부한 경우 모두 준비 자리에 남은 것이 없었다.
  - 주석 안의 둘째 끝 레코드: `AmbiguousEnd`
  - 끝 레코드 뒤 바이트: `NotZip`
  - deflate 뒤 남는 바이트, 마지막 블록이 없는 스트림: `Corrupt`
  - 선언 0에 출력이 있는 스트림: `Larger`
  - 서술자 CRC 어긋남: `HeaderMismatch`
  - 경로 꼴(끝 점, 끝 공백, `::$DATA`, `//`, `./`, ` `, `a/../`): 모두 `Path`
  - `PACK.TOML`만 있음: `NoManifest`
  - 자신을 나열하지 않은 매니페스트: `Manifest`
  - `ı`/`i`, `ſ`/`s`: 둘 다 따로 써지고 서로 덮지 않음
  - Drop: 준비 폴더가 지워짐
- **코드로 확인한 것.**
  - 디스크 쓰기는 `write_staging` 하나뿐이다. `create_dir`와 `create_new`만 써서 덮어쓰기가 없다.
  - 다이제스트는 쓰기를 막은 핸들 하나로 읽은 바이트로 견주고, 해석도 같은 바이트로 한다.
  - 로컬 레코드는 0부터 빈틈 없이 이어져야 한다.
  - 풀기는 선언 크기의 버퍼로 하고, `Done`이면서 입력을 다 쓰고 출력이 꽉 찬 경우만 받는다.

## 수용 기준 대조
1. 충족.
2. 충족.
3. 충족. 서명으로 읽히는 낱말은 없다.
4. 충족. `miniz_oxide` 0.9.1(MIT OR Zlib OR Apache-2.0), `default-features = false`, `inflate::core`만 쓴다.
5. 보고를 받았다.

## 결함
- **F1 [경미] 준비 폴더 바꿔치기.** 막히지 않는 창이 있다.
  - 창: `stage`가 파일을 쓰고 닫은 뒤 `for_install`이 고정하기 전에, 같은 사용자의 다른 프로세스가 준비 폴더(이름을 예측할 수 있다)의 파일을 바꿀 수 있다. 그러면 `digest_match { subject: archive }`가 바뀐 바이트와 함께 나간다.
  - 덜 다룬 둘: 쓰는 도중 하위 폴더를 접합점으로 바꾸는 것(새 파일이 준비 폴더 밖에 생긴다), `Staged::remove`가 정체를 보지 않고 경로로 지우는 것.
  - 같은 권한 안의 일이라 경미다. 다만 ADR 0060의 「안고 가는 위험」은 이 가운데 첫째만 적었다.
- **F2 [경미] 거부 글의 항목 이름.** 이름의 제어 바이트(ESC 같은 것)가 그대로 stderr에 쓰인다. 60001바이트 이름이면 글 한 줄이 60113바이트가 된다. 계약(「아카이브의 철자 그대로」)대로 한 결과이므로 계약의 문제이기도 하다.
- **F3 [경미] 죽은 프로세스가 남긴 `.hbs-archive-<pid>-<n>`.** 그대로 남고 치우는 길이 없다. 같은 pid와 같은 `<n>`의 다음 설치는 `Staging`으로 실패한다.
- **F4 [경미] 시험이 없는 거부 갈래.** 아래 변이는 지금 시험을 모두 통과한다.
  - `AmbiguousEnd`, `MultiDisk`, `TooManyEntries`, ZIP64 위치자와 덧붙임 id 1
  - 서술자 값 비교, 로컬 플래그·방식·크기·CRC 비교
  - `inflate`의 `read == data.len()`
  - `write_staging` 실패 뒤와 Drop의 `remove`
  - `from_archive`의 `for_install`이나 `act` 실패 뒤 `discard`
- **F5 [경미] `inflate-in-files`는 `miniz_oxide`만 본다.** lock에 있는 `flate2`, `zune-inflate`와, 이름을 바꾼 의존(`package = "miniz_oxide"`)은 보지 않는다.
- **F6 [경미] 링크 거부의 틈.** 만든 쪽이 Unix가 아닌 항목은 외부 속성 상위에 링크 모드를 실어도 일반 파일로 풀린다. 자리 밖 쓰기는 없다. 문서의 「링크 항목은 거부」와 다르다.

## 계약의 문제
- F2의 이름 표시 방식(제어 문자, 길이).
- ADR 0060의 「안고 가는 위험」이 모자람(F1).
- 설계 16장과 설계 README의 옛 zip 문장.

## 확인하지 못한 것
- `pack.manage` 답의 긴 거부 글과 제어 줄 한도 256 KiB.
- 272 MiB 아카이브와 파일 4096개의 시간과 메모리.
- `MultiDisk`, `TooManyEntries`, 위치자의 실행.
- 다른 사용자 계정.
- gate.
- 화면.

REVIEW PKX 94d9426b8769afb7970fce0a156af37382198300 verdict=PASS
---
title: ARGVUS Connect
description: Linux 데스크톱에서 FUSE를 통해 읽기 전용 폴더로 마운트되는 Google Drive.
---

# ARGVUS Connect

ARGVUS Connect는 Linux 데스크톱에서 Google Drive를 폴더로 보여 줍니다. 폴더는 FUSE3으로 마운트되며 읽기 전용입니다. 파일을 열고, 읽고, 복사할 수 있지만 여기에 쓰려고 하면 `Read-only file system` 오류로 실패합니다. 이 버전에는 파일 업로드와 양방향 동기화가 포함되지 않습니다.

ARGVUS Connect는 독립적이고 선택적인 프로젝트입니다. ARGVUS 데스크톱이 필요하지 않지만 함께 사용할 수 있습니다. `argvus`가 설치되어 있으면 `argvus connect`로 실행할 수 있고, ARGVUS의 테마와 언어를 따릅니다.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## 제한 사항

- 폴더는 읽기 전용입니다. 업로드, 편집, 삭제, 새 폴더 만들기는 지원하지 않습니다.
- Google 포토는 지원하지 않습니다. 2025년 3월 31일부터 Google Photos Library API는 앱이 직접 만든 미디어에만 접근할 수 있으므로, 사진 보관함 전체를 마운트할 수 없습니다.
- Google 문서, 스프레드시트, 프레젠테이션은 브라우저에서 열리는 링크 파일로 나타납니다(아래 폴더 섹션 참조).

## 패키지

| 패키지 | 필수 | 제공하는 것 |
|---|---|---|
| `argvus-connect` | 예 | `argvus-connect` 명령, 창, 터미널 인터페이스, 백그라운드 서비스, 데스크톱 항목. `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs`, `glibc`에 의존합니다. ARGVUS 데스크톱은 필요하지 않습니다. |
| `argvus` | 선택 | `argvus connect` 명령, 그리고 ARGVUS 테마와 언어. |
| `gnome-keyring` | 선택, 권장 | Google 로그인 정보를 저장합니다. 모든 Secret Service 제공자를 사용할 수 있습니다. |

```bash
sudo pacman -S argvus-connect
```

`argvus-connect`가 설치되어 있지 않으면 `argvus connect`는 중단되고 설치 명령을 보여 줍니다.

## Google 클라이언트 설정

ARGVUS Connect에는 Google 클라이언트가 포함되어 있지 않습니다. 각 사용자가 자신의 Google Cloud 프로젝트에서 OAuth 클라이언트를 만듭니다.

1. Google Cloud 콘솔에서 프로젝트를 만듭니다.
2. 해당 프로젝트에서 **Google Drive API**를 사용 설정합니다.
3. **OAuth 동의 화면**을 구성합니다. **외부(External)**를 선택하고 범위 `https://www.googleapis.com/auth/drive.readonly`를 추가합니다.
4. 앱이 **테스트(Testing)** 상태인 동안에는 자신의 Google 계정을 **테스트 사용자**로 추가합니다. Google은 테스트 중인 앱의 새로 고침 토큰을 7일 후 만료시키므로, 앱을 게시(**In production**)하지 않는 한 매주 다시 로그인해야 합니다.
5. `drive.readonly`는 제한된 범위이므로, Google이 확인하지 않은 앱에는 "Google hasn't verified this app" 경고가 표시됩니다. 개인적으로 사용하는 경우에는 이 경고를 넘어서 계속할 수 있습니다.
6. 유형이 **Desktop app**인 OAuth 클라이언트 ID를 만듭니다.
7. JSON 파일을 내려받은 뒤 다음 방법 중 하나로 ARGVUS Connect에 전달합니다.

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

창에서는 **Set up Google client**를 사용한 뒤 **Import client file**을 선택하거나, 클라이언트 ID와 비밀 값을 붙여 넣을 수 있습니다. 클라이언트를 바꾸면 로그아웃됩니다. 로그인은 그것을 발급한 클라이언트에 속하기 때문입니다.

## 로그인과 마운트

```bash
argvus-connect login
```

명령은 로그인 주소를 보여 주고, 디스플레이를 사용할 수 있으면 브라우저에서 엽니다. 로그인은 `127.0.0.1`에서 제공되는 페이지에서 완료됩니다. 명령은 결과를 기다립니다. 완료되지 않은 로그인은 5분 후 자동으로 중단됩니다.

로그인에 성공하면 `mount.automount`가 켜져 있을 때(기본값) Google Drive가 `~/Google Drive`에 마운트됩니다. 수동으로 마운트하거나 마운트 해제할 수도 있습니다.

```bash
argvus-connect mount
argvus-connect unmount
```

## 폴더

- 기본 마운트 지점은 `~/Google Drive`입니다. 다른 절대 경로를 쓰려면 설정의 `mount.path`를 지정합니다. 폴더가 없으면 만들어집니다. 비어 있지 않은 디렉터리는 그 안의 파일이 숨겨지기 때문에 거부됩니다.
- 폴더에 쓰려고 하면 `Read-only file system`으로 실패합니다.
- Google 문서, 스프레드시트, 프레젠테이션 등 Google 기본 파일은 `.desktop` 링크 파일로 나타납니다(예: `Plan.desktop`). 이 파일을 열면 문서가 브라우저에서 열립니다. 웹 링크가 없는 기본 파일과 휴지통에 있는 파일은 표시되지 않습니다.
- 파일 이름의 `/`는 `／`(전각 슬래시)로 표시됩니다. 같은 폴더의 두 항목 이름이 같으면 두 번째 항목에 번호가 붙습니다: `보고서 (2).pdf`, 또는 폴더나 확장자가 없는 이름이면 `Photos (2)`. 번호는 재시작 후에도 그대로 유지됩니다.
- Google Drive의 변경 사항은 기본적으로 60초마다 확인됩니다. 창이나 터미널 인터페이스의 **Check for changes**, 또는 `argvus-connect sync`로 지금 확인할 수 있습니다.

## 인터페이스

| 명령 | 결과 |
|---|---|
| `argvus-connect` | 디스플레이가 있으면 GTK 창을 엽니다. 없으면 터미널 인터페이스를 엽니다. |
| `argvus-connect --gui` | GTK 창을 엽니다. |
| `argvus-connect --tui` | 터미널 인터페이스를 엽니다. 터미널 밖에서 시작하면 ARGVUS가 설치되어 있을 때 `argvus tui-terminal`을 통해 터미널 창을 엽니다. |
| `argvus-connect status [--json]` | 계정, 마운트, 업데이트, 캐시를 보여 줍니다. `--json`은 상태를 JSON으로 출력합니다. |
| `argvus-connect configure` | Google 클라이언트를 설정합니다(`--client-id`와 `--client-secret`, 또는 `--credentials-file`). |
| `argvus-connect login` | Google Drive에 로그인하고 결과를 기다립니다. |
| `argvus-connect logout` | 로그아웃합니다. |
| `argvus-connect mount`, `unmount` | 폴더를 마운트하거나 마운트 해제합니다. |
| `argvus-connect sync` | Google Drive의 변경 사항을 지금 확인합니다. |
| `argvus-connect clear-cache` | 내려받은 파일 블록을 삭제합니다. |

`--gui`와 `--tui`는 함께 쓸 수 없습니다. 같은 명령을 같은 인수와 함께 `argvus connect`로도 쓸 수 있습니다(예: `argvus connect --tui`, `argvus connect sync`).

창과 터미널 인터페이스는 같은 상태를 보여 주고 같은 작업을 제공합니다.

## 세션과 함께 시작

창과 터미널 인터페이스는 **Start with the session**을 제공합니다. 이 옵션은 systemd 사용자 유닛 `argvus-connect.service`를 사용 설정합니다. 사용 설정되어 있으면 로그인할 때 폴더가 마운트됩니다. **Do not start with the session**은 유닛을 사용 해제합니다. 사용 설정하지 않아도, 인터페이스나 명령이 필요로 할 때 백그라운드 서비스가 시작됩니다.

## 로그아웃, 마운트 해제, 캐시

- **Sign out**은 폴더를 마운트 해제하고, 키링에 저장된 로그인 정보를 삭제하며, 캐시와 인덱스 스냅샷을 지웁니다. ARGVUS Connect는 Google에 승인을 취소하라고 요청하지 않습니다.
- **Unmount**는 파일 관리자에서 폴더를 제거합니다. 파일은 Google Drive에 그대로 남습니다. 폴더 안의 파일이 열려 있으면 폴더는 즉시 분리되고, 열린 파일은 닫힐 때까지 계속 읽을 수 있습니다. 폴더가 여전히 제자리에 있으면 마운트 해제는 파일이 아직 열려 있다고 알립니다. 파일을 닫은 뒤 다시 마운트 해제하세요.
- **Clear cache**는 내려받은 복사본을 삭제합니다. 다시 열면 다시 내려받습니다.

캐시와 인덱스 스냅샷은 `$XDG_CACHE_HOME/argvus/connect`(기본값 `~/.cache/argvus/connect`)에 저장됩니다. 캐시는 최대 `cache.limit_mib` MiB의 파일 블록을 보관합니다.

## 설정

설정 파일은 `$XDG_CONFIG_HOME/argvus/connect/config.toml`(기본값 `~/.config/argvus/connect/config.toml`)입니다. OAuth 클라이언트가 들어 있으므로 비공개(모드 0600)입니다. 백그라운드 서비스가 이 파일을 씁니다. 창, 터미널 인터페이스, 명령줄은 서비스를 통해 설정을 바꿉니다.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| 키 | 기본값 | 의미 |
|---|---|---|
| `google.client_id`, `google.client_secret` | 비어 있음 | 자신의 OAuth 클라이언트(Desktop app). |
| `mount.path` | `~/Google Drive` | 마운트 지점. 절대 경로여야 합니다. |
| `mount.automount` | `true` | 로그인된 계정으로 서비스가 시작될 때 드라이브를 마운트합니다. |
| `cache.limit_mib` | `2048` | 내려받은 파일 블록에 쓸 디스크 공간(MiB). 최소값은 64입니다. |
| `sync.poll_interval_seconds` | `60` | 원격 변경 확인 사이의 간격(초). 최소값은 15입니다. |

새로 고침 토큰은 이 파일에 없습니다. GNOME Keyring 같은 Secret Service 키링에 저장됩니다.

## 문제 해결

- **매주 로그아웃됨.** 앱이 **Testing** 상태이며, Google은 7일 후 토큰을 만료시킵니다. `argvus-connect login`으로 다시 로그인하거나, Google Cloud 콘솔에서 앱을 게시(**In production**)하세요.
- **"Google hasn't verified this app" 경고.** 직접 만든 앱이라면 예상되는 동작입니다. 개인적으로 사용한다면 계속 진행하세요.
- **"No keyring service is running"(실행 중인 키링 서비스 없음).** `gnome-keyring` 또는 다른 Secret Service 제공자를 설치하고 시작한 뒤 다시 로그인하세요. 키링이 잠겨 있다는 메시지("키링이 잠겨 있습니다")가 나오면 잠금을 해제한 뒤 다시 시도하세요.
- **"Files … are still open"(열린 파일 있음), 또는 마운트 해제 시 "Device or resource busy".** 프로그램이 폴더의 파일을 사용하고 있습니다. 파일을 닫고 다시 마운트 해제하세요.
- **마운트 시 "is not empty".** 마운트 지점에 이미 파일이 있습니다. 그 폴더를 옮기거나 비우거나, `mount.path`를 다른 디렉터리로 설정하세요.
- **"Google Drive cannot be reached"(Google Drive에 연결할 수 없음).** 네트워크 연결을 확인한 뒤 `argvus-connect sync`를 실행하세요.
- **"The cache cannot be used"(캐시를 사용할 수 없음).** `argvus-connect clear-cache`를 실행하세요. 계속되면 `$XDG_CACHE_HOME/argvus/connect`의 여유 디스크 공간을 확인하세요.
- **서비스 로그.** `journalctl --user -u argvus-connect.service`를 실행하세요.

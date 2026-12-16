---
title: ARGVUS Connect
description: Linux デスクトップの Google ドライブを、FUSE を通じて読み取り専用のフォルダーとしてマウントします。
---

# ARGVUS Connect

ARGVUS Connect は、Linux デスクトップで Google ドライブをフォルダーとして表示します。フォルダーは FUSE3 でマウントされ、読み取り専用です。ファイルを開く、読む、コピーすることはできますが、書き込もうとすると `Read-only file system` で失敗します。このバージョンでは、ファイルのアップロードと双方向の同期は含まれません。

ARGVUS Connect は独立したオプションのプロジェクトです。ARGVUS デスクトップは必要ありませんが、組み合わせて使えます。`argvus` がインストールされていれば、`argvus connect` で起動でき、ARGVUS のテーマと言語に従います。

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## 制限事項

- フォルダーは読み取り専用です。アップロード、編集、削除、新しいフォルダーの作成はサポートされていません。
- Google フォトはサポートされていません。2025 年 3 月 31 日以降、Google Photos Library API は、アプリ自身が作成したメディアにしかアクセスできないため、写真ライブラリ全体をマウントすることはできません。
- Google ドキュメント、スプレッドシート、スライドは、ブラウザーで開くリンクファイルとして表示されます（下のフォルダーの節を参照）。

## パッケージ

| パッケージ | 必須 | 提供するもの |
|---|---|---|
| `argvus-connect` | はい | `argvus-connect` コマンド、ウィンドウ、ターミナルインターフェース、バックグラウンドサービス、デスクトップエントリー。`dbus`、`fuse3`、`gtk4`、`glib2`、`hicolor-icon-theme`、`xdg-utils`、`gcc-libs`、`glibc` に依存します。ARGVUS デスクトップは不要です。 |
| `argvus` | 任意 | `argvus connect` コマンド、および ARGVUS のテーマと言語。 |
| `gnome-keyring` | 任意（推奨） | Google のサインイン情報を保存します。Secret Service に対応する任意のプロバイダーを使えます。 |

```bash
sudo pacman -S argvus-connect
```

`argvus-connect` がインストールされていない場合、`argvus connect` は停止し、インストールコマンドを表示します。

## Google クライアントの設定

ARGVUS Connect には Google クライアントが含まれていません。ユーザーごとに、**Google Auth Platform** で自分の Google Cloud プロジェクトに OAuth クライアントを作成します。Google Auth Platform での変更が反映されるまで数分かかることがあります。

1. [Google Cloud コンソール](https://console.cloud.google.com/)を開き、プロジェクトを作成するか、画面上部のプロジェクト選択で既存のプロジェクトを選びます。
2. Google Drive API を有効にします。**APIs & Services** > **Library** を開き、**Google Drive API** を検索して **Enable** を選びます。
3. **Google Auth Platform** を開きます。プロジェクトにまだ設定がない場合は **Get started** を選び、次を入力します。
   - **App information**: アプリ名（例: "ARGVUS Connect"）とサポート用のメールアドレス；
   - **Audience**: **External**；
   - **Contact information**: 自分のメールアドレス。

   ユーザーデータポリシーに同意し、**Create** を選びます。
4. **Data Access** > **Add or remove scopes** を開き、`https://www.googleapis.com/auth/drive.readonly` を追加します（Google Drive API、`.../auth/drive.readonly` として表示されます）。次に **Update** と **Save** を選びます。これは制限付きスコープです。ARGVUS Connect はファイルを読み取るだけです。
5. **Audience** で、アプリの公開方法を選びます。選択肢は 2 つあります。
   - **Testing**（既定）: **Test users** の **Add users** を選び、サインインに使う Google アカウントを正確に追加します。一覧に載ったアカウントだけがサインインできます。Testing 中のアプリのサインインは 7 日後に失効するため、毎週サインインし直す必要があります。
   - **In production**: **Publish app** を選びます。テストユーザーは不要で、サインインは毎週失効しません。Google が検証していないアプリのため、ブラウザに「Google hasn't verified this app」と表示されます。**Advanced** を選び、アプリに進んでアクセスを許可してください。自分だけで使う場合、検証は不要です。
6. **Clients** > **Create client** を開き、**Application type** を **Desktop app** にして、任意の名前を入力し **Create** を選びます。クライアントの JSON ファイルをダウンロードします。ダイアログのダウンロードボタン、またはクライアント一覧から後で取得できます。
7. 次のいずれかの方法で、クライアントを ARGVUS Connect に渡します。

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

ウィンドウでは **Google クライアントを設定** から **クライアントファイルを読み込む** を使うか、クライアント ID とシークレットを貼り付けます。クライアントを変更するとサインアウトされます。サインインは、それを発行したクライアントに紐付いているためです。続けて、次のセクションで説明するように `argvus-connect login` でサインインします。

## サインインとマウント

```bash
argvus-connect login
```

このコマンドはサインインの URL を表示し、ディスプレイがあればブラウザーで開きます。サインインは `127.0.0.1` で提供されるページで完了します。コマンドは結果を待ちます。完了しないサインインは、5 分後に自動的に中止されます。

サインインが成功すると、`mount.automount` が有効（既定値）であれば、Google ドライブは `~/Google Drive` にマウントされます。手動でマウントやアンマウントも行えます。

```bash
argvus-connect mount
argvus-connect unmount
```

## フォルダー

- 既定のマウントポイントは `~/Google Drive` です。別の絶対パスを使うには、設定の `mount.path` を指定します。フォルダーが存在しない場合は作成されます。空でないディレクトリは、中のファイルが隠れてしまうため拒否されます。
- フォルダーへの書き込みは `Read-only file system` で失敗します。
- Google ドキュメント、スプレッドシート、スライド、その他の Google ネイティブファイルは、`.desktop` リンクファイルとして表示されます（例: `Plan.desktop`）。開くと、ドキュメントがブラウザーで開きます。Web リンクのないネイティブファイルと、ゴミ箱内のファイルは表示されません。
- ファイル名の `/` は `／`（全角スラッシュ）として表示されます。同じフォルダー内で二つの項目の名前が同じ場合、二つ目には番号が付きます（例: `報告書 (2).pdf`）。拡張子のないファイルやフォルダーの場合は `Photos (2)` となります。番号は再起動後も変わりません。
- Google ドライブの変更は、既定では 60 秒ごとに確認されます。ウィンドウやターミナルインターフェースの **Check for changes**、または `argvus-connect sync` で、今すぐ確認できます。

## インターフェース

| コマンド | 結果 |
|---|---|
| `argvus-connect` | ディスプレイがあれば GTK ウィンドウを開きます。なければターミナルインターフェースを開きます。 |
| `argvus-connect --gui` | GTK ウィンドウを開きます。ウィンドウは ARGVUS Control Center と同じ `1380 × 840` のサイズで開きます。ARGVUS では、画面中央にフローティング表示されます。 |
| `argvus-connect --tui` | ターミナルインターフェースを開きます。ターミナル外から起動された場合、ARGVUS がインストールされていれば `argvus tui-terminal` を通じてターミナルウィンドウを開きます。 |
| `argvus-connect status [--json]` | アカウント、マウント、更新、キャッシュを表示します。`--json` を付けると、状態を JSON で出力します。 |
| `argvus-connect configure` | Google クライアントを設定します（`--client-id` と `--client-secret`、または `--credentials-file`）。 |
| `argvus-connect login` | Google ドライブにサインインし、結果を待ちます。 |
| `argvus-connect logout` | サインアウトします。 |
| `argvus-connect mount`、`unmount` | フォルダーをマウントまたはアンマウントします。 |
| `argvus-connect sync` | Google ドライブの変更を今すぐ確認します。 |
| `argvus-connect clear-cache` | ダウンロード済みのファイルブロックを削除します。 |

`--gui` と `--tui` は同時に指定できません。同じコマンドは、同じ引数で `argvus connect` としても使えます（例: `argvus connect --tui`、`argvus connect sync`）。

ウィンドウとターミナルインターフェースは同じ状態を表示し、同じ操作を提供します。

## セッションとともに起動

ウィンドウとターミナルインターフェースは **Start with the session** を提供します。これは systemd ユーザーユニット `argvus-connect.service` を有効にします。有効な場合、ログイン時にフォルダーがマウントされます。**Do not start with the session** を選ぶと、ユニットは無効になります。無効でも、インターフェースやコマンドが必要とするとき、バックグラウンドサービスが起動します。

## サインアウト、アンマウント、キャッシュ

- **Sign out** は、フォルダーをアンマウントし、キーリングに保存されたサインイン情報を削除し、キャッシュとインデックスのスナップショットを消去します。ARGVUS Connect は、認可を取り消すよう Google に要求しません。
- **Unmount** は、ファイルマネージャーからフォルダーを取り除きます。ファイルは Google ドライブに残ります。フォルダー内のファイルが開かれている場合、フォルダーはすぐに切り離され、開いているファイルは閉じられるまで読み取りを続けられます。フォルダーがまだ残っている場合、アンマウントはファイルが開いていることを報告します。ファイルを閉じてから、もう一度アンマウントしてください。
- **Clear cache** は、ダウンロード済みのコピーを削除します。次に開くとき、再びダウンロードされます。

キャッシュとインデックスのスナップショットは `$XDG_CACHE_HOME/argvus/connect` に保存されます（既定は `~/.cache/argvus/connect`）。キャッシュには、最大 `cache.limit_mib` MiB のファイルブロックが保持されます。

## 設定

設定ファイルは `$XDG_CONFIG_HOME/argvus/connect/config.toml` です（既定は `~/.config/argvus/connect/config.toml`）。OAuth クライアントを含むため、非公開（モード 0600）です。ファイルはバックグラウンドサービスが書き込みます。ウィンドウ、ターミナルインターフェース、コマンドラインは、サービスを通じて設定を変更します。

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

| キー | 既定値 | 意味 |
|---|---|---|
| `google.client_id`、`google.client_secret` | 空 | 自分の OAuth クライアント（Desktop app）。 |
| `mount.path` | `~/Google Drive` | マウントポイント。絶対パスである必要があります。 |
| `mount.automount` | `true` | サインイン済みアカウントでサービスが起動したとき、ドライブをマウントします。 |
| `cache.limit_mib` | `2048` | ダウンロード済みファイルブロックに使うディスク容量（MiB）。最小値は 64。 |
| `sync.poll_interval_seconds` | `60` | リモートの変更を確認する間隔（秒）。最小値は 15。 |

更新トークンはこのファイルにはありません。Secret Service のキーリング（例: GNOME Keyring）に保存されます。

## トラブルシューティング

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied)。ブラウザで選んだ Google アカウントがテストユーザーではありません。**Audience** > **Test users** に追加するか、アプリを公開してから、`argvus-connect login` をもう一度実行してください。
- **毎週サインアウトされる。** アプリが **Testing** ステータスにあり、Google が 7 日後にサインインを失効させています。`argvus-connect login` で再びサインインするか、アプリを公開（**Audience** > **Publish app**）してください。
- **「Google hasn't verified this app」の警告。** 自分で作成したアプリでは、本番モードでも想定どおりです。**Advanced** を選び、個人で使う場合は続行してください。
- **「No keyring service is running」（キーリングサービスが動作していない）。** `gnome-keyring` などの Secret Service プロバイダーをインストールして起動し、再度サインインしてください。キーリングがロックされている場合（「キーリングがロックされています」）は、ロックを解除してからもう一度試してください。
- **「Files … are still open」（ファイルがまだ開かれている）、またはアンマウント時の「Device or resource busy」。** フォルダー内のファイルをプログラムが使用しています。閉じてからもう一度アンマウントしてください。
- **マウント時の「is not empty」。** マウントポイントにすでにファイルがあります。そのフォルダーを移動または空にするか、`mount.path` を別のディレクトリに設定してください。
- **「Google Drive cannot be reached」（Google ドライブに接続できない）。** ネットワーク接続を確認してから、`argvus-connect sync` を実行してください。
- **「The cache cannot be used」（キャッシュを使用できない）。** `argvus-connect clear-cache` を実行してください。解決しない場合は、`$XDG_CACHE_HOME/argvus/connect` の空き容量を確認してください。
- **サービスのログ。** `journalctl --user -u argvus-connect.service` を実行してください。

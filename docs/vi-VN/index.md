---
title: ARGVUS Connect
description: Google Drive trên máy tính Linux, được gắn như một thư mục đọc và ghi qua FUSE.
---

# ARGVUS Connect

ARGVUS Connect hiển thị Google Drive của bạn như một thư mục trên máy tính Linux. Thư mục được gắn bằng FUSE3 và chấp nhận thay đổi: bạn có thể mở và sao chép tệp từ đó, sao chép tệp mới vào đó, chỉnh sửa và ghi đè tệp, tạo thư mục, đổi tên và di chuyển tệp hoặc thư mục, và xóa chúng. Thay đổi được gửi trực tiếp đến Google Drive. Xóa sẽ chuyển mục vào thùng rác của Google Drive. Không có bản sao ngoại tuyến hay đồng bộ hai chiều: thay đổi thực hiện ở nơi khác sẽ xuất hiện trong thư mục sau lần kiểm tra định kỳ.

ARGVUS Connect là một dự án độc lập và tùy chọn. Nó không cần máy tính ARGVUS, nhưng hoạt động tốt cùng với nó: khi `argvus` được cài đặt, lệnh `argvus connect` sẽ khởi chạy ARGVUS Connect và ứng dụng này theo chủ đề và ngôn ngữ của ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Giới hạn

- Không hỗ trợ Google Ảnh. Từ ngày 31 tháng 3 năm 2025, Google Photos Library API chỉ cho phép truy cập vào các phương tiện do chính ứng dụng tạo ra, nên không thể gắn toàn bộ thư viện ảnh.
- Tài liệu, Trang tính và Bản trình bày của Google xuất hiện dưới dạng tệp liên kết, mở trong trình duyệt (xem phần về thư mục bên dưới). Chúng có thể đổi tên, di chuyển và xóa vào thùng rác, nhưng nội dung không thể chỉnh sửa qua thư mục.
- Một chương trình ghi đè lên các byte đã gửi đến Google Drive, trong tệp lớn hơn 8 MiB được ghi tuần tự, sẽ nhận lỗi I/O.
- `fsync` không buộc tải lên. Việc tải lên diễn ra khi chương trình đóng tệp.
- Thay đổi quyền và chủ sở hữu (`chmod`, `chown`) vẫn thành công nhưng bị bỏ qua, vì Google Drive không lưu chúng.
- Nếu thư mục bị gỡ trong khi một tệp vẫn đang được ghi, các thay đổi cuối cùng của tệp đó sẽ bị mất.
- Không có truy cập ngoại tuyến tới các thay đổi và không có đồng bộ hai chiều.

## Gói

| Gói | Bắt buộc | Cung cấp |
|---|---|---|
| `argvus-connect` | Có | Lệnh `argvus-connect`, cửa sổ, giao diện terminal, dịch vụ nền và mục trên máy tính. Phụ thuộc vào `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` và `glibc`. Không cần máy tính ARGVUS. |
| `argvus` | Không bắt buộc | Lệnh `argvus connect`, cùng chủ đề và ngôn ngữ ARGVUS. |
| `gnome-keyring` | Không bắt buộc, được khuyến nghị | Lưu thông tin đăng nhập Google. Có thể dùng bất kỳ nhà cung cấp Secret Service nào. |

```bash
sudo pacman -S argvus-connect
```

Khi `argvus-connect` chưa được cài đặt, `argvus connect` sẽ dừng lại và hiển thị lệnh cài đặt.

## Thiết lập ứng dụng khách Google

ARGVUS Connect không đi kèm ứng dụng khách Google. Mỗi người dùng tự tạo một ứng dụng khách OAuth trong dự án Google Cloud của mình, tại **Google Auth Platform**. Các thay đổi trong Google Auth Platform có thể mất vài phút mới có hiệu lực.

1. Mở [bảng điều khiển Google Cloud](https://console.cloud.google.com/) và tạo một dự án, hoặc chọn một dự án có sẵn trong bộ chọn dự án ở đầu trang.
2. Bật Google Drive API: vào **APIs & Services** > **Library**, tìm **Google Drive API** rồi chọn **Enable**.
3. Mở **Google Auth Platform**. Nếu dự án chưa có cấu hình, chọn **Get started** và điền:
   - **App information**: tên ứng dụng (ví dụ "ARGVUS Connect") và email hỗ trợ của bạn;
   - **Audience**: **External**;
   - **Contact information**: email của bạn.

   Chấp nhận chính sách dữ liệu người dùng rồi chọn **Create**.
4. Vào **Data Access** > **Add or remove scopes**, thêm `https://www.googleapis.com/auth/drive` (hiển thị là Google Drive API, `.../auth/drive`), rồi chọn **Update** và **Save**. Đây là phạm vi bị hạn chế. Phạm vi này cho phép ARGVUS Connect đọc và ghi các tệp trong Google Drive của bạn. Nếu danh sách đã có `https://www.googleapis.com/auth/drive.readonly`, bạn có thể giữ nguyên; chính phạm vi đầy đủ mới cho phép thay đổi.
5. Chọn trong **Audience** cách xuất bản ứng dụng. Có hai tùy chọn:
   - **Testing** (mặc định): trong **Test users**, chọn **Add users** và thêm đúng tài khoản Google bạn sẽ đăng nhập. Chỉ các tài khoản được liệt kê mới đăng nhập được. Google làm hết hạn đăng nhập của ứng dụng ở trạng thái Testing sau 7 ngày, nên bạn phải đăng nhập lại mỗi tuần.
   - **In production**: chọn **Publish app**. Không cần người dùng thử nghiệm, và đăng nhập không hết hạn hằng tuần. Vì Google chưa xác minh ứng dụng, trình duyệt hiển thị "Google hasn't verified this app": chọn **Advanced**, vào ứng dụng và cho phép truy cập. Việc xác minh không cần thiết cho mục đích sử dụng cá nhân.
6. Vào **Clients** > **Create client**, đặt **Application type** là **Desktop app**, nhập tên tùy ý và chọn **Create**. Tải tệp JSON của ứng dụng khách bằng nút tải xuống trong hộp thoại, hoặc sau này từ danh sách ứng dụng khách.
7. Đưa ứng dụng khách cho ARGVUS Connect theo một trong các cách sau:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Trong cửa sổ, dùng **Thiết lập ứng dụng khách Google** rồi **Nhập tệp ứng dụng khách**, hoặc dán mã và bí mật của ứng dụng khách. Đổi ứng dụng khách sẽ đăng xuất bạn, vì phiên đăng nhập thuộc về ứng dụng khách đã cấp nó. Sau đó, đăng nhập bằng `argvus-connect login` như mô tả trong mục tiếp theo.

## Đăng nhập và gắn

```bash
argvus-connect login
```

Lệnh hiển thị địa chỉ đăng nhập và mở nó trong trình duyệt khi có màn hình. Việc đăng nhập hoàn tất trên một trang được phục vụ tại `127.0.0.1`. Lệnh chờ kết quả. Phiên đăng nhập chưa hoàn tất sẽ tự dừng sau năm phút.

Sau khi đăng nhập thành công, Google Drive được gắn tại `~/Google Drive` nếu `mount.automount` được bật, đây là mặc định. Bạn cũng có thể gắn và gỡ thủ công:

```bash
argvus-connect mount
argvus-connect unmount
```

Các tài khoản đã đăng nhập trước khi hỗ trợ ghi chỉ có quyền đọc. Thư mục vẫn chỉ đọc, và dòng **Quyền truy cập** hiển thị giá trị **Chỉ đọc** kèm dòng thứ hai “Hãy đăng nhập lại và cho phép thay đổi tệp của bạn” (`argvus-connect status` in dòng này bên dưới giá trị). Cửa sổ và giao diện terminal sau đó lại hiển thị **Sign in**. Thêm phạm vi `https://www.googleapis.com/auth/drive` trong **Data Access** (bước 4 ở trên), rồi đăng nhập lại để bật ghi.

Đăng nhập lại bằng **cùng** tài khoản (ví dụ để cho phép thay đổi) sẽ giữ danh sách tệp và bộ nhớ đệm. Thư mục được gắn lại với quyền mới nếu trước đó đã được gắn, hoặc khi `mount.automount` được bật, mặc định là bật. Đăng nhập bằng **tài khoản khác** sẽ thay thế tất cả.

## Thư mục

- Điểm gắn mặc định là `~/Google Drive`. Đặt `mount.path` trong cấu hình để dùng một đường dẫn tuyệt đối khác. Thư mục được tạo nếu chưa có. Thư mục không rỗng sẽ bị từ chối, vì các tệp bên trong sẽ bị ẩn.
- Tài liệu, Trang tính, Bản trình bày và các tệp gốc khác của Google xuất hiện dưới dạng tệp liên kết `.desktop`, ví dụ `Plan.desktop`. Mở một tệp sẽ mở tài liệu trong trình duyệt. Các tệp gốc không có liên kết web và các tệp trong thùng rác sẽ không được hiển thị.
- Dấu `/` trong tên tệp được hiển thị thành `／` (dấu gạch chéo toàn chiều rộng). Khi hai mục trong cùng một thư mục có cùng tên, mục thứ hai sẽ có số: `báo cáo (2).pdf`, hoặc `Photos (2)` đối với thư mục hoặc tên không có phần mở rộng. Các số giữ nguyên sau khi khởi động lại.
- Thay đổi trên Google Drive được kiểm tra mỗi 60 giây theo mặc định. **Check for changes** trong cửa sổ hoặc giao diện terminal, hoặc `argvus-connect sync`, sẽ kiểm tra ngay.

### Ghi vào thư mục

- Bạn có thể tạo thư mục, sao chép tệp mới vào thư mục, ghi đè hoặc chỉnh sửa tệp hiện có, đổi tên và di chuyển tệp hoặc thư mục (kể cả giữa các thư mục), và xóa tệp cùng thư mục rỗng.
- Xóa sẽ chuyển mục vào **thùng rác của Google Drive**, nơi có thể khôi phục. Đổi tên một tệp sang tên của tệp đã có sẽ chuyển tệp bị thay thế vào thùng rác.
- Thư mục không rỗng không thể gỡ bỏ. Chương trình nhận `Directory not empty`; hãy làm rỗng thư mục trước.
- Các bản tải lên không được giữ như bản sao cục bộ. Tệp được ghi từ đầu đến cuối (ví dụ bằng `cp`, `rsync` hoặc trình quản lý tệp) được gửi đến Google Drive theo từng phần 8 MiB trong khi đang ghi, chỉ dùng bộ nhớ; tệp đến 8 MiB ở lại trong bộ nhớ cho đến khi đóng. Chỉ khi một chương trình ghi không theo thứ tự hoặc chỉnh sửa tệp hiện có tại chỗ, nội dung mới được giữ trong một tệp tạm vô danh, tại `~/.cache/argvus/connect/uploads`, cho đến khi tải lên xong. Tệp này không có tên và được tự động xóa, kể cả sau khi hệ thống gặp sự cố.
- Việc tải lên hoàn tất khi chương trình đóng tệp. Lỗi được báo cho chương trình khi đóng: nếu dung lượng lưu trữ Google Drive đã đầy sẽ có `No space left on device`, còn nếu mất quyền sẽ có `Permission denied`.
- Dung lượng trống do `df` và trình quản lý tệp hiển thị là hạn mức lưu trữ của Google Drive.
- Nếu Google Drive từ chối một thay đổi, trạng thái sẽ hiển thị sự cố "Một thay đổi trong thư mục chưa tới được Google Drive: …" kèm lý do.

## Giao diện

| Lệnh | Kết quả |
|---|---|
| `argvus-connect` | Mở giao diện đã chọn trong ARGVUS (xem phần bên dưới). Nếu chưa có lựa chọn đó, mở cửa sổ GTK khi có màn hình, và mở giao diện terminal nếu không có. |
| `argvus-connect --gui` | Mở cửa sổ GTK. Cửa sổ mở với kích thước `1380 × 840`, bằng kích thước của ARGVUS Control Center; trong ARGVUS, cửa sổ nổi và được căn giữa trên màn hình. |
| `argvus-connect --tui` | Mở giao diện terminal. Khi khởi chạy bên ngoài terminal, lệnh mở một cửa sổ terminal qua `argvus tui-terminal` nếu ARGVUS đã được cài đặt. |
| `argvus-connect status [--json]` | Hiển thị tài khoản, việc gắn, quyền truy cập, cập nhật và bộ nhớ đệm. `--json` in trạng thái dưới dạng JSON. |
| `argvus-connect configure` | Đặt ứng dụng khách Google (`--client-id` cùng `--client-secret`, hoặc `--credentials-file`). |
| `argvus-connect login` | Đăng nhập Google Drive và chờ kết quả. |
| `argvus-connect logout` | Đăng xuất. |
| `argvus-connect mount`, `unmount` | Gắn hoặc gỡ thư mục. |
| `argvus-connect sync` | Kiểm tra thay đổi trên Google Drive ngay bây giờ. |
| `argvus-connect clear-cache` | Xóa các khối tệp đã tải xuống. |

`--gui` và `--tui` không thể dùng cùng nhau. Các lệnh tương tự cũng có sẵn dưới dạng `argvus connect` với cùng đối số, ví dụ `argvus connect --tui` hoặc `argvus connect sync`.

Chỉ một cửa sổ ARGVUS Connect chạy tại một thời điểm. `argvus-connect --gui` đưa cửa sổ đang mở lên trước thay vì mở cửa sổ khác: trên Hyprland, cửa sổ được lấy tiêu điểm và Hyprland chuyển sang workspace của nó. Ngoài Hyprland, lần khởi chạy thứ hai được chuyển cho cửa sổ đang chạy. `--tui` khởi chạy bên ngoài terminal, chẳng hạn từ menu hoặc phím tắt, sẽ lấy tiêu điểm cửa sổ terminal ARGVUS Connect đang mở; nếu không có, nó mở một cửa sổ mới, và tệp khóa `argvus-connect-tui.lock` trong `$XDG_RUNTIME_DIR` ngăn hai lần khởi chạy liên tiếp mở hai cửa sổ. Ngoài Hyprland, cửa sổ terminal đang mở không được phát hiện nên lần khởi chạy sau sẽ mở thêm một cửa sổ. `--tui` khởi chạy trong terminal sẽ chạy trong terminal đó và không được kiểm tra.

Cửa sổ và giao diện terminal hiển thị cùng trạng thái và cung cấp cùng các thao tác. Trạng thái có dòng **Quyền truy cập** với giá trị “Đọc và ghi” hoặc “Chỉ đọc”. Đăng nhập chỉ đọc cần đăng nhập lại sẽ hiển thị “Chỉ đọc” kèm dòng thứ hai “Hãy đăng nhập lại và cho phép thay đổi tệp của bạn”.

### Chọn giao diện

Không có `--gui` hoặc `--tui`, `argvus-connect` (và `argvus connect`) mở giao diện được chọn trong ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. Lựa chọn được lưu là `gui` hoặc `tui` tại `/appearance/application_interfaces/connect`, mặc định là cửa sổ. Ở chế độ cửa sổ nổi của ARGVUS, cửa sổ luôn mở vì chế độ đó không cho phép ứng dụng terminal. Không có màn hình thì mở giao diện terminal. Không cài ARGVUS thì mở cửa sổ khi có màn hình. `--gui` và `--tui` luôn ghi đè lựa chọn.

### Bố cục

Cửa sổ và giao diện terminal dùng cùng một bố cục:

Dưới tiêu đề, một dòng chính tóm tắt trạng thái.
Bên trái là mục **Kết nối** (Tài khoản, Thư mục, Quyền truy cập) và mục **Hoạt động & bộ nhớ đệm** (Cập nhật, và Bộ nhớ đệm có thanh sử dụng).
Bên phải là mục **Thao tác**, một lưới thẻ. Thao tác đầu tiên chiếm toàn bộ chiều rộng, các thao tác khác hiển thị hai thẻ mỗi hàng.
Bên dưới là mục **Cấu hình** (Khởi động cùng phiên, Thiết lập ứng dụng khách Google) và **Đăng xuất** riêng, màu đỏ.

Bốn phím mũi tên di chuyển giữa các thẻ; giao diện terminal còn nhận `h`, `j`, `k` và `l`. Enter chạy thẻ đã chọn, F5 làm mới và Esc đóng. Terminal hẹp hiển thị trạng thái phía trên thao tác. Terminal ngắn ẩn mô tả thẻ và cuộn để thẻ đã chọn luôn hiển thị.

## Khởi động cùng phiên

Cửa sổ và giao diện terminal cung cấp **Start with the session**, lệnh này bật đơn vị người dùng systemd `argvus-connect.service`. Khi đơn vị này được bật, thư mục được gắn lúc đăng nhập. **Do not start with the session** sẽ tắt đơn vị. Nếu không bật, dịch vụ nền sẽ khởi động khi một giao diện hoặc lệnh cần đến nó.

## Đăng xuất, gỡ và bộ nhớ đệm

- **Sign out** gỡ thư mục, xóa thông tin đăng nhập đã lưu trong bộ khóa, và xóa bộ nhớ đệm cùng bản chụp chỉ mục. ARGVUS Connect không yêu cầu Google thu hồi ủy quyền.
- **Unmount** gỡ thư mục khỏi trình quản lý tệp. Các tệp vẫn nằm trên Google Drive. Nếu một tệp trong thư mục đang mở, thư mục được tách ra ngay lập tức và tệp đang mở vẫn đọc được cho đến khi đóng. Nếu thư mục vẫn còn ở vị trí cũ, việc gỡ sẽ báo rằng các tệp còn đang mở: hãy đóng chúng rồi gỡ lại. Một tệp đang được ghi sẽ mất các thay đổi cuối cùng khi thư mục bị gỡ.
- **Clear cache** xóa các bản sao đã tải xuống. Chúng sẽ được tải lại khi mở.

Bộ nhớ đệm và bản chụp chỉ mục được lưu trong `$XDG_CACHE_HOME/argvus/connect` (mặc định `~/.cache/argvus/connect`). Bộ nhớ đệm giữ tối đa `cache.limit_mib` MiB khối tệp. Các bản tải lên đang thực hiện cần tệp tạm được giữ trong thư mục con `uploads` của cùng thư mục đó.

## Cấu hình

Tệp cấu hình là `$XDG_CONFIG_HOME/argvus/connect/config.toml` (mặc định `~/.config/argvus/connect/config.toml`). Tệp này được bảo mật (quyền 0600) vì chứa ứng dụng khách OAuth của bạn. Dịch vụ nền ghi tệp này; cửa sổ, giao diện terminal và dòng lệnh thay đổi cấu hình thông qua dịch vụ.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true
read_only = false

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| Khóa | Mặc định | Ý nghĩa |
|---|---|---|
| `google.client_id`, `google.client_secret` | trống | Ứng dụng khách OAuth của bạn (Desktop app). |
| `mount.path` | `~/Google Drive` | Điểm gắn. Phải là đường dẫn tuyệt đối. |
| `mount.automount` | `true` | Gắn ổ khi dịch vụ khởi động với một tài khoản đã đăng nhập. |
| `mount.read_only` | `false` | `true` giữ thư mục ở chế độ chỉ đọc, ngay cả khi tài khoản có quyền ghi. |
| `cache.limit_mib` | `2048` | Dung lượng đĩa cho các khối tệp đã tải xuống, tính bằng MiB. Tối thiểu 64. |
| `sync.poll_interval_seconds` | `60` | Số giây giữa các lần kiểm tra thay đổi từ xa. Tối thiểu 15. |

Mã làm mới không nằm trong tệp này. Nó được lưu trong bộ khóa Secret Service, ví dụ GNOME Keyring.

## Xử lý sự cố

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Tài khoản Google được chọn trong trình duyệt không phải người dùng thử nghiệm. Thêm tài khoản đó trong **Audience** > **Test users**, hoặc xuất bản ứng dụng, rồi chạy lại `argvus-connect login`.
- **Đăng xuất mỗi tuần.** Ứng dụng ở trạng thái **Testing**, và Google làm hết hạn đăng nhập sau 7 ngày. Đăng nhập lại bằng `argvus-connect login`, hoặc xuất bản ứng dụng (**Audience** > **Publish app**).
- **Cảnh báo "Google hasn't verified this app".** Điều này là bình thường với ứng dụng do bạn tự tạo, kể cả ở chế độ In production. Chọn **Advanced** rồi tiếp tục để sử dụng cá nhân.
- **Ghi thất bại với "Read-only file system".** Tài khoản đã đăng nhập với quyền chỉ đọc, hoặc `mount.read_only` là `true`. Đăng nhập lại bằng `argvus-connect login` và cho phép thay đổi tệp của bạn, hoặc đặt `read_only = false` trong mục `[mount]`. `argvus-connect status` hiển thị dòng Quyền truy cập.
- **Thư mục trống trong mọi chương trình** (Nautilus, yazi, superfile, `ls`). Dịch vụ chưa được gắn. Thường là chưa được cấu hình (trạng thái ghi "Chưa thiết lập ứng dụng khách Google", hoặc thiếu `~/.config/argvus/connect/config.toml`) hoặc chưa đăng nhập. Chạy `argvus-connect status`. Cấu hình ứng dụng khách bằng `argvus-connect configure --credentials-file <tệp>`, rồi chạy `argvus-connect login`. Các trình quản lý tệp dạng terminal như yazi và superfile làm việc với thư mục như với bất kỳ thư mục nào khác.
- **"No space left on device" khi sao chép hoặc lưu.** Dung lượng lưu trữ Google Drive đã đầy. Hãy giải phóng dung lượng trong Google Drive hoặc làm rỗng thùng rác, rồi sao chép lại tệp.
- **"Permission denied" khi ghi.** Đăng nhập không còn cho phép thay đổi. Chạy lại `argvus-connect login`.
- **Google hiển thị một hộp kiểm cho mỗi quyền khi đăng nhập.** Chọn quyền cho phép ARGVUS Connect xem, sửa, tạo và xóa tệp Google Drive của bạn. Nếu không, **Quyền truy cập** vẫn là **Chỉ đọc**. Chạy lại `argvus-connect login` sau khi chọn.
- **"A change in the folder did not reach Google Drive: …" (một thay đổi trong thư mục chưa tới được Google Drive).** Google Drive đã từ chối một thay đổi thực hiện trong thư mục. Thông báo nêu lý do. Hãy khắc phục rồi thực hiện lại thay đổi.
- **"Directory not empty" khi gỡ một thư mục.** Chỉ có thể gỡ thư mục rỗng. Hãy xóa các tệp bên trong trước.
- **"Files … are still open" (vẫn còn tệp đang mở), hoặc "Device or resource busy" khi gỡ.** Một chương trình đang dùng một tệp trong thư mục. Hãy đóng nó rồi gỡ lại.
- **"is not empty" khi gắn.** Điểm gắn đã có tệp. Hãy di chuyển hoặc làm rỗng thư mục đó, hoặc đặt `mount.path` sang một thư mục khác.
- **"Google Drive cannot be reached" (không thể kết nối tới Google Drive).** Kiểm tra kết nối mạng, sau đó chạy `argvus-connect sync`.
- **"The cache cannot be used" (không thể dùng bộ nhớ đệm).** Chạy `argvus-connect clear-cache`. Nếu vẫn lỗi, kiểm tra dung lượng trống trong `$XDG_CACHE_HOME/argvus/connect`.
- **Nhật ký dịch vụ.** Chạy `journalctl --user -u argvus-connect.service`.

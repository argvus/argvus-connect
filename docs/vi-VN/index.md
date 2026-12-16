---
title: ARGVUS Connect
description: Google Drive trên máy tính Linux, được gắn như một thư mục chỉ đọc qua FUSE.
---

# ARGVUS Connect

ARGVUS Connect hiển thị Google Drive của bạn như một thư mục trên máy tính Linux. Thư mục được gắn bằng FUSE3 và chỉ đọc: bạn có thể mở, đọc và sao chép tệp từ đó, nhưng ghi vào đó sẽ thất bại với lỗi `Read-only file system`. Phiên bản này không bao gồm tải tệp lên và đồng bộ hai chiều.

ARGVUS Connect là một dự án độc lập và tùy chọn. Nó không cần máy tính ARGVUS, nhưng hoạt động tốt cùng với nó: khi `argvus` được cài đặt, lệnh `argvus connect` sẽ khởi chạy ARGVUS Connect và ứng dụng này theo chủ đề và ngôn ngữ của ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Giới hạn

- Thư mục chỉ đọc. Không hỗ trợ tải lên, chỉnh sửa, xóa hay tạo thư mục mới.
- Không hỗ trợ Google Ảnh. Từ ngày 31 tháng 3 năm 2025, Google Photos Library API chỉ cho phép truy cập vào các phương tiện do chính ứng dụng tạo ra, nên không thể gắn toàn bộ thư viện ảnh.
- Tài liệu, Trang tính và Bản trình bày của Google xuất hiện dưới dạng tệp liên kết, mở trong trình duyệt (xem phần về thư mục bên dưới).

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
4. Vào **Data Access** > **Add or remove scopes**, thêm `https://www.googleapis.com/auth/drive.readonly` (hiển thị là Google Drive API, `.../auth/drive.readonly`), rồi chọn **Update** và **Save**. Đây là phạm vi bị hạn chế: ARGVUS Connect chỉ đọc tệp.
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

## Thư mục

- Điểm gắn mặc định là `~/Google Drive`. Đặt `mount.path` trong cấu hình để dùng một đường dẫn tuyệt đối khác. Thư mục được tạo nếu chưa có. Thư mục không rỗng sẽ bị từ chối, vì các tệp bên trong sẽ bị ẩn.
- Ghi vào thư mục sẽ thất bại với lỗi `Read-only file system`.
- Tài liệu, Trang tính, Bản trình bày và các tệp gốc khác của Google xuất hiện dưới dạng tệp liên kết `.desktop`, ví dụ `Plan.desktop`. Mở một tệp sẽ mở tài liệu trong trình duyệt. Các tệp gốc không có liên kết web và các tệp trong thùng rác sẽ không được hiển thị.
- Dấu `/` trong tên tệp được hiển thị thành `／` (dấu gạch chéo toàn chiều rộng). Khi hai mục trong cùng một thư mục có cùng tên, mục thứ hai sẽ có số: `báo cáo (2).pdf`, hoặc `Photos (2)` đối với thư mục hoặc tên không có phần mở rộng. Các số giữ nguyên sau khi khởi động lại.
- Thay đổi trên Google Drive được kiểm tra mỗi 60 giây theo mặc định. **Check for changes** trong cửa sổ hoặc giao diện terminal, hoặc `argvus-connect sync`, sẽ kiểm tra ngay.

## Giao diện

| Lệnh | Kết quả |
|---|---|
| `argvus-connect` | Mở cửa sổ GTK khi có màn hình. Nếu không, mở giao diện terminal. |
| `argvus-connect --gui` | Mở cửa sổ GTK. Cửa sổ mở với kích thước `1380 × 840`, bằng kích thước của ARGVUS Control Center; trong ARGVUS, cửa sổ nổi và được căn giữa trên màn hình. |
| `argvus-connect --tui` | Mở giao diện terminal. Khi khởi chạy bên ngoài terminal, lệnh mở một cửa sổ terminal qua `argvus tui-terminal` nếu ARGVUS đã được cài đặt. |
| `argvus-connect status [--json]` | Hiển thị tài khoản, việc gắn, cập nhật và bộ nhớ đệm. `--json` in trạng thái dưới dạng JSON. |
| `argvus-connect configure` | Đặt ứng dụng khách Google (`--client-id` cùng `--client-secret`, hoặc `--credentials-file`). |
| `argvus-connect login` | Đăng nhập Google Drive và chờ kết quả. |
| `argvus-connect logout` | Đăng xuất. |
| `argvus-connect mount`, `unmount` | Gắn hoặc gỡ thư mục. |
| `argvus-connect sync` | Kiểm tra thay đổi trên Google Drive ngay bây giờ. |
| `argvus-connect clear-cache` | Xóa các khối tệp đã tải xuống. |

`--gui` và `--tui` không thể dùng cùng nhau. Các lệnh tương tự cũng có sẵn dưới dạng `argvus connect` với cùng đối số, ví dụ `argvus connect --tui` hoặc `argvus connect sync`.

Cửa sổ và giao diện terminal hiển thị cùng trạng thái và cung cấp cùng các thao tác.

## Khởi động cùng phiên

Cửa sổ và giao diện terminal cung cấp **Start with the session**, lệnh này bật đơn vị người dùng systemd `argvus-connect.service`. Khi đơn vị này được bật, thư mục được gắn lúc đăng nhập. **Do not start with the session** sẽ tắt đơn vị. Nếu không bật, dịch vụ nền sẽ khởi động khi một giao diện hoặc lệnh cần đến nó.

## Đăng xuất, gỡ và bộ nhớ đệm

- **Sign out** gỡ thư mục, xóa thông tin đăng nhập đã lưu trong bộ khóa, và xóa bộ nhớ đệm cùng bản chụp chỉ mục. ARGVUS Connect không yêu cầu Google thu hồi ủy quyền.
- **Unmount** gỡ thư mục khỏi trình quản lý tệp. Các tệp vẫn nằm trên Google Drive. Nếu một tệp trong thư mục đang mở, thư mục được tách ra ngay lập tức và tệp đang mở vẫn đọc được cho đến khi đóng. Nếu thư mục vẫn còn ở vị trí cũ, việc gỡ sẽ báo rằng các tệp còn đang mở: hãy đóng chúng rồi gỡ lại.
- **Clear cache** xóa các bản sao đã tải xuống. Chúng sẽ được tải lại khi mở.

Bộ nhớ đệm và bản chụp chỉ mục được lưu trong `$XDG_CACHE_HOME/argvus/connect` (mặc định `~/.cache/argvus/connect`). Bộ nhớ đệm giữ tối đa `cache.limit_mib` MiB khối tệp.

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
| `cache.limit_mib` | `2048` | Dung lượng đĩa cho các khối tệp đã tải xuống, tính bằng MiB. Tối thiểu 64. |
| `sync.poll_interval_seconds` | `60` | Số giây giữa các lần kiểm tra thay đổi từ xa. Tối thiểu 15. |

Mã làm mới không nằm trong tệp này. Nó được lưu trong bộ khóa Secret Service, ví dụ GNOME Keyring.

## Xử lý sự cố

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Tài khoản Google được chọn trong trình duyệt không phải người dùng thử nghiệm. Thêm tài khoản đó trong **Audience** > **Test users**, hoặc xuất bản ứng dụng, rồi chạy lại `argvus-connect login`.
- **Đăng xuất mỗi tuần.** Ứng dụng ở trạng thái **Testing**, và Google làm hết hạn đăng nhập sau 7 ngày. Đăng nhập lại bằng `argvus-connect login`, hoặc xuất bản ứng dụng (**Audience** > **Publish app**).
- **Cảnh báo "Google hasn't verified this app".** Điều này là bình thường với ứng dụng do bạn tự tạo, kể cả ở chế độ In production. Chọn **Advanced** rồi tiếp tục để sử dụng cá nhân.
- **"No keyring service is running" (không có dịch vụ bộ khóa nào đang chạy).** Cài đặt và khởi động `gnome-keyring` hoặc một nhà cung cấp Secret Service khác, rồi đăng nhập lại. Nếu bộ khóa bị khóa ("Chùm khóa đang bị khóa"), hãy mở khóa và thử lại.
- **"Files … are still open" (vẫn còn tệp đang mở), hoặc "Device or resource busy" khi gỡ.** Một chương trình đang dùng một tệp trong thư mục. Hãy đóng nó rồi gỡ lại.
- **"is not empty" khi gắn.** Điểm gắn đã có tệp. Hãy di chuyển hoặc làm rỗng thư mục đó, hoặc đặt `mount.path` sang một thư mục khác.
- **"Google Drive cannot be reached" (không thể kết nối tới Google Drive).** Kiểm tra kết nối mạng, sau đó chạy `argvus-connect sync`.
- **"The cache cannot be used" (không thể dùng bộ nhớ đệm).** Chạy `argvus-connect clear-cache`. Nếu vẫn lỗi, kiểm tra dung lượng trống trong `$XDG_CACHE_HOME/argvus/connect`.
- **Nhật ký dịch vụ.** Chạy `journalctl --user -u argvus-connect.service`.

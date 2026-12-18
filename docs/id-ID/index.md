---
title: ARGVUS Connect
description: Google Drive di desktop Linux, dipasang sebagai folder dengan akses baca dan tulis melalui FUSE.
---

# ARGVUS Connect

ARGVUS Connect menampilkan Google Drive Anda sebagai folder di desktop Linux. Folder ini dipasang dengan FUSE3 dan menerima perubahan: Anda dapat membuka dan menyalin berkas darinya, menyalin berkas baru ke dalamnya, menyunting dan menimpa berkas, membuat folder, mengganti nama dan memindahkan berkas serta folder, dan menghapusnya. Perubahan langsung dikirim ke Google Drive. Penghapusan mengirim item ke tempat sampah Google Drive. Tidak ada salinan luring atau sinkronisasi dua arah: perubahan yang dibuat di tempat lain muncul di folder setelah pemeriksaan berkala.

ARGVUS Connect adalah proyek independen dan opsional. Proyek ini tidak memerlukan desktop ARGVUS, tetapi bekerja dengannya: saat `argvus` terpasang, `argvus connect` memulainya dan ARGVUS Connect mengikuti tema serta bahasa ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Batasan

- Google Foto tidak didukung. Sejak 31 Maret 2025, Google Photos Library API hanya memberi akses ke media yang dibuat oleh aplikasi itu sendiri, sehingga seluruh pustaka foto tidak dapat dipasang.
- Google Docs, Sheets, dan Slides tampil sebagai berkas tautan yang dibuka di peramban (lihat bagian folder di bawah). Berkas ini dapat diganti nama, dipindahkan, dan dihapus ke tempat sampah, tetapi isinya tidak dapat disunting melalui folder.
- Program yang menulis ulang byte yang sudah dikirim ke Google Drive, pada berkas lebih dari 8 MiB yang ditulis secara berurutan, akan mendapat galat I/O.
- `fsync` tidak memaksa unggahan. Unggahan terjadi saat program menutup berkas.
- Perubahan izin dan pemilik (`chmod`, `chown`) berhasil tetapi diabaikan, karena Google Drive tidak menyimpannya.
- Jika folder dilepas saat sebuah berkas masih ditulis, perubahan terakhir berkas tersebut hilang.
- Tidak ada akses luring ke perubahan dan tidak ada sinkronisasi dua arah.

## Paket

| Paket | Wajib | Menyediakan |
|---|---|---|
| `argvus-connect` | Ya | Perintah `argvus-connect`, jendela, antarmuka terminal, layanan latar belakang, dan entri desktop. Bergantung pada `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs`, dan `glibc`. Tidak memerlukan desktop ARGVUS. |
| `argvus` | Opsional | Perintah `argvus connect`, serta tema dan bahasa ARGVUS. |
| `gnome-keyring` | Opsional, dianjurkan | Menyimpan masuk Google. Penyedia Secret Service apa pun dapat digunakan. |

```bash
sudo pacman -S argvus-connect
```

Saat `argvus-connect` belum terpasang, `argvus connect` berhenti dan menampilkan perintah pemasangannya.

## Menyiapkan klien Google

ARGVUS Connect tidak menyertakan klien Google. Setiap pengguna membuat klien OAuth di proyek Google Cloud miliknya sendiri, di **Google Auth Platform**. Perubahan di Google Auth Platform bisa memerlukan beberapa menit untuk berlaku.

1. Buka [konsol Google Cloud](https://console.cloud.google.com/) lalu buat proyek, atau pilih proyek yang sudah ada di pemilih proyek di bagian atas.
2. Aktifkan Google Drive API: buka **APIs & Services** > **Library**, cari **Google Drive API**, lalu pilih **Enable**.
3. Buka **Google Auth Platform**. Jika proyek belum memiliki konfigurasi, pilih **Get started** dan isi:
   - **App information**: nama aplikasi (misalnya "ARGVUS Connect") dan email dukungan Anda;
   - **Audience**: **External**;
   - **Contact information**: alamat email Anda.

   Setujui kebijakan data pengguna lalu pilih **Create**.
4. Buka **Data Access** > **Add or remove scopes**, tambahkan `https://www.googleapis.com/auth/drive` (tercantum sebagai Google Drive API, `.../auth/drive`), lalu pilih **Update** dan **Save**. Ini adalah cakupan terbatas. Cakupan ini memberi ARGVUS Connect akses baca dan tulis ke berkas di Google Drive Anda. Jika daftar sudah memuat `https://www.googleapis.com/auth/drive.readonly`, Anda boleh membiarkannya; cakupan penuhlah yang mengizinkan perubahan.
5. Pilih di **Audience** cara aplikasi dipublikasikan. Ada dua opsi:
   - **Testing** (bawaan): di bawah **Test users**, pilih **Add users** dan tambahkan akun Google yang persis akan Anda gunakan untuk masuk. Hanya akun yang terdaftar yang bisa masuk. Google membuat kedaluwarsa masuk aplikasi dalam status Testing setelah 7 hari, jadi Anda harus masuk lagi setiap minggu.
   - **In production**: pilih **Publish app**. Tidak perlu test user, dan masuk tidak kedaluwarsa setiap minggu. Karena aplikasi belum diverifikasi Google, peramban menampilkan "Google hasn't verified this app": pilih **Advanced**, buka aplikasi, lalu izinkan akses. Verifikasi tidak diperlukan untuk penggunaan pribadi.
6. Buka **Clients** > **Create client**, atur **Application type** ke **Desktop app**, beri nama apa saja, lalu pilih **Create**. Unduh berkas JSON klien, dengan tombol unduh di dialog atau nanti dari daftar klien.
7. Berikan klien ke ARGVUS Connect dengan salah satu cara berikut:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Di jendela, gunakan **Siapkan klien Google** lalu **Impor berkas klien**, atau tempel ID dan rahasia klien. Mengganti klien akan membuat Anda keluar, karena masuk terikat pada klien yang mengeluarkannya. Lalu masuk dengan `argvus-connect login`, seperti dijelaskan di bagian berikutnya.

## Masuk dan memasang

```bash
argvus-connect login
```

Perintah ini menampilkan alamat masuk dan membukanya di peramban jika ada layar. Proses masuk selesai pada halaman yang disajikan di `127.0.0.1`. Perintah menunggu hasilnya. Proses masuk yang tidak selesai berhenti sendiri setelah lima menit.

Setelah masuk berhasil, Google Drive dipasang di `~/Google Drive` jika `mount.automount` aktif, yang merupakan nilai bawaan. Anda juga dapat memasang dan melepas secara manual:

```bash
argvus-connect mount
argvus-connect unmount
```

Akun yang masuk sebelum penulisan didukung hanya memiliki akses baca. Folder tetap hanya-baca, dan baris **Akses** menampilkan nilai **Hanya baca** dengan baris kedua "Masuk lagi dan izinkan perubahan pada file Anda" (`argvus-connect status` mencetak baris itu di bawah nilainya). Jendela dan antarmuka terminal kemudian menawarkan **Sign in** lagi. Tambahkan cakupan `https://www.googleapis.com/auth/drive` di **Data Access** (langkah 4 di atas), lalu masuk lagi untuk mengaktifkan penulisan.

Masuk lagi dengan akun yang **sama** (misalnya untuk mengizinkan perubahan) mempertahankan daftar file dan cache. Folder dipasang ulang dengan izin baru jika sebelumnya terpasang atau jika `mount.automount` diaktifkan, yang merupakan default. Masuk dengan akun **lain** mengganti semuanya.

## Folder

- Titik pemasangan bawaan adalah `~/Google Drive`. Atur `mount.path` di konfigurasi untuk memakai jalur absolut lain. Folder dibuat jika belum ada. Direktori yang tidak kosong ditolak, karena berkas di dalamnya akan tersembunyi.
- Google Docs, Sheets, Slides, dan berkas asli Google lainnya tampil sebagai berkas tautan `.desktop`, misalnya `Plan.desktop`. Saat dibuka, dokumen terbuka di peramban. Berkas asli tanpa tautan web, dan berkas di tempat sampah, tidak ditampilkan.
- Karakter `/` dalam nama berkas ditampilkan sebagai `／` (garis miring lebar penuh). Jika dua entri dalam satu folder memiliki nama yang sama, entri kedua mendapat nomor: `laporan (2).pdf`, atau `Photos (2)` untuk folder atau nama tanpa ekstensi. Nomornya tetap sama setelah dimulai ulang.
- Perubahan di Google Drive diperiksa setiap 60 detik secara bawaan. **Check for changes** di jendela atau antarmuka terminal, atau `argvus-connect sync`, memeriksa sekarang.

### Menulis ke folder

- Anda dapat membuat folder, menyalin berkas baru ke dalam folder, menimpa atau menyunting berkas yang ada, mengganti nama dan memindahkan berkas serta folder (termasuk antarfolder), dan menghapus berkas serta folder kosong.
- Penghapusan memindahkan item ke **tempat sampah Google Drive**, dari sana item dapat dipulihkan. Mengganti nama berkas di atas berkas yang sudah ada akan memindahkan berkas yang digantikan ke tempat sampah.
- Folder yang tidak kosong tidak dapat dihapus. Program menerima `Directory not empty`; kosongkan isinya terlebih dahulu.
- Unggahan tidak disimpan sebagai salinan lokal. Berkas yang ditulis dari awal sampai akhir (misalnya oleh `cp`, `rsync`, atau pengelola berkas) dikirim ke Google Drive dalam potongan 8 MiB selama ditulis, hanya menggunakan memori; berkas hingga 8 MiB tetap di memori sampai ditutup. Hanya jika program menulis tidak berurutan atau menyunting berkas yang sudah ada di tempatnya, isi disimpan dalam berkas sementara anonim di `~/.cache/argvus/connect/uploads` sampai unggahan selesai. Berkas ini tidak memiliki nama dan akan dihapus otomatis, bahkan setelah kegagalan sistem.
- Unggahan selesai saat program menutup berkas. Galat dilaporkan ke program saat penutupan: penyimpanan Google Drive yang penuh menghasilkan `No space left on device`, dan izin yang hilang menghasilkan `Permission denied`.
- Ruang kosong yang ditampilkan `df` dan pengelola berkas adalah kuota penyimpanan Google Drive.
- Jika Google Drive menolak perubahan, status menampilkan masalah "Perubahan di folder tidak sampai ke Google Drive: …", beserta alasannya.

## Antarmuka

| Perintah | Hasil |
|---|---|
| `argvus-connect` | Membuka antarmuka yang dipilih di ARGVUS (lihat bagian di bawah). Tanpa pilihan itu, membuka jendela GTK jika ada layar, dan antarmuka terminal jika tidak. |
| `argvus-connect --gui` | Membuka jendela GTK. Jendela dibuka dengan ukuran `1380 × 840`, sama dengan ukuran ARGVUS Control Center; di ARGVUS jendela ini melayang, terpusat di layar. |
| `argvus-connect --tui` | Membuka antarmuka terminal. Jika dijalankan di luar terminal, membuka satu melalui `argvus tui-terminal` saat ARGVUS terpasang. |
| `argvus-connect status [--json]` | Menampilkan akun, pemasangan, akses, pembaruan, dan cache. `--json` mencetak status dalam format JSON. |
| `argvus-connect configure` | Mengatur klien Google (`--client-id` dengan `--client-secret`, atau `--credentials-file`). |
| `argvus-connect login` | Masuk ke Google Drive dan menunggu hasilnya. |
| `argvus-connect logout` | Keluar. |
| `argvus-connect mount`, `unmount` | Memasang atau melepas folder. |
| `argvus-connect sync` | Memeriksa perubahan di Google Drive sekarang. |
| `argvus-connect clear-cache` | Menghapus blok berkas yang diunduh. |

`--gui` dan `--tui` tidak dapat digabung. Perintah yang sama tersedia sebagai `argvus connect` dengan argumen yang sama, misalnya `argvus connect --tui` atau `argvus connect sync`.

Hanya satu jendela ARGVUS Connect yang berjalan pada satu waktu. `argvus-connect --gui` memfokuskan jendela yang sudah terbuka alih-alih membuka jendela lain: di Hyprland, jendela itu dibawa ke depan dan Hyprland berpindah ke workspace-nya. Di luar Hyprland, mulai kedua diserahkan ke jendela yang sedang berjalan. `--tui` yang dimulai di luar terminal, misalnya dari menu atau pintasan keyboard, memfokuskan jendela terminal ARGVUS Connect yang terbuka; jika tidak ada, jendela baru dibuka, dan berkas kunci `argvus-connect-tui.lock` di `$XDG_RUNTIME_DIR` mencegah dua kali mulai cepat membuka dua jendela. Di luar Hyprland, jendela terminal yang terbuka tidak terdeteksi, sehingga mulai berikutnya membuka jendela lain. `--tui` yang dimulai di dalam terminal berjalan di terminal itu dan tidak diperiksa.

Jendela dan antarmuka terminal menampilkan status yang sama dan menawarkan tindakan yang sama. Status memuat baris **Akses** dengan nilai "Baca dan tulis" atau "Hanya baca". Masuk hanya-baca yang perlu masuk ulang menampilkan "Hanya baca" dengan baris kedua "Masuk lagi dan izinkan perubahan pada file Anda".

### Memilih antarmuka

Tanpa `--gui` atau `--tui`, `argvus-connect` (dan `argvus connect`) membuka antarmuka yang dipilih di ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. Pilihan disimpan sebagai `gui` atau `tui` di `/appearance/application_interfaces/connect`, dan defaultnya adalah jendela. Dalam mode jendela mengambang ARGVUS, jendela selalu terbuka, karena mode itu tidak mengizinkan aplikasi terminal. Tanpa layar, antarmuka terminal terbuka. Tanpa ARGVUS terpasang, jendela terbuka jika ada layar. `--gui` dan `--tui` selalu menggantikan pilihan ini.

### Tata letak

Jendela dan antarmuka terminal memakai tata letak yang sama:

Di bawah header, sebuah judul merangkum status.
Di kiri, bagian **Koneksi** (Akun, Folder, Akses) dan bagian **Aktivitas & cache** (Pembaruan, dan Cache dengan bilah penggunaan).
Di kanan, bagian **Tindakan**, berupa kisi kartu. Kartu pertama memenuhi lebar, yang lain tampil dua per baris.
Di bawah, bagian **Konfigurasi** (Mulai bersama sesi, Siapkan klien Google) dan **Keluar** sendirian, berwarna merah.

Empat tombol panah berpindah antarkartu; antarmuka terminal juga menerima `h`, `j`, `k`, dan `l`. Enter menjalankan kartu yang dipilih, F5 menyegarkan, dan Esc menutup. Terminal sempit menampilkan status di atas tindakan. Terminal pendek menyembunyikan deskripsi kartu dan menggulir agar kartu yang dipilih tetap terlihat.

## Mulai bersama sesi

Jendela dan antarmuka terminal menawarkan **Start with the session**, yang mengaktifkan unit pengguna systemd `argvus-connect.service`. Dengan unit ini aktif, folder dipasang saat Anda masuk. **Do not start with the session** menonaktifkan unit tersebut. Tanpa unit ini, layanan latar belakang mulai saat antarmuka atau perintah membutuhkannya.

## Keluar, lepas, dan cache

- **Sign out** melepas folder, menghapus masuk yang tersimpan dari keyring, lalu menghapus cache dan salinan indeks. ARGVUS Connect tidak meminta Google untuk mencabut otorisasi.
- **Unmount** menghapus folder dari pengelola berkas. Berkas tetap berada di Google Drive. Jika sebuah berkas di folder sedang dibuka, folder langsung dilepas dan berkas yang terbuka tetap dapat dibaca hingga ditutup. Jika folder masih terpasang, pelepasan melaporkan bahwa berkas masih terbuka: tutup berkas tersebut lalu lepas lagi. Berkas yang masih ditulis kehilangan perubahan terakhirnya saat folder dilepas.
- **Clear cache** menghapus salinan yang sudah diunduh. Salinan itu diunduh ulang saat dibuka.

Cache dan salinan indeks disimpan di `$XDG_CACHE_HOME/argvus/connect` (bawaan `~/.cache/argvus/connect`). Cache menyimpan hingga `cache.limit_mib` MiB blok berkas. Unggahan yang sedang berjalan dan memerlukan berkas sementara disimpan di subfolder `uploads` pada direktori yang sama.

## Konfigurasi

Berkas konfigurasi adalah `$XDG_CONFIG_HOME/argvus/connect/config.toml` (bawaan `~/.config/argvus/connect/config.toml`). Berkas ini bersifat privat (mode 0600) karena berisi klien OAuth Anda. Layanan latar belakang yang menulisnya; jendela, antarmuka terminal, dan baris perintah mengubah konfigurasi melalui layanan tersebut.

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

| Kunci | Bawaan | Arti |
|---|---|---|
| `google.client_id`, `google.client_secret` | kosong | Klien OAuth Anda (Desktop app). |
| `mount.path` | `~/Google Drive` | Titik pemasangan. Harus berupa jalur absolut. |
| `mount.automount` | `true` | Memasang drive saat layanan mulai dengan akun yang sudah masuk. |
| `mount.read_only` | `false` | `true` menjaga folder tetap hanya-baca, meskipun akun memiliki izin tulis. |
| `cache.limit_mib` | `2048` | Ruang disk untuk blok berkas yang diunduh, dalam MiB. Minimum 64. |
| `sync.poll_interval_seconds` | `60` | Detik antara pemeriksaan perubahan jarak jauh. Minimum 15. |

Token penyegar tidak ada di berkas ini. Token disimpan di keyring Secret Service, misalnya GNOME Keyring.

## Pemecahan masalah

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Akun Google yang dipilih di peramban bukan test user. Tambahkan di **Audience** > **Test users**, atau publikasikan aplikasi, lalu jalankan `argvus-connect login` lagi.
- **Keluar setiap minggu.** Aplikasi berstatus **Testing**, dan Google membuat masuk kedaluwarsa setelah 7 hari. Masuk lagi dengan `argvus-connect login`, atau publikasikan aplikasi (**Audience** > **Publish app**).
- **Peringatan "Google hasn't verified this app".** Wajar untuk aplikasi yang Anda buat sendiri, termasuk di production. Pilih **Advanced**, lalu lanjutkan untuk penggunaan pribadi.
- **Penulisan gagal dengan "Read-only file system".** Akun masuk dengan izin hanya-baca, atau `mount.read_only` bernilai `true`. Masuk lagi dengan `argvus-connect login` dan izinkan perubahan pada berkas Anda, atau atur `read_only = false` di bagian `[mount]`. `argvus-connect status` menampilkan baris Akses.
- **Folder kosong di semua program** (Nautilus, yazi, superfile, `ls`). Layanan tidak terpasang. Biasanya karena belum dikonfigurasi (statusnya "Belum ada klien Google", atau `~/.config/argvus/connect/config.toml` tidak ada) atau belum masuk. Jalankan `argvus-connect status`. Atur klien dengan `argvus-connect configure --credentials-file <berkas>`, lalu jalankan `argvus-connect login`. Pengelola berkas terminal seperti yazi dan superfile bekerja dengan folder seperti direktori biasa.
- **"No space left on device" saat menyalin atau menyimpan.** Penyimpanan Google Drive penuh. Kosongkan ruang di Google Drive atau tempat sampahnya, lalu salin berkas lagi.
- **"Permission denied" saat menulis.** Masuk tidak lagi mengizinkan perubahan. Jalankan `argvus-connect login` lagi.
- **Google menampilkan kotak centang untuk setiap izin saat masuk.** Centang izin yang memungkinkan ARGVUS Connect melihat, mengedit, membuat, dan menghapus file Google Drive Anda. Jika tidak, **Akses** tetap **Hanya baca**. Jalankan `argvus-connect login` lagi setelah mencentang.
- **"A change in the folder did not reach Google Drive: …" (Perubahan di folder tidak sampai ke Google Drive).** Google Drive menolak perubahan yang dibuat di folder. Pesannya menyebutkan alasannya. Perbaiki lalu ulangi perubahan tersebut.
- **"Directory not empty" saat menghapus folder.** Hanya folder kosong yang dapat dihapus. Hapus berkas di dalamnya terlebih dahulu.
- **"Files … are still open" (berkas masih terbuka), atau "Device or resource busy" saat melepas.** Sebuah program sedang memakai berkas di folder. Tutup program tersebut lalu lepas lagi.
- **"is not empty" saat memasang.** Titik pemasangan sudah berisi berkas. Pindahkan atau kosongkan folder itu, atau atur `mount.path` ke direktori lain.
- **"Google Drive cannot be reached" (Google Drive tidak dapat dijangkau).** Periksa koneksi jaringan, lalu jalankan `argvus-connect sync`.
- **"The cache cannot be used" (cache tidak dapat digunakan).** Jalankan `argvus-connect clear-cache`. Jika masih terjadi, periksa ruang kosong di `$XDG_CACHE_HOME/argvus/connect`.
- **Log layanan.** Jalankan `journalctl --user -u argvus-connect.service`.

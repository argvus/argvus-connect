---
title: ARGVUS Connect
description: Google Drive di desktop Linux, dipasang sebagai folder hanya-baca melalui FUSE.
---

# ARGVUS Connect

ARGVUS Connect menampilkan Google Drive Anda sebagai folder di desktop Linux. Folder ini dipasang dengan FUSE3 dan bersifat hanya-baca: Anda dapat membuka, membaca, dan menyalin berkas darinya, tetapi menulis ke dalamnya gagal dengan `Read-only file system`. Unggah berkas dan sinkronisasi dua arah tidak termasuk dalam versi ini.

ARGVUS Connect adalah proyek independen dan opsional. Proyek ini tidak memerlukan desktop ARGVUS, tetapi bekerja dengannya: saat `argvus` terpasang, `argvus connect` memulainya dan ARGVUS Connect mengikuti tema serta bahasa ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Batasan

- Folder bersifat hanya-baca. Unggah, penyuntingan, penghapusan, dan folder baru tidak didukung.
- Google Foto tidak didukung. Sejak 31 Maret 2025, Google Photos Library API hanya memberi akses ke media yang dibuat oleh aplikasi itu sendiri, sehingga seluruh pustaka foto tidak dapat dipasang.
- Google Docs, Sheets, dan Slides tampil sebagai berkas tautan yang dibuka di peramban (lihat bagian folder di bawah).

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
4. Buka **Data Access** > **Add or remove scopes**, tambahkan `https://www.googleapis.com/auth/drive.readonly` (tercantum sebagai Google Drive API, `.../auth/drive.readonly`), lalu pilih **Update** dan **Save**. Ini adalah cakupan terbatas. ARGVUS Connect hanya membaca berkas.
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

## Folder

- Titik pemasangan bawaan adalah `~/Google Drive`. Atur `mount.path` di konfigurasi untuk memakai jalur absolut lain. Folder dibuat jika belum ada. Direktori yang tidak kosong ditolak, karena berkas di dalamnya akan tersembunyi.
- Menulis ke folder gagal dengan `Read-only file system`.
- Google Docs, Sheets, Slides, dan berkas asli Google lainnya tampil sebagai berkas tautan `.desktop`, misalnya `Plan.desktop`. Saat dibuka, dokumen terbuka di peramban. Berkas asli tanpa tautan web, dan berkas di tempat sampah, tidak ditampilkan.
- Karakter `/` dalam nama berkas ditampilkan sebagai `／` (garis miring lebar penuh). Jika dua entri dalam satu folder memiliki nama yang sama, entri kedua mendapat nomor: `laporan (2).pdf`, atau `Photos (2)` untuk folder atau nama tanpa ekstensi. Nomornya tetap sama setelah dimulai ulang.
- Perubahan di Google Drive diperiksa setiap 60 detik secara bawaan. **Check for changes** di jendela atau antarmuka terminal, atau `argvus-connect sync`, memeriksa sekarang.

## Antarmuka

| Perintah | Hasil |
|---|---|
| `argvus-connect` | Membuka jendela GTK jika ada layar. Jika tidak, membuka antarmuka terminal. |
| `argvus-connect --gui` | Membuka jendela GTK. Jendela dibuka dengan ukuran `1380 × 840`, sama dengan ukuran ARGVUS Control Center; di ARGVUS jendela ini melayang, terpusat di layar. |
| `argvus-connect --tui` | Membuka antarmuka terminal. Jika dijalankan di luar terminal, membuka satu melalui `argvus tui-terminal` saat ARGVUS terpasang. |
| `argvus-connect status [--json]` | Menampilkan akun, pemasangan, pembaruan, dan cache. `--json` mencetak status dalam format JSON. |
| `argvus-connect configure` | Mengatur klien Google (`--client-id` dengan `--client-secret`, atau `--credentials-file`). |
| `argvus-connect login` | Masuk ke Google Drive dan menunggu hasilnya. |
| `argvus-connect logout` | Keluar. |
| `argvus-connect mount`, `unmount` | Memasang atau melepas folder. |
| `argvus-connect sync` | Memeriksa perubahan di Google Drive sekarang. |
| `argvus-connect clear-cache` | Menghapus blok berkas yang diunduh. |

`--gui` dan `--tui` tidak dapat digabung. Perintah yang sama tersedia sebagai `argvus connect` dengan argumen yang sama, misalnya `argvus connect --tui` atau `argvus connect sync`.

Jendela dan antarmuka terminal menampilkan status yang sama dan menawarkan tindakan yang sama.

## Mulai bersama sesi

Jendela dan antarmuka terminal menawarkan **Start with the session**, yang mengaktifkan unit pengguna systemd `argvus-connect.service`. Dengan unit ini aktif, folder dipasang saat Anda masuk. **Do not start with the session** menonaktifkan unit tersebut. Tanpa unit ini, layanan latar belakang mulai saat antarmuka atau perintah membutuhkannya.

## Keluar, lepas, dan cache

- **Sign out** melepas folder, menghapus masuk yang tersimpan dari keyring, lalu menghapus cache dan salinan indeks. ARGVUS Connect tidak meminta Google untuk mencabut otorisasi.
- **Unmount** menghapus folder dari pengelola berkas. Berkas tetap berada di Google Drive. Jika sebuah berkas di folder sedang dibuka, folder langsung dilepas dan berkas yang terbuka tetap dapat dibaca hingga ditutup. Jika folder masih terpasang, pelepasan melaporkan bahwa berkas masih terbuka: tutup berkas tersebut lalu lepas lagi.
- **Clear cache** menghapus salinan yang sudah diunduh. Salinan itu diunduh ulang saat dibuka.

Cache dan salinan indeks disimpan di `$XDG_CACHE_HOME/argvus/connect` (bawaan `~/.cache/argvus/connect`). Cache menyimpan hingga `cache.limit_mib` MiB blok berkas.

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
| `cache.limit_mib` | `2048` | Ruang disk untuk blok berkas yang diunduh, dalam MiB. Minimum 64. |
| `sync.poll_interval_seconds` | `60` | Detik antara pemeriksaan perubahan jarak jauh. Minimum 15. |

Token penyegar tidak ada di berkas ini. Token disimpan di keyring Secret Service, misalnya GNOME Keyring.

## Pemecahan masalah

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Akun Google yang dipilih di peramban bukan test user. Tambahkan di **Audience** > **Test users**, atau publikasikan aplikasi, lalu jalankan `argvus-connect login` lagi.
- **Keluar setiap minggu.** Aplikasi berstatus **Testing**, dan Google membuat masuk kedaluwarsa setelah 7 hari. Masuk lagi dengan `argvus-connect login`, atau publikasikan aplikasi (**Audience** > **Publish app**).
- **Peringatan "Google hasn't verified this app".** Wajar untuk aplikasi yang Anda buat sendiri, termasuk di production. Pilih **Advanced**, lalu lanjutkan untuk penggunaan pribadi.
- **"No keyring service is running" (tidak ada layanan keyring yang berjalan).** Pasang dan jalankan `gnome-keyring` atau penyedia Secret Service lain, lalu masuk lagi. Jika keyring terkunci ("Keyring terkunci"), buka kuncinya lalu coba lagi.
- **"Files … are still open" (berkas masih terbuka), atau "Device or resource busy" saat melepas.** Sebuah program sedang memakai berkas di folder. Tutup program tersebut lalu lepas lagi.
- **"is not empty" saat memasang.** Titik pemasangan sudah berisi berkas. Pindahkan atau kosongkan folder itu, atau atur `mount.path` ke direktori lain.
- **"Google Drive cannot be reached" (Google Drive tidak dapat dijangkau).** Periksa koneksi jaringan, lalu jalankan `argvus-connect sync`.
- **"The cache cannot be used" (cache tidak dapat digunakan).** Jalankan `argvus-connect clear-cache`. Jika masih terjadi, periksa ruang kosong di `$XDG_CACHE_HOME/argvus/connect`.
- **Log layanan.** Jalankan `journalctl --user -u argvus-connect.service`.

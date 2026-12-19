# Kirim Video

Aplikasi Windows berbasis Rust untuk mengunggah satu file ke YouTube dan mengirim draf ke TikTok. Progres tiap tujuan berjalan sendiri. Tombol **Coba lagi** hanya tersedia untuk tujuan yang gagal. Jika hasil belum pasti, periksa akun tujuan sebelum mengirim ulang.

## Instalasi

Buka tab **Actions**, pilih build **Windows build** yang berhasil, lalu unduh artefak **AutoUploader-Windows-x64**. Ekstrak ZIP dan jalankan auto-uploader.exe. Rust tidak diperlukan untuk menjalankan hasil build.

## Akses akun

Versi awal memakai token OAuth yang kamu dapatkan melalui aplikasi developer resmi. Masukkan token sementara di **Akses akun**. Kolom token disamarkan, token disimpan di memori proses, dan aplikasi tidak memperbarui token secara otomatis.

- **YouTube** membutuhkan YouTube Data API dan token akun tujuan dengan scope youtube.upload. Judul, deskripsi, audiens, dan visibilitas diatur sebelum mengirim. Uji awal dengan visibilitas **Pribadi**. Buka YouTube Studio untuk memeriksa pemrosesan video.
- **TikTok** membutuhkan Content Posting API dengan akses yang disetujui untuk video.upload dan akun yang sudah memberi izin. Setelah draf masuk, buka notifikasi TikTok untuk memposting. Tombol **Periksa status** memeriksa hasil dari aplikasi.

[Dokumentasi unggah YouTube](https://developers.google.com/youtube/data/guides/uploading_a_video) · [Dokumentasi draf TikTok](https://developers.tiktok.com/docs/en/content-posting-api-get-started-upload-content)

## Pengembangan

Build Windows lokal dengan cargo build --release. GitHub Actions menjalankan cargo test dan mengemas executable x64. Build tidak memerlukan akses akun YouTube atau TikTok.

Alur pengiriman menggunakan transfer bertahap untuk membatasi penggunaan memori. Pengiriman tersekat per tujuan. Jika aplikasi ditutup atau jaringan terputus di tengah unggah, periksa akun tujuan sebelum memulai pengiriman baru. Transfer lintas restart belum dilanjutkan otomatis.

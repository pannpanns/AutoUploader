# Kirim Video

Unduh artefak **AutoUploader-Windows-x64** dari build sukses di tab **Actions**, ekstrak ZIP, lalu jalankan auto-uploader.exe dari folder yang bisa ditulis.

## OAuth browser

- **YouTube** memerlukan Google Cloud OAuth Client ID bertipe **Desktop app** dan YouTube Data API. Gunakan consent screen dan test user sesuai konfigurasi proyek. Tekan **Hubungkan akun YouTube**, pilih JSON OAuth client yang diunduh dari Google Cloud, lalu beri izin di browser. Scope yang digunakan adalah youtube.upload.
- **TikTok** memerlukan Login Kit Desktop dan Content Posting API. Daftarkan redirect URI http://127.0.0.1:*/callback/ dan minta akses scope video.upload serta user.info.basic. Deploy broker/tiktok-worker.mjs ke Cloudflare Workers dengan secret TIKTOK_CLIENT_KEY, TIKTOK_CLIENT_SECRET, dan PAIRING_KEY (kode pairing acak minimal 24 karakter). Masukkan Client key, URL HTTPS Worker, dan kode pairing di aplikasi. Tekan **Hubungkan akun TikTok**.
- Access token hanya disimpan di memori. Login lagi melalui browser saat sesi baru atau token kedaluwarsa. Client secret TikTok berada di broker. Kode pairing tidak disimpan ke disk.
- Selesaikan posting draf di kotak masuk TikTok. Gunakan **Periksa status** untuk memeriksa hasilnya.

[OAuth Desktop Google](https://developers.google.com/identity/protocols/oauth2/native-app) · [Login Kit Desktop TikTok](https://developers.tiktok.com/docs/en/login-kit-desktop)

## Pembaruan

Tetapkan repositori rilis publik dalam variabel Actions UPDATE_RELEASE_REPO sebelum build, atau isi pemilik/repositori di menu **Pembaruan**. Unggah auto-uploader.exe sebagai aset GitHub Release dengan tag numerik, misalnya v0.2.1. Kode sumber dapat tetap di repositori privat terpisah.

Pilih **Periksa pembaruan**. Bila ada versi baru, aplikasi mengunduhnya dan memeriksa ukuran serta digest SHA-256 dari metadata GitHub. Pilih **Pasang dan mulai ulang** untuk mengganti file executable dari dalam aplikasi. Helper menyimpan salinan executable sebelumnya. Build v0.1.0 perlu diganti sekali secara manual karena belum memiliki pembaru.

## Build

GitHub Actions menguji dan menghasilkan executable Windows x64. Kredensial OAuth tidak dibutuhkan saat build.

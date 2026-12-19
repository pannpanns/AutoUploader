# Lintas Klip

Pilih satu video dan kirim ke YouTube serta TikTok. Aplikasi memakai backend Rust dan antarmuka HTML, CSS, serta JavaScript di Microsoft Edge WebView2. Unggah YouTube dari aplikasi dan selesaikan TikTok di browser atau kirim draf melalui API.

## Instal Windows

Di tab **Actions**, buka build Windows yang berhasil dan unduh **Lintas-Klip-Windows-Installer**. Ekstrak ZIP, jalankan **Lintas-Klip-Setup.exe**, lalu buka **Lintas Klip** dari Start Menu. Installer memasang aplikasi hanya untuk akun Windows yang sedang dipakai. Versi installer berikutnya bisa dipasang langsung di atas versi ini.

Jika sebelumnya menjalankan versi portable dari ZIP, pindah ke shortcut Start Menu setelah memasang installer. Versi WebView2 menyimpan setelan dan riwayat di ruang penyimpanan baru. Hubungkan kembali akun dan atur ulang sumber pembaruan setelah berpindah ke versi WebView2. Login tetap dilakukan di browser. Jika runtime WebView2 belum tersedia, pasang Evergreen WebView2 Runtime dari Microsoft.

## Hubungkan YouTube

1. Di [Google Cloud](https://console.cloud.google.com/apis/library/youtube.googleapis.com), pilih atau buat proyek dan aktifkan **YouTube Data API v3**.
2. Di **Google Auth Platform**, lengkapi **Branding**, **Audience**, dan **Data Access**. Tambahkan scope youtube.upload. Jika app berstatus **Testing**, tambahkan akun Google yang mengelola channel di **Audience → Test users**.
3. Di [Clients](https://console.cloud.google.com/auth/clients), pilih **Create client**, lalu pilih tipe **Desktop app**. Unduh JSON kredensial ke komputer.
4. Di Lintas Klip, buka **Akun & panduan → YouTube → Hubungkan akun YouTube**. Pilih JSON yang diunduh. Di browser, login dengan akun pengelola channel, beri izin unggah, lalu kembali ke aplikasi.
5. Untuk percobaan pertama, pilih visibilitas **Pribadi** dan periksa video dari YouTube Studio setelah pengiriman.

Jika browser menampilkan akses diblokir, periksa apakah akun Google yang dipilih tercantum sebagai test user dan OAuth client bertipe Desktop app. [Dokumentasi OAuth Desktop](https://developers.google.com/identity/protocols/oauth2/native-app)

## Pilih tujuan unggah

Centang YouTube, TikTok, atau keduanya pada kartu **Platform tujuan**. Untuk TikTok saja, akun dan pengaturan YouTube tidak diperlukan. Aplikasi menyimpan pilihan yang terakhir dipakai.

Akses Google disimpan melalui refresh token dan konfigurasi OAuth di Windows Credential Manager untuk akun Windows yang sedang dipakai. Instalasi dari versi lama mungkin perlu menyetujui akses sekali lagi di browser. Jika proyek Google OAuth berstatus **Testing**, akses tersimpan bisa kedaluwarsa setelah tujuh hari. [Dokumentasi OAuth Google](https://developers.google.com/identity/protocols/oauth2)

## Unggah ke Shorts

Pilih **Shorts** di format YouTube. Aplikasi mengecek rasio dan durasi setelah preview siap. Shorts perlu video vertikal atau persegi berdurasi maksimal tiga menit. YouTube menentukan kategori akhir. Gunakan **Klasifikasi otomatis** untuk video lain atau saat metadata video tidak dapat dibaca. [Panduan YouTube Shorts](https://support.google.com/youtube/answer/12779649)

## TikTok Studio tanpa API

Pilih **TikTok Studio · browser**, lalu klik **Unggah & buka TikTok**. Aplikasi mulai mengunggah ke YouTube dan membuka halaman unggah TikTok Studio di browser. Aplikasi juga menyalin lokasi file jika clipboard tersedia. Di Studio, pilih video dan tempel lokasi tadi dengan Ctrl+V di dialog pemilih file lalu selesaikan posting. Mode Studio tidak memerlukan client key atau broker. [TikTok Studio](https://www.tiktok.com/tiktokstudio)

## Hubungkan TikTok

Alur API ini opsional. Pilih **API · kirim draf** jika ingin mengirim draf langsung dari aplikasi.

1. Buat app Desktop di [TikTok for Developers](https://developers.tiktok.com/apps/). Tambahkan **Login Kit** serta **Content Posting API** dan ajukan izin video.upload serta user.info.basic.
2. Di Login Kit Desktop, daftarkan redirect URI **http://127.0.0.1:*/callback/**. Salin **Client key** untuk aplikasi dan **Client secret** untuk broker.
3. Di Cloudflare Workers, buat Worker dan deploy [broker/tiktok-worker.mjs](broker/tiktok-worker.mjs). Tambahkan tiga secret pada pengaturan Worker, yaitu TIKTOK_CLIENT_KEY, TIKTOK_CLIENT_SECRET, dan PAIRING_KEY. Gunakan kode pairing acak minimal 24 karakter. Salin URL HTTPS Worker yang sudah dideploy.
4. Di Lintas Klip, buka **Akun & panduan → TikTok**. Isi **Client key**, **URL broker HTTPS**, dan **Kode pairing**. Klik **Hubungkan akun TikTok**, lalu izinkan akses di browser.
5. Setelah pengiriman, buka notifikasi TikTok untuk menyelesaikan posting. Gunakan **Periksa status** di Lintas Klip untuk melihat hasilnya.

Broker memerlukan akun hosting dan kredensial dari app TikTok milikmu. Client secret tetap berada di Worker. Token API TikTok disimpan selama aplikasi berjalan. Untuk memakai API TikTok pada sesi baru, hubungkan lewat browser. [Dokumentasi Login Kit Desktop](https://developers.tiktok.com/docs/en/login-kit-desktop)

## Pembaruan

Aplikasi memeriksa [GitHub Releases](https://github.com/pannpanns/AutoUploader/releases) saat dibuka. Ketika versi baru tersedia, pilih **Pembaruan → Pasang dan mulai ulang**. Installer pertama Lintas Klip bisa dipasang di atas Kirim Video agar nama dan shortcut ikut diperbarui.

GitHub Actions menerbitkan **Lintas-Klip-Setup.exe** dan **auto-uploader.exe** setelah build dan uji pemasangan berhasil di main. Naikkan versi di Cargo.toml dan tauri.conf.json sebelum merilis versi baru. Workflow juga bisa dijalankan secara manual. Aplikasi mengunduh pembaruan dari repo ini dan memeriksa digest paket sebelum memasang.

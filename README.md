# Kirim Video

Pilih satu video dan kirim ke YouTube serta TikTok. Aplikasi memakai backend Rust dan antarmuka HTML, CSS, serta JavaScript di Microsoft Edge WebView2. TikTok menerima video sebagai draf. Buka notifikasi di TikTok untuk menyelesaikan posting.

## Instal Windows

Di tab **Actions**, buka build Windows yang berhasil dan unduh **Kirim-Video-Windows-Installer**. Ekstrak ZIP, jalankan **Kirim-Video-Setup.exe**, lalu buka **Kirim Video** dari Start Menu. Installer memasang aplikasi hanya untuk akun Windows yang sedang dipakai. Versi installer berikutnya bisa dipasang langsung di atas versi ini.

Jika sebelumnya menjalankan versi portable dari ZIP, pindah ke shortcut Start Menu setelah memasang installer. Versi WebView2 menyimpan setelan dan riwayat di ruang penyimpanan baru. Hubungkan kembali akun dan atur ulang sumber pembaruan setelah berpindah ke versi WebView2. Login tetap dilakukan di browser. Jika runtime WebView2 belum tersedia, pasang Evergreen WebView2 Runtime dari Microsoft.

## Hubungkan YouTube

1. Di [Google Cloud](https://console.cloud.google.com/apis/library/youtube.googleapis.com), pilih atau buat proyek dan aktifkan **YouTube Data API v3**.
2. Di **Google Auth Platform**, lengkapi **Branding**, **Audience**, dan **Data Access**. Tambahkan scope youtube.upload. Jika app berstatus **Testing**, tambahkan akun Google yang mengelola channel di **Audience → Test users**.
3. Di [Clients](https://console.cloud.google.com/auth/clients), pilih **Create client**, lalu pilih tipe **Desktop app**. Unduh JSON kredensial ke komputer.
4. Di Kirim Video, buka **Akun & panduan → YouTube → Hubungkan akun YouTube**. Pilih JSON yang diunduh. Di browser, login dengan akun pengelola channel, beri izin unggah, lalu kembali ke aplikasi.
5. Untuk percobaan pertama, pilih visibilitas **Pribadi** dan periksa video dari YouTube Studio setelah pengiriman.

Jika browser menampilkan akses diblokir, periksa apakah akun Google yang dipilih tercantum sebagai test user dan OAuth client bertipe Desktop app. [Dokumentasi OAuth Desktop](https://developers.google.com/identity/protocols/oauth2/native-app)

## Hubungkan TikTok

1. Buat app Desktop di [TikTok for Developers](https://developers.tiktok.com/apps/). Tambahkan **Login Kit** serta **Content Posting API** dan ajukan izin video.upload serta user.info.basic.
2. Di Login Kit Desktop, daftarkan redirect URI **http://127.0.0.1:*/callback/**. Salin **Client key** untuk aplikasi dan **Client secret** untuk broker.
3. Di Cloudflare Workers, buat Worker dan deploy [broker/tiktok-worker.mjs](broker/tiktok-worker.mjs). Tambahkan tiga secret pada pengaturan Worker, yaitu TIKTOK_CLIENT_KEY, TIKTOK_CLIENT_SECRET, dan PAIRING_KEY. Gunakan kode pairing acak minimal 24 karakter. Salin URL HTTPS Worker yang sudah dideploy.
4. Di Kirim Video, buka **Akun & panduan → TikTok**. Isi **Client key**, **URL broker HTTPS**, dan **Kode pairing**. Klik **Hubungkan akun TikTok**, lalu izinkan akses di browser.
5. Setelah pengiriman, buka notifikasi TikTok untuk menyelesaikan posting. Gunakan **Periksa status** di Kirim Video untuk melihat hasilnya.

Broker memerlukan akun hosting dan kredensial dari app TikTok milikmu. Client secret tetap berada di Worker. Access token disimpan selama aplikasi berjalan. Hubungkan ulang lewat browser setelah token kedaluwarsa atau ketika memulai sesi baru. [Dokumentasi Login Kit Desktop](https://developers.tiktok.com/docs/en/login-kit-desktop)

## Pembaruan

Installer baru dapat dijalankan di atas instalasi yang lama. Untuk pembaruan dari dalam aplikasi, tetapkan repositori rilis GitHub publik melalui **Pembaruan** atau variabel Actions UPDATE_RELEASE_REPO, lalu unggah aset auto-uploader.exe pada tag versi numerik, misalnya v0.3.1. Jika sumber rilis telah diisi, aplikasi memeriksa pembaruan ketika dibuka. **Pasang dan mulai ulang** mengganti executable setelah unduhan terverifikasi. Kode sumber tetap bisa berada di repo privat.

Workflow mengecek sintaks JavaScript dan mengompilasi versi Windows x64, membuat installer per pengguna, memeriksa pemasangan ulang, dan mengunggah installer serta executable sebagai artefak.


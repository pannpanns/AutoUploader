#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod upload;
mod design;
mod oauth;
#[cfg(windows)]
mod updater;

use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::mpsc, time::Duration};
use upload::{Job, State};

#[derive(Serialize, Deserialize)]
struct Draft {
    path: Option<PathBuf>,
    title: String,
    description: String,
    privacy: String,
    kids: Option<bool>,
    states: [State; 2],
}

impl Default for Draft {
    fn default() -> Self {
        Self { path: None, title: String::new(), description: String::new(), privacy: "private".into(),
            kids: None, states: [State::Ready, State::Ready] }
    }
}

struct App {
    draft: Draft,
    tokens: [String; 2],
    settings: bool,
    account_tab: usize,
    tx: mpsc::Sender<(usize, State)>,
    rx: mpsc::Receiver<(usize, State)>,
    checking: bool,
    auth_tx: mpsc::Sender<(usize, Result<String, String>)>,
    auth_rx: mpsc::Receiver<(usize, Result<String, String>)>,
    connecting: [bool; 2],
    auth_message: [String; 2],
    google_path: Option<PathBuf>,
    tiktok_key: String,
    tiktok_broker: String,
    tiktok_pairing: String,
    update_repo: String,
    update_message: String,
    update_panel: bool,
    update_rx: Option<mpsc::Receiver<Result<Option<PathBuf>, String>>>,
    staged_update: Option<PathBuf>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        design::install(&cc.egui_ctx);
        let mut draft: Draft = cc.storage.and_then(|storage| eframe::get_value(storage, eframe::APP_KEY)).unwrap_or_default();
        for state in &mut draft.states {
            if matches!(state, State::Sending(_) | State::Processing) {
                *state = State::Unknown("Periksa akun tujuan. Pengiriman sebelumnya belum dikonfirmasi.".into());
            }
        }
        let (tx, rx) = mpsc::channel();
        let (auth_tx, auth_rx) = mpsc::channel();
        let read = |key| cc.storage.and_then(|store| store.get_string(key)).unwrap_or_default();
        let mut app = Self { draft, tokens: Default::default(), settings: false, account_tab: 0, tx, rx, checking: false,
            auth_tx, auth_rx, connecting: [false; 2], auth_message: Default::default(),
            google_path: cc.storage.and_then(|store| eframe::get_value(store, "google_path")),
            tiktok_key: read("tiktok_key"), tiktok_broker: read("tiktok_broker"), tiktok_pairing: String::new(),
            update_repo: if let Some(repo) = option_env!("KIRIM_UPDATE_REPO").filter(|repo| !repo.trim().is_empty()) { repo.into() } else { read("update_repo") },
            update_panel: false, update_message: String::new(), update_rx: None, staged_update: None,
        };
        #[cfg(windows)]
        if !app.update_repo.trim().is_empty() { app.check_update(&cc.egui_ctx); }
        app
    }

    #[cfg(windows)]
    fn check_update(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let (repo, ctx) = (self.update_repo.clone(), ctx.clone());
        self.update_rx = Some(rx);
        self.update_message = "Memeriksa dan mengunduh pembaruan jika tersedia.".into();
        std::thread::spawn(move || {
            let _ = tx.send(updater::download(&repo));
            ctx.request_repaint();
        });
    }

    fn connect(&mut self, i: usize, provider: oauth::Provider, ctx: &egui::Context) {
        self.connecting[i] = true;
        self.auth_message[i] = "Selesaikan login di browser.".into();
        let (tx, ctx) = (self.auth_tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send((i, oauth::connect(provider)));
            ctx.request_repaint();
        });
    }

    fn select(&mut self, path: PathBuf) {
        self.draft.title = path.file_stem().map(|stem| stem.to_string_lossy().chars().take(100).collect()).unwrap_or_default();
        self.draft.path = Some(path);
    }

    fn send(&mut self, platform: usize, ctx: &egui::Context) {
        let Some(path) = self.draft.path.clone() else { return; };
        if self.tokens[platform].trim().is_empty() { self.account_tab = platform; self.settings = true; return; }
        let job = Job { path, title: self.draft.title.trim().into(), description: self.draft.description.clone(),
            privacy: self.draft.privacy.clone(), made_for_kids: self.draft.kids.unwrap_or(false) };
        self.draft.states[platform] = State::Sending(0);
        let (tx, ctx, token) = (self.tx.clone(), ctx.clone(), self.tokens[platform].trim().to_owned());
        std::thread::spawn(move || {
            let report = |state| { let _ = tx.send((platform, state)); ctx.request_repaint(); };
            let result = upload::send(platform, job, &token, &report);
            report(result);
        });
    }

    fn check(&mut self, id: String, ctx: &egui::Context) {
        if self.tokens[1].trim().is_empty() { self.account_tab = 1; self.settings = true; return; }
        self.checking = true;
        let (tx, ctx, token) = (self.tx.clone(), ctx.clone(), self.tokens[1].trim().to_owned());
        std::thread::spawn(move || {
            let state = match upload::check_draft(&token, &id) {
                State::Processing => State::Draft(id),
                other => other,
            };
            let _ = tx.send((1, state));
            ctx.request_repaint();
        });
    }

    fn platform(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, i: usize) {
        let name = if i == 0 { "YouTube" } else { "TikTok" };
        design::card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                design::icon(ui, i);
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).size(17.0).strong());
                    design::muted(ui, if i == 0 { "Unggah video" } else { "Kirim sebagai draf" });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match &self.draft.states[i] {
                        State::Ready if self.tokens[i].is_empty() => {
                            if ui.button("Hubungkan").clicked() { self.account_tab = i; self.settings = true; }
                        }
                        state => {
                            let (label, ink, fill) = platform_status(state);
                            design::badge(ui, label, ink, fill);
                        }
                    }
                });
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            match self.draft.states[i].clone() {
                State::Ready if i == 0 && self.draft.path.is_some() => {
                    ui.label(RichText::new("Judul").strong());
                    ui.add(egui::TextEdit::singleline(&mut self.draft.title).char_limit(100).desired_width(f32::INFINITY));
                    ui.label(RichText::new("Deskripsi").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.draft.description).desired_rows(2).desired_width(f32::INFINITY));
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("audience").selected_text(match self.draft.kids {
                            Some(true) => "Untuk anak-anak", Some(false) => "Bukan untuk anak-anak", None => "Pilih audiens",
                        }).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.draft.kids, Some(true), "Untuk anak-anak");
                            ui.selectable_value(&mut self.draft.kids, Some(false), "Bukan untuk anak-anak");
                        });
                        let privacy = visibility(&self.draft.privacy);
                        egui::ComboBox::from_id_salt("privacy").selected_text(privacy).show_ui(ui, |ui| {
                            for value in ["private", "unlisted", "public"] {
                                ui.selectable_value(&mut self.draft.privacy, value.into(), visibility(value));
                            }
                        });
                    });
                }
                State::Ready if i == 0 => { design::muted(ui, "Judul, audiens, dan visibilitas tersedia setelah kamu memilih video."); }
                State::Ready => { design::muted(ui, "Buka notifikasi TikTok setelah draf diterima untuk menyelesaikan posting."); }
                State::Sending(percent) => {
                    ui.label(format!("Mengunggah · {percent}%"));
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.0).fill(design::BLUE));
                }
                State::Processing => { ui.spinner(); ui.label("Sedang diproses"); }
                State::Failed(message) => {
                    ui.label(RichText::new("Pengiriman gagal").strong());
                    design::muted(ui, message);
                    if ui.add(design::primary("Coba lagi")).clicked() { self.send(i, ctx); }
                }
                State::Unknown(message) => {
                    ui.label(RichText::new("Perlu diperiksa").strong());
                    ui.label(&message);
                    if let Some(id) = message.strip_prefix("TikTok masih memproses. ID pengiriman: ") {
                        if ui.add_enabled(!self.checking, egui::Button::new("Periksa status")).clicked() {
                            self.check(id.to_owned(), ctx);
                        }
                    }
                }
                State::Draft(id) => {
                    ui.label(RichText::new("Selesaikan posting di TikTok").strong());
                    ui.label("Buka notifikasi di kotak masuk TikTok.");
                    if ui.add_enabled(!self.checking, egui::Button::new("Periksa status")).clicked() { self.check(id, ctx); }
                }
                State::Posted => { design::muted(ui, "TikTok telah mengonfirmasi publikasi."); }
                State::Video(id, mode, _) => {
                    ui.label(format!("Visibilitas · {}", visibility(&mode)));
                    ui.hyperlink_to("Buka di YouTube", format!("https://www.youtube.com/watch?v={id}"));
                }
            }
        });
    }

    fn file_panel(&mut self, ui: &mut egui::Ui, ready: bool, hovering: bool) {
        design::card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("File video").size(17.0).strong());
            let selected = self.draft.path.is_some();
            let mut choose = false;
            egui::Frame::new().fill(if hovering { Color32::from_rgb(231, 239, 255) } else { design::PAPER })
                .stroke(egui::Stroke::new(1.0, if hovering { design::BLUE } else { design::LINE }))
                .corner_radius(8).inner_margin(16).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.add_space(if selected { 18.0 } else { 30.0 });
                        design::file_mark(ui);
                        ui.add_space(4.0);
                        if let Some(path) = &self.draft.path {
                            ui.label(RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).strong());
                            let format = path.extension().unwrap_or_default().to_string_lossy().to_uppercase();
                            if let Ok(info) = path.metadata() {
                                design::muted(ui, format!("{format}   ·   {:.1} MB", info.len() as f64 / 1_000_000.0));
                            } else {
                                design::muted(ui, "File tidak ditemukan di lokasi semula.");
                            }
                        } else {
                            ui.label(RichText::new("Seret video ke sini").strong());
                            design::muted(ui, "MP4, MOV, atau WebM");
                        }
                        if ready {
                            choose = if selected { ui.button("Ganti video").clicked() }
                                else { ui.add(design::primary("Pilih video")).clicked() };
                        }
                        ui.add_space(if selected { 18.0 } else { 30.0 });
                    });
                });
            if choose {
                if let Some(path) = rfd::FileDialog::new().add_filter("Video", &["mp4", "mov", "webm"]).pick_file() {
                    self.select(path);
                }
            }
        });
    }

    fn accounts(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        design::title(ui, "Akun & panduan");
        design::muted(ui, "Hubungkan platform dengan login lewat browser.");
        ui.add_space(14.0);
        design::card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.account_tab, 0, "YouTube");
                        ui.selectable_value(&mut self.account_tab, 1, "TikTok");
                    });
                    ui.separator();
                    let i = self.account_tab;
                    ui.horizontal(|ui| {
                        design::icon(ui, i);
                        ui.vertical(|ui| {
                            ui.heading(if i == 0 { "Hubungkan YouTube" } else { "Hubungkan TikTok" });
                            design::muted(ui, if self.tokens[i].is_empty() { "Belum terhubung" } else { "Terhubung untuk sesi ini" });
                        });
                    });
                    if i == 0 {
                        ui.label(RichText::new("Konfigurasi pertama").strong());
                        ui.label("1. Buka Google Cloud, pilih proyek, dan aktifkan YouTube Data API v3.");
                        ui.label("2. Di Google Auth Platform, lengkapi consent screen. Jika masih Testing, tambahkan akunmu di Audience → Test users.");
                        ui.label("3. Buka Clients, buat OAuth client bertipe Desktop app, lalu unduh file JSON.");
                        ui.hyperlink_to("Buka Google Cloud", "https://console.cloud.google.com/apis/library/youtube.googleapis.com");
                        ui.hyperlink_to("Buka halaman OAuth Clients", "https://console.cloud.google.com/auth/clients");
                        design::muted(ui, "Klik tombol di bawah, pilih JSON jika diminta, lalu login dengan akun yang mengelola channel dan beri izin unggah.");
                        if ui.add_enabled(!self.connecting[i], design::primary("Hubungkan akun YouTube")).clicked() {
                            let path = self.google_path.clone().filter(|path| path.is_file()).or_else(||
                                rfd::FileDialog::new().add_filter("OAuth Desktop client", &["json"]).pick_file());
                            if let Some(path) = path {
                                match oauth::google(&path) {
                                    Ok(provider) => { self.google_path = Some(path); self.connect(i, provider, ctx); }
                                    Err(message) => self.auth_message[i] = message,
                                }
                            }
                        }
                        if self.google_path.is_some() && ui.add_enabled(!self.connecting[i], egui::Button::new("Pilih JSON lain")).clicked() {
                            self.google_path = None;
                        }
                    } else {
                        ui.label(RichText::new("Konfigurasi pertama").strong());
                        ui.label("1. Buat app Desktop di TikTok for Developers. Tambahkan Login Kit dan Content Posting API.");
                        ui.label("2. Daftarkan redirect dan minta izin video.upload serta user.info.basic.");
                        ui.horizontal(|ui| { ui.monospace("http://127.0.0.1:*/callback/"); if ui.button("Salin").clicked() { ctx.copy_text("http://127.0.0.1:*/callback/".into()); } });
                        ui.label("3. Deploy broker sesuai panduan. Setelah tersedia, isi Client key, URL broker, dan kode pairing di bawah.");
                        ui.hyperlink_to("Buka TikTok for Developers", "https://developers.tiktok.com/apps/");
                        ui.hyperlink_to("Buka panduan pemasangan broker", "https://github.com/pannpanns/AutoUploader#hubungkan-tiktok");
                        ui.label("Client key");
                        ui.add(egui::TextEdit::singleline(&mut self.tiktok_key).desired_width(370.0));
                        ui.label("URL broker HTTPS");
                        ui.add(egui::TextEdit::singleline(&mut self.tiktok_broker).desired_width(370.0));
                        ui.label("Kode pairing");
                        ui.add(egui::TextEdit::singleline(&mut self.tiktok_pairing).password(true).desired_width(370.0));
                        if ui.add_enabled(!self.connecting[i], design::primary("Hubungkan akun TikTok")).clicked() {
                            match oauth::tiktok(&self.tiktok_key, &self.tiktok_broker, &self.tiktok_pairing) {
                                Ok(provider) => self.connect(i, provider, ctx),
                                Err(message) => self.auth_message[i] = message,
                            }
                        }
                    }
                    if !self.auth_message[i].is_empty() {
                        ui.separator();
                        design::muted(ui, self.auth_message[i].clone());
                    }
        });
    }

    fn sidebar(&mut self, ctx: &egui::Context, connected: usize) {
        let mut open_updates = false;
        egui::SidePanel::left("navigation").resizable(false).exact_width(210.0)
            .frame(egui::Frame::new().fill(design::NAV).inner_margin(16))
            .show(ctx, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    design::icon(ui, 2);
                    ui.label(RichText::new("Kirim Video").size(19.0).color(Color32::WHITE));
                });
                ui.add_space(28.0);
                if design::nav_item(ui, "Unggah video", 0, !self.settings) { self.settings = false; }
                if design::nav_item(ui, "Akun & panduan", 1, self.settings) { self.settings = true; }
                #[cfg(windows)]
                if design::nav_item(ui, "Pembaruan", 2, self.update_panel) { open_updates = true; }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("{connected} dari 2 akun terhubung")).size(13.0).color(design::NAV_MUTED));
                    ui.add_space(4.0);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0, Color32::from_rgb(65, 78, 100));
                });
            });
        if open_updates { self.update_panel = true; }
    }

    fn workspace(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, ready: bool, busy: bool, connected: usize) {
        design::title(ui, if ready { "Unggah video" } else { "Hasil pengiriman" });
        design::muted(ui, if ready { "Kirim satu video ke YouTube dan TikTok." }
            else { "Periksa hasil dan tindakan lanjutan untuk setiap platform." });
        ui.add_space(24.0);
        let hovering = ready && ctx.input(|input| !input.raw.hovered_files.is_empty());
        let full = ui.available_width();
        if full < 690.0 {
            self.file_panel(ui, ready, hovering);
            ui.add_space(10.0);
            self.platform(ui, ctx, 0);
            self.platform(ui, ctx, 1);
        } else {
            let left = (full * 0.37).clamp(255.0, 350.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(egui::vec2(left, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(left);
                    self.file_panel(ui, ready, hovering);
                });
                ui.add_space(10.0);
                let right = ui.available_width();
                ui.allocate_ui_with_layout(egui::vec2(right, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(right);
                    self.platform(ui, ctx, 0);
                    ui.add_space(3.0);
                    self.platform(ui, ctx, 1);
                });
            });
        }
        ui.add_space(18.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ready {
                if self.draft.path.is_none() {
                    design::muted(ui, "Pilih video untuk menyiapkan pengiriman.");
                } else if connected < 2 {
                    design::muted(ui, "Hubungkan akun tujuan untuk melanjutkan.");
                } else {
                    design::muted(ui, "TikTok akan menerima video ini sebagai draf.");
                }
            } else if busy {
                design::muted(ui, "Pengiriman sedang berjalan.");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ready {
                    let has_file = self.draft.path.as_ref().is_some_and(|path| path.is_file());
                    let valid = has_file && !self.draft.title.trim().is_empty() && self.draft.kids.is_some();
                    if connected < 2 && has_file {
                        if ui.add(design::primary("Hubungkan akun")).clicked() {
                            self.account_tab = if self.tokens[0].is_empty() { 0 } else { 1 };
                            self.settings = true;
                        }
                    } else if ui.add_enabled(valid && connected == 2, design::primary("Kirim ke 2 platform"))
                        .on_disabled_hover_text("Pilih file, isi judul, dan tentukan audiens YouTube.").clicked() {
                        self.send(0, ctx);
                        self.send(1, ctx);
                    }
                } else if ui.add_enabled(!busy && !self.checking, egui::Button::new("Unggah video lain")).clicked() {
                    self.draft = Draft::default();
                }
            });
        });
    }

}

fn platform_status(state: &State) -> (&'static str, Color32, Color32) {
    let blue = Color32::from_rgb(234, 240, 255);
    let green = Color32::from_rgb(231, 245, 235);
    match state {
        State::Ready => ("Terhubung", design::GREEN, green),
        State::Sending(_) => ("Mengunggah", design::BLUE, blue),
        State::Processing => ("Diproses", design::BLUE, blue),
        State::Failed(_) => ("Gagal", design::RED, Color32::from_rgb(252, 236, 236)),
        State::Unknown(_) => ("Perlu diperiksa", design::MUTED, design::PAPER),
        State::Draft(_) => ("Draf terkirim", design::BLUE, blue),
        State::Posted => ("Sudah diposting", design::GREEN, green),
        State::Video(_, mode, processed) => (if *processed && mode == "public" { "Terbit" } else { "Video diterima" }, design::GREEN, green),
    }
}

fn visibility(value: &str) -> &'static str {
    match value { "public" => "Publik", "unlisted" => "Tidak publik", _ => "Pribadi" }
}

impl eframe::App for App {
    fn auto_save_interval(&self) -> Duration { Duration::from_secs(1) }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.draft);
        eframe::set_value(storage, "google_path", &self.google_path);
        storage.set_string("tiktok_key", self.tiktok_key.clone());
        storage.set_string("tiktok_broker", self.tiktok_broker.clone());
        storage.set_string("update_repo", self.update_repo.clone());
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok((i, state)) = self.rx.try_recv() {
            self.draft.states[i] = state;
            if i == 1 { self.checking = false; }
        }
        while let Ok((i, result)) = self.auth_rx.try_recv() {
            self.connecting[i] = false;
            self.auth_message[i] = match result {
                Ok(token) => { self.tokens[i] = token; "Akun terhubung.".into() }
                Err(message) => message,
            };
        }
        if let Some(result) = self.update_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.update_rx = None;
            self.update_message = match result {
                Ok(Some(path)) => { self.update_panel = true; self.staged_update = Some(path); "Pembaruan siap dipasang.".into() }
                Ok(None) => "Versi ini sudah terbaru.".into(),
                Err(message) => message,
            };
        }
        let ready = self.draft.states.iter().all(|state| matches!(state, State::Ready));
        let busy = self.draft.states.iter().any(|state| matches!(state, State::Sending(_) | State::Processing));
        if ready && !self.settings {
            let dropped = ctx.input(|input| input.raw.dropped_files.first().and_then(|file| file.path.clone()));
            if let Some(path) = dropped { self.select(path); }
        }

        let connected = self.tokens.iter().filter(|token| !token.is_empty()).count();
        self.sidebar(ctx, connected);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(design::PAPER).inner_margin(30))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let content_width = ui.available_width().min(if self.settings { 780.0 } else { 1032.0 });
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui_with_layout(egui::vec2(content_width, 0.0),
                            egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(content_width);
                                ui.add_space(18.0);
                                if self.settings { self.accounts(ui, ctx); }
                                else { self.workspace(ui, ctx, ready, busy, connected); }
                            });
                    });
                });
            });

        #[cfg(windows)]
        {
            let mut update_window = self.update_panel;
            egui::Window::new("Pembaruan aplikasi").open(&mut update_window).collapsible(false).show(ctx, |ui| {
                ui.label(format!("Versi {}", env!("CARGO_PKG_VERSION")));
                if option_env!("KIRIM_UPDATE_REPO").filter(|repo| !repo.trim().is_empty()).is_none() {
                    ui.label("Repositori rilis publik");
                    ui.text_edit_singleline(&mut self.update_repo);
                }
                if ui.add_enabled(self.update_rx.is_none() && self.staged_update.is_none(), egui::Button::new("Periksa pembaruan")).clicked() {
                    self.check_update(ctx);
                }
                ui.label(&self.update_message);
                if let Some(path) = &self.staged_update {
                    if ui.add_enabled(!busy && !self.checking && !self.connecting.iter().any(|active| *active),
                        egui::Button::new("Pasang dan mulai ulang")).clicked() {
                        match updater::apply(path) {
                            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                            Err(message) => self.update_message = message,
                        }
                    }
                }
            });
            self.update_panel = update_window;
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native("Kirim Video", eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 740.0]).with_min_inner_size([920.0, 580.0]),
        ..Default::default()
    }, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}


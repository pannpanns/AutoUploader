#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod upload;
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
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = Color32::from_rgb(245, 247, 250);
        visuals.selection.bg_fill = Color32::from_rgb(36, 87, 197);
        cc.egui_ctx.set_visuals(visuals);
        let mut draft: Draft = cc.storage.and_then(|storage| eframe::get_value(storage, eframe::APP_KEY)).unwrap_or_default();
        for state in &mut draft.states {
            if matches!(state, State::Sending(_) | State::Processing) {
                *state = State::Unknown("Periksa akun tujuan. Pengiriman sebelumnya belum dikonfirmasi.".into());
            }
        }
        let (tx, rx) = mpsc::channel();
        let (auth_tx, auth_rx) = mpsc::channel();
        let read = |key| cc.storage.and_then(|store| store.get_string(key)).unwrap_or_default();
        let mut app = Self { draft, tokens: Default::default(), settings: false, tx, rx, checking: false,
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
        if self.tokens[platform].trim().is_empty() { self.settings = true; return; }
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
        if self.tokens[1].trim().is_empty() { self.settings = true; return; }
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
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(16).show(ui, |ui| {
            ui.set_min_width((ui.available_width() - 2.0).max(0.0));
            ui.heading(name);
            ui.add_space(6.0);
            ui.separator();
            match self.draft.states[i].clone() {
                State::Ready if i == 0 => {
                    ui.label("Judul");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.title).char_limit(100).desired_width(f32::INFINITY));
                    ui.label("Deskripsi");
                    ui.add(egui::TextEdit::multiline(&mut self.draft.description).desired_rows(2).desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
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
                State::Ready => { ui.label("Selesaikan posting dari kotak masuk TikTok setelah draf diterima."); }
                State::Sending(percent) => {
                    ui.label(format!("Mengunggah · {percent}%"));
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.0));
                }
                State::Processing => { ui.spinner(); ui.label("Sedang diproses"); }
                State::Failed(message) => {
                    ui.colored_label(Color32::from_rgb(154, 35, 35), "Gagal");
                    ui.label(message);
                    if ui.button("Coba lagi").clicked() { self.send(i, ctx); }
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
                State::Posted => { ui.colored_label(Color32::DARK_GREEN, "Sudah diposting"); }
                State::Video(id, mode, processed) => {
                    ui.colored_label(Color32::DARK_GREEN, if processed && mode == "public" { "Terbit" } else { "Video diterima YouTube" });
                    ui.label(format!("Visibilitas · {}", visibility(&mode)));
                    ui.hyperlink_to("Buka di YouTube", format!("https://www.youtube.com/watch?v={id}"));
                }
            }
        });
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
        if ready {
            let dropped = ctx.input(|input| input.raw.dropped_files.first().and_then(|file| file.path.clone()));
            if let Some(path) = dropped { self.select(path); }
        }

        egui::TopBottomPanel::bottom("actions").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(16))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Akses akun").clicked() { self.settings = true; }
                    #[cfg(windows)]
                    if ui.button("Pembaruan").clicked() { self.update_panel = true; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ready {
                            let valid = self.draft.path.is_some() && !self.draft.title.trim().is_empty() && self.draft.kids.is_some();
                            if ui.add_enabled(valid, egui::Button::new(RichText::new("Kirim ke 2 platform").color(Color32::WHITE))
                                .fill(Color32::from_rgb(36, 87, 197))).clicked() {
                                if self.tokens.iter().any(|token| token.trim().is_empty()) { self.settings = true; }
                                else { self.send(0, ctx); self.send(1, ctx); }
                            }
                        } else if ui.add_enabled(!busy && !self.checking, egui::Button::new("Unggah video lain")).clicked() {
                            self.draft = Draft::default();
                        }
                    });
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(245, 247, 250)).inner_margin(28))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(RichText::new(if ready { "Unggah video baru" } else { "Hasil pengiriman" }).size(30.0).strong());
                    ui.add_space(16.0);
                    ui.columns(2, |columns| {
                        let [left, right] = columns else { unreachable!() };
                        egui::Frame::group(left.style()).fill(Color32::WHITE).inner_margin(16).show(left, |ui| {
                            ui.set_min_width((ui.available_width() - 2.0).max(0.0));
                            ui.heading("File video");
                            if let Some(path) = &self.draft.path {
                                ui.add_space(8.0);
                                ui.label(RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).strong());
                                if let Ok(info) = path.metadata() { ui.label(format!("{:.1} MB", info.len() as f64 / 1_000_000.0)); }
                            } else { ui.label("Seret video dari File Explorer."); }
                            if ready && ui.button(if self.draft.path.is_some() { "Ganti video" } else { "Pilih video" }).clicked() {
                                if let Some(path) = rfd::FileDialog::new().add_filter("Video", &["mp4", "mov", "webm"]).pick_file() {
                                    self.select(path);
                                }
                            }
                            if !ready && !busy {
                                ui.small("Untuk hasil yang belum pasti, cek akun tujuan sebelum mengirim video yang sama.");
                            }
                        });
                        self.platform(right, ctx, 0);
                        right.add_space(12.0);
                        self.platform(right, ctx, 1);
                    });
                });
            });

        let mut account_window = self.settings;
        egui::Window::new("Akses akun").open(&mut account_window).collapsible(false).show(ctx, |ui| {
            ui.heading("YouTube");
            ui.label(if self.tokens[0].is_empty() { "Belum terhubung" } else { "Terhubung untuk sesi ini" });
            if ui.add_enabled(!self.connecting[0], egui::Button::new("Hubungkan akun YouTube")).clicked() {
                let path = self.google_path.clone().filter(|path| path.is_file()).or_else(||
                    rfd::FileDialog::new().add_filter("OAuth Desktop client", &["json"]).pick_file());
                if let Some(path) = path {
                    match oauth::google(&path) {
                        Ok(provider) => { self.google_path = Some(path); self.connect(0, provider, ctx); }
                        Err(message) => self.auth_message[0] = message,
                    }
                }
            }
            if self.google_path.is_some() && ui.add_enabled(!self.connecting[0], egui::Button::new("Ganti konfigurasi Google")).clicked() {
                self.google_path = None;
            }
            ui.small(&self.auth_message[0]);
            ui.separator();
            ui.heading("TikTok");
            ui.label(if self.tokens[1].is_empty() { "Belum terhubung" } else { "Terhubung untuk sesi ini" });
            ui.collapsing("Konfigurasi broker TikTok", |ui| {
                ui.label("Client key");
                ui.text_edit_singleline(&mut self.tiktok_key);
                ui.label("URL broker HTTPS");
                ui.text_edit_singleline(&mut self.tiktok_broker);
                ui.label("Kode pairing broker");
                ui.add(egui::TextEdit::singleline(&mut self.tiktok_pairing).password(true));
            });
            if ui.add_enabled(!self.connecting[1], egui::Button::new("Hubungkan akun TikTok")).clicked() {
                match oauth::tiktok(&self.tiktok_key, &self.tiktok_broker, &self.tiktok_pairing) {
                    Ok(provider) => self.connect(1, provider, ctx),
                    Err(message) => self.auth_message[1] = message,
                }
            }
            ui.small(&self.auth_message[1]);
        });
        self.settings = account_window;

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
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 708.0]).with_min_inner_size([800.0, 540.0]),
        ..Default::default()
    }, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

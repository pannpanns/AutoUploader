#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod reports;
#[tauri::command]
async fn sync_tabs(handle:tauri::AppHandle,days:u32,first:String,progress:tauri::ipc::Channel<serde_json::Value>)->Result<(),String>{
    let root=handle.path().app_local_data_dir().map_err(|_|"Folder aplikasi tidak tersedia.")?;
    tauri::async_runtime::spawn_blocking(move||studio::batch(root,days,first,progress)).await
        .map_err(|_|"Sinkronisasi terhenti.".to_owned())?
}
mod analytics;
#[tauri::command]
async fn youtube_sources(app: Managed<'_, Shared>, days:u32,end:String)->Result<serde_json::Value,String>{
    let token=app.lock().unwrap().tokens[0].clone();
    tauri::async_runtime::spawn_blocking(move || analytics::sources(token,days,end)).await.map_err(|_|"Gagal memuat sumber.".to_owned())?
}
mod studio;

#[tauri::command]
async fn studio_sync(handle: tauri::AppHandle, login: bool, days: u32, section: String) -> Result<serde_json::Value,String> {
    let root=handle.path().app_local_data_dir().map_err(|_| "Folder aplikasi tidak tersedia.")?;
    tauri::async_runtime::spawn_blocking(move || studio::sync(root,login,days,section)).await
        .map_err(|_| "Sinkronisasi TikTok gagal.".to_owned())?
}
#[tauri::command]
fn studio_full(handle:tauri::AppHandle,section:String)->Result<(),String>{
    studio::full(handle.path().app_local_data_dir().map_err(|_|"Folder aplikasi tidak tersedia.")?,section)
}
#[tauri::command]
fn open_studio_video(id:String)->Result<(),String>{
    if !(10..=25).contains(&id.len()) || !id.bytes().all(|c|c.is_ascii_digit()){return Err("Video tidak valid.".into())}
    open::that(format!("https://www.tiktok.com/share/video/{id}")).map_err(|_|"Browser tidak dapat dibuka.".into())
}
mod thumbnail;

#[tauri::command]
async fn apply_thumbnail(app: Managed<'_, Shared>, revision: u64, jpeg: String) -> Result<(), String> {
    let (id, token) = {
        let s = app.lock().unwrap();
        if revision != s.file_revision || !s.connected(0) {return Err("Periksa video dan koneksi YouTube.".into())}
        let State::Video(id,_,_) = &s.saved.states[0] else { return Err("Tunggu video diterima YouTube.".into()) };
        (id.clone(),s.tokens[0].clone())
    };
    tauri::async_runtime::spawn_blocking(move || thumbnail::apply(id,token,jpeg)).await
        .map_err(|_| "Thumbnail gagal diproses.".to_string())?
}
mod tiktok_report;

#[tauri::command]
async fn tiktok_stats(app: Managed<'_, Shared>, choose: bool) -> Result<Option<tiktok_report::Report>, String> {
    let path = if choose {
        let Some(file) = rfd::AsyncFileDialog::new().add_filter("TikTok Studio", &["csv","xlsx"]).pick_file().await else {
            return Ok(None)
        };
        file.path().to_owned()
    } else {
        app.lock().unwrap().saved.settings.report_path.clone()
            .ok_or("Ekspor ringkasan harian di TikTok Studio, lalu pilih file CSV atau XLSX.")?
    };
    let input = path.clone();
    let data = tauri::async_runtime::spawn_blocking(move || tiktok_report::read(&input)).await
        .map_err(|_| "Laporan tidak dapat diproses.")??;
    if choose {
        let mut session = app.lock().unwrap();
        session.saved.settings.report_path = Some(path);
        session.save();
    }
    Ok(Some(data))
}
mod oauth;

#[tauri::command]
async fn channel_stats(app: Managed<'_, Shared>, days: u32) -> Result<serde_json::Value, String> {
    let token = {
        let s = app.lock().unwrap();
        if !s.connected(0) { return Err("Hubungkan akun YouTube untuk melihat trafik.".into()); }
        s.tokens[0].clone()
    };
    tauri::async_runtime::spawn_blocking(move || analytics::load(token, days)).await
        .map_err(|_| "Gagal memuat statistik.".to_string())?
}
mod updater;
mod upload;

use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};
use tauri::{Manager, State as Managed};
use upload::{Job, State};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    google: Option<PathBuf>,
    report_path: Option<PathBuf>,
    tiktok_key: String,
    tiktok_broker: String,
    tiktok_api: bool,
    destinations: Option<[bool; 2]>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Work {
    path: PathBuf,
    title: String,
    description: String,
    privacy: String,
    kids: bool,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    settings: Settings,
    work: Option<Work>,
    states: [State; 2],
}

struct Session {
    saved: Saved,
    storage: PathBuf,
    file_revision: u64,
    tokens: [String; 2],
    google_saved: bool,
    google_expires: Option<Instant>,
    google_refresh_at: Option<Instant>,
    connecting: [bool; 2],
    auth_notes: [String; 2],
    checking: bool,
    updating: bool,
    update_ready: Option<PathBuf>,
    update_note: String,
}

impl Session {
    fn new(storage: PathBuf) -> Self {
        let mut saved: Saved = std::fs::read(&storage).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_else(|| Saved { settings: Settings::default(), work: None, states: [State::Ready, State::Ready] });
        for state in &mut saved.states {
            if matches!(state, State::Sending(_) | State::Processing) {
                *state = State::Unknown("Periksa akun tujuan sebelum mengirim ulang.".into());
            }
        }
        Self { saved, storage, file_revision: 0, tokens: Default::default(), google_saved: false,
            google_expires: None, google_refresh_at: None, connecting: [false; 2], auth_notes: Default::default(),
            checking: false, updating: false, update_ready: None, update_note: String::new() }
    }

    fn save(&self) {
        if let (Some(parent), Ok(data)) = (self.storage.parent(), serde_json::to_vec(&self.saved)) {
            if std::fs::create_dir_all(parent).is_ok() {
                let temporary = self.storage.with_extension("tmp");
                if std::fs::write(&temporary, data).is_ok() {
                    let _ = std::fs::rename(temporary, &self.storage);
                }
            }
        }
    }

    fn busy(&self) -> bool {
        self.checking || self.saved.states.iter().any(|state| matches!(state, State::Sending(_) | State::Processing))
    }

    fn connected(&self, index: usize) -> bool {
        !self.tokens[index].is_empty() &&
            (index != 0 || self.google_expires.is_some_and(|expiry| Instant::now() < expiry))
    }

    fn set_google_grant(&mut self, grant: oauth::Grant) {
        let now = Instant::now();
        let lifetime = grant.expires_in.unwrap_or(3600).clamp(1, 86_400);
        self.tokens[0] = grant.access_token;
        self.google_saved = true;
        self.google_expires = Some(now + Duration::from_secs(lifetime));
        self.google_refresh_at = Some(now + Duration::from_secs(lifetime.saturating_sub(60).max(1)));
        self.auth_notes[0] = "Akses Google tersimpan.".into();
    }

    fn select(&mut self, path: PathBuf) -> Result<(), String> {
        if self.saved.states.iter().any(|state| !matches!(state, State::Ready)) {
            return Err("Pilih Unggah video lain sebelum mengganti file.".into());
        }
        let extension = path.extension().and_then(|value| value.to_str()).unwrap_or_default().to_ascii_lowercase();
        if !path.is_file() || !matches!(extension.as_str(), "mp4" | "mov" | "webm") {
            return Err("Pilih file video MP4, MOV, atau WebM.".into());
        }
        let title = path.file_stem().unwrap_or_default().to_string_lossy().chars().take(100).collect();
        self.saved.work = Some(Work { path, title, description: String::new(), privacy: "private".into(), kids: false });
        self.file_revision += 1;
        self.save();
        Ok(())
    }
}

type Shared = Arc<Mutex<Session>>;

#[tauri::command]
fn snapshot(app: Managed<'_, Shared>) -> serde_json::Value {
    let refresh_due = app.lock().unwrap().google_refresh_at.is_some_and(|at| Instant::now() >= at);
    if refresh_due { restore_google(Arc::clone(app.inner())); }
    let s = app.lock().unwrap();
    let file = s.saved.work.as_ref().map(|work| serde_json::json!({
        "name": work.path.file_name().unwrap_or_default().to_string_lossy(),
        "bytes": work.path.metadata().ok().map(|metadata| metadata.len()),
        "title": work.title, "description": work.description, "privacy": work.privacy, "kids": work.kids,
    }));
    serde_json::json!({
        "file": file, "fileRevision":s.file_revision, "states": s.saved.states, "checking":s.checking, "busy": s.busy(),
        "connected": [s.connected(0), s.connected(1)], "googleSaved":s.google_saved,
        "connecting": s.connecting, "authNotes":s.auth_notes,
        "googleConfigured":s.google_saved || s.saved.settings.google.as_ref().is_some_and(|path| path.is_file()),
        "destinations":s.saved.settings.destinations.unwrap_or([true, true]),
        "tiktokKey":s.saved.settings.tiktok_key, "tiktokBroker":s.saved.settings.tiktok_broker, "tiktokApi":s.saved.settings.tiktok_api,
        "updating":s.updating,
        "updateNote":s.update_note, "updateReady":s.update_ready.is_some(), "version":env!("CARGO_PKG_VERSION"),
    })
}

#[tauri::command]
async fn choose_video(app: Managed<'_, Shared>) -> Result<(), String> {
    let file = rfd::AsyncFileDialog::new().add_filter("Video", &["mp4", "mov", "webm"]).pick_file().await;
    if let Some(file) = file { app.lock().unwrap().select(file.path().into())?; }
    Ok(())
}

#[tauri::command]
fn preview_source(app: Managed<'_, Shared>, handle: tauri::AppHandle, revision: u64) -> Result<String, String> {
    let session = app.lock().unwrap();
    if revision != session.file_revision { return Err("Pilihan video sudah berubah.".into()); }
    let work = session.saved.work.as_ref().filter(|work| work.path.is_file())
        .ok_or("File video tidak ditemukan.")?;
    // Keep the asset scope empty at startup. Only grant files selected for the current work.
    handle.asset_protocol_scope().allow_file(&work.path)
        .map_err(|_| "Preview file ini tidak tersedia.")?;
    Ok(work.path.to_string_lossy().into_owned())
}

#[tauri::command]
fn open_source(app: Managed<'_, Shared>) -> Result<(), String> {
    let path = app.lock().unwrap().saved.work.as_ref().filter(|work| work.path.is_file())
        .map(|work| work.path.clone()).ok_or("File video tidak ditemukan.")?;
    open::that(path).map_err(|_| "Pemutar video Windows tidak dapat dibuka.".into())
}

#[tauri::command]
fn reset_work(app: Managed<'_, Shared>) -> Result<(), String> {
    let mut s = app.lock().unwrap();
    if s.busy() { return Err("Tunggu pengiriman berjalan selesai.".into()); }
    s.saved.work = None;
    s.file_revision += 1;
    s.saved.states = [State::Ready, State::Ready];
    s.save();
    Ok(())
}

#[derive(Deserialize)]
struct ShortsFile {
    width: u32,
    height: u32,
    seconds: f64,
}

impl ShortsFile {
    fn eligible(&self) -> bool {
        self.width > 0 && self.height >= self.width
            && self.seconds.is_finite() && self.seconds > 0.0 && self.seconds <= 180.0
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    title: String,
    description: String,
    privacy: String,
    kids: Option<bool>,
    tiktok_api: bool,
    shorts: Option<ShortsFile>,
    require_shorts: bool,
    destinations: [bool; 2],
}

const TIKTOK_STUDIO_UPLOAD: &str = "https://www.tiktok.com/tiktokstudio/upload";

fn copy_video_path(path: &std::path::Path) -> Result<(), String> {
    arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(path.to_string_lossy().into_owned()))
        .map_err(|_| "Lokasi video tidak dapat disalin.".into())
}

#[tauri::command]
fn copy_studio_video(app: Managed<'_, Shared>) -> Result<(), String> {
    let session = app.lock().unwrap();
    let path = &session.saved.work.as_ref().filter(|work| work.path.is_file())
        .ok_or("File video tidak ditemukan.")?.path;
    copy_video_path(path)
}

#[tauri::command]
fn reopen_studio() -> Result<(), String> {
    open::that(TIKTOK_STUDIO_UPLOAD).map_err(|_| "TikTok Studio tidak dapat dibuka.".into())
}

#[tauri::command]
fn switch_tiktok_to_studio(app: Managed<'_, Shared>) -> Result<(), String> {
    let mut session = app.lock().unwrap();
    if !matches!(session.saved.states[1], State::Failed(_)) {
        return Err("TikTok belum mengonfirmasi kegagalan.".into());
    }
    let path = &session.saved.work.as_ref().filter(|work| work.path.is_file())
        .ok_or("File video tidak ditemukan.")?.path;
    reopen_studio()?;
    let copied = copy_video_path(path).is_ok();
    session.saved.states[1] = State::Studio(copied);
    session.saved.settings.tiktok_api = false;
    session.save();
    Ok(())
}

#[tauri::command]
fn send_video(app: Managed<'_, Shared>, details: Option<Details>, retry: Option<usize>) -> Result<(), String> {
    let mut s = app.lock().unwrap();
    let Some(mut work) = s.saved.work.clone() else { return Err("Pilih file video dahulu.".into()); };
    if !work.path.is_file() { return Err("File video tidak ditemukan.".into()); }
    let targets = match retry {
        Some(index) if index < 2 && matches!(s.saved.states[index], State::Failed(_)) => {
            if !s.connected(index) { return Err("Hubungkan akun tujuan dahulu.".into()); }
            vec![index]
        }
        Some(_) => return Err("Platform belum mengonfirmasi kegagalan.".into()),
        None => {
            if s.saved.states.iter().any(|state| !matches!(state, State::Ready)) {
                return Err("Pengiriman ini sudah dimulai.".into());
            }
            let details = details.ok_or("Isi pengaturan YouTube dahulu.")?;
            let [youtube, tiktok] = details.destinations;
            if !youtube && !tiktok { return Err("Pilih setidaknya satu platform.".into()); }
            if youtube {
                if !s.connected(0) { return Err("Hubungkan YouTube dahulu.".into()); }
                let title = details.title.trim();
                if title.is_empty() || title.chars().count() > 100 || details.description.len() > 5000
                    || !matches!(details.privacy.as_str(), "public" | "unlisted" | "private") {
                    return Err("Periksa judul, deskripsi, dan visibilitas YouTube.".into());
                }
                if details.require_shorts && !details.shorts.as_ref().is_some_and(ShortsFile::eligible) {
                    return Err("Shorts perlu video vertikal atau persegi dengan durasi maksimal 3 menit.".into());
                }
                work.title = title.into();
                work.description = details.description;
                work.privacy = details.privacy;
                work.kids = details.kids.ok_or("Pilih audiens YouTube dahulu.")?;
            }
            if tiktok && details.tiktok_api && !s.connected(1) {
                return Err("Hubungkan API TikTok dahulu.".into());
            }

            let mut targets = Vec::with_capacity(2);
            if youtube { targets.push(0); } else { s.saved.states[0] = State::Skipped; }
            if tiktok {
                if details.tiktok_api {
                    targets.push(1);
                } else {
                    if let Err(error) = reopen_studio() {
                        s.saved.states = [State::Ready, State::Ready];
                        return Err(error);
                    }
                    let copied = copy_video_path(&work.path).is_ok();
                    s.saved.states[1] = State::Studio(copied);
                }
                s.saved.settings.tiktok_api = details.tiktok_api;
            } else {
                s.saved.states[1] = State::Skipped;
            }
            s.saved.settings.destinations = Some(details.destinations);
            s.saved.work = Some(work.clone());
            targets
        }
    };
    for &i in &targets { s.saved.states[i] = State::Sending(0); }
    s.save();
    for i in targets {
        let token = s.tokens[i].clone();
        let job = Job { path: work.path.clone(), title: work.title.clone(), description: work.description.clone(),
            privacy: work.privacy.clone(), made_for_kids: work.kids };
        let shared = Arc::clone(app.inner());
        std::thread::spawn(move || {
            let report = |state| {
                let mut session = shared.lock().unwrap();
                let persist = !matches!(state, State::Sending(_));
                session.saved.states[i] = state;
                if persist { session.save(); }
            };
            report(upload::send(i, job, &token, &report));
        });
    }
    Ok(())
}

#[tauri::command]
fn check_tiktok(app: Managed<'_, Shared>) -> Result<(), String> {
    let mut s = app.lock().unwrap();
    if s.checking { return Ok(()); }
    let id = match &s.saved.states[1] {
        State::Draft(id) => Some(id.as_str()),
        State::Unknown(message) => message.strip_prefix("TikTok masih memproses. ID pengiriman: "),
        _ => None,
    }.ok_or("Belum ada draf TikTok untuk diperiksa.")?.to_owned();
    let token = s.tokens[1].clone();
    if token.is_empty() { return Err("Hubungkan akun TikTok dahulu.".into()); }
    s.checking = true;
    let shared = Arc::clone(app.inner());
    std::thread::spawn(move || {
        let result = match upload::check_draft(&token, &id) {
            State::Processing => State::Unknown(format!("TikTok masih memproses. ID pengiriman: {id}")),
            other => other,
        };
        let mut s = shared.lock().unwrap();
        s.saved.states[1] = result;
        s.checking = false;
        s.save();
    });
    Ok(())
}

fn restore_google(shared: Shared) {
    {
        let mut s = shared.lock().unwrap();
        if s.connecting[0] { return; }
        s.connecting[0] = true;
        s.google_refresh_at = None;
    }
    std::thread::spawn(move || {
        let stored = oauth::stored_google();
        let (saved, response) = match stored {
            Ok(Some(mut credential)) => (true, Some(oauth::refresh_google(&mut credential))),
            Ok(None) => (false, None),
            Err(message) => (false, Some(Err(oauth::RefreshError {message, retry: false}))),
        };
        let mut s = shared.lock().unwrap();
        s.connecting[0] = false;
        s.google_saved = saved;
        match response {
            Some(Ok(grant)) => s.set_google_grant(grant),
            Some(Err(error)) => {
                if error.retry {
                    s.google_refresh_at = Some(Instant::now() + Duration::from_secs(45));
                } else {
                    s.tokens[0].clear();
                    s.google_expires = None;
                }
                s.auth_notes[0] = error.message;
            }
            None => {
                s.tokens[0].clear();
                s.google_expires = None;
            }
        }
    });
}

fn connect(shared: Shared, index: usize, provider: oauth::Provider) -> Result<(), String> {
    {
        let mut s = shared.lock().unwrap();
        if s.connecting[index] { return Ok(()); }
        s.connecting[index] = true;
        s.auth_notes[index] = "Selesaikan login di browser.".into();
    }
    std::thread::spawn(move || {
        let result = oauth::connect(provider);
        let mut s = shared.lock().unwrap();
        s.connecting[index] = false;
        match result {
            Ok(grant) if index == 0 => s.set_google_grant(grant),
            Ok(grant) => {
                s.tokens[index] = grant.access_token;
                s.auth_notes[index] = "Akun terhubung.".into();
            }
            Err(error) => s.auth_notes[index] = error,
        }
    });
    Ok(())
}

#[tauri::command]
async fn connect_google(app: Managed<'_, Shared>, replace: bool) -> Result<(), String> {
    if !replace {
        if let Ok(Some(credential)) = oauth::stored_google() {
            return connect(Arc::clone(app.inner()), 0, credential.provider());
        }
    }
    let config = app.lock().unwrap().saved.settings.google.clone().filter(|path| path.is_file());
    let path = match config {
        Some(path) if !replace => path,
        _ => match rfd::AsyncFileDialog::new().add_filter("OAuth Desktop client", &["json"]).pick_file().await {
            Some(file) => file.path().into(),
            None => return Ok(()),
        },
    };
    let provider = oauth::google(&path)?;
    let mut s = app.lock().unwrap();
    s.saved.settings.google = Some(path);
    s.save();
    drop(s);
    connect(Arc::clone(app.inner()), 0, provider)
}

#[tauri::command]
fn connect_tiktok(app: Managed<'_, Shared>, key: String, broker: String, pairing: String) -> Result<(), String> {
    let provider = oauth::tiktok(&key, &broker, &pairing)?;
    let mut s = app.lock().unwrap();
    s.saved.settings.tiktok_key = key.trim().into();
    s.saved.settings.tiktok_broker = broker.trim().into();
    s.save();
    drop(s);
    connect(Arc::clone(app.inner()), 1, provider)
}

fn start_update(shared: Shared) {
    let mut s = shared.lock().unwrap();
    if s.updating || s.update_ready.is_some() { return; }
    s.updating = true;
    s.update_note = "Memeriksa versi terbaru…".into();
    drop(s);
    std::thread::spawn(move || {
        let result = updater::download();
        let mut s = shared.lock().unwrap();
        s.updating = false;
        s.update_note = match result {
            Ok(Some(path)) => { s.update_ready = Some(path); "Pembaruan siap dipasang.".into() }
            Ok(None) => "Versi ini sudah terbaru.".into(),
            Err(error) => error,
        };
    });
}

#[tauri::command]
fn check_update(app: Managed<'_, Shared>) { start_update(Arc::clone(app.inner())); }

#[tauri::command]
fn install_update(app: Managed<'_, Shared>, handle: tauri::AppHandle) -> Result<(), String> {
    let s = app.lock().unwrap();
    if s.busy() || s.connecting.iter().any(|active| *active) { return Err("Tunggu unggahan atau login selesai.".into()); }
    updater::apply(s.update_ready.as_deref().ok_or("Belum ada pembaruan yang diunduh.")?)?;
    handle.exit(0);
    Ok(())
}

#[tauri::command]
fn open_resource(name: String) -> Result<(), String> {
    let url = match name.as_str() {
        "google" => "https://console.cloud.google.com/apis/library/youtube.googleapis.com",
        "studio-stats" => "https://www.tiktok.com/tiktokstudio/analytics/overview",
        "analytics" => "https://console.cloud.google.com/apis/library/youtubeanalytics.googleapis.com",
        "google-clients" => "https://console.cloud.google.com/auth/clients",
        "tiktok" => "https://developers.tiktok.com/apps/",
        "broker" => "https://github.com/pannpanns/AutoUploader#hubungkan-tiktok",
        _ => return Err("Tautan tidak dikenal.".into()),
    };
    open::that(url).map_err(|_| "Browser tidak dapat dibuka.".into())
}

#[tauri::command]
fn open_youtube(app: Managed<'_, Shared>) -> Result<(), String> {
    let s = app.lock().unwrap();
    let State::Video(id, _, _) = &s.saved.states[0] else { return Err("Belum ada video untuk dibuka.".into()); };
    if !id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_') {
        return Err("ID video tidak valid.".into());
    }
    open::that(format!("https://www.youtube.com/watch?v={id}")).map_err(|_| "Browser tidak dapat dibuka.".into())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app.path().app_local_data_dir()?.join("workspace.json");
            let shared = Arc::new(Mutex::new(Session::new(path)));
            app.manage(Arc::clone(&shared));
            restore_google(Arc::clone(&shared));
            start_update(shared);
            Ok(())
        })
        .on_webview_event(|view, event| {
            if let tauri::WebviewEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                if let Some(path) = paths.first() {
                    let result = view.state::<Shared>().lock().unwrap().select(path.clone());
                    if let Err(error) = result {
                        use tauri::Emitter;
                        let _ = view.emit("file-error", error);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![reports::report_db,sync_tabs,youtube_sources, studio_full, open_studio_video, studio_sync, apply_thumbnail, tiktok_stats, channel_stats, snapshot, choose_video, preview_source, open_source, reset_work, send_video, copy_studio_video, reopen_studio, switch_tiktok_to_studio, check_tiktok,
            connect_google, connect_tiktok, check_update, install_update, open_resource, open_youtube])
        .run(tauri::generate_context!())
        .expect("Lintas Klip tidak dapat dimulai");
}

#[cfg(test)]
mod tests {
    use super::ShortsFile;

    #[test]
    fn shorts_use_aspect_ratio_and_duration() {
        let eligible = |width, height, seconds| ShortsFile { width, height, seconds }.eligible();
        assert!(eligible(1080, 1920, 93.0));
        assert!(eligible(1080, 1080, 180.0));
        assert!(!eligible(1920, 1080, 60.0));
        assert!(!eligible(1080, 1920, 180.01));
        assert!(!eligible(0, 1920, 15.0));
        assert!(!eligible(1080, 1920, f64::NAN));
    }
}

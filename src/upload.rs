use reqwest::blocking::{Client, Response};
use reqwest::header::{CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, LOCATION};
use serde_json::{json, Value};
use std::{fs::File, io::Read, path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Job {
    pub path: PathBuf,
    pub title: String,
    pub description: String,
    pub privacy: String,
    pub made_for_kids: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum State {
    Ready,
    Skipped,
    Sending(u8),
    Processing,
    Failed(String),
    Unknown(String),
    Draft(String),
    Studio(bool),
    Posted,
    Video(String, String, bool),
}

fn network(_: reqwest::Error) -> State {
    State::Unknown("Koneksi terputus. Periksa hasil di akun tujuan sebelum mengirim ulang.".into())
}

fn rejected(response: &Response) -> State {
    if response.status().is_server_error() {
        return State::Unknown("Server tidak dapat memastikan hasil. Periksa akun tujuan.".into());
    }
    let code = response.status().as_u16();
    State::Failed(if code == 401 || code == 403 {
        format!("Akses ditolak (HTTP {code}). Periksa izin atau ganti token.")
    } else {
        format!("Platform menolak permintaan (HTTP {code}).")
    })
}

fn field(value: &Value, key: &str) -> Result<String, State> {
    value[key].as_str().filter(|s| !s.is_empty()).map(str::to_owned)
        .ok_or_else(|| State::Unknown("Respons platform tidak berisi informasi yang dibutuhkan.".into()))
}

pub fn send(platform: usize, job: Job, token: &str, mut report: impl FnMut(State)) -> State {
    send_inner(platform, job, token, &mut report).unwrap_or_else(|err| err)
}

fn send_inner(platform: usize, job: Job, token: &str, report: &mut impl FnMut(State)) -> Result<State, State> {
    let mut file = File::open(&job.path).map_err(|_| State::Failed("File tidak dapat dibuka.".into()))?;
    let total = file.metadata().map_err(|_| State::Failed("Ukuran file tidak dapat dibaca.".into()))?.len();
    if total == 0 { return Err(State::Failed("File kosong.".into())); }
    let client = Client::builder().timeout(Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(network)?;
    let mime = match job.path.extension().and_then(|ext| ext.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        _ => return Err(State::Failed("Pilih video MP4, MOV, atau WebM.".into())),
    };
    let (url, id, chunk) = if platform == 0 {
        let response = client.post("https://www.googleapis.com/upload/youtube/v3/videos")
            .query(&[("uploadType", "resumable"), ("part", "snippet,status")]).bearer_auth(token)
            .header("X-Upload-Content-Length", total).header("X-Upload-Content-Type", mime)
            .json(&json!({"snippet":{"title":job.title,"description":job.description},
                "status":{"privacyStatus":job.privacy,"selfDeclaredMadeForKids":job.made_for_kids}}))
            .send().map_err(network)?;
        if !response.status().is_success() { return Err(rejected(&response)); }
        let url = response.headers().get(LOCATION).and_then(|v| v.to_str().ok())
            .ok_or_else(|| State::Unknown("URL sesi YouTube tidak tersedia.".into()))?.to_owned();
        (url, String::new(), 8 * 1024 * 1024)
    } else {
        let chunk = total.min(16_000_000);
        if total > 4_000_000_000 { return Err(State::Failed("Video TikTok melebihi 4 GB.".into())); }
        let response = tiktok(&client, token, "inbox/video/init/", json!({"source_info":{
            "source":"FILE_UPLOAD","video_size":total,"chunk_size":chunk,"total_chunk_count":total/chunk}}))?;
        (field(&response, "upload_url")?, field(&response, "publish_id")?, chunk)
    };
    let parsed = reqwest::Url::parse(&url).map_err(|_| State::Unknown("URL sesi tidak valid.".into()))?;
    if parsed.scheme() != "https" { return Err(State::Unknown("URL sesi harus memakai HTTPS.".into())); }
    let mut offset = 0;
    while offset < total {
        let remaining = total - offset;
        let size = if platform == 1 && remaining < chunk * 2 { remaining } else { remaining.min(chunk) };
        let mut bytes = vec![0; size as usize];
        file.read_exact(&mut bytes).map_err(|_| State::Failed("File berubah atau tidak terbaca.".into()))?;
        let end = offset + size;
        let mut request = client.put(parsed.clone()).header(CONTENT_TYPE, mime).header(CONTENT_LENGTH, size)
            .header(CONTENT_RANGE, format!("bytes {offset}-{}/{total}", end - 1)).body(bytes);
        if platform == 0 { request = request.bearer_auth(token); }
        let response = request.send().map_err(network)?;
        let status = response.status().as_u16();
        if platform == 0 && end == total && response.status().is_success() {
            let video: Value = response.json().map_err(network)?;
            return Ok(State::Video(field(&video, "id")?, field(&video["status"], "privacyStatus")?, video["status"]["uploadStatus"] == "processed"));
        }
        if platform == 0 && status == 308 && end < total {
            let expected = format!("bytes=0-{}", end - 1);
            if response.headers().get("Range").and_then(|v| v.to_str().ok()) != Some(expected.as_str()) {
                return Err(State::Unknown("Posisi transfer YouTube tidak dapat dipastikan.".into()));
            }
        } else if platform == 1 && ((end < total && status == 206) || (end == total && status == 201)) {
            // TikTok acknowledges intermediate chunks and final transfer separately.
        } else if response.status().is_success() || status == 308 {
            return Err(State::Unknown("Platform memberi respons transfer yang tidak terduga.".into()));
        } else {
            return Err(rejected(&response));
        }
        offset = end;
        report(State::Sending((offset * 100 / total) as u8));
    }
    report(State::Processing);
    for _ in 0..12 {
        std::thread::sleep(Duration::from_secs(5));
        match check_draft(token, &id) {
            State::Processing => {}
            other => return Ok(other),
        }
    }
    Ok(State::Unknown(format!("TikTok masih memproses. ID pengiriman: {id}")))
}

fn tiktok(client: &Client, token: &str, endpoint: &str, body: Value) -> Result<Value, State> {
    let response = client.post(format!("https://open.tiktokapis.com/v2/post/publish/{endpoint}"))
        .bearer_auth(token).json(&body).send().map_err(network)?;
    if !response.status().is_success() { return Err(rejected(&response)); }
    let data: Value = response.json().map_err(network)?;
    let code = field(&data["error"], "code")?;
    if code != "ok" {
        return Err(if code == "internal_error" { State::Unknown("Status TikTok tidak tersedia.".into()) }
            else { State::Failed(format!("TikTok: {code}")) });
    }
    Ok(data["data"].clone())
}

pub fn check_draft(token: &str, id: &str) -> State {
    let Ok(client) = Client::builder().timeout(Duration::from_secs(25)).build() else {
        return State::Draft(id.into());
    };
    match tiktok(&client, token, "status/fetch/", json!({"publish_id":id})) {
        Ok(data) => match data["status"].as_str() {
            Some("SEND_TO_USER_INBOX") => State::Draft(id.into()),
            Some("PUBLISH_COMPLETE") => State::Posted,
            Some("FAILED") => State::Failed(format!("TikTok: {}", data["fail_reason"].as_str().unwrap_or("pengiriman gagal"))),
            _ => State::Processing,
        },
        Err(_) => State::Unknown(format!("TikTok masih memproses. ID pengiriman: {id}")),
    }
}


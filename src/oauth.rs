use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use reqwest::{blocking::Client, Url};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{io::{BufRead, BufReader, Write}, net::TcpListener, path::Path, time::{Duration, Instant}};

#[derive(Deserialize)]
struct GoogleFile { installed: Google }
#[derive(Deserialize)]
struct Google { client_id: String, client_secret: String }

#[derive(Clone)]
pub enum Provider {
    YouTube { id: String, secret: String },
    TikTok { key: String, broker: Url, pairing: String },
}

pub fn google(path: &Path) -> Result<Provider, String> {
    let data = std::fs::read(path).map_err(|_| "File OAuth Google tidak dapat dibaca.")?;
    let config: GoogleFile = serde_json::from_slice(&data).map_err(|_| "Pilih JSON OAuth bertipe Desktop app.")?;
    if config.installed.client_id.is_empty() { return Err("Client ID Google kosong.".into()); }
    Ok(Provider::YouTube { id: config.installed.client_id, secret: config.installed.client_secret })
}

pub fn tiktok(key: &str, broker: &str, pairing: &str) -> Result<Provider, String> {
    let url = Url::parse(broker.trim()).map_err(|_| "URL broker TikTok tidak valid.")?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some()
        || key.trim().is_empty() || pairing.len() < 24 {
        return Err("Isi Client key, URL broker HTTPS, dan kode pairing.".into());
    }
    Ok(Provider::TikTok { key: key.trim().into(), broker: url, pairing: pairing.into() })
}

fn random() -> Result<String, String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "Generator acak Windows tidak tersedia.")?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

#[derive(Deserialize)]
pub struct Grant {
    pub access_token: String,
    pub expires_in: Option<u64>,
    refresh_token: Option<String>,
    scope: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct GoogleCredential {
    id: String,
    secret: String,
    refresh_token: String,
}

impl GoogleCredential {
    pub fn provider(&self) -> Provider {
        Provider::YouTube { id: self.id.clone(), secret: self.secret.clone() }
    }

    fn store(&self) -> Result<(), String> {
        let bytes = serde_json::to_vec(self).map_err(|_| "Kredensial Google tidak dapat disiapkan.")?;
        credential_entry()?.set_secret(&bytes).map_err(|_| "Windows tidak dapat menyimpan akses Google.")
        .map_err(str::to_owned)
    }
}

fn credential_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("com.pannpanns.kirimvideo", "google.youtube.upload")
        .map_err(|_| "Windows Credential Manager tidak dapat diakses.".into())
}

pub fn stored_google() -> Result<Option<GoogleCredential>, String> {
    match credential_entry()?.get_secret() {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some)
            .map_err(|_| "Akses Google tersimpan tidak dapat dibaca. Hubungkan ulang.".into()),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("Windows Credential Manager tidak dapat membaca akses Google.".into()),
    }
}

const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

fn client() -> Result<Client, String> {
    Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(25))
        .build().map_err(|_| "Klien OAuth tidak dapat disiapkan.".into())
}

pub struct RefreshError {
    pub message: String,
    pub retry: bool,
}

pub fn refresh_google(credential: &mut GoogleCredential) -> Result<Grant, RefreshError> {
    let temporary = || RefreshError { message: "Akses Google belum dapat diperbarui. Akan dicoba lagi.".into(), retry: true };
    let response = client().map_err(|_| temporary())?.post(GOOGLE_TOKEN_URL)
        .form(&[("client_id", credential.id.as_str()), ("client_secret", credential.secret.as_str()),
            ("refresh_token", credential.refresh_token.as_str()), ("grant_type", "refresh_token")])
        .send().map_err(|_| temporary())?;
    if !response.status().is_success() {
        if response.status().is_server_error() || response.status().as_u16() == 429 {
            return Err(temporary());
        }
        return Err(RefreshError { message: "Sesi Google tidak berlaku lagi. Hubungkan ulang YouTube.".into(), retry: false });
    }
    let grant: Grant = response.json().map_err(|_| temporary())?;
    if grant.access_token.is_empty() { return Err(temporary()); }
    if let Some(replacement) = grant.refresh_token.as_ref().filter(|token| !token.is_empty()) {
        credential.refresh_token.clone_from(replacement);
        credential.store().map_err(|message| RefreshError { message, retry: false })?;
    }
    Ok(grant)
}

pub fn connect(provider: Provider) -> Result<Grant, String> {
    let server = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| "Callback browser tidak dapat dibuka.")?;
    server.set_nonblocking(true).map_err(|_| "Callback browser gagal disiapkan.")?;
    let port = server.local_addr().map_err(|_| "Port callback tidak tersedia.")?.port();
    let redirect = format!("http://127.0.0.1:{port}/callback/");
    let verifier = random()?;
    let state = random()?;
    let digest = Sha256::digest(verifier.as_bytes());
    let (authorization, key_name, id, scope, challenge) = match &provider {
        Provider::YouTube { id, .. } => ("https://accounts.google.com/o/oauth2/v2/auth", "client_id", id, "https://www.googleapis.com/auth/youtube.upload https://www.googleapis.com/auth/youtube.readonly https://www.googleapis.com/auth/yt-analytics.readonly", URL_SAFE_NO_PAD.encode(digest)),
        Provider::TikTok { key, .. } => ("https://www.tiktok.com/v2/auth/authorize/", "client_key", key, "user.info.basic,video.upload", format!("{digest:x}")),
    };
    let mut url = Url::parse(authorization).expect("constant authorization URL");
    url.query_pairs_mut().extend_pairs([
        (key_name, id.as_str()), ("scope", scope), ("redirect_uri", &redirect), ("response_type", "code"),
        ("state", &state), ("code_challenge", &challenge), ("code_challenge_method", "S256"),
    ]);
    if matches!(&provider, Provider::YouTube { .. }) {
        url.query_pairs_mut().append_pair("access_type", "offline").append_pair("prompt", "consent select_account");
    }
    open::that(url.as_str()).map_err(|_| "Browser tidak dapat dibuka.")?;
    let code = callback(server, &redirect, &state)?;
    let client = client()?;
    let response = match &provider {
        Provider::YouTube { id, secret } => client.post(GOOGLE_TOKEN_URL)
            .form(&[("client_id", id.as_str()), ("client_secret", secret.as_str()), ("code", &code),
                ("code_verifier", &verifier), ("redirect_uri", &redirect), ("grant_type", "authorization_code")]),
        Provider::TikTok { broker, pairing, .. } => client.post(broker.clone()).bearer_auth(pairing)
            .json(&serde_json::json!({"code":code,"code_verifier":verifier,"redirect_uri":redirect})),
    }.send().map_err(|_| "Pertukaran kode OAuth tidak dapat dihubungi.")?;
    if !response.status().is_success() { return Err(format!("Pertukaran kode OAuth ditolak (HTTP {}). Periksa konfigurasi dan izin.", response.status().as_u16())); }
    let token: Grant = response.json().map_err(|_| "Platform tidak mengembalikan access token.")?;
    if token.access_token.is_empty() { return Err("Access token kosong.".into()); }
    if let Some(granted) = &token.scope {
        let expected = scope.rsplit(',').next().unwrap_or(scope).split_whitespace().next().unwrap_or(scope);
        if !granted.split([',', ' ']).any(|s| s == expected) { return Err("Izin unggah tidak diberikan.".into()); }
    }
    if let Provider::YouTube { id, secret } = provider {
        let refresh_token = token.refresh_token.as_ref().filter(|value| !value.is_empty())
            .ok_or("Google belum memberikan akses tersimpan. Hubungkan ulang dan setujui akses.")?.clone();
        GoogleCredential { id, secret, refresh_token }.store()?;
    }
    Ok(token)
}

fn callback(server: TcpListener, redirect: &str, expected_state: &str) -> Result<String, String> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(180) {
        let (mut stream, _) = match server.accept() {
            Ok(connection) => connection,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100)); continue;
            }
            Err(_) => return Err("Callback browser gagal.".into()),
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut line = String::new();
        use std::io::Read;
        let _ = BufReader::new((&mut stream).take(8192)).read_line(&mut line);
        let mut parts = line.split_whitespace();
        if parts.next() != Some("GET") { continue; }
        let Some(target) = parts.next().filter(|s| s.starts_with("/callback/?")) else { continue; };
        let Ok(url) = Url::parse(redirect).and_then(|base| base.join(target)) else { continue; };
        let fields: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        if fields.get("state").map(String::as_str) != Some(expected_state) {
            let _ = write!(stream, "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            continue;
        }
        let message = "Kembali ke Lintas Klip untuk melihat hasil koneksi.";
        let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{message}", message.len());
        return fields.get("code").filter(|code| !code.is_empty()).cloned().ok_or_else(|| "Login dibatalkan atau izin ditolak.".into());
    }
    Err("Waktu login habis. Coba hubungkan akun lagi.".into())
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn windows_credential_store_keeps_oauth_record() {
        let entry = keyring::Entry::new(
            "com.pannpanns.kirimvideo.test",
            &format!("fixture-{}", std::process::id()),
        ).unwrap();
        let fixture = super::GoogleCredential {
            id: "desktop-test".into(),
            secret: "fixture-not-a-secret".into(),
            refresh_token: "fixture-not-a-token".into(),
        };
        entry.set_secret(&serde_json::to_vec(&fixture).unwrap()).unwrap();
        let stored = entry.get_secret();
        entry.delete_credential().unwrap();
        let restored: super::GoogleCredential = serde_json::from_slice(&stored.unwrap()).unwrap();
        assert_eq!(restored.refresh_token, fixture.refresh_token);
        assert_eq!(restored.id, fixture.id);
    }
}

use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::{Read, Write}, path::PathBuf, process::Command, time::Duration};

#[derive(Deserialize)]
struct Release { tag_name: String, assets: Vec<Asset> }
#[derive(Deserialize)]
struct Asset { name: String, browser_download_url: String, digest: Option<String>, size: u64 }

fn version(s: &str) -> Option<(u32,u32,u32)> {
    let mut parts = s.trim_start_matches('v').split('.');
    let version = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    parts.next().is_none().then_some(version)
}

pub const RELEASE_REPO: &str = "pannpanns/lintas-klip-releases";

pub fn download() -> Result<Option<PathBuf>, String> {
    let repo = RELEASE_REPO;
    let client = Client::builder().user_agent("Lintas-Klip-Windows")
        .timeout(Duration::from_secs(120)).build().map_err(|_| "Klien pembaruan gagal disiapkan.")?;
    let release: Release = client.get(format!("https://api.github.com/repos/{repo}/releases/latest"))
        .send().and_then(|r| r.error_for_status()).and_then(|r| r.json()).map_err(|_| "Rilis publik belum tersedia atau tidak bisa diakses.")?;
    let current = version(env!("CARGO_PKG_VERSION")).expect("numeric package version");
    let next = version(&release.tag_name).ok_or("Tag versi rilis tidak valid.")?;
    if next <= current { return Ok(None); }
    let asset = release.assets.into_iter().find(|asset| asset.name == "auto-uploader.exe")
        .ok_or("Rilis tidak memiliki paket Windows.")?;
    let expected = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:"))
        .ok_or("Digest paket belum tersedia.")?;
    if !asset.browser_download_url.starts_with(&format!("https://github.com/{repo}/releases/download/"))
        || asset.size == 0 || asset.size > 150_000_000 {
        return Err("Alamat atau ukuran paket pembaruan tidak valid.".into());
    }
    let current_exe = std::env::current_exe().map_err(|_| "Folder aplikasi tidak tersedia.")?;
    let staged = current_exe.with_extension("update.tmp");
    if staged.is_file() {
        if digest_matches(&staged, asset.size, expected) { return Ok(Some(staged)); }
        fs::remove_file(&staged).map_err(|_| "File pembaruan lama tidak dapat diganti.")?;
    }
    let result = (|| {
        let mut response = client.get(&asset.browser_download_url).send().and_then(|r| r.error_for_status())
            .map_err(|_| "Paket pembaruan gagal diunduh.")?;
        let mut file = fs::OpenOptions::new().create_new(true).write(true).open(&staged)
            .map_err(|_| "Folder aplikasi tidak bisa ditulis atau masih ada unduhan sebelumnya.")?;
        let mut digest = Sha256::new();
        let mut buffer = [0; 64 * 1024];
        let mut remaining = asset.size;
        while remaining > 0 {
            let count = response.read(&mut buffer).map_err(|_| "Unduhan terputus.")?;
            if count == 0 || count as u64 > remaining { return Err("Ukuran unduhan tidak cocok."); }
            remaining -= count as u64;
            digest.update(&buffer[..count]);
            file.write_all(&buffer[..count]).map_err(|_| "Paket tidak dapat disimpan.")?;
        }
        file.sync_all().map_err(|_| "Paket tidak dapat disimpan.")?;
        if format!("{:x}", digest.finalize()) != expected { return Err("Digest paket tidak cocok."); }
        Ok(())
    })();
    if let Err(error) = result {
        if error != "Folder aplikasi tidak bisa ditulis atau masih ada unduhan sebelumnya." { let _ = fs::remove_file(&staged); }
        return Err(error.into());
    }
    Ok(Some(staged))
}

fn digest_matches(path: &std::path::Path, size: u64, expected: &str) -> bool {
    let Ok(mut file) = fs::File::open(path) else { return false; };
    if file.metadata().map(|info| info.len()).ok() != Some(size) { return false; }
    let mut digest = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => return format!("{:x}", digest.finalize()) == expected,
            Ok(n) => digest.update(&buffer[..n]),
            Err(_) => return false,
        }
    }
}

pub fn apply(staged: &std::path::Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "Lokasi aplikasi tidak diketahui.")?;
    let windows: OsString = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let shell = PathBuf::from(windows).join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let script = r#"
$ErrorActionPreference = 'Stop'
try {
    Wait-Process -Id ([int]$env:KIRIM_UPDATE_PID) -Timeout 25 -ErrorAction SilentlyContinue
    $exe = $env:KIRIM_UPDATE_EXE
    $backup = "$exe.previous"
    [System.IO.File]::Replace($env:KIRIM_UPDATE_STAGE, $exe, $backup)
    Start-Process -FilePath $exe
} catch {
    Add-Type -AssemblyName PresentationFramework
    [System.Windows.MessageBox]::Show("Pembaruan gagal. Buka kembali aplikasi lama.", "Lintas Klip") | Out-Null
}
"#;
    use std::os::windows::process::CommandExt;
    Command::new(shell).args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x08000000)
        .env("KIRIM_UPDATE_PID", std::process::id().to_string()).env("KIRIM_UPDATE_EXE", exe)
        .env("KIRIM_UPDATE_STAGE", staged).spawn().map_err(|_| "Helper pembaruan tidak dapat dijalankan.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::version;
    #[test]
    fn compares_numeric_release_versions() {
        assert!(version("v0.10.0") > version("0.2.0"));
        assert_eq!(version("v0.2.0-beta"), None);
    }
}

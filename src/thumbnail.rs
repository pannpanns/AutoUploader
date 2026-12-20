use base64::{engine::general_purpose::STANDARD, Engine};
use std::time::Duration;

pub fn apply(id: String, token: String, jpeg: String) -> Result<(), String> {
    if jpeg.len() > 2_800_000 { return Err("Thumbnail terlalu besar.".into()); }
    let bytes = STANDARD.decode(jpeg).map_err(|_| "Gambar tidak terbaca.")?;
    if !bytes.starts_with(&[0xff,0xd8,0xff]) || bytes.len()>2_000_000 {
        return Err("Pilih frame JPEG di bawah 2 MB.".into());
    }
    let response = reqwest::blocking::Client::builder().timeout(Duration::from_secs(30)).build()
        .map_err(|_| "Koneksi gagal.")?
        .post("https://www.googleapis.com/upload/youtube/v3/thumbnails/set")
        .query(&[("videoId",id.as_str()),("uploadType","media")])
        .bearer_auth(token).header("Content-Type","image/jpeg").body(bytes).send()
        .map_err(|_| "Koneksi terputus. Periksa thumbnail di YouTube.")?;
    match response.status().as_u16() {
        200..=299 => Ok(()),
        401 => Err("Hubungkan ulang YouTube.".into()),
        403 => Err("Periksa izin thumbnail khusus dan verifikasi channel YouTube.".into()),
        _ => Err("Thumbnail belum diterima YouTube.".into())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_non_jpeg() {
        assert!(super::apply(String::new(),String::new(),"dGVzdA==".into()).is_err());
    }
}
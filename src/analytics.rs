use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::time::Duration;
use chrono::{Days, Utc};

fn get(client: &Client, token: &str, url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let response = client.get(url).query(query).bearer_auth(token).send()
        .map_err(|_| "Tidak dapat menghubungi YouTube. Periksa koneksi.")?;
    let status = response.status();
    let data: Value = response.json().map_err(|_| "Respons YouTube tidak terbaca.")?;
    if status.is_success() { return Ok(data); }
    let reason = data["error"]["errors"][0]["reason"].as_str().unwrap_or("");
    Err(match (status.as_u16(), reason) {
        (429, _) | (_, "quotaExceeded" | "rateLimitExceeded") => "Batas permintaan YouTube tercapai. Coba lagi nanti.",
        (_, "accessNotConfigured") => "Aktifkan YouTube Analytics API dan YouTube Data API v3 di proyek Google Cloud yang sama.",
        (401 | 403, _) => "Akses statistik ditolak. Periksa API dan hubungkan ulang Google dengan izin baca.",
        _ => "Laporan YouTube belum tersedia. Coba lagi nanti.",
    }.into())
}

pub fn load(token: String, days: u32) -> Result<Value, String> {
    if !matches!(days, 7 | 28 | 90) { return Err("Periode tidak tersedia.".into()); }
    let client = Client::builder().timeout(Duration::from_secs(18)).build()
        .map_err(|_| "Koneksi gagal.")?;
    let http=client.clone();
    let auth=token.clone();
    let channel=std::thread::spawn(move || get(&http,&auth,"https://www.googleapis.com/youtube/v3/channels",
        &[("part","snippet,statistics"),("mine","true"),("fields","items(id,snippet/title,statistics/subscriberCount)")]));
    let report = |start: String, end: String, dim: &str, metrics: &str| {
        get(&client, &token, "https://youtubeanalytics.googleapis.com/v2/reports",
            &[("ids","channel==MINE"), ("startDate",&start), ("endDate",&end),
              ("dimensions",dim), ("metrics",metrics)])
    };
    let today = Utc::now().date_naive();
    let daily = report((today - Days::new(u64::from(days)*2+10)).to_string(),
        (today - Days::new(1)).to_string(), "day", "views,estimatedMinutesWatched,subscribersGained,subscribersLost")?;
    let profile=channel.join().map_err(|_|"Gagal membaca channel.")??;
    let info=&profile["items"][0];
    if info.is_null(){return Err("Channel YouTube tidak ditemukan.".into())}
    Ok(json!({"name":info["snippet"]["title"],"total":info["statistics"]["subscriberCount"],"daily":daily["rows"]}))
}

pub fn sources(token:String,days:u32,end:String)->Result<Value,String>{
    if !matches!(days,7|28|90){return Err("Periode tidak tersedia.".into())}
    let date=end.parse::<chrono::NaiveDate>().map_err(|_|"Tanggal tidak valid.")?;
    let start=date.checked_sub_days(Days::new(u64::from(days)-1)).ok_or("Tanggal tidak valid.")?.to_string();
    let client=Client::builder().timeout(Duration::from_secs(12)).build().map_err(|_|"Koneksi gagal.")?;
    let report=get(&client,&token,"https://youtubeanalytics.googleapis.com/v2/reports",
        &[("ids","channel==MINE"),("startDate",&start),("endDate",&end),("dimensions","insightTrafficSourceType"),("metrics","views")])?;
    Ok(report["rows"].clone())
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_unknown_period_before_network() {
        assert!(super::load(String::new(), 0).is_err());
    }
}
use calamine::{open_workbook_auto, Reader};
use chrono::NaiveDate;
use std::{collections::BTreeMap, path::Path};

pub type Report = BTreeMap<String, [Option<u64>; 5]>;

fn date(value: &str) -> Option<NaiveDate> {
    let s = value.trim();
    ["%Y-%m-%d", "%Y/%m/%d", "%m/%d/%Y", "%d-%m-%Y", "%b %d, %Y", "%d %b %Y"]
        .iter().find_map(|fmt| NaiveDate::parse_from_str(s, fmt).ok())
        .or_else(|| {
            let n: u64 = s.parse().ok()?;
            if !(40000..=80000).contains(&n) {return None}
            NaiveDate::from_ymd_opt(1899,12,30)?.checked_add_days(chrono::Days::new(n))
        })
}

fn parse(rows: impl Iterator<Item=Vec<String>>) -> Option<Report> {
    let mut columns = None;
    let mut profile=None;
    let mut shares=None;
    let mut report = Report::new();
    for row in rows {
        let Some([day,views,likes,comments]): Option<[usize;4]> = columns else {
            let header: Vec<_> = row.iter().map(|v| v.trim_start_matches('\u{feff}').trim().to_lowercase().replace('_'," ")).collect();
            let index = |names: &[&str]| header.iter().position(|s| names.contains(&s.as_str()));
            if let (Some(a),Some(b),Some(c),Some(d)) = (
                index(&["date","day","tanggal","hari"]),
                index(&["video views","post views","views","tayangan video","penayangan video","tayangan postingan","tayangan"]),
                index(&["likes","suka","jumlah suka"]),
                index(&["comments","komentar","jumlah komentar"])) {
                profile=index(&["profile views","tayangan profil","kunjungan profil"]);
                shares=index(&["shares","dibagikan","bagikan"]);
                columns = Some([a,b,c,d]);
            }
            continue;
        };
        if row.iter().all(|v| v.trim().is_empty()) { continue; }
        let key = date(row.get(day)?)?.to_string();
        let count = |i: usize| row.get(i)?.trim().replace([',','.', ' '],"").parse::<u64>().ok();
        let values = [Some(count(views)?),Some(count(likes)?),Some(count(comments)?),profile.and_then(count),shares.and_then(count)];
        if report.insert(key,values).is_some() {return None}
    }
    (!report.is_empty()).then_some(report)
}

pub fn read(path: &Path) -> Result<Report,String> {
    let invalid = "Pilih laporan harian dengan kolom tanggal, tayangan video, suka, dan komentar.";
    let meta = path.metadata().map_err(|_| "File tidak ditemukan. Pilih ulang laporan TikTok.")?;
    if !meta.is_file() || meta.len()>10_000_000 {return Err("Pilih file laporan hingga 10 MB.".into())}
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext=="csv" {
        for delimiter in [b',',b';',b'\t'] {
            let mut reader = csv::ReaderBuilder::new().delimiter(delimiter).has_headers(false).flexible(true)
                .from_path(path).map_err(|_| "CSV tidak bisa dibuka.")?;
            let mut rows = reader.records();
            let result = parse(rows.by_ref().map(|r|r.map(|s|s.iter().map(String::from).collect()).unwrap_or_else(|_|vec!["invalid".into()])));
            if let Some(data) = result {return Ok(data)}
        }
    } else if ext=="xlsx" {
        let mut book = open_workbook_auto(path).map_err(|_| "Excel tidak bisa dibuka.")?;
        for name in book.sheet_names() {
            if let Ok(range) = book.worksheet_range(&name) {
                if let Some(data) = parse(range.rows().map(|r|r.iter().map(ToString::to_string).collect())) {return Ok(data)}
            }
        }
    }
    Err(invalid.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_totals() {
        let rows = [["Tanggal","Tayangan video","Suka","Komentar"],["2026-12-01","1.201","41","2"]];
        let parsed = parse(rows.iter().map(|r|r.iter().map(ToString::to_string).collect())).unwrap();
        assert_eq!(parsed["2026-12-01"],[Some(1201),Some(41),Some(2),None,None]);
    }
}
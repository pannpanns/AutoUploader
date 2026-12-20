use rusqlite::{params, Connection};
use serde_json::{json,Value};
use tauri::Manager;

fn open(path:&std::path::Path)->Result<Connection,String>{
    let db=Connection::open(path).map_err(|_|"SQLite tidak bisa dibuka.")?;
    db.busy_timeout(std::time::Duration::from_secs(4)).map_err(|_|"SQLite sibuk.")?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS reports(
        provider TEXT NOT NULL, tab TEXT NOT NULL, days INTEGER NOT NULL,
        stamp INTEGER NOT NULL, payload TEXT NOT NULL,
        PRIMARY KEY(provider,tab,days));").map_err(|_|"Tabel laporan tidak tersedia.")?;
    Ok(db)
}

fn apply(db:&Connection,provider:&str,tab:&str,days:u32,mode:&str,payload:Option<Value>)->Result<Value,String>{
    let valid=match provider{
        "youtube"=>tab=="channel" && matches!(days,7|28|90),
        "tiktok"=>matches!(tab,"overview"|"content"|"viewers"|"followers") && matches!(days,7|28|60|365),
        _=>false
    };
    if !valid{return Err("Kunci laporan tidak valid.".into())}
    match mode{
        "clear"=>{
            db.execute("DELETE FROM reports WHERE provider=?1",[provider]).map_err(|_|"Cache tidak dapat dihapus.")?;
            Ok(Value::Null)
        }
        "save"=>{
            let data=payload.filter(|p|p.is_object()).ok_or("Laporan kosong.")?;
            let stamp=chrono::Utc::now().timestamp_millis();
            db.execute("INSERT OR REPLACE INTO reports VALUES (?1,?2,?3,?4,?5)",
                params![provider,tab,days,stamp,data.to_string()]).map_err(|_|"Laporan gagal disimpan.")?;
            Ok(json!(stamp))
        }
        "read"=>{
            use rusqlite::OptionalExtension;
            let result=db.query_row("SELECT stamp,payload FROM reports WHERE provider=?1 AND tab=?2 AND days=?3",
                params![provider,tab,days],|r| Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?)))
                .optional().map_err(|_|"Laporan gagal dibaca.")?;
            Ok(match result{
                Some((time,raw))=>json!({"time":time,"data":serde_json::from_str::<Value>(&raw).map_err(|_|"Laporan rusak.")?}),
                None=>Value::Null
            })
        }
        _=>Err("Operasi tidak tersedia.".into())
    }
}

#[tauri::command]
pub async fn report_db(handle:tauri::AppHandle,provider:String,tab:String,days:u32,mode:String,payload:Option<Value>)->Result<Value,String>{
    let root=handle.path().app_local_data_dir().map_err(|_|"Folder data tidak tersedia.")?;
    tauri::async_runtime::spawn_blocking(move ||{
        std::fs::create_dir_all(&root).map_err(|_|"Folder laporan tidak tersedia.")?;
        apply(&open(&root.join("analytics.sqlite3"))?,&provider,&tab,days,&mode,payload)
    }).await.map_err(|_|"SQLite tidak merespons.".to_owned())?
}

#[test]
fn survives_restart_and_separates_ranges(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("cache.db");
    apply(&open(&path).unwrap(),"tiktok","content",28,"save",Some(json!({"videos":[1]}))).unwrap();
    let db=open(&path).unwrap();
    assert_eq!(apply(&db,"tiktok","content",28,"read",None).unwrap()["data"]["videos"][0],1);
    assert!(apply(&db,"tiktok","content",7,"read",None).unwrap().is_null());
    apply(&db,"tiktok","content",28,"clear",None).unwrap();
    assert!(apply(&db,"tiktok","content",28,"read",None).unwrap().is_null());
}
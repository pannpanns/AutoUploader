use crate::tiktok_report;
use serde_json::{Value,json};
use std::{net::TcpStream, path::{Path,PathBuf}, process::{Command,Child,Stdio}, sync::Mutex,
    thread::sleep, time::{Duration,Instant}};
use tungstenite::{Message, WebSocket};

const URL: &str = "https://www.tiktok.com/tiktokstudio/analytics/overview";
const LOGIN: &str = "Buka TikTok di Chrome untuk masuk atau menyelesaikan verifikasi.";
const CHROME: &str = "Chrome tidak merespons. Tutup jendela TikTok Lintas Klip dan coba lagi.";
static LOCK: Mutex<()> = Mutex::new(());

fn chrome(dir: &Path) -> Result<Command,String> {
    let exe = ["ProgramFiles","ProgramFiles(x86)","LOCALAPPDATA"].iter().filter_map(std::env::var_os)
        .map(|p|PathBuf::from(p).join("Google/Chrome/Application/chrome.exe"))
        .find(|p|p.is_file()).ok_or("Google Chrome tidak ditemukan. Instal Chrome untuk menyinkronkan TikTok.")?;
    let mut cmd = Command::new(exe);
    cmd.arg(format!("--user-data-dir={}",dir.display()))
        .args(["--no-first-run","--no-default-browser-check","--disable-background-mode"])
        .stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null());
    Ok(cmd)
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        for _ in 0..12 {
            if let Ok(Some(_)) = self.0.try_wait() { return; }
            sleep(Duration::from_millis(100));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Browser {
    socket: WebSocket<TcpStream>,
    serial: u32,
    _child: Process,
}

impl Browser {
    fn start(dir:&Path, visible:bool) -> Result<Self,String> {
        let port_file = dir.join("DevToolsActivePort");
        if port_file.exists() {std::fs::remove_file(&port_file).map_err(|_| CHROME)?;}
        let mut command=chrome(dir)?;
        if !visible {command.arg("--headless");}
        let mut child = Process(command.args(["--remote-debugging-port=0",
            "--remote-debugging-address=127.0.0.1","--window-size=1440,1000","about:blank"])
            .spawn().map_err(|_| CHROME)?);
        for _ in 0..100 {
            sleep(Duration::from_millis(120));
            if child.0.try_wait().map_err(|_| CHROME)?.is_some() { return Err(CHROME.into()); }
            let Ok(file) = std::fs::read_to_string(&port_file) else {continue};
            let mut lines = file.lines();
            let Some(port) = lines.next().and_then(|s|s.parse::<u16>().ok()) else {continue};
            let Some(path) = lines.next().filter(|s|s.starts_with("/devtools/browser/")) else {continue};
            let stream = TcpStream::connect(("127.0.0.1",port)).map_err(|_| CHROME)?;
            stream.set_read_timeout(Some(Duration::from_secs(8))).map_err(|_| CHROME)?;
            stream.set_write_timeout(Some(Duration::from_secs(5))).map_err(|_| CHROME)?;
            let (socket,_) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"),stream).map_err(|_| CHROME)?;
            return Ok(Self {socket, serial:0, _child:child});
        }
        Err(CHROME.into())
    }

    fn call(&mut self, method:&str, params:Value, session:Option<&str>) -> Result<Value,String> {
        self.serial+=1;
        let mut req = json!({"id":self.serial,"method":method,"params":params});
        if let Some(s)=session {req["sessionId"]=json!(s);}
        self.socket.send(Message::Text(req.to_string().into())).map_err(|_| CHROME)?;
        let start=Instant::now();
        while start.elapsed()<Duration::from_secs(10) {
            let Message::Text(text)=self.socket.read().map_err(|_| CHROME)? else {continue};
            let answer:Value=serde_json::from_str(&text).map_err(|_| CHROME)?;
            if answer["id"]==self.serial {
                if answer.get("error").is_some() {return Err(CHROME.into())}
                return Ok(answer["result"].clone())
            }
        }
        Err(CHROME.into())
    }

    fn report(&mut self, url:&str, script:&str, visible:bool) -> Result<Value,String> {
        let out=tempfile::tempdir().map_err(|_| "Folder sementara tidak tersedia.")?;
        self.call("Browser.setDownloadBehavior",json!({"behavior":"allow","downloadPath":out.path()}),None)?;
        let pages=self.call("Target.getTargets",json!({}),None)?;
        let target=match pages["targetInfos"].as_array().and_then(|items|items.iter()
            .find(|t| t["type"]=="page" && t["url"]=="about:blank")) {
            Some(tab)=>tab.clone(),
            None=>self.call("Target.createTarget",json!({"url":"about:blank"}),None)?,
        };
        let attached=self.call("Target.attachToTarget",json!({"targetId":target["targetId"],"flatten":true}),None)?;
        let session=Some(attached["sessionId"].as_str().ok_or(CHROME)?);
        self.call("Page.navigate",json!({"url":url}),session)?;
        let start=Instant::now();
        let mut ready=None;
        let mut invalid=false;
        let mut overview=Value::Null;
        let overview_script=include_str!("overview.js");
        while start.elapsed()<Duration::from_secs(if visible {300} else {40}) {
            sleep(Duration::from_millis(320));
            for item in std::fs::read_dir(out.path()).map_err(|_| CHROME)?.flatten() {
                let path=item.path();
                let ext=path.extension().and_then(|v|v.to_str()).unwrap_or("").to_lowercase();
                if matches!(ext.as_str(),"csv"|"xlsx") && item.file_type().is_ok_and(|f|f.is_file()) {
                    if let Ok(report)=tiktok_report::read(&path) {
                        return Ok(json!({"daily":report,"overview":overview}));
                    }
                    invalid=true;
                    let _=std::fs::remove_file(path);
                }
            }
            let value=self.call("Runtime.evaluate",json!({"expression":script,"returnByValue":true,"userGesture":true}),session)?;
            let result=&value["result"]["value"];
            match result.as_str() {
                Some("login" | "outside") if visible => {ready=None;continue},
                Some("login") => return Err(LOGIN.into()),
                Some("outside") if start.elapsed().as_secs()>8 => return Err("Chrome belum membuka halaman analitik TikTok.".into()),
                Some("outside") => continue,
                _ => {}
            }
            if script.contains("window.__lkSection") {
                if result["section"].is_string() && result.to_string().len()<150000 {let mut output=result.clone();
                    let clip=&result["clip"];
                    if clip.is_object() && clip["width"].as_f64().is_some_and(|w|w<=3200.0) && clip["height"].as_f64().is_some_and(|h|h<=560.0) {
                        if let Ok(image)=self.call("Page.captureScreenshot",json!({"format":"png","clip":clip,"captureBeyondViewport":true}),session){
                            if let Some(png)=image["data"].as_str().filter(|s|s.len()<1_500_000){output["chart"]=json!(png);}
                        }
                    }
                    return Ok(output);}
                if ready.get_or_insert_with(Instant::now).elapsed().as_secs()>18 {
                    return Err("Rincian tab belum terbaca. Buka laporan lengkap di TikTok Studio.".into())
                }
                continue;
            }
            let extra=self.call("Runtime.evaluate",json!({"expression":overview_script,"returnByValue":true}),session)?;
            let candidate=&extra["result"]["value"];
            if candidate["metrics"].as_array().is_some_and(|a|a.len()==5) && candidate.to_string().len()<8192 {
                overview=candidate.clone();
            }
            if let Some(values)=result["summary"].as_array() {
                if values.len()==3 && values.iter().all(|v|v.as_str().is_some_and(|s|s.len()<=32)) {
                    let mut response=json!({"summary":values,"period":result["period"].as_u64(),"overview":overview});
                    if let Ok(bounds)=self.call("Runtime.evaluate",json!({"expression":include_str!("chart_preview.js"),"returnByValue":true}),session) {
                        let clip=&bounds["result"]["value"];
                        if clip.is_object() && clip["width"].as_f64().is_some_and(|w|w<=3200.0) {
                            if let Ok(image)=self.call("Page.captureScreenshot",json!({"format":"png","clip":clip,"captureBeyondViewport":true}),session) {
                                if let Some(png)=image["data"].as_str().filter(|s|s.len()<1_500_000) {
                                    response["preview"]=json!(png);
                                }
                            }
                        }
                    }
                    return Ok(response);
                }
            }
            if ready.get_or_insert_with(Instant::now).elapsed().as_secs()>35 {break}
        }
        if invalid {return Err("Format unduhan TikTok belum dikenali.".into())}
        if ready.is_none() {return Err(LOGIN.into())}
        Err("Angka Overview belum terbaca dan laporan harian belum diterima. Coba buka Studio lewat Chrome.".into())
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _=self.socket.send(Message::Text(json!({"id":99999,"method":"Browser.close"}).to_string().into()));
    }
}

pub fn full(root:PathBuf,section:String)->Result<(),String>{
    if !matches!(section.as_str(),"content"|"viewers"|"followers"){return Err("Tab tidak tersedia.".into())}
    let _guard=LOCK.try_lock().map_err(|_|"Tunggu sinkronisasi selesai.")?;
    let url=format!("https://www.tiktok.com/tiktokstudio/analytics/{section}");
    chrome(&root.join("StudioChrome"))?.args(["--new-window",&url]).spawn().map_err(|_|CHROME)?;
    Ok(())
}

fn wrap(script:String,days:u32)->String{
    let range=include_str!("period.js").replace("__DAYS__",&days.to_string());
    format!("({range}) || ({script})")
}
pub fn batch(root:PathBuf,days:u32,first:String,progress:tauri::ipc::Channel<Value>)->Result<(),String>{
    let _guard=LOCK.try_lock().map_err(|_|"Chrome sedang digunakan.")?;
    let mut tabs=["overview","content","viewers","followers"];
    if !matches!(days,7|28|60|365){return Err("Periode tidak tersedia.".into())}
    let pos=tabs.iter().position(|v|*v==first.as_str()).ok_or("Tab tidak tersedia.")?;
    tabs.swap(0,pos);
    let dir=root.join("StudioChrome");
    if !dir.join("Default").is_dir(){return Err(LOGIN.into())}
    let mut browser=Browser::start(&dir,false)?;
    for tab in tabs {
        let script=if tab=="overview"{include_str!("studio.js")}else{include_str!("sections.js")};
        let script=script.replace("__SECTION__",tab).replace("__DAYS__",&days.to_string());
        let url=format!("https://www.tiktok.com/tiktokstudio/analytics/{tab}");
        let message=match browser.report(&url,&wrap(script,days),false){
            Ok(data)=>json!({"tab":tab,"data":data}),
            Err(error) if error==LOGIN=>return Err(error),
            Err(error)=>json!({"tab":tab,"error":error}),
        };
        progress.send(message).map_err(|_|"Aplikasi telah ditutup.")?;
    }
    Ok(())
}

pub fn sync(root:PathBuf, login:bool, days:u32, section:String) -> Result<Value,String> {
    let _guard=LOCK.try_lock().map_err(|_| "Sinkronisasi TikTok masih berlangsung.")?;
    if !matches!(days,7|28|60|365) {return Err("Periode tidak tersedia.".into())}
    let dir=root.join("StudioChrome");
    if !login && !dir.join("Default").is_dir() {return Err(LOGIN.into())}
    if !matches!(section.as_str(),"overview"|"content"|"viewers"|"followers"){return Err("Tab tidak tersedia.".into())}
    if section!="overview" {
        let script=include_str!("sections.js").replace("__SECTION__",&section).replace("__DAYS__",&days.to_string());
        let url=format!("https://www.tiktok.com/tiktokstudio/analytics/{section}");
        return Browser::start(&dir,login)?.report(&url,&wrap(script,days),login);
    }
    let script=include_str!("studio.js").replace("__DAYS__", &days.to_string());
    Browser::start(&dir,login)?.report(URL,&wrap(script,days),login)
}

#[cfg(all(test,target_os="windows"))]
mod tests {
    use super::*;

    #[test]
    fn headless_studio_fixture() {
        let base=tempfile::tempdir().unwrap();
        let page=base.path().join("studio.html");
        std::fs::write(&page,r#"<html><body>
            <button onclick="document.querySelector('dialog').showModal()">Download data</button>
            <dialog>Xlsx CSV <button onclick="downloadReport()">Download data</button></dialog>
            <script>
              function downloadReport(){
                const csv='Date,Video Views,Likes,Comments\n2026-12-01,1201,41,2';
                const a=document.createElement('a');
                a.href=URL.createObjectURL(new Blob([csv],{type:'text/csv'}));
                a.download='Overview.csv';document.body.append(a);a.click();
              }
            </script></body></html>"#).unwrap();
        let script=include_str!("studio.js").replace("__DAYS__","28")
            .replace("const here = location;", "const here = new URL('https://www.tiktok.com/tiktokstudio/analytics/overview');");
        let url=tauri::Url::from_file_path(&page).unwrap();
        let dir=base.path().join("profile");
        let mut browser=Browser::start(&dir,false).unwrap();
        let report=browser.report(url.as_str(),&script,false).unwrap();
        let second=browser.report(url.as_str(),&script,false).unwrap();
        assert_eq!(second,report);
        drop(browser);
        assert_eq!(report["daily"]["2026-12-01"],json!([1201,41,2,null,null]));
        std::fs::write(&page,"<body>Last 7 days<br>Video views<br>123<br>Likes<br>5<br>Comments<br>2</body>").unwrap();
        let summary=Browser::start(&dir,true).unwrap().report(url.as_str(),&script,true).unwrap();
        assert_eq!(summary["summary"],json!(["123","5","2"]));
        assert_eq!(summary["period"],7);
    }
}

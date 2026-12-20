use crate::tiktok_report::{self, Report};
use serde_json::{Value,json};
use std::{net::TcpStream, path::{Path,PathBuf}, process::{Command,Child,Stdio}, sync::Mutex,
    thread::sleep, time::{Duration,Instant}};
use tungstenite::{Message, WebSocket};

const URL: &str = "https://www.tiktok.com/tiktokstudio/analytics/overview";
const LOGIN: &str = "Masuk atau verifikasi di Chrome, lalu tutup jendela TikTok dan muat ulang.";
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
    fn start(dir:&Path) -> Result<Self,String> {
        let port_file = dir.join("DevToolsActivePort");
        if port_file.exists() {std::fs::remove_file(&port_file).map_err(|_| CHROME)?;}
        let mut child = Process(chrome(dir)?.args(["--headless","--remote-debugging-port=0",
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

    fn report(&mut self, url:&str, script:&str) -> Result<Report,String> {
        let out=tempfile::tempdir().map_err(|_| "Folder sementara tidak tersedia.")?;
        self.call("Browser.setDownloadBehavior",json!({"behavior":"allow","downloadPath":out.path()}),None)?;
        let target=self.call("Target.createTarget",json!({"url":"about:blank"}),None)?;
        let attached=self.call("Target.attachToTarget",json!({"targetId":target["targetId"],"flatten":true}),None)?;
        let session=Some(attached["sessionId"].as_str().ok_or(CHROME)?);
        self.call("Page.navigate",json!({"url":url}),session)?;
        let start=Instant::now();
        let mut outside=false;
        while start.elapsed()<Duration::from_secs(40) {
            sleep(Duration::from_millis(700));
            for item in std::fs::read_dir(out.path()).map_err(|_| CHROME)?.flatten() {
                let path=item.path();
                let ext=path.extension().and_then(|v|v.to_str()).unwrap_or("").to_lowercase();
                if matches!(ext.as_str(),"csv"|"xlsx") && item.file_type().is_ok_and(|f|f.is_file()) {
                    return tiktok_report::read(&path);
                }
            }
            let value=self.call("Runtime.evaluate",json!({"expression":script,"returnByValue":true,"userGesture":true}),session)?;
            match value["result"]["value"].as_str() {
                Some("login") => return Err(LOGIN.into()),
                Some("outside") => {outside=true;if start.elapsed().as_secs()>8 {return Err(LOGIN.into())}},
                _ => outside=false,
            }
        }
        Err(if outside {LOGIN} else {"Laporan tidak tersedia. Periksa sesi atau tampilan TikTok Studio di Chrome."}.into())
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _=self.socket.send(Message::Text(json!({"id":99999,"method":"Browser.close"}).to_string().into()));
    }
}

pub fn sync(root:PathBuf, login:bool, days:u32) -> Result<Report,String> {
    let _guard=LOCK.try_lock().map_err(|_| "Sinkronisasi TikTok masih berlangsung.")?;
    if !matches!(days,7|28|90) {return Err("Periode tidak tersedia.".into())}
    let dir=root.join("StudioChrome");
    if login {
        let mut child=chrome(&dir)?.args(["--new-window",URL]).spawn().map_err(|_| CHROME)?;
        let start=Instant::now();
        while child.try_wait().map_err(|_| CHROME)?.is_none() {
            if start.elapsed().as_secs()>300 {return Err(LOGIN.into())}
            sleep(Duration::from_millis(400));
        }
    }
    if !dir.join("Default").is_dir() {return Err(LOGIN.into())}
    let script=include_str!("studio.js").replace("__DAYS__", &days.to_string());
    Browser::start(&dir)?.report(URL,&script)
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
        let report=Browser::start(&dir).unwrap().report(url.as_str(),&script).unwrap();
        assert_eq!(report["2026-12-01"],[1201,41,2]);
        assert!(Browser::start(&dir).is_ok());
    }
}

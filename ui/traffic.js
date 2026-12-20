"use strict";

let tiktok = false;
const youtubeNames = ["Penayangan", "Jam tonton", "Subscriber bersih"];
let metricNames = youtubeNames;
const sourceNames = {
  SHORTS: "Feed Shorts", YT_SEARCH: "Penelusuran YouTube", RELATED_VIDEO: "Video yang disarankan",
  SUBSCRIBER: "Fitur jelajah", EXT_URL: "Eksternal", YT_CHANNEL: "Halaman channel",
  PLAYLIST: "Playlist", NO_LINK_OTHER: "Langsung atau tidak diketahui", YT_OTHER_PAGE: "Halaman YouTube lain",
  NOTIFICATION: "Notifikasi", END_SCREEN: "Layar akhir", ADVERTISING: "Iklan", HASHTAGS: "Hashtag"
};
const numberID = new Intl.NumberFormat("id-ID",{maximumFractionDigits:2});
const shortDate = date => new Date(date).toLocaleDateString("id-ID",{day:"numeric",month:"short",timeZone:"UTC"});
const fmt = n => numberID.format(n);
const motion = () => !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
let requestId = 0, selectedMetric = 0;

function periods(rows, days) {
  const map = new Map(rows.map(([date, views, minutes, gain, loss, shares]) =>
    [date,tiktok?[views,minutes,gain,loss,shares]:[views,minutes/60,gain-loss]]));
  const end = Date.parse([...map.keys()].sort().pop());
  return Array.from({length:days*2}, (_,i)=>{
    const date = new Date(end-(days*2-1-i)*86400000).toISOString().slice(0,10);
    return {date, values:map.get(date)};
  });
}

function element(parent, tag, label) {
  const el = document.createElement(tag);
  if (label !== undefined) el.textContent = label;
  parent.append(el);
  return el;
}

function renderChart(series) {
  const svg = byId("chart"), slider = byId("scrub"), dates = byId("dates");
  const values = series.map(row=>row.values?.[selectedMetric]);
  const known = values.filter(Number.isFinite);
  const low = Math.min(0,...known), high = Math.max(0,...known);
  const x = i => 800*i/(series.length-1);
  const y = v => 180-170*(v-low)/(high-low || 1);
  svg.replaceChildren();
  function shape(tag,attrs) {
    const node = document.createElementNS("http://www.w3.org/2000/svg",tag);
    for (const [key,value] of Object.entries(attrs)) node.setAttribute(key,value);
    svg.append(node);
    return node;
  }
  for (const h of [10,52.5,95,137.5,180,y(0)])
    shape("path",{d:"M0 "+h+" H800",stroke:h===y(0)?"#b6c5ca":"#e9edf1"});
  if(tiktok){
    const grad=shape("linearGradient",{id:"studio-fill",x1:0,y1:0,x2:0,y2:1});
    for(const [offset,opacity] of [[0,.18],[1,.015]]){
      const stop=shape("stop",{offset,"stop-color":"#1475ed","stop-opacity":opacity});
      grad.append(stop);
    }
    let area="";
    values.forEach((v,i)=>{
      if(v==null) return;
      if(values[i-1]==null) area+="M"+x(i)+" 180";
      area+="L"+x(i)+" "+y(v);
      if(values[i+1]==null) area+="L"+x(i)+" 180Z";
    });
    shape("path",{d:area,fill:"url(#studio-fill)"});
  }
  let line = "";
  values.forEach((v,i)=>{
    if (v == null) return;
    line += (values[i-1]==null?"M":"L")+x(i)+" "+y(v);
    if(values[i-1]==null && values[i+1]==null)
      shape("circle",{cx:x(i),cy:y(v),r:3,fill:"currentColor"});
  });
  shape("path",{d:line,fill:"none",stroke:"currentColor","stroke-width":tiktok?1.8:3,
    "stroke-linejoin":"round",pathLength:1,class:"trace"});
  if(tiktok && values.length<=28) values.forEach((v,i)=>{
    if(v!=null) shape("circle",{cx:x(i),cy:y(v),r:3,stroke:"currentColor",fill:"white","stroke-width":1.4});
  });
  const guide = shape("path",{stroke:"#667687","stroke-dasharray":"4 4"});
  const dot = shape("circle",{r:6,stroke:"white","stroke-width":3,fill:"currentColor"});
  dates.replaceChildren();
  for(let j=0;j<5;j++) element(dates,"span",shortDate(series[Math.round((series.length-1)*j/4)].date));
  function focusDay(i) {
    slider.value = i;
    const tip=byId("day-tip");
    tip.hidden=!tiktok;
    if(tiktok){
      tip.textContent=shortDate(series[i].date)+" · "+(values[i]==null?"—":fmt(values[i]));
      tip.style.left="clamp(64px,"+x(i)/8+"%,calc(100% - 64px))";
      tip.style.top="calc(38px + (100% - 66px) * "+(y(values[i]??0)/190)+" - 22px)";
    }
    guide.setAttribute("d","M"+x(i)+" 0 V185");
    dot.setAttribute("cx",x(i));
    dot.setAttribute("cy",y(values[i]??0));
    dot.setAttribute("visibility",values[i]==null?"hidden":"visible");
    const label = shortDate(series[i].date)+"  ·  "+(values[i]==null?"Belum ada data":fmt(values[i])+" "+metricNames[selectedMetric].toLowerCase());
    byId("reading").textContent = tiktok ? metricNames[selectedMetric]+" per hari" : label;
    slider.setAttribute("aria-valuetext",label);
  }
  slider.max = series.length-1;
  slider.oninput = ()=>focusDay(+slider.value);
  slider.onpointermove = e=>{
    if(e.buttons) return;
    const rect = slider.getBoundingClientRect();
    focusDay(Math.round(Math.min(1,Math.max(0,(e.clientX-rect.left)/rect.width))*slider.max));
  };
  focusDay(values.lastIndexOf(Math.max(...known)));
}

function studioInsights(extra) {
  const sources=byId("studio-sources"), queries=byId("studio-queries");
  sources.replaceChildren();
  queries.replaceChildren();
  byId("studio-insights").hidden=false;
  for(const [label,pct] of extra.sources||[]){
    if(!Number.isFinite(pct) || pct<0 || pct>100) continue;
    const row=element(sources,"div");
    element(row,"span",label);
    element(row,"b",fmt(pct)+"%");
    const track=element(row,"div");
    element(track,"div").style.width=pct+"%";
  }
  for(const term of extra.queries||[]) element(queries,"li",term);
  if(!sources.children.length) element(sources,"p","Sumber belum tersedia.");
  if(!queries.children.length) element(queries,"li","Kata pencarian belum tersedia.").className="no-queries";
}

function renderStudio(report,requested,local) {
  const extra=report.overview||{};
  const raw=report.daily || (report.summary ? {} : report);
  const rows=Object.entries(raw).filter(([date])=>/^\d{4}-\d{2}-\d{2}$/.test(date))
    .map(([date,[views,likes,comments,profile,shares]])=>[date,views,profile,likes,comments,shares]);
  const hasRows=rows.length>0;
  const actual=extra.period||report.period;
  const days=hasRows?requested:actual;
  const matching=!hasRows || actual===days;
  const series=hasRows?periods(rows,days):[], current=series.slice(days);
  const metrics=byId("metrics"), plot=byId("chart").parentElement;
  metrics.replaceChildren();
  byId("origins").parentElement.hidden=true;
  const fallback=report.summary||[];
  const totals=[fallback[0],null,fallback[1],fallback[2],null];
  const period=hasRows?shortDate(current[0].date)+" – "+shortDate(current.at(-1).date)
    :actual?actual+" hari":"Periode sesuai Studio";
  const partial=hasRows&&current.some(r=>!r.values);
  byId("report-status").textContent=[local?"TikTok · File lokal":"TikTok Studio",period,partial?"Data parsial":null].filter(Boolean).join(" · ");
  const select=i=>{
    selectedMetric=i;
    [...metrics.children].forEach((item,k)=>item.setAttribute("aria-pressed",String(i===k)));
    plot.hidden=false;
    renderChart(current);
  };
  metricNames.forEach((name,i)=>{
    const points=current.filter(r=>Number.isFinite(r.values?.[i]));
    const sum=items=>items.reduce((s,r)=>s+r.values[i],0);
    const [display,change]=extra.metrics?.[i]||[];
    const btn=element(metrics,"button");
    element(btn,"span",name);
    element(btn,"strong",points.length?fmt(sum(points)):matching?(display||totals[i]||"—"):"—");
    let delta=matching?change:null;
    if(series.length && series.every(r=>Number.isFinite(r.values?.[i]))) {
      const diff=sum(points)-sum(series.slice(0,days));
      delta=(diff>0?"+":"")+fmt(diff);
    }
    if(delta) element(btn,"small",delta).className=/^[-−]/.test(delta)?"down":/^\+/.test(delta)?"up":"";
    btn.disabled=!points.length;
    btn.onclick=()=>select(i);
  });
  plot.hidden=!hasRows;
  if(hasRows) select(metrics.children[selectedMetric]?.disabled===false?selectedMetric:0);
  byId("comparison").textContent=hasRows?(metrics.querySelector("small")?"Perubahan dibanding "+days+" hari sebelumnya":""):
    (actual&&actual!==requested?"Studio menampilkan "+actual+" hari. ":"")+"Ringkasan saja. Rincian per hari belum tersedia.";
  if(!hasRows && report.preview){
    byId("studio-preview").src="data:image/png;base64,"+report.preview;
    byId("studio-preview").hidden=false;
    byId("comparison").textContent="Pratinjau grafik TikTok Studio · Data harian belum tersedia";
  }
  studioInsights(matching?extra:{});
  byId("report").hidden=false;
}

function renderReport(data, days) {
  byId("chart").parentElement.hidden = false;
  const rows = periods(data.daily,days), current = rows.slice(days);
  const metrics = byId("metrics"), sources = byId("origins");
  metrics.replaceChildren();
  sources.replaceChildren();
  byId("report-status").textContent = [data.name,data.total!=null?fmt(data.total)+" subscriber":null,
    shortDate(current[0].date)+" – "+shortDate(current.at(-1).date)+" "+current.at(-1).date.slice(0,4),
    current.some(r=>!r.values)?"Data parsial":null].filter(Boolean).join("  ·  ");
  function selectMetric(i) {
    selectedMetric = i;
    [...metrics.children].forEach((btn,k)=>btn.setAttribute("aria-pressed",String(i===k)));
    renderChart(current);
  }
  const complete = rows.every(r=>r.values);
  byId("comparison").textContent = complete
    ? "Perubahan dibanding "+days+" hari sebelumnya"
    : "Data periode pembanding belum lengkap.";
  metricNames.forEach((name,i)=>{
    const sum = list => list.reduce((n,row)=>n+(row.values?.[i]??0),0);
    const total = sum(current), diff = total-sum(rows.slice(0,days));
    const btn = element(metrics,"button");
    element(btn,"span",name);
    const amount = element(btn,"strong",fmt(total));
    if(motion()){
      const start = performance.now();
      requestAnimationFrame(function count(now){
        const p = Math.min(1,Math.max(0,(now-start)/620));
        const value = total*(1-(1-p)**3);
        amount.textContent = fmt(i===1?value:Math.round(value));
        if(p<1 && amount.isConnected) requestAnimationFrame(count);
      });
    }
    const delta = element(btn,"small",complete?(diff>0?"↑ +":diff<0?"↓ ":"")+fmt(diff):"—");
    if(complete) delta.className = diff>0?"up":diff<0?"down":"";
    btn.onclick = ()=>selectMetric(i);
  });
  selectMetric(selectedMetric);
  sources.parentElement.hidden = tiktok;
  renderSources(data.sources);
}
function renderSources(rows){
  const sources=byId("origins");
  sources.replaceChildren();
  const list = Array.isArray(rows)?rows:[];
  const total = list.reduce((n,row)=>n+row[1],0);
  if(!total) element(sources,"p","Rincian sumber belum tersedia.");
  list.sort((a,b)=>b[1]-a[1]).slice(0,5).forEach(([key,count],i)=>{
    if(!total) return;
    const row = element(sources,"div");
    element(row,"span",sourceNames[key] || key.replaceAll("_"," "));
    const track = element(row,"div"), bar = element(track,"div");
    bar.style.width = count/total*100+"%";
    bar.style.animationDelay = i*75+"ms";
    element(row,"b",fmt(count));
    element(row,"span",fmt(count/total*100)+"%");
  });
}

let section="overview", activeKey="", displayed=false;
const interval=20*60*1000;
const records=new Map(), failures=new Map(), jobs=new Map(), generations={youtube:0,tiktok:0};
let chromeQueue=Promise.resolve();
const cacheKey=(provider,tab,days)=>[provider,tab,days].join(":");
const database=(provider,tab,days,mode,payload=null)=>invoke("report_db",{provider,tab,days,mode,payload});
const periodsByPlatform={youtube:28,tiktok:28};
function currentTime(time){
 return new Date(time).toLocaleString("id-ID",{day:"numeric",month:"short",hour:"2-digit",minute:"2-digit"});
}
function draw(key){
 if(key!==activeKey || byId("traffic-page").hidden)return;
 const [provider,tab,range]=key.split(":"), days=Number(range);
 const entry=records.get(key), error=failures.get(key);
 const busy=jobs.has(provider+":"+days);
 const status=byId("report-status");
 byId("reload-stats").disabled=busy;
 byId("loading-plot").hidden=!!entry||!!error||!busy;
 byId("traffic-page").setAttribute("aria-busy",String(busy));
 byId("stats-help").hidden=provider!=="youtube"||!error||!!entry;
 if(!entry){
   status.textContent=error||(busy?"Menyinkronkan…":"Menunggu koneksi akun…");
   return;
 }
 if(displayed!==entry){
   const data=entry.data;
   if(provider==="youtube"){
     renderReport(data,days);
     byId("report").hidden=false;
   }else if(data.section){
     const old=byId("studio-detail").querySelector("input");
     const search=old?.value, focus=old===document.activeElement;
     renderSection(data);
     const next=byId("studio-detail").querySelector("input");
     if(next && search){next.value=search;next.oninput()}
     if(next && focus)next.focus();
   }else renderStudio(data,days,false);
   entry.caption=status.textContent;
   displayed=entry;
 }
 status.textContent=entry.caption+" · "+currentTime(entry.time)+(error?" · "+error:busy?" · Memperbarui…":"");
}
function repaint(provider,days){
 if(activeKey.startsWith(provider+":")&&activeKey.endsWith(":"+days))draw(activeKey);
}
function save(provider,tab,days,data){
 const key=cacheKey(provider,tab,days);
 failures.delete(key);
 const entry={data,time:Date.now()};
 records.set(key,entry);
 draw(key);
 return database(provider,tab,days,"save",data).catch(()=>{
   if(records.get(key)===entry){failures.set(key,"Gagal menyimpan lokal");draw(key)}
 });
}
function synchronize(provider,days,first,login=false){
 const job=provider+":"+days;
 if(jobs.has(job))return jobs.get(job);
 const epoch=generations[provider];
 const valid=()=>generations[provider]===epoch;
 const tabs=provider==="youtube"?["channel"]:["overview","content","viewers","followers"];
 const done=new Set();
 for(const tab of tabs)failures.delete(cacheKey(provider,tab,days));
 async function run(){
   if(!valid())return;
   if(provider==="youtube"){
     const data=await invoke("channel_stats",{days});
     if(!valid())return;
     if(!data.daily?.length)throw "Belum ada laporan harian.";
     const prior=records.get(cacheKey(provider,first,days))?.data;
     const end=data.daily.map(row=>row[0]).sort().pop();
     const same=prior?.name===data.name && prior.daily.map(row=>row[0]).sort().pop()===end;
     if(same)data.sources=prior.sources;
     await save(provider,first,days,data);
     const sources=await invoke("youtube_sources",{days,end});
     if(!valid())return;
     if(!Array.isArray(sources))throw "Sumber trafik belum tersedia.";
     data.sources=sources;
     const key=cacheKey(provider,first,days);
     if(activeKey===key)renderSources(sources);
     await database(provider,first,days,"save",data);
     return;
   }
   if(login){
     const data=await invoke("studio_sync",{login:true,days,section:"overview"});
     if(valid())await save(provider,"overview",days,data);
     return;
   }
   const progress=new window.__TAURI__.core.Channel();
   progress.onmessage=({tab,data,error})=>{
     if(!valid())return;
     done.add(tab);
     const key=cacheKey(provider,tab,days);
     if(error){failures.set(key,error);draw(key);return}
     const actual=data.period||data.overview?.period;
     if(actual&&actual!==days){
       failures.set(key,"Studio mengembalikan "+actual+" hari. Coba muat ulang.");
       draw(key);return;
     }
     save(provider,tab,days,data);
   };
   await invoke("sync_tabs",{days,first,progress});
 }
 const task=provider==="tiktok"?chromeQueue.then(run):Promise.resolve().then(run);
 const settled=task.catch(error=>{
   if(valid())for(const tab of tabs)if(!done.has(tab))failures.set(cacheKey(provider,tab,days),String(error));
 }).finally(()=>{
   if(jobs.get(job)===settled)jobs.delete(job);
   if(provider==="tiktok")byId("studio-login").disabled=[...jobs.keys()].some(k=>k.startsWith("tiktok:"));
   repaint(provider,days);
 });
 if(provider==="tiktok"){chromeQueue=settled;byId("studio-login").disabled=true}
 jobs.set(job,settled);
 repaint(provider,days);
 return settled;
}
async function clearProvider(provider){
 generations[provider]++;
 for(const map of [records,failures])for(const key of map.keys())if(key.startsWith(provider+":"))map.delete(key);
 if(activeKey.startsWith(provider+":")){activeKey="";displayed=false}
 await database(provider,provider==="youtube"?"channel":"overview",28,"clear").catch(()=>{});
}
for(const id of ["google-connect","google-replace"])byId(id).addEventListener("click",()=>clearProvider("youtube"));
async function cached(provider,tab,days){
 const key=cacheKey(provider,tab,days),epoch=generations[provider];
 if(!records.has(key)){
   const entry=await database(provider,tab,days,"read").catch(()=>null);
   if(entry && epoch===generations[provider]&&!records.has(key))records.set(key,entry);
 }
 return records.get(key);
}
function background(){
 for(const provider of ["youtube","tiktok"]){
   if(provider==="youtube"&&!model?.connected[0])continue;
   const days=periodsByPlatform[provider];
   synchronize(provider,days,provider==="youtube"?"channel":section);
 }
}
let wasConnected=false;
function connectionReady(){
 const connected=!!model?.connected[0];
 if(connected&&!wasConnected)synchronize("youtube",periodsByPlatform.youtube,"channel");
 wasConnected=connected;
}
if(invoke){
 setTimeout(background,350);
 setInterval(background,interval);
}

async function loadTraffic(choose=false,login=false){
  const force=choose?.type==="click";
  login = login === true;
  if(login)await clearProvider("tiktok");
  const picker=byId("period");
  if(picker.options.length===3&&tiktok){
    picker.options[2].value="60";picker.options[2].text="60 hari";
    picker.add(new Option("365 hari","365"));
  }else if(!tiktok&&picker.options.length===4){
    if(picker.selectedIndex===3)picker.value="28";
    picker.remove(3);picker.options[2].value="90";picker.options[2].text="90 hari";
  }
  choose = choose === true;
  byId("import-actions").hidden = !tiktok;
  byId("studio-nav").hidden=!tiktok;
  byId("studio-detail").hidden=true;
  byId("pick-report").hidden=section!=="overview";
  byId("studio-login").textContent=section==="overview"?"Buka Studio di Chrome ↗":"Laporan lengkap di Chrome ↗";
  byId("report").classList.toggle("studio",tiktok);
  byId("studio-preview").hidden=true;
  byId("studio-preview").removeAttribute("src");
  byId("studio-insights").hidden=true;
  metricNames = tiktok ? ["Tayangan video","Kunjungan profil","Suka","Komentar","Dibagikan"] : youtubeNames;
  const id = ++requestId, days = +byId("period").value;
  const provider=tiktok?"tiktok":"youtube",tab=tiktok?section:"channel";
  periodsByPlatform[provider]=days;
  const key=cacheKey(provider,tab,days);
  activeKey=key;displayed=false;
  byId("report").hidden=byId("stats-help").hidden=byId("loading-plot").hidden=true;
  byId("report-status").textContent="";
  if(choose){
    activeKey="";
    try{
      const report=await invoke("tiktok_stats",{choose:true});
      if(id!==requestId)return;
      if(!report)return loadTraffic();
      renderStudio(report,days,true);
    }catch(e){if(id===requestId)byId("report-status").textContent=String(e)}
    return;
  }
  const entry=await cached(provider,tab,days);
  if(id!==requestId)return;
  draw(key);
  if(force||login||!entry||Date.now()-entry.time>=interval)synchronize(provider,days,tab,login);
}
const platforms = [...byId("stat-tabs").children];
platforms.forEach((button,i)=>button.onclick=()=>{
  if(tiktok===Boolean(i)) return;
  tiktok=Boolean(i);
  const select=byId("period");
  const desired=periodsByPlatform[tiktok?"tiktok":"youtube"];
  if(tiktok&&select.options.length===3){select.options[2].value="60";select.options[2].text="60 hari";select.add(new Option("365 hari","365"))}
  select.value=String(desired===90&&select.options.length===4?60:desired);
  selectedMetric=0;
  platforms.forEach((item,k)=>item.setAttribute("aria-pressed",String(i===k)));
  loadTraffic();
});
byId("studio-login").onclick = async()=>{if(section==="overview")return loadTraffic(false,true);await clearProvider("tiktok");return action("studio_full",{section})};
byId("pick-report").onclick = ()=>loadTraffic(true);
byId("stats-account").onclick = ()=>openAccount(0);
byId("period").onchange = byId("reload-stats").onclick = loadTraffic;

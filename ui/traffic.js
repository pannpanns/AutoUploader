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

const youtubeCache=new Map();
let youtubeEpoch=0;
function resetYoutube(){youtubeEpoch++;youtubeCache.clear()}
for(const id of ["google-connect","google-replace"])byId(id).addEventListener("click",resetYoutube);
function youtubeReport(days,force){
  const cached=youtubeCache.get(days);
  if(!force && cached && Date.now()-cached.time<600000)return cached.task;
  const epoch=youtubeEpoch;
  const item={time:Date.now()};
  item.task=invoke("channel_stats",{days}).then(data=>{
    if(!data.daily?.length){if(youtubeCache.get(days)===item)youtubeCache.delete(days);return data}
    if(!("sources" in data)){
      const end=data.daily.map(r=>r[0]).sort().pop();
      data.pending=invoke("youtube_sources",{days,end}).catch(()=>[]).then(rows=>{
        if(epoch===youtubeEpoch)data.sources=rows;
        return rows;
      });
    }
    return data;
  }).catch(e=>{if(youtubeCache.get(days)===item)youtubeCache.delete(days);throw e});
  youtubeCache.set(days,item);
  return item.task;
}
const studioCache=new Map();
let cacheEpoch=0;
function clearStudioCache(){studioCache.clear();cacheEpoch++}
let studioTask=null, studioDays=0, section="overview", activeSection="";
function studioReport(login,days) {
  if (studioTask && (studioDays !== days || section!==activeSection)){
    const pending=requestId;
    return studioTask.catch(()=>null).then(()=>pending===requestId?studioReport(login,days):null);
  }
  if (!studioTask) {
    studioDays=days;
    activeSection=section;
    byId("studio-login").disabled=true;
    byId("pick-report").disabled=true;
    const key=section+":"+days, epoch=cacheEpoch;
    studioTask=invoke("studio_sync",{login,days,section}).then(data=>{
      if(data&&epoch===cacheEpoch) studioCache.set(key,{data,time:Date.now()});
      return data;
    }).finally(()=>{
      studioTask=null;
      byId("studio-login").disabled=false;
      byId("pick-report").disabled=false;
    });
  }
  return studioTask;
}
async function loadTraffic(choose=false,login=false){
  const force=choose?.type==="click";
  login = login === true;
  if(login)clearStudioCache();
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
  byId("report").hidden = byId("stats-help").hidden = true;
  byId("report-status").textContent = tiktok?(choose?"Membaca file…":login?"Biarkan Chrome terbuka. Setelah login, laporan akan dibaca otomatis.":"Menyinkronkan TikTok Studio…"):"Mengambil laporan YouTube…";
  byId("reload-stats").disabled = true;
  byId("loading-plot").hidden = false;
  byId("traffic-page").setAttribute("aria-busy","true");
  try {
    let data;
    if (tiktok) {
      const saved=studioCache.get(section+":"+days);
      const cached=!force&&!login&&!choose&&saved&&Date.now()-saved.time<600000;
      let report = cached?saved.data:choose ? await invoke("tiktok_stats",{choose:true}) : await studioReport(login,days);
      if(id!==requestId) return;
      if(!report) return loadTraffic();
      if(report.section)renderSection(report);
      else renderStudio(report,days,choose);
      if(cached)byId("report-status").textContent+=" · "+new Date(saved.time).toLocaleTimeString("id-ID",{hour:"2-digit",minute:"2-digit"});
      return;
    } else data = await youtubeReport(days,force);
    if(id!==requestId) return;
    if(!data.daily?.length){
      byId("report-status").textContent = data.name+" · Belum ada laporan harian.";
      return;
    }
    renderReport(data,days);
    if(data.pending && !("sources" in data)){
      byId("origins").textContent="Memuat sumber…";
      data.pending.then(rows=>{if(id===requestId)renderSources(rows)});
    }
    byId("report").hidden = false;
  } catch(error){
    if(id!==requestId) return;
    byId("report-status").textContent = String(error);
    byId("stats-help").hidden = tiktok;
  } finally {
    if(id===requestId) {
      byId("reload-stats").disabled = false;
      byId("loading-plot").hidden = true;
      byId("traffic-page").setAttribute("aria-busy","false");
    }
  }
}
const platforms = [...byId("stat-tabs").children];
platforms.forEach((button,i)=>button.onclick=()=>{
  if(tiktok===Boolean(i)) return;
  tiktok=Boolean(i);
  selectedMetric=0;
  platforms.forEach((item,k)=>item.setAttribute("aria-pressed",String(i===k)));
  loadTraffic();
});
byId("studio-login").onclick = ()=>{clearStudioCache();return section==="overview"?loadTraffic(false,true):action("studio_full",{section})};
byId("pick-report").onclick = ()=>loadTraffic(true);
byId("stats-account").onclick = ()=>openAccount(0);
byId("period").onchange = byId("reload-stats").onclick = loadTraffic;

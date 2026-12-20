"use strict";
const sections = [...byId("studio-nav").children];
for(const btn of sections) btn.onclick=()=>{
  if(section===btn.dataset.section)return;
  section=btn.dataset.section;
  for(const b of sections)b.setAttribute("aria-pressed",String(b===btn));
  loadTraffic();
};

function renderSection(data){
  const root=byId("studio-detail");
  root.replaceChildren();
  root.hidden=false;
  byId("report-status").textContent="TikTok Studio · "+(data.period?data.period+" hari":"Periode sesuai Studio");
  if(data.section==="content"){
    const card=element(root,"article");
    const top=element(card,"header");
    element(top,"h2","Video ("+data.videos.length+")");
    const search=element(top,"input");
    search.type="search";
    search.placeholder="Cari judul video";
    search.setAttribute("aria-label",search.placeholder);
    const list=element(card,"div");
    function fill(){
      list.replaceChildren();
      for(const video of data.videos.filter(v=>v.title.toLowerCase().includes(search.value.trim().toLowerCase()))){
        const row=element(list,"section");
        const heading=element(row,"div");
        element(heading,"strong",video.title);
        if(video.id){
          const open=element(heading,"button","Lihat video ↗");
          open.className="link";
          open.onclick=()=>action("open_studio_video",{id:video.id});
        }
        if(video.stats.length){
          const grid=element(row,"dl");
          for(const [key,value] of video.stats){
            const cell=element(grid,"div");
            element(cell,"dt",key);
            element(cell,"dd",value);
          }
        }else element(row,"p",video.details.join(" · ")||"Rincian belum tersedia.");
      }
      if(!list.children.length)element(list,"p","Video tidak ditemukan.");
    }
    search.oninput=fill;fill();
    return;
  }
  if(data.metrics.length){
    const grid=element(root,"dl");
    for(const [label,value] of data.metrics){
      const cell=element(grid,"div");
      element(cell,"dt",label);
      element(cell,"dd",value);
    }
  }
  if(data.limited){
    element(root,"p","TikTok membuka demografi dan waktu aktif setelah 100 pengikut.");
    return;
  }
  const panels=element(root,"div");
  panels.className="audience";
  for(const [label,rows] of data.groups){
    const card=element(panels,"article");
    element(card,"h2",label);
    for(const [key,value] of rows){
      const line=element(card,"div");
      element(line,"span",key);
      element(line,"b",fmt(value)+"%");
      const bar=element(card,"progress");
      bar.max=100;bar.value=value;bar.setAttribute("aria-label",key);
    }
  }
  if(data.activity||data.chart){
    const card=element(root,"article");
    element(card,"h2","Waktu paling aktif");
    if(data.activity)element(card,"p",data.activity);
    if(data.chart){
      const img=element(card,"img");
      img.alt="Grafik waktu aktif dari TikTok Studio";
      img.src="data:image/png;base64,"+data.chart;
    }
  }
  if(!data.groups.length&&!data.activity&&!data.chart)element(root,"p","Demografi dan jam aktif belum terbaca.");
}
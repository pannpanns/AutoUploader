(() => {
  const section="__SECTION__";
  const names={content:/^(content|konten)$/i,viewers:/^(viewers|penonton|pemirsa)$/i,followers:/^(followers|pengikut)$/i};
  if(location.protocol!=="https:" || !["www.tiktok.com","tiktok.com"].includes(location.hostname)) return "outside";
  if(/login|verify|captcha|challenge/.test(location.pathname) || document.querySelector('[id*=captcha],iframe[src*=captcha]')) return "login";
  if(!location.pathname.startsWith("/tiktokstudio/analytics")) return "outside";
  const text=document.body?.innerText||"";
  if(/log in to tiktok|masuk ke tiktok/i.test(text)) return "login";
  const visible=e=>e.getClientRects().length && getComputedStyle(e).visibility!=="hidden";
  const all=s=>[...document.querySelectorAll(s)].filter(visible);
  const state=window.__lkSection||={};
  const tab=all('a,button,[role=tab],span,div').find(e=>names[section].test(e.innerText.trim()));
  if(!location.pathname.split("/").includes(section) && !tab?.closest('[aria-selected=true],[aria-current=page]')){
    if(tab&&!state.clicked){state.clicked=Date.now();tab.click();}
    if(!state.clicked || Date.now()-state.clicked<2000)return "wait";
    if(!({content:/top posts|post title|top content|postingan teratas/i,viewers:/total viewers|new viewers|total penonton/i,followers:/net followers|pengikut bersih|total followers/i})[section].test(text))return "wait";
  }
  const period=Number(text.match(/(?:last )?(7|28|30|60|90) (?:days|hari)\b/i)?.[1])||null;
  if(period && period!==__DAYS__ && !state.range){
    const range=all('button,[role=combobox],div,span').find(e=>/^(last )?(7|28|30|60|90) (days|hari)( terakhir)?$/i.test(e.innerText.trim()));
    if(range){state.range=true;range.click();return "wait";}
  }
  if(state.range&&!state.done){
    state.done=true;
    const choice=all('li,button,[role=option],div,span').find(e=>new RegExp("^(last )?__DAYS__ (days|hari)( terakhir)?$","i").test(e.innerText.trim()));
    if(choice)choice.click();else document.body.click();
    return "wait";
  }
  const lines=text.split(/\n+/).map(x=>x.trim()).filter(Boolean);
  const metrics=[];
  const keys=section==="followers"?[["Total pengikut","total followers|total pengikut"],["Pengikut bersih","net followers|pengikut bersih"],["Pengikut baru","new followers|pengikut baru"],["Berhenti mengikuti","lost followers|unfollows|berhenti mengikuti"]]:
    section==="viewers"?[["Total penonton","total viewers|total penonton|total pemirsa"],["Penonton baru","new viewers|penonton baru|pemirsa baru"],["Penonton kembali","returning viewers|penonton yang kembali"]]:[];
  for(const [title,key] of keys){
    const value=text.match(new RegExp("(?:^|\\n)(?:"+key+")\\s+([+−-]?[\\d.,]+(?:K|M|B|rb|jt)?)(?=\\s|$)","i"))?.[1];
    if(value)metrics.push([title,value]);
  }
  const groups=[];
  for(const [title,pattern] of [["Gender",/^(gender|jenis kelamin)$/i],["Usia",/^(age|usia|age range)$/i],["Lokasi",/^(locations?|countries|top territories|lokasi|negara|wilayah)$/i]]){
    const control=all('button,[role=tab],span,div').find(e=>pattern.test(e.innerText.trim()));
    if(!control||section==="content")continue;
    if(!state[title]){state[title]=true;control.click();state.pending=title;return "wait";}
    if(state.pending===title){
      let panel=control.parentElement;
      for(let i=0;i<6&&panel&&!panel.innerText.includes("%");i++)panel=panel.parentElement;
      const list=(panel?.innerText||"").split(/\n+/).map(s=>s.trim());
      const pairs=[];
      for(let j=0;j<list.length;j++){
        const m=list[j].match(/^(?:([^%]{1,48}?)\s+)?([\d.,]+)%$/);
        if(!m)continue;
        const label=m[1]?.trim()||list[j-1], pct=Number(m[2].replace(",","."));
        if(!label||pct>100||!Number.isFinite(pct)||/[()%]/.test(label))continue;
        if(title==="Gender"&&!/^(male|female|other|unknown|pria|wanita|perempuan|laki-laki|lainnya)$/i.test(label))continue;
        if(title==="Usia"&&!/^\d{2}\s*[-–+]/.test(label))continue;
        if(title==="Lokasi"&&!/^[\p{L} .'-]+$/u.test(label))continue;
        pairs.push([label,pct]);
      }
      state[title]=pairs.slice(0,10);state.pending=null;
    }
    if(state[title].length)groups.push([title,state[title]]);
  }
  const videos=[];
  if(section==="content"){
    const seen=new Set();
    const rows=all('tr,[role=row],[class*=video-item],[class*=post-item],a[href*="/video/"]');
    if(!rows.some(r=>r.querySelector("td,img")||r.href)){
      for(const img of all("main img,[class*=analytics] img,[class*=Analytics] img")){
        const rect=img.getBoundingClientRect();
        if(rect.width<36||rect.height<36||rect.width>260)continue;
        let item=img.parentElement;
        for(let i=0;item&&i<6;i++,item=item.parentElement){
          if(item.querySelectorAll("img").length>1)break;
          if(item.innerText.trim().length>4 && /\d/.test(item.innerText) && item.innerText.split("\n").length>=2){
            rows.push(item);break;
          }
        }
      }
    }
    for(const row of rows){
      const box=row.closest('tr,[role=row]')||row;
      const parts=box.innerText.split(/[\n\t]+/).map(x=>x.trim()).filter(Boolean);
      const link=box.querySelector('a[href*="/video/"]')||row;
      const id=link.href?.match(/\/video\/(\d{10,25})/)?.[1];
      if(!parts.length||(!id&&!box.querySelector("img")&&!box.querySelector("td")))continue;
      const title=parts.find(x=>!/^#?\d+([.,]\d+)*[KMB]?$/.test(x)&&x.length>2)||"Video";
      if(seen.has(id||title))continue;
      seen.add(id||title);
      const cells=[...box.querySelectorAll("td,[role=cell]")];
      const headers=[...(box.closest("table,[role=table]")?.querySelectorAll("th,[role=columnheader]")||[])];
      const stats=[];
      cells.forEach((c,i)=>{
        const k=headers[i]?.innerText.trim(),v=c.innerText.trim();
        if(k&&v&&v.length<=40&&v!==title&&k.length<=45)stats.push([k,v]);
      });
      videos.push({title:title.slice(0,160),id,stats,details:parts.filter(x=>x!==title).slice(0,10).map(x=>x.slice(0,60))});
      if(videos.length>=50)break;
    }
  }
  const activity=lines.find(x=>/most (?:of your )?(?:viewers|followers) were active|paling aktif pada/i.test(x))?.slice(0,200);
  if(!metrics.length&&!groups.length&&!videos.length&&!activity&&!/most active times|waktu paling aktif/i.test(text))return "wait";
  let clip=null;
  const heading=all('h2,h3,div,span').find(e=>/^(most active times|waktu paling aktif|jam aktif)$/i.test(e.innerText.trim()));
  if(heading && section!=="content"){
    let parent=heading.parentElement;
    for(let i=0;parent&&i<5;i++,parent=parent.parentElement){
      const chart=[...parent.querySelectorAll("canvas,svg")].find(el=>{
        const r=el.getBoundingClientRect();
        return visible(el)&&r.width>320&&r.height>90&&r.height<560&&r.top>=heading.getBoundingClientRect().bottom;
      });
      if(chart){
        const r=chart.getBoundingClientRect();
        clip={x:r.left+scrollX,y:r.top+scrollY,width:r.width,height:r.height,scale:1};
        break;
      }
    }
  }
  return {section,period,metrics,groups,videos,activity,clip};
})()
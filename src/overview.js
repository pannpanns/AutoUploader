(() => {
  if (location.protocol!=="https:" || !["www.tiktok.com","tiktok.com"].includes(location.hostname)
      || !/^\/tiktokstudio\/analytics(?:\/|$)/.test(location.pathname)) return null;
  const text=document.body?.innerText || "";
  const lines=text.split(/\n+/).map(s=>s.trim()).filter(Boolean);
  const labels=["video views|post views|tayangan video|penayangan video","profile views|tayangan profil|kunjungan profil",
    "likes|suka","comments|komentar","shares|dibagikan|bagikan"];
  const metrics=labels.map(label=>{
    const match=text.match(new RegExp("(?:^|\\s)(?:"+label+")\\s+([\\d][\\d.,]*(?:[ \\t]?(?:K|M|B|rb|jt))?)(?=\\s|$)(?:\\s+([+−-]?[\\d.,]+(?:K|M|B|rb|jt)?\\s*\\([+−-]?[\\d.,]+%\\)))?","i"));
    return [match?.[1]?.slice(0,24)||null,match?.[2]?.slice(0,42)||null];
  });
  const period=Number(text.match(/(?:last\s+)?(7|28|30|60|90)\s+(?:days|hari)(?: terakhir)?\b/i)?.[1])||null;
  function section(title) {
    let index=lines.findIndex(line=>title.test(line));
    if(index<0) return [];
    const out=[];
    for(const line of lines.slice(index+1,index+22)){
      if(/^(search queries|kueri pencarian|kata pencarian|traffic source[s]?|sumber (trafik|lalu lintas)|view more|see more|lihat lainnya)$/i.test(line)) break;
      if(line==="ⓘ" || line==="i") continue;
      out.push(line);
    }
    return out;
  }
  const traffic=section(/^(traffic sources?|sumber (trafik|lalu lintas))$/i);
  const sources=[];
  for(let i=0;i<traffic.length && sources.length<7;i++){
    const both=traffic[i].match(/^(.+?)\s+([\d.,]+)%$/);
    const name=both?.[1]||traffic[i], value=both?.[2]||traffic[i+1]?.match(/^([\d.,]+)%$/)?.[1];
    if(!value || name.length>55 || name.includes("%")) continue;
    const pct=Number(value.replace(",","."));
    if(pct>=0 && pct<=100) sources.push([name,pct]);
    if(!both)i++;
  }
  const queries=section(/^(search queries|kueri pencarian|kata pencarian)$/i)
    .filter(s=>s.length<=100 && !/^[\d.,]+%$|not enough data|insufficient data|belum cukup|tidak ada data|no data/i.test(s)).slice(0,5);
  return {metrics,period,sources,queries};
})()
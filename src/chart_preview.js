(() => {
  if (location.protocol!=="https:" || !["www.tiktok.com","tiktok.com"].includes(location.hostname)
      || !/^\/tiktokstudio\/analytics(?:\/|$)/.test(location.pathname)) return null;
  const charts=[...document.querySelectorAll("canvas,svg")].filter(node=>{
    const r=node.getBoundingClientRect();
    return r.width>=400 && r.height>=100 && r.height<550 && r.top>80 && r.top<650
      && r.width/r.height>1.6 && getComputedStyle(node).visibility!=="hidden";
  });
  const chart=charts[0];
  if(!chart) return null;
  const r=chart.getBoundingClientRect();
  const mid=document.elementFromPoint(r.left+r.width/2,r.top+r.height/2);
  if(!mid || (!chart.contains(mid) && !chart.parentElement.contains(mid))) return null;
  return {x:r.left+scrollX,y:r.top+scrollY,width:r.width,height:r.height,scale:1};
})()
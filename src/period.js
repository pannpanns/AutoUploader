(() => {
  if(location.hostname!=="www.tiktok.com"||!location.pathname.startsWith("/tiktokstudio/analytics"))return null;
  const wanted=__DAYS__;
  const visible=e=>e.getClientRects().length&&getComputedStyle(e).visibility!=="hidden";
  const days=e=>Number((e.innerText||e.getAttribute("aria-label")||"").trim().match(/^(?:last\s+)?(7|28|60|365)\s+(days|hari)( terakhir)?$/i)?.[1]);
  const button=[...document.querySelectorAll("button,[role=button],[role=combobox]")].find(e=>visible(e)&&days(e));
  if(!button)return null;
  const state=window.__lkRange||={start:Date.now()};
  window.__lkPeriod=days(button);
  if(days(button)===wanted)return state.clicked&&Date.now()-state.clicked<900?"wait":null;
  if(Date.now()-state.start>3500)return null;
  if(!state.open){state.open=true;button.click();return "wait";}
  if(!state.clicked){
    const option=[...document.querySelectorAll("li,div,span,button,[role=option],p")].reverse().find(e=>visible(e)&&days(e)===wanted&&!button.contains(e));
    if(option){state.clicked=Date.now();option.click();}
  }
  return "wait";
})()
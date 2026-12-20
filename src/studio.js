(() => {
  const here = location;
  if (here.protocol !== "https:" || !["www.tiktok.com","tiktok.com"].includes(here.hostname)) return "outside";
  if (/login|captcha|verify|challenge/i.test(here.pathname)) return "login";
  const visible = el => el.getClientRects().length && getComputedStyle(el).visibility !== "hidden";
  const find = (scope,selector,pattern) => [...scope.querySelectorAll(selector)].find(el =>
    visible(el) && !el.disabled && pattern.test((el.innerText || el.getAttribute("aria-label") || el.title || "").trim()));
  if (find(document,'[id*="captcha"],iframe[src*="captcha"],[class*="captcha_verify"]',/.*/) ||
      find(document,"h1,h2,h3,[role=dialog]",/log in to tiktok|masuk ke tiktok|verify to continue|verifikasi untuk melanjutkan/i))
    return "login";
  if (!/^\/tiktokstudio\/analytics(?:\/|$)/.test(here.pathname)) return "outside";
  if (find(document,"button,[role=button]",/^(log in|masuk|login)$/i) && !find(document,"button",/download data|unduh data/i)) return "login";
  const state = window.__lintasReport ||= {phase:0,at:0};
  if (Date.now()-state.at<900) return "wait";
  const click = (el,phase) => {state.phase=phase;state.at=Date.now();el.click();return "clicked"};
  const controls = 'button,[role=button],a[download]';
  const range = find(document,controls+', [role=combobox], [class*=date-picker]',/^(last |terakhir )?(7|28|30|60|90) (days|hari)( terakhir)?$/i);
  const wanted = __DAYS__;
  if (!state.phase && range && !range.innerText.includes(String(wanted))) return click(range,1);
  if (state.phase===1) {
    const options = [...document.querySelectorAll('[role=option],li,[role=menuitem],button,div,span')].filter(el =>
      visible(el) && el.children.length<=1 && /^(last )?(7|28|30|60|90) (days|hari)( terakhir)?$/i.test(el.innerText?.trim()));
    const best = [wanted,90,60,30,28,7].map(n=>options.find(e=>e.innerText.includes(String(n)))).find(Boolean);
    if (best) return click(best,2);
    if (Date.now()-state.at<2500) return "wait";
    document.body.click();state.phase=2;
  }
  // Only visible overview labels. Never return page contents or account details.
  const text = document.body?.innerText || "";
  const read = label => text.match(new RegExp("(?:^|\\s)(?:"+label+")\\s+([0-9][0-9.,]*(?:\\s?(?:K|M|B|rb|jt))?)(?=\\s|$)","i"))?.[1];
  const summary = [read("video views|post views|tayangan video|penayangan video"),
    read("likes|suka"),read("comments|komentar")];
  if (summary.every(Boolean) && state.phase!==1) {
    const period = Number(text.match(/(?:last\s+)?(7|28|30|60|90)\s+(?:days|hari)(?: terakhir)?\b/i)?.[1]) || null;
    const key = JSON.stringify([summary,period]);
    if (state.key!==key) {state.key=key;state.since=Date.now();}
    if (Date.now()-state.since > (state.phase>=3?14000:5500)) return {summary,period};
  }
  const exportLabel = /^(download data|export data|export|download|unduh data|unduh|ekspor data|ekspor)$/i;
  const dialog = [...document.querySelectorAll('[role=dialog], [class*=modal], [class*=Modal]')].find(el =>
    visible(el) && /xlsx|csv|export overview|ekspor ringkasan/i.test(el.innerText));
  if (state.phase<3 && !dialog) {
    const button = find(document,controls+', [aria-label], [title],span,div',exportLabel);
    return button ? click(button,3) : "wait";
  }
  if (state.phase<4) {
    const buttons = [...(dialog||document).querySelectorAll(controls)].filter(el =>
      visible(el) && !el.disabled && exportLabel.test((el.innerText||el.title||"").trim()));
    if (buttons.length && (dialog || buttons.length>1)) return click(buttons.at(-1),4);
  }
  return "wait";
})()
"use strict";
let frameChoice = null;
const frameCanvas = byId("cover-image");
const coverAction = byId("capture");
const retryCover = byId("retry-cover");

function clearCover(){
  frameChoice = null;
  frameCanvas.hidden = true;
  frameCanvas.width = 1;
  byId("cover-note").textContent = "";
  retryCover.hidden = byId("remove-cover").hidden = true;
}

function updateCover(){
  if(!model) return;
  const ready = model.states.every(state=>state==="Ready");
  const regular = byId("youtube-format").value==="automatic" && !shortsEligible(shortsMetadata());
  const active = model.file && byId("yt-selected").checked && regular;
  if(frameChoice && (frameChoice.revision!==model.fileRevision || (ready && !active))) clearCover();
  byId("cover").hidden = !(active && (ready || frameChoice));
  coverAction.hidden = !ready;
  coverAction.disabled = preview.readyState<2 || preview.seeking || !!preview.error;
  byId("remove-cover").hidden = !ready || !frameChoice;
  byId("cover-help").hidden = !model.file || !byId("yt-selected").checked || regular;
  if(frameChoice && frameChoice.phase==="waiting" && model.states[0]?.Video) applyCover();
}

coverAction.onclick = ()=>{
  if(!model || preview.readyState<2 || preview.seeking) return;
  preview.pause();
  const scale = Math.min(1,1920/Math.max(preview.videoWidth,preview.videoHeight));
  const temp = document.createElement("canvas");
  temp.width = Math.round(preview.videoWidth*scale);
  temp.height = Math.round(preview.videoHeight*scale);
  try {
    temp.getContext("2d").drawImage(preview,0,0,temp.width,temp.height);
    const jpeg = temp.toDataURL("image/jpeg",0.88).split(",")[1];
    if(!jpeg || jpeg.length>2666664) throw Error();
    frameCanvas.width=temp.width;
    frameCanvas.height=temp.height;
    frameCanvas.getContext("2d").drawImage(temp,0,0);
    frameCanvas.hidden=false;
    frameChoice={revision:model.fileRevision,jpeg,phase:"waiting"};
    byId("cover-note").textContent="Thumbnail YouTube · "+preview.currentTime.toFixed(1)+" dtk";
    updateCover();
  } catch {
    notify("Frame tidak bisa diambil. Coba bagian video lain.");
  }
};
async function applyCover(){
  const choice=frameChoice;
  if(!choice || choice.phase==="sending" || !model.states[0]?.Video) return;
  choice.phase="sending";
  retryCover.hidden=true;
  byId("cover-note").textContent="Memasang thumbnail…";
  try {
    await invoke("apply_thumbnail",{revision:choice.revision,jpeg:choice.jpeg});
    if(frameChoice!==choice) return;
    choice.phase="done";
    choice.jpeg="";
    byId("cover-note").textContent="Thumbnail terpasang";
  } catch(error) {
    if(frameChoice!==choice) return;
    choice.phase="failed";
    byId("cover-note").textContent=String(error);
    retryCover.hidden=false;
  }
}
byId("remove-cover").onclick=clearCover;
retryCover.onclick=applyCover;
for(const evt of ["loadeddata","seeking","seeked","error"]) preview.addEventListener(evt,updateCover);
for(const id of ["youtube-format","yt-selected"]) byId(id).addEventListener("change",updateCover);
updateCover();
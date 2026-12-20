const themeButton=document.getElementById("theme");
function setTheme(dark){
 document.documentElement.classList.toggle("dark",dark);
 themeButton.textContent=dark?"☀ Mode terang":"☾ Mode gelap";
 themeButton.setAttribute("aria-pressed",String(dark));
}
setTheme((localStorage.getItem("theme")|| (matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light"))==="dark");
themeButton.onclick=()=>{
 const dark=!document.documentElement.classList.contains("dark");
 localStorage.setItem("theme",dark?"dark":"light");
 setTheme(dark);
};
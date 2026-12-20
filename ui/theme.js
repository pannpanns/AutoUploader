const themeSelect=document.getElementById("theme");
const windowsDark=matchMedia("(prefers-color-scheme: dark)");
themeSelect.value=localStorage.getItem("theme")||"system";
function applyTheme(){
  document.documentElement.classList.toggle("dark",themeSelect.value==="dark"||(themeSelect.value==="system"&&windowsDark.matches));
}
themeSelect.onchange=()=>{localStorage.setItem("theme",themeSelect.value);applyTheme()};
windowsDark.addEventListener("change",applyTheme);
applyTheme();
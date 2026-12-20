"use strict";

const byId = (id) => document.getElementById(id);
const invoke = window.__TAURI__?.core.invoke;
let model;
let account = 0;
let fileKey = "";
let previewKey = "";
let initial = true;
let running = false;

function navigate(page) {
  for (const name of ["upload", "traffic", "accounts", "updates"]) {
    byId(name + "-page").hidden = page !== name;
  }
  for (const button of document.querySelectorAll("[data-page]")) {
    if (button.dataset.page === page)
      button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }
  if (page !== "upload" && byId("preview-video").hasAttribute("src"))
    byId("preview-video").pause();
  window.scrollTo(0, 0);
  if (page === "traffic") loadTraffic();
}

function chooseAccount(index) {
  account = index;
  byId("google-account").hidden = account !== 0;
  byId("tiktok-account").hidden = account !== 1;
  for (const button of document.querySelectorAll("[data-account]")) {
    button.setAttribute(
      "aria-pressed",
      String(Number(button.dataset.account) === account),
    );
  }
}

let noticeTimer;
function notify(message) {
  clearTimeout(noticeTimer);
  byId("notice").textContent = String(message);
  byId("notice").hidden = false;
  noticeTimer = setTimeout(() => {
    byId("notice").hidden = true;
  }, 8500);
}

async function action(command, args = {}) {
  if (!invoke) return false;
  try {
    await invoke(command, args);
    await refresh();
    return true;
  } catch (error) {
    notify(error);
    return false;
  }
}

function statusParts(state) {
  return typeof state === "string" ? [state, null] : Object.entries(state)[0];
}

function paragraph(parent, text, strong = false) {
  const element = document.createElement(strong ? "strong" : "span");
  element.textContent = text;
  parent.append(element);
}

function resultButton(
  parent,
  text,
  callback,
  primary = false,
  disabled = false,
) {
  const button = document.createElement("button");
  button.className = "button " + (primary ? "primary" : "secondary");
  button.textContent = text;
  button.disabled = disabled;
  button.addEventListener("click", callback);
  parent.append(button);
}

function renderPlatform(index) {
  const prefix = index === 0 ? "yt" : "tt";
  const [state, value] = statusParts(model.states[index]);
  const target = byId(prefix + "-result");
  const status = byId(prefix + "-status");
  const choice = byId(prefix + "-selected");
  const selectionOpen = model.states.every((state) => state === "Ready");
  const selected = selectionOpen ? choice.checked : state !== "Skipped";
  choice.checked = selected;
  choice.disabled = !selectionOpen;
  byId(prefix + "-card").toggleAttribute("data-selected", selected);
  const resultKey = JSON.stringify([
    state,
    value,
    selected,
    model.checking,
    model.connected[index],
    index === 1 && usingTikTokApi(),
  ]);
  if (index === 1) {
    byId("tt-idle").hidden = state !== "Ready" || !selected;
    byId("tiktok-hint").textContent = usingTikTokApi()
      ? "Pilih sampul saat menyelesaikan draf di TikTok."
      : "Pilih video dan sampul di TikTok Studio.";
  }
  if (index === 0) {
    byId("metadata").hidden = state !== "Ready" || !selected || !model.file;
  }
  target.hidden = state === "Ready" || state === "Skipped";
  if (state === "Sending" && target.dataset.state === "Sending") {
    updateProgress(target, value);
    return;
  }
  if (target.dataset.key === resultKey) return;
  target.dataset.key = resultKey;
  target.dataset.state = state;
  target.replaceChildren();
  if (
    state !== "Ready" &&
    !window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
  ) {
    target.animate?.(
      [
        { opacity: 0.6, transform: "translateY(3px)" },
        { opacity: 1, transform: "translateY(0)" },
      ],
      { duration: 145, easing: "ease-out" },
    );
  }
  const words = {
    Ready: !selected
      ? ["Tidak dipilih", ""]
      : index === 1 && !usingTikTokApi()
        ? ["Browser", ""]
        : model.connected[index]
          ? ["Terhubung", "ok"]
          : ["Belum terhubung", ""],
    Skipped: ["Tidak dipilih", ""],
    Sending: ["Mengunggah", "active"],
    Processing: ["Diproses", "active"],
    Failed: ["Gagal", "error"],
    Unknown: ["Perlu diperiksa", ""],
    Draft: ["Draf terkirim", "active"],
    Studio: ["Selesaikan di Studio", "active"],
    Posted: ["Sudah diposting", "ok"],
    Video: [
      value?.[2] && value?.[1] === "public" ? "Terbit" : "Video diterima",
      "ok",
    ],
  };
  [status.textContent, status.dataset.tone] = words[state];
  switch (state) {
    case "Sending": {
      const label = document.createElement("strong");
      label.className = "transfer-label";
      const progress = document.createElement("div");
      progress.className = "meter";
      progress.setAttribute("role", "progressbar");
      progress.setAttribute(
        "aria-label",
        index ? "Progres TikTok" : "Progres YouTube",
      );
      progress.setAttribute("aria-valuemin", "0");
      progress.setAttribute("aria-valuemax", "100");
      progress.append(document.createElement("span"));
      target.append(label, progress);
      updateProgress(target, value);
      break;
    }
    case "Processing":
      paragraph(target, "Transfer selesai. Platform sedang memproses video.");
      break;
    case "Failed":
      paragraph(target, value);
      const actions = document.createElement("div");
      actions.className = "result-actions";
      resultButton(
        actions,
        "Coba lagi",
        () =>
          model.connected[index]
            ? action("send_video", { retry: index })
            : openAccount(index),
        true,
      );
      if (index === 1) {
        resultButton(actions, "Pakai TikTok Studio", async () => {
          if (await action("switch_tiktok_to_studio")) {
            byId("tiktok-mode").value = "studio";
            renderAction();
          }
        });
      }
      target.append(actions);
      break;
    case "Unknown":
      paragraph(target, value);
      if (index === 1 && value.startsWith("TikTok masih memproses.")) {
        resultButton(
          target,
          model.checking ? "Memeriksa…" : "Periksa status",
          checkTikTok,
          false,
          model.checking,
        );
      }
      break;
    case "Studio": {
      paragraph(
        target,
        value
          ? "Klik Pilih video di TikTok Studio, lalu tempel lokasi file (Ctrl+V)."
          : "Pilih video di TikTok Studio. Salin lokasinya jika perlu.",
      );
      const actions = document.createElement("div");
      actions.className = "result-actions";
      resultButton(actions, "Buka TikTok Studio ↗", () =>
        action("reopen_studio"),
      );
      resultButton(actions, "Salin lokasi", async () => {
        if (await action("copy_studio_video")) {
          const label = document.createElement("span");
          label.setAttribute("role", "status");
          label.textContent = "Tersalin";
          actions.querySelector("[role=status]")?.remove();
          actions.append(label);
        }
      });
      target.append(actions);
      break;
    }
    case "Draft":
      paragraph(target, "Selesaikan posting di TikTok", true);
      paragraph(target, "Buka notifikasi draf di kotak masuk TikTok.");
      resultButton(
        target,
        model.checking ? "Memeriksa…" : "Periksa status",
        checkTikTok,
        false,
        model.checking,
      );
      break;
    case "Posted":
      paragraph(target, "TikTok telah mengonfirmasi publikasi.");
      break;
    case "Video":
      paragraph(
        target,
        "Visibilitas · " +
          { public: "Publik", private: "Pribadi", unlisted: "Tidak publik" }[
            value[1]
          ],
      );
      resultButton(target, "Buka di YouTube ↗", () => action("open_youtube"));
  }
}

function updateProgress(target, value) {
  const meter = target.querySelector(".meter");
  meter.setAttribute("aria-valuenow", String(value));
  meter.firstElementChild.style.width = value + "%";
  target.querySelector(".transfer-label").textContent = value + "%";
}

function openAccount(index) {
  chooseAccount(index);
  navigate("accounts");
}

function checkTikTok() {
  if (!model.connected[1]) openAccount(1);
  else action("check_tiktok");
}

function previewUnavailable(message = "Preview tidak tersedia.") {
  byId("preview-frame").setAttribute("aria-busy", "false");
  byId("preview-video").hidden = true;
  byId("preview-message").textContent = message;
  byId("preview-fallback").hidden = false;
}

async function renderPreview(file, revision) {
  const key = file ? String(revision) : "";
  if (previewKey === key) return;
  previewKey = key;
  const frame = byId("preview-frame");
  const player = byId("preview-video");
  frame.hidden = !file;
  byId("file-symbol").hidden = Boolean(file);
  byId("preview-fallback").hidden = true;
  if (player.hasAttribute("src")) {
    player.pause();
    player.removeAttribute("src");
    player.load();
  }
  player.hidden = false;
  if (!file) {
    frame.setAttribute("aria-busy", "false");
    return;
  }
  frame.setAttribute("aria-busy", "true");
  try {
    const source = await invoke("preview_source", { revision });
    if (previewKey !== key) return;
    player.src = window.__TAURI__.core.convertFileSrc(source);
  } catch (error) {
    if (previewKey === key) previewUnavailable(String(error));
  }
}

function render() {
  const file = model.file;
  const incomingFile = file
    ? JSON.stringify([model.fileRevision, file.name, file.bytes, file.title])
    : "";
  if (incomingFile !== fileKey) {
    fileKey = incomingFile;
    byId("title").value = file?.title || "";
    byId("description").value = file?.description || "";
    byId("privacy").value = file?.privacy || "private";
    byId("kids").value = "";
  }
  const ready = model.states.every((state) => state === "Ready");
  if (initial) {
    byId("tiktok-mode").value = model.tiktokApi ? "api" : "studio";
    byId("yt-selected").checked = model.destinations?.[0] ?? true;
    byId("tt-selected").checked = model.destinations?.[1] ?? true;
  }
  byId("upload-heading").textContent = ready
    ? "Unggah video"
    : "Hasil pengiriman";
  byId("file-zone").toggleAttribute("data-filled", Boolean(file));
  void renderPreview(file, model.fileRevision);
  byId("file-name").textContent = file?.name || "Seret video ke sini";
  byId("file-meta").textContent = file
    ? file.bytes == null
      ? "File tidak ditemukan"
      : (file.bytes / 1_000_000).toLocaleString("id", {
          maximumFractionDigits: 1,
        }) + " MB"
    : "MP4, MOV, atau WebM";
  byId("choose").hidden = !ready;
  byId("choose").textContent = file ? "Ganti video" : "Pilih video";
  renderPlatform(0);
  renderPlatform(1);
  renderAction();
  byId("google-auth").textContent =
    model.authNotes[0] ||
    (model.connected[0] ? "Terhubung" : "Belum terhubung");
  byId("tiktok-auth").textContent =
    model.authNotes[1] ||
    (model.connected[1] ? "Terhubung" : "Belum terhubung");
  byId("google-connect").disabled = model.connecting[0];
  byId("google-connect").textContent = model.googleSaved
    ? "Hubungkan ulang YouTube"
    : "Hubungkan akun YouTube";
  byId("google-replace").hidden = !model.googleConfigured;
  byId("google-replace").disabled = model.connecting[0];
  byId("tt-connect").disabled = model.connecting[1];
  if (initial) {
    byId("tt-key").value = model.tiktokKey;
    byId("tt-broker").value = model.tiktokBroker;
    initial = false;
  }
  byId("version").textContent = model.version;
  if (typeof updateCover === "function") updateCover();
  byId("update-note").textContent = model.updateNote;
  byId("update-check").disabled = model.updating || model.updateReady;
  byId("update-install").hidden = !model.updateReady;
  byId("update-indicator").hidden = !model.updateReady;
  byId("update-install").disabled =
    model.busy || model.connecting.some(Boolean);
}

function usingTikTokApi() {
  return byId("tiktok-mode").value === "api";
}

function shortsMetadata() {
  const video = byId("preview-video");
  if (!video.hasAttribute("src") || video.readyState < 1 || video.error)
    return null;
  const { videoWidth: width, videoHeight: height, duration: seconds } = video;
  return width > 0 && height > 0 && Number.isFinite(seconds) && seconds > 0
    ? { width, height, seconds }
    : null;
}

function shortsEligible(info) {
  return Boolean(info && info.height >= info.width && info.seconds <= 180);
}

function selectedDestinations() {
  return [byId("yt-selected").checked, byId("tt-selected").checked];
}

function disconnectedDestination([youtube, tiktok]) {
  if (youtube && !model.connected[0]) return 0;
  if (tiktok && usingTikTokApi() && !model.connected[1]) return 1;
  return -1;
}

function renderAction() {
  if (!model) return;
  const ready = model.states.every((state) => state === "Ready");
  const choices = selectedDestinations();
  const [youtube, tiktok] = choices;
  const missing = disconnectedDestination(choices);
  byId("connection-count").textContent =
    model.connecting[0] && !model.connected[0]
      ? "Memperbarui akses Google"
      : model.connected[0]
        ? "YouTube terhubung"
        : "YouTube belum terhubung";
  byId("connection-dot").classList.toggle("ready", model.connected[0]);

  const file = model.file;
  const send = byId("send");
  const shorts = byId("youtube-format").value === "shorts";
  const info = shortsMetadata();
  byId("shorts-hint").textContent = !shorts
    ? "YouTube menentukan kategori dari format video."
    : !info
      ? "Shorts perlu video vertikal atau persegi, maksimal 3 menit."
      : shortsEligible(info)
        ? "Memenuhi format Shorts."
        : "Video ini tidak memenuhi format Shorts.";

  if (!ready) {
    byId("action-tip").textContent = model.busy
      ? "Pengiriman sedang berjalan."
      : "";
    send.textContent = "Unggah video lain";
    send.disabled = model.busy;
    return;
  }
  if (file && missing >= 0) {
    byId("action-tip").textContent = "";
    send.textContent = model.connecting[missing]
      ? "Memeriksa akses…"
      : "Hubungkan " + (missing === 0 ? "YouTube" : "API TikTok");
    send.disabled = model.connecting[missing];
    return;
  }
  byId("action-tip").textContent =
    file && !youtube && !tiktok
      ? "Pilih platform tujuan."
      : file && youtube && !byId("kids").value
        ? "Pilih audiens YouTube."
        : "";
  if (youtube && tiktok) {
    send.textContent = usingTikTokApi()
      ? "Kirim ke 2 platform →"
      : "Unggah & buka TikTok ↗";
  } else if (tiktok) {
    send.textContent = usingTikTokApi()
      ? "Kirim draf TikTok →"
      : "Buka TikTok Studio ↗";
  } else {
    send.textContent = youtube ? "Unggah ke YouTube →" : "Unggah";
  }
  const youtubeReady =
    !youtube ||
    (byId("kids").value &&
      byId("title").value.trim() &&
      (!shorts || shortsEligible(info)));
  send.disabled =
    !file?.bytes || (!youtube && !tiktok) || missing >= 0 || !youtubeReady;
}

async function refresh() {
  if (!invoke || running) return;
  running = true;
  try {
    model = await invoke("snapshot");
    if(typeof connectionReady==="function")connectionReady();
    render();
  } catch (error) {
    notify(error);
  } finally {
    running = false;
  }
}

for (const button of document.querySelectorAll("[data-page]"))
  button.addEventListener("click", () => navigate(button.dataset.page));
for (const button of document.querySelectorAll("[data-account]"))
  button.addEventListener("click", () =>
    chooseAccount(Number(button.dataset.account)),
  );
for (const button of document.querySelectorAll("[data-resource]"))
  button.addEventListener("click", () =>
    action("open_resource", { name: button.dataset.resource }),
  );
const preview = byId("preview-video");
preview.addEventListener("loadedmetadata", () => {
  byId("preview-frame").setAttribute("aria-busy", "false");
  renderAction();
});
preview.addEventListener("error", () => {
  if (preview.hasAttribute("src"))
    previewUnavailable("Format video ini tidak bisa diputar di preview.");
  renderAction();
});
byId("preview-open").addEventListener("click", () => action("open_source"));
byId("choose").addEventListener("click", () => action("choose_video"));
byId("metadata").addEventListener("submit", (event) => event.preventDefault());
byId("metadata").addEventListener("input", renderAction);
for (const selector of ["yt-selected", "tt-selected"]) {
  byId(selector).addEventListener("change", () => {
    if (!model) return;
    renderPlatform(0);
    renderPlatform(1);
    renderAction();
  });
}
byId("tiktok-mode").addEventListener("change", () => {
  if (!model) return;
  renderPlatform(1);
  renderAction();
});
byId("send").addEventListener("click", () => {
  if (!model) return;
  if (!model.states.every((state) => state === "Ready"))
    return action("reset_work");
  const destinations = selectedDestinations();
  const missing = disconnectedDestination(destinations);
  if (missing >= 0) return openAccount(missing);
  return action("send_video", {
    details: {
      title: byId("title").value,
      description: byId("description").value,
      privacy: byId("privacy").value,
      kids: byId("kids").value === "yes",
      tiktokApi: usingTikTokApi(),
      requireShorts: byId("youtube-format").value === "shorts",
      destinations,
      shorts: shortsMetadata(),
    },
  });
});
byId("google-connect").addEventListener("click", () =>
  action("connect_google", { replace: false }),
);
byId("google-replace").addEventListener("click", () =>
  action("connect_google", { replace: true }),
);
byId("tt-connect").addEventListener("click", () =>
  action("connect_tiktok", {
    key: byId("tt-key").value,
    broker: byId("tt-broker").value,
    pairing: byId("tt-pairing").value,
  }),
);
byId("update-check").addEventListener("click", () => action("check_update"));
byId("update-install").addEventListener("click", () =>
  action("install_update"),
);

if (invoke) {
  window.__TAURI__.event
    .listen("file-error", (event) => notify(event.payload))
    .catch(() => {});
  refresh();
  window.setInterval(refresh, 700);
}

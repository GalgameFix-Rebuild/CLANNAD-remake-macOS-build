const byId = id => document.getElementById(id);
const audio = byId("audio");
const player = document.querySelector(".player");
const list = document.querySelector(".tracks");
const toggle = byId("toggle");
const seek = byId("seek");
const volume = byId("volume");
const sleeveArt = document.querySelector(".sleeve-art");
let requestedCover = sleeveArt.firstElementChild;
const title = byId("current-title");
const outgoing = document.querySelector(".track-title.outgoing");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const heardKey = "clannad.music-room.heard.v1";
let tracks = [];
let rows = [];
let current = 0;
let onlyHeard = false;
let wantsPlay = false;
let request;
let sourceUrl = "";
let heard = new Set();
try {
  const saved = JSON.parse(localStorage.getItem(heardKey));
  if (Array.isArray(saved)) heard = new Set(saved);
} catch { /* Listening still works with browser storage disabled. */ }

function time(seconds) {
  const total = Math.max(0, Math.floor(seconds || 0));
  return Math.floor(total / 60) + ":" + String(total % 60).padStart(2, "0");
}

function icon(button, name, label) {
  button.querySelector("use").setAttribute("href", "#icon-" + name);
  button.setAttribute("aria-label", label);
  button.title = label;
}

function showState(message, playing = false) {
  player.classList.toggle("playing", playing);
  byId("status").textContent = message;
  icon(toggle, wantsPlay ? "pause" : "play", wantsPlay ? "暂停" : "播放");
  rows[current]?.classList.toggle("sounding", playing);
}

function trackLength() {
  return sourceUrl && Number.isFinite(audio.duration) ? audio.duration : tracks[current].duration;
}

function updateTime() {
  const length = trackLength();
  const position = sourceUrl ? audio.currentTime : 0;
  seek.max = length;
  seek.value = position;
  seek.setAttribute("aria-valuetext", time(position) + "，全长 " + time(length));
  seek.style.setProperty("--fill", (position / length * 100) + "%");
  byId("elapsed").textContent = time(position);
  byId("duration").textContent = time(length);
}

function filterList() {
  const count = tracks.filter(t => heard.has(t.src)).length;
  rows.forEach((row, i) => {
    row.parentElement.hidden = onlyHeard && !heard.has(tracks[i].src);
  });
  byId("all").setAttribute("aria-pressed", !onlyHeard);
  byId("heard").setAttribute("aria-pressed", onlyHeard);
  byId("heard-count").textContent = count;
  byId("count").textContent = (onlyHeard ? count : tracks.length) + " 首";
  byId("empty").hidden = !onlyHeard || count > 0;
}

function reveal(row) {
  if (row.parentElement.hidden) return;
  const bounds = row.getBoundingClientRect();
  const viewport = list.getBoundingClientRect();
  if (bounds.top < viewport.top) list.scrollTop += bounds.top - viewport.top;
  if (bounds.bottom > viewport.bottom) list.scrollTop += bounds.bottom - viewport.bottom;
}

async function play() {
  const expected = sourceUrl;
  wantsPlay = true;
  if (!expected) {
    if (!request) return selectTrack(current, true);
    showState("正在载入");
    return;
  }
  try {
    await audio.play();
  } catch (error) {
    if (expected !== sourceUrl || error.name === "AbortError") return;
    wantsPlay = false;
    showState(error.name === "NotAllowedError" ? "点击播放" : "播放失败，点击重试");
  }
}

async function showCover(src) {
  if (requestedCover.getAttribute("src") === src) return;
  if (!requestedCover.isConnected) requestedCover.removeAttribute("src");
  const next = new Image();
  next.alt = "";
  next.src = src;
  requestedCover = next;
  try {
    await next.decode();
  } catch {
    if (requestedCover === next) requestedCover = sleeveArt.lastElementChild;
    return;
  }
  if (requestedCover !== next) return;
  sleeveArt.append(next);
  if (!reducedMotion.matches) {
    await next.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 700, easing: "ease-in-out" }).finished;
  }
  while (next.previousElementSibling) next.previousElementSibling.remove();
}

function showTrackTitle(nextTitle, changed) {
  if (changed && !reducedMotion.matches) {
    const style = getComputedStyle(title);
    const visibleFrame = { opacity: style.opacity, transform: style.transform };
    outgoing.textContent = title.textContent;
    outgoing.classList.toggle("long", title.classList.contains("long"));
    for (const element of [outgoing, title]) {
      element.getAnimations().forEach(animation => animation.cancel());
    }
    outgoing.animate([visibleFrame, { opacity: 0, transform: "translateY(-.24em)" }],
      { duration: 140, easing: "ease-out" });
    title.animate([{ opacity: 0, transform: "translateY(.24em)" }, { opacity: 1, transform: "none" }],
      { duration: 210, easing: "ease-out" });
  }
  title.textContent = nextTitle;
  title.classList.toggle("long", [...nextTitle].length > 12);
}

async function selectTrack(index, start) {
  request?.abort();
  const pending = new AbortController();
  request = pending;
  audio.pause();
  if (sourceUrl) {
    audio.removeAttribute("src");
    audio.load();
    URL.revokeObjectURL(sourceUrl);
    sourceUrl = "";
  }
  rows[current]?.removeAttribute("aria-current");
  rows[current]?.classList.remove("sounding");
  const changed = current !== index;
  current = index;
  wantsPlay = start;
  const track = tracks[current];
  showTrackTitle(track.title, changed);
  showCover(track.cover);
  byId("track-number").textContent = "Track " + String(index + 1).padStart(2, "0") + " / " + tracks.length;
  rows[current].setAttribute("aria-current", "true");
  reveal(rows[current]);
  seek.disabled = true;
  updateTime();
  showState(start ? "正在载入" : "待播放");
  try {
    // A local blob is seekable even on the preview server, which serves whole files.
    const response = await fetch(track.src, { signal: pending.signal });
    if (!response.ok) throw new Error("audio unavailable");
    const blob = await response.blob();
    if (request !== pending) return;
    sourceUrl = URL.createObjectURL(blob);
    audio.src = sourceUrl;
    if (wantsPlay) await play();
  } catch {
    if (request !== pending || pending.signal.aborted) return;
    wantsPlay = false;
    showState("音频载入失败，点击重试");
  } finally {
    if (request === pending) request = null;
  }
}

function togglePlayback() {
  if (!tracks.length) return;
  if (wantsPlay) {
    wantsPlay = false;
    audio.pause();
    showState("已暂停");
  } else {
    play();
  }
}

function step(direction) {
  const available = tracks.map((_, index) => index).filter(index => !rows[index].parentElement.hidden);
  if (!available.length) return;
  const position = available.indexOf(current);
  const next = position < 0 ? (direction > 0 ? 0 : available.length - 1)
    : (position + direction + available.length) % available.length;
  selectTrack(available[next], true);
}

function setFilter(heardOnly) {
  onlyHeard = heardOnly;
  filterList();
  list.scrollTop = 0;
}

function drawVolume() {
  const value = audio.muted ? 0 : Math.round(audio.volume * 100);
  volume.value = value;
  volume.style.setProperty("--fill", value + "%");
  volume.setAttribute("aria-valuetext", value + "%");
  icon(byId("mute-button"), value ? "volume" : "mute", value ? "静音" : "恢复声音");
}

function createTrackRow(track, index) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  button.type = "button";
  button.className = "track-row";
  const number = document.createElement("span");
  number.className = "index";
  number.textContent = String(index + 1).padStart(2, "0");
  const name = document.createElement("span");
  name.className = "row-title";
  name.textContent = track.title;
  const duration = document.createElement("span");
  duration.className = "row-time";
  duration.textContent = time(track.duration);
  button.append(number, name, duration);
  button.addEventListener("click", () => index === current ? togglePlayback() : selectTrack(index, true));
  item.append(button);
  list.append(item);
  return button;
}

audio.addEventListener("loadedmetadata", () => {
  if (!sourceUrl || audio.currentSrc !== sourceUrl) return;
  updateTime();
  seek.disabled = false;
});
audio.addEventListener("timeupdate", () => { if (sourceUrl) updateTime(); });
audio.addEventListener("playing", () => {
  if (!sourceUrl || !wantsPlay || audio.paused) return;
  showState("播放中", true);
  const key = tracks[current].src;
  if (heard.has(key)) return;
  heard.add(key);
  try { localStorage.setItem(heardKey, JSON.stringify([...heard])); } catch { /* Optional. */ }
  filterList();
});
audio.addEventListener("ended", () => { if (audio.ended) step(1); });
audio.addEventListener("error", () => {
  if (!sourceUrl || !audio.error) return;
  wantsPlay = false;
  URL.revokeObjectURL(sourceUrl);
  sourceUrl = "";
  seek.disabled = true;
  showState("音频无法播放，点击重试");
});
seek.addEventListener("input", () => {
  if (!seek.disabled) {
    audio.currentTime = Number(seek.value);
    updateTime();
  }
});
volume.addEventListener("input", () => {
  audio.muted = false;
  audio.volume = Number(volume.value) / 100;
  drawVolume();
});
byId("mute-button").addEventListener("click", () => {
  if (audio.volume === 0) { audio.volume = .65; audio.muted = false; }
  else audio.muted = !audio.muted;
  drawVolume();
});
byId("previous").addEventListener("click", () => step(-1));
byId("next").addEventListener("click", () => step(1));
toggle.addEventListener("click", togglePlayback);
byId("all").addEventListener("click", () => setFilter(false));
byId("heard").addEventListener("click", () => setFilter(true));
document.addEventListener("keydown", event => {
  if (event.key === "Escape") document.querySelector(".back").click();
});
audio.volume = Number(volume.value) / 100;
drawVolume();
try {
  const response = await fetch("tracks.json");
  if (!response.ok) throw new Error("missing catalog");
  tracks = await response.json();
  rows = tracks.map(createTrackRow);
  filterList();
  toggle.disabled = false;
  selectTrack(0, false);
} catch {
  byId("status").textContent = "曲目载入失败，请刷新";
}

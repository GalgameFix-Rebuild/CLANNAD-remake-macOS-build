import { scenes } from "./scenes.js";

const $ = id => document.getElementById(id);
const rail = $("rail");
const previewFrames = $("preview-frames");
const rotation = $("rotation");
const albumBackdrop = $("album-backdrop");
const viewerBackdrop = $("viewer-backdrop");
const frames = $("frames");
const viewer = $("viewer");
const screen = $("screen");
const chrome = [...viewer.querySelectorAll(".viewer-head, .viewer-foot, .step")];
const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)");
const pad = n => String(n).padStart(2, "0");
const thumb = (scene, index) => `prints/${scene.id}-${index + 1}.webp`;
const previewPictures = new Map();
const originals = new Map(); // Keep decoded differences only for the open scene.
const pending = new WeakMap();
const rotationDelay = 4000;

let selected = -1;
let previewFrame = 0;
let playing = !reduceMotion.matches;
let previewReady = false;
let rotationTimer;
let frame = 0;
let lastFrame = null;
let comparing = null;
let hintTimer;

function makeImage(src, alt = "") {
  const img = new Image();
  img.alt = alt;
  img.draggable = false;
  img.src = src;
  return img;
}

function decoded(cache, src, alt, fallback) {
  if (!cache.has(src)) {
    const img = makeImage(src, alt);
    cache.set(src, img.decode().catch(async () => {
      img.src = fallback;
      await img.decode();
    }).then(() => img));
  }
  return cache.get(src);
}

function dissolve(container, image, duration) {
  const old = container.lastElementChild;
  container.getAnimations({subtree: true}).forEach(animation => animation.cancel());
  if (!old || old === image || !duration || reduceMotion.matches) {
    container.replaceChildren(image);
    return;
  }
  container.replaceChildren(old, image);
  const fade = image.animate([{opacity: 0}, {opacity: 1}], {duration, easing: "ease-out"});
  fade.onfinish = () => {
    if (container.lastElementChild === image && old.parentNode === container) old.remove();
  };
}

// Most of the exposed background is around the central print.
const linearChannel = Array.from({length: 256}, (_, i) => {
  const s = i / 255;
  return s <= .04045 ? s / 12.92 : ((s + .055) / 1.055) ** 2.4;
});
function edgeLuminance({data, width, height}) {
  let light = 0;
  let samples = 0;
  for (let y = 0; y < height; y += 2) {
    for (let x = 0; x < width; x += 2) {
      if (x > width * .18 && x < width * .92 && y > height * .1 && y < height * .88) continue;
      const p = (y * width + x) * 4;
      light += .2126 * linearChannel[data[p]] + .7152 * linearChannel[data[p + 1]] + .0722 * linearChannel[data[p + 2]];
      samples++;
    }
  }
  return light / samples;
}

function showBackdrop(layer, img, duration) {
  if (layer.lastElementChild?.dataset.source === img.currentSrc) return;
  const canvas = document.createElement("canvas");
  canvas.width = 96;
  canvas.height = Math.max(1, Math.round(96 * img.naturalHeight / img.naturalWidth));
  const ctx = canvas.getContext("2d", {willReadFrequently: true});
  const background = ctx ? canvas : img.cloneNode();
  if (ctx) {
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
    const light = edgeLuminance(ctx.getImageData(0, 0, canvas.width, canvas.height));
    // Keep nearly identical differences from alternating between ink colours.
    const page = layer.parentElement;
    const threshold = page.dataset.tone === "dark" ? .27 : .24;
    page.dataset.tone = light < threshold ? "dark" : "light";
  }
  background.dataset.source = img.currentSrc;
  dissolve(layer, background, duration);
}

// Update the print, its background and the ink together after the winning decode.
async function showPicture(container, request, duration, backdrop) {
  const token = {};
  pending.set(container, token);
  let img;
  try { img = await request; } catch { return false; }
  if (pending.get(container) !== token) return false;
  dissolve(container, img, duration);
  showBackdrop(backdrop, img, duration);
  return true;
}

function reveal(nav, item) {
  const host = nav.getBoundingClientRect();
  const rect = item.getBoundingClientRect();
  const horizontal = nav.scrollWidth > nav.clientWidth + 1;
  const start = horizontal ? "left" : "top";
  const end = horizontal ? "right" : "bottom";
  const style = getComputedStyle(nav);
  const inset = parseFloat(horizontal ? style.scrollPaddingInlineStart : style.scrollPaddingBlockStart) || 4;
  const leading = rect[start] - host[start] - inset;
  const trailing = rect[end] - host[end] + inset;
  const delta = leading < -1 ? leading : Math.max(0, trailing);
  if (Math.abs(delta) > 1) nav.scrollBy({[start]: delta, behavior: reduceMotion.matches ? "instant" : "smooth"});
}

function refreshRotation() {
  clearTimeout(rotationTimer);
  if (!playing || !previewReady || viewer.open || document.hidden || rotation.disabled) return;
  rotationTimer = setTimeout(() => paintPreview((previewFrame + 1) % scenes[selected].files.length), rotationDelay);
}

function setPlaying(enabled) {
  playing = enabled;
  rotation.dataset.playing = String(enabled);
  rotation.lastElementChild.textContent = enabled ? "暂停轮播" : "自动轮播";
  refreshRotation();
}

async function paintPreview(index) {
  const scene = scenes[selected];
  previewReady = false;
  clearTimeout(rotationTimer);
  previewFrame = index;
  for (const [i, button] of [...previewFrames.children].entries()) {
    button.setAttribute("aria-pressed", String(i === index));
  }
  reveal(previewFrames, previewFrames.children[index]);
  $("preview-count").textContent = `差分 ${pad(index + 1)} / ${pad(scene.files.length)}`;
  $("cover").setAttribute("aria-label", `查看《${scene.title}》第 ${index + 1} 张大图`);
  const src = index === 0 ? `prints/${scene.id}.webp` : "../assets/art/" + scene.files[index];
  const shown = await showPicture($("preview-image"), decoded(previewPictures, src, "", thumb(scene, index)), 190, albumBackdrop);
  if (shown && scenes[selected] === scene && previewFrame === index) {
    previewReady = true;
    refreshRotation();
  }
}

function inspectPreview(index) {
  setPlaying(false);
  if (index !== previewFrame) paintPreview(index);
}

function frameButtons(scene, onSelect) {
  return scene.files.map((_, i) => {
    const button = document.createElement("button");
    button.className = "frame-thumb";
    button.setAttribute("aria-label", `第 ${i + 1} 张`);
    button.append(makeImage(thumb(scene, i)));
    button.addEventListener("click", () => onSelect(i));
    return button;
  });
}

function select(index, scroll = false) {
  const scene = scenes[index];
  if (!scene) return;
  if (scroll) reveal(rail, rail.children[index]);
  if (index === selected) return;
  rail.children[selected]?.removeAttribute("aria-current");
  selected = index;
  rail.children[index].setAttribute("aria-current", "true");
  $("title").textContent = scene.title;
  $("person").textContent = scene.person;
  $("previous").disabled = index === 0;
  $("next").disabled = index === scenes.length - 1;
  previewPictures.clear();
  previewFrames.replaceChildren(...frameButtons(scene, inspectPreview));
  previewFrames.scrollLeft = 0;
  rotation.disabled = scene.files.length < 2;
  rotation.hidden = rotation.disabled;
  paintPreview(0);
}

function paintFrame(fade) {
  const scene = scenes[selected];
  const shown = comparing === null ? frame : lastFrame;
  const picture = decoded(originals, "../assets/art/" + scene.files[shown],
    `${scene.title}，第 ${shown + 1} 张`, thumb(scene, shown));
  showPicture($("full-image"), picture, fade ? 140 : 0, viewerBackdrop);
  for (const [i, button] of [...frames.children].entries()) {
    button.setAttribute("aria-pressed", String(i === frame));
    button.classList.toggle("reference", comparing !== null && i === shown);
  }
  $("frame-count").textContent = `${pad(shown + 1)} / ${pad(scene.files.length)}`;
  $("compare").disabled = lastFrame === null;
  $("compare").title = lastFrame === null ? "切换画面后可对照" : `按住查看第 ${lastFrame + 1} 张，松开返回第 ${frame + 1} 张`;
  $("compare").setAttribute("aria-pressed", String(comparing !== null));
  $("compare").lastElementChild.textContent = comparing === null ? "按住对照" : "对照中";
}

function changeFrame(index) {
  const count = scenes[selected].files.length;
  const next = (index + count) % count;
  if (next === frame) return;
  comparing = null;
  lastFrame = frame;
  frame = next;
  dismissHint();
  paintFrame(true);
  reveal(frames, frames.children[frame]);
}

function compareStart(source) {
  if (!viewer.open || lastFrame === null || comparing !== null) return;
  comparing = source;
  dismissHint();
  paintFrame(false);
}
function compareEnd(source) {
  if (comparing === null || comparing !== source) return;
  comparing = null;
  if (viewer.open) paintFrame(false);
}

function dismissHint() {
  clearTimeout(hintTimer);
  delete viewer.dataset.hint;
}

function setClean(clean) {
  dismissHint();
  if (clean) screen.focus({preventScroll: true});
  for (const control of chrome) control.inert = clean;
  viewer.classList.toggle("clean", clean);
  screen.setAttribute("aria-pressed", String(clean));
  screen.setAttribute("aria-label", clean ? "显示看图工具" : "进入净画模式");
}

function openScene() {
  if (viewer.open) return;
  clearTimeout(rotationTimer);
  frame = previewFrame;
  lastFrame = null;
  comparing = null;
  const scene = scenes[selected];
  $("viewer-title").textContent = scene.title;
  $("viewer-person").textContent = scene.person;
  frames.replaceChildren(...frameButtons(scene, changeFrame));
  const initial = previewReady ? $("preview-image").lastElementChild.cloneNode() : makeImage(thumb(scene, frame));
  $("full-image").replaceChildren(initial);
  viewer.dataset.tone = albumBackdrop.parentElement.dataset.tone || "light";
  if (previewReady) showBackdrop(viewerBackdrop, $("preview-image").lastElementChild, 0);
  viewer.showModal();
  reveal(frames, frames.children[frame]);
  setClean(false);
  screen.focus({preventScroll: true});
  paintFrame(false);
  viewer.dataset.hint = "";
  hintTimer = setTimeout(dismissHint, 2000);
}

scenes.forEach((scene, i) => {
  const button = document.createElement("button");
  button.className = "scene";
  button.setAttribute("aria-controls", "preview-image preview-frames");
  const pic = document.createElement("span");
  pic.className = "thumb";
  pic.append(makeImage(thumb(scene, 0)));
  const label = document.createElement("span");
  label.className = "scene-label";
  const name = document.createElement("span");
  name.className = "scene-name";
  name.textContent = scene.title;
  const count = document.createElement("span");
  count.className = "amount";
  count.textContent = `${scene.files.length} 张`;
  label.append(name, count);
  button.append(pic, label);
  button.addEventListener("click", () => select(i));
  rail.append(button);
});
select(0);
setPlaying(playing);
rotation.onclick = () => setPlaying(!playing);
reduceMotion.addEventListener("change", event => setPlaying(!event.matches));
$("cover").onclick = openScene;
$("next").onclick = () => select(selected + 1, true);
$("previous").onclick = () => select(selected - 1, true);
$("close").onclick = () => viewer.close();
$("next-frame").onclick = () => changeFrame(frame + 1);
$("prev-frame").onclick = () => changeFrame(frame - 1);

const compare = $("compare");
compare.addEventListener("pointerdown", event => {
  if (event.button !== 0 || !event.isPrimary) return;
  compare.setPointerCapture(event.pointerId);
  compareStart(event.pointerId);
});
for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
  compare.addEventListener(type, event => compareEnd(event.pointerId));
}

let touchStart = null;
let swiped = false;
screen.addEventListener("pointerdown", event => {
  swiped = false;
  touchStart = event.pointerType === "touch" && event.isPrimary ? {x: event.clientX, y: event.clientY} : null;
});
screen.addEventListener("pointercancel", () => { touchStart = null; });
screen.addEventListener("pointerup", event => {
  if (!touchStart) return;
  const dx = event.clientX - touchStart.x;
  const dy = event.clientY - touchStart.y;
  touchStart = null;
  if (Math.abs(dx) > 42 && Math.abs(dx) > 1.5 * Math.abs(dy)) {
    swiped = true;
    changeFrame(frame + (dx < 0 ? 1 : -1));
  }
});
screen.addEventListener("click", event => {
  if (!swiped || event.detail === 0) setClean(!viewer.classList.contains("clean"));
  swiped = false;
});

document.querySelector(".view-stage").addEventListener("click", event => {
  if (event.target === event.currentTarget && viewer.classList.contains("clean")) setClean(false);
});

viewer.addEventListener("cancel", event => {
  if (viewer.classList.contains("clean")) {
    event.preventDefault();
    compareEnd(comparing);
    setClean(false);
  }
});
viewer.addEventListener("close", () => {
  if (viewer.open) return;
  dismissHint();
  comparing = null;
  pending.delete($("full-image"));
  $("full-image").replaceChildren();
  viewerBackdrop.replaceChildren();
  originals.clear();
  $("cover").focus({preventScroll: true});
  if (frame !== previewFrame) paintPreview(frame);
  else refreshRotation();
});
function leaveInput() {
  compareEnd(comparing);
  touchStart = null;
}
window.addEventListener("blur", leaveInput);
document.addEventListener("visibilitychange", () => {
  if (document.hidden) leaveInput();
  refreshRotation();
});

const album = document.querySelector(".album");
const indexToggle = $("index-toggle");
const catalog = $("catalog");
const smallPortrait = matchMedia("(max-width: 600px) and (orientation: portrait)");
function setIndexFolded(folded) {
  if (catalog.inert === folded) return;
  album.classList.toggle("index-folded", folded);
  catalog.inert = folded;
  indexToggle.setAttribute("aria-expanded", String(!folded));
  indexToggle.textContent = folded ? "展开目录" : "收起目录";
  if (!folded) reveal(rail, rail.children[selected]);
}
indexToggle.addEventListener("click", () => setIndexFolded(!album.classList.contains("index-folded")));
smallPortrait.addEventListener("change", event => {
  if (!event.matches) setIndexFolded(false);
});

document.addEventListener("keydown", event => {
  if (event.ctrlKey || event.altKey || event.metaKey) return;
  if (viewer.open) {
    if (event.code === "Space" || (event.key === "Enter" && event.target === compare)) {
      event.preventDefault();
      if (!event.repeat) compareStart(event.code);
      return;
    }
    const next = {ArrowLeft: frame - 1, ArrowRight: frame + 1, Home: 0, End: scenes[selected].files.length - 1}[event.key];
    if (next !== undefined) {
      event.preventDefault();
      changeFrame(next);
      if (frames.contains(document.activeElement)) frames.children[frame].focus({preventScroll:true});
    }
    return;
  }
  if (event.key === "Escape") {
    location.assign(document.querySelector("a.back").href);
    return;
  }
  if (event.target.closest(".feature")) {
    const count = scenes[selected].files.length;
    const next = {ArrowLeft: (previewFrame + count - 1) % count, ArrowRight: (previewFrame + 1) % count, Home: 0, End: count - 1}[event.key];
    if (next !== undefined) {
      event.preventDefault();
      inspectPreview(next);
      if (previewFrames.contains(event.target)) previewFrames.children[next].focus({preventScroll: true});
      return;
    }
  }
  const next = {ArrowUp: selected - 1, ArrowDown: selected + 1, ArrowLeft: selected - 1, ArrowRight: selected + 1, Home: 0, End: scenes.length - 1}[event.key];
  if (next !== undefined) {
    event.preventDefault();
    const i = Math.max(0, Math.min(scenes.length - 1, next));
    select(i, true);
    if (!catalog.inert) rail.children[i].focus({preventScroll:true});
  }
});
document.addEventListener("keyup", event => {
  if (!viewer.open || !(event.code === "Space" || event.code === comparing)) return;
  event.preventDefault();
  compareEnd(event.code);
});

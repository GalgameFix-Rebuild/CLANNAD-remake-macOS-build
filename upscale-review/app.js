(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const kinds = { cg: '事件 CG', sprite: '人物立绘', background: '场景背景', special: '特别画面' };
  const stages = {
    original: { title: '原始素材', number: '01', tag: '原作画面' },
    redraw: { title: '重绘素材', number: '02', tag: '项目现用' },
    upscaled: { title: '4× 高清', number: '03', tag: '无损 WebP' }
  };
  const pageSize = 9, cacheLimit = 192 * 1024 * 1024;
  const state = { data: null, id: null, kind: 'all', character: '', query: '', page: 0,
    mode: 'overview', mobileStage: 'redraw', dark: false, zoom: .25, cx: .5, cy: .5, fit: true };
  let assetMap = new Map(), searchIndex = new Map(), filtered = [], panes = [], sequence = 0;
  let frame = 0, activeInteraction = false, interactionTimer, noticeTimer, galleryKey = '';
  const cache = new Map();
  const controls = [...document.querySelectorAll('button,input,select')];
  controls.forEach(control => control.disabled = true);
  const current = () => assetMap.get(state.id);
  const compact = () => innerWidth <= 760;
  const bytes = value => `${(value / 1e6).toFixed(1)} MB`;
  const selectedStages = () => state.mode === 'detail' ? ['redraw', 'upscaled'] : compact() ? [state.mobileStage] : ['original', 'redraw', 'upscaled'];

  function notify(message) {
    $('notice').textContent = message; clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => $('notice').textContent = '', 3500);
  }
  function route() {
    const hash = location.hash.slice(1), params = new URLSearchParams(hash);
    return { id: params.get('asset') || (assetMap.has(decodeURIComponent(hash)) ? decodeURIComponent(hash) : null),
      mode: params.get('view'), stage: params.get('stage') };
  }
  function saveRoute() {
    const params = new URLSearchParams({ asset: state.id, view: state.mode });
    if (compact()) params.set('stage', state.mobileStage);
    history.replaceState(null, '', '#' + params.toString());
  }
  function geometry(asset = current()) {
    const bounds = asset.redraw.bounds;
    return asset.kind === 'sprite' ? { width: 1, unit: bounds[3] - bounds[1] } : { width: asset.redraw.width / asset.redraw.height, unit: asset.redraw.height };
  }
  function placement(info) {
    const plane = geometry();
    if (current().kind !== 'sprite') {
      const width = info.width / info.height;
      return { x: (plane.width - width) / 2, y: 0, width, height: 1 };
    }
    const [left, top, right, bottom] = info.bounds, height = bottom - top;
    return { x: .5 - (left + right) / (2 * height), y: -top / height,
      width: info.width / height, height: info.height / height };
  }
  function schedulePaint() {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0; $('zoom').value = Math.round(state.zoom * 100);
      $('zoom-label').textContent = `${Math.round(state.zoom * 100)}%`;
      panes.forEach(paint);
    });
  }
  function paint(pane) {
    const width = pane.viewport.clientWidth, height = pane.viewport.clientHeight, ratio = devicePixelRatio || 1;
    if (!width || !height) return;
    const canvas = pane.canvas;
    if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
      canvas.width = Math.round(width * ratio); canvas.height = Math.round(height * ratio);
    }
    const ctx = canvas.getContext('2d'); ctx.setTransform(ratio, 0, 0, ratio, 0, 0); ctx.clearRect(0, 0, width, height);
    if (!pane.loaded) return;
    const scale = geometry().unit * state.zoom, rect = placement(pane.info);
    const image = pane.info.scale === 4 && state.zoom * ratio <= 1 ? pane.loaded.preview : pane.loaded.image;
    const imageWidth = image.naturalWidth || image.width || pane.info.width;
    const imageHeight = image.naturalHeight || image.height || pane.info.height;
    const left = Math.max(rect.x, state.cx - width / (2 * scale));
    const right = Math.min(rect.x + rect.width, state.cx + width / (2 * scale));
    const top = Math.max(rect.y, state.cy - height / (2 * scale));
    const bottom = Math.min(rect.y + rect.height, state.cy + height / (2 * scale));
    if (right <= left || bottom <= top) return;
    ctx.imageSmoothingEnabled = true; ctx.imageSmoothingQuality = activeInteraction ? 'medium' : 'high';
    ctx.drawImage(image, (left - rect.x) / rect.width * imageWidth, (top - rect.y) / rect.height * imageHeight,
      (right - left) / rect.width * imageWidth, (bottom - top) / rect.height * imageHeight,
      width / 2 + (left - state.cx) * scale, height / 2 + (top - state.cy) * scale,
      (right - left) * scale, (bottom - top) * scale);
  }
  function fitView() {
    if (!panes.length || !current()) return;
    const plane = geometry(); state.cx = plane.width / 2; state.cy = .5; state.fit = true;
    state.zoom = Math.max(.03, Math.min(...panes.map(p => Math.min((p.viewport.clientWidth - 20) / plane.width, p.viewport.clientHeight - 20) / plane.unit)));
    schedulePaint();
  }
  function zoomTo(value, x = 0, y = 0) {
    const next = Math.max(.03, Math.min(8, value)), unit = geometry().unit;
    state.cx += x / unit * (1 / state.zoom - 1 / next);
    state.cy += y / unit * (1 / state.zoom - 1 / next);
    state.zoom = next; state.fit = false; schedulePaint();
  }
  function interacting() {
    activeInteraction = true; clearTimeout(interactionTimer);
    interactionTimer = setTimeout(() => { activeInteraction = false; schedulePaint(); }, 120);
  }
  function release(entry) {
    if (entry.loading) entry.cancel();
    else { entry.image.src = ''; if (entry.preview !== entry.image) { entry.preview.width = 0; entry.preview.height = 0; } }
  }
  function trimCache() {
    const needed = new Set(panes.map(p => p.info?.src));
    let size = [...cache.values()].reduce((sum, entry) => sum + entry.bytes, 0);
    for (const [url, entry] of cache) {
      if (needed.has(url)) continue;
      if (entry.loading || size > cacheLimit || cache.size > 4) { release(entry); size -= entry.bytes; cache.delete(url); }
    }
  }
  function loadImage(info) {
    const existing = cache.get(info.src);
    if (existing) { cache.delete(info.src); cache.set(info.src, existing); return existing.promise; }
    const entry = { loading: true, bytes: 0 };
    entry.promise = new Promise((resolve, reject) => {
      const image = new Image(); image.decoding = 'async'; image.fetchPriority = 'high';
      entry.cancel = () => { entry.cancelled = true; image.onload = null; image.onerror = null; image.src = ''; reject(new Error('cancelled')); };
      image.onload = async () => {
        try {
          if (image.decode) await image.decode();
          if (entry.cancelled) return;
          let preview = image;
          if (info.scale === 4) {
            preview = document.createElement('canvas'); preview.width = Math.round(info.width / 4); preview.height = Math.round(info.height / 4);
            const ctx = preview.getContext('2d'); ctx.imageSmoothingQuality = 'high';
            ctx.drawImage(image, 0, 0, preview.width, preview.height);
          }
          entry.loading = false; entry.image = image; entry.preview = preview;
          entry.bytes = info.width * info.height * 4 + (preview === image ? 0 : preview.width * preview.height * 4);
          resolve({ image, preview }); trimCache();
        } catch (error) { if (!entry.cancelled) { cache.delete(info.src); reject(error); } }
      };
      image.onerror = () => { cache.delete(info.src); reject(new Error('图片未能载入，请刷新页面重试')); };
      image.src = info.src;
    });
    cache.set(info.src, entry); return entry.promise;
  }
  function bindCanvas(pane) {
    let drag;
    const canvas = pane.canvas;
    canvas.addEventListener('wheel', event => {
      event.preventDefault(); interacting(); const rect = canvas.getBoundingClientRect();
      zoomTo(state.zoom * Math.exp(-Math.max(-120, Math.min(120, event.deltaY)) * .0025), event.clientX - rect.left - rect.width / 2, event.clientY - rect.top - rect.height / 2);
    }, { passive: false });
    canvas.addEventListener('pointerdown', event => {
      if (event.button !== 0) return;
      canvas.focus({ preventScroll: true }); canvas.setPointerCapture(event.pointerId);
      drag = { x: event.clientX, y: event.clientY, cx: state.cx, cy: state.cy, scale: geometry().unit * state.zoom };
    });
    canvas.addEventListener('pointermove', event => {
      if (!drag) return; interacting(); state.fit = false;
      state.cx = drag.cx - (event.clientX - drag.x) / drag.scale;
      state.cy = drag.cy - (event.clientY - drag.y) / drag.scale; schedulePaint();
    });
    const end = () => { drag = null; activeInteraction = false; clearTimeout(interactionTimer); schedulePaint(); };
    canvas.addEventListener('pointerup', end); canvas.addEventListener('pointercancel', end);
    canvas.addEventListener('dblclick', event => {
      if (!state.fit) { fitView(); return; }
      const rect = canvas.getBoundingClientRect();
      zoomTo(2 / (devicePixelRatio || 1), event.clientX - rect.left - rect.width / 2, event.clientY - rect.top - rect.height / 2);
    });
  }
  async function renderStages(reset = true) {
    const token = ++sequence, asset = current();
    panes.forEach(p => p.observer?.disconnect()); panes = []; $('stage-views').replaceChildren();
    const keys = selectedStages(); $('stage-views').style.setProperty('--columns', keys.length);
    $('stage-views').dataset.view = state.mode;
    $('stage-views').dataset.kind = asset.kind;
    $('overview').setAttribute('aria-pressed', String(state.mode === 'overview'));
    $('detail').setAttribute('aria-pressed', String(state.mode === 'detail'));
    $('mobile-stages').hidden = state.mode === 'detail';
    $('mobile-stages').querySelectorAll('button').forEach(button => {
      button.setAttribute('aria-selected', String(button.dataset.stage === state.mobileStage));
      if (button.dataset.stage === 'upscaled') button.textContent = asset.upscaled.scale === 1 ? '高清素材' : stages.upscaled.title;
    });
    for (const key of keys) {
      const info = asset[key], stage = key === 'upscaled' && info?.scale === 1
        ? { ...stages[key], title: '高清素材' } : stages[key];
      const figure = document.createElement('figure'); figure.className = 'stage'; figure.dataset.stage = key;
      const header = document.createElement('div'); header.className = 'stage-heading';
      const title = document.createElement('h3'), number = document.createElement('span'); number.className = 'stage-number'; number.textContent = stage.number;
      title.append(number, document.createTextNode(stage.title)); const tag = document.createElement('span'); tag.className = 'stage-tag'; tag.textContent = stage.tag;
      header.append(title, tag);
      const viewport = document.createElement('div'); viewport.className = 'image-viewport' + (asset.kind === 'sprite' ? ' is-sprite' : '');
      const canvas = document.createElement('canvas'); canvas.tabIndex = 0; canvas.setAttribute('aria-label', `${asset.title}，${stage.title}，可缩放和拖动`);
      const status = document.createElement('div'); status.className = 'image-status'; status.textContent = info ? '正在载入画面' : '这张画面的原始素材暂未收录';
      viewport.append(canvas, status);
      const footer = document.createElement('figcaption'); footer.className = 'stage-footer';
      if (info) {
        const meta = document.createElement('span'); meta.textContent = `${info.width} × ${info.height} / ${bytes(info.bytes)}`;
        const link = document.createElement('a'); link.href = info.src; link.target = '_blank'; link.rel = 'noopener'; link.textContent = '打开大图';
        footer.append(meta, link);
      } else footer.textContent = '保留重绘与高清版本供查看';
      figure.append(header, viewport, footer); $('stage-views').append(figure);
      const pane = { key, info, viewport, canvas, status, loaded: null }; panes.push(pane); bindCanvas(pane);
      pane.observer = new ResizeObserver(() => state.fit ? fitView() : schedulePaint()); pane.observer.observe(viewport);
    }
    if (reset) fitView(); else schedulePaint();
    trimCache();
    await Promise.all(panes.map(async pane => {
      if (!pane.info) return;
      try {
        const loaded = await loadImage(pane.info);
        if (token !== sequence) return;
        pane.loaded = loaded; pane.status.hidden = true; schedulePaint();
      } catch (error) { if (token === sequence && error.message !== 'cancelled') pane.status.textContent = error.message; }
    }));
  }
  function navigation() { return filtered.some(asset => asset.id === state.id) ? filtered : state.data.assets; }
  function updateHeader() {
    const asset = current(), list = navigation(), index = list.findIndex(item => item.id === state.id);
    $('asset-title').textContent = asset.title; $('asset-kind').textContent = kinds[asset.kind];
    const context = [asset.code, asset.character, asset.chapters[0]].filter(Boolean);
    $('asset-context').textContent = [...new Set(context)].join(' / ');
    $('asset-position').textContent = `${index + 1} / ${list.length}`;
    $('previous').disabled = index <= 0; $('next').disabled = index === list.length - 1;
  }
  function selectAsset(id, scroll = false) {
    if (!assetMap.has(id)) return;
    state.id = id;
    if (state.mode === 'detail') {
      state.fit = false; state.zoom = 2 / (devicePixelRatio || 1); state.cx = geometry().width / 2;
      state.cy = current().kind === 'sprite' ? .25 : .5;
    } else state.fit = true;
    updateHeader(); saveRoute(); renderStages(state.fit);
    $('asset-grid').querySelectorAll('.gallery-card').forEach(button => button.setAttribute('aria-current', String(button.dataset.asset === id)));
    if (scroll) $('showcase').scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth', block: 'start' });
  }
  function stepAsset(delta) {
    const list = navigation(), index = list.findIndex(asset => asset.id === state.id), next = list[index + delta];
    if (next) selectAsset(next.id);
  }
  function filterGallery() {
    filtered = state.data.assets.filter(asset => (state.kind === 'all' || asset.kind === state.kind)
      && (!state.character || (asset.characters || [asset.character]).includes(state.character)) && searchIndex.get(asset.id).includes(state.query));
    state.page = 0; renderGallery(); updateHeader();
  }
  function renderGallery() {
    const pages = Math.max(1, Math.ceil(filtered.length / pageSize)); state.page = Math.min(state.page, pages - 1);
    const key = `${state.kind}|${state.character}|${state.query}|${state.page}`;
    $('result-count').textContent = `找到 ${filtered.length.toLocaleString()} 张素材，点击任意画面开始对比`;
    $('clear-filters').hidden = !state.query && !state.character && state.kind === 'all';
    $('page-position').textContent = `${state.page + 1} / ${pages}`;
    $('page-previous').disabled = state.page === 0; $('page-next').disabled = state.page === pages - 1;
    if (key === galleryKey) return; galleryKey = key;
    const grid = $('asset-grid'); grid.querySelectorAll('img').forEach(img => img.removeAttribute('src')); grid.replaceChildren();
    for (const asset of filtered.slice(state.page * pageSize, (state.page + 1) * pageSize)) {
      const button = document.createElement('button'); button.className = 'gallery-card'; button.dataset.asset = asset.id; button.dataset.kind = asset.kind;
      button.setAttribute('aria-current', String(asset.id === state.id)); button.setAttribute('aria-label', `比较${asset.title}的三个阶段`);
      const picture = document.createElement('div'); picture.className = 'card-image';
      const image = document.createElement('img'); image.alt = asset.title; image.loading = 'lazy'; image.decoding = 'async'; image.fetchPriority = 'low'; image.src = asset.redraw.src;
      picture.append(image); const caption = document.createElement('div'); caption.className = 'card-caption';
      const title = document.createElement('h3'); title.textContent = asset.title; const kind = document.createElement('span'); kind.textContent = kinds[asset.kind]; caption.append(title, kind);
      const code = document.createElement('p'); code.className = 'card-code'; code.textContent = asset.code;
      button.append(picture, caption, code); grid.append(button);
    }
    if (!filtered.length) { const empty = document.createElement('p'); empty.className = 'empty-results'; empty.textContent = '没有找到这张画面。试试角色名、素材编号，或清除筛选。'; grid.append(empty); }
  }
  function changePage(delta) { state.page += delta; renderGallery(); }
  $('previous').addEventListener('click', () => stepAsset(-1)); $('next').addEventListener('click', () => stepAsset(1));
  $('overview').addEventListener('click', () => { state.mode = 'overview'; saveRoute(); renderStages(); });
  $('detail').addEventListener('click', () => {
    state.mode = 'detail'; state.fit = false; state.zoom = 2 / (devicePixelRatio || 1); state.cx = geometry().width / 2; state.cy = current().kind === 'sprite' ? .25 : .5;
    saveRoute(); renderStages(false);
  });
  $('fit').addEventListener('click', fitView);
  $('native').addEventListener('click', () => zoomTo(current().upscaled.scale / (devicePixelRatio || 1)));
  $('zoom').addEventListener('input', event => zoomTo(Number(event.target.value) / 100));
  $('backdrop').addEventListener('click', () => { state.dark = !state.dark; $('stage-views').classList.toggle('is-dark', state.dark); $('backdrop').setAttribute('aria-pressed', String(state.dark)); });
  $('mobile-stages').addEventListener('click', event => {
    const button = event.target.closest('[data-stage]'); if (!button) return;
    state.mobileStage = button.dataset.stage; saveRoute(); renderStages();
  });
  $('filters').addEventListener('click', event => {
    const button = event.target.closest('[data-kind]'); if (!button || !state.data) return;
    state.kind = button.dataset.kind;
    $('filters').querySelectorAll('button').forEach(node => node.setAttribute('aria-pressed', String(node === button))); filterGallery();
  });
  $('search').addEventListener('input', event => { if (state.data) { state.query = event.target.value.trim().toLowerCase(); filterGallery(); } });
  $('character').addEventListener('change', event => { state.character = event.target.value; filterGallery(); });
  $('clear-filters').addEventListener('click', () => {
    state.kind = 'all'; state.character = ''; state.query = ''; $('character').value = ''; $('search').value = '';
    $('filters').querySelectorAll('button').forEach(button => button.setAttribute('aria-pressed', String(button.dataset.kind === 'all'))); filterGallery();
  });
  $('asset-grid').addEventListener('click', event => { const button = event.target.closest('.gallery-card'); if (button) selectAsset(button.dataset.asset, true); });
  $('page-previous').addEventListener('click', () => changePage(-1)); $('page-next').addEventListener('click', () => changePage(1));
  $('share').addEventListener('click', async () => {
    saveRoute();
    try { if (!navigator.clipboard) throw new Error(); await navigator.clipboard.writeText(location.href); notify('这张画面的链接已复制'); }
    catch { notify('地址栏已更新，可以直接复制当前链接'); }
  });
  window.addEventListener('resize', () => {
    if (!state.data) return;
    if (panes.map(p => p.key).join() !== selectedStages().join()) renderStages();
    else if (state.fit) fitView(); else schedulePaint();
  });
  window.addEventListener('hashchange', () => { const next = route(); if (next.id && assetMap.has(next.id)) { if (['overview', 'detail'].includes(next.mode)) state.mode = next.mode; if (stages[next.stage]) state.mobileStage = next.stage; selectAsset(next.id); } });
  document.addEventListener('keydown', event => {
    if (!state.data || event.target.closest('input,select,textarea')) return;
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') { event.preventDefault(); stepAsset(event.key === 'ArrowLeft' ? -1 : 1); }
    else if (event.key === '0') fitView();
  });
  (async () => {
    try {
      const response = await fetch('data.json', { cache: 'no-cache' }); if (!response.ok) throw new Error('素材索引未能载入，请刷新重试');
      state.data = await response.json();
      if (!state.data.assets?.length) throw new Error('还没有可展示的素材，请先更新画廊索引');
      assetMap = new Map(state.data.assets.map(asset => [asset.id, asset]));
      searchIndex = new Map(state.data.assets.map(asset => [asset.id, [asset.code, asset.title, ...(asset.characters || [asset.character]), ...asset.aliases, ...asset.chapters].join(' ').toLowerCase()]));
      for (const person of state.data.characters) { const option = document.createElement('option'); option.value = person; option.textContent = person; $('character').append(option); }
      $('library-total').textContent = state.data.stats.total.toLocaleString();
      controls.forEach(control => control.disabled = false);
      const initial = route(); if (['overview', 'detail'].includes(initial.mode)) state.mode = initial.mode; if (stages[initial.stage]) state.mobileStage = initial.stage;
      state.id = assetMap.has(initial.id) ? initial.id : state.data.defaultAsset;
      filterGallery(); selectAsset(state.id);
    } catch (error) { $('asset-title').textContent = '画廊暂时未能载入'; $('asset-context').textContent = error.message; $('result-count').textContent = error.message; }
  })();
})();

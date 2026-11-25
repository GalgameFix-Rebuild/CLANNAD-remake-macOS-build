(() => {
  'use strict';
  const data = window.ART_REVIEW_DATA;
  const gallery = document.getElementById('gallery');
  if (!data?.characters?.length) {
    gallery.textContent = '没有找到图片，请重新准备网页素材。';
    return;
  }
  data.characters = data.characters.filter(item => item.id !== 'CGBT');
  // Chapter kind remains authoritative when an incremental index omits presentation.
  const fitWholeImage = (info, presentation) => {
    if (!info) return;
    info.presentation = presentation;
    info.bounds = [0, 0, info.width, info.height];
  };
  for (const asset of Object.values(data.chapterAssets || {})) {
    if (!['background', 'cg', 'calendar'].includes(asset.kind)) continue;
    const presentation = asset.kind === 'calendar' ? 'calendar' : 'scene';
    for (const version of asset.versions) {
      for (const info of Object.values(version.images)) fitWholeImage(info, presentation);
    }
  }
  for (const group of data.characters) {
    if (group.kind !== 'scene') continue;
    for (const version of group.versions) {
      for (const info of Object.values(version.images)) fitWholeImage(info, 'scene');
    }
  }
  const state = { mode: data.chapters?.length ? 'chapters' : 'characters', chapter: data.defaultChapter,
    character: data.defaultCharacter, kind: 'all', query: '', variant: null, modalIndex: 0 };
  const kindNames = { background: '背景', sprite: '立绘', cg: '事件 CG', calendar: '日期插画' };
  const chapter = () => data.chapters?.find(item => item.id === state.chapter);
  const character = () => state.mode === 'chapters' ? {
    ...chapter(), fullName: chapter().name, kind: 'chapter',
    variants: chapter().resources.map(id => data.chapterAssets[id])
  } : data.characters.find(item => item.id === state.character);
  if (!data.characters.some(item => item.id === state.character)) state.character = data.characters[0].id;
  const viewer = document.getElementById('viewer');
  const viewerStage = document.getElementById('viewer-stage');
  const versionSelect = document.getElementById('viewer-version');
  const frames = new Set();
  const selectedImages = new Map();
  const selectionInputs = new Map();
  const comparison = document.getElementById('comparison');
  const comparisonGrid = document.getElementById('comparison-grid');
  const comparisonZoom = document.getElementById('comparison-zoom');
  const compareButton = document.getElementById('open-comparison');
  const clearButton = document.getElementById('clear-selection');
  const comparisonView = { zoom: 1, x: 0, y: 0 };
  let comparisonFrames = [];
  let drag = null;
  let comparisonOpener;
  let lastOpener;
  let displayedVersions = [];
  const title = (version, resource = state.variant) => version.imageNames?.[resource] || version.name || (version.number === 0 ? '原始图像' : `第 ${version.number} 次改进`);
  const availableVersions = resource => (state.mode === 'chapters' ? data.chapterAssets[resource].versions : character().versions)
    .filter(version => version.images[resource]);

  function element(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function positionFrame(frame) {
    const image = frame.querySelector('img'), info = frame.assetInfo;
    if (!image || !info || !frame.clientWidth || !frame.clientHeight) return;
    const width = frame.clientWidth, height = frame.clientHeight;
    const [left, upper, right, bottom] = info.bounds;
    const scene = ['scene', 'calendar'].includes(info.presentation);
    const padding = scene ? 1 : .94;
    const scale = Math.min(height * padding / (bottom - upper), width * padding / (right - left));
    const comparing = frame.classList.contains('comparison-stage');
    const zoom = comparing ? comparisonView.zoom : 1;
    const x = width / 2 - (left + right) / 2 * scale;
    const y = scene ? (height - info.height * scale) / 2 : height * .03 - upper * scale;
    Object.assign(image.style, {
      width: `${info.width * scale * zoom}px`, height: `${info.height * scale * zoom}px`,
      left: `${width / 2 + (x - width / 2) * zoom + (comparing ? comparisonView.x * width : 0)}px`,
      top: `${height / 2 + (y - height / 2) * zoom + (comparing ? comparisonView.y * height : 0)}px`
    });
  }

  const observer = new ResizeObserver(entries => entries.forEach(entry => positionFrame(entry.target)));
  function mountImage(frame, info, label, lazy = true) {
    frame.replaceChildren();
    frame.assetInfo = info;
    frame.classList.toggle('scene-stage', info.presentation === 'scene');
    const image = element('img');
    image.alt = label;
    image.draggable = false;
    image.decoding = 'async';
    // Absolute positioning gives the image its display size before lazy loading.
    image.loading = lazy ? 'lazy' : 'eager';
    image.addEventListener('load', () => {
      if (info.naturalSize) {
        info.width = image.naturalWidth;
        info.height = image.naturalHeight;
        info.bounds = [0, 0, info.width, info.height];
      }
      positionFrame(frame);
    });
    image.addEventListener('error', () => {
      image.remove();
      frame.append(element('span', 'stage-error', '图片未找到，请刷新页面或重新准备素材。'));
    }, { once: true });
    frame.append(image);
    frames.add(frame);
    observer.observe(frame);
    positionFrame(frame);
    image.src = info.src;
  }

  function releaseFrame(frame) {
    observer.unobserve(frame);
    frames.delete(frame);
    frame.replaceChildren();
    frame.assetInfo = null;
  }

  function updateSelection() {
    const count = selectedImages.size;
    document.getElementById('selection-count').textContent = `已选 ${count} / 3 张`;
    compareButton.disabled = count < 2;
    clearButton.disabled = count === 0;
    compareButton.title = count < 2 ? '先勾选2～3张图片' : '并排放大所选图片';
    selectionInputs.forEach(({ input, card }, key) => {
      const selected = selectedImages.has(key);
      input.checked = selected;
      input.disabled = count >= 3 && !selected;
      card.classList.toggle('is-selected', selected);
    });
  }

  function renderGallery() {
    for (const frame of frames) {
      if (gallery.contains(frame)) releaseFrame(frame);
    }
    selectionInputs.clear();
    gallery.replaceChildren();
    const current = character();
    const isChapter = state.mode === 'chapters';
    const query = state.query.trim().toLocaleLowerCase();
    const variants = isChapter ? current.variants.filter(variant =>
      (state.kind === 'all' || state.kind === variant.kind) &&
      (!query || `${variant.id} ${variant.label} ${kindNames[variant.kind]}`.toLocaleLowerCase().includes(query))) : current.variants;
    gallery.classList.toggle('scene-gallery', current.kind === 'scene');
    const imageType = current.kind === 'scene' ? '事件 CG' : '立绘';
    document.getElementById('selected-character').textContent = isChapter
      ? `${current.fullName} · ${variants.length} / ${current.variants.length} 项素材`
      : `${current.fullName} · ${current.variants.length} 张${imageType}`;
    const description = document.getElementById('gallery-description');
    description.textContent = isChapter ? '包含本章各分支使用的素材与前章复用图。右列为项目当前使用的版本。' : current.description || '';
    description.hidden = !description.textContent;
    document.getElementById('chapter-controls').hidden = !isChapter;
    document.getElementById('characters').hidden = isChapter;
    document.querySelectorAll('[data-mode]').forEach(button => button.setAttribute('aria-pressed', String(button.dataset.mode === state.mode)));
    document.querySelectorAll('[data-kind]').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.kind === state.kind));
      const count = current.variants.filter(variant => button.dataset.kind === 'all' || variant.kind === button.dataset.kind).length;
      button.textContent = `${button.dataset.kind === 'all' ? '全部' : kindNames[button.dataset.kind]} ${count}`;
    });
    if (isChapter) {
      document.getElementById('chapter-picker').value = state.chapter;
      const index = data.chapters.findIndex(item => item.id === state.chapter);
      document.getElementById('previous-chapter').disabled = index <= 0;
      document.getElementById('next-chapter').disabled = index >= data.chapters.length - 1;
    }
    document.querySelectorAll('.character-button').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.character === state.character));
    });
    if (!variants.length) gallery.append(element('p', 'empty-message', '没有匹配的素材。试试其他类型或清空搜索。'));
    variants.forEach((variant, rowIndex) => {
      const versions = availableVersions(variant.id);
      const row = element('section', 'sprite-row');
      row.classList.toggle('scene-row', isChapter && ['background', 'cg'].includes(variant.kind));
      const heading = element('h3', 'sprite-heading', variant.label || variant.id);
      heading.id = `sprite-${variant.id}`;
      if (variant.label) heading.append(element('span', 'resource-id', variant.id));
      if (isChapter) heading.prepend(element('span', 'asset-kind', kindNames[variant.kind]));
      row.setAttribute('aria-labelledby', heading.id);
      const strip = element('div', 'version-strip');
      strip.style.setProperty('--version-count', versions.length);
      versions.forEach((version, index) => {
        const card = element('article', 'version-card');
        const header = element('div', 'version-card-header');
        const choice = element('label', 'comparison-choice');
        const input = element('input');
        input.type = 'checkbox';
        input.setAttribute('aria-label', `选择${current.name} ${variant.id} ${title(version, variant.id)}参与比较`);
        const key = `${variant.id}/${version.id}/${version.images[variant.id].sha256}`;
        input.addEventListener('change', () => {
          if (input.checked && selectedImages.size < 3) {
            selectedImages.set(key, { character: current.fullName, resource: variant.id, version, info: version.images[variant.id] });
          } else if (!input.checked) {
            selectedImages.delete(key);
          }
          updateSelection();
        });
        selectionInputs.set(key, { input, card });
        choice.append(input, document.createTextNode('比较'));
        header.append(element('h4', 'version-title', title(version, variant.id)), choice);
        card.append(header);
        const stage = element('button', 'image-stage');
        stage.type = 'button';
        stage.setAttribute('aria-label', `放大${current.name} ${variant.id} ${title(version, variant.id)}`);
        stage.addEventListener('click', () => {
          lastOpener = stage;
          state.variant = variant.id;
          displayedVersions = versions;
          openViewer(index);
        });
        mountImage(stage, version.images[variant.id], `${current.fullName} ${variant.id} ${title(version, variant.id)}`, rowIndex > 0);
        card.append(stage);
        strip.append(card);
      });
      row.append(heading, strip);
      gallery.append(row);
    });
    updateSelection();
  }

  function renderViewer() {
    const version = displayedVersions[state.modalIndex], info = version.images[state.variant];
    document.getElementById('viewer-title').textContent = title(version);
    document.getElementById('viewer-subtitle').textContent = `${character().fullName} / ${state.variant}`;
    document.getElementById('image-dimensions').textContent = `${info.width} × ${info.height}`;
    const download = document.getElementById('download-image');
    download.href = info.src;
    download.download = `${state.variant}-${version.id}.png`;
    versionSelect.value = String(state.modalIndex);
    document.getElementById('previous-version').disabled = state.modalIndex === 0;
    document.getElementById('next-version').disabled = state.modalIndex === displayedVersions.length - 1;
    mountImage(viewerStage, info, `${character().fullName} ${state.variant} ${title(version)}`, false);
    requestAnimationFrame(() => positionFrame(viewerStage));
  }

  function openViewer(index) {
    state.modalIndex = index;
    versionSelect.replaceChildren();
    displayedVersions.forEach((version, versionIndex) => {
      const option = element('option', '', title(version));
      option.value = String(versionIndex);
      versionSelect.append(option);
    });
    renderViewer();
    viewer.showModal();
    requestAnimationFrame(() => positionFrame(viewerStage));
  }
  function moveVersion(offset) {
    state.modalIndex = Math.max(0, Math.min(displayedVersions.length - 1, state.modalIndex + offset));
    renderViewer();
  }

  function positionComparison() {
    comparison.dataset.zoomed = String(comparisonView.zoom > 1);
    comparisonZoom.value = String(Math.round(comparisonView.zoom * 100));
    document.getElementById('comparison-scale').value = `${Math.round(comparisonView.zoom * 100)}%`;
    comparisonFrames.forEach(positionFrame);
  }

  function zoomComparison(value, anchor = { x: .5, y: .3 }) {
    const zoom = Math.max(1, Math.min(4, Math.round(value * 10) / 10));
    const ratio = zoom / comparisonView.zoom;
    comparisonView.x = (anchor.x - .5) * (1 - ratio) + comparisonView.x * ratio;
    comparisonView.y = (anchor.y - .5) * (1 - ratio) + comparisonView.y * ratio;
    comparisonView.zoom = zoom;
    if (zoom === 1) comparisonView.x = comparisonView.y = 0;
    positionComparison();
  }

  function resetComparison() {
    Object.assign(comparisonView, { zoom: 1, x: 0, y: 0 });
    positionComparison();
  }

  function setupComparisonGestures(frame) {
    frame.addEventListener('wheel', event => {
      if (!event.deltaY) return;
      event.preventDefault();
      const rect = frame.getBoundingClientRect();
      zoomComparison(comparisonView.zoom + (event.deltaY < 0 ? .1 : -.1), {
        x: (event.clientX - rect.left) / rect.width,
        y: (event.clientY - rect.top) / rect.height
      });
    }, { passive: false });
    frame.addEventListener('pointerdown', event => {
      if (event.button !== 0 || comparisonView.zoom <= 1) return;
      frame.setPointerCapture(event.pointerId);
      drag = { frame, id: event.pointerId, startX: event.clientX, startY: event.clientY, x: comparisonView.x, y: comparisonView.y };
      frame.classList.add('is-dragging');
    });
    frame.addEventListener('pointermove', event => {
      if (drag?.frame !== frame || drag.id !== event.pointerId) return;
      comparisonView.x = drag.x + (event.clientX - drag.startX) / frame.clientWidth;
      comparisonView.y = drag.y + (event.clientY - drag.startY) / frame.clientHeight;
      positionComparison();
    });
    function endDrag(event) {
      if (drag?.frame !== frame || drag.id !== event.pointerId) return;
      drag = null;
      frame.classList.remove('is-dragging');
      if (frame.hasPointerCapture(event.pointerId)) frame.releasePointerCapture(event.pointerId);
    }
    frame.addEventListener('pointerup', endDrag);
    frame.addEventListener('pointercancel', endDrag);
    frame.addEventListener('lostpointercapture', endDrag);
    frame.addEventListener('dblclick', resetComparison);
    frame.addEventListener('keydown', event => {
      if (comparisonView.zoom <= 1 || !['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
      event.preventDefault();
      if (event.key === 'ArrowLeft') comparisonView.x -= .04;
      if (event.key === 'ArrowRight') comparisonView.x += .04;
      if (event.key === 'ArrowUp') comparisonView.y -= .04;
      if (event.key === 'ArrowDown') comparisonView.y += .04;
      positionComparison();
    });
  }

  function openComparison() {
    if (selectedImages.size < 2 || selectedImages.size > 3) return;
    comparisonOpener = document.activeElement;
    comparisonGrid.replaceChildren();
    comparisonGrid.style.setProperty('--compare-count', selectedImages.size);
    comparisonFrames = [];
    selectedImages.forEach(item => {
      const card = element('section', 'comparison-card');
      const caption = element('h3', 'comparison-caption', title(item.version, item.resource));
      caption.append(element('span', '', `${item.character} · ${item.resource}`));
      const frame = element('div', 'image-stage comparison-stage');
      frame.tabIndex = 0;
      frame.setAttribute('role', 'group');
      frame.setAttribute('aria-label', `${item.character} ${item.resource} ${title(item.version, item.resource)}`);
      frame.setAttribute('aria-describedby', 'comparison-help');
      mountImage(frame, item.info, `${item.character} ${item.resource} ${title(item.version, item.resource)}`, false);
      setupComparisonGestures(frame);
      comparisonFrames.push(frame);
      card.append(caption, frame);
      comparisonGrid.append(card);
    });
    resetComparison();
    comparison.showModal();
    comparisonGrid.scrollLeft = 0;
    requestAnimationFrame(positionComparison);
  }

  compareButton.addEventListener('click', openComparison);
  clearButton.addEventListener('click', () => { selectedImages.clear(); updateSelection(); });
  comparisonZoom.addEventListener('input', () => zoomComparison(Number(comparisonZoom.value) / 100));
  document.getElementById('reset-comparison').addEventListener('click', resetComparison);
  document.getElementById('close-comparison').addEventListener('click', () => comparison.close());
  comparison.addEventListener('close', () => {
    drag = null;
    comparisonFrames.forEach(releaseFrame);
    comparisonFrames = [];
    comparisonGrid.replaceChildren();
    comparisonOpener?.focus();
  });
  comparison.addEventListener('click', event => {
    if (event.target !== comparison) return;
    const rect = comparison.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom) comparison.close();
  });

  data.characters.forEach(item => {
    const button = element('button', 'character-button', item.name);
    button.type = 'button';
    button.dataset.character = item.id;
    button.addEventListener('click', () => {
      state.character = item.id;
      try { localStorage.setItem('art-review-character', item.id); } catch { /* Storage is optional. */ }
      navigate(item.id);
    });
    document.getElementById('characters').append(button);
  });

  function navigate(group) {
    try { history.replaceState(null, '', `#${group}`); } catch { /* File previews may restrict history. */ }
    renderGallery();
    window.scrollTo({ top: 0, behavior: 'instant' });
  }
  (data.chapters || []).slice().reverse().forEach(item => {
    const option = element('option', '', `${item.name}（${item.resources.length} 项）`);
    option.value = item.id;
    document.getElementById('chapter-picker').append(option);
  });
  document.querySelectorAll('[data-mode]').forEach(button => button.addEventListener('click', () => {
    state.mode = button.dataset.mode;
    navigate(state.mode === 'chapters' ? state.chapter : state.character);
  }));
  document.getElementById('chapter-picker').addEventListener('change', event => {
    state.chapter = event.target.value;
    navigate(state.chapter);
  });
  function moveChapter(offset) {
    const index = data.chapters.findIndex(item => item.id === state.chapter);
    const next = data.chapters[index + offset];
    if (next) { state.chapter = next.id; navigate(next.id); }
  }
  document.getElementById('previous-chapter').addEventListener('click', () => moveChapter(-1));
  document.getElementById('next-chapter').addEventListener('click', () => moveChapter(1));
  document.querySelectorAll('[data-kind]').forEach(button => button.addEventListener('click', () => {
    state.kind = button.dataset.kind;
    renderGallery();
  }));
  document.getElementById('asset-search').addEventListener('input', event => {
    state.query = event.target.value;
    renderGallery();
  });
  function readLocation() {
    const requestedGroup = location.hash.slice(1);
    if (data.chapters?.some(item => item.id === requestedGroup)) {
      state.mode = 'chapters'; state.chapter = requestedGroup;
    } else if (data.characters.some(item => item.id === requestedGroup)) {
      state.mode = 'characters'; state.character = requestedGroup;
    }
  }
  window.addEventListener('hashchange', () => { readLocation(); renderGallery(); });

  function setBackdrop(value) {
    const backdrop = ['checker', 'light', 'dark'].includes(value) ? value : 'checker';
    document.documentElement.dataset.backdrop = backdrop;
    document.querySelectorAll('button[data-backdrop]').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.backdrop === backdrop));
    });
    try { localStorage.setItem('kotomi-review-backdrop', backdrop); } catch { /* Storage is optional. */ }
  }
  document.querySelectorAll('button[data-backdrop]').forEach(button => button.addEventListener('click', () => setBackdrop(button.dataset.backdrop)));
  let savedBackdrop;
  try {
    savedBackdrop = localStorage.getItem('kotomi-review-backdrop');
    const savedCharacter = localStorage.getItem('art-review-character');
    if (data.characters.some(item => item.id === savedCharacter)) state.character = savedCharacter;
  } catch { /* Use the defaults for file previews without storage. */ }
  readLocation();
  setBackdrop(savedBackdrop);
  document.getElementById('close-viewer').addEventListener('click', () => viewer.close());
  viewer.addEventListener('close', () => {
    // Release the last full-size preview when returning to the gallery.
    releaseFrame(viewerStage);
    lastOpener?.focus();
  });
  viewer.addEventListener('click', event => {
    if (event.target !== viewer) return;
    const rect = viewer.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom) viewer.close();
  });
  document.getElementById('previous-version').addEventListener('click', () => moveVersion(-1));
  document.getElementById('next-version').addEventListener('click', () => moveVersion(1));
  versionSelect.addEventListener('change', () => { state.modalIndex = Number(versionSelect.value); renderViewer(); });
  viewer.addEventListener('keydown', event => {
    if (event.target instanceof HTMLSelectElement) return;
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') { event.preventDefault(); moveVersion(event.key === 'ArrowLeft' ? -1 : 1); }
  });
  renderGallery();
})();

(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const art = path => `../assets/art/${path}`;
  const print = name => `../cg-gallery/prints/${name}.webp`;
  // Page-design examples, based on achievement triggers in the original scripts.
  // This preview never reads or writes the native game's save files.
  const achievements = [
    { id: 'prologue', source: 'ACH_PROLOGUE', category: 'school', title: '长长的坡道', person: '故事的开始', icon: 'leaf', image: print('slope'), description: '在这座小镇，\n一个故事从相遇开始。', condition: '读完序章，开启学园篇。' },
    { id: 'nagisa', source: 'ACH_NAGISA', category: 'school', title: '樱花再开时', person: '古河渚', icon: 'flower', image: print('slope'), position: '61% center', description: '一起走过那条长长的坡道。\n从一个人的勇气，到两个人的约定。', condition: '完成古河渚的学园篇故事。' },
    { id: 'fuko', source: 'ACH_FUKO', category: 'school', title: '送给你的星星', person: '伊吹风子', icon: 'star', image: print('classroom'), description: '有些心意，不会因为遗忘而消失。', condition: '完成伊吹风子的故事。' },
    { id: 'kotomi', source: 'ACH_KOTOMI', category: 'school', title: '传到世界尽头', person: '一之濑琴美', icon: 'music', image: print('library'), description: '书页之外，也有一个温柔的世界。\n那封信，终于抵达了这里。', condition: '完成一之濑琴美的故事。' },
    { id: 'kyou', source: 'ACH_KYOU', category: 'school', title: '雨过天晴', person: '藤林杏', icon: 'ribbon', image: art('may13/FGKY06A.png'), description: '穿过迟疑与雨声，\n终于坦率地说出自己的心意。', condition: '完成藤林杏的故事。' },
    { id: 'tomoyo', source: 'ACH_TOMOYO', category: 'school', title: '守护樱花的人', person: '坂上智代', icon: 'flower', image: print('kitchen'), description: '想要守护的，不只是樱花树，\n还有一起走下去的未来。', condition: '完成坂上智代的故事。' },
    { id: 'yukine', source: 'ACH_YUKINE', category: 'school', title: '资料室的温度', person: '宫泽有纪宁', icon: 'cup', image: art('may04-06/FGYK03.png'), description: '热茶、咒语，和愿意倾听的人。\n这里总有为你留着的位置。', condition: '完成宫泽有纪宁的故事。' },
    { id: 'misae', source: 'ACH_MISAE', category: 'school', title: '不会忘记的约定', person: '相乐美佐枝', icon: 'cat', description: '岁月流逝，有些约定仍在原地。', condition: '完成相乐美佐枝的故事。' },
    { id: 'mei', source: 'ACH_MEI', category: 'school', title: '兄妹之间', person: '春原阳平与芽衣', icon: 'home', image: art('april29/FGSB09.png'), description: '即使笨拙，也有想要守护的人。', condition: '完成春原兄妹的故事。' },
    { id: 'kappei', source: 'ACH_KAPPEI', category: 'school', title: '再一次向前', person: '柊胜平', icon: 'leaf', description: '停下脚步之后，\n仍然可以再一次奔向未来。', condition: '完成柊胜平的故事。' },
    { id: 'koumura', source: 'ACH_KOUMURA', category: 'school', title: '最后一堂课', person: '幸村俊夫', icon: 'book', description: '那些曾经被温柔接住的日子，\n会在很久以后，重新想起。', condition: '完成幸村俊夫的故事。' },
    { id: 'ryou', source: 'ACH_RYOU', category: 'school', title: '另一种可能', person: '藤林椋', icon: 'ribbon', description: '牌面之外，未来由自己的心决定。', condition: '完成藤林椋的结局。' },
    { id: 'first-light', source: 'ACH_FIRST_LIGHT', category: 'lights', title: '第一束光', person: '光玉收集', icon: 'light', description: '一个小小的幸福，\n在掌心留下了温暖的光。', condition: '获得第一颗光玉。', progress: 'lights', target: 1 },
    { id: 'all-lights', source: 'ACH_ALL_LIGHTS', category: 'lights', title: '光所归处', person: '光玉收集', icon: 'light', description: '散落在小镇的愿望，\n终于汇成了同一片光。', condition: '集齐十三颗光玉。', progress: 'lights', target: 13 },
    { id: 'true-end', source: 'ACH_TRUE_END', category: 'after', title: '小小的手心', person: 'After Story', icon: 'home', image: art('after67/FGNG17A.png'), description: '所有的相遇与别离，\n终将通向属于这个家的明天。', condition: '抵达 After Story 的真正结局。', secret: true, hint: '继续这座小镇的故事。答案在相遇之后。' },
    { id: 'fuko-master', source: 'ACH_FUKO_MASTER', category: 'special', title: '风子大师', person: '伊吹风子', icon: 'star', image: print('classroom'), description: '关于风子的奇妙观察，\n今天也有了新的发现。', condition: '达成风子大师的特别事件。', secret: true, hint: '和风子一起度过更多有趣的日常。' },
    { id: 'final-weapon', source: 'ACH_TOMOYO_FINAL_WEAPON', category: 'special', title: '最终兵器', person: '坂上智代', icon: 'comet', image: print('kitchen'), description: '这一连串的攻击，\n大概会让春原终生难忘。', condition: '在智代连击事件中达成 64 连击。', secret: true, hint: '某些默契，能让连击持续得更久。' },
    { id: 'bakers', source: 'ACH_FURUKAWA_BAKERS', category: 'special', title: '光荣的古河面包队', person: '棒球篇', icon: 'bread', description: '以古河面包店之名，\n和伙伴们一起拿下这场胜利。', condition: '在棒球篇中赢得比赛。', secret: true, hint: '召集小镇里的伙伴，一起走上球场。' },
    { id: 'gamebook', source: 'ACH_GAMEBOOK', category: 'special', title: '另一本故事书', person: '特别记录', icon: 'book', description: '在故事里，\n读完了另一个故事。', condition: '通关游戏书《这里是心跳☆学园》。', secret: true, hint: '有些支线，藏在日常的意外选择里。' },
    { id: 'jet', source: 'ACH_JET_SAITOU', category: 'special', title: '喷射斋藤', person: '特别记录', icon: 'comet', description: '小镇的日常，\n偶尔也会留下意想不到的传说。', condition: '遇见喷射斋藤。', secret: true, hint: '试着留意那些平时不会做的选择。' },
    { id: 'sunohara', source: 'ACH_SUNOHARA_BADEND', category: 'special', title: '意料之外的结局', person: '春原阳平', icon: 'home', description: '也许，是另一种友情的证明。', condition: '抵达春原的特别结局。', secret: true, hint: '有一段特别的故事，属于身边那位老朋友。' },
    { id: 'complete', source: 'ACH_SCENARIO_CLEAR', category: 'special', title: 'CLANNAD', person: '全部故事', icon: 'light', description: '每一次相遇，都在这里留下了光。\n这座小镇的故事，已经成为你的回忆。', condition: '解锁其他全部 21 项成就。', progress: 'achievements', target: 21 }
  ];
  const categories = [ ['all', '全部'], ['school', '学园篇'], ['after', 'After Story'], ['lights', '光玉'], ['special', '特别记录'] ];
  const byId = new Map(achievements.map(a => [a.id, a]));
  const categoryName = id => categories.find(c => c[0] === id)?.[1] || '';
  const journeyIds = ['prologue', 'nagisa', 'kotomi', 'kyou', 'tomoyo', 'yukine', 'first-light', 'fuko-master'];
  const storageKey = 'clannad-achievements-design-preview-v1';
  const state = { category: 'all', status: 'all', sort: 'story', selected: 'nagisa', scenario: 'journey', unlocked: {}, lights: 5, revealed: new Set() };
  let toastTimer, lastToast, lastRow;
  const compact = () => matchMedia('(max-width:790px)').matches;
  function symbol(name, className = '') {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('aria-hidden', 'true');
    if (className) svg.setAttribute('class', className);
    const use = document.createElementNS(svg.namespaceURI, 'use'); use.setAttribute('href', `#i-${name}`); svg.append(use); return svg;
  }
  function element(tag, className, text) {
    const el = document.createElement(tag); if (className) el.className = className;
    if (text !== undefined) el.textContent = text; return el;
  }
  function save() {
    try { localStorage.setItem(storageKey, JSON.stringify({ scenario: state.scenario, unlocked: state.unlocked, lights: state.lights })); } catch { /* Preview works without browser storage. */ }
  }
  function preset(name, restore = false) {
    state.scenario = ['new', 'journey', 'complete'].includes(name) ? name : 'journey';
    const ids = state.scenario === 'new' ? [] : state.scenario === 'complete' ? achievements.map(a => a.id) : journeyIds;
    state.unlocked = Object.fromEntries(ids.map((id, i) => [id, new Date(Date.UTC(2026, 10, 20 + Math.floor(i / 4), 12, 10 + i)).toISOString()]));
    state.lights = state.scenario === 'new' ? 0 : state.scenario === 'complete' ? 13 : 5;
    state.revealed.clear(); state.category = 'all'; state.status = 'all'; state.selected = state.scenario === 'new' ? 'prologue' : 'nagisa';
    if (!restore) save();
  }
  preset('journey', true);
  try {
    const saved = JSON.parse(localStorage.getItem(storageKey));
    if (saved && ['new', 'journey', 'complete'].includes(saved.scenario)) {
      preset(saved.scenario, true);
      if (saved.unlocked && typeof saved.unlocked === 'object') state.unlocked = Object.fromEntries(Object.entries(saved.unlocked).filter(([id, date]) => byId.has(id) && typeof date === 'string' && Number.isFinite(Date.parse(date))));
      if (Number.isInteger(saved.lights) && saved.lights >= 0 && saved.lights <= 13) state.lights = saved.lights;
    }
  } catch { /* Ignore stale preview preferences. */ }
  const isUnlocked = a => Object.hasOwn(state.unlocked, a.id);
  const conditionCount = a => a.progress === 'achievements' ? achievements.filter(item => item.id !== 'complete' && isUnlocked(item)).length : state.lights;
  const isSecret = a => a.secret && !isUnlocked(a) && !state.revealed.has(a.id);
  const visibleTitle = a => isSecret(a) ? '尚未揭晓的故事' : a.title;
  const dateText = date => new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hour12: false }).format(new Date(date));
  function filtered() {
    const rows = achievements.filter(a => (state.category === 'all' || a.category === state.category) && (state.status === 'all' || (state.status === 'unlocked') === isUnlocked(a)));
    if (state.sort === 'recent') rows.sort((a, b) => (Date.parse(state.unlocked[b.id]) || 0) - (Date.parse(state.unlocked[a.id]) || 0) || achievements.indexOf(a) - achievements.indexOf(b));
    return rows;
  }
  function renderSummary() {
    const count = achievements.filter(isUnlocked).length;
    $('total-unlocked').textContent = count; $('total-count').textContent = achievements.length;
    $('total-progress').max = achievements.length; $('total-progress').value = count;
    $('total-progress').setAttribute('aria-valuetext', `${achievements.length} 项成就，已解锁 ${count} 项`);
    $('progress-note').textContent = count === achievements.length ? '所有相遇，都已成为珍贵的回忆。' : count === 0 ? '从第一场相遇，开始收集故事。' : '还有一些故事，等着与你相遇。';
    // Every light represents one achievement, rather than the spendable story light-orb counter.
    $('light-garden').replaceChildren(...achievements.map((a, i) => {
      const light = element('i', isUnlocked(a) ? 'lit' : '');
      light.style.left = `${13 + ((i * 37) % 77)}%`; light.style.top = `${10 + ((i * 29) % 78)}%`; return light;
    }));
    $('scenario').value = state.scenario;
    $('demo-unlock').disabled = count === achievements.length;
  }
  function renderCategories() {
    $('categories').replaceChildren(...categories.map(([id, name]) => {
      const button = element('button', '', name); button.dataset.category = id;
      button.setAttribute('aria-pressed', String(state.category === id));
      button.addEventListener('click', () => { state.category = id; renderList(true); }); return button;
    }));
  }
  function renderList(resetScroll = false) {
    const rows = filtered(), active = document.activeElement?.closest('.achievement-row')?.dataset.id;
    if (rows.length && !rows.some(a => a.id === state.selected)) state.selected = rows[0].id;
    $('categories').querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.category === state.category)));
    document.querySelectorAll('[data-status]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.status === state.status)));
    const base = achievements.filter(a => state.category === 'all' || a.category === state.category);
    $('collection-count').textContent = `${base.filter(isUnlocked).length} / ${base.length} 已解锁`;
    $('achievement-list').replaceChildren(...rows.map(a => {
      const unlocked = isUnlocked(a), secret = isSecret(a), row = element('button', `achievement-row${unlocked ? '' : ' is-locked'}`);
      row.dataset.id = a.id; row.type = 'button'; row.setAttribute('aria-pressed', String(state.selected === a.id));
      row.setAttribute('aria-controls', 'detail'); row.setAttribute('aria-label', `${visibleTitle(a)}，${unlocked ? '已解锁' : '未解锁'}`);
      const emblem = element('span', `emblem${secret ? ' secret' : ''}`); emblem.setAttribute('aria-hidden', 'true');
      if (unlocked && a.image) { const image = element('img'); image.src = a.image; image.alt = ''; image.loading = 'lazy'; if (a.position) image.style.objectPosition = a.position; emblem.classList.add('has-image'); emblem.append(image); }
      else if (secret) emblem.textContent = '?'; else emblem.append(symbol(a.icon));
      const copy = element('span', 'row-copy'); copy.append(element('span', 'row-title', visibleTitle(a)));
      copy.append(element('span', 'row-caption', secret ? '隐藏成就' : a.progress && !unlocked ? `${a.person}　${Math.min(conditionCount(a), a.target)} / ${a.target}` : a.person));
      const status = element('span', 'row-state'); status.setAttribute('aria-hidden', 'true'); status.append(symbol(unlocked ? 'check' : 'lock', unlocked ? '' : 'lock'));
      row.append(emblem, copy, status);
      row.addEventListener('click', () => select(a.id, true)); return row;
    }));
    $('empty').hidden = rows.length !== 0; $('achievement-list').hidden = rows.length === 0;
    $('empty-description').textContent = state.status === 'unlocked' ? '继续游玩，解锁这一分类里的第一个故事。' : state.status === 'locked' ? '这一分类里的成就都已解锁。可以看看其他故事。' : '换一个分类，看看其他故事。';
    if (resetScroll) $('achievement-list').scrollTop = 0;
    if (active) $('achievement-list').querySelector(`[data-id="${active}"]`)?.focus({ preventScroll: true });
    renderDetail(rows.length ? byId.get(state.selected) : null);
  }
  function renderDetail(a) {
    if (!a) { $('detail').hidden = true; return; }
    $('detail').hidden = false;
    const unlocked = isUnlocked(a), secret = isSecret(a);
    $('detail-category').textContent = categoryName(a.category);
    $('detail-status').replaceChildren(symbol(unlocked ? 'check' : 'lock'), document.createTextNode(unlocked ? '已解锁' : '未解锁'));
    $('detail-title').textContent = visibleTitle(a); $('detail-symbol').replaceChildren(symbol(secret ? 'lock' : a.icon));
    $('detail-description').textContent = secret ? '这个故事还没有揭晓。\n继续游玩，等待一次意外的相遇。' : unlocked ? a.description : '这一段故事，正等待你亲自走过。';
    $('detail-condition').textContent = secret ? a.hint : a.condition;
    $('reveal').hidden = !secret;
    const hasImage = unlocked && Boolean(a.image);
    $('open-memory').hidden = !hasImage; $('locked-memory').hidden = hasImage;
    $('locked-memory').querySelector('use').setAttribute('href', `#i-${unlocked ? a.icon : 'lock'}`);
    $('locked-memory').querySelector('span').textContent = unlocked ? '已经收藏的故事' : '故事尚未揭晓';
    if (hasImage) { $('detail-image').src = a.image; $('detail-image').alt = `${a.person}的纪念画面`; $('detail-image').style.objectPosition = a.position || 'center'; }
    else { $('detail-image').removeAttribute('src'); $('detail-image').alt = ''; }
    $('detail-progress').hidden = !a.progress;
    if (a.progress) {
      const n = Math.min(conditionCount(a), a.target); $('condition-caption').textContent = a.progress === 'achievements' ? '其他成就已解锁' : '已收集光玉'; $('condition-value').textContent = `${n} / ${a.target}`;
      $('condition-progress').max = a.target; $('condition-progress').value = n;
    }
    $('detail-date').textContent = unlocked ? `解锁于 ${dateText(state.unlocked[a.id])}` : '达成条件后自动解锁';
  }
  function select(id, open = false) {
    if (!byId.has(id)) return;
    state.selected = id; lastRow = id;
    $('achievement-list').querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.id === id)));
    renderDetail(byId.get(id));
    if (open && compact()) {
      $('detail').classList.add('open'); $('detail').setAttribute('role', 'dialog'); $('detail').setAttribute('aria-modal', 'true');
      document.body.style.overflow = 'hidden'; $('close-detail').focus();
    }
  }
  function closeDetail() {
    $('detail').classList.remove('open'); $('detail').removeAttribute('role'); $('detail').removeAttribute('aria-modal'); document.body.style.overflow = '';
    if (lastRow) $('achievement-list').querySelector(`[data-id="${lastRow}"]`)?.focus({ preventScroll: true });
  }
  function hideToast() { clearTimeout(toastTimer); $('unlock-toast').hidden = true; }
  function renderAll() {
    if (!state.unlocked.complete && achievements.filter(a => a.id !== 'complete').every(isUnlocked)) {
      state.unlocked.complete = new Date(Math.max(...Object.values(state.unlocked).map(Date.parse))).toISOString(); save();
    }
    renderSummary(); renderList();
  }
  document.querySelectorAll('[data-status]').forEach(b => b.addEventListener('click', () => { state.status = b.dataset.status; renderList(true); }));
  $('sort').addEventListener('change', () => { state.sort = $('sort').value; renderList(true); });
  $('clear-filter').addEventListener('click', () => { state.category = 'all'; state.status = 'all'; renderList(true); });
  $('reveal').addEventListener('click', () => { const a = byId.get(state.selected); if (a) { state.revealed.add(a.id); renderList(); } });
  $('scenario').addEventListener('change', () => { preset($('scenario').value); hideToast(); closeDetail(); renderAll(); });
  $('demo-unlock').addEventListener('click', () => {
    const next = achievements.find(a => a.id !== 'complete' && !isUnlocked(a)); if (!next) return;
    state.unlocked[next.id] = new Date().toISOString();
    if (next.id === 'all-lights') state.lights = 13;
    else if (next.id === 'first-light') state.lights = Math.max(1, state.lights);
    else if (next.category === 'school' && next.id !== 'prologue') state.lights = Math.min(13, state.lights + 1);
    save(); renderAll(); lastToast = next.id; clearTimeout(toastTimer);
    $('toast-title').textContent = next.title; $('toast-symbol').replaceChildren(symbol(next.icon));
    $('unlock-toast').hidden = false; toastTimer = setTimeout(hideToast, 8000);
  });
  $('toast-view').addEventListener('click', () => {
    state.category = 'all'; state.status = 'all'; state.selected = lastToast; renderList(); select(lastToast, true);
    $('achievement-list').querySelector(`[data-id="${lastToast}"]`)?.scrollIntoView({ block: 'nearest' }); hideToast();
  });
  $('close-detail').addEventListener('click', closeDetail);
  $('open-memory').addEventListener('click', () => {
    const a = byId.get(state.selected); if (!a || !isUnlocked(a) || !a.image) return;
    $('memory-image').src = a.image; $('memory-image').alt = `${a.person}的纪念画面`;
    $('memory-caption').textContent = a.title; $('memory-viewer').showModal();
  });
  $('close-viewer').addEventListener('click', () => $('memory-viewer').close());
  $('memory-viewer').addEventListener('click', event => { if (event.target === $('memory-viewer')) $('memory-viewer').close(); });
  $('memory-viewer').addEventListener('close', () => $('memory-image').removeAttribute('src'));
  document.addEventListener('keydown', event => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if ($('memory-viewer').open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      if ($('detail').classList.contains('open')) closeDetail();
      else if (!$('unlock-toast').hidden) hideToast();
      else location.href = '../extras/#achievements';
      return;
    }
    if (['SELECT', 'INPUT', 'TEXTAREA'].includes(event.target.tagName) || $('detail').classList.contains('open')) return;
    if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
      const rows = [...$('achievement-list').querySelectorAll('button')]; if (!rows.length) return;
      event.preventDefault();
      const selected = rows.findIndex(b => b.dataset.id === state.selected), index = (selected + (event.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length;
      const next = rows[index]; select(next.dataset.id); next.focus({ preventScroll: true }); next.scrollIntoView({ block: 'nearest' });
    }
  });
  // A bottom sheet traps focus while open; the desktop pane remains ordinary page content.
  $('detail').addEventListener('keydown', event => {
    if (!compact() || !$('detail').classList.contains('open') || event.key !== 'Tab') return;
    const items = [...$('detail').querySelectorAll('button:not([hidden])')].filter(b => b.getClientRects().length);
    const first = items[0], last = items.at(-1);
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last?.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
  });
  matchMedia('(max-width:790px)').addEventListener('change', () => { if (!compact()) closeDetail(); });
  renderCategories(); renderAll();
})();

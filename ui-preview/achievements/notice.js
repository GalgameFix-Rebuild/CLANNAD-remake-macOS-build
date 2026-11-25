(() => {
  'use strict';

  const scene = document.querySelector('.scene');
  const viewport = document.querySelector('.viewport');
  const notice = document.querySelector('#notice');
  const settings = document.querySelector('#settings');
  const avoidDialogue = document.querySelector('#avoid-dialogue');
  const sceneMode = document.querySelector('#scene-mode');
  const dialogue = document.querySelector('#dialogue');
  const phase = document.querySelector('#phase');
  const phaseValue = document.querySelector('#phase-value');
  const status = document.querySelector('#status');
  const copyStatus = document.querySelector('#copy-status');
  const copyFallback = document.querySelector('#copy-fallback');
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const fields = [...settings.querySelectorAll('input[type=number]')];
  const originalLine = dialogue.textContent;

  const gameWidth = 1280;
  const gameHeight = 720;
  const dialogueTop = 588;
  const lineHeight = 40.5;
  const smooth = value => value * value * (3 - 2 * value);
  const ratio = (time, duration) => duration === 0 ? 1 : Math.min(1, Math.max(0, time / duration));

  let raf = 0;
  let state = 'still';

  function parameters() {
    return Object.fromEntries(fields.map(field => {
      const value = Number.isFinite(field.valueAsNumber) ? field.valueAsNumber : Number(field.defaultValue);
      return [field.id, Math.min(Number(field.max), Math.max(Number(field.min), value))];
    }));
  }

  function phaseAt(progress) {
    const percent = Math.round(progress * 100);
    phase.value = percent;
    phaseValue.value = percent + '%';
  }

  function setStatus(text) {
    if (status.value !== text) status.value = text;
  }

  function topOfNotice(spec) {
    const top = gameHeight - spec.bottom - spec.height;
    if (sceneMode.value === 'clear' || !avoidDialogue.checked) return top;
    const lines = sceneMode.value === 'long' ? 2 : 1;
    const intersectsDialogue = spec.left + spec.width > 100 && spec.left < 1180
      && top < dialogueTop + lines * lineHeight && top + spec.height > dialogueTop;
    return intersectsDialogue ? dialogueTop - 66 - spec.height : top;
  }

  function paint(spec, slide, opacity) {
    notice.hidden = false;
    notice.classList.toggle('compact', spec.width < 145 || spec.height < 47);
    notice.style.width = spec.width + 'px';
    notice.style.height = spec.height + 'px';
    notice.style.left = spec.left - spec.distance * (1 - slide) + 'px';
    notice.style.top = topOfNotice(spec) + 'px';
    notice.style.opacity = opacity;
  }

  function timing(spec, motion = true) {
    const enter = motion ? Math.max(spec.slide, spec.fade) : 0;
    const exitStart = enter + spec.hold;
    return {enter, exitStart, total: exitStart + (motion ? spec.exit : 0)};
  }

  function paintAt(spec, elapsed, clock) {
    const leaving = elapsed >= clock.exitStart
      ? smooth(ratio(elapsed - clock.exitStart, spec.exit)) : 0;
    const slide = smooth(ratio(elapsed, spec.slide)) - leaving;
    const opacity = smooth(ratio(elapsed, spec.fade)) * (1 - leaving);
    paint(spec, slide, opacity);
  }

  function stop() {
    cancelAnimationFrame(raf);
    raf = 0;
  }

  function showStill() {
    const spec = parameters();
    const clock = timing(spec);
    if (state === 'scrub') {
      paintAt(spec, clock.total * Number(phase.value) / 100, clock);
      phaseValue.value = phase.value + '%';
      setStatus('逐帧预览');
    } else {
      paint(spec, 1, 1);
      phaseAt(ratio(clock.enter, clock.total));
      setStatus('已停在显示位置');
    }
  }

  function play() {
    stop();
    state = 'playing';
    const start = performance.now();
    const spec = parameters();
    const motion = !reducedMotion.matches;
    const clock = timing(spec, motion);
    if (motion) paintAt(spec, 0, clock);
    else paint(spec, 1, 1);
    phaseAt(0);
    setStatus(clock.enter > 0 ? '提示入场中' : '提示显示中');

    function step(now) {
      const elapsed = Math.max(0, now - start);
      if (elapsed >= clock.total) {
        notice.hidden = true;
        phaseAt(1);
        state = 'finished';
        raf = 0;
        setStatus('播放结束');
        return;
      }
      if (motion) paintAt(spec, elapsed, clock);
      phaseAt(ratio(elapsed, clock.total));
      setStatus(elapsed < clock.enter ? '提示入场中'
        : elapsed < clock.exitStart ? '提示显示中' : '提示离场中');
      raf = requestAnimationFrame(step);
    }

    raf = requestAnimationFrame(step);
  }

  function showScene() {
    scene.dataset.scene = sceneMode.value;
    dialogue.textContent = sceneMode.value === 'long'
      ? '（我的生活，什么时候才会有改变…）\n今天的上学路，也和往常一样安静。'
      : originalLine;
    if (state === 'still' || state === 'scrub') showStill();
  }

  new ResizeObserver(([entry]) => {
    scene.style.setProperty('--scale', entry.contentRect.width / gameWidth);
  }).observe(viewport);

  document.querySelector('#replay').addEventListener('click', play);
  sceneMode.addEventListener('change', showScene);
  phase.addEventListener('input', () => {
    stop();
    state = 'scrub';
    showStill();
  });
  settings.addEventListener('submit', event => event.preventDefault());
  settings.addEventListener('input', event => {
    if (fields.includes(event.target) || event.target === avoidDialogue) {
      copyStatus.value = '';
      copyFallback.hidden = true;
      if (state !== 'playing') {
        if (state === 'finished') state = 'still';
        showStill();
      }
    }
  });
  document.querySelector('#restore').addEventListener('click', () => {
    settings.reset();
    copyStatus.value = '';
    copyFallback.hidden = true;
    stop();
    state = 'still';
    showStill();
  });
  document.querySelector('#copy').addEventListener('click', async () => {
    const spec = parameters();
    const text = [
      'CLANNAD 成就提示参数（1280×720）',
      `距左边 ${spec.left} px，距底边 ${spec.bottom} px`,
      `宽 ${spec.width} px，高 ${spec.height} px`,
      `解锁时立即开始，向右滑入 ${spec.distance} px，滑入 ${spec.slide} ms，淡入 ${spec.fade} ms`,
      `完整显示 ${spec.hold} ms，向左滑出 ${spec.distance} px，滑出并淡出 ${spec.exit} ms`,
      avoidDialogue.checked ? '避开台词' : '允许盖住台词',
    ].join('\n');

    try {
      await navigator.clipboard.writeText(text);
      copyFallback.hidden = true;
      copyStatus.value = '参数已复制';
    } catch {
      copyFallback.value = text;
      copyFallback.hidden = false;
      copyFallback.select();
      copyStatus.value = '可手动复制下方参数';
    }
  });

  showScene();
})();

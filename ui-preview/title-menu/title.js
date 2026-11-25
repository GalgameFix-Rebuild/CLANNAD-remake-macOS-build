const stage = document.querySelector('.stage');
const menu = document.querySelector('.menu');
const entries = [...menu.querySelectorAll('button, a')];
const styles = document.querySelector('.styles');
const extras = document.getElementById('extras');
let selected = null;

function select(button) {
  if (button === selected) return;
  selected?.removeAttribute('data-active');
  if (selected?.matches('button')) selected.setAttribute('aria-pressed', 'false');
  selected = button;
  selected?.setAttribute('data-active', '');
  if (selected?.matches('button')) selected.setAttribute('aria-pressed', 'true');
}

for (const [row, button] of entries.entries()) {
  const word = button.querySelector('.word');
  const label = word.textContent;
  button.setAttribute('aria-label', label);
  word.setAttribute('aria-hidden', 'true');
  const ink = document.createElement('span');
  ink.className = 'ink';
  ink.textContent = label;
  let order = 0;
  const letters = Array.from(label, char => {
    const glyph = document.createElement('span');
    glyph.className = 'glyph';
    glyph.style.setProperty('--order', order);
    if (char !== ' ') order++;
    glyph.textContent = char;
    return glyph;
  });
  const arc = document.createElement('i');
  arc.className = 'word-arc';
  word.replaceChildren(ink, ...letters, arc);
  button.style.setProperty('--breath-delay', (row * .82 - 2.8) + 's');
  button.addEventListener('pointermove', event => {
    if (event.pointerType !== 'touch') select(button);
  });
  button.addEventListener('pointerleave', event => {
    if (event.pointerType !== 'touch' && selected === button) select(null);
  });
  button.addEventListener('focus', () => select(button));
  button.addEventListener('click', () => select(button));
}

extras.addEventListener('click', () => location.assign('../extras/'));
const returnEntry = entries.find(entry => entry.id && `#${entry.id}` === location.hash);
if (returnEntry) {
  returnEntry.focus({ preventScroll: true });
  select(returnEntry);
}

// Use the typeset advances so lifted letters keep the font's spacing as they grow.
function alignLetters() {
  const range = document.createRange();
  for (const button of entries) {
    const ink = button.querySelector('.ink');
    const bounds = ink.getBoundingClientRect();
    if (!bounds.width) continue;
    const style = getComputedStyle(ink);
    const widthEm = parseFloat(style.width) / parseFloat(style.fontSize);
    const emPerPixel = widthEm / bounds.width;
    let start = 0;
    let end = 0;
    button.querySelectorAll('.glyph').forEach((glyph, index) => {
      range.setStart(ink.firstChild, index + 1);
      range.collapse(true);
      start = end;
      end = (range.getBoundingClientRect().left - bounds.left) * emPerPixel;
      const advance = end - start;
      glyph.style.setProperty('--advance', advance + 'em');
      glyph.style.setProperty('--center-offset', (start + advance / 2 - widthEm / 2) + 'em');
      glyph.style.setProperty('--wave-position', start);
    });
    button.style.setProperty('--wave-end', start);
  }
}
alignLetters();
document.fonts.ready.then(alignLetters);
new ResizeObserver(alignLetters).observe(menu);

menu.addEventListener('pointerleave', event => {
  if (event.pointerType !== 'touch') select(null);
});
menu.addEventListener('focusout', event => {
  if (!menu.contains(event.relatedTarget)) select(null);
});

styles.addEventListener('change', event => {
  select(null);
  const mode = event.target.value;
  stage.dataset.style = mode === 'original' ? 'original' : 'sidelight';
  stage.dataset.breath = mode;
});
document.addEventListener('keydown', event => {
  if (styles.contains(event.target) || event.altKey || event.ctrlKey || event.metaKey) return;
  const index = entries.indexOf(selected);
  let next;
  switch (event.key) {
    case 'ArrowDown': next = (index + 1) % entries.length; break;
    case 'ArrowUp': next = index <= 0 ? entries.length - 1 : index - 1; break;
    case 'Home': next = 0; break;
    case 'End': next = entries.length - 1; break;
    default: return;
  }
  event.preventDefault();
  entries[next].focus({ preventScroll: true });
  select(entries[next]);
});

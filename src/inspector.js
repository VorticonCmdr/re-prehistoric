import { extension, readLbm, readMat, readVoc, wavFile } from './formats.js';
import { MusicPlayer, readMidi } from './music.js';
import { embeddedView } from './embedded-view.js';
import { category, paletteFor, sizeText } from './catalog.js';
import { $, action, make, icon, download, savePng, canvasFor, toast, copyText, rgbHex } from './ui.js';

const player = new MusicPlayer();
const detail = $('#detail');
let cleanup = [], volume = 0.5;
export function clearPreview() {
  player.stop();
  cleanup.forEach(dispose => dispose());
  cleanup = [];
}

function note(message) {
  const hint = make('p', undefined, 'note');
  hint.append(icon('info'), message);
  return hint;
}

function exportButton(items) {
  const menu = make('div', undefined, 'menu');
  menu.id = 'exports';
  menu.popover = 'auto';
  const trigger = action('Export', 'download', () => menu.togglePopover(), true);
  trigger.classList.add('export');
  trigger.append(icon('down'));
  trigger.setAttribute('aria-expanded', 'false');
  trigger.setAttribute('aria-controls', menu.id);
  for (const [label, glyph, run] of items) {
    menu.append(action(label, glyph, () => { menu.hidePopover(); run(); }, true));
  }
  menu.onbeforetoggle = event => {
    const bounds = trigger.getBoundingClientRect();
    menu.style.top = bounds.bottom + 6 + 'px';
    menu.style.right = innerWidth - bounds.right + 'px';
    trigger.setAttribute('aria-expanded', event.newState === 'open');
  };
  menu.ontoggle = event => {
    if (event.newState === 'open') menu.firstChild.focus();
    else if (document.activeElement === document.body) trigger.focus();
  };
  return [trigger, menu];
}

export function inspect(asset, assets, move) {
  const focus = detail.contains(document.activeElement) && document.activeElement.getAttribute('aria-label');
  clearPreview();
  const ext = extension(asset.name);
  const title = make('div', undefined, 'title');
  const name = make('h2', asset.name);
  name.title = asset.name;
  name.setAttribute('aria-live', 'polite');
  const info = make('div', undefined, asset.summary ? 'info record-info' : 'info');
  const file = make('span', asset.archive);
  file.prepend(icon('box'));
  const size = make('span', asset.summary || sizeText(asset.data.length));
  if (asset.stored) size.title = sizeText(asset.stored.length) + ' stored · ' + sizeText(asset.data.length) + ' decoded';
  info.append(file, size);
  title.append(name, info);
  const nav = make('div', undefined, 'nav');
  const prev = action('Previous asset', 'prev', () => move(-1));
  const next = action('Next asset', 'next', () => move(1));
  nav.append(prev, next);
  const head = make('div', undefined, 'filebar');
  head.append(title, nav);
  const body = make('div', undefined, 'preview');
  detail.replaceChildren(head, body);
  const items = asset.data ? [['Decoded file (.' + ext.toLowerCase() + ')', 'file', () => download(asset.data, asset.name)]] : [];
  if (asset.compressed) items.push(['Stored bytes · ' + sizeText(asset.stored.length), 'box',
    () => download(asset.stored, asset.name + '.packed')]);
  const meta = text => info.append(make('span', text));
  try {
    if (asset.record) {
      body.append(embeddedView(asset, items, cleanup));
      if (ext === 'DUR') body.append(terrainLink(asset));
    } else if (ext === 'PC1') {
      const image = readLbm(asset.data);
      const canvas = canvasFor(image);
      meta(image.kind.trim());
      items.unshift(['Image (.png)', 'image', () => savePng(canvas, asset.name.slice(0, -4))]);
      const palette = paletteBar(image.palette);
      body.append(imageView(canvas, asset.name, image, palette), palette);
    } else if (ext === 'MAT') {
      const font = asset.name.toUpperCase() === 'CHARSET1.MAT';
      const palette = paletteFor(asset, assets);
      const images = readMat(asset.data, palette.colors, font);
      meta(images.length + (font ? ' glyphs' : ' sprites'));
      body.append(sheet(asset, images, font, palette.name));
    } else if (ext === 'MDI') {
      const midi = readMidi(asset.data);
      const buzzer = /BUZ\.MDI$/i.test(asset.name);
      meta(midi.events.length + ' events');
      body.append(musicView(midi, buzzer));
    } else if (ext === 'VOC') {
      const sound = readVoc(asset.data);
      const wav = wavFile(sound);
      const stem = asset.name.slice(0, -4);
      const audio = make('audio');
      audio.controls = true;
      audio.src = URL.createObjectURL(new Blob([wav], { type: 'audio/wav' }));
      cleanup.push(() => { audio.pause(); URL.revokeObjectURL(audio.src); });
      items.unshift(['Audio (.wav)', 'sound', () => download(wav, stem + '.wav', 'audio/wav')]);
      meta(Math.round(sound.rate) + ' Hz');
      const panel = make('div', undefined, 'audio-panel');
      const length = sound.samples.length;
      const peaks = new Float32Array(200);
      sound.samples.forEach((value, i) => {
        const j = Math.floor(i * peaks.length / length);
        peaks[j] = Math.max(peaks[j], Math.abs(value));
      });
      const plot = waveform(peaks);
      audio.ontimeupdate = () => plot.style.setProperty('--played', (audio.currentTime / audio.duration * 100 || 0) + '%');
      panel.append(make('h3', 'Sound effect'), plot, audio, make('small',
        (sound.channels === 1 ? 'Mono' : sound.channels === 2 ? 'Stereo' : sound.channels + ' channels') + ' · ' + (length / sound.channels / sound.rate).toFixed(2) + ' seconds'));
      body.append(panel);
    } else {
      meta(category(ext)[0] === 'Terrain' ? 'Terrain' : 'Binary');
      body.append(rawView(asset));
    }
  } catch (error) {
    body.append(note('Preview unavailable. ' + error.message + '. You can still export the file.'));
  }
  head.append(...exportButton(items));
  let firstRender = true;
  return (index, length) => {
    prev.disabled = index === 0;
    next.disabled = index === length - 1;
    if (firstRender && (focus === 'Next asset' || focus === 'Previous asset')) {
      const target = focus === 'Next asset' ? next : prev;
      (target.disabled ? (target === next ? prev : next) : target).focus({ preventScroll: true });
    }
    firstRender = false;
  };
}

export function imageView(canvas, label, image, palette = null) {
  const frame = make('div', undefined, 'image-frame');
  const stage = make('div', undefined, 'stage');
  const art = make('div', undefined, 'art');
  canvas.setAttribute('aria-label', label);
  art.append(canvas);
  stage.append(art);
  const tools = make('div', undefined, 'tools');
  const dims = make('span', canvas.width + ' × ' + canvas.height + ' px', 'dimensions');
  const middle = make('div', undefined, 'zoom-controls');
  const right = make('div', undefined, 'display-controls');
  let scale = null, fit, actual, drag;
  const minus = action('Zoom out', 'minus', () => zoom(-1));
  const plus = action('Zoom in', 'plus', () => zoom(1));
  const value = make('button', '', 'percent');
  value.title = 'Actual size (100%)';
  value.onclick = () => { scale = 1; resize(); };
  const reset = action('Fit to view', 'fit', () => { scale = null; resize(); });
  const grid = action('Toggle pixel grid', 'grid', () => {
    grid.setAttribute('aria-pressed', art.classList.toggle('grid'));
    if (art.classList.contains('grid') && actual < 4) { scale = 4; resize(); }
  });
  grid.setAttribute('aria-pressed', 'false');
  const expand = action('Expand preview', 'expand', () => {
    const expanded = frame.classList.toggle('expanded');
    for (const sibling of document.querySelectorAll('.masthead, #status, #browser, .filebar, .mobile-bar, #strip, .palette, .stage-list, .rooms, .level-controls')) {
      sibling.inert = expanded || (sibling.id === 'browser' && matchMedia('(max-width: 760px)').matches);
    }
    expand.replaceChildren(icon(expanded ? 'shrink' : 'expand'));
    expand.title = expanded ? 'Exit expanded view (Esc)' : 'Expand preview';
    expand.setAttribute('aria-label', expand.title);
    scale = null;
    resize();
  });
  function escape(event) {
    if (event.key === 'Escape' && frame.classList.contains('expanded')) expand.click();
  }
  window.addEventListener('keydown', escape);
  middle.append(minus, value, plus, reset);
  right.append(grid, expand);
  tools.append(dims, middle, right);
  frame.append(stage, tools);

  function zoom(direction) {
    const levels = [...new Set([0.25, 0.5, 1, 1.5, 2, 3, 4, 6, 8, 12, 16, fit])].sort((a, b) => a - b);
    scale = direction > 0 ? levels.find(z => z > actual + 0.01) : levels.findLast(z => z < actual - 0.01);
    if (scale === fit) scale = null;
    resize();
  }
  function resize() {
    const width = stage.clientWidth, height = stage.clientHeight;
    if (!width || !height) return;
    const inset = Math.min(40, width * 0.075, height * 0.07);
    fit = Math.max(0.01, Math.min(16, (width - inset) / canvas.width, (height - inset) / canvas.height));
    if (fit >= 1 && fit % 1 < 0.08) fit = Math.floor(fit);
    const centerX = (stage.scrollLeft + width / 2) / stage.scrollWidth;
    const centerY = (stage.scrollTop + height / 2) / stage.scrollHeight;
    actual = scale ?? fit;
    art.style.width = Math.round(canvas.width * actual) + 'px';
    art.style.height = Math.round(canvas.height * actual) + 'px';
    art.style.setProperty('--pixel', actual + 'px');
    if (actual < 4) {
      art.classList.remove('grid');
      grid.setAttribute('aria-pressed', 'false');
    }
    value.textContent = Math.round(actual * 100) + '%';
    reset.setAttribute('aria-pressed', scale === null);
    plus.disabled = actual >= 16;
    minus.disabled = actual <= Math.min(fit, 0.25) + 0.01;
    stage.classList.toggle('zoomed', stage.scrollWidth > width || stage.scrollHeight > height);
    stage.scrollLeft = centerX * stage.scrollWidth - width / 2;
    stage.scrollTop = centerY * stage.scrollHeight - height / 2;
  }
  stage.onpointerdown = e => {
    if (!stage.classList.contains('zoomed') || e.pointerType === 'touch') return;
    drag = [e.clientX + stage.scrollLeft, e.clientY + stage.scrollTop];
    stage.setPointerCapture(e.pointerId);
  };
  stage.onpointermove = e => {
    if (!drag) return;
    stage.scrollLeft = drag[0] - e.clientX;
    stage.scrollTop = drag[1] - e.clientY;
  };
  stage.onlostpointercapture = () => { drag = null; };
  canvas.ondblclick = () => { scale = scale === null ? Math.min(16, fit * 2) : null; resize(); };
  // Read the original pixels even when the displayed canvas is scaled or panned.
  const dimensions = dims.textContent;
  const swatch = make('i');
  const chips = palette ? [...palette.querySelectorAll('button')] : [];
  let sampled;
  canvas.onpointermove = event => {
    if (event.pointerType === 'touch' || drag || frame.classList.contains('expanded') && innerWidth < 500) return;
    const rect = canvas.getBoundingClientRect();
    const x = Math.floor((event.clientX - rect.left) * image.width / rect.width);
    const y = Math.floor((event.clientY - rect.top) * image.height / rect.height);
    if (x < 0 || y < 0 || x >= image.width || y >= image.height) return;
    const offset = (y * image.width + x) * 4;
    const color = rgbHex(image.rgba.subarray(offset, offset + 3));
    swatch.style.background = color;
    dims.replaceChildren(swatch, color + (innerWidth > 960 ? '  (' + x + ', ' + y + ')' : ''));
    sampled?.classList.remove('sampled');
    sampled = chips.find(chip => chip.dataset.hex === color);
    sampled?.classList.add('sampled');
  };
  canvas.onpointerleave = () => {
    dims.textContent = dimensions;
    sampled?.classList.remove('sampled');
  };
  const observer = new ResizeObserver(resize);
  observer.observe(stage);
  cleanup.push(() => {
    if (frame.classList.contains('expanded')) expand.click();
    observer.disconnect();
    window.removeEventListener('keydown', escape);
  });
  return frame;
}

function paletteBar(colors) {
  const bar = make('div', undefined, 'palette');
  const label = make('h3');
  label.append(icon('palette'), 'Palette', make('span', colors.length));
  const chips = make('div', undefined, 'chips');
  colors.forEach((rgb, i) => {
    const hex = rgbHex(rgb);
    const chip = make('button');
    chip.style.background = hex;
    chip.title = i + ' · ' + hex + ' · Click to copy';
    chip.setAttribute('aria-label', 'Copy color ' + i + ' ' + hex);
    chip.dataset.hex = hex;
    chip.onclick = () => copyText(hex, chip, 'Copied ' + hex);
    chips.append(chip);
  });
  bar.append(label, chips);
  return bar;
}

function sheet(asset, images, font, palette) {
  const panel = make('div', undefined, 'sheet');
  const controls = make('div', undefined, 'sheet-tools');
  const scale = make('select');
  scale.setAttribute('aria-label', 'Sprite scale');
  [1, 2, 3, 4].forEach(n => scale.append(new Option(n + '×', n)));
  scale.value = font ? '4' : '2';
  const label = make('label', 'Scale ');
  label.append(scale);
  controls.append(label, note(font ? 'Monochrome glyphs' : 'Palette inferred from ' + palette + '. Colors may vary.'));
  const gallery = make('div', undefined, 'gallery');
  if (!images.length) gallery.append(note('This sheet contains no sprites.'));
  const dialog = make('dialog');
  const close = action('Close sprite', 'close', () => dialog.close());
  function show(index) {
    const image = images[index];
    const title = make('h2', (font ? 'Glyph #' : 'Sprite #') + index);
    const canvas = canvasFor(image);
    const preview = make('div', undefined, 'checker');
    preview.append(canvas);
    const save = action('Save PNG', 'download', () => savePng(canvas, asset.name + '-' + index), true);
    save.classList.add('primary');
    const prev = action('Previous sprite', 'prev', () => show(index - 1));
    const next = action('Next sprite', 'next', () => show(index + 1));
    prev.disabled = !index;
    next.disabled = index === images.length - 1;
    const nav = make('div', undefined, 'row');
    nav.append(prev, next, make('small', image.width + ' × ' + image.height + ' px'), save);
    dialog.replaceChildren(title, close, preview, nav);
    dialog.onkeydown = e => {
      if (e.key === 'ArrowLeft') prev.click();
      if (e.key === 'ArrowRight') next.click();
    };
    if (!dialog.open) dialog.showModal();
  }
  images.forEach((image, i) => {
    const tile = make('button', undefined, 'tile');
    const canvas = canvasFor(image);
    const picture = make('div', undefined, 'checker');
    picture.append(canvas);
    tile.append(picture, make('span', '#' + i + ' · ' + image.width + ' × ' + image.height));
    tile.title = 'Inspect sprite and save PNG';
    tile.onclick = () => show(i);
    gallery.append(tile);
  });
  scale.onchange = () => gallery.style.setProperty('--scale', scale.value);
  scale.onchange();
  panel.append(controls, gallery, dialog);
  return panel;
}

function waveform(peaks) {
  const plot = make('div', undefined, 'plot');
  const max = Math.max(0.001, ...peaks);
  plot.style.setProperty('--columns', peaks.length);
  for (const [index, peak] of peaks.entries()) {
    const bar = make('i');
    bar.style.setProperty('--offset', (index / peaks.length * 100) + '%');
    bar.style.height = Math.max(1, peak / max * 100) + '%';
    plot.append(bar);
  }
  return plot;
}

function musicView(midi, buzzer) {
  const panel = make('div', undefined, 'audio-panel');
  const controls = make('div', undefined, 'row');
  const peaks = new Float32Array(160);
  for (const e of midi.events) {
    if (e.type === 9 && e.b) {
      const bucket = Math.min(peaks.length - 1, Math.floor(e.time * peaks.length / (midi.duration || 1)));
      peaks[bucket] += e.b;
    }
  }
  const plot = waveform(peaks);
  plot.title = 'Note activity over time';
  const time = make('output');
  const slider = make('input');
  slider.type = 'range';
  slider.min = 0;
  slider.max = 1;
  slider.step = 0.05;
  slider.value = volume;
  slider.setAttribute('aria-label', 'Volume');
  slider.oninput = () => { volume = Number(slider.value); player.setVolume(volume); };
  let playing = false, tick;
  const progress = seconds => {
    time.textContent = seconds.toFixed(1) + ' / ' + midi.duration.toFixed(1) + ' s';
    plot.style.setProperty('--played', (seconds / midi.duration * 100 || 0) + '%');
  };
  const button = action('Play', 'play', async () => {
    if (playing) { player.stop(); stop(); return; }
    button.disabled = true;
    try {
      await player.play(midi, buzzer, volume, stop);
      if (!button.isConnected) return;
      playing = true;
      button.replaceChildren(icon('stop'), 'Stop');
      button.setAttribute('aria-label', 'Stop');
      button.title = 'Stop';
      const start = player.context.currentTime;
      tick = setInterval(() => progress(Math.min(midi.duration, player.context.currentTime - start)), 80);
    } catch (error) {
      player.stop();
      toast('Playback failed. ' + error.message);
    } finally { button.disabled = false; }
  }, true);
  function stop() {
    clearInterval(tick);
    playing = false;
    progress(0);
    button.replaceChildren(icon('play'), 'Play');
    button.setAttribute('aria-label', 'Play');
    button.title = 'Play';
  }
  button.classList.add('primary');
  cleanup.push(stop);
  progress(0);
  controls.append(button, time, icon('volume'), slider);
  panel.append(make('h3', buzzer ? 'PC speaker' : 'FM music'), plot, controls,
    make('small', midi.division + ' ticks per quarter note'),
    note(buzzer ? 'Square-wave preview of the PC speaker track.' :
      'FM preview approximates the original OPL instruments, envelopes and rhythm effects.'));
  return panel;
}

function terrainLink(asset) {
  const link = action('View assembled level', 'map', () => {
    const resource = asset.name.match(/^level([1357])\.dur$/i)?.[1];
    document.dispatchEvent(new CustomEvent('show-level', { detail: { 1: 1, 3: 5, 5: 3, 7: 7 }[resource] }));
  }, true);
  link.classList.add('terrain-link');
  return link;
}

function rawView(asset) {
  const panel = make('div', undefined, 'raw');
  if (extension(asset.name) === 'DUR') panel.append(terrainLink(asset));
  panel.append(note('Hex preview of the decoded file. Export for the complete data.'));
  if (['BAT', 'BA1'].includes(extension(asset.name))) {
    panel.append(make('pre', new TextDecoder().decode(asset.data.subarray(0, 4096))));
  }
  const rows = [];
  for (let p = 0; p < Math.min(asset.data.length, 4096); p += 16) {
    const bytes = asset.data.subarray(p, p + 16);
    const hex = [...bytes].map(b => b.toString(16).padStart(2, '0')).join(' ');
    const text = [...bytes].map(b => b >= 32 && b < 127 ? String.fromCharCode(b) : '.').join('');
    rows.push(p.toString(16).padStart(6, '0') + '  ' + hex.padEnd(47) + '  ' + text);
  }
  panel.append(make('pre', rows.join('\n')));
  if (asset.data.length > 4096) panel.append(make('small', 'Showing the first 4096 bytes.'));
  return panel;
}

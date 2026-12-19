import { extension, readArchive, readLbm, readMat } from './formats.js';
import { browse, types, typeOf, category, paletteFor, sizeText } from './catalog.js';
import { $, brand, make, icon, action, canvasFor } from './ui.js';
import { inspect, clearPreview } from './inspector.js';
import { resetLevels, showLevels } from './levels.js';
import symbols from '../rebuild/symbols.txt?raw';
import wasmURL from './generated/prehistorik.wasm?url';
import { verify, createAtlas } from './runtime.js';
import { readEmbedded, diskPrompts, readTerrain } from './embedded.js';
import { spriteBank, composeFrames } from './frames.js';

const quick = { ANIM: 'animations', ENEMY: 'enemies', PAL: 'palettes', TEXT: 'text' };
const local = import.meta.env.DEV || import.meta.env.MODE === 'lan';
const originals = ['FILESA.VGA', 'FILESB.VGA', 'FILESA.CUR', 'FILESB.CUR', 'HISTORIK.EXE'];
const extras = ['CT-VOICE.DRV', 'GRAWAGA.CFG', 'CRAWAGA.CFG', 'run.bat', 'Prehistorik (1991).ba1',
  'mt32/GRAWAGA.CFG', 'sb16/CRAWAGA.CFG'];
const mobile = matchMedia('(max-width: 760px)');
const list = $('#list'), search = $('#search'), format = $('#filter'), source = $('#source');
let assets = [], results = [], selected, alphabetical = false, loading = false;
let thumbnails = new WeakMap();
let updateNavigation;
let gameFiles = new Map();

function setMode(levels, target) {
  drawer(false);
  if (levels !== (location.hash === '#levels')) {
    const hash = levels ? '#levels' : quick[format.value] ? '#' + quick[format.value] : '';
    history.replaceState(null, '', location.pathname + location.search + hash);
  }
  clearPreview();
  $('#levels').hidden = !levels;
  $('#assets-mode').setAttribute('aria-pressed', !levels);
  $('#levels-mode').setAttribute('aria-pressed', levels);
  $('#browser').hidden = $('#workspace').hidden = levels;
  $('main').hidden = !levels && !assets.length;
  $('#start').hidden = levels || assets.length > 0;
  if (levels) showLevels(gameFiles, target);
  else if (assets.length) {
    if (selected) {
      const index = results.indexOf(selected);
      selected = null;
      choose(index);
    } else render();
  }
}

function status(message = '') {
  $('#status span').textContent = message;
  $('#status').hidden = !message;
}

async function readFile(file) {
  let name, bytes;
  if (typeof file === 'string') {
    name = file;
    const url = import.meta.env.BASE_URL + 'game/' + name.split('/').map(encodeURIComponent).join('/');
    const response = await fetch(url);
    if (!response.ok || response.headers.get('Content-Type')?.includes('text/html')) {
      throw new Error('File unavailable');
    }
    bytes = new Uint8Array(await response.arrayBuffer());
  } else {
    name = file.name;
    bytes = new Uint8Array(await file.arrayBuffer());
  }
  const entries = ['CUR', 'VGA'].includes(extension(name)) ? readArchive(bytes, name) :
    [{ name: name.split('/').at(-1), archive: name, stored: bytes, data: bytes, compressed: false }];
  return { entries, bytes, name: name.toUpperCase() };
}

async function expandCollection(entries, files, graphics, errors) {
  let atlas, bank;
  if (files.has('HISTORIK.EXE')) {
    try {
      const complete = originals.every(name => files.has(name));
      const module = complete || !globalThis.crypto?.subtle ? await WebAssembly.compileStreaming(fetch(wasmURL)) : null;
      await verify(files, module, ['HISTORIK.EXE']);
      entries.push(...readEmbedded(files.get('HISTORIK.EXE'), symbols));
      if (complete) {
        atlas = await createAtlas(module, files);
        bank = spriteBank(atlas, graphics);
      }
    } catch (error) {
      errors.push(error.message + ' · Some game data is unavailable.');
    }
  }
  for (const asset of entries) {
    try {
      if (asset.name.toUpperCase() === 'JUMBO.EXE') {
        const lines = diskPrompts(asset.data);
        asset.record = { symbol: 'JUMBO.EXE', source: 'files.c · loadStringPool / diskPrompt', lines };
        asset.type = 'TEXT';
        asset.summary = 'Disk prompts · 15 strings';
      } else if (extension(asset.name) === 'DUR') {
        asset.record = { symbol: asset.name, source: 'terrain.c', rows: readTerrain(asset.data),
          headers: ['Element', 'Run 1', 'Run 2', 'Run 3', 'Run 4', 'End marker'],
          description: 'Runs store X, Y and width. A −1 X ends the list. Slots without a sentinel are limited to four runs here.' };
      }
    } catch (error) { errors.push(asset.name + ' · ' + error.message); }
    const r = asset.record;
    if (!r) continue;
    if (r.frames) asset.bank = bank;
    asset.keywords = [r.symbol, r.source, r.description, r.lines?.map(l => l.label + ' ' + l.text).join(' '),
      r.stages?.map(n => 'Level ' + n).join(' '), Object.values(r.files || {}).join(' '),
      r.sheets?.join(' '), r.rows?.flat().join(' '), Object.keys(r.spec || {}).join(' ')].join(' ');
  }
  return atlas;
}

async function load(files) {
  if (!files.length || loading) return;
  loading = true;
  document.body.classList.add('loading');
  status();
  try {
    const batches = await Promise.allSettled(files.map(readFile));
    const next = [], errors = [], originalsByName = new Map(), batchesByName = new Map();
    batches.forEach((batch, i) => {
      if (batch.status === 'fulfilled') {
        const { entries, name, bytes } = batch.value;
        next.push(...entries);
        if (originals.includes(name)) {
          originalsByName.set(name, bytes);
          batchesByName.set(name, entries);
        }
      } else if (!extras.includes(files[i])) errors.push((files[i].name || files[i]) + ' — ' + batch.reason.message);
    });
    const graphics = ['FILESA.VGA', 'FILESB.VGA'].flatMap(name => batchesByName.get(name) || []);
    const atlas = await expandCollection(next, originalsByName, graphics, errors);
    if (errors.length && (next.length || typeof files[0] !== 'string')) status(errors.join(' • '));
    if (!next.length) {
      if (!errors.length || typeof files[0] === 'string') status('No assets found. Choose your original .CUR and .VGA files.');
      return;
    }
    // Only replace the current collection after at least one file succeeded.
    const levels = !$('#levels').hidden;
    clearPreview();
    resetLevels(atlas);
    gameFiles = originalsByName;
    assets = next;
    thumbnails = new WeakMap();
    const sources = [...new Set(assets.map(a => a.archive))];
    const extensions = [...new Set(assets.map(typeOf))];
    const shortcuts = $('#shortcuts');
    shortcuts.replaceChildren();
    for (const key of Object.keys(quick)) {
      if (!extensions.includes(key)) continue;
      const button = action(types[key][0], types[key][1], () => {
        search.value = source.value = '';
        format.value = format.value === key ? '' : key;
        render();
      }, true);
      button.dataset.key = key;
      shortcuts.append(button);
    }
    shortcuts.hidden = !shortcuts.childElementCount;
    const virtual = new Set(assets.map(a => a.type));
    format.replaceChildren(new Option('All types', ''), ...extensions.sort().map(ext =>
      new Option(virtual.has(ext) ? types[ext][0] : types[ext] ? types[ext][0] + ' (' + ext + ')' : ext, ext)));
    source.replaceChildren(new Option('All sources', ''), ...sources.sort().map(name => new Option(name, name)));
    $('#summary').textContent = sources.length + (sources.length === 1 ? ' file loaded' : ' files loaded');
    $('#start').hidden = true;
    $('main').hidden = false;
    reset();
    if (levels) setMode(true);
    else drawer(false);
  } finally {
    loading = false;
    document.body.classList.remove('loading');
  }
}

function thumbnail(a) {
  const box = make('span', undefined, 'thumb');
  const ext = typeOf(a);
  box.dataset.type = ext;
  if (!thumbnails.has(a)) {
    // Retain a small bitmap per entry. Animation sheets share the verified bank.
    let thumb;
    try {
      let image;
      if (a.bank) {
        const sheet = a.bank(a.record, a.record.stages[0]);
        image = composeFrames(a.record, sheet)[0];
      }
      if (a.record?.colors) {
        thumb = make('canvas');
        thumb.width = 64;
        thumb.height = 40;
        const ctx = thumb.getContext('2d');
        a.record.colors.forEach(({ rgb }, i) => {
          ctx.fillStyle = 'rgb(' + rgb.join(',') + ')';
          ctx.fillRect(i % 4 * 16, Math.floor(i / 4) * 10, 16, 10);
        });
      }
      if (ext === 'PC1') image = readLbm(a.data);
      if (ext === 'MAT') {
        const font = a.name.toUpperCase() === 'CHARSET1.MAT';
        const images = readMat(a.data, paletteFor(a, assets).colors, font);
        image = images[font ? 33 : 0] || images[0];
      }
      if (image) {
        thumb = make('canvas');
        const ratio = Math.min(128 / image.width, 80 / image.height);
        thumb.width = Math.max(1, Math.round(image.width * ratio));
        thumb.height = Math.max(1, Math.round(image.height * ratio));
        const full = canvasFor(image);
        thumb.getContext('2d').imageSmoothingEnabled = !a.bank;
        thumb.getContext('2d').drawImage(full, 0, 0, thumb.width, thumb.height);
      }
    } catch { /* The inspector explains decoding errors and still offers download. */ }
    thumbnails.set(a, thumb);
  }
  const image = thumbnails.get(a);
  if (image) {
    const copy = make('canvas');
    copy.width = image.width;
    copy.height = image.height;
    copy.getContext('2d').drawImage(image, 0, 0);
    box.append(copy);
  } else box.append(icon(category(ext)[1]));
  return box;
}

function assetButton(a, index, compact = false) {
  const button = make('button', undefined, 'asset');
  button.title = a.name + ' · ' + a.archive;
  button.dataset.index = index;
  button.append(thumbnail(a));
  if (compact) button.setAttribute('aria-label', button.title);
  else {
    const lines = make('span', undefined, 'lines');
    lines.append(make('strong', a.name), make('small', a.summary || a.archive + ' · ' + sizeText(a.data.length)));
    button.append(lines, icon('next'));
  }
  button.onclick = () => {
    choose(index);
    drawer(false);
  };
  return button;
}

function choose(index, focus = false) {
  const asset = results[index];
  if (!asset) return;
  const previous = list.querySelector('[aria-current]');
  previous?.removeAttribute('aria-current');
  if (previous) previous.tabIndex = -1;
  const current = list.querySelector('[data-index="' + index + '"]');
  current.setAttribute('aria-current', 'true');
  current.tabIndex = 0;
  current.scrollIntoView({ block: 'nearest' });
  if (focus) current.focus({ preventScroll: true });
  $('#index').textContent = (index + 1) + ' of ' + results.length;
  if (selected !== asset) {
    selected = asset;
    updateNavigation = inspect(asset, assets, move);
  }
  updateNavigation(index, results.length);
  renderStrip();
}

function renderStrip() {
  const strip = $('#strip');
  strip.replaceChildren();
  if (!mobile.matches) return;
  results.forEach((asset, index) => {
    const button = assetButton(asset, index, true);
    if (asset === selected) button.setAttribute('aria-current', 'true');
    strip.append(button);
  });
  strip.querySelector('[aria-current]')?.scrollIntoView({ inline: 'center', block: 'nearest' });
}

function move(delta) {
  const index = results.indexOf(selected);
  if (index >= 0) choose(index + delta, list.contains(document.activeElement));
}

function reset() {
  search.value = format.value = source.value = '';
  const key = Object.keys(quick).find(k => '#' + quick[k] === location.hash);
  if (key && assets.some(a => a.type === key)) format.value = key;
  render();
}

function render() {
  for (const button of $('#shortcuts').children) {
    button.setAttribute('aria-pressed', button.dataset.key === format.value);
  }
  if ($('#levels').hidden) {
    const hash = quick[format.value] ? '#' + quick[format.value] : '';
    if (hash !== location.hash) history.replaceState(null, '', location.pathname + location.search + hash);
  }
  results = browse(assets, search.value, format.value, source.value, alphabetical);
  $('#count').textContent = results.length === assets.length ? assets.length : results.length + ' / ' + assets.length;
  const rows = document.createDocumentFragment();
  let group;
  results.forEach((asset, index) => {
    const [label, glyph] = category(typeOf(asset));
    if (!alphabetical && group !== label) {
      group = label;
      const title = make('h3');
      title.append(icon(glyph), label, make('span', results.filter(a => category(typeOf(a))[0] === label).length));
      rows.append(title);
    }
    const button = assetButton(asset, index);
    button.tabIndex = -1;
    rows.append(button);
  });
  list.replaceChildren(rows);
  list.scrollTop = 0;
  if (results.length) choose(Math.max(0, results.indexOf(selected)));
  else {
    selected = null;
    clearPreview();
    updateNavigation = null;
    $('#index').textContent = '0 matches';
    $('#strip').replaceChildren();
    for (const target of [list, $('#detail')]) {
      const blank = make('div', undefined, 'empty');
      blank.append(icon('search'), make('h2', 'No matching assets'), action('Clear filters', 'reload', () => {
        search.value = format.value = source.value = '';
        render();
      }, true));
      target.replaceChildren(blank);
    }
  }
}

function drawer(open) {
  const wasOpen = document.body.classList.contains('drawer');
  document.body.classList.toggle('drawer', open);
  $('#browse').setAttribute('aria-expanded', open);
  $('#workspace').inert = open;
  $('#browser').inert = mobile.matches && !open;
  $('.masthead').inert = open;
  $('#status').inert = open;
  if (open) {
    list.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest' });
    $('#close').focus();
  }
  else if (wasOpen) $('#browse').focus();
}

brand();
$('#assets-mode').onclick = () => { if (!$('#levels').hidden) setMode(false); };
$('#levels-mode').onclick = () => { if ($('#levels').hidden) setMode(true); };
document.addEventListener('show-level', event => setMode(true, event.detail));
$('#open').onclick = $('#choose').onclick = () => $('#files').click();
$('#files').onchange = event => {
  load([...event.target.files]);
  event.target.value = '';
};
$('#status button').onclick = () => status();
$('#load').hidden = !local;
$('#load').onclick = () => load(import.meta.env.DEV ? [...originals, ...extras] : originals);
$('#sort').onclick = () => {
  alphabetical = !alphabetical;
  $('#sort').setAttribute('aria-pressed', alphabetical);
  $('#sort').title = alphabetical ? 'Group by type' : 'Sort by name';
  render();
};
search.oninput = format.onchange = source.onchange = render;
$('#browse').onclick = () => drawer(true);
$('#close').onclick = $('#shade').onclick = () => drawer(false);
mobile.onchange = () => {
  if (!$('.expanded')) drawer(false);
  renderStrip();
  list.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest' });
};

window.addEventListener('keydown', event => {
  if (!$('#levels').hidden || $('main').hidden || event.ctrlKey || event.metaKey || event.altKey || $('dialog[open]')) return;
  const key = event.key, editing = event.target === search;
  if ($('.expanded')) return;
  if (key === 'Escape' && document.body.classList.contains('drawer')) drawer(false);
  if (key === '/' && !event.target.matches('input, [contenteditable]')) {
    event.preventDefault();
    if (mobile.matches) drawer(true);
    search.select();
    search.focus();
  }
  if (editing && ['Enter', 'ArrowDown'].includes(key) && selected) {
    event.preventDefault();
    if (key === 'Enter' && mobile.matches) drawer(false);
    else list.querySelector('[aria-current]').focus();
  }
  if (event.target.matches('input, select, audio, [contenteditable]') || $('#exports:popover-open')) return;
  if (['ArrowDown', 'ArrowUp', 'ArrowRight', 'ArrowLeft'].includes(key) &&
      (!$('#detail .zoomed') || list.contains(event.target))) {
    event.preventDefault();
    move(['ArrowDown', 'ArrowRight'].includes(key) ? 1 : -1);
  }
});
window.addEventListener('dragover', event => {
  if (!event.dataTransfer.types.includes('Files')) return;
  event.preventDefault();
  $('#drop').hidden = false;
});
window.addEventListener('dragleave', event => {
  if (!event.relatedTarget) $('#drop').hidden = true;
});
window.addEventListener('drop', event => {
  event.preventDefault();
  $('#drop').hidden = true;
  load([...event.dataTransfer.files]);
});
window.addEventListener('pagehide', clearPreview);
window.addEventListener('pageshow', event => {
  // A restored page needs fresh object URLs and a new preview observer.
  if (event.persisted && !$('#levels').hidden) showLevels(gameFiles);
  else if (event.persisted && selected) {
    const index = results.indexOf(selected);
    selected = null;
    choose(index);
  }
});
window.addEventListener('hashchange', () => {
  const levels = location.hash === '#levels';
  setMode(levels);
  if (!levels && assets.length) reset();
});
if (local) {
  $('#load').click();
}
if (location.hash === '#levels') setMode(true);

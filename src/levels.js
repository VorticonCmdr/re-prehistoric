import wasmURL from './generated/prehistorik.wasm?url';
import { createAtlas, required } from './runtime.js';
import { $, make, action, icon, canvasFor, savePng } from './ui.js';
import { clearPreview, imageView } from './inspector.js';

const panel = $('#levels');
let atlas, request = 0, current = 0, showObjects = true, showCollision = false;

window.addEventListener('resize', () => {
  if (panel.hidden) return;
  for (const active of panel.querySelectorAll('[aria-current]')) {
    active.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
});

export function resetLevels(prepared) {
  request++;
  atlas = prepared;
  current = 0;
  panel.replaceChildren();
}

export async function showLevels(files, target) {
  const token = ++request;
  clearPreview();
  try {
    if (!atlas) {
      const missing = required.filter(name => !files.has(name));
      if (missing.length) throw new Error('Missing ' + missing.join(', '));
      panel.replaceChildren(make('p', 'Building level previews…', 'empty'));
      const module = await WebAssembly.compileStreaming(fetch(wasmURL));
      const next = await createAtlas(module, files);
      if (request !== token || panel.hidden) return;
      atlas = next;
    }
    if (target) {
      const stage = target.stage ?? target;
      const index = atlas.rooms.findIndex(r => r.stage === stage &&
        (target.room === undefined || (r.kind === 'Room' && r.id === target.room)));
      if (index >= 0) current = index;
    }
    buildBrowser();
  } catch (error) {
    if (request !== token || panel.hidden) return;
    const empty = make('div', undefined, 'empty');
    empty.append(icon('map'), make('h2', 'Open the level data'),
      make('p', 'Select HISTORIK.EXE and all four .CUR and .VGA archives together. The game stores room layouts in the executable and graphics in the archives.'),
      make('small', error.message), action('Open files', 'folder', () => $('#files').click(), true));
    panel.replaceChildren(empty);
  }
}

// The game exports the actual 16-color DAC and the two 320 × 200 pages.
// Collision is a separate MSB-first bit plane. Cyan is a viewer overlay.
function picture(room, objects = true, collision = false) {
  const data = atlas.read(room.index);
  const pixels = objects ? data.objects : data.terrain;
  const rgba = new Uint8ClampedArray(pixels.length * 4);
  const palette = new Uint32Array(data.colors.buffer, data.colors.byteOffset, 16);
  const output = new Uint32Array(rgba.buffer);
  for (let i = 0; i < pixels.length; i++) {
    output[i] = palette[pixels[i]];
    if (collision && (data.collision[i >> 3] & (128 >> (i & 7)))) rgba.set([0, 255, 242, 255], i * 4);
  }
  return { width: 320, height: 200, rgba };
}

function labelFor(room) {
  if (room.kind === 'Boss') return 'Boss arena';
  const number = room.kind === 'Cave' ? room.id - 100 : room.id;
  return room.kind + ' ' + String(number + 1).padStart(2, '0');
}

function buildBrowser() {
  const stages = make('div', undefined, 'stage-list');
  const workspace = make('div', undefined, 'room-preview');
  const film = make('div', undefined, 'rooms');
  const { rooms } = atlas;
  const levels = Map.groupBy(rooms, room => room.stage);
  const stageButtons = new Map();
  const head = make('div', undefined, 'filebar');
  const title = make('div', undefined, 'title');
  const heading = make('h2');
  heading.setAttribute('aria-live', 'polite');
  const meta = make('div', undefined, 'info');
  title.append(heading, meta);
  const nav = make('div', undefined, 'nav');
  const previous = action('Previous room', 'prev', () => open(current - 1));
  const next = action('Next room', 'next', () => open(current + 1));
  nav.append(previous, next);

  const controls = make('div', undefined, 'level-controls');
  const picker = make('select');
  picker.setAttribute('aria-label', 'Select room');
  picker.onchange = () => open(Number(picker.value));
  const objects = action('Objects', 'layers', () => { showObjects = !showObjects; redraw(); }, true);
  const collision = action('Collision', 'grid', () => { showCollision = !showCollision; redraw(); }, true);
  collision.title = 'Highlight solid terrain pixels in cyan';
  const links = make('div', undefined, 'links');
  controls.append(picker, objects, collision, links);
  const preview = make('div', undefined, 'preview');
  const canvas = make('canvas');
  let image;
  const save = action('Save PNG', 'download', () => {
    const room = rooms[current];
    savePng(canvas, 'Level-' + room.stage + '-' + labelFor(room).replace(' ', '-') +
      (!showObjects ? '-terrain' : '') + (showCollision && room.kind !== 'Boss' ? '-collision' : ''));
  }, true);
  head.append(title, nav, save);
  workspace.append(head, controls, preview, film);
  panel.replaceChildren(stages, workspace);

  function redraw() {
    const room = rooms[current];
    const withMask = showCollision && room.kind !== 'Boss';
    objects.setAttribute('aria-pressed', showObjects);
    collision.setAttribute('aria-pressed', withMask);
    image.rgba = picture(room, showObjects, withMask).rgba;
    canvas.getContext('2d').putImageData(new ImageData(image.rgba, image.width, image.height), 0, 0);
  }

  function buildStrip(group) {
    film.replaceChildren();
    picker.replaceChildren();
    const sections = Map.groupBy(group, room => room.kind);
    for (const [kind, entries] of sections) {
      const options = make('optgroup');
      options.label = { Room: 'Rooms', Cave: 'Caves', Bonus: 'Bonus rooms', Boss: 'Boss arena' }[kind];
      for (const room of entries) {
        const label = labelFor(room);
        const item = make('button', undefined, 'room-card');
        item.dataset.room = room.index;
        item.append(canvasFor(picture(room)), make('span', label));
        item.onclick = () => open(room.index);
        film.append(item);
        options.append(new Option(label, room.index));
      }
      picker.append(options);
    }
    picker.disabled = group.length === 1;
    film.hidden = group.length === 1;
  }

  function open(index) {
    const room = rooms[index];
    if (!room) return;
    current = index;
    const group = levels.get(room.stage);
    const stage = stageButtons.get(room.stage);
    if (!stage.hasAttribute('aria-current')) {
      stages.querySelector('[aria-current]')?.removeAttribute('aria-current');
      stage.setAttribute('aria-current', 'true');
      stage.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      buildStrip(group);
    }
    picker.value = index;
    film.querySelector('[aria-current]')?.removeAttribute('aria-current');
    const card = film.querySelector('[data-room="' + index + '"]');
    card.setAttribute('aria-current', 'true');
    card.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    heading.textContent = 'Level ' + room.stage + ' · ' + labelFor(room);
    previous.disabled = index === 0;
    next.disabled = index === rooms.length - 1;
    collision.hidden = room.kind === 'Boss';
    links.replaceChildren();
    const main = room.kind === 'Room';
    const linked = group.filter(r => main
      ? r.kind !== 'Room' && r.from === room.id
      : r.kind === 'Room' && r.id === room.from);
    for (const child of linked) {
      const label = (main ? '' : 'From ') + labelFor(child);
      const link = make('button', label);
      link.onclick = () => open(child.index);
      links.append(link);
    }
    const source = room.kind === 'Boss' ? 'First gameplay frame' :
      'ID ' + room.id + ' · ' + (main ? 'Room layout' : room.kind + ' layout');
    meta.textContent = source + ' · HISTORIK.EXE';
    clearPreview();
    image = { width: 320, height: 200 };
    canvas.width = image.width;
    canvas.height = image.height;
    redraw();
    preview.replaceChildren(imageView(canvas, heading.textContent, image));
  }

  const caption = make('h2', 'Levels');
  stages.append(caption);
  for (const [stage, group] of levels) {
    const first = group[0];
    const button = make('button', undefined, 'asset');
    const thumb = make('span', undefined, 'thumb');
    thumb.append(canvasFor(picture(first)));
    const lines = make('span', undefined, 'lines');
    const count = kind => group.filter(room => room.kind === kind).length;
    const description = first.kind === 'Boss' ? 'Boss arena' :
      count('Room') + ' rooms' + (count('Cave') ? ' · ' + count('Cave') + ' caves' : '') + ' · ' + count('Bonus') + ' bonus';
    lines.append(make('strong', 'Level ' + stage), make('small', description));
    button.append(thumb, lines, icon('next'));
    button.onclick = () => open(first.index);
    stageButtons.set(stage, button);
    stages.append(button);
  }
  const browseRooms = event => {
    if (panel.hidden || $('.expanded') || event.target.matches('select, input') || event.altKey || event.metaKey || event.ctrlKey) return;
    const direction = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (direction) {
      event.preventDefault();
      open(current + direction);
    }
  };
  panel.onkeydown = browseRooms;
  open(current);
  panel.tabIndex = -1;
  panel.focus({ preventScroll: true });
}

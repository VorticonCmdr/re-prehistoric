import { make, action, icon, download, canvasFor, savePng, copyText, rgbHex } from './ui.js';
import { composeFrames } from './frames.js';

const hex = n => '0x' + n.toString(16).toUpperCase().padStart(4, '0');

function table(headers, rows) {
  const box = make('div', undefined, 'data-scroll');
  const grid = make('table');
  const head = grid.createTHead().insertRow();
  for (const header of headers) head.append(make('th', header));
  const body = grid.createTBody();
  for (const values of rows) {
    const row = body.insertRow();
    for (const value of values) {
      const cell = row.insertCell();
      if (value instanceof Node) cell.append(value);
      else cell.textContent = Array.isArray(value) ? value.join(', ') : value;
    }
  }
  box.append(grid);
  return box;
}

function textView(panel, lines, items, stem) {
  const tools = make('div', undefined, 'row text-tools');
  const search = make('input');
  search.type = 'search';
  search.placeholder = 'Find a string or label…';
  search.setAttribute('aria-label', 'Find in game text');
  const count = make('span');
  const field = make('label', undefined, 'search');
  field.append(icon('search'), search);
  tools.append(field, count);
  const list = make('div', undefined, 'strings');
  const rows = lines.map(({ text, offset, label }, i) => {
    const row = make('div', undefined, 'string-row');
    const key = make('div', undefined, 'string-key');
    key.append(make('strong', label), make('small', '#' + i + ' · ' + hex(offset)));
    row.append(key, make('code', text), action('Copy string ' + i, 'copy', e => copyText(text, e.currentTarget)));
    list.append(row);
    return row;
  });
  search.oninput = () => {
    const query = search.value.toLowerCase().trim();
    rows.forEach(row => { row.hidden = !row.textContent.toLowerCase().includes(query); });
    count.textContent = rows.filter(row => !row.hidden).length + ' / ' + lines.length + ' strings';
  };
  search.oninput();
  panel.append(tools, list);
  items.push(['Text (.txt)', 'text', () =>
    download(lines.map(line => line.text).join('\r\n'), stem + '.txt', 'text/plain;charset=utf-8')]);
}

function paletteView(panel, colors, items, stem) {
  const palette = make('div', undefined, 'preset');
  colors.forEach(({ stored, dac, rgb }, i) => {
    const color = rgbHex(rgb);
    const chip = make('button');
    chip.title = 'Copy ' + color;
    chip.onclick = () => copyText(color, chip, 'Copied ' + color);
    const block = make('div');
    block.style.backgroundColor = color;
    block.append(make('span', i));
    chip.append(block, make('strong', color), make('small', 'Source  ' + stored.join(' ')),
      make('small', 'DAC     ' + dac.join(' ')));
    palette.append(chip);
  });
  panel.append(palette, make('p', 'Select a swatch to copy its display color. The game shifts each component left by three bits to program the VGA DAC.', 'data-note'));
  items.push(['GIMP palette (.gpl)', 'palette', () =>
    download(['GIMP Palette', 'Name: ' + stem, 'Columns: 4', '#',
      ...colors.map(({ rgb }, i) => rgb.join(' ') + '\t' + i), ''].join('\n'), stem + '.gpl', 'text/plain')]);
}

function sequenceView(panel, asset, items, cleanup, stem) {
  const { record: r, bank } = asset;
  const { frames, stages, sheets } = r;
  const player = make('div', undefined, 'sequence');
  const view = make('div', undefined, 'pose');
  const variants = make('div', undefined, 'variants');
  const picture = make('div', undefined, 'checker pose-image');
  const details = make('div', undefined, 'pose-details');
  const bar = make('div', undefined, 'row sequence-bar');
  const strip = make('div', undefined, 'poses');
  const level = make('select');
  level.setAttribute('aria-label', 'Sprite level');
  for (const stage of stages) {
    level.append(new Option('Level ' + stage + (r.bonus ? ' bonus' : ''), stage));
    if (stage === 5 && !r.bonus && (!r.spec || r.rows.some(row => row[0] === 5 && [10, 11].includes(row[1])))) {
      level.append(new Option('Level 5 shaft', '5-shaft'));
    }
  }
  const stage = () => Number.parseInt(level.value, 10);
  const rate = make('select');
  rate.setAttribute('aria-label', 'Preview speed');
  for (const n of [1, 2, 4, 6, 8, 12]) rate.append(new Option(n + ' fps', n));
  rate.value = '4';
  const speed = make('label', 'Preview ');
  speed.append(rate);
  let index = 0, timer, canvases = [];
  const play = action('Play', 'play', () => timer ? pause() : start(), true);
  play.classList.add('primary');
  const counter = make('span');
  const prev = action('Previous frame', 'prev', () => seek(index - 1));
  const next = action('Next frame', 'next', () => seek(index + 1));
  function pause() {
    clearInterval(timer);
    timer = null;
    play.replaceChildren(icon('play'), 'Play');
    play.title = 'Play';
    play.setAttribute('aria-label', 'Play');
  }
  function start() {
    pause();
    timer = setInterval(() => display(index + 1), 1000 / Number(rate.value));
    play.replaceChildren(icon('stop'), 'Stop');
    play.title = 'Stop';
    play.setAttribute('aria-label', 'Stop');
  }
  cleanup.push(pause);
  rate.onchange = () => { if (timer) start(); };
  function seek(i) {
    pause();
    display(i);
  }
  function display(i) {
    index = (i + frames.length) % frames.length;
    const frame = frames[index];
    counter.textContent = (index + 1) + ' / ' + frames.length;
    const names = sheets || [r.files[stage()]];
    details.replaceChildren(make('h3', sheets ? 'Stamped parts' : 'Sprite queue'),
      make('strong', frame.parts.map(p => '#' + p.id).join('  ·  ')),
      ...frame.parts.map(p => make('code', '#' + p.id + '   x ' + p.x + '   y ' + p.y + (p.flip ? '   flipped' : ''))));
    if (frame.delta !== undefined) details.append(make('code', 'Offset ' + frame.delta));
    if (frame.stride !== undefined) details.append(make('code', 'Stride ' + frame.stride + ' px'));
    if (frame.state) details.append(make('code', frame.state));
    details.append(make('small', names.join(' · ')));
    if (canvases.length) {
      picture.replaceChildren(canvases[index]);
      if (canvases[index].dataset.empty) details.append(make('code', 'Transparent frame'));
    }
    [...strip.children].forEach((button, j) => button.setAttribute('aria-pressed', j === index));
  }
  function refresh() {
    const images = bank?.(r, stage(), level.value === '5-shaft');
    if (r.poses) {
      variants.replaceChildren();
      for (const [label, id] of r.poses) {
        const card = make('div');
        if (images) card.append(canvasFor(images[id - 1]));
        card.append(make('small', label), make('code', '#' + id));
        variants.append(card);
      }
    }
    canvases = images ? composeFrames(r, images).map(image => {
      const canvas = canvasFor(image);
      if (!image.rgba.some((b, i) => i % 4 === 3 && b)) canvas.dataset.empty = 'true';
      return canvas;
    }) : [];
    strip.replaceChildren();
    frames.forEach((frame, i) => {
      const button = make('button');
      button.title = 'Frame ' + (i + 1);
      button.setAttribute('aria-label', button.title);
      button.onclick = () => seek(i);
      if (canvases.length) {
        const thumb = canvases[i].cloneNode();
        thumb.getContext('2d').drawImage(canvases[i], 0, 0);
        if (thumb.dataset.empty) {
          button.title += ' · Transparent frame';
          button.append(icon('grid'));
        } else button.append(thumb);
      }
      button.append(make('span', i + 1));
      strip.append(button);
    });
    display(index);
  }
  if (!bank) {
    picture.append(make('p', 'Open HISTORIK.EXE with all four original archives for sprite previews.'));
  } else {
    items.push(['Current frame (.png)', 'image', () =>
      savePng(canvases[index], stem + '-level-' + level.value + '-frame-' + (index + 1))]);
  }
  level.onchange = refresh;
  refresh();
  bar.append(play, prev, counter, next, speed, level);
  view.append(picture, details);
  player.append(view, strip, bar);
  panel.append(player);
  if (r.poses) panel.append(variants);
}

function enemyView(panel, spec) {
  const fields = make('div', undefined, 'spec');
  for (const [key, value] of Object.entries(spec)) {
    const field = make('div');
    field.append(make('span', key), make('strong', value));
    fields.append(field);
  }
  panel.append(make('h3', 'Behavior · 16 words'), fields,
    make('p', 'The game reads reservedStep, spareAppearFrame and spareWalkFrame without using their values.', 'data-note'));
}

export function embeddedView(asset, items, cleanup) {
  const { record: r, name, archive } = asset;
  const stem = name.toLowerCase().replace(/[^a-z0-9]+/g, '-');
  const scroll = make('div', undefined, 'data-view');
  const panel = make('div', undefined, 'data-panel');
  scroll.append(panel);
  items.unshift(['Data (.json)', 'file', () => download(
    JSON.stringify({ name, archive, ...r }, null, 2), stem + '.json', 'application/json')]);
  if (r.frames) sequenceView(panel, asset, items, cleanup, stem);
  if (r.colors) paletteView(panel, r.colors, items, stem);
  if (r.lines) textView(panel, r.lines, items, stem);
  if (r.description) panel.append(make('p', r.description, 'data-note'));
  if (r.spec) enemyView(panel, r.spec);
  if (r.frames) {
    const hasDelta = r.frames[0].delta !== undefined;
    const hasStride = r.frames[0].stride !== undefined;
    const hasState = Boolean(r.frames[0].state);
    const headers = ['Index', ...(hasState ? ['State'] : []), ...(hasDelta ? ['Offset'] : []), ...(hasStride ? ['Stride'] : []), 'Draw order · ID (X, Y)'];
    const rows = r.frames.map(({ parts, delta, stride, state }, i) => [i, ...(hasState ? [state] : []), ...(hasDelta ? [delta] : []),
      ...(hasStride ? [stride] : []), parts.map(p => '#' + p.id + ' (' + p.x + ', ' + p.y + ')' + (p.flip ? ' flipped' : '')).join('   ')]);
    panel.append(make('h3', r.spec ? 'Walk cycle' : 'Frame data'), table(headers, rows));
  }
  if (r.midi) panel.append(make('h3', 'MIDI message bytes'), make('code', r.midi.map(b => b.toString(16).padStart(2, '0')).join(' ').toUpperCase()));
  if (r.rows) {
    if (r.spec) panel.append(make('h3', 'Spawn records · ' + r.rows.length));
    if (r.clubOffset) panel.append(make('h3', 'Club poses · ' + hex(r.clubOffset)));
    if (r.spec && asset.bank) {
      const rows = r.rows.map(([stage, room, ...values]) => {
        const jump = action('View room', 'map', () => document.dispatchEvent(
          new CustomEvent('show-level', { detail: { stage, room } })));
        jump.title = 'Open Level ' + stage + ' · Room ID ' + room;
        jump.setAttribute('aria-label', jump.title);
        return [stage, room, ...values, jump];
      });
      panel.append(table([...r.headers, 'View'], rows));
    } else panel.append(table(r.headers, r.rows));
  }
  const source = make('div', undefined, 'data-source');
  const location = r.calculated ? ' · Calculated in code' : r.offset ? ' · DGROUP ' + hex(r.offset) : '';
  source.append(icon('file'), make('code', r.symbol + location), make('span', r.source));
  panel.append(source);
  return scroll;
}

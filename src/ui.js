const paths = {
  film: 'M3 3h18v18H3zM7 3v18M17 3v18M3 8h4m-4 4h18M3 16h4M17 8h4m-4 8h4',
  enemy: 'M7 3v3h10V3M7 6H5v3H3v8h3v-3h12v3h3V9h-2V6h-2M8 10h1m6 0h1M9 17v3H6m9-3v3h3',
  text: 'M3 7V4h12v3M9 4v16m-3 0h6M14 13v-2h8v2m-4-2v9m-2 0h4',
  copy: 'M8 8h13v13H8zM15 5V3H3v12h2',
  pointer: 'M4 3l16 10-7 1-3 7z',
  map: 'M3 5l6-2 6 3 6-2v15l-6 2-6-3-6 2zM9 3v15m6-12v15',
  layers: 'M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5',
  search: 'M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M16 16l6 6',
  game: 'M7 5h10q3 0 4 5l1 7q0 5-5 1l-2-2H9l-2 2q-5 4-5-1l1-7q1-5 4-5zM6 11h4m-2-2v4m7-1h.3M18 10h.3',
  folder: 'M3 19V5q0-1 1-1h6l3 3h7q1 0 1 1v3M3 20h16l3-9H6z',
  down: 'M6 9l6 6 6-6', prev: 'M14 6l-6 6 6 6', next: 'M10 6l6 6-6 6',
  close: 'M6 6l12 12M6 18 18 6',
  sort: 'M3 6h11M3 11h8M3 16h5M17 5v15m-4-4 4 4 4-4',
  download: 'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',
  panel: 'M3 4h18v16H3zM10 4v16M6 8h1m-1 4h1',
  image: 'M4 4h16q1 0 1 1v14q0 1-1 1H4q-1 0-1-1V5q0-1 1-1zM3 17l5-5 4 4 4-5 5 5M12 9a1.4 1.4 0 1 1 0 .1',
  sprite: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  music: 'M9 17V6l12-3v13M9 10l12-3M9 18a3.5 3 0 1 1 0-.1M21 16a3.5 3 0 1 1 0-.1',
  sound: 'M2 10v4m4-8v12m4-15v18m4-13v8m4-11v14m4-9v4',
  file: 'M5 3h9l5 5v13H5zM14 3v6h5M9 13h6m-6 4h4',
  box: 'M3 4h18v4H3zM5 8v12h14V8M10 12h4',
  reload: 'M20 11a8 8 0 1 0-2 7M20 4v7h-7',
  minus: 'M5 12h14', plus: 'M5 12h14m-7-7v14',
  expand: 'M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6',
  shrink: 'M9 3v6H3m12-6v6h6m0 6h-6v6m-6 0v-6H3',
  fit: 'M3 8V4h4m10 0h4v4m0 8v4h-4M7 20H3v-4M7 9h10v6H7z',
  grid: 'M3 3h18v18H3zM3 9h18M3 15h18M9 3v18M15 3v18',
  palette: 'M12 3a9 9 0 0 0 0 18q3 0 2-3t3-3q4 0 4-4 0-7-9-8zM7 13h.2M9 8h.2m4.8-.5h.2M17 11h.2',
  play: 'M6 4v16l13-8z', stop: 'M5 5h14v14H5z',
  volume: 'M3 9h4l5-4v14l-5-4H3zM16 9q3 3 0 6m3-9q6 6 0 12',
  info: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.4',
};

export const $ = selector => document.querySelector(selector);
export function make(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

export function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  svg.classList.add('glyph');
  const path = document.createElementNS(svg.namespaceURI, 'path');
  path.setAttribute('d', paths[name]);
  svg.append(path);
  return svg;
}

export function action(label, glyph, click, showText = false) {
  const item = make('button', undefined, showText ? 'button' : 'icon');
  item.title = label;
  item.setAttribute('aria-label', label);
  item.append(icon(glyph));
  if (showText) item.append(label);
  item.onclick = click;
  return item;
}

export function brand() {
  // A seven-pixel cap height keeps the wordmark sharp at integer scales.
  const glyphs = {
    P: [30, 19, 19, 30, 16, 16, 16], R: [30, 19, 19, 30, 22, 19, 19],
    E: [31, 24, 24, 30, 24, 24, 31], H: [19, 19, 19, 31, 19, 19, 19],
    I: [15, 6, 6, 6, 6, 6, 15], S: [15, 24, 24, 14, 3, 3, 30],
    T: [31, 6, 6, 6, 6, 6, 6], O: [14, 19, 19, 19, 19, 19, 14],
    K: [19, 19, 22, 28, 22, 19, 19],
  };
  const title = $('#wordmark');
  const logo = make('canvas');
  logo.width = title.textContent.length * 6 - 1;
  logo.height = 7;
  const ctx = logo.getContext('2d');
  ctx.fillStyle = '#fff2d6';
  [...title.textContent.toUpperCase()].forEach((letter, i) => {
    glyphs[letter].forEach((row, y) => {
      for (let x = 0; x < 5; x++) if (row & (16 >> x)) ctx.fillRect(i * 6 + x, y, 1, 1);
    });
  });
  const name = make('span', title.textContent, 'sr-only');
  title.replaceChildren(logo, name);
  document.querySelectorAll('[data-icon]').forEach(node => node.replaceWith(icon(node.dataset.icon)));
}

let timer;
export function toast(message) {
  clearTimeout(timer);
  $('#toast').textContent = message;
  timer = setTimeout(() => { $('#toast').textContent = ''; }, 2500);
}

export function canvasFor(image) {
  const canvas = make('canvas');
  canvas.width = image.width;
  canvas.height = image.height;
  canvas.getContext('2d').putImageData(new ImageData(image.rgba, image.width, image.height), 0, 0);
  return canvas;
}

export function download(data, name, type = 'application/octet-stream') {
  const url = URL.createObjectURL(data instanceof Blob ? data : new Blob([data], { type }));
  const link = make('a');
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}

export function savePng(canvas, name) {
  canvas.toBlob(blob => blob ? download(blob, name + '.png') : toast('Could not create PNG'));
}

export function rgbHex(rgb) {
  return '#' + Array.from(rgb, c => c.toString(16).padStart(2, '0')).join('').toUpperCase();
}

export async function copyText(text, button, message = 'Copied string') {
  try {
    if (navigator.clipboard) await navigator.clipboard.writeText(text);
    else {
      const field = make('textarea', text, 'sr-only');
      document.body.append(field);
      field.select();
      try {
        if (!document.execCommand('copy')) throw new Error();
      } finally {
        field.remove();
        button.focus();
      }
    }
    toast(message);
  } catch { toast('Copy unavailable'); }
}

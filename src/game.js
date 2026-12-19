import wasmURL from './generated/prehistorik.wasm?url';
import { readArchive, readLbm } from './formats.js';
import { createGame, required, verify } from './runtime.js';

const $ = selector => document.querySelector(selector);
const canvas = $('canvas');
const ctx = canvas.getContext('2d', { alpha: false });
const cover = $('#cover');
const play = $('#play');
const sound = $('select');
const player = $('#player');
const hint = $('#hint');
const bindings = new Map([
  ['ArrowLeft', 1], ['ArrowRight', 2], ['ArrowUp', 4], ['ArrowDown', 8], ['Space', 16],
  ['Numpad4', 1], ['Numpad6', 2], ['Numpad8', 4], ['Numpad2', 8],
]);
const held = new Map();
const fire = 16;
const mouseFire = 128;
let mouseX = 0, mouseY = 0;
let edges = 0;
let files, module, preview, game, paused, muted, midiOut;
let audio, gain, nextSample = 0;
let lastTime = 0, debt = 0, request, ready = false;

let midiMessage = [];

function overlay(title, message, choose = false) {
  $('#heading').textContent = title;
  $('#status').textContent = message;
  $('.choose').hidden = !choose;
  cover.classList.toggle('paused', Boolean(paused));
  cover.hidden = false;
}

function display(pixels) {
  const width = pixels.length / (200 * 4);
  if (canvas.width !== width) canvas.width = width;
  ctx.putImageData(new ImageData(pixels, width, 200), 0, 0);
}

async function load(data) {
  await verify(data, module);
  const items = readArchive(data.get('FILESA.VGA'), 'FILESA.VGA');
  preview = readLbm(items.find(item => item.name === 'TITRE1.PC1').data).rgba;
  files = data;
  display(preview);
  cover.hidden = true;
  play.disabled = false;
  ready = true;
}

function askForFiles(reason = '') {
  overlay('Load your DOS copy', reason + ' Select HISTORIK.EXE, FILESA.CUR, FILESA.VGA, FILESB.CUR and FILESB.VGA together. Files stay on this device.', true);
}

$('input').addEventListener('change', async event => {
  const selected = new Map(Array.from(event.target.files, file => [file.name.toUpperCase(), file]));
  event.target.value = '';
  try {
    const data = new Map();
    for (const name of required) {
      const file = selected.get(name);
      if (!file) throw new Error('Missing ' + name);
      if (file.size > 1024 * 1024) throw new Error('File too large for ' + name);
      data.set(name, new Uint8Array(await file.arrayBuffer()));
    }
    await load(data);
  } catch (error) { askForFiles(error.message + '.'); }
});

async function init() {
  if (!navigator.requestMIDIAccess) sound.querySelector('[value="R"]').disabled = true;
  const response = await fetch(wasmURL);
  if (!response.ok) throw new Error('Unable to load the WebAssembly build.');
  module = await WebAssembly.compile(await response.arrayBuffer());
  if (import.meta.env.DEV || import.meta.env.MODE === 'lan') {
    try {
      const data = await Promise.all(required.map(async name => {
        const response = await fetch('./game/' + name);
        if (!response.ok) throw new Error(name);
        return [name, new Uint8Array(await response.arrayBuffer())];
      }));
      await load(new Map(data));
      return;
    } catch (error) {
      console.info('Local DOS files unavailable', error);
    }
  }
  askForFiles();
}

function midi(byte) {
  if (byte & 128) midiMessage = [];
  midiMessage.push(byte);
  const status = midiMessage[0] & 240;
  if (midiMessage.length === (status === 192 || status === 208 ? 2 : 3)) {
    if (!muted) midiOut?.send(midiMessage);
    midiMessage = [];
  }
}
function silenceMidi() {
  for (let ch = 0; ch < 16; ch++) midiOut?.send([176 + ch, 123, 0]);
}

function present(pixels, pcm) {
  display(pixels);
  if (!audio || audio.state !== 'running') return;
  const buffer = audio.createBuffer(1, pcm.length, 44100);
  buffer.copyToChannel(pcm, 0);
  const source = audio.createBufferSource();
  source.buffer = buffer;
  source.connect(gain);
  if (nextSample < audio.currentTime) nextSample = audio.currentTime + 0.06;
  source.start(nextSample);
  nextSample += buffer.duration;
}

function action(label, icon) {
  $('#play span').textContent = label;
  $('#playIcon').setAttribute('d', icon === 'pause' ? 'M5 4h5v16H5zm9 0h5v16h-5z' : 'M5 3v18l15-9z');
}

function stop() {
  cancelAnimationFrame(request);
  silenceMidi();
  midiOut = null;
  audio?.close();
  audio = null;
  game = null;
  nextSample = debt = lastTime = edges = mouseX = mouseY = 0;
  held.clear();
  paused = false;
  $('#touch').hidden = $('#stop').hidden = cover.hidden = true;
  $('#sound').hidden = false;
  hint.textContent = '';
  play.disabled = !ready;
  action('Play game');
  if (preview) display(preview);
}

function fail(error) {
  console.error(error);
  stop();
  overlay('Unable to play', error.message);
}

function input() {
  let bits = edges;
  edges = 0;
  for (const flag of held.values()) bits |= flag;
  const pad = window.isSecureContext ? navigator.getGamepads?.()[0] : undefined;
  if (pad) {
    const down = index => pad.buttons[index]?.pressed;
    if (down(14) || pad.axes[0] < -0.5) bits |= 1;
    if (down(15) || pad.axes[0] > 0.5) bits |= 2;
    if (down(12) || down(1) || pad.axes[1] < -0.5) bits |= 4;
    if (down(13) || pad.axes[1] > 0.5) bits |= 8;
    if (down(0)) bits |= fire;
  }
  // Two signed 12-bit deltas above the low byte of button flags.
  const dx = Math.trunc(mouseX);
  const dy = Math.trunc(mouseY);
  mouseX -= dx;
  mouseY -= dy;
  return bits | ((dx & 0xfff) << 8) | (dy << 20);
}

function animate(time) {
  try {
    if (lastTime) debt += Math.min(time - lastTime, 100) * 70;
    else debt = 1000;
    lastTime = time;
    while (debt >= 1000) {
      game.tick(input());
      debt -= 1000;
    }
    const waiting = game.phase === 'timed' || game.phase === 'button';
    const prompt = $('#touch').hidden ? 'Space to advance' : 'Club to advance';
    const message = waiting ? prompt : '';
    if (hint.textContent !== message) hint.textContent = message;
    request = requestAnimationFrame(animate);
  } catch (error) { fail(error); }
}

async function start() {
  if (!ready || play.disabled) return;
  play.disabled = true;
  const mode = sound.value;
  if (mode === 'R') {
    const access = await navigator.requestMIDIAccess();
    midiOut = access.outputs.values().next().value;
    if (!midiOut) throw new Error('No MIDI output found. Choose another sound device.');
  } else if (mode !== 'N') {
    audio = new AudioContext();
    gain = audio.createGain();
    gain.gain.value = muted ? 0 : 0.8;
    gain.connect(audio.destination);
    await audio.resume();
  }
  game = await createGame(module, files, mode, present, midi);
  cover.hidden = $('#sound').hidden = true;
  play.disabled = $('#stop').hidden = false;
  $('#touch').hidden = !matchMedia('(pointer: coarse)').matches;
  canvas.focus({ preventScroll: true });
  action('Pause', 'pause');
  request = requestAnimationFrame(animate);
}

function toggle() {
  if (!game) { start().catch(fail); return; }
  paused = !paused;
  if (paused) {
    cancelAnimationFrame(request);
    held.clear();
    edges = mouseX = mouseY = 0;
    audio?.suspend();
    silenceMidi();
    action('Resume');
    overlay('Paused', 'Press F10 or tap to resume.');
  } else {
    audio?.resume();
    lastTime = 0;
    cover.hidden = true;
    action('Pause', 'pause');
    request = requestAnimationFrame(animate);
    canvas.focus({ preventScroll: true });
  }
}

function volume() {
  muted = !muted;
  if (audio) gain.gain.value = muted ? 0 : 0.8;
  if (muted) silenceMidi();
  $('#volume').setAttribute('aria-pressed', String(muted));
  $('#volume').setAttribute('aria-label', muted ? 'Unmute' : 'Mute');
  $('#volume').title = muted ? 'Unmute (M)' : 'Mute (M)';
  $('#waves').setAttribute('d', muted ? 'M16 9l6 6m0-6-6 6' : 'M16 8a6 6 0 0 1 0 8m3-11a10 10 0 0 1 0 14');
}

async function fullscreen() {
  if (document.fullscreenElement) return document.exitFullscreen();
  if (player.requestFullscreen && document.fullscreenEnabled) return player.requestFullscreen();
  player.classList.toggle('expanded');
}

play.onclick = toggle;
$('#volume').onclick = volume;
$('#stop').onclick = stop;
$('#expand').onclick = fullscreen;
cover.onclick = () => { if (paused) toggle(); };
canvas.onclick = () => { if (!game && ready) toggle(); };
canvas.onpointerdown = e => {
  if (!game || paused || e.pointerType !== 'mouse' || e.button !== 0) return;
  canvas.setPointerCapture(e.pointerId);
  held.set(e.pointerId, mouseFire);
  edges |= mouseFire;
};
canvas.onlostpointercapture = e => held.delete(e.pointerId);
canvas.onpointermove = e => {
  if (!game || paused || e.pointerType !== 'mouse') return;
  mouseX = Math.max(-640, Math.min(640, mouseX + e.movementX * 640 / canvas.clientWidth));
  mouseY = Math.max(-200, Math.min(200, mouseY + e.movementY * 200 / canvas.clientHeight));
};
window.addEventListener('keydown', event => {
  if (event.altKey || event.metaKey || event.ctrlKey || event.target === sound) return;
  const code = event.code;
  if (!bindings.has(code) && !['F10', 'KeyM', 'KeyF', 'Escape'].includes(code)) {
    if (!game || !['F2', 'F3'].includes(code)) return;
  }
  event.preventDefault();
  if (event.repeat) return;
  if (code === 'Escape') {
    if (document.fullscreenElement) return;
    if (player.classList.contains('expanded')) player.classList.remove('expanded');
    else if (game) stop();
  } else if (code === 'KeyF') fullscreen();
  else if (code === 'KeyM') volume();
  else if (code === 'F10' || (code === 'Space' && !game)) toggle();
  else if (game && !paused) {
    if (code === 'F2') edges |= 32;
    else if (code === 'F3') edges |= 64;
    else {
      const flag = bindings.get(code);
      const opposite = { 1: 2, 2: 1, 4: 8, 8: 4 }[flag];
      for (const [key, bit] of held) if (bit === opposite) held.delete(key);
      held.set(code, flag);
      edges |= flag;
    }
  }
});
window.addEventListener('keyup', e => held.delete(e.code));
for (const button of document.querySelectorAll('[data-key]')) {
  button.onpointerdown = e => {
    e.preventDefault();
    button.setPointerCapture(e.pointerId);
    button.classList.add('held');
    const flag = Number(button.dataset.key);
    held.set(e.pointerId, flag);
    edges |= flag;
  };
  button.onlostpointercapture = e => {
    held.delete(e.pointerId);
    button.classList.remove('held');
  };
}
window.addEventListener('blur', () => { if (game && !paused) toggle(); });
init().catch(fail);

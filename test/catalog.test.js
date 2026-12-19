import test from 'node:test';
import assert from 'node:assert/strict';
import { browse, paletteFor } from '../src/catalog.js';
import { egaPalette } from '../src/formats.js';
import { MusicPlayer } from '../src/music.js';

const assets = [
  { name: 'BONUS.MDI', archive: 'FILESB.CUR' },
  { name: 'TITRE2.PC1', archive: 'FILESA.VGA' },
  { name: 'L1SPR.MAT', archive: 'FILESA.VGA' },
  { name: 'TITRE1.PC1', archive: 'FILESA.VGA' },
  { name: 'BONUS.MDI', archive: 'FILESA.CUR' },
  { name: 'run.bat', archive: 'run.bat' },
];

test('the gallery opens with the title screen and preserves duplicate names and loose files', () => {
  const ordered = browse(assets, '', '', '', false);
  assert.deepEqual(ordered, [assets[3], assets[1], assets[2], assets[4], assets[0], assets[5]]);
  assert.equal(browse(assets, '', '', '', true)[0], assets[4]);
  assert.deepEqual(browse(assets, ' RUN ', 'BAT', '', false), [assets[5]]);
});

test('terms match across name, source and type, with exact format and source filters', () => {
  assert.deepEqual(browse(assets, 'fileSa   MUSIC bon', 'MDI', '', false), [assets[4]]);
  assert.deepEqual(browse(assets, 'bonus', '', 'FILESB.CUR', false), [assets[0]]);
  assert.deepEqual(browse(assets, 'titre', 'MAT', '', false), []);
});

test('sprites fall back to EGA when a matching background cannot be decoded', () => {
  const broken = { name: 'fond1.pc1', data: new Uint8Array(2) };
  assert.deepEqual(paletteFor(assets[2], [broken]), { name: 'EGA', colors: egaPalette });
});

test('leaving a music preview cancels playback pending audio initialization', async () => {
  const player = new MusicPlayer();
  let resume;
  player.context = { resume: () => new Promise(resolve => { resume = resolve; }) };
  const pending = player.play({ events: [], duration: 1 }, false, 0.5);
  player.stop();
  resume();
  await pending;
  assert.equal(player.nodes.length, 0);
});

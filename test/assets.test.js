import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readArchive, readLbm, readMat, readVoc, unpackRle, wavFile } from '../src/formats.js';
import { readMidi } from '../src/music.js';

test('ByteRun1 handles literal, repeated and no-op controls', () => {
  assert.deepEqual([...unpackRle(Uint8Array.of(128, 1, 4, 5, 254, 7), 5)], [4,5,7,7,7]);
  assert.throws(() => unpackRle(Uint8Array.of(3, 1), 4), /Truncated/);
  assert.throws(() => unpackRle(Uint8Array.of(254, 1), 2), /overrun/);
});

test('invalid archive and MIDI input fail explicitly', () => {
  assert.throws(() => readArchive(Uint8Array.of(255,255,0,0,0,0), 'bad'), /offset/);
  assert.throws(() => readMidi(new Uint8Array(14)), /MIDI/);
});

test('MAT fifth plane is an opaque-pixel mask, not a color plane', () => {
  // One 8×1 sprite, four color planes followed by its visibility mask.
  const data = Uint8Array.of(0,1, 0,8, 0,1, 0,0, 128,0,0,0,128);
  const [image] = readMat(data, [[0,0,0],[224,160,128]]);
  assert.deepEqual([...image.rgba.subarray(0,4)], [224,160,128,255]);
  assert.equal(image.rgba[7], 0);
});

const archives = ['FILESA.CUR','FILESB.CUR','FILESA.VGA','FILESB.VGA'];
test('all original archive members decode', { skip: !archives.every(name => existsSync('game/' + name)) }, () => {
  const assets = archives.flatMap(name => readArchive(readFileSync('game/' + name), name));
  assert.equal(assets.length, 60);
  const counts = { images: 0, sprites: 0, music: 0, sounds: 0 };
  for (const asset of assets) {
    if (asset.name.endsWith('.PC1')) {
      const image = readLbm(asset.data);
      assert.equal(image.width, 320); assert.equal(image.height, 200);
      assert.equal(image.rgba.length, 320 * 200 * 4); counts.images++;
    } else if (asset.name.endsWith('.MAT')) {
      const sprites = readMat(asset.data, undefined, asset.name === 'CHARSET1.MAT');
      assert.ok(sprites.length > 0);
      for (const sprite of sprites) assert.equal(sprite.rgba.length, sprite.width * sprite.height * 4);
      counts.sprites += sprites.length;
    } else if (asset.name.endsWith('.MDI')) {
      const midi = readMidi(asset.data);
      assert.ok(midi.duration > 0);
      assert.ok(midi.events.some(event => event.type === 9 && event.b > 0));
      assert.ok(midi.events.every((event, i) => !i || event.time >= midi.events[i - 1].time));
      counts.music++;
    } else if (asset.name.endsWith('.VOC')) {
      const sound = readVoc(asset.data), wav = wavFile(sound);
      assert.ok(sound.samples.length > 0);
      assert.equal(wav.length, 44 + sound.samples.length * 2);
      assert.equal(new TextDecoder().decode(wav.subarray(0, 4)), 'RIFF'); counts.sounds++;
    }
  }
  assert.deepEqual(counts, { images: 10, sprites: 997, music: 20, sounds: 3 });
});

import { readMat } from './formats.js';

// Use only the verified collection and the renderer's opening-room DAC for
// each level. A loose file with the same name must never shadow a game sheet.
export function spriteBank(atlas, entries) {
  const cache = new Map();
  return function imagesFor(record, stage, shaft = false) {
    const names = record.sheets || [record.files[stage]];
    const room = atlas.rooms.find(r => r.stage === stage &&
      (record.bonus ? r.kind === 'Bonus' : shaft ? r.kind === 'Room' && r.id === 10 : r.id === 0 && r.kind !== 'Bonus'));
    if (!room) throw new Error('Missing palette for level ' + stage);
    const key = room.index + '/' + names.join('/');
    if (!cache.has(key)) {
      const { colors } = atlas.read(room.index);
      const palette = Array.from({ length: 16 }, (_, i) => colors.slice(i * 4, i * 4 + 3));
      const images = names.flatMap(name => {
        const asset = entries.find(a => a.name.toUpperCase() === name);
        if (!asset) throw new Error('Missing ' + name);
        return readMat(asset.data, palette, false, Boolean(record.sheets));
      });
      cache.set(key, images);
    }
    return cache.get(key);
  };
}

// queueSprite uses one-based IDs. The level 6 stamps index elementBase
// directly. atlas_flip reverses the entire byte-aligned row including padding.
export function composeFrames(record, images) {
  const frames = record.frames.map(({ parts }) => parts.map(p => {
    const image = images[p.id - (record.sheets ? 0 : 1)];
    if (!image) throw new Error('Missing sprite ' + p.id);
    const padding = p.flip ? (8 - image.width % 8) % 8 : 0;
    return { ...p, x: p.x + padding, image };
  }));
  const parts = frames.flat();
  const left = Math.min(...parts.map(p => p.x)), top = Math.min(...parts.map(p => p.y));
  const width = Math.max(...parts.map(p => p.x + p.image.width)) - left;
  const height = Math.max(...parts.map(p => p.y + p.image.height)) - top;
  if (width <= 0 || height <= 0 || width > 320 || height > 200) throw new Error('Invalid pose bounds');
  return frames.map(layers => {
    const rgba = new Uint8ClampedArray(width * height * 4);
    for (const { x, y, image, flip } of layers) {
      for (let row = 0; row < image.height; row++) {
        for (let col = 0; col < image.width; col++) {
          const from = (row * image.width + col) * 4;
          if (!image.rgba[from + 3]) continue;
          const dx = x - left + (flip ? image.width - col - 1 : col);
          const to = ((y - top + row) * width + dx) * 4;
          rgba.set(image.rgba.subarray(from, from + 4), to);
        }
      }
    }
    return { width, height, rgba };
  });
}

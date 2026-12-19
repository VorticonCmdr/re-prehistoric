import { extension, egaPalette, readLbm } from './formats.js';

export const types = {
  PC1: ['Images', 'image'], MAT: ['Sprites', 'sprite'], MDI: ['Music', 'music'],
  ANIM: ['Animations', 'film'], ENEMY: ['Enemies', 'enemy'], PAL: ['Palettes', 'palette'],
  TEXT: ['Game text', 'text'], OBJECT: ['Room objects', 'box'], ITEM: ['Items', 'layers'],
  MAP: ['Color maps', 'grid'], PATCH: ['Instruments', 'music'], CURSOR: ['Cursors', 'pointer'],
  INPUT: ['Key maps', 'grid'],
  VOC: ['Sound effects', 'sound'], DUR: ['Terrain', 'grid'],
};
export const typeOf = asset => asset.type || extension(asset.name);
export const category = ext => types[ext] || ['Other files', 'file'];
export const sizeText = n => n < 1024 ? n + ' B' : (n / 1024).toFixed(1) + ' KB';

export function browse(assets, query, format, source, alphabetical) {
  const words = query.toLowerCase().trim().split(/\s+/);
  const screens = ['TITRE1.PC1', 'TITRE2.PC1', 'BULLE.PC1', 'COOL3.PC1', 'FOND1.PC1',
    'FOND5.PC1', 'FOND7.PC1', 'RING.PC1', 'THEEND.PC1', 'TITUS.PC1'];
  const rank = a => {
    const index = Object.keys(types).indexOf(typeOf(a));
    if (index < 0) return 100;
    if (index > 0) return 10 + index + (a.type === 'ANIM' && a.name === 'Player walk' ? -0.5 : 0);
    const screen = screens.indexOf(a.name.toUpperCase());
    return screen < 0 ? 10 : screen;
  };
  return assets.filter(a => {
    const ext = typeOf(a);
    const text = [a.name, a.archive, category(ext)[0], a.summary, a.keywords].join(' ').toLowerCase();
    return (!format || ext === format) && (!source || a.archive === source) &&
      words.every(word => text.includes(word));
  }).sort((a, b) => (!alphabetical && rank(a) - rank(b)) ||
    a.name.localeCompare(b.name) || a.archive.localeCompare(b.archive));
}

export function paletteFor(asset, assets) {
  const level = asset.name.match(/(?:ELEML|L|GROT)([1-7])/i)?.[1];
  for (const name of ['FOND' + level + '.PC1', 'BULLE.PC1']) {
    const background = assets.find(a => a.name.toUpperCase() === name);
    if (background) {
      try { return { name, colors: readLbm(background.data).palette }; }
      catch { /* Try the fallback if this screen is damaged. */ }
    }
  }
  return { name: 'EGA', colors: egaPalette };
}

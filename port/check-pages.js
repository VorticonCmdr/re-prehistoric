// The LAN server can read local DOS files. Pages only publishes the static Vite build.
import { execFileSync } from 'node:child_process';
import { lstatSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const tracked = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' }).split('\0');
const original = tracked.find(path =>
  /^(game|rebuild\/(?:local|tc|build))\/|\.(exe|vga|cur|drv|mat|pc1|dur|mdi|voc)$/i.test(path));
if (original) throw new Error('Tracked game or build data: ' + original);

const required = new Set(['index.html', 'game.html', 'viewer.html', 'licenses/nuked-opl3.txt']);
let wasm = false;
for (const path of readdirSync('dist', { recursive: true })) {
  const stat = lstatSync(join('dist', path));
  if (stat.isDirectory() && ['assets', 'licenses'].includes(path)) continue;
  if (!stat.isFile() || (!required.delete(path) && !/^assets\/[\w-]+\.(js|css|wasm)$/.test(path))) {
    throw new Error('Unexpected Pages output: ' + path);
  }
  if (path.endsWith('.wasm')) wasm = true;
}
if (required.size || !wasm) throw new Error('Incomplete Pages build');

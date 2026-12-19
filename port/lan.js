// Serve just the built pages and the five files needed to play on a trusted LAN.
import { createServer } from 'node:http';
import { networkInterfaces } from 'node:os';
import { readFile } from 'node:fs/promises';
import { extname } from 'node:path';
import { required } from '../src/runtime.js';

const addresses = Object.values(networkInterfaces()).flat().filter(a =>
  a.family === 'IPv4' && !a.internal && /^(192\.168\.|10\.|172\.(1[6-9]|2\d|3[01])\.)/.test(a.address)
);
const host = process.env.LAN_HOST || addresses[0]?.address;
if (!addresses.some(a => a.address === host)) throw new Error('Set LAN_HOST to a private IPv4 address on this computer.');
const port = Number(process.env.LAN_PORT || 5178);
const types = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css',
  '.wasm': 'application/wasm', '.txt': 'text/plain',
};
createServer(async (req, res) => {
  const url = req.url.split('?')[0];
  const path = url === '/' ? '/game.html' : url;
  const built = /^\/(?:game\.html|index\.html|viewer\.html|licenses\/nuked-opl3\.txt|assets\/[\w.-]+\.(?:js|css|wasm))$/.test(path);
  const original = required.some(name => path === '/game/' + name);
  if (!['GET', 'HEAD'].includes(req.method) || (!built && !original) ||
      req.headers.host !== host + ':' + port) {
    res.writeHead(404).end();
    return;
  }
  try {
    const data = await readFile((built ? 'port/target/lan' : '.') + path);
    res.writeHead(200, {
      'Content-Type': types[extname(path)] || 'application/octet-stream',
      'Cache-Control': 'no-store', 'Cross-Origin-Resource-Policy': 'same-origin',
    }).end(data);
  } catch {
    res.writeHead(404).end();
  }
}).listen(port, host, () => console.log('Playing on http://' + host + ':' + port + '/game.html'));

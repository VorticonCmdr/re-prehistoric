import { copyFileSync, mkdirSync } from 'node:fs';

mkdirSync('src/generated', { recursive: true });
copyFileSync('port/target/wasm32-unknown-unknown/release/prehistorik.wasm',
  'src/generated/prehistorik.wasm');

# Prehistorik Web

Play Prehistorik in a browser with the [WebAssembly port](port/README.md), or browse the original DOS assets with the JavaScript viewer.

**[Play online](https://www.decompile.tools/re-prehistoric/game.html)** · **[Open the asset viewer](https://www.decompile.tools/re-prehistoric/viewer.html)**

Bring your own DOS copy. Select `HISTORIK.EXE`, `FILESA.CUR`, `FILESA.VGA`, `FILESB.CUR` and `FILESB.VGA` together in the browser. The game files stay on your device.

The [Pages workflow](.github/workflows/pages.yml) builds and tests each push to `main` without the DOS files. It checks the output and deploys only `dist/`. The LAN server is for local use only.

## Run locally

Use Node.js 22.12 or newer, and stable Rust with Cargo. The player builds directly from Rust and has no C build step.

```sh
rustup target add wasm32-unknown-unknown
npm install
npm run dev
```

Keep the original files in `game/`. Open the printed local URL and choose **Play Prehistorik** or **Open asset viewer**.

### Play at `/game.html`

The player loads `HISTORIK.EXE`, `FILESA.CUR`, `FILESA.VGA`, `FILESB.CUR` and `FILESB.VGA` from the development server. On a hosted build, select all five together. The browser verifies the release and reads your files locally.

Choose **Play game** and press **Space** at each title prompt. Move with **← →**, jump or climb with **↑**, climb down or enter with **↓**, and swing with **Space**. **F10** pauses or resumes. **Esc** returns to the launcher. See [controls and implementation notes](port/README.md) for mouse, touch, gamepad and sound options.

### Play on a trusted local network

Run `npm run lan` with the five files in `game/`. Open the printed address on a device on the same network. Everyone who can reach the server can download those five files. It serves the built site and those files only. Stop it with Ctrl+C. To choose another private interface or port, set `LAN_HOST` or `LAN_PORT` (default 5178). Run `npm run build:lan` to update a running server, then reload the page to start a new session.

### Explore at `/viewer.html`

On the development and LAN servers, the viewer opens the available game files automatically. For a hosted build, drag the four `FILESA/FILESB.CUR/VGA` archives onto the page or use **Open files**. The viewer works without the executable. Opening a new collection replaces the current one.

Use **/** to search by filename, source, category, symbol or game text. Use the arrow keys to browse results. On a phone, use **Browse assets** for the full list or swipe along the thumbnail strip.

Hover over a screen to see pixel coordinates and color, then select a palette swatch to copy its hex value. Double-click to zoom, drag to pan, and press **Esc** to leave the expanded view. Select a sprite to inspect it and save a transparent PNG.

### Explore recovered game data

Select the matching `HISTORIK.EXE` to read the embedded tables. Include all four archives for rendered animation frames. The shortcuts above the list also work as direct links.

- **[Animations](viewer.html#animations)** shows 22 views of the frame tables and 17 sequences calculated by the recovered code. Step through poses, change the sprite set or save a transparent PNG. The preview rate controls inspection. Gameplay advances according to movement, timers and events. Sprite queue IDs start at 1. Level 6 stamps start at element index 0.
- **[Enemies](viewer.html#enemies)** shows all 11 patrol specifications, their signed walk offsets, unused words and spawn records by level and internal room ID. Use the map button on a spawn row to open its room. The two alternating specifications share the same six spawns.
- **[Palettes](viewer.html#palettes)** shows all six VGA presets with stored components, DAC values and expanded RGB. Click a swatch to copy its hex value or export a GIMP palette.
- **[Game text](viewer.html#text)** includes five setup languages, captions, DOS borders, the score tally and the 15 disk prompts from `JUMBO.EXE` in `FILESA.CUR`. The text view preserves DOS spacing and decodes CP437. TXT exports use UTF-8. JSON retains labels and offsets.

The type selector also includes room objects, item and score tables, color remaps, OPL and MIDI effect data, keyboard mappings, cursor byte tables and DUR collision runs. For tables in the executable, offsets are relative to DGROUP. Disk prompt offsets start at the decoded string pool. Calculated poses cite the recovered C routines. All structured views offer JSON export.

### Browse levels at `/viewer.html#levels`

Choose **Levels** to see all seven stages. On a hosted build select `HISTORIK.EXE` together with the four archives. The player and level explorer check the same release hashes. Individual asset previews still work without the executable.

Use the room selector, thumbnail strip or left and right arrows. Gold links lead to caves and bonus rooms and back to the room containing the entrance. **Objects** toggles the first object pass over the static scene. **Collision** highlights solid pixels in cyan. **Save PNG** exports the selected layers at 320 × 200.

The [Rust level explorer](port/src/game/explorer.rs) reads the room records from the executable and shares the game's stage and terrain routines. Levels 3 and 5 use the resource sets numbered 5 and 3, respectively. Room labels start at 01 and the header shows the original internal ID. The 53 bonus rooms use the global destination IDs from the door records.

These are isolated snapshots. They use the initial object state, a forward traversal of the scrolling backdrop and a fresh random seed. Player actions, hidden pickups, animation timing and previous visits can change the scene during play. The three boss previews use the first arena frame. Boss movement uses separate logic, so the terrain overlay is available in the other 131 rooms only.

## Viewer features

- Archive directory parsing and original LZSS decompression.
- All fullscreen PC1 images, MAT sprites/tiles, and monochrome font glyphs.
- VOC sound playback and WAV download.
- MDI music playback with an approximate FM synthesizer and PC-speaker-style square waves.
- Type and source filters, exports of screens, sprites, stored bytes and decoded files, and a hex inspector for other assets.

The viewer approximates AdLib synthesis and infers standalone MAT sheet palettes from level backgrounds. Animation previews use the Rust renderer’s first room or boss arena palette for each level, with distinct bonus and shaft palettes. The player uses the recovered sequencer and Nuked-OPL3. The [DOS reconstruction](rebuild/README.md) documents the game code and the role of [DUR terrain data](docs/dur-format.md).

## Verify and build

```sh
npm test
npm run build
npm run preview
```

The development server, tests and production build run `npm run wasm` automatically. Tests cover malformed inputs, archive members, the campaign and the DOS rebuild. Integration tests skip when their original files or DOS tools are missing.

The build writes `dist/` and excludes original game files. File verification works over HTTP. Web MIDI and gamepad input may require HTTPS or localhost. Relative asset URLs support GitHub Pages project paths.

## Layout and sources

`src/formats.js` contains binary decoders, `src/music.js` contains music parsing/playback, and `src/viewer.js` manages imports and navigation. The executable readers in `src/embedded.js` follow `rebuild/symbols.txt` and the recovered C code. The viewer uses `src/catalog.js` for search and grouping, `src/inspector.js` for previews and exports, and `src/ui.js` for shared controls. Format research and attribution are in [docs](docs/README.md), based on [ModdingWiki](https://moddingwiki.shikadi.net/wiki/Prehistorik). Build tooling follows the [Vite guide](https://vite.dev/guide/).

The player uses `port/` for the Rust/Bevy game, `src/runtime.js` for WebAssembly loading and `src/game.js` for browser input and output. The original files, build directories and generated WebAssembly are ignored by Git.

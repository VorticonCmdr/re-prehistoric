# Repository Guidelines

## Project Structure & Module Organization

This project ports Prehistorik to HTML and vanilla JavaScript. `viewer.html` is the asset explorer; `index.html` is the landing page. Binary decoders live in `src/formats.js`, music parsing and playback in `src/music.js`, and interface code in `src/viewer.js`. Styles are in `src/style.css`. Format references and attribution live in `docs/`; executable tests live in `test/`.

Original DOS binaries and archives belong in `game/`. They are ignored by Git and excluded from production builds. Preserve their filenames and bytes. Do not commit extracted original assets, screenshots containing game artwork, or generated binaries.

## Build, Test, and Development Commands

Use Node.js 22.12 or newer.

- `npm install`: install dependencies from the package lock.
- `npm run dev`: start Vite; open the printed URL with `/viewer.html`.
- `npm test`: run Node's built-in test runner.
- `npm run build`: create the static site in `dist/`.
- `npm run preview`: inspect the production build locally.

The viewer can fetch local `game/` files during development. Hosted builds require users to select their own original archives. Keep relative URLs compatible with GitHub Pages project paths.

## Coding Style & Naming Conventions

Use ES modules, two-space indentation, semicolons, camelCase functions and variables, and descriptive lowercase module filenames. Keep binary parsing independent of DOM and audio APIs. Validate offsets, lengths, and allocation bounds before reading untrusted files. Use explicit endianness in every multibyte read. No formatter or linter is configured.

## Testing Guidelines

Use `node:test` and `node:assert/strict`; name tests `*.test.js`. Cover malformed input and behavior discovered in the original files. Asset integration tests skip when the ignored archives are absent. Run tests and the production build after decoder changes, then visually verify representative images, transparency, search, and playback in the browser. Distinguish approximate music synthesis from exact OPL emulation.

## Commit & Pull Request Guidelines

The repository starts without an established commit history. Use imperative subjects such as `Add MAT sprite decoder`. Describe behavior, relevant format assumptions, and validation results in pull requests. Link issues where available. Keep original game data and generated output out of commits.

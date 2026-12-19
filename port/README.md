# Prehistorik WebAssembly player

Follow the [project setup](../README.md) and open `/game.html`. Use the five files from the same DOS release as the [reconstruction](../rebuild/README.md). The player checks sizes and SHA-256 digests before using any tables. The development and LAN servers read from `game/`. The production page reads local files selected by the player and sends none of their contents to a server.

## Controls

| Action | Keyboard |
| --- | --- |
| Start, advance a title prompt or swing the club | Space |
| Move | Left, Right |
| Jump or climb up | Up |
| Enter or climb down | Down |
| Toggle the game's master volume or effects flag | F2 or F3 respectively |
| Pause or resume | F10 |
| Mute all output | M |
| Toggle fullscreen | F |
| Leave fullscreen or return to launcher | Esc |

The numeric keypad also accepts 4, 6, 8 and 2. A left click in the running game activates mouse movement and fires. Move over the canvas to steer. A direction key or Space returns control to the keyboard. The player scales relative motion to the mouse coordinates used by `events.c` and applies its dead zone on BIOS ticks.

On touchscreens use the direction buttons and **Club**. On a standard gamepad use the D-pad or left stick, button 0 to swing and button 1 to jump. Switching away from the tab pauses play. Returning to the launcher discards the session.

## What runs where

The player is a single Rust WebAssembly module. The recovered C and assembly in [rebuild](../rebuild/) are the reference for the port. No DOS instructions execute in the browser. The player builds without the reference sources, C tools or an x86 emulator.

* [game](src/game/) contains the Rust translations of the [campaign](src/game/campaign.rs), all seven stages, object and player updates, terrain, sprites, palette, HUD and music drivers. [Game](src/game/mod.rs) keeps the packed records at [their original byte offsets](src/game/layout.rs). Little-endian reads, 16-bit writes, shared offsets and wrapping collision addresses preserve the original data relationships. The first 64 KiB correspond to the DOS data group.
* [data.rs](src/game/data.rs) reads the initialized data group at offsets `0x0084..0x8708` from HISTORIK.EXE, including room layouts, object records, animation and sound tables, and strings. It translates relocated pointers to offsets. [archive.rs](src/game/archive.rs) reads the archive directories and decompresses their contents. [runtime.js](../src/runtime.js) checks release hashes and passes the five original files to Rust. The launcher uses the viewer's decoder for its static preview.
* [lib.rs](src/lib.rs) schedules four ordered Bevy systems. Each update polls the Rust campaign future, scans the display, mixes audio and sends the result to the browser. [platform.rs](src/game/platform.rs) yields at the original display waits. On the next refresh Rust resumes the same loop with new input. The only host imports present the image and audio, emit MIDI bytes and report errors.
* [video.rs](src/video.rs) decodes PC1 and MAT data, blits masked and mirrored shapes, and converts the indexed pages to RGBA for Canvas. The campaign controls drawing order, scrolling and wipes.
* [audio.rs](src/audio.rs) schedules the recovered music sequencer from the programmable interval timer. Its fractional counter follows [timer.asm](../rebuild/asm/timer.asm) and its pitch conversion follows [pitch.asm](../rebuild/asm/pitch.asm). Sound Blaster uses FM music and VOC samples. AdLib uses FM for effects too. PC speaker uses the game's alternate tracks. MT-32 sends MIDI to the first available Web MIDI output and needs a compatible external synthesizer. **No sound** keeps the game clock running.

## Browser adaptations

This port targets the 320 × 200 planar VGA game. Browser controls replace DOS hardware detection, setup, disk prompts and joystick calibration. The alternate DOS video drivers are outside this build. The 80-column tally uses the game's 8 × 8 character set in place of a BIOS font. The browser schedules 70 refreshes per second and outputs 630 mono samples per refresh at 44.1 kHz. Pause freezes both gameplay and audio. These choices do not establish cycle-accurate VGA, timer or sound hardware behavior.

## Build and verification

Run `npm run wasm` after changing Rust while Vite is running. It creates `src/generated/prehistorik.wasm`. The usual `npm run dev`, `npm test` and `npm run build` commands also build the module before starting. The web build does not require the DOS toolchain or an installed copy of the game.

Run `cargo test --locked --manifest-path port/Cargo.toml` for the Rust tests. With local game files present, one test boots the native Bevy app through the first room. Use `ALL_SOUND_MODES=1 npm test` to run the full scripted campaign in all five sound modes. By default the full campaign runs in Sound Blaster mode and each other mode has a startup check.

[The integration tests](../test/game.test.js) drive the same Wasm module as the browser. They compare title pixels against the decoded image, move the player into the second room, check input and sound modes, and exercise game over and restart. For campaign coverage they set up room entries and late fight states in memory. The game then runs room initialization, collisions, boss finishing blows, stage exits, score tallies, victory and restart. The tests cover 76 main rooms, two caves, 53 bonus rooms and three boss stages. For each mode the test checks a reference frame count and SHA-256 digest recorded from the previous player running the recovered C gameplay. It hashes each refresh's RGBA pixels followed by the mono float samples. These comparisons cover the scripted states, including transitions. They do not prove an uninterrupted playthrough using controls alone or bitwise equivalence to DOS hardware. The separate [DOS test](../test/rebuild.test.js) checks the byte-for-byte reconstruction when the local DOS tools are available.

FM synthesis uses [nuked-opl3 0.1.0](https://github.com/tgies/nuked-opl3-rs) by Tony Gies, Nuke.YKT and Daniel Balsom under [LGPL-2.1-or-later](../public/licenses/nuked-opl3.txt). Cargo pins the dependency in `Cargo.lock`. To relink with a modified copy, point the dependency in `Cargo.toml` to the local crate, refresh the lockfile with Cargo and run `npm run wasm`.

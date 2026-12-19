# Rebuilding HISTORIK.EXE

This reconstruction targets the 164,166-byte DOS executable with SHA-256
`5cea262f9610657af8b55c10b277ec30ffe99df35294d5f8c9f520a30e029c96`.

## Build

Run from the repository root with Python 3.9 or later. The local toolchain is
in the Git-ignored `rebuild/tc/` directory. On another machine, provide the
following tools.

- [emu2](https://github.com/dmsc/emu2) and NASM. The verified build used emu2 2021.01 and NASM 2.16.03. Set `EMU2` and `NASM` to absolute paths, put `emu2` and `nasm` in the toolchain directory, or install them on `PATH`.
- Borland Turbo C 1.5 for DOS, including Turbo Link 1.1. Put `TCC.EXE`, `TLINK.EXE`, `C0L.OBJ` and `CL.LIB` together in `rebuild/tc/` or set `TC15` to that directory.

With your original file at `game/HISTORIK.EXE`, run the extraction once.

```sh
python3 rebuild/extract.py
python3 rebuild/build.py --compare
```

The extraction checks the release hash before reading the game data. It writes
initialized tables, strings, cursor shapes, symbolic far pointers and storage
declarations into `rebuild/local/`. Rerunning it replaces these generated
files. The extracted region is DGROUP offsets 0084h through 8707h. It excludes
the program instructions, DOS header and Borland runtime.

If you built an earlier version of this reconstruction, rerun
`python3 rebuild/extract.py` to refresh the renamed data labels.

After extraction, `python3 rebuild/build.py` needs only the sources, the local
data includes and the tools. It checks the complete output against the known
SHA-256. Add `--compare` to also compare every byte with the original and report
the first difference. All outputs stay in `rebuild/build/`.

| File | Contents |
| --- | --- |
| `HISTORIK.EXE` | Rebuilt DOS executable with the release header |
| `linked.exe` | Unmodified Turbo Link output |
| `linked.map` | Segment layout and public symbols |
| `c_sizes.tsv` | Code segment length from each Turbo C object file |

The build uses a fresh temporary directory for each run. The web build is
independent. Keep all tools, generated data, maps and executables out of Git.

## What was recovered

All routines identified as compiler-generated game code are now in C. The
27 game C files account for **100,321 bytes** of the 116,157-byte game code
range from 0046Ah through 1CA26h. The 11 [assembly modules](asm/) account
for 15,834 bytes. [game.asm](game.asm) adds a byte of alignment after each of
`speaker.c` and `campaign.c`. These counts include tables and scratch space in
code segments. [farfree.c](farfree.c) supplies another 569 bytes in the
runtime, outside the game range. The rest of the runtime and startup come
from Borland's large-model library and startup object.

The build measures each C object's first OMF segment definition before
linking. Matching bytes give strong evidence for the compiler and memory
model. The original source names, types, file boundaries and choice of
assembler remain inferred. The remaining assembly uses patterns such as
explicit register saves, direct manipulation of segment registers, interrupt
stack switching and computed jumps. No known C routines remain in those
files.

### Reading the source

- Start with [levels.h](levels.h) for shared state and [room.h](room.h) for
  the 39 room object types. Each tag selects a layout in `union roomRecord`.
  [objects.c](objects.c) and [update.c](update.c) advance through the stream
  by each record's word count. `RECORD_WORDS` measures the selected member.
  The background pass in `startRoom` advances five words for a diagonal
  hazard even though its full record occupies six. `DIAGONAL_DRAW_WORDS`
  preserves that difference.
- [shape.h](shape.h), [sample.h](sample.h) and [bios.h](bios.h) describe the
  layouts shared by the loaders, drawing routines, sound code and BIOS calls.
  Some local unions give separate names to different uses of one stack slot.
- [symbols.txt](symbols.txt) maps shared names to DGROUP offsets.
  [extract.py](extract.py) names string targets by the slots that point to
  them, including the language and menu for setup text. Names reflect observed
  behavior. For example, the only known use of `stageResetWord` is a write
  at stage setup.
- In [game.asm](game.asm), `arguments` assigns word offsets relative to BP.
  The first argument follows the saved BP and the far return address at
  `[bp+6]`. Labels starting with a dot belong to the enclosing routine.
  A `cs:` override accesses a table or scratch storage in the code segment.
- For graphics, follow [video.c](video.c) into the assembly module for the
  active display. CGA and Tandy split scanlines across banks, EGA uses
  separate bit planes, and packed VGA stores one byte per screen pixel.

### Finding constants

- [play.h](play.h) defines player movement, health, room transitions and
  resource IDs. [stage.h](stage.h) defines campaign stage numbers and terrain
  fields. Stages three and five use each other's numbered resources.
  [arena.h](arena.h) holds the shared boss arena geometry and health bar.
- [display.h](display.h) describes screen layouts, palettes, ports and
  registers. [dialog.h](dialog.h) names box sizes and centering options.
  [input.h](input.h) lists interrupt vectors, mouse calls and keyboard codes.
  Explicit key release values keep Turbo C's byte comparisons in the handler.
- [storage.h](storage.h) covers DOS file modes and buffer limits.
  [sound.h](sound.h) identifies arrangements and voices. [midi.h](midi.h)
  defines MIDI status bytes and MPU commands.
- C files keep single-module constants near their uses. Enums group related
  values. Macros retain the integer widths and signedness needed for large
  offsets and far pointers. The assembly uses `equ` in [game.asm](game.asm)
  for shared values and in each module for device-specific details.

The names describe inferred roles. Literal data includes animation poses,
individual drawing coordinates, MIDI channel and patch assignments, and the
port and IRQ choices shown in setup. Unrolled pixel conversions retain their
individual bit patterns so the order of the bits is visible.

### C source map

| Load start | Source | Behavior |
| --- | --- | --- |
| 0046Ah | [samples.c](samples.c) | Sample playback and speaker control |
| 00521h | [video.c](video.c) | Screen modes, palettes, glyphs, sprites, clipping and transitions |
| 041E0h | [text.c](text.c) | Dialog boxes, bitmap text and string formatting |
| 04D41h | [files.c](files.c) | Disk access, archives, sprite and image decoding, audio loading |
| 0847Fh | [events.c](events.c) | Keyboard, mouse, joystick, interrupts, cursor drawing and timing |
| 0CFABh | [setup.c](setup.c) | Setup menus and hardware detection |
| 0ECDAh | [sequence.c](sequence.c) | Track parsing, delta times and tempo |
| 0F750h | [music.c](music.c) | Music selection and MIDI channel assignments |
| 0FE00h | [adlib.c](adlib.c) | OPL channels, patches, pitch and rhythm |
| 108FCh | [voice.c](voice.c) | CT-VOICE driver calls and VOC playback |
| 10A78h | [speaker.c](speaker.c) | PC speaker notes |
| 110C2h | [main.c](main.c) | Allocation, configuration, memory and screen setup |
| 11D13h | [shutdown.c](shutdown.c) | Resource release and mode restoration |
| 11F30h | [level1.c](level1.c) | First stage |
| 1276Dh | [level5.c](level5.c) | Fifth stage, resource set 3 |
| 13616h | [level3.c](level3.c) | Third stage, resource set 5 |
| 13CF7h | [level2.c](level2.c) | First boss and shared arena movement |
| 14CC7h | [level4.c](level4.c) | Second boss |
| 154F3h | [level6.c](level6.c) | Third boss |
| 15B2Ch | [level7.c](level7.c) | Final stage |
| 163C3h | [sprites.c](sprites.c) | Dirty rectangles, sprite queue and mirroring |
| 170A9h | [hud.c](hud.c) | Points, level numbers and status text |
| 1759Fh | [palette.c](palette.c) | Palette presets and bonus rooms |
| 17F79h | [terrain.c](terrain.c) | Terrain layout and collision masks |
| 1823Bh | [objects.c](objects.c) | Room objects, player movement, enemies and status bar |
| 1A043h | [update.c](update.c) | Per-frame object behavior and collisions |
| 1BD76h | [campaign.c](campaign.c) | Sound effects, title, stage progression and ending |
| 1CD64h | [farfree.c](farfree.c) | Large-model heap free list |

The map entry for `_MAIN` is 110C:009C. Convert a segment and offset to a load
address with `segment * 16 + offset`. Add 2000h for a file offset.
[symbols.txt](symbols.txt) uses DGROUP offsets. Rerun extraction after
changing those labels.

### Assembly source map

| Load start | Source | Behavior |
| --- | --- | --- |
| 09B44h | [cga.asm](asm/cga.asm) | DOS critical error, sample output, CGA and monochrome drawing |
| 0AC7Ah | [joystick.asm](asm/joystick.asm) | Game port sampling |
| 0AD55h | [planar.asm](asm/planar.asm) | Bit reversal, sprite flipping and planar graphics |
| 0C242h | [tandy.asm](asm/tandy.asm) | Tandy graphics |
| 0CAAAh | [vga.asm](asm/vga.asm) | VGA graphics and DAC writes |
| 107D0h | [dispatch.asm](asm/dispatch.asm) | CT-VOICE driver entry points |
| 10AD8h | [midi.asm](asm/midi.asm) | MIDI port I/O |
| 10B0Ch | [unpack.asm](asm/unpack.asm) | Input buffer and decompression |
| 1C7CAh | [opl.asm](asm/opl.asm) | OPL register writes |
| 1C806h | [pitch.asm](asm/pitch.asm) | Pitch calculation and OPL output |
| 1C8D6h | [timer.asm](asm/timer.asm) | Programmable interval timer and music interrupt |

## How to verify the match

1. Turbo C 1.5 runs under emu2 with `-ml -G -O -Z -c`. The `-zC` option names the code segment. [layout.asm](layout.asm) establishes segment order. The runtime routine in `farfree.c` is compiled without `-G` because the supplied library implementation is five bytes longer than the release's.
2. Level 4 and level 7 also use `-y`. With line records enabled, source spacing affects Turbo C's branch optimization. [build.py](build.py) expands the `/* TC15 lines N */` markers into blank lines before compilation. Changing line breaks in those files can change the output.
3. NASM emits OMF objects. [encoding.inc](encoding.inc) selects the register-destination encodings used in the assembly. Turbo Link 1.1 runs under emu2 and links the objects with `C0L.OBJ` and `CL.LIB`. Object order puts the driver signature, Hercules tables, cursors and animation arrays in their original positions within the data segment.
4. The raw linker output matches the complete 155,974-byte load image and all 1,917 relocation locations. The build reserializes the 8,192-byte MZ header to set the minimum allocation to 02A8h, move the relocation table from 22h to 1Ch, sort and normalize the relocations and zero-fill remaining header space. It leaves every byte after the header intact.
5. Run `node --test test/rebuild.test.js`. [The test](../test/rebuild.test.js) extracts data in an isolated tree, removes its reference copy, rebuilds and checks the C byte counts, load image, relocations and whole file. It then edits six C files, one shared header and three assembly files and checks that verification rejects the result. It expects exactly 21 changed bytes in the corresponding code ranges. Eight come from the VGA line macro and five from changing `MAX_HEALTH` in [play.h](play.h).

Turbo C emits nine warnings about an unused sprite variable, uninitialized
slots in hardware detection and blitter calls, and glyph routines that return
without a value on some paths. Those constructs preserve the release's code
generation. The C also retains unchecked indexing and other DOS behavior.
Use the web project's validated parsers for untrusted input.

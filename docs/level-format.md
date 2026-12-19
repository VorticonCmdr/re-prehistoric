# Embedded level format

Level layouts reside inside `HISTORIK.EXE`, rather than separate level files. The source describes 16×16 tiles, a 320×200 viewport, and two layers.

## Floppy-version offsets

Each listed level has 19 screens. These offsets are version-specific and have not been validated against this checkout's executable.

| Level | Heights | Sizes | Object data |
| --- | --- | --- | --- |
| 1 | 0x21668 | 0x21A06 | 0x21A2E |
| 3 | 0x216C6 | 0x2333A | 0x23362 |
| 5 | 0x21738 | 0x247BA | 0x247E0 |
| 7 | 0x219AE | 0x257C6 | 0x257EE |

Heights and sizes are UINT16LE arrays. Each screen has size+1 consecutive six-byte records:

| Field | Type |
| --- | --- |
| X position | INT16LE |
| Y position | INT16LE |
| Tile index | UINT16LE |

Tile indices reference the level's `ELEML#.MAT`. Height controls the screen's death-trigger threshold.

## Limitations

Level-specific executable routines hardcode behavior, including secret-area transitions. Editing object lists alone cannot reproduce all features. CD-version offsets differ; tile semantics and other structures remain partially documented.

## Source

[Prehistorik Level Format](https://moddingwiki.shikadi.net/wiki/Prehistorik_Level_Format), credited to KeenRush, with a parsing example credited to CTPAX-X Team.


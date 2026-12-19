# Graphics and sound configuration

## Wiki description

The [Prehistorik page](https://moddingwiki.shikadi.net/wiki/Prehistorik) labels `GRAWAGA.CFG` as text storing graphics/sound mode. It states that removing this file causes the game to enter setup mode. No field-level specification is provided.

## Local observations

In this checkout, `game/GRAWAGA.CFG` and `game/mt32/GRAWAGA.CFG` each contain seven bytes:

```text
45 56 52 43 00 00 00
```

The trailing NUL bytes mean these files should not be handled as ordinary editable text despite the wiki's classification.

`game/CRAWAGA.CFG` and `game/sb16/CRAWAGA.CFG` each contain the single byte `1A`. The linked page does not document this second filename or its byte semantics.

## Launcher behavior

`game/run.bat` copies the selected sound-profile directory into the game directory before launching. Preserve both filenames and raw bytes. The field meanings below follow the six reads in [main.c](../rebuild/main.c) and the device calls in [setup.c](../rebuild/setup.c).

| Offset | Size | Meaning |
| --- | --- | --- |
| 0 | 1 | Language code |
| 1 | 1 | Graphics mode |
| 2 | 1 | Sound mode |
| 3 | 1 | Controller |
| 4 | 2 | Sound Blaster I/O port, little-endian |
| 6 | 1 | Sound Blaster IRQ |

An initial argument beginning with `R` or `r` forces setup. The game also enters setup when opening `GRAWAGA.CFG` fails. These observations apply to the local executable. The purpose of `CRAWAGA.CFG` remains unverified.


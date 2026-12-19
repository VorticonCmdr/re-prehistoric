# MDI music format

Prehistorik uses `.mdi` for background music; names ending in `buz.mdi` identify PC-speaker versions. Archive-level compression is described in [CUR](cur-format.md).

## Container and events

MDI uses a standard Type-0 MIDI container with additional FM/OPL instrument events. Ordinary MIDI players may ignore these events and produce different instrumentation.

Sequencer-specific meta events begin with `FF 7F`, a variable-length payload size, and a manufacturer identifier. AdLib's identifier is `3F`; a UINT16BE opcode follows.

| Opcode | Payload |
| --- | --- |
| 1 | 29 bytes: channel plus instrument patch |
| 2 | One byte: melodic (0) or rhythm (1) mode |
| 3 | One byte: pitch-bend range, 1–12 |

The patch contains modulator and carrier register structures plus two waveform selectors. Refer to the linked instrument-bank specification rather than assuming register layout.

Channel aftertouch controls volume. Note velocity also changes channel volume; a note-off with note number zero can stop the previous note.

## Sources

[MDI Format](https://moddingwiki.shikadi.net/wiki/MDI_Format) and [AdLib Instrument Bank Format](https://moddingwiki.shikadi.net/wiki/AdLib_Instrument_Bank_Format).


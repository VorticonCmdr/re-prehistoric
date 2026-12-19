# VOC sound format

Prehistorik uses Creative Voice files (`.voc`) for sound effects.

## Header

Numbers are little-endian. The header contains the 19-byte signature `Creative Voice File`, byte `1A`, then three UINT16LE values: data offset/header size, version, and checksum. The checksum is `(~version + 0x1234) & 0xFFFF`.

## Blocks

Each ordinary block starts with a one-byte type and UINT24LE payload length. Type 0 is a single-byte terminator with no length.

| Type | Purpose |
| --- | --- |
| 1 | Legacy audio with frequency divisor and codec |
| 2 | Audio continuation |
| 3 | Silence |
| 4 | Synchronization marker |
| 5 | Text |
| 6 / 7 | Repeat start/end |
| 8 | Extended legacy audio settings |
| 9 | Audio with explicit rate, bit depth, channels, codec |

For type 1, sample rate is `1000000 / (256 - divisor)`. Type 9 has a 12-byte metadata prefix before audio. Codecs include unsigned 8-bit PCM, signed 16-bit PCM, and Creative ADPCM.

Do not assume every block contains samples or every file uses the same codec.

## Source

[VOC Format](https://moddingwiki.shikadi.net/wiki/VOC_Format), adapted from MultimediaWiki.


# Titus SQZ compression

Prehistorik's original floppy release uses `FILECODE.SQZ`; the CD release uses `PREH.SQZ` for its compressed/obfuscated executable. Neither is present as a standalone file in this checkout.

## Header

| Field | Encoding | Meaning |
| --- | --- | --- |
| Size high | Byte | Low nibble supplies decoded-size bits 16–19 |
| Method | Byte | 0x10 selects LZW; otherwise Huffman/RLE |
| Size low | UINT16LE | Decoded-size bits 0–15 |

Decoded size is `((sizeHigh & 0x0F) << 16) | sizeLow`.

## Compression branches

LZW reads most-significant bits first, starts with nine-bit codes, grows to twelve bits, and limits the dictionary to 4096 entries. Normally clear/end codes are 0x100/0x101; the CDRUN variant reverses them. The Prehistorik page directs users to the reference Perl implementation's `altlzw` option.

Huffman/RLE adds a UINT16LE tree-byte length and 16-bit tree entries. Bit 15 distinguishes leaves; internal values reference child byte offsets. Decoded symbols feed an additional run-length stage.

## Sources

[Titus Interactive SQZ Compression](https://moddingwiki.shikadi.net/wiki/Titus_Interactive_SQZ_Compression) and [Prehistorik](https://moddingwiki.shikadi.net/wiki/Prehistorik). Follow the full algorithm reference for dictionary timing and RLE escape cases.


# MAT graphics format

`.mat` files contain Prehistorik sprites and level tiles. Extract and remove any [CUR-layer compression](cur-format.md) before interpreting the graphics structure.

## Layout

All listed integers are big-endian.

| Field | Type | Meaning |
| --- | --- | --- |
| Image count | UINT16BE | Number of subsequent image blocks |
| Width | UINT16BE | Image width |
| Height | UINT16BE | Image height |
| Data size | UINT16BE | Compressed payload length |
| Payload | Bytes | Image data |

Repeat the image block for each image. A nonzero data size indicates that many bytes of [LBM-style RLE](lbm-format.md) data. Zero indicates uncompressed pixels, not an empty image.

## Incomplete details

The source describes EGA graphics with five planes and a shared palette, but leaves plane arrangement and transparency unresolved. It does not adequately specify the raw payload length when data size is zero. Its prose also mentions a signature byte absent from the header table. Resolve these gaps against actual files before implementing a decoder.

## Source

[MAT Format](https://moddingwiki.shikadi.net/wiki/MAT_Format), reverse-engineered by Szevvy.


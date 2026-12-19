# LBM / PC1 image format

The Prehistorik page maps `.pc1` files to LBM and describes them as 320×200 fullscreen images. Remove [CUR compression](cur-format.md) first.

## Container

The general LBM specification uses IFF chunks. The outer `FORM` has a UINT32BE length and an `ILBM` or `PBM ` type. Chunk lengths exclude padding; odd payload lengths receive an extra byte.

| Chunk | Purpose |
| --- | --- |
| BMHD | Dimensions, planes, masking, compression, aspect ratio |
| CMAP | Palette as RGB byte triples |
| BODY | Pixels |
| CRNG / CCRT | Optional palette cycling |

ILBM pixels use row-interleaved bitplanes, with optional masks. Plane zero contributes the least-significant color bit; the leftmost pixel uses the most-significant stored bit. PBM stores byte-oriented pixels.

## RLE and limitations

The linked page describes byte controls below 128 as literal runs of control+1 bytes, and controls above 128 as repeats of the next byte 257−control times. It describes 128 as ending decoding; verify that behavior against the target files before adopting it.

These are general LBM details; this checkout's PC1 headers and subtype have not been inspected.

## Source

[LBM Format](https://moddingwiki.shikadi.net/wiki/LBM_Format).


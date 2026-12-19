# DUR terrain collision data

The [ModdingWiki file list](https://moddingwiki.shikadi.net/wiki/Prehistorik)
identifies the extension. The details below come from the local archives and
the reconstructed [terrain routines](../rebuild/terrain.c).

`FILESA.CUR` contains `LEVEL1.DUR` and `LEVEL7.DUR`. `FILESB.CUR` contains
`LEVEL3.DUR` and `LEVEL5.DUR`. Each member is 960 bytes. The DOS routine at
load address 17F79h reads the entire member into DGROUP at 989Eh.

The game indexes the table with a 24-byte stride. Each of the 40 slots has
room for four triples of little-endian 16-bit integers. Each triple defines
one horizontal run.

| Byte offset in triple | Meaning |
| --- | --- |
| 0 | X offset, or −1 to end the list |
| 2 | Y offset |
| 4 | Width in pixels |

For each placed element, the game rounds X down to a multiple of 16, draws
the sprite, then marks collision pixels using the one-based element number
minus one as the slot index. The map is 320×200, one bit per pixel. The byte
offset is `y * 40 + (x >> 3)` and the mask is `0x80 >> (x & 7)`.

The original loop clips X and stops at a −1 X offset. It has no explicit
four-triple or Y limit. Some slots in the supplied files have no sentinel
within their 24 bytes. A new decoder should enforce bounds and report
ambiguous records. The role of every unused slot remains unverified.

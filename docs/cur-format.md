# CUR archive format

Used by both `.cur` and `.vga`, including this checkout's `game/FILESA.CUR`, `FILESB.CUR`, `FILESA.VGA`, and `FILESB.VGA`.

## Structure

| Field | Encoding | Meaning |
| --- | --- | --- |
| First data offset | UINT16LE | Start of the first member |
| Member size | UINT32LE | Stored byte count |
| Member name | NUL-terminated bytes | Uppercase filename |

Member entries follow the initial offset. A zero size terminates the directory without a filename. Member data is consecutive; calculate each offset by accumulating stored sizes. There is no magic signature. Validate directory bounds, filenames, and total sizes. Padding or trailing hidden data may exist.

## Compression

Compressed members begin with a UINT32BE decoded size, then a big-endian bitstream using LZSS: two length bits, eight distance bits, with length preceding distance. The code bit is 0 for escape and 1 for a length/distance pair.

The wiki identifies `.mdi`, `.pc1`, and most `.mat` members as compressed; `charset1.mat` is an exception. No explicit compression flag exists.

## Source

[CUR Format](https://moddingwiki.shikadi.net/wiki/CUR_Format), reverse-engineered by Malvineous. Consult it for unresolved zero-length-member behavior and implementation details.


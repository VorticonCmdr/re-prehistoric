# Prehistorik file formats

Concise references based on [ModdingWiki's Prehistorik page](https://moddingwiki.shikadi.net/wiki/Prehistorik), consulted on 2026-10-04. These are summaries, not complete decoder specifications.

| Reference | Files / purpose |
| --- | --- |
| [CUR](cur-format.md) | `.cur`, `.vga` game-data archives |
| [DUR](dur-format.md) | `.dur`, terrain collision runs |
| [MAT](mat-format.md) | `.mat` sprites and tiles |
| [MDI](mdi-format.md) | `.mdi` background music |
| [LBM / PC1](lbm-format.md) | `.pc1` fullscreen images |
| [VOC](voc-format.md) | `.voc` sound effects |
| [SQZ](sqz-format.md) | Compressed executable |
| [CFG](cfg-format.md) | Graphics/sound configuration |
| [Levels](level-format.md) | Level structures inside `HISTORIK.EXE` |

This checkout contains four archives in `game/`; many listed formats are archive members rather than standalone files. Preserve original binaries before extraction or editing. LE and BE mean little-endian and big-endian respectively. Specification claims come from the linked sources; local observations are explicitly labeled.


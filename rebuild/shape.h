/* One 20-byte descriptor per sprite, tile or font glyph. The large-model
   far pointers are four bytes. end is cumulative across 64000-byte banks.
   stride is measured in the units expected by the selected video driver. */
struct shape {
  word width, height, compressed;
  unsigned long end;
  byte *pixels;
  word stride;
  byte *original;
};
extern struct shape *shapes;

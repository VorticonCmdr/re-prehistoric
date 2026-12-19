/* Packed one-bit speaker samples share a single allocation. */
struct sample {
  byte *data;
  word length, end;
};
extern struct sample *samples;

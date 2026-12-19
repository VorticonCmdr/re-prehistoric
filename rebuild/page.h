/* Large-model pointers occupy four bytes. Each video page is 24 bytes. */
struct page {
  byte *pixels;
  byte number, colors[16], ink, paper, transparent;
};

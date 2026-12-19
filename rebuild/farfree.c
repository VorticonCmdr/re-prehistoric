#define HEAP_HEADER_BYTES 4

/* Coalescing free list from the large-model runtime used by this release.
   Sizes count bytes, including the four bytes before the user pointer. */
typedef struct block {
  unsigned long size;
  struct block huge *next;
} Block;
extern Block huge *_Allocp;
extern void huge *_sbrk(long);
extern int _brk(void *);
#define BLOCK_END(previous) ((char huge *)(previous) + (previous)->size)

void farfree(void *ptr)
{
  Block huge *released, huge *previous;
  if (!ptr) return;
  released = (Block huge *)((char huge *)ptr - HEAP_HEADER_BYTES);
  /* Find the insertion gap in the circular address-ordered list, including
     the wrap from its highest address to its lowest. */
  for (previous = _Allocp; !(released > previous &&
      released < previous->next); previous = previous->next)
    if (previous >= previous->next && (released > previous || released < previous->next)) break;

  if (BLOCK_END(released) == (char huge *)previous->next) {
    released->size += previous->next->size;
    released->next = previous->next->next;
  } else released->next = previous->next;
  if (BLOCK_END(previous) == (char huge *)released) {
    previous->size += released->size;
    previous->next = released->next;
    released = previous;
  } else previous->next = released;

  /* If the coalesced block reaches the heap boundary, unlink it and return
     that span to the allocator. */
  if (BLOCK_END(released) == _sbrk(0L)) {
    for (previous = released; previous->next != released; previous = previous->next) {}
    previous->next = released->next;
    _brk((void *)released);
  }
  _Allocp = previous;
}

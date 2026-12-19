#include "display.h"
#include "storage.h"
#include "dialog.h"

enum {
  ARCHIVE_WORD_BYTES = 2, POOL_TRAILER_BYTES = 2, SAVE_ACCEPT = 1, SAVE_CANCEL = 2,
  CHANNEL_EXPANSION = 2
};
enum {
  NIBBLE_MASK = 15
};
enum {
  DRIVE_A = 1, DRIVE_B = 2, DRIVE_A_ERROR = 1, DRIVE_B_ERROR = 2, PATH_CAPACITY = 40
};
#define LOW_WORD 0xffff
#define INVALID_DRIVE 65535
#define OFFSET_MASK 0xffffUL
#define SAVE_FREE_BYTES 10000L
#define PACKED_COLUMN_REWIND 63992U
#define AUDIO_HEAP_RESERVE 20000UL
enum {
  IMAGE_PALETTE_STRIDE = 17, HISTORY_BYTES = 256, BYTERUN_NOP_MAGNITUDE = 128,
  BYTERUN_MAX = 127, DISC_FR = 0, DISC_IT = 3, DISC_DE = 6, DISC_ES = 9, DISC_EN = 12,
  PROMPT_DISC_B = 2, PROMPT_DISC_A = 1, PROMPT_ERROR = 0, CACHE_EXTRA = 300,
  STRING_BIAS = 50, TRANSFER_ENTRIES = 2, SAVE_PATH_CAPACITY = 20, ASK_LOAD = 6,
  LOAD_ERROR = 7, ASK_SAVE = 5, SAVE_ERROR = 8, PACKED_SOURCE_PLANES = 6,
  PIXELS_PER_GROUP = 8, TAG_BYTES = 4, TAG_CAPACITY = 5, IMAGE_ROW_BYTES = 160,
  DAC_REDUCTION = 2, BITMAP_HEADER_BYTES = 20, HEADER_COMPRESSION = 10,
  HEADER_MASK = 9, PACKED_PALETTE_SIZE = 32, RED_FIELD = 0xf00, GREEN_FIELD = 0xf0,
  BLUE_FIELD = 15, PACKED_FLAG_BYTES = 5000, BLOCK_COLUMNS = 40, BLOCK_ROWS = 25,
  BLOCK_SIDE = 8, TANDY_MASKED_BYTES = 8, NIBBLE_VALUES = 16, EXPANSION_BYTES = 18,
  CGA_MASKED_BYTES = 4, SIGNATURE_SIZE = 8, ALIGNMENT_MASK = 15, PARAGRAPH_SIZE = 16,
  SIGNATURE_OFFSET = 3
};

/* DOS archive selection, decompression and resource conversion. */
typedef unsigned char byte;
typedef unsigned word;
typedef unsigned long dword;
#include "page.h"

extern int open(char *, int, ...), close(int), read(int, void *, word);
extern int write(int, void *, word);
extern long lseek(int, long, int), filelength(int);
extern int stricmp(char *, char *), strcmp(char *, char *);
extern char *strcat(char *, char *);
extern void *malloc(word);
extern void free(void *), exit(int), appendString(char *, char *);
extern void setupUnpacker(), refillInput(void), unpackBlock(), clearDiskError(void);
extern word unpackedByteCount(void), diskError(void);
extern byte openBox(), fireButton(void);
extern void removeCursor(void), showCursor(void), waitInput(void), boxString();
extern void copyPage(), clearPage(), showDialog(void), closeDialog(void), saveDialog(void);
extern void shutdownGame(void), alertBox(word);
extern int paused(void);
extern char *spriteNames[], *imageNames[], *stringPool;
extern byte spriteColors[], imageColors[], alternateColors[], remap[], *pageColors;
extern byte planar, tandy, packed, cga, hercules, language, diskDrives, fixedDisk, visible;
extern byte boxCount;
extern struct page *activePage, page0, page1, page2, page3, page4;
extern word pageIndex, archiveIndex, *stringOffsets;
extern word cached, position, unpackPos, byteRun, inputFd, driveErrors, lastDrive;
extern dword unpackSize, cacheSize, memberLength;
extern byte *memberStart;
extern byte *cache;
extern char sizeByte;
extern char writeProbePathA[], writeProbePathB[], diskDriveADiscA[], diskDriveADiscB[],
    diskDriveBDiscA[], diskDriveBDiscB[], rootA[], rootB[];
extern char vgaDriveADiscA[], vgaDriveADiscB[], curDriveADiscA[], curDriveADiscB[],
    vgaDriveBDiscA[], vgaDriveBDiscB[], curDriveBDiscA[], curDriveBDiscB[];

#define SEG(pointer) ((word)((dword)(pointer) >> 16))
#define OFF(pointer) ((word)(pointer))

int baseMatches(char *path, char *name)
{
  register word character, baseLength;
  word nameLength;
  baseLength = 0; nameLength = 0;
  while (path[baseLength] != '.') ++baseLength;
  while (name[nameLength]) ++nameLength;
  if (baseLength != nameLength) return 0;
  for (character = 0; character < baseLength; ++character)
    if (path[character] != name[character]) return 0;
  return 1;
}

/* Sprite mappings are 16 bytes each. The corresponding image entries add one
   leading byte for the graphics mode. */
void spriteMap(char *path)
{
  register word index, paletteSlot;
  char *name;
  index = 0;
  for (;;) {
    name = spriteNames[index];
    if (baseMatches(path, name)) {
      index *= PALETTE_SIZE;
      for (paletteSlot = 0; paletteSlot < PALETTE_SIZE; ++paletteSlot)
          remap[paletteSlot] = spriteColors[index++];
      break;
    }
    ++index;
  }
}

byte imageMap(char *path)
{
  register word paletteSlot, index;
  byte mode;
  char *name;
  index = 0;
  for (;;) {
    name = imageNames[index];
    if (baseMatches(path, name)) {
      index *= IMAGE_PALETTE_STRIDE;
      mode = imageColors[index];
      for (paletteSlot = 1; paletteSlot < IMAGE_PALETTE_STRIDE; ++paletteSlot)
          remap[paletteSlot - 1] = imageColors[index + paletteSlot];
      return mode;
    }
    ++index;
  }
}

void selectImageColors(char *path)
{
  register word paletteSlot, index;
  char *name;
  index = 0;
  for (;;) {
    name = imageNames[index];
    if (baseMatches(path, name)) {
      index *= PALETTE_SIZE;
      for (paletteSlot = 0; paletteSlot < PALETTE_SIZE; ++paletteSlot)
          pageColors[paletteSlot] = alternateColors[index + paletteSlot];
      break;
    }
    ++index;
  }
}

void decompress(int fd, word limit)
{
  register word historyOffset, writeIndex;
  inputFd = fd;
  if (position) {
    /* Keep a 256-byte history window across buffer refills. */
    writeIndex = 0;
    for (historyOffset = unpackPos - HISTORY_BYTES; historyOffset < unpackPos; ++historyOffset)
        cache[writeIndex++] = cache[historyOffset];
    unpackPos = HISTORY_BYTES;
    position = HISTORY_BYTES;
  } else {
    unpackPos = position = 0;
    setupUnpacker(fd, (word)unpackSize & LOW_WORD, (word)(unpackSize >> 16),
                  SEG(cache), OFF(cache));
    refillInput();
  }
  cached = 0;
  unpackBlock(cached, unpackPos, limit);
  cached = unpackPos = unpackedByteCount();
}

word nextByte(int fd)
{
  if (position == cached) {
    if (!archiveIndex) {
      cached = read(fd, cache, (word)cacheSize);
      position = 0;
    } else decompress(fd, (word)cacheSize);
  }
  return cache[position++];
}

/* ByteRun1 sits above the archive bitstream. A nonnegative control copies
   control + 1 literals, a negative one repeats a byte, and -128 does
   nothing. */
void readMember(int fd, byte *dst, register word length)
{
  register word repeat;
  word written;
  char code, run, value;
  written = 0;
  if (!byteRun) {
    while (length--) *dst++ = nextByte(fd);
  } else {
    while (written != length) {
      code = nextByte(fd);
      if (code == -BYTERUN_NOP_MAGNITUDE) continue;
      if (code >= 0 && code <= BYTERUN_MAX) {
        run = 0;
        repeat = code + 1;
      }
      if (code < 0 && code >= -BYTERUN_MAX) {
        run = 1;
        repeat = -code + 1;
        value = nextByte(fd);
      }
      if (!run) {
        while (repeat--) {
          *dst++ = nextByte(fd);
          ++written;
        }
      } else {
        while (repeat--) {
          *dst++ = value;
          ++written;
        }
      }
    }
  }
}

word diskProtected(int drive)
{
  register word error;
  clearDiskError();
  if (!drive) open(writeProbePathA, OPEN_BINARY_INPUT);
  else open(writeProbePathB, OPEN_BINARY_INPUT);
  error = diskError();
  return error;
}

struct diskInfo { word clusters, total, bytes, sectors; };
extern void getdfree(byte, struct diskInfo *);
long freeSpace(void)
{
  struct diskInfo info;
  dword size;
  getdfree(0, &info);
  if (info.sectors == INVALID_DRIVE) return 0;
  size = info.clusters;
  size *= info.sectors;
  size *= info.bytes;
  return size;
}

#define CHECK_DISK(path, flag) \
  if ((fd = open(path, 1)) >= 0) { flag = 1; close(fd); }

void diskPrompt(byte error)
{
  register int fd, id;
  word box, which, color;
  byte foundDiscA, foundDiscB, spareDriveFlag, spareDiscFlag,
      cursorWasOn, promptSpare, page, promptPadding;
  cursorWasOn = 0;
  promptSpare = 0;
  promptPadding = 0;
  if (language == 'F') id = DISC_FR;
  if (language == 'I') id = DISC_IT;
  if (language == 'G') id = DISC_DE;
  if (language == 'S') id = DISC_ES;
  if (language == 'E') id = DISC_EN;
  if (!error) {
    foundDiscA = foundDiscB = spareDriveFlag = spareDiscFlag = 0;
    if (!(driveErrors & DRIVE_A_ERROR)) {
      CHECK_DISK(diskDriveADiscA, foundDiscA)
      CHECK_DISK(diskDriveADiscB, foundDiscB)
    }
    if (diskDrives > 1 && !(driveErrors & DRIVE_B_ERROR)) {
      CHECK_DISK(diskDriveBDiscA, foundDiscA)
      CHECK_DISK(diskDriveBDiscB, foundDiscB)
    }
    if (foundDiscA) which = PROMPT_DISC_B;
    else which = PROMPT_DISC_A;
  } else which = PROMPT_ERROR;
  id += which;
  if (visible) {
    cursorWasOn = 1;
    removeCursor();
  }
  page = pageIndex;
  pageIndex = 0;
  copyPage(&page0, &page2, 0);
  activePage = &page0;
  if (planar || tandy) color = COLOR_MASK;
  else color = CGA_COLOR_MASK;
  box = openBox(0, 0, BOX_BANNER, color, CENTER_BOTH);
  boxString(box, id);
  showDialog();
  waitInput();
  closeDialog();
  --boxCount;
  activePage = &page1;
  pageIndex = page;
  if (cursorWasOn) showCursor();
  (void)promptSpare;
  (void)promptPadding;
  (void)foundDiscB; (void)spareDriveFlag; (void)spareDiscFlag;
}

#define DRIVE_OPEN(fn, root, drive, mask) \
int fn(char *name) \
{ \
  register int fd; \
  char path[PATH_CAPACITY]; \
  path[0] = 0; \
  if (!fixedDisk) appendString(path, root); \
  appendString(path, name); \
  if (!fixedDisk && diskProtected(drive)) { driveErrors |= mask; return -1; } \
  fd = open(path, OPEN_BINARY_INPUT); \
  return fd; \
}

DRIVE_OPEN(openA, rootA, 0, DRIVE_A_ERROR)
DRIVE_OPEN(openB, rootB, 1, DRIVE_B_ERROR)

/* The first word gives the start of the payloads. Directory entries store
   lengths and terminated names. Sum preceding lengths to locate a member. */
int findMember(register int fd, char *name)
{
  register word nameIndex;
  word start;
  dword size, offset, length;
  char entry[PATH_CAPACITY];
  read(fd, &start, ARCHIVE_WORD_BYTES);
  offset = start;
  for (;;) {
    read(fd, &size, ARCHIVE_WORD_BYTES);
    read(fd, (byte *)&size + ARCHIVE_WORD_BYTES, ARCHIVE_WORD_BYTES);
    length = size;
    if (!length) return 0;
    nameIndex = 0;
    do {
      read(fd, entry + nameIndex, 1);
      ++nameIndex;
    } while (entry[nameIndex - 1]);
    if (!stricmp(name, entry)) {
      memberLength = length;
      lseek(fd, offset, 0);
      return 1;
    }
    offset += length;
  }
}

#define SEARCH(fn, file) \
  if ((fd = fn(file)) >= 0) { \
    if (findMember(fd, name)) return fd; \
    close(fd); \
  }
#define DRIVE_SEARCH(searchDrive, openArchive, vgaA, vgaB, curA, curB) \
int searchDrive(word graphics, char *name) \
{ \
  register int fd; \
  if (graphics) { SEARCH(openArchive, vgaA) SEARCH(openArchive, vgaB) } \
  else { SEARCH(openArchive, curA) SEARCH(openArchive, curB) } \
  return -1; \
}

DRIVE_SEARCH(searchA, openA, vgaDriveADiscA, vgaDriveADiscB, curDriveADiscA, curDriveADiscB)
DRIVE_SEARCH(searchB, openB, vgaDriveBDiscA, vgaDriveBDiscB, curDriveBDiscA, curDriveBDiscB)

void closeMember(int fd)
{
  close(fd);
  if (cache) free(cache);
  cache = 0;
  archiveIndex = 0;
}

#define READ_SIZE_BYTE() read(fd, &sizeByte, 1); value = sizeByte; value &= ALL_BITS

int openMember(char *name, byte useGraphics)
{
  register int fd, graphics;
  char path[PATH_CAPACITY];
  dword value;
  graphics = 0;
  path[0] = 0;
  if (useGraphics && (planar || tandy || cga || hercules || packed)) graphics = 1;
  appendString(path, name);
  fd = -1;
  cache = memberStart = 0;
  while (fd < 0) {
    driveErrors = 0;
    if (lastDrive == DRIVE_A) {
      fd = searchA(graphics, path);
      if (fd < 0 && diskDrives > 1) {
        fd = searchB(graphics, path);
        if (fd >= 0) lastDrive = DRIVE_B;
      }
    } else {
      fd = searchB(graphics, path);
      if (fd < 0) {
        fd = searchA(graphics, path);
        if (fd >= 0) lastDrive = DRIVE_A;
      }
    }
    if (fd < 0) {
      if ((diskDrives == 1 && (driveErrors & DRIVE_A_ERROR)) ||
          (diskDrives > 1 && (driveErrors & DRIVE_A_ERROR) &&
              (driveErrors & DRIVE_B_ERROR))) diskPrompt(1);
      else diskPrompt(0);
    }
  }
  position = cached = byteRun = 0;
  /* Leave room for the previous 256 bytes and a match that finishes past the
     requested limit. The compressed stream starts with a big-endian size. */
  cache = malloc((word)cacheSize + CACHE_EXTRA);
  if (archiveIndex) {
    READ_SIZE_BYTE();
    unpackSize = value;
    unpackSize <<= 8;
    READ_SIZE_BYTE();
    unpackSize += value;
    unpackSize <<= 8;
    READ_SIZE_BYTE();
    unpackSize += value;
    unpackSize <<= 8;
    READ_SIZE_BYTE();
    unpackSize += value;
  }
  return fd;
}

/* Undo the per-byte bias before scanning for terminators. The offset array
   indexes the resulting strings without allocating each one separately. */
void loadStringPool(char *name, word graphics)
{
  register word offset, stringIndex;
  int fd;
  dword length;
  char *textByte;
  word count;
  char ch;
  fd = openMember(name, graphics);
  readMember(fd, (byte *)&count, ARCHIVE_WORD_BYTES);
  length = memberLength;
  stringPool = malloc((word)length);
  if (!stringPool) exit(1);
  readMember(fd, (byte *)stringPool, (word)length);
  closeMember(fd);
  textByte = stringPool;
  length -= POOL_TRAILER_BYTES;
  while (length--) {
    ch = *textByte;
    ch -= STRING_BIAS;
    *textByte++ = ch;
  }
  stringOffsets = malloc(count * ARCHIVE_WORD_BYTES);
  if (!stringOffsets) exit(1);
  textByte = stringPool;
  offset = 0;
  stringOffsets[0] = offset;
  for (stringIndex = 1; stringIndex < count; ++stringIndex) {
    while (*textByte) {
      ++offset;
      ++textByte;
    }
    ++textByte;
    ++offset;
    stringOffsets[stringIndex] = offset;
  }
}

int diskQuestion(word id)
{
  register int result;
  byte box;
  result = 0;
  saveDialog();
  box = openBox(0, 0, BOX_BANNER, COLOR_MASK, CENTER_BOTH);
  boxString(box, id);
  showDialog();
  while (fireButton()) {}
  while (!result) {
    if (fireButton()) result = SAVE_ACCEPT;
    if (paused()) result = SAVE_CANCEL;
  }
  closeDialog();
  --result;
  return result;
}

extern char readRoot[], writeRoot[];
/* Save lists alternate far addresses and byte counts. A null address ends
   the list. */
#define TRANSFER(operation) \
  listIndex = 0; \
  while (data[listIndex]) { \
    segment = data[listIndex] >> 16; \
    offset = data[listIndex] & OFFSET_MASK; \
    transferBuffer = (byte *)(((dword)(word)segment << 16) | (word)offset); \
    operation(fd, transferBuffer, (word)data[listIndex+1]); \
    listIndex += TRANSFER_ENTRIES; \
  } \
  close(fd)

void readSave(char *name, dword *data, byte floppy)
{
  register int fd;
  char path[SAVE_PATH_CAPACITY];
  dword listIndex, segment, offset;
  byte *transferBuffer;
  if (floppy && !fixedDisk && diskQuestion(ASK_LOAD)) return;
  path[0] = 0;
  if (floppy && !fixedDisk) strcat(path, readRoot);
  strcat(path, name);
  if (!fixedDisk) {
    if (floppy) {
      if ((byte)diskProtected(0)) fd = -1;
      else fd = 0;
    }
  } else fd = 0;
  if (!fd) fd = open(path, OPEN_BINARY_INPUT);
  if (fd == -1) { alertBox(LOAD_ERROR); return; }
  TRANSFER(read);
}

void writeSave(char *name, dword *data, byte floppy)
{
  register int fd;
  char path[SAVE_PATH_CAPACITY];
  dword listIndex, segment, offset;
  byte *transferBuffer;
  if (!fixedDisk && diskQuestion(ASK_SAVE)) return;
  path[0] = 0;
  if (floppy && !fixedDisk) strcat(path, writeRoot);
  strcat(path, name);
  if (!fixedDisk) {
    if (floppy) {
      if ((byte)diskProtected(0) || freeSpace() < SAVE_FREE_BYTES) fd = -1;
      else fd = 0;
    }
  } else fd = 0;
  if (!fd) fd = open(path, CREATE_BINARY_RW, OWNER_RW);
  if (fd == -1) { alertBox(SAVE_ERROR); return; }
  TRANSFER(write);
}

int crossesBank(word start, word size)
{
  dword total, length;
  total = start;
  length = size;
  total += length;
  if (total > BANK_LIMIT) return 1;
  return 0;
}

#include "shape.h"
extern byte *buffers[];

#define START_SHAPES(graphics, readWord) \
  if (first) total = shapes[first - 1].end; else total = 0; \
  fd = openMember(name, graphics); \
  readWord(count); \
  start = first; end = start + count
#define NEXT_WORD(dst) \
  high = nextByte(fd); low = nextByte(fd); dst = (high << 8) + low
#define READ_WORD(dst) \
  readMember(fd, &high, 1); readMember(fd, &low, 1); dst = (high << 8) + low
#define SHAPE_HEADER(readWord) \
  readWord(shapes[shapeIndex].width); \
  readWord(shapes[shapeIndex].height); \
  readWord(shapes[shapeIndex].compressed)
#define STRIDE() \
  stride = shapes[shapeIndex].width >> PLANE_X_SHIFT; \
  pad = shapes[shapeIndex].width & PLANE_X_MASK; \
  if (pad) { pad = PLANE_PIXELS - pad; ++stride; }
/* The cumulative end counts bank padding as well as sprite data. Start a new
   bank if the requested span would cross the current one. */
#define STORE_SHAPE(bank, offset, length) \
  bank = total / BANK_LIMIT; \
  offset = total % BANK_LIMIT; \
  if (crossesBank(offset, length)) { \
    ++bank; offset = 0; total = (dword)bank * BANK_LIMIT; \
  } \
  dst = buffers[bank]; dst += offset; \
  shapes[shapeIndex].pixels = dst; shapes[shapeIndex].original = dst
#define END_SHAPE(length) \
  total = (length) + total; shapes[shapeIndex].end = total; free(saved)
#define FIVE_PLANES() \
  saved = plane0; plane1 = plane0 + size; plane2 = \
      plane1 + size; plane3 = plane2 + size; plane4 = plane3 + size
#define MASK_FIVE() \
  plane0[last] &= ALL_BITS << pad; plane1[last] &= ALL_BITS << pad; plane2[last] &= ALL_BITS << pad; \
  plane3[last] &= ALL_BITS << pad; plane4[last] &= ALL_BITS << pad

/* In the six-plane format the first five bits select the color. The last
   plane becomes bit 7, which the VGA blitter tests before writing a pixel. */
word loadPackedShapes(first, name, opaque)
word first;
char *name;
byte opaque;
{
  register word bit, bitIndex;
  byte *plane0, *plane1, *plane2, *plane3, *plane4, *mask, *dst, *saved;
  byte low, high, pad;
  word shapeIndex, row, stride, size, count, start, end;
  dword last, total;
  int fd;
  byte opacityBits, bits0, bits1, bits2, bits3, bits4, pixel;
  (void)opaque;
  START_SHAPES(1, NEXT_WORD);
  for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
    SHAPE_HEADER(NEXT_WORD);
    if (shapes[shapeIndex].compressed) byteRun = 1;
    else byteRun = 0;
    STRIDE();
    shapes[shapeIndex].stride = stride;
    size = shapes[shapeIndex].height * stride;
    plane0 = malloc(size * PACKED_SOURCE_PLANES);
    FIVE_PLANES();
    mask = plane4 + size;
    readMember(fd, plane0, size * PACKED_SOURCE_PLANES);
    for (row = 0; row < shapes[shapeIndex].height; ++row) {
      if (pad) {
        last = row * stride + stride - 1;
        MASK_FIVE();
        mask[last] &= ALL_BITS << pad;
      }
    }
    STORE_SHAPE(row, bit, size * PIXELS_PER_GROUP);
    for (row = 0; row < size; ++row) {
      opacityBits = *mask++;
      bits0 = *plane0++;
      bits1 = *plane1++;
      bits2 = *plane2++;
      bits3 = *plane3++;
      bits4 = *plane4++;
      for (bitIndex = 0; bitIndex < PLANE_PIXELS; ++bitIndex) {
        bit = FIRST_BIT >> bitIndex;
        if (bit & opacityBits) pixel = SPRITE_OPAQUE;
        else pixel = 0;
        if (bit & bits0) pixel |= 1;
        if (bit & bits1) pixel |= 2;
        if (bit & bits2) pixel |= 4;
        if (bit & bits3) pixel |= 8;
        if (bit & bits4) pixel |= 16;
        *dst++ = pixel;
      }
    }
    END_SHAPE(size * PIXELS_PER_GROUP);
  }
  closeMember(fd);
  return count;
}

/* Masked shapes put one coverage byte before the four plane bytes in each
   group of eight pixels. Opaque background tiles omit coverage. */
word loadPlanarShapes(first, name, opaque)
word first;
char *name;
byte opaque;
{
  register word workIndex, shapeIndex;
  byte *plane0, *plane1, *plane2, *plane3, *plane4, *dst, *saved;
  byte low, high, pad;
  word rows, stride, size, count, start, end;
  dword last, total;
  int fd;
  word length;
  START_SHAPES(1, NEXT_WORD);
  for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
    SHAPE_HEADER(NEXT_WORD);
    if (shapes[shapeIndex].compressed) byteRun = 1;
    else byteRun = 0;
    STRIDE();
    shapes[shapeIndex].stride = stride;
    size = shapes[shapeIndex].height * stride;
    plane0 = malloc(size * MASKED_PLANES);
    FIVE_PLANES();
    readMember(fd, plane0, size * MASKED_PLANES);
    rows = shapes[shapeIndex].height;
    for (workIndex = 0; workIndex < rows; ++workIndex) {
      if (pad) {
        last = workIndex * stride + stride - 1;
        MASK_FIVE();
      }
    }
    if (!opaque) length = size * MASKED_PLANES;
    else {
      length = size * COLOR_PLANES;
      plane4 = 0;
    }
    STORE_SHAPE(workIndex, rows, length);
    for (workIndex = 0; workIndex < size; ++workIndex) {
      if (plane4) *dst++ = *plane4++;
      *dst++ = *plane0++;
      *dst++ = *plane1++;
      *dst++ = *plane2++;
      *dst++ = *plane3++;
    }
    END_SHAPE(length);
  }
  closeMember(fd);
  return count;
}

/* This entry point immediately returns in the DOS release. */
void resourceLoadHook(int resourceIndex)
{
  (void)resourceIndex;
}

word loadMonoShapes(first, name, flags)
word first, flags;
char *name;
{
  register word workIndex, shapeIndex;
  byte *plane0, *saved, *dst;
  byte low, high, pad;
  word offset, stride, size, count, start, end;
  dword total, last;
  int fd;
  (void)flags;
  START_SHAPES(0, READ_WORD);
  for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
    SHAPE_HEADER(READ_WORD);
    STRIDE();
    if (planar || packed) shapes[shapeIndex].stride = stride;
    else shapes[shapeIndex].stride = stride * TANDY_GROUP_BYTES;
    size = shapes[shapeIndex].height * stride;
    plane0 = malloc(size + 1);
    saved = plane0;
    if (!plane0) exit(1);
    readMember(fd, plane0, size);
    for (workIndex = 0; workIndex < shapes[shapeIndex].height; ++workIndex) {
      if (pad) {
        last = workIndex * stride + stride - 1;
        plane0[last] &= ALL_BITS << pad;
      }
    }
    STORE_SHAPE(workIndex, offset, size);
    plane0 = saved;
    for (workIndex = 0; workIndex < size; ++workIndex) *dst++ = *plane0++;
    END_SHAPE(size);
  }
  closeMember(fd);
  return count;
}

void readTag(int fd, byte *tag)
{
  readMember(fd, tag, TAG_BYTES);
}

extern void __outportb__(int, byte);
extern void setRemap(), cgaRow(), tandyRow();

#define SEQ(index, value) __outportb__(SEQ_INDEX, index); __outportb__(SEQ_DATA, value)
#define GC(index, value) __outportb__(GC_INDEX, index); __outportb__(GC_DATA, value)
#define RESET_GC() \
  GC(GC_MODE, WRITE_CPU); GC(GC_ENABLE_SET_RESET, NO_PLANES); \
  GC(GC_ROTATE, ROP_COPY); GC(GC_BIT_MASK, ALL_BITS)

/* Decode one ILBM scanline at a time. CGA and Tandy convert four 40-byte
   planes into packed pixels, then advance to the next interleaved bank. */
void readPlanes(fd, compressed, mask, pixels)
int fd;
byte compressed, mask, *pixels;
{
  register word plane, bank;
  byte *dst, *buf;
  word row;
  setRemap(SEG(remap), OFF(remap));
  if (planar) { RESET_GC(); }
  bank = 0;
  dst = pixels;
  buf = malloc(IMAGE_ROW_BYTES);
  byteRun = compressed;
  for (row = 0; row < SCREEN_ROWS; ++row) {
    if (planar) {
      for (plane = 0; plane < COLOR_PLANES; ++plane) {
        SEQ(SEQ_MAP_MASK, 1 << plane);
        readMember(fd, dst, PLANE_PITCH);
      }
      dst += PLANE_PITCH;
    }
    if (cga || hercules) {
      readMember(fd, buf, IMAGE_ROW_BYTES);
      cgaRow(SEG(buf), OFF(buf), SEG(dst), OFF(dst), PLANE_PITCH);
      if (!bank) { bank = 1; dst += BANK_BYTES; }
      else { bank = 0; dst -= CGA_WRAP; }
    }
    if (tandy) {
      readMember(fd, buf, IMAGE_ROW_BYTES);
      tandyRow(SEG(dst), OFF(dst), SEG(buf), OFF(buf), PLANE_PITCH);
      ++bank;
      bank &= TANDY_BANK_MASK;
      if (!bank) dst -= TANDY_WRAP;
      else dst += BANK_BYTES;
    }
    if (mask) readMember(fd, buf, PLANE_PITCH);
  }
  free(buf);
}

extern byte displayPage, vga, savedRed[], savedGreen[], savedBlue[];
extern byte paletteIndex;
extern char bodyEnd[], bmhdTag[], bodyTag[], cmapTag[];
extern void setPageColors(), tandyMask(), cgaMask();

#define COLOR_BYTE(table) readMember(fd, &component, 1); component >>= DAC_REDUCTION; table[index] = component

void loadIlbm(name, screen, flagsArg)
char *name;
struct page *screen;
byte flagsArg;
{
  register int fd;
  register word index;
  byte header[BITMAP_HEADER_BYTES], tag[TAG_CAPACITY];
  dword size, bodySize;
  byte part;
  byte *pixels;
  byte component;
  (void)flagsArg;
  pixels = screen->pixels;
  size = 0;
  paletteIndex = 0;
  if (!vga) selectImageColors(name);
  fd = openMember(name, 1);
  tag[TAG_BYTES] = 0;
  readTag(fd, tag);
  for (index = 0; index < TAG_BYTES; ++index) nextByte(fd);
  readTag(fd, tag);
  while (strcmp((char *)tag, bodyEnd)) {
    readTag(fd, tag);
    /* The original length calculation discards the upper two bytes. */
    readMember(fd, &part, 1);
    size = part * 0;
    readMember(fd, &part, 1);
    size += part * 0;
    readMember(fd, &part, 1);
    size += part << 8;
    readMember(fd, &part, 1);
    size += part;
    if (!strcmp((char *)tag, bmhdTag)) {
      readMember(fd, header, BITMAP_HEADER_BYTES);
      size = 0;
    }
    if (!strcmp((char *)tag, bodyTag)) {
      bodySize = size;
      size = 0;
    }
    if (!strcmp((char *)tag, cmapTag)) {
      for (index = 0; index < size / RGB_STRIDE; ++index) {
        COLOR_BYTE(savedRed);
        COLOR_BYTE(savedGreen);
        COLOR_BYTE(savedBlue);
      }
      size = 0;
    }
    if (size) {
      while (size) {
        nextByte(fd);
        size--;
      }
    }
  }
  if (screen->number == displayPage) {
    setPageColors(screen, pageColors);
    clearPage(0, screen);
  }
  readPlanes(fd, header[HEADER_COMPRESSION], header[HEADER_MASK], pixels);
  closeMember(fd);
  (void)bodySize;
}

void loadPackedImage(name, screen, flagsArg)
char *name;
struct page *screen;
byte flagsArg;
{
  register word bit;
  register int fd;
  byte *dst, *flags;
  word index, rgb, channel;
  byte low, high, plane, bits, value;
  word col, row;
  (void)flagsArg;
  clearPage(0, screen);
  dst = screen->pixels;
  fd = openMember(name, 1);
  for (index = 0; index < PACKED_PALETTE_SIZE; ++index) {
    readMember(fd, &high, 1);
    readMember(fd, &low, 1);
    rgb = high;
    rgb <<= 8;
    rgb += low;
    channel = rgb & RED_FIELD;
    channel >>= 8;
    channel <<= CHANNEL_EXPANSION;
    savedRed[index] = channel;
    channel = rgb & GREEN_FIELD;
    channel >>= 4;
    channel <<= CHANNEL_EXPANSION;
    savedGreen[index] = channel;
    channel = rgb & BLUE_FIELD;
    channel <<= CHANNEL_EXPANSION;
    savedBlue[index] = channel;
  }
  paletteIndex = 0;
  for (index = 0; index < TAG_BYTES; ++index) nextByte(fd);
  flags = malloc(PACKED_FLAG_BYTES);
  byteRun = 1;
  readMember(fd, flags, PACKED_FLAG_BYTES);
  byteRun = 0;
  nextByte(fd);
  nextByte(fd);
  nextByte(fd);
  nextByte(fd);
  index = 0;
  for (plane = 1; plane < PACKED_PALETTE_SIZE; plane <<= 1) {
    dst = screen->pixels;
    for (col = 0; col < BLOCK_COLUMNS; ++col) {
      for (row = 0; row < BLOCK_ROWS; ++row) {
        bits = flags[index++];
        for (bit = 0; bit < BLOCK_SIDE; ++bit) {
          if (!(bits & 1)) value = nextByte(fd);
          if (value & 128) dst[0] |= plane;
          if (value & 64) dst[1] |= plane;
          if (value & 32) dst[2] |= plane;
          if (value & 16) dst[3] |= plane;
          if (value & 8) dst[4] |= plane;
          if (value & 4) dst[5] |= plane;
          if (value & 2) dst[6] |= plane;
          if (value & 1) dst[7] |= plane;
          dst += SCREEN_WIDTH;
          bits >>= 1;
        }
      }
      dst -= PACKED_COLUMN_REWIND;
    }
  }
  closeMember(fd);
  free(flags);
}

extern byte *sampleBank, *sampleDataBase;
#include "sample.h"

void loadSample(word index, char *name)
{
  register word byteIndex, size;
  word offset;
  byte *src, *saved, *dst;
  int fd;
  if (sampleBank) {
    if (index) offset = samples[index-1].end;
    else offset = 0;
    fd = openMember(name, 0);
    size = memberLength;
    src = malloc(size + 1);
    saved = src;
    if (!src) exit(1);
    samples[index].length = size;
    dst = sampleDataBase + offset;
    samples[index].data = dst;
    readMember(fd, src, size);
    for (byteIndex = 0; byteIndex < size; ++byteIndex) *dst++ = src[byteIndex];
    offset += size;
    samples[index].end = offset;
    closeMember(fd);
    free(saved);
  }
}

word loadTandyShapes(first, name, opaque)
word first;
char *name;
byte opaque;
{
  register word workIndex, shapeIndex;
  byte *plane0, *plane1, *plane2, *plane3, *plane4, *dst, *saved;
  byte low, high, pad;
  word rows, stride, size, count, start, end;
  dword last, total;
  int fd;
  word length;
  START_SHAPES(1, NEXT_WORD);
  for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
    SHAPE_HEADER(NEXT_WORD);
    if (shapes[shapeIndex].compressed) byteRun = 1;
    else byteRun = 0;
    STRIDE();
    shapes[shapeIndex].stride = stride * TANDY_GROUP_BYTES;
    size = shapes[shapeIndex].height * stride;
    plane0 = malloc(size * MASKED_PLANES);
    FIVE_PLANES();
    readMember(fd, plane0, size * MASKED_PLANES);
    rows = shapes[shapeIndex].height;
    for (workIndex = 0; workIndex < rows; ++workIndex) {
      if (pad) {
        last = workIndex * stride + stride - 1;
        MASK_FIVE();
      }
    }
    if (!opaque) length = size * TANDY_MASKED_BYTES;
    else {
      length = size * TANDY_GROUP_BYTES;
      plane4 = 0;
    }
    workIndex = total / BANK_LIMIT;
    rows = total % BANK_LIMIT;
    if (crossesBank(rows, length)) {
      ++workIndex;
      rows = 0;
      total = (dword)workIndex * BANK_LIMIT;
    }
    dst = buffers[workIndex];
    if (!dst) shutdownGame();
    dst += rows;
    shapes[shapeIndex].pixels = dst;
    if (plane4) tandyMask(SEG(dst), OFF(dst), SEG(plane0), OFF(plane0), size);
    else tandyRow(SEG(dst), OFF(dst), SEG(plane0), OFF(plane0), size);
    END_SHAPE(length);
  }
  closeMember(fd);
  return count;
}


/* Duplicate each bit in a four-pixel monochrome group for CGA. */
#define EXPAND_NIBBLES() \
  for (shapeIndex = 0; shapeIndex < NIBBLE_VALUES; ++shapeIndex) \
    expanded[shapeIndex] = ((shapeIndex & 8) << 4) | ((shapeIndex & 8) << 3) | \
                  ((shapeIndex & 4) << 3) | ((shapeIndex & 4) << 2) | \
                  ((shapeIndex & 2) << 2) | ((shapeIndex & 2) << 1) | \
                  ((shapeIndex & 1) << 1) | (shapeIndex & 1)

word loadCgaShapes(first, name, opaque)
word first;
char *name;
byte opaque;
{
  register word shapeIndex, mask;
  byte *plane0, *plane1, *plane2, *plane3, *plane4, *expanded, *dst, *saved, *table;
  word low, high, pad, rows, stride, size, count, start, end;
  dword last, total;
  int fd;
  word length;
  if (cga || hercules) {
    expanded = malloc(EXPANSION_BYTES);
    table = expanded;
    spriteMap(name);
    setRemap(SEG(remap), OFF(remap));
    EXPAND_NIBBLES();
    START_SHAPES(1, NEXT_WORD);
    for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
      SHAPE_HEADER(NEXT_WORD);
      if (shapes[shapeIndex].compressed) byteRun = 1;
      else byteRun = 0;
      STRIDE();
      shapes[shapeIndex].stride = stride * CGA_GROUP_BYTES;
      size = shapes[shapeIndex].height * stride;
      length = size;
      length *= MASKED_PLANES;
      plane0 = malloc(length);
      FIVE_PLANES();
      readMember(fd, plane0, length);
      rows = shapes[shapeIndex].height;
      mask = ALL_BITS << pad;
      last = stride - 1;
      while (rows) {
        if (pad) {
          plane0[last] &= mask;
          plane1[last] &= mask;
          plane2[last] &= mask;
          plane3[last] &= mask;
          plane4[last] &= mask;
        }
        --rows;
        last += stride;
      }
      if (!opaque) length = size * CGA_MASKED_BYTES;
      else {
        length = size * CGA_GROUP_BYTES;
        plane4 = 0;
      }
      mask = total / BANK_LIMIT;
      rows = total % BANK_LIMIT;
      if (crossesBank(rows, length)) {
        ++mask;
        rows = 0;
        total = (dword)mask * BANK_LIMIT;
      }
      dst = buffers[mask];
      dst += rows;
      shapes[shapeIndex].pixels = dst;
      if (plane4) cgaMask(SEG(plane0), OFF(plane0), SEG(dst), OFF(dst), size);
      else cgaRow(SEG(plane0), OFF(plane0), SEG(dst), OFF(dst), size);
      END_SHAPE(length);
    }
    free(table);
    closeMember(fd);
    return count;
  }
}

word loadSprites(register word first, char *name, word opaque)
{
  (void)&opaque;
  archiveIndex = 1;
  if (planar) return loadPlanarShapes(first, name, opaque);
  if (tandy) return loadTandyShapes(first, name, opaque);
  if (packed) return loadPackedShapes(first, name, opaque);
  if (cga || hercules) return loadCgaShapes(first, name, opaque);
}

word loadCharset(word first, char *name, word flags)
{
  register word workIndex, shapeIndex;
  byte *plane0, nibble, *expanded, *dst, *saved, *table;
  byte low, high, pad;
  word offset, stride, size, count, start, end;
  dword total, last;
  int fd;
  if (planar || tandy || packed) return loadMonoShapes(first, name, flags);
  if (cga || hercules) {
    expanded = malloc(EXPANSION_BYTES);
    table = expanded;
    if (!expanded) exit(1);
    EXPAND_NIBBLES();
    START_SHAPES(0, READ_WORD);
    for (shapeIndex = start; shapeIndex < end; ++shapeIndex) {
      SHAPE_HEADER(READ_WORD);
      STRIDE();
      shapes[shapeIndex].stride = stride * CGA_GROUP_BYTES;
      size = shapes[shapeIndex].height * stride;
      plane0 = malloc(size + 1);
      saved = plane0;
      if (!plane0) exit(1);
      readMember(fd, plane0, size);
      for (workIndex = 0; workIndex < shapes[shapeIndex].height; ++workIndex) {
        if (pad) {
          last = workIndex * stride + stride - 1;
          plane0[last] &= ALL_BITS << pad;
        }
      }
      STORE_SHAPE(workIndex, offset, size * CGA_GROUP_BYTES);
      for (workIndex = 0; workIndex < size; ++workIndex) {
        nibble = plane0[workIndex] >> 4;
        *dst++ = expanded[nibble];
        nibble = plane0[workIndex] & NIBBLE_MASK;
        *dst++ = expanded[nibble];
      }
      END_SHAPE(size * CGA_GROUP_BYTES);
    }
    free(table);
    closeMember(fd);
    return count;
  }
}

extern char cgaEnd[], cgaHeader[], cgaBody[];
extern void activateColors(), duplicateMonoBank();

void loadImage(char *name, struct page *screen, byte flags)
{
  register int fd;
  byte header[BITMAP_HEADER_BYTES], tag[TAG_CAPACITY];
  dword size, bodySize;
  byte mode, bg, tagByte, part;
  byte *pixels;
  archiveIndex = 1;
  if (planar || tandy) loadIlbm(name, screen, flags);
  if (packed) loadPackedImage(name, screen, flags);
  if (cga || hercules) {
    pixels = screen->pixels;
    size = 0;
    mode = imageMap(name);
    bg = 0;
    fd = openMember(name, 1);
    tag[TAG_BYTES] = 0;
    readTag(fd, tag);
    for (tagByte = 0; tagByte < TAG_BYTES; ++tagByte) nextByte(fd);
    readTag(fd, tag);
    while (strcmp((char *)tag, cgaEnd)) {
      readTag(fd, tag);
      readMember(fd, &part, 1);
      size = part * 0;
      readMember(fd, &part, 1);
      size += part * 0;
      readMember(fd, &part, 1);
      size += part << 8;
      readMember(fd, &part, 1);
      size += part;
      if (!strcmp((char *)tag, cgaHeader)) {
        readMember(fd, header, BITMAP_HEADER_BYTES);
        size = 0;
      }
      if (!strcmp((char *)tag, cgaBody)) {
        bodySize = size;
        size = 0;
      }
      if (size) {
        while (size) {
          nextByte(fd);
          size--;
        }
      }
    }
    pageColors[0] = mode;
    pageColors[1] = bg;
    if (!hercules && !screen->number) {
      setPageColors(&page0, pageColors);
      activateColors(&page0);
      clearPage(0, &page0);
    }
    if (hercules && screen->number == displayPage) clearPage(0, screen);
    readPlanes(fd, header[HEADER_COMPRESSION], header[HEADER_MASK], pixels);
    if (hercules && screen->number == displayPage) duplicateMonoBank(screen->pixels);
    closeMember(fd);
    (void)bodySize;
  }
}

extern byte soundMode, *songs[], *voices[], *driverImage, *driverCode, driverLoaded;
extern dword farcoreleft(void);
extern char driverName[];

void loadSong(word index, char *name)
{
  register int fd;
  byte *songData;
  dword size;
  if (soundMode != 'N') {
    archiveIndex = 1;
    fd = openMember(name, 0);
    size = unpackSize;
    songData = malloc((word)size);
    if (songData) readMember(fd, songData, (word)size);
    closeMember(fd);
    songs[index] = songData;
  }
}

void loadVoice(register word index, char *name)
{
  register int fd;
  byte *voiceData;
  dword size, available;
  if (voices[index]) free(voices[index]);
  available = farcoreleft();
  fd = openMember(name, 0);
  size = memberLength;
  voices[index] = 0;
  if (size > available || (available -= size) < AUDIO_HEAP_RESERVE) {
    closeMember(fd);
    return;
  }
  voiceData = malloc((word)size);
  readMember(fd, voiceData, (word)size);
  closeMember(fd);
  voices[index] = voiceData;
}

/* Allocate up to 15 bytes of slack for paragraph alignment. CT-VOICE is
   entered at segment offset zero and carries its signature after a three-
   byte jump. */
void loadVoiceDriver(void)
{
  register word signatureByte, offset;
  int fd;
  dword size;
  word bad, segment;
  char signature[SIGNATURE_SIZE] = {'C','T','-','V','O','I','C','E'};
  driverLoaded = 0;
  fd = open(driverName, OPEN_BINARY_INPUT);
  if (fd >= 0) {
    size = filelength(fd);
    driverCode = driverImage = malloc((word)size + ALIGNMENT_MASK);
    segment = SEG(driverCode);
    offset = OFF(driverCode);
    offset += ALIGNMENT_MASK;
    offset = offset / PARAGRAPH_SIZE;
    segment += offset;
    offset = 0;
    driverCode = (byte *)(((dword)segment << 16) | offset);
    read(fd, driverCode, (word)size);
    close(fd);
    bad = 0;
    for (signatureByte = 0; signatureByte < SIGNATURE_SIZE; ++signatureByte)
      if (driverCode[signatureByte+SIGNATURE_OFFSET] != signature[signatureByte]) bad = 1;
    if (bad) free(driverImage);
    else driverLoaded = 1;
  }
}

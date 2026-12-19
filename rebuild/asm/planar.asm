; Original segment covers load image 0AD55h to 0C241h
segment BLIT_TEXT public align=1 class=CODE

GC_SET_RESET             equ 0
GC_ENABLE_SET_RESET      equ 1
SEQ_MAP_MASK             equ 2
GC_ROTATE                equ 3
GC_READ_MAP              equ 4
GC_MODE                  equ 5
GC_BIT_MASK              equ 8
CRTC_START_HIGH          equ 0ch
CRTC_START_LOW           equ 0dh
WRITE_CPU                equ 0
WRITE_LATCH              equ 1
ROP_COPY                 equ 0
ROP_AND                  equ 8
ROP_OR                   equ 10h
NO_PLANES                equ 0
ALL_PLANES               equ 0fh
ALL_BITS                 equ 0ffh
READ_PLANE_0             equ 0
READ_PLANE_1             equ 1
READ_PLANE_2             equ 2
READ_PLANE_3             equ 3
WRITE_PLANE_0            equ 1 << READ_PLANE_0
WRITE_PLANE_1            equ 1 << READ_PLANE_1
WRITE_PLANE_2            equ 1 << READ_PLANE_2
WRITE_PLANE_3            equ 1 << READ_PLANE_3

; One mask precedes four bytes of pixel data in each eight-pixel group.
GROUP_PLANE_0            equ 1
GROUP_PLANE_1            equ 2
GROUP_PLANE_2            equ 3
GROUP_PLANE_3            equ 4
MASKED_GROUP             equ COLOR_PLANES + 1
CURSOR_PLANE_BYTES       equ 3
BYTE_VALUES              equ 256
  db 0 ; Align the temporary row to an even offset.
flipRow:        times SCREEN_WIDTH db 0
reverseBits:    times BYTE_VALUES db 0
reversePairs:   times BYTE_VALUES db 0
swapNibbles:    times BYTE_VALUES db 0
planeOneCarry:  db 0
planeTwoCarry:  db 0
planeThreeCarry: db 0

; Build one lookup per pixel packing. Reverse individual bits for EGA,
; four pairs for CGA and two nibbles for Tandy.
_initMirrorTables:
  push bx
  push cx
  push dx
  xor_r bx, bx
  xor_r cx, cx
.sourceByte:
  mov_r ah, cl
  mov ch, BITS_PER_BYTE
  mov al, 0x0
.sourceBit:
  add_r al, al
  test ah, 0x1
  jz .nextBit
  inc al
.nextBit:
  shr ah, 1
  dec ch
  jnz .sourceBit
  mov [cs:bx+reverseBits], al
  inc bx
  mov ch, 0x0
  inc cx
  cmp cx, strict word BYTE_VALUES
  jnz .sourceByte
  xor_r bx, bx
  xor_r cx, cx
.reversePairs:
  mov_r dh, cl
  and dh, CGA_FIRST
  times 6 shr dh, 1
  mov_r dl, cl
  and dl, CGA_SECOND
  times 2 shr dl, 1
  mov_r ah, cl
  and ah, CGA_THIRD
  times 2 shl ah, 1
  mov_r al, cl
  and al, CGA_LAST
  times 6 shl al, 1
  or_r al, ah
  or_r al, dh
  or_r al, dl
  mov [cs:bx+reversePairs], al
  inc bx
  mov ch, 0x0
  inc cx
  cmp cx, strict word BYTE_VALUES
  jnz .reversePairs
  xor_r bx, bx
  xor_r cx, cx
.reverseNibbles:
  mov_r dh, cl
  and dh, TANDY_LEFT_PIXEL
  mov_r dl, cl
  and dl, TANDY_RIGHT_PIXEL
  times 4 shr dh, 1
  times 4 shl dl, 1
  or_r dh, dl
  mov [cs:bx+swapNibbles], dh
  inc bx
  mov ch, 0x0
  inc cx
  cmp cx, strict word BYTE_VALUES
  jnz .reverseNibbles
  pop dx
  pop cx
  pop bx
  retf

; Copy one row to CS, then write groups back in reverse order. XLAT
; reverses the pixels inside each byte without swapping color planes.
_flipPlanes:
  arguments .argRows, .argStride, .argSrcSeg, .argSrcOff
  cld
  push bp
  mov_r bp, sp
  push es
  push ds
  push si
  push di
  push bx
  push cx
  push dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov dx, BLIT_TEXT
  mov bx, reverseBits
.row:
  mov ax, BLIT_TEXT
  mov es, ax
  mov di, flipRow
  mov cx, [bp+.argStride]
  push cx
  push ds
  push si
  rep movsb
  pop di
  pop es
  pop cx
  add_r di, cx
  sub di, byte +MASKED_GROUP
  mov ds, dx
  mov si, 0x0
.group:
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  sub di, byte +(2*MASKED_GROUP)
  cmp_r si, cx
  jnz .group
  add di, byte +MASKED_GROUP
  add_r di, cx
  mov_r si, di
  mov ax, es
  mov ds, ax
  dec word [bp+.argRows]
  jnz .row
  pop dx
  pop cx
  pop bx
  pop di
  pop si
  pop ds
  pop es
  pop bp
  retf

_flipPacked:
  arguments .argRows, .argStride, .argSrcSeg, .argSrcOff
  cld
  push bp
  mov_r bp, sp
  push es
  push ds
  push si
  push di
  push bx
  push cx
  push dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov dx, BLIT_TEXT
  mov bx, reversePairs
.row:
  mov ax, BLIT_TEXT
  mov es, ax
  mov di, flipRow
  mov cx, [bp+.argStride]
  push cx
  push ds
  push si
  rep movsb
  pop di
  pop es
  pop cx
  add_r di, cx
  sub di, byte +0x2
  mov ds, dx
  mov si, 0x0
.group:
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  sub di, byte +0x4
  cmp_r si, cx
  jnz .group
  add di, byte +0x2
  add_r di, cx
  mov_r si, di
  mov ax, es
  mov ds, ax
  dec word [bp+.argRows]
  jnz .row
  pop dx
  pop cx
  pop bx
  pop di
  pop si
  pop ds
  pop es
  pop bp
  retf

_flipTandy:
  arguments .argRows, .argStride, .argSrcSeg, .argSrcOff
  cld
  push bp
  mov_r bp, sp
  push es
  push ds
  push si
  push di
  push bx
  push cx
  push dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov dx, BLIT_TEXT
  mov bx, swapNibbles
.row:
  mov ax, BLIT_TEXT
  mov es, ax
  mov di, flipRow
  mov cx, [bp+.argStride]
  push cx
  push ds
  push si
  rep movsb
  pop di
  pop es
  pop cx
  add_r di, cx
  sub di, byte +0x2
  mov ds, dx
  mov si, 0x0
.group:
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  mov al, [word cs:si+flipRow]
  inc si
  xlatb
  stosb
  sub di, byte +0x4
  cmp_r si, cx
  jnz .group
  add di, byte +0x2
  add_r di, cx
  mov_r si, di
  mov ax, es
  mov ds, ax
  dec word [bp+.argRows]
  jnz .row
  pop dx
  pop cx
  pop bx
  pop di
  pop si
  pop ds
  pop es
  pop bp
  retf

; Rotate each 40-byte scanline by four pixels. Start at the right edge
; with the high nibble from the first byte as the wraparound carry.
rotatePlaneRows:
  push di
  xor_r dx, dx
  mov dl, [es:di]
  add_r dx, dx
  add_r dx, dx
  add_r dx, dx
  add_r dx, dx
  add di, byte +(PLANE_PITCH-2)
  mov_r cl, dh
  mov ch, (PLANE_PITCH/2)
.word:
  mov dx, [es:di]
  mov_r al, dh
  xor_r ah, ah
  add_r ax, ax
  add_r ax, ax
  add_r ax, ax
  add_r ax, ax
  or_r al, cl
  mov_r cl, ah
  mov_r dh, al
  mov_r al, dl
  xor_r ah, ah
  add_r ax, ax
  add_r ax, ax
  add_r ax, ax
  add_r ax, ax
  or_r al, cl
  mov_r cl, ah
  mov_r dl, al
  mov [es:di], dx
  sub di, byte +0x2
  dec ch
  jnz .word
  pop di
  dec bx
  jz .done
  add di, byte +PLANE_PITCH
  jmp short rotatePlaneRows
.done:
  ret

; Select matching read and write planes for each of the four passes.
_linesPlanar:
  arguments .argDstSeg, .argDstOff, .argRows
  cld
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov ds, ax
  mov di, [bp+.argDstOff]
  mov bx, [bp+.argRows]
  mov dx, GC_INDEX
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  dec dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_READ_MAP
  out dx, al
  inc dx
  mov al, READ_PLANE_0
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  push di
  push bx
  call rotatePlaneRows
  pop bx
  pop di
  mov dx, GC_INDEX
  mov al, GC_READ_MAP
  out dx, al
  inc dx
  mov al, READ_PLANE_1
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_1
  out dx, al
  push di
  push bx
  call rotatePlaneRows
  pop bx
  pop di
  mov dx, GC_INDEX
  mov al, GC_READ_MAP
  out dx, al
  inc dx
  mov al, READ_PLANE_2
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_2
  out dx, al
  push di
  push bx
  call rotatePlaneRows
  pop bx
  pop di
  mov dx, GC_INDEX
  mov al, GC_READ_MAP
  out dx, al
  inc dx
  mov al, READ_PLANE_3
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_3
  out dx, al
  call rotatePlaneRows
  mov dx, GC_INDEX
  mov al, GC_READ_MAP
  out dx, al
  inc dx
  mov al, READ_PLANE_0
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; Write mode 1 copies the EGA latches. One MOVSB transfers the eight
; pixels in all four planes from one video address to another.
_blockPlanar:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argWidth, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  cld
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_LATCH
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov cx, [bp+.argRows]
  mov bx, [bp+.argWidth]
.row:
  push cx
  push si
  push di
  mov_r cx, bx
  rep movsb
  pop di
  pop si
  pop cx
  add si, byte +PLANE_PITCH
  add di, byte +PLANE_PITCH
  loop .row
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; First clear opaque pixels with an AND pass, then OR in one plane
; at a time. Each source group holds a mask and four plane bytes.
drawMaskedPlanes:
  arguments .argSrcOff, .argSrcSeg, .argDstOff, .argDstSeg, .argWidth, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  cld
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_AND
  out dx, al
  lds si, [bp+.argSrcOff]
  les di, [bp+.argDstOff]
  mov bx, [bp+.argWidth]
  mov ax, [bp+.argRows]
  mov_r bh, al
  push si
  push di
  push bx
  mov_r bp, di
.maskRow:
  xor_r ch, ch
  mov_r cl, bl
  mov_r di, bp
.maskByte:
  mov al, [es:di]
  lodsb
  not al
  stosb
  add si, byte +COLOR_PLANES
  loop .maskByte
  add bp, byte +PLANE_PITCH
  dec bh
  jnz .maskRow
  mov dx, GC_INDEX
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_OR
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  pop bx
  pop di
  pop si
.plane:
  inc si
  push si
  push di
  push bx
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  mov_r bp, di
.colorRow:
  xor_r ch, ch
  mov_r cl, bl
  mov_r di, bp
.colorByte:
  mov al, [es:di]
  movsb
  add si, byte +COLOR_PLANES
  loop .colorByte
  add bp, byte +PLANE_PITCH
  dec bh
  jnz .colorRow
  pop bx
  pop di
  pop si
  shl ah, 1
  cmp ah, (1<<COLOR_PLANES)
  jl .plane
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_copyPlanes:
  arguments .argSrcSeg, .argDstSeg
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_LATCH
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov ax, [bp+.argDstSeg]
  mov es, ax
  xor_r si, si
  mov_r di, si
  mov cx, PLANE_BYTES
  cld
  rep movsb
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

copyPlaneRows:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_LATCH
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argRows]
  cld
  mov cl, PLANE_PITCH
  mul cl
  mov_r cx, ax
  rep movsb
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_copyStrip:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argWidth, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_LATCH
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov dx, [bp+.argWidth]
  mov ax, [bp+.argRows]
  cld
.row:
  mov_r cx, dx
  rep movsb
  sub_r di, dx
  add di, byte +PLANE_PITCH
  sub_r si, dx
  add si, byte +PLANE_PITCH
  dec ax
  jnz .row
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_clearPlanes:
  arguments .argColor, .argDstSeg
  push bp
  mov_r bp, sp
  push es
  push di
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_SET_RESET
  out dx, al
  inc dx
  mov ax, [bp+.argColor]
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov ax, [bp+.argDstSeg]
  mov es, ax
  xor_r di, di
  mov [es:di], al
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_LATCH
  out dx, al
  mov al, [es:di]
  mov cx, PLANE_BYTES
  cld
  rep stosb
  pop dx
  pop cx
  pop di
  pop es
  pop bp
  retf

_fillPlanes:
  arguments .argInk, .argEdges, .argWidth, .argRows, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  cld
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_SET_RESET
  out dx, al
  inc dx
  mov ax, [bp+.argInk]
  out dx, al
  mov dx, GC_INDEX
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  mov bx, [bp+.argEdges]
  mov cx, [bp+.argWidth]
  mov si, [bp+.argRows]
  mov di, [bp+.argDstSeg]
  mov es, di
  mov di, [bp+.argDstOff]
  mov dx, GC_INDEX
  mov al, GC_BIT_MASK
.row:
  push di
  push si
  push cx
  or_r bl, bl
  jz .wholeBytes
  mov_r ah, bl
  out dx, ax
  mov si, es
  mov ds, si
  mov_r si, di
  movsb
.wholeBytes:
  or_r cx, cx
  jz .rightEdge
  mov_r ah, al
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  mov_r al, ah
  dec dx
  rep stosb
.rightEdge:
  or_r bh, bh
  jz .finishRow
  mov_r ah, al
  out dx, al
  inc dx
  mov_r al, bh
  out dx, al
  mov_r al, ah
  dec dx
  mov si, es
  mov ds, si
  mov_r si, di
  movsb
.finishRow:
  pop cx
  pop si
  pop di
  dec si
  jz .done
  add di, byte +PLANE_PITCH
  jmp short .row
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_glyphPlanar:
  arguments .argInk, .argShift, .argWidth, .argRows, .argSrcSeg, .argSrcOff, \
            .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  dec dx
  mov al, GC_SET_RESET
  out dx, al
  inc dx
  mov ax, [bp+.argInk]
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, ALL_PLANES
  out dx, al
  dec dx
  mov bx, [bp+.argShift]
  mov cx, [bp+.argWidth]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov al, GC_BIT_MASK
.row:
  push dx
  push di
  push cx
  mov dx, GC_INDEX
  or_r bl, bl
  jz .alignedByte
  push cx
  mov ah, [si]
  mov_r cl, bl
  shr ah, cl
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  mov ah, [es:di]
  mov [es:di], ah
  inc di
  pop cx
  dec cx
  jz .lastShiftedByte
.joinBytes:
  push cx
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  inc si
  mov ah, [si]
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  mov ah, [es:di]
  mov [es:di], ah
  inc di
  pop cx
  loop .joinBytes
.lastShiftedByte:
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  out dx, ax
  mov ah, [es:di]
  mov [es:di], ah
  inc si
  jmp short .finishRow
.alignedByte:
  mov ah, [si]
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  mov ah, [es:di]
  mov [es:di], ah
  inc si
  inc di
  loop .alignedByte
.finishRow:
  pop cx
  pop di
  pop dx
  dec dx
  jz .done
  add di, byte +PLANE_PITCH
  jmp short .row
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_blitPlanarSprite:
  arguments .argSrcSkip, .argShifts, .argColumns, .argRows, .argSrcSeg, .argSrcOff, \
            .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  dec dx
  mov bx, [bp+.argShifts]
  mov cx, [bp+.argColumns]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
.row:
  push cx
  push dx
  push di
  or_r bl, bl
  jnz .leadingByte
  or_r bh, bh
  jnz .jumpToSpill
  jmp near .alignedByte
.jumpToSpill:
  jmp near .trailingByte
.leadingByte:
  push cx
  mov ah, [es:di]
  mov ah, [si]
  mov_r cl, bl
  shr ah, cl
  mov al, GC_BIT_MASK
  mov dx, GC_INDEX
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  mov ah, [si+GROUP_PLANE_0]
  shr ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_1
  out dx, al
  mov ah, [si+GROUP_PLANE_1]
  shr ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_2
  out dx, al
  mov ah, [si+GROUP_PLANE_2]
  shr ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_3
  out dx, al
  mov ah, [si+GROUP_PLANE_3]
  shr ah, cl
  mov [es:di], ah
  inc di
  pop cx
  or_r cx, cx
  jnz .countMiddle
  jmp near .finishRow
.countMiddle:
  dec cx
  jnz .middleByte
  jmp near .trailingByte
.middleByte:
  push cx
  mov ah, [es:di]
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  mov ah, [si+MASKED_GROUP]
  inc si
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  mov dx, GC_INDEX
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  mov ah, [si+MASKED_GROUP]
  inc si
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  mov [es:di], ah
  mov al, WRITE_PLANE_1
  out dx, al
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  mov ah, [si+MASKED_GROUP]
  inc si
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  mov [es:di], ah
  mov al, WRITE_PLANE_2
  out dx, al
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  mov ah, [si+MASKED_GROUP]
  inc si
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  mov [es:di], ah
  mov al, WRITE_PLANE_3
  out dx, al
  mov ah, [si]
  mov_r cl, bh
  shl ah, cl
  mov_r ch, ah
  mov ah, [si+MASKED_GROUP]
  inc si
  mov_r cl, bl
  shr ah, cl
  or_r ah, ch
  mov [es:di], ah
  inc di
  pop cx
  dec cx
  jz .trailingByte
  jmp near .middleByte
.trailingByte:
  mov ah, [es:di]
  mov ah, [si]
  inc si
  mov_r cl, bh
  shl ah, cl
  mov al, GC_BIT_MASK
  mov dx, GC_INDEX
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  mov ah, [si]
  inc si
  shl ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_1
  out dx, al
  mov ah, [si]
  inc si
  shl ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_2
  out dx, al
  mov ah, [si]
  inc si
  shl ah, cl
  mov [es:di], ah
  mov al, WRITE_PLANE_3
  out dx, al
  mov ah, [si]
  inc si
  shl ah, cl
  mov [es:di], ah
  jmp short .finishRow
.alignedByte:
  mov ah, [es:di]
  mov ah, [si]
  inc si
  mov al, GC_BIT_MASK
  mov dx, GC_INDEX
  out dx, al
  inc dx
  mov_r al, ah
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  movsb
  dec di
  shl al, 1
  out dx, al
  movsb
  dec di
  shl al, 1
  out dx, al
  movsb
  dec di
  shl al, 1
  out dx, al
  movsb
  loop .alignedByte
.finishRow:
  pop di
  pop dx
  pop cx
  dec dx
  jz .done
  add di, byte +PLANE_PITCH
  add si, [bp+.argSrcSkip]
  jmp near .row
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Save three bytes from each plane per cursor row. The extra byte
; covers a cursor that starts partway through a screen byte.
_savePlanar:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov cx, [bp+.argRows]
  mov al, GC_READ_MAP
  cld
  out dx, al
  inc dx
.row:
  push cx
  push si
  mov cx, CURSOR_PLANE_BYTES
.byte:
  xor_r al, al
  mov bx, COLOR_PLANES
.plane:
  out dx, al
  movsb
  dec bx
  jz .nextByte
  dec si
  inc al
  jmp short .plane
.nextByte:
  dec cx
  jnz .byte
  pop si
  pop cx
  dec cx
  jz .done
  add si, byte +PLANE_PITCH
  jmp short .row
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_restorePlanar:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  dec dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov dx, SEQ_INDEX
  mov cx, [bp+.argRows]
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  cld
.row:
  push cx
  push di
  mov cx, CURSOR_PLANE_BYTES
.byte:
  mov al, WRITE_PLANE_0
  mov bx, COLOR_PLANES
.plane:
  out dx, al
  movsb
  dec bx
  jz .nextByte
  dec di
  shl al, 1
  jmp short .plane
.nextByte:
  dec cx
  jnz .byte
  pop di
  pop cx
  dec cx
  jz .done
  add di, byte +PLANE_PITCH
  jmp short .row
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Write one plane at a time, stepping over the three other colors.
_stampPlanar:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows, .argWidth
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  dec dx
  mov al, GC_BIT_MASK
  out dx, al
  inc dx
  mov al, ALL_BITS
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  dec dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  push di
  push si
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  mov al, WRITE_PLANE_0
  inc dx
  out dx, al
  mov bx, [bp+.argRows]
.rowPlane0:
  mov cx, [bp+.argWidth]
.bytePlane0:
  movsb
  add si, byte +(COLOR_PLANES-1)
  loop .bytePlane0
  sub di, [bp+.argWidth]
  add di, byte +PLANE_PITCH
  dec bx
  jnz .rowPlane0
  pop si
  pop di
  inc si
  push di
  push si
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  mov al, WRITE_PLANE_1
  inc dx
  out dx, al
  mov bx, [bp+.argRows]
.rowPlane1:
  mov cx, [bp+.argWidth]
.bytePlane1:
  movsb
  add si, byte +(COLOR_PLANES-1)
  loop .bytePlane1
  sub di, [bp+.argWidth]
  add di, byte +PLANE_PITCH
  dec bx
  jnz .rowPlane1
  pop si
  pop di
  inc si
  push di
  push si
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  mov al, WRITE_PLANE_2
  inc dx
  out dx, al
  mov bx, [bp+.argRows]
.rowPlane2:
  mov cx, [bp+.argWidth]
.bytePlane2:
  movsb
  add si, byte +(COLOR_PLANES-1)
  loop .bytePlane2
  sub di, [bp+.argWidth]
  add di, byte +PLANE_PITCH
  dec bx
  jnz .rowPlane2
  pop si
  pop di
  inc si
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  mov al, WRITE_PLANE_3
  inc dx
  out dx, al
  mov bx, [bp+.argRows]
.rowPlane3:
  mov cx, [bp+.argWidth]
.bytePlane3:
  movsb
  add si, byte +(COLOR_PLANES-1)
  loop .bytePlane3
  sub di, [bp+.argWidth]
  add di, byte +PLANE_PITCH
  dec bx
  jnz .rowPlane3
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Dispatch by the bit offset of the left edge. Each five-byte source
; group supplies a mask and four planes. BL and BH carry the mask and
; plane zero into the next destination byte. CS holds the other carries.
_shiftPlanes:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argWidth, .argRows, .argShift
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov dx, GC_INDEX
  mov al, GC_MODE
  out dx, al
  inc dx
  mov al, WRITE_CPU
  out dx, al
  dec dx
  mov al, GC_ENABLE_SET_RESET
  out dx, al
  inc dx
  mov al, NO_PLANES
  out dx, al
  dec dx
  mov al, GC_ROTATE
  out dx, al
  inc dx
  mov al, ROP_COPY
  out dx, al
  dec dx
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov si, [bp+.argDstOff]
  mov cx, [bp+.argShift]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argWidth]
  mov_r ch, al
  cmp cl, 1
  jnz .testShift2
  jmp short .row1
  nop
.testShift2:
  cmp cl, 2
  jnz .testShift3
  jmp near .row2
.testShift3:
  cmp cl, 3
  jnz .testShift4
  jmp near .row3
.testShift4:
  cmp cl, 4
  jnz .testShift5
  jmp near .row4
.testShift5:
  cmp cl, 5
  jnz .testShift6
  jmp near .row5
.testShift6:
  cmp cl, 6
  jnz .selectShift7
  jmp near .row6
.selectShift7:
  jmp near .row7

; The original has seven specialized loops. Small shifts use repeated
; single-bit instructions. Larger shifts use CL, which still holds X mod 8.
%macro shiftPair 1
%if %1 <= 4
  times %1 shr ax, 1
%else
  shr ax, cl
%endif
%endmacro

; Arguments give the shift, branch size and entry point for each loop.
%macro shiftPlaneRows 3
%3:
  push si
  push cx
  push dx
  xor_r al, al
  xor_r bx, bx
  mov [cs:planeOneCarry], al
  mov [cs:planeTwoCarry], al
  mov [cs:planeThreeCarry], al
%%group:
  mov al, GC_BIT_MASK
  mov dx, GC_INDEX
  out dx, al
  inc dx
  mov al, [si]
  mov ah, [es:di]
  xor_r al, al
  shiftPair %1
  or_r ah, bl
  mov_r bl, al
  xchg ah, al
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  mov ah, [es:di+GROUP_PLANE_0]
  xor_r al, al
  shiftPair %1
  or_r ah, bh
  mov_r bh, al
  mov [si], ah
  mov al, WRITE_PLANE_1
  out dx, al
  mov ah, [es:di+GROUP_PLANE_1]
  xor_r al, al
  shiftPair %1
  or ah, [cs:planeOneCarry]
  mov [cs:planeOneCarry], al
  mov [si], ah
  mov al, WRITE_PLANE_2
  out dx, al
  mov ah, [es:di+GROUP_PLANE_2]
  xor_r al, al
  shiftPair %1
  or ah, [cs:planeTwoCarry]
  mov [cs:planeTwoCarry], al
  mov [si], ah
  mov al, WRITE_PLANE_3
  out dx, al
  mov ah, [es:di+GROUP_PLANE_3]
  xor_r al, al
  shiftPair %1
  or ah, [cs:planeThreeCarry]
  mov [cs:planeThreeCarry], al
  mov [si], ah
  inc si
  add di, byte +MASKED_GROUP
  dec ch
%if %1 = 1
  jnz %%group
%else
  jz %%spill
  jmp %2 %%group
%%spill:
%endif
  ; Flush the bits that crossed the right edge of the last group.
  mov al, GC_BIT_MASK
  mov dx, GC_INDEX
  out dx, al
  inc dx
  mov al, [si]
  mov_r al, bl
  out dx, al
  mov dx, SEQ_INDEX
  mov al, SEQ_MAP_MASK
  out dx, al
  inc dx
  mov al, WRITE_PLANE_0
  out dx, al
  mov [si], bh
  mov al, WRITE_PLANE_1
  out dx, al
  mov ah, [cs:planeOneCarry]
  mov [si], ah
  mov al, WRITE_PLANE_2
  out dx, al
  mov ah, [cs:planeTwoCarry]
  mov [si], ah
  mov al, WRITE_PLANE_3
  out dx, al
  mov ah, [cs:planeThreeCarry]
  mov [si], ah
  pop dx
  pop cx
  pop si
  add si, byte +PLANE_PITCH
  dec dx
  jz %%endRows
  jmp near %3
%%endRows:
%if %1 = 7
  jmp short .done
  nop
%else
  jmp near .done
%endif
%endmacro

  shiftPlaneRows 1, short, .row1
  shiftPlaneRows 2, near,  .row2
  shiftPlaneRows 3, near,  .row3
  shiftPlaneRows 4, near,  .row4
  shiftPlaneRows 5, short, .row5
  shiftPlaneRows 6, short, .row6
  shiftPlaneRows 7, short, .row7
.done:
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Write both CRTC start bytes with interrupts masked, then wait for retrace.
_displayStart:
  arguments .argStartAddress
  push bp
  mov_r bp, sp
  push dx
  push cx
  mov cx, [bp+.argStartAddress]
  cli
  mov dx, CRTC_INDEX
  mov al, CRTC_START_HIGH
  out dx, al
  inc dx
  mov_r al, ch
  out dx, al
  dec dx
  mov al, CRTC_START_LOW
  out dx, al
  inc dx
  mov_r al, cl
  out dx, al
  sti
  mov dx, VIDEO_STATUS
.waitRetrace:
  in al, dx
  and al, RETRACE_BIT
  jz .waitRetrace
  pop cx
  pop dx
  pop bp
  retf

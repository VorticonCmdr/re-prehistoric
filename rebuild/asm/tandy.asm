; Original segment covers load image 0C242h to 0CAA9h
segment TANDY_TEXT public align=1 class=CODE

TANDY_BANK_MASK          equ 3
TANDY_WRAP               equ 3 * BANK_BYTES - TANDY_PITCH
PAIRS_PER_GROUP          equ 4

; Tandy packs two pixels per byte and interleaves four banks. Advance
; 2000h between consecutive lines. Bank 3 wraps by 160 minus 6000h.
_blockTandy:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argWidthWords, .argRows, \
            .argBank, .argSrcSkip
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
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argBank]
  mov bx, [bp+.argRows]
  mov cx, [bp+.argWidthWords]
  mov dx, [bp+.argSrcSkip]
  mov_r bp, cx
.row:
  push di
  mov_r cx, bp
  rep movsw
  add_r si, dx
  pop di
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  jmp short .countRow
.wrapBank:
  sub di, strict word TANDY_WRAP
.countRow:
  dec bx
  jnz .row
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_clearTandy:
  arguments .argFill, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push es
  push di
  push cx
  cld
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argFill]
  mov cx, TANDY_PAGE_WORDS
  rep stosw
  pop cx
  pop di
  pop es
  pop bp
  retf

_linesTandy:
  arguments .argDstSeg, .argDstOff, .argRows, .argBank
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
  mov ax, [bp+.argBank]
.row:
  push di
  mov_r si, di
  add si, byte +0x2
  mov dx, [es:di]
  mov cx, (TANDY_PITCH/2-1)
  rep movsw
  mov [es:di], dx
  pop di
  dec bx
  jz .done
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub di, strict word TANDY_WRAP
  jmp short .row
.done:
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_saveTandy:
  arguments .argBank, .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows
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
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argBank]
  mov dx, [bp+.argRows]
.row:
  push si
  mov cx, (CURSOR_PIXELS/2)
  rep movsb
  pop si
  dec dx
  jz .done
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add si, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub si, strict word TANDY_WRAP
  jmp short .row
.done:
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_copyTandy:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff
  cld
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, 0x0
  mov dx, SCREEN_ROWS
.row:
  push dx
  push di
  push si
  mov cx, (TANDY_PITCH/2)
  rep movsw
  pop si
  pop di
  pop dx
  dec dx
  jz .done
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  add si, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub si, strict word TANDY_WRAP
  sub di, strict word TANDY_WRAP
  jmp short .row
.done:
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Odd X splits a pixel pair between bytes. Combine neighboring masks
; and colors while preserving the outside nibble at each edge.
_shiftTandySprite:
  arguments .argBank, .argWidth, .argMaskDistance, .argRows, .argShift, .argDstSeg, \
            .argDstOff, .argSrcSeg, .argSrcOff, .argWriteLeft, .argWriteRight, .argSrcSkip
  push bp
  mov_r bp, sp
  push ds
  push es
  push di
  push si
  push dx
  push cx
  push bx
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov si, [bp+.argDstOff]
  mov di, [bp+.argSrcOff]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argBank]
  mov_r dh, al
.row:
  push dx
  mov cx, [bp+.argWidth]
  mov bx, [es:di]
  cmp word [bp+.argWriteLeft], byte +0x0
  jz .advancePixel
  mov_r ax, bx
  times 4 shr ax, 1
  or al, TANDY_LEFT_PIXEL
  and ah, TANDY_RIGHT_PIXEL
  and al, [si]
  or_r al, ah
  mov [si], al
.advancePixel:
  inc si
  dec cx
.mergeNibbles:
  mov_r ax, bx
  add di, byte +MASKED_PAIR_BYTES
  mov dx, [es:di]
  mov_r bx, dx
  times 4 shl ax, 1
  and ax, strict word BOTH_BYTES(TANDY_LEFT_PIXEL)
  times 4 shr dx, 1
  and dx, strict word BOTH_BYTES(TANDY_RIGHT_PIXEL)
  or_r ax, dx
  and al, [si]
  or_r al, ah
  mov [si], al
  inc si
  loop .mergeNibbles
  cmp word [bp+.argWriteRight], byte +0x0
  jz .finishRow
  mov_r ax, bx
  times 4 shl ax, 1
  or al, TANDY_RIGHT_PIXEL
  and ah, TANDY_LEFT_PIXEL
  and al, [si]
  or_r al, ah
  mov [si], al
.finishRow:
  add di, byte +MASKED_PAIR_BYTES
  add di, [bp+.argSrcSkip]
  sub si, [bp+.argWidth]
  pop dx
  dec dl
  jnz .nextBank
  jmp short .done
  nop
.nextBank:
  inc dh
  and dh, TANDY_BANK_MASK
  jz .wrapBank
  add si, strict word BANK_BYTES
  jmp near .row
.wrapBank:
  sub si, strict word TANDY_WRAP
  jmp near .row
.done:
  pop bx
  pop cx
  pop dx
  pop si
  pop di
  pop es
  pop ds
  pop bp
  retf

_restoreTandy:
  arguments .argBank, .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows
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
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argBank]
  mov dx, [bp+.argRows]
.row:
  push di
  mov cx, (CURSOR_PIXELS/2)
  rep movsb
  pop di
  dec dx
  jz .done
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub di, strict word TANDY_WRAP
  jmp short .row
.done:
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; Each aligned pair holds an AND mask in AL and replacement colors
; in AH. Apply both to the same destination byte.
_blitTandySprite:
  arguments .argBank, .argWidth, .argMaskDistance, .argRows, .argDstSeg, .argDstOff, \
            .argSrcSeg, .argSrcOff, .argSrcSkip
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push bx
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov si, [bp+.argDstOff]
  mov di, [bp+.argSrcOff]
  mov ax, [bp+.argBank]
  mov dx, [bp+.argRows]
  mov_r dh, al
  mov bx, [bp+.argWidth]
.row:
  mov_r cx, bx
.pair:
  mov ax, [es:di]
  and al, [si]
  or_r al, ah
  mov [si], al
  add di, byte +MASKED_PAIR_BYTES
  inc si
  loop .pair
  add di, [bp+.argSrcSkip]
  sub_r si, bx
  dec dl
  jz .done
  inc dh
  and dh, TANDY_BANK_MASK
  jz .wrapBank
  add si, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub si, strict word TANDY_WRAP
  jmp short .row
.done:
  pop bx
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_cursorTandyBlit:
  arguments .argBank, .argWidth, .argMaskDistance, .argRows, .argDstSeg, .argDstOff, \
            .argSrcSeg, .argSrcOff, .argSrcSkip
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push bx
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov si, [bp+.argDstOff]
  mov di, [bp+.argSrcOff]
  mov bx, [bp+.argMaskDistance]
  mov ax, [bp+.argSrcOff]
  add_r ax, bx
  mov_r bx, ax
  mov ax, [bp+.argBank]
  mov cx, [bp+.argRows]
.row:
  push ax
  push si
  push cx
  mov cx, [bp+.argWidth]
.pair:
  mov al, [es:bx+di]
  and al, [si]
  or al, [es:di]
  mov [si], al
  inc si
  inc di
  loop .pair
  pop cx
  pop si
  pop ax
  dec cx
  jz .done
  inc al
  and al, TANDY_BANK_MASK
  jz .wrapBank
  add si, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub si, strict word TANDY_WRAP
  jmp short .row
.done:
  pop bx
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; Expand eight glyph bits to four bytes of nibble masks in the caller
; stack frame. BL in the caller cycles through these four slots.
expandGlyphMask:
  arguments .argBank, .argWidth, .argInk, .argRows, .argShift, .argDstSeg, .argDstOff, \
            .argSrcSeg, .argSrcOff, .argMaskIndex, .argFirstMasks, .argLastMasks
  push ax
  mov bh, [es:di]
  inc di
  xor_r ax, ax
  test bh, 0x80
  jz .bit6
  or al, TANDY_LEFT_PIXEL
.bit6:
  test bh, 0x40
  jz .bit5
  or al, TANDY_RIGHT_PIXEL
.bit5:
  test bh, 0x20
  jz .bit4
  or ah, TANDY_LEFT_PIXEL
.bit4:
  test bh, 0x10
  jz .storeFirstHalf
  or ah, TANDY_RIGHT_PIXEL
.storeFirstHalf:
  mov [bp+.argFirstMasks], ax
  xor_r ax, ax
  test bh, 0x8
  jz .bit2
  or al, TANDY_LEFT_PIXEL
.bit2:
  test bh, 0x4
  jz .bit1
  or al, TANDY_RIGHT_PIXEL
.bit1:
  test bh, 0x2
  jz .bit0
  or ah, TANDY_LEFT_PIXEL
.bit0:
  test bh, 0x1
  jz .storeSecondHalf
  or ah, TANDY_RIGHT_PIXEL
.storeSecondHalf:
  mov [bp+.argLastMasks], ax
  pop ax
  retf

; The first screen nibble selects the odd or even loop. The odd loop
; retains the unused half of the previous mask for the next byte.
_glyphTandy:
  arguments .argBank, .argWidth, .argInk, .argRows, .argShift, .argDstSeg, .argDstOff, \
            .argSrcSeg, .argSrcOff, .argMaskIndex, .argFirstMasks, .argLastMasks
  push bp
  mov_r bp, sp
  push ds
  push es
  push di
  push si
  push dx
  push cx
  push bx
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov si, [bp+.argDstOff]
  mov di, [bp+.argSrcOff]
  mov bx, [bp+.argInk]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argBank]
  mov cx, [bp+.argShift]
  mov bl, [bp+.argMaskIndex]
  test bl, (PAIRS_PER_GROUP-1)
  jnz .firstMask
  call far expandGlyphMask
.firstMask:
  push di
  xor_r bh, bh
  mov_r di, bx
  mov bh, [bp+di+.argFirstMasks]
  pop di
  inc bl
  and bl, (PAIRS_PER_GROUP-1)
  cmp cx, byte +0x1
  jz .oddRow
  jmp near .evenRow
.oddRow:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov_r al, bh
  mov_r dl, al
  not al
  times 4 shr al, 1
  or al, TANDY_LEFT_PIXEL
  and al, [si]
  mov_r ah, dl
  times 4 shr ah, 1
  and ah, [bp+.argInk]
  or_r al, ah
  mov [si], al
  inc si
  dec cx
.oddPair:
  mov_r al, bh
  mov_r dl, al
  not al
  test bl, (PAIRS_PER_GROUP-1)
  jnz .readOddMask
  call far expandGlyphMask
.readOddMask:
  push di
  xor_r bh, bh
  mov_r di, bx
  mov bh, [bp+di+.argFirstMasks]
  pop di
  inc bl
  and bl, (PAIRS_PER_GROUP-1)
  mov_r ah, bh
  mov_r dh, ah
  not ah
  times 4 shl al, 1
  times 4 shl dl, 1
  times 4 shr ah, 1
  times 4 shr dh, 1
  or_r al, ah
  or_r dl, dh
  and al, [si]
  and dl, [bp+.argInk]
  or_r al, dl
  mov [si], al
  inc si
  loop .oddPair
  mov_r al, bh
  mov_r dl, al
  not al
  times 4 shl al, 1
  or al, TANDY_RIGHT_PIXEL
  and al, [si]
  mov_r ah, dl
  times 4 shl ah, 1
  and ah, [bp+.argInk]
  or_r al, ah
  mov [si], al
  test bl, (PAIRS_PER_GROUP-1)
  jnz .readTrailingMask
  call far expandGlyphMask
.readTrailingMask:
  push di
  xor_r bh, bh
  mov_r di, bx
  mov bh, [bp+di+.argFirstMasks]
  pop di
  inc bl
  and bl, (PAIRS_PER_GROUP-1)
  pop dx
  pop si
  pop ax
  dec dx
  jnz .oddNextBank
  jmp short .done
  nop
.oddNextBank:
  inc al
  and al, TANDY_BANK_MASK
  jz .oddWrapBank
  add si, strict word BANK_BYTES
  jmp near .oddRow
.oddWrapBank:
  sub si, strict word TANDY_WRAP
  jmp near .oddRow
.evenRow:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
.evenPair:
  mov_r al, bh
  test bl, (PAIRS_PER_GROUP-1)
  jnz .readEvenMask
  call far expandGlyphMask
.readEvenMask:
  push di
  xor_r bh, bh
  mov_r di, bx
  mov bh, [bp+di+.argFirstMasks]
  pop di
  inc bl
  and bl, (PAIRS_PER_GROUP-1)
  mov_r dl, al
  not al
  and al, [si]
  mov_r ah, dl
  and ah, [bp+.argInk]
  or_r al, ah
  mov [si], al
  inc si
  loop .evenPair
  pop dx
  pop si
  pop ax
  dec dx
  jnz .evenNextBank
  jmp short .done
  nop
.evenNextBank:
  inc al
  and al, TANDY_BANK_MASK
  jz .evenWrapBank
  add si, strict word BANK_BYTES
  jmp short .evenRow
.evenWrapBank:
  sub si, strict word TANDY_WRAP
  jmp short .evenRow
.done:
  pop bx
  pop cx
  pop dx
  pop si
  pop di
  pop es
  pop ds
  pop bp
  retf

; 7777h marks the single-byte case. Otherwise BH and BL describe the
; left and right partial bytes around a run of solid pixel pairs.
_rectTandy:
  arguments .argBank, .argWidth, .argRows, .argEdges, .argInk, .argDstSeg, .argDstOff
  cld
  push bp
  mov_r bp, sp
  push es
  push di
  push dx
  push cx
  push bx
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argRows]
  mov_r dh, al
  mov ax, [bp+.argInk]
  mov_r dl, al
  mov bx, [bp+.argEdges]
  mov ax, [bp+.argBank]
  mov_r ah, al
.row:
  push di
  mov cx, [bp+.argWidth]
  cmp cx, strict word SINGLE_BYTE_RECT
  jnz .leftEdge
  mov_r al, bh
  or_r al, bl
  not al
  and_r al, dl
  push dx
  mov_r dl, al
  mov_r al, bh
  or_r al, bl
  and al, [es:di]
  or_r al, dl
  pop dx
  mov [es:di], al
  jmp short .finishRow
  nop
.leftEdge:
  cmp bh, 0x0
  jz .wholeBytes
  mov_r al, bh
  not al
  and_r al, dl
  push dx
  mov_r dl, al
  mov_r al, bh
  and al, [es:di]
  or_r al, dl
  pop dx
  mov [es:di], al
  inc di
.wholeBytes:
  cmp cx, byte +0x0
  jz .rightEdge
  mov_r al, dl
  rep stosb
.rightEdge:
  cmp bl, 0x0
  jz .finishRow
  mov_r al, bl
  not al
  and_r al, dl
  push dx
  mov_r dl, al
  mov_r al, bl
  and al, [es:di]
  or_r al, dl
  pop dx
  mov [es:di], al
.finishRow:
  pop di
  dec dh
  jnz .nextBank
  jmp short .done
.nextBank:
  inc ah
  and ah, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  jmp short .row
.wrapBank:
  sub di, strict word TANDY_WRAP
  jmp short .row
.done:
  pop bx
  pop cx
  pop dx
  pop di
  pop es
  pop bp
  retf

_stripTandy:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argWidth, .argRows, .argBank
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  push bx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov bx, [bp+.argWidth]
  mov ax, [bp+.argRows]
  mov dx, [bp+.argBank]
  and dx, byte +TANDY_BANK_MASK
  cld
.row:
  mov_r cx, bx
  shr cx, 1
  rep movsw
  sub_r di, bx
  sub_r si, bx
  inc dl
  and dl, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  add si, strict word BANK_BYTES
  dec ax
  jnz .row
  jmp short .done
.wrapBank:
  sub di, strict word TANDY_WRAP
  sub si, strict word TANDY_WRAP
  dec ax
  jnz .row
.done:
  pop bx
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Each plane spans 40 bytes. Gather a bit from each plane per pixel.
packTandyScanline:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff
  cld
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push bx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov ax, [bp+.argSrcOff]
  mov_r si, ax
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov cx, PLANE_PITCH
.planeGroup:
  mov al, [si]
  mov ah, [si+PLANE_PITCH]
  mov dl, [si+2*PLANE_PITCH]
  mov dh, [si+3*PLANE_PITCH]
  inc si
  mov bl, 0x0
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  mov [es:di], bl
  inc di
  mov bl, 0x0
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  mov [es:di], bl
  inc di
  mov bl, 0x0
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  mov [es:di], bl
  inc di
  mov bl, 0x0
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl ah, 1
  adc bl, 0x0
  shl bl, 1
  shl al, 1
  adc bl, 0x0
  mov [es:di], bl
  inc di
  dec cx
  jz .done
  jmp near .planeGroup
.done:
  pop bx
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_stampTandy:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows, .argWidth, .argBank
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov dx, [bp+.argBank]
  mov bx, [bp+.argRows]
.row:
  mov cx, [bp+.argWidth]
  rep movsb
  sub di, [bp+.argWidth]
  inc dl
  and dl, TANDY_BANK_MASK
  jz .wrapBank
  add di, strict word BANK_BYTES
  dec bx
  jnz .row
  jmp short .done
.wrapBank:
  sub di, strict word TANDY_WRAP
  dec bx
  jnz .row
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

; Expand transparency bits into 4-bit preserve masks for the blitter.
_tandyMask:
  arguments .argDstSeg, .argDstOff, .argSrcSeg, .argSrcOff, .argPlaneBytes
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov cx, [bp+.argPlaneBytes]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov si, [bp+.argDstOff]
.planeGroup:
  push cx
  xor_r bx, bx
  mov ax, [bp+.argPlaneBytes]
  mov ch, [es:bx+di]
  add_r bx, ax
  mov cl, [es:bx+di]
  add_r bx, ax
  mov dh, [es:bx+di]
  add_r bx, ax
  mov dl, [es:bx+di]
  add_r bx, ax
  mov ah, [es:bx+di]
  xor ah, 0xff
  inc di
  mov bl, PAIRS_PER_GROUP
.pixelPair:
  xor_r al, al
  test ah, 0x80
  jz .secondMask
  mov al, TANDY_LEFT_PIXEL
.secondMask:
  test ah, 0x40
  jz .storeMask
  or al, TANDY_RIGHT_PIXEL
.storeMask:
  times 2 shl ah, 1
  mov [si], al
  inc si
  xor_r bh, bh
  shl dl, 1
  adc bh, 0x0
  shl bh, 1
  shl dh, 1
  adc bh, 0x0
  shl bh, 1
  shl cl, 1
  adc bh, 0x0
  shl bh, 1
  shl ch, 1
  adc bh, 0x0
  shl bh, 1
  shl dl, 1
  adc bh, 0x0
  shl bh, 1
  shl dh, 1
  adc bh, 0x0
  shl bh, 1
  shl cl, 1
  adc bh, 0x0
  shl bh, 1
  shl ch, 1
  adc bh, 0x0
  mov [si], bh
  inc si
  dec bl
  jnz .pixelPair
  pop cx
  dec cx
  jz .done
  jmp short .planeGroup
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

; Combine the four planes in the input row into packed color pairs.
_tandyRow:
  arguments .argDstSeg, .argDstOff, .argSrcSeg, .argSrcOff, .argPlaneBytes
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov cx, [bp+.argPlaneBytes]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov ax, [bp+.argDstSeg]
  mov ds, ax
  mov si, [bp+.argDstOff]
.planeGroup:
  push cx
  xor_r bx, bx
  mov ax, [bp+.argPlaneBytes]
  mov ch, [es:bx+di]
  add_r bx, ax
  mov cl, [es:bx+di]
  add_r bx, ax
  mov dh, [es:bx+di]
  add_r bx, ax
  mov dl, [es:bx+di]
  inc di
  mov bl, PAIRS_PER_GROUP
.pixel:
  xor_r bh, bh
  shl dl, 1
  adc bh, 0x0
  shl bh, 1
  shl dh, 1
  adc bh, 0x0
  shl bh, 1
  shl cl, 1
  adc bh, 0x0
  shl bh, 1
  shl ch, 1
  adc bh, 0x0
  shl bh, 1
  shl dl, 1
  adc bh, 0x0
  shl bh, 1
  shl dh, 1
  adc bh, 0x0
  shl bh, 1
  shl cl, 1
  adc bh, 0x0
  shl bh, 1
  shl ch, 1
  adc bh, 0x0
  mov [si], bh
  inc si
  dec bl
  jnz .pixel
  pop cx
  dec cx
  jz .done
  jmp short .planeGroup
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
  db 0x00

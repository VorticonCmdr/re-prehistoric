; Original segment covers load image 0CAAAh to 0CFAAh
segment VGA_TEXT public align=1 class=CODE

LINE_UNIT                equ 32
VGA_PAGE_WORDS           equ SCREEN_WIDTH * SCREEN_ROWS / 2
SCROLL_PIXELS            equ 4
SPRITE_OPAQUE            equ 80h
SPRITE_COLOR             equ 7fh

; The first eight routines cover the octants of a line. BX is the error
; accumulator. On borrow, restore it by DX and step along both axes.
; DF selects horizontal direction. One vertical step spans 320 bytes.
; Parameters are entry point, direction flag instruction, vertical step
; instruction and major axis. STOSB alone advances one horizontal pixel.
%macro vgaOctant 4
%1:
  arguments .argCount, .argSlope, .argInk, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov cx, [bp+.argCount]
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov es, [bp+.argDstSeg]
  mov dx, [bp+.argSlope]
  mov al, [bp+.argInk]
  mov_r bx, dx
  %2
.pixel:
  sub bx, byte +LINE_UNIT
  jc .diagonalStep
%ifidni %4, vertical
  mov [es:di], al
  %3 di, strict word SCREEN_WIDTH
%else
  stosb
%endif
  loop .pixel
  jmp short .done
  nop
.diagonalStep:
  add_r bx, dx
  stosb
  %3 di, strict word SCREEN_WIDTH
  loop .pixel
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
%endmacro

vgaOctant vgaLineDownRightShallow, cld, add, horizontal
vgaOctant vgaLineDownRightSteep, cld, add, vertical
vgaOctant vgaLineDownLeftShallow, std, add, horizontal
vgaOctant vgaLineDownLeftSteep, std, add, vertical
vgaOctant vgaLineUpRightShallow, cld, sub, horizontal
vgaOctant vgaLineUpRightSteep, cld, sub, vertical
vgaOctant vgaLineUpLeftShallow, std, sub, horizontal
vgaOctant vgaLineUpLeftSteep, std, sub, vertical

vgaLineRight:
  arguments .argCount, .argInk, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov cx, [bp+.argCount]
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov es, [bp+.argDstSeg]
  mov al, [bp+.argInk]
  cld
  rep stosb
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

vgaLineLeft:
  arguments .argCount, .argInk, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov cx, [bp+.argCount]
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov es, [bp+.argDstSeg]
  mov al, [bp+.argInk]
  std
  rep stosb
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

vgaLineDown:
  arguments .argCount, .argInk, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov cx, [bp+.argCount]
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov es, [bp+.argDstSeg]
  mov al, [bp+.argInk]
.pixel:
  mov [es:di], al
  add di, strict word SCREEN_WIDTH
  loop .pixel
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

vgaLineUp:
  arguments .argCount, .argInk, .argDstSeg, .argDstOff
  push bp
  mov_r bp, sp
  push ds
  push es
  push si
  push di
  push dx
  push cx
  push ax
  mov cx, [bp+.argCount]
  mov ax, [bp+.argDstOff]
  mov_r di, ax
  mov es, [bp+.argDstSeg]
  mov al, [bp+.argInk]
.pixel:
  mov [es:di], al
  sub di, strict word SCREEN_WIDTH
  loop .pixel
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; Rotate each 320-byte row left by four pixels, wrapping the first dword.
_linesVga:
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
.row:
  push di
  mov_r si, di
  add si, byte +SCROLL_PIXELS
  mov ax, [es:di]
  mov dx, [es:di+0x2]
  mov cx, ((SCREEN_WIDTH-SCROLL_PIXELS)/2)
  rep movsw
  mov [es:di], ax
  mov [es:di+0x2], dx
  pop di
  dec bx
  jz .done
  add di, strict word SCREEN_WIDTH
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

_clearVga:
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
  mov cx, VGA_PAGE_WORDS
  rep stosw
  pop cx
  pop di
  pop es
  pop bp
  retf

_savePacked:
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
  mov cx, CURSOR_PIXELS
  rep movsb
  pop si
  add si, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; The high bit marks an opaque source pixel. SI tracks the screen
; while DI walks the cursor data. The clipped version adds a row skip.
_blitVgaSprite:
  arguments .argDstSeg, .argDstOff, .argSrcSeg, .argSrcOff, .argWidth, .argRows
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
  mov ds, ax
  mov si, [bp+.argDstOff]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov cx, [bp+.argWidth]
  mov dx, [bp+.argRows]
.row:
  push si
  push cx
.pixel:
  mov al, [es:di]
  test al, SPRITE_OPAQUE
  jz .transparent
  and al, SPRITE_COLOR
  mov [si], al
.transparent:
  inc si
  inc di
  dec cx
  jnz .pixel
  pop cx
  pop si
  add si, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_clipVga:
  arguments .argDstSeg, .argDstOff, .argSrcSeg, .argSrcOff, .argWidth, .argRows, \
            .argSkipLeft, .argSkipRight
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
  mov ds, ax
  mov si, [bp+.argDstOff]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov cx, [bp+.argWidth]
  mov dx, [bp+.argRows]
.row:
  push si
  push cx
  mov ax, [bp+.argSkipLeft]
  add_r di, ax
.pixel:
  mov al, [es:di]
  test al, SPRITE_OPAQUE
  jz .transparent
  and al, SPRITE_COLOR
  mov [si], al
.transparent:
  inc si
  inc di
  dec cx
  jnz .pixel
  mov ax, [bp+.argSkipRight]
  add_r di, ax
  pop cx
  pop si
  add si, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

; Expand the bitmap from bit 7 down to bit 0. Only set bits write ink.
_glyphVga:
  arguments .argDstSeg, .argDstOff, .argSrcSeg, .argSrcOff, .argWidth, .argRows, .argInk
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
  mov ds, ax
  mov si, [bp+.argDstOff]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov di, [bp+.argSrcOff]
  mov cx, [bp+.argWidth]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argInk]
.row:
  push si
  push cx
.glyphByte:
  mov ah, [es:di]
  test ah, 0x80
  jz .skipBit7
  mov [si], al
.skipBit7:
  inc si
  test ah, 0x40
  jz .skipBit6
  mov [si], al
.skipBit6:
  inc si
  test ah, 0x20
  jz .skipBit5
  mov [si], al
.skipBit5:
  inc si
  test ah, 0x10
  jz .skipBit4
  mov [si], al
.skipBit4:
  inc si
  test ah, 0x8
  jz .skipBit3
  mov [si], al
.skipBit3:
  inc si
  test ah, 0x4
  jz .skipBit2
  mov [si], al
.skipBit2:
  inc si
  test ah, 0x2
  jz .skipBit1
  mov [si], al
.skipBit1:
  inc si
  test ah, 0x1
  jz .skipBit0
  mov [si], al
.skipBit0:
  inc si
  inc di
  dec cx
  jnz .glyphByte
  pop cx
  pop si
  add si, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_copyVga:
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
  mov cx, VGA_PAGE_WORDS
  rep movsw
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_restorePacked:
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
  mov cx, CURSOR_PIXELS
  rep movsb
  pop di
  add di, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop si
  pop es
  pop ds
  pop bp
  retf

_rectVga:
  arguments .argDstSeg, .argDstOff, .argInk, .argWidth, .argRows
  cld
  push bp
  mov_r bp, sp
  push es
  push di
  push dx
  push cx
  push ax
  mov ax, [bp+.argDstSeg]
  mov es, ax
  mov di, [bp+.argDstOff]
  mov ax, [bp+.argInk]
  mov cx, [bp+.argWidth]
  mov dx, [bp+.argRows]
.row:
  push di
  push cx
  rep stosb
  pop cx
  pop di
  add di, strict word SCREEN_WIDTH
  dec dx
  jnz .row
  pop ax
  pop cx
  pop dx
  pop di
  pop es
  pop bp
  retf

; Synchronize to retrace before streaming successive RGB triples.
_writeDac:
  arguments .argFirstColor, .argColorCount, .argSrcSeg, .argSrcOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push cx
  push dx
  mov bx, [bp+.argFirstColor]
  mov cx, [bp+.argColorCount]
  mov ax, [bp+.argSrcSeg]
  mov es, ax
  mov dx, [bp+.argSrcOff]
  mov_r di, dx
  mov dx, VIDEO_STATUS
.waitRetrace:
  in al, dx
  and al, RETRACE_BIT
  jz .waitRetrace
  mov_r ax, cx
  add_r cx, cx
  add_r cx, ax
  mov dx, DAC_WRITE_INDEX
  mov_r al, bl
  out dx, al
  inc dx
.writeRgb:
  mov al, [es:di]
  out dx, al
  inc di
  loop .writeRgb
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

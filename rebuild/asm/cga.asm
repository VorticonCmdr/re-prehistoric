; Original segment covers load image 09B44h to 0AC79h
segment CGA_TEXT public align=1 class=CODE

DOS_NON_DISK             equ 80h
DOS_IGNORE               equ 0
DEVICE_HEADER_WORD       equ 3
BIOS_ROM                 equ 0f000h
BIOS_RESTART             equ 0e05bh
CGA_WRAP                 equ BANK_BYTES - CGA_PITCH
MONO_PITCH               equ 90
MONO_BANK_FLAG           equ 80h
SPEAKER_CLEAR            equ 0fch
SPEAKER_DATA             equ 2
AXIS_TIMEOUT             equ 565h
AXIS_BITS                equ 0fh

diskErrorFlag: db 0
deviceSegment: dw 0
deviceOffset:  dw 0
cgaPalette:    times PALETTE_SIZE db 0

; INT 24h supplies the device header in BP:SI. For disk errors record
; the header and return Ignore so the C disk code can retry.
_criticalError:
  test ah, DOS_NON_DISK
  jz .rememberDevice
  jmp far _diskFailure
.rememberDevice:
  mov byte [cs:diskErrorFlag], 0x1
  mov [cs:deviceSegment], bp
  mov [cs:deviceOffset], si
  mov al, DOS_IGNORE
  iret

_clearDiskError:
  mov al, 0x0
  mov [cs:diskErrorFlag], al
  retf

_diskError:
  mov ax, 0x0
  mov al, [cs:diskErrorFlag]
  retf

diskDeviceAttributes:
  push ds
  push si
  mov ax, [cs:deviceSegment]
  mov ds, ax
  mov si, [cs:deviceOffset]
  mov ax, [si+DEVICE_HEADER_WORD]
  pop si
  pop ds
  retf

; CGA alternates 80-byte rows between two banks spaced 2000h apart.
; The high mode bit selects the monochrome bank path.
_blockCga:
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
  test al, MONO_BANK_FLAG
  jnz .monoBank
  xor al, 0x1
  jz .oddBank
  sub di, strict word CGA_WRAP
  jmp short .countRow
.oddBank:
  add di, strict word BANK_BYTES
  jmp short .countRow
.monoBank:
  cmp al, (MONO_BANK_FLAG+3)
  jz .wrapMono
  add di, strict word BANK_BYTES
  inc al
  jmp short .countRow
.wrapMono:
  sub di, strict word (3*BANK_BYTES-MONO_PITCH)
  and al, MONO_BANK_FLAG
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

_reboot:
  mov ax, BIOS_ROM
  push ax
  mov ax, BIOS_RESTART
  push ax
  retf

; Send one bit at a time to the PC speaker, least significant bit first.
; The busy wait sets the interval between writes to port 61h.
_outputSample:
  arguments .argSrcSeg, .argSrcOff, .argByteCount, .argBitDelay
  cli
  push bp
  mov_r bp, sp
  push ds
  push si
  push dx
  push cx
  mov ax, [bp+.argSrcSeg]
  mov ds, ax
  mov si, [bp+.argSrcOff]
  mov dx, [bp+.argByteCount]
.loadByte:
  mov ah, [si]
  inc si
  jmp short .startBits
.countByte:
  dec dx
  jnz .loadByte
  jmp short .done
.startBits:
  mov cx, BITS_PER_BYTE
.nextBit:
  mov bx, [bp+.argBitDelay]
.delay:
  dec bx
  jnz .delay
  shr ah, 1
  jc .speakerHigh
  jnc .speakerLow
.countBit:
  loop .nextBit
  jmp short .countByte
.speakerHigh:
  nop
  in al, SPEAKER_PORT
  and al, SPEAKER_CLEAR
  or al, SPEAKER_DATA
  out SPEAKER_PORT, al
  jmp short .countBit
.speakerLow:
  in al, SPEAKER_PORT
  and al, SPEAKER_CLEAR
  or al, 0x0
  out SPEAKER_PORT, al
  jmp short .countBit
.done:
  pop cx
  pop dx
  pop si
  pop ds
  pop bp
  sti
  retf

_clearCga:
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
  mov cx, CGA_PAGE_WORDS
  rep stosw
  pop cx
  pop di
  pop es
  pop bp
  retf

_saveCga:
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
  mov cx, (CURSOR_PIXELS/4)
  rep movsb
  pop si
  dec dx
  jz .done
  cmp ax, strict word CGA_PITCH
  jz .oddBank
  sub si, strict word CGA_WRAP
  mov ax, CGA_PITCH
  jmp short .row
.oddBank:
  add si, strict word BANK_BYTES
  mov ax, 0x0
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

_linesCga:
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
  inc si
  mov dl, [es:di]
  mov cx, (CGA_PITCH-1)
  rep movsb
  mov [es:di], dl
  pop di
  dec bx
  jz .done
  cmp ax, strict word 0x0
  jz .oddBank
  sub di, strict word CGA_WRAP
  mov ax, 0x0
  jmp short .row
.oddBank:
  add di, strict word BANK_BYTES
  mov ax, 0x1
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

_copyCga:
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
  mov ax, CGA_PITCH
  mov dx, (SCREEN_ROWS/2)
.row:
  push dx
  mov cx, (2*CGA_PITCH/2)  ; Two scanlines per pass
  rep movsw
  pop dx
  dec dx
  jz .done
  cmp ax, strict word CGA_PITCH
  jz .oddBank
  sub di, strict word BANK_BYTES
  sub si, strict word BANK_BYTES
  mov ax, CGA_PITCH
  jmp short .row
.oddBank:
  add si, strict word (BANK_BYTES-2*CGA_PITCH)
  add di, strict word (BANK_BYTES-2*CGA_PITCH)
  mov ax, 0x0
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

; Select one of three unaligned X positions. Merge adjacent packed
; bytes and preserve the background with the shifted mask.
_shiftCgaSprite:
  arguments .argBank, .argWidth, .argMaskDistance, .argRows, .argShift, .argDstSeg, \
            .argDstOff, .argSrcSeg, .argSrcOff, .argWriteLeft, .argWriteRight, .argSrcSkip
  cld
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
  mov bx, [bp+.argMaskDistance]
  mov dx, [bp+.argRows]
  mov ax, [bp+.argBank]
  mov cx, [bp+.argShift]
  cmp cx, byte +0x1
  jnz .testShift2
  jmp near .row1
.testShift2:
  cmp cx, byte +0x2
  jnz .row3
  jmp near .row2
.row3:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov bx, [es:di]
  cmp word [bp+.argWriteLeft], byte +0x0
  jz .advance3
  mov_r ax, bx
  times 6 shr ax, 1
  or al, CGA_LEFT_THREE
  and ah, CGA_LAST
  and al, [si]
  or_r al, ah
  mov [si], al
.advance3:
  inc si
  dec cx
.merge3:
  mov_r ax, bx
  add di, byte +MASKED_PAIR_BYTES
  mov dx, [es:di]
  mov_r bx, dx
  times 2 shl ax, 1
  and ax, strict word BOTH_BYTES(CGA_LEFT_THREE)
  times 6 shr dx, 1
  and dx, strict word BOTH_BYTES(CGA_LAST)
  or_r ax, dx
  and al, [si]
  or_r al, ah
  mov [si], al
  inc si
  loop .merge3
  cmp word [bp+.argWriteRight], byte +0x0
  jz .finishRow3
  mov_r ax, bx
  times 2 shl ax, 1
  or al, CGA_LAST
  and ah, CGA_LEFT_THREE
  and al, [si]
  or_r al, ah
  mov [si], al
.finishRow3:
  add di, byte +MASKED_PAIR_BYTES
  add di, [bp+.argSrcSkip]
  pop dx
  pop si
  pop ax
  dec dx
  jnz .selectBank3
  jmp near .done
.selectBank3:
  xor al, 0x1
  jz .oddBank3
  sub si, strict word CGA_WRAP
  jmp near .row3
.oddBank3:
  add si, strict word BANK_BYTES
  jmp near .row3
.row2:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov bx, [es:di]
  cmp word [bp+.argWriteLeft], byte +0x0
  jz .advance2
  mov_r ax, bx
  times 4 shr ax, 1
  or al, CGA_LEFT_PAIR
  and ah, CGA_RIGHT_PAIR
  and al, [si]
  or_r al, ah
  mov [si], al
.advance2:
  inc si
  dec cx
.merge2:
  mov_r ax, bx
  add di, byte +MASKED_PAIR_BYTES
  mov dx, [es:di]
  mov_r bx, dx
  times 4 shl ax, 1
  and ax, strict word BOTH_BYTES(CGA_LEFT_PAIR)
  times 4 shr dx, 1
  and dx, strict word BOTH_BYTES(CGA_RIGHT_PAIR)
  or_r ax, dx
  and al, [si]
  or_r al, ah
  mov [si], al
  inc si
  loop .merge2
  cmp word [bp+.argWriteRight], byte +0x0
  jz .finishRow2
  mov_r ax, bx
  times 4 shl ax, 1
  or al, CGA_RIGHT_PAIR
  and ah, CGA_LEFT_PAIR
  and al, [si]
  or_r al, ah
  mov [si], al
.finishRow2:
  add di, byte +MASKED_PAIR_BYTES
  add di, [bp+.argSrcSkip]
  pop dx
  pop si
  pop ax
  dec dx
  jnz .selectBank2
  jmp near .done
.selectBank2:
  xor al, 0x1
  jz .oddBank2
  sub si, strict word CGA_WRAP
  jmp near .row2
.oddBank2:
  add si, strict word BANK_BYTES
  jmp near .row2
.row1:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov bx, [es:di]
  cmp word [bp+.argWriteLeft], byte +0x0
  jz .advance1
  mov_r ax, bx
  times 2 shr ax, 1
  or al, CGA_FIRST
  and ah, CGA_RIGHT_THREE
  and al, [si]
  or_r al, ah
  mov [si], al
.advance1:
  inc si
  dec cx
.merge1:
  mov_r ax, bx
  add di, byte +MASKED_PAIR_BYTES
  mov dx, [es:di]
  mov_r bx, dx
  times 6 shl ax, 1
  and ax, strict word BOTH_BYTES(CGA_FIRST)
  times 2 shr dx, 1
  and dx, strict word BOTH_BYTES(CGA_RIGHT_THREE)
  or_r ax, dx
  and al, [si]
  or_r al, ah
  mov [si], al
  inc si
  loop .merge1
  cmp word [bp+.argWriteRight], byte +0x0
  jz .finishRow1
  mov_r ax, bx
  times 6 shl ax, 1
  or al, CGA_RIGHT_THREE
  and ah, CGA_FIRST
  and al, [si]
  or_r al, ah
  mov [si], al
.finishRow1:
  add di, byte +MASKED_PAIR_BYTES
  add di, [bp+.argSrcSkip]
  pop dx
  pop si
  pop ax
  dec dx
  jnz .selectBank1
  jmp short .done
  nop
.selectBank1:
  xor al, 0x1
  jz .oddBank1
  sub si, strict word CGA_WRAP
  jmp near .row1
.oddBank1:
  add si, strict word BANK_BYTES
  jmp near .row1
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

; Duplicate the second 8 KiB page bank in the third for Hercules scanout.
_duplicateMonoBank:
  arguments .argPageOff, .argPageSeg
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  cld
  mov ax, [bp+.argPageSeg]
  mov es, ax
  mov ds, ax
  mov ax, [bp+.argPageOff]
  add ax, strict word BANK_BYTES
  mov_r si, ax
  add ax, strict word BANK_BYTES
  mov_r di, ax
  mov cx, (BANK_BYTES/2)
  rep movsw
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_restoreCga:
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
  mov cx, (CURSOR_PIXELS/4)
  rep movsb
  pop di
  dec dx
  jz .done
  xor al, 0x1
  jz .oddBank
  sub di, strict word CGA_WRAP
  jmp short .row
.oddBank:
  add di, strict word BANK_BYTES
  jmp short .row
  cmp al, MONO_BANK_FLAG
  jz .firstMonoBank
  cmp al, (MONO_BANK_FLAG+2)
  jz .wrapMono
  sub si, byte +(CURSOR_PIXELS/4)
  add di, strict word BANK_BYTES
  inc al
  jmp short .row
.firstMonoBank:
  add di, strict word BANK_BYTES
  inc al
  inc dx
  jmp short .row
.wrapMono:
  sub di, strict word (2*BANK_BYTES-CGA_PITCH)
  and al, MONO_BANK_FLAG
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

_blitCgaSprite:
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
.pixelGroup:
  mov ax, [es:di]
  and al, [si]
  or_r al, ah
  mov [si], al
  add di, byte +MASKED_PAIR_BYTES
  inc si
  loop .pixelGroup
  add di, [bp+.argSrcSkip]
  sub_r si, bx
  dec dl
  jz .done
  xor dh, 0x1
  jz .oddBank
  sub si, strict word CGA_WRAP
  jmp short .row
.oddBank:
  add si, strict word BANK_BYTES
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

; Each screen byte holds four pixels. Choose the alignment once,
; then shift mask and ink together for every row of the glyph.
; BL supplies ink. The transparent entry reads the screen for the
; background, while the opaque entry takes a second color from BH.
%macro mergeCgaPaper 1
%ifidni %1, opaque
  and_r al, bh
%else
  and al, [si]
%endif
%endmacro

%macro cgaGlyph 2
%1:
  arguments .argBank, .argWidth, .argInk, .argRows, .argShift, .argDstSeg, .argDstOff, \
            .argSrcSeg, .argSrcOff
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
  cmp cx, byte +0x1
  jnz .testShift2
  jmp near .row1
.testShift2:
  cmp cx, byte +0x2
  jnz .testAligned
  jmp near .row2
.testAligned:
  cmp cx, byte +0x0
  jnz .row3
  jmp near .alignedRow
.row3:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov al, [es:di]
  mov_r dl, al
  not al
  times 6 shr al, 1
  or al, CGA_LEFT_THREE
  mergeCgaPaper %2
  mov_r ah, dl
  times 6 shr ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc si
  dec cx
.merge3:
  mov al, [es:di]
  mov_r dl, al
  not al
  inc di
  mov ah, [es:di]
  mov_r dh, ah
  not ah
  times 2 shl al, 1
  times 2 shl dl, 1
  times 6 shr ah, 1
  times 6 shr dh, 1
  or_r al, ah
  or_r dl, dh
  mergeCgaPaper %2
  and_r dl, bl
  or_r al, dl
  mov [si], al
  inc si
  loop .merge3
  mov al, [es:di]
  mov_r dl, al
  not al
  times 2 shl al, 1
  or al, CGA_LAST
  mergeCgaPaper %2
  mov_r ah, dl
  times 2 shl ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc di
  pop dx
  pop si
  pop ax
  dec dx
  jnz .bank3
  jmp near .done
.bank3:
  cmp ax, strict word CGA_PITCH
  jz .oddBank3
  sub si, strict word CGA_WRAP
  mov ax, CGA_PITCH
  jmp near .row3
.oddBank3:
  add si, strict word BANK_BYTES
  mov ax, 0x0
  jmp near .row3
.row2:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov al, [es:di]
  mov_r dl, al
  not al
  times 4 shr al, 1
  or al, CGA_LEFT_PAIR
  mergeCgaPaper %2
  mov_r ah, dl
  times 4 shr ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc si
  dec cx
.merge2:
  mov al, [es:di]
  mov_r dl, al
  not al
  inc di
  mov ah, [es:di]
  mov_r dh, ah
  not ah
  times 4 shl al, 1
  times 4 shl dl, 1
  times 4 shr ah, 1
  times 4 shr dh, 1
  or_r al, ah
  or_r dl, dh
  mergeCgaPaper %2
  and_r dl, bl
  or_r al, dl
  mov [si], al
  inc si
  loop .merge2
  mov al, [es:di]
  mov_r dl, al
  not al
  times 4 shl al, 1
  or al, CGA_RIGHT_PAIR
  mergeCgaPaper %2
  mov_r ah, dl
  times 4 shl ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc di
  pop dx
  pop si
  pop ax
  dec dx
  jnz .bank2
  jmp near .done
.bank2:
  cmp ax, strict word CGA_PITCH
  jz .oddBank2
  sub si, strict word CGA_WRAP
  mov ax, CGA_PITCH
  jmp near .row2
.oddBank2:
  add si, strict word BANK_BYTES
  mov ax, 0x0
  jmp near .row2
.row1:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
  mov al, [es:di]
  mov_r dl, al
  not al
  times 2 shr al, 1
  or al, CGA_FIRST
  mergeCgaPaper %2
  mov_r ah, dl
  times 2 shr ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc si
  dec cx
.merge1:
  mov al, [es:di]
  mov_r dl, al
  not al
  inc di
  mov ah, [es:di]
  mov_r dh, ah
  not ah
  times 6 shl al, 1
  times 6 shl dl, 1
  times 2 shr ah, 1
  times 2 shr dh, 1
  or_r al, ah
  or_r dl, dh
  mergeCgaPaper %2
  and_r dl, bl
  or_r al, dl
  mov [si], al
  inc si
  loop .merge1
  mov al, [es:di]
  mov_r dl, al
  not al
  times 6 shl al, 1
  or al, CGA_RIGHT_THREE
  mergeCgaPaper %2
  mov_r ah, dl
  times 6 shl ah, 1
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc di
  pop dx
  pop si
  pop ax
  dec dx
  jnz .bank1
  jmp short .done
  nop
.bank1:
  cmp ax, strict word CGA_PITCH
  jz .oddBank1
  sub si, strict word CGA_WRAP
  mov ax, CGA_PITCH
  jmp near .row1
.oddBank1:
  add si, strict word BANK_BYTES
  mov ax, 0x0
  jmp near .row1
.alignedRow:
  push ax
  push si
  push dx
  mov cx, [bp+.argWidth]
.alignedByte:
  mov al, [es:di]
  inc di
  mov_r dl, al
  not al
  mergeCgaPaper %2
  mov_r ah, dl
  and_r ah, bl
  or_r al, ah
  mov [si], al
  inc si
  loop .alignedByte
  pop dx
  pop si
  pop ax
  dec dx
  jnz .alignedBank
  jmp short .done
  nop
.alignedBank:
  cmp ax, strict word CGA_PITCH
  jz .alignedOddBank
  sub si, strict word CGA_WRAP
  mov ax, CGA_PITCH
  jmp short .alignedRow
.alignedOddBank:
  add si, strict word BANK_BYTES
  mov ax, 0x0
  jmp short .alignedRow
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
%endmacro

cgaGlyph _glyphCga, transparent
cgaGlyph drawOpaqueCgaGlyph, opaque

; Use the supplied edge masks to preserve pixels outside the rectangle.
; The 7777h width sentinel selects a single masked byte.
_rectCga:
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
  cmp ah, CGA_PITCH
  jz .oddBank
  sub di, strict word CGA_WRAP
  mov ah, CGA_PITCH
  jmp short .row
.oddBank:
  add di, strict word BANK_BYTES
  mov ah, 0x0
  jmp short .row
.done:
  pop bx
  pop cx
  pop dx
  pop di
  pop es
  pop bp
  retf

; Count down while the requested axis is high, then drain all axes.
measureGamePort:
  arguments .argAxisMask
  push bp
  mov_r bp, sp
  push bx
  push cx
  push dx
  mov bx, [bp+.argAxisMask]
  mov cx, AXIS_TIMEOUT
  mov dx, GAME_PORT
  mov al, 0x0
  out dx, al
  jmp short .waitAxis
.waitAxis:
  in al, dx
  test bl, al
  loopne .waitAxis
  push cx
  mov cx, AXIS_TIMEOUT
.drainTimers:
  in al, dx
  test al, AXIS_BITS
  loopne .drainTimers
  pop ax
  pop dx
  pop cx
  pop bx
  pop bp
  retf

packCgaScanline:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRemapTable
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
  add bp, byte +.argRemapTable
.planeGroup:
  push cx
  mov al, [si]
  mov ah, [si+PLANE_PITCH]
  mov dl, [si+2*PLANE_PITCH]
  mov dh, [si+3*PLANE_PITCH]
  inc si
  xor_r bx, bx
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
  add_r bx, bp
  mov cl, [ss:bx]
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  mov [es:di], cl
  inc di
  xor_r bx, bx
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
  add_r bx, bp
  mov cl, [ss:bx]
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  times 2 shl cl, 1
  xor_r bx, bx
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
  add_r bx, bp
  mov ch, [ss:bx]
  or_r cl, ch
  mov [es:di], cl
  inc di
  pop cx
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

copyCgaRows:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argRows, .argBank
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
  mov ax, [bp+.argRows]
  mov dx, [bp+.argBank]
  and dx, byte +0x1
  cld
.row:
  mov cx, (CGA_PITCH/2)
  rep movsw
  cmp dl, 0x1
  jz .evenBank
  mov dl, 0x1
  add si, strict word CGA_WRAP
  add di, strict word CGA_WRAP
  dec ax
  jnz .row
  jmp short .done
.evenBank:
  mov dl, 0x0
  sub si, strict word BANK_BYTES
  sub di, strict word BANK_BYTES
  dec ax
  jnz .row
.done:
  pop dx
  pop cx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_stripCga:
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
  and dx, byte +0x1
  cld
.row:
  mov_r cx, bx
  shr cx, 1
  rep movsw
  sub_r di, bx
  sub_r si, bx
  cmp dl, 0x1
  jz .evenBank
  mov dl, 0x1
  add si, strict word BANK_BYTES
  add di, strict word BANK_BYTES
  dec ax
  jnz .row
  jmp short .done
.evenBank:
  mov dl, 0x0
  sub si, strict word CGA_WRAP
  sub di, strict word CGA_WRAP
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

_stripMono:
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
  and dx, byte +0x1
  cld
.row:
  mov_r cx, bx
  shr cx, 1
  rep movsw
  sub_r di, bx
  sub_r si, bx
  cmp dl, 0x1
  jz .alternateBank
  mov dl, 0x1
  add si, strict word BANK_BYTES
  add di, strict word BANK_BYTES
  dec ax
  jnz .row
  jmp short .done
.alternateBank:
  mov dl, 0x0
  mov_r cx, bx
  shr cx, 1
  add di, strict word BANK_BYTES
  rep movsw
  sub_r di, bx
  sub_r si, bx
  sub di, strict word BANK_BYTES
  sub si, strict word CGA_WRAP
  sub di, strict word CGA_WRAP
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

_stampCga:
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
  xor dl, 0x1
  jz .evenBank
  add di, strict word BANK_BYTES
  dec bx
  jnz .row
  jmp short .done
.evenBank:
  sub di, strict word CGA_WRAP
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

; Keep the 16-entry color map in CS. Image conversion repurposes DS
; and ES for the source planes and destination pixels.
_setRemap:
  arguments .argSrcSeg, .argSrcOff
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
  mov ax, CGA_TEXT
  mov es, ax
  mov di, cgaPalette
  mov cx, PALETTE_SIZE
  rep movsb
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

; Split one byte of transparency into two groups of four 2-bit masks.
_cgaMask:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argPlaneBytes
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
  mov al, 0x0
  test ah, 0x80
  jz .bit6
  or al, CGA_FIRST
.bit6:
  test ah, 0x40
  jz .bit5
  or al, CGA_SECOND
.bit5:
  test ah, 0x20
  jz .bit4
  or al, CGA_THIRD
.bit4:
  test ah, 0x10
  jz .storeLeftMask
  or al, CGA_LAST
.storeLeftMask:
  mov [si], al
  inc si
  push ax
  xor_r bh, bh
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov ah, [word cs:bx+cgaPalette]
  times 6 shl ah, 1
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 4 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 2 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  or ah, [word cs:bx+cgaPalette]
  mov [si], ah
  inc si
  pop ax
  mov al, 0x0
  test ah, 0x8
  jz .bit2
  or al, CGA_FIRST
.bit2:
  test ah, 0x4
  jz .bit1
  or al, CGA_SECOND
.bit1:
  test ah, 0x2
  jz .bit0
  or al, CGA_THIRD
.bit0:
  test ah, 0x1
  jz .storeRightMask
  or al, CGA_LAST
.storeRightMask:
  mov [si], al
  inc si
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov ah, [word cs:bx+cgaPalette]
  times 6 shl ah, 1
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 4 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 2 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  or ah, [word cs:bx+cgaPalette]
  mov [si], ah
  inc si
  pop cx
  dec cx
  jz .done
  jmp near .planeGroup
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

; Gather color bits from four input planes. Use the remap table to
; reduce the 16 source colors to four CGA colors.
_cgaRow:
  arguments .argSrcSeg, .argSrcOff, .argDstSeg, .argDstOff, .argPlaneBytes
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
  xor_r bh, bh
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov ah, [word cs:bx+cgaPalette]
  times 6 shl ah, 1
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 4 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 2 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  or ah, [word cs:bx+cgaPalette]
  mov [si], ah
  inc si
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov ah, [word cs:bx+cgaPalette]
  times 6 shl ah, 1
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 4 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  mov al, [word cs:bx+cgaPalette]
  times 2 shl al, 1
  or_r ah, al
  xor_r bl, bl
  shl dl, 1
  adc bl, 0x0
  shl bl, 1
  shl dh, 1
  adc bl, 0x0
  shl bl, 1
  shl cl, 1
  adc bl, 0x0
  shl bl, 1
  shl ch, 1
  adc bl, 0x0
  or ah, [word cs:bx+cgaPalette]
  mov [si], ah
  inc si
  pop cx
  dec cx
  jz .done
  jmp near .planeGroup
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

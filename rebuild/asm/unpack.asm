; Original segment covers load image 10B0Ch to 110C1h
segment UNPACK_TEXT public align=1 class=CODE

INPUT_CAPACITY           equ 1024
TOKEN_FIRST_BIT          equ 80h
LENGTH_HIGH_BIT          equ 2
MIN_MATCH                equ 2
DOS_READ                 equ 3fh

inputIndex:     dw 0
inputValue:     db 0
inputMask:      db TOKEN_FIRST_BIT
inputHandle:    dw 0
inputBytes:     times INPUT_CAPACITY db 0
bytesLeftLow:   dw 0
bytesLeftHigh:  dw 0
cacheSegment:   dw 0
cacheOffset:    dw 0
initialCount:   dw 0
producedCount:  dw 0
outputLimit:    dw 0
outputEnd:      dw 0

_unpackedByteCount:
  mov ax, [cs:producedCount]
  retf

getInitialCount:
  mov ax, [cs:initialCount]
  retf

_setupUnpacker:
  arguments .argHandle, .argSizeLo, .argSizeHi, .argCacheSeg, .argCacheOff
  push bp
  mov_r bp, sp
  mov ax, [bp+.argHandle]
  mov [cs:inputHandle], ax
  mov ax, [bp+.argSizeLo]
  mov [cs:bytesLeftLow], ax
  mov ax, [bp+.argSizeHi]
  mov [cs:bytesLeftHigh], ax
  mov ax, [bp+.argCacheSeg]
  mov [cs:cacheSegment], ax
  mov ax, [bp+.argCacheOff]
  mov [cs:cacheOffset], ax
  pop bp
  retf

; Read up to 1 KiB with DOS function 3Fh. Byte zero is already loaded
; into the bit reader, so the next byte index starts at one.
_refillInput:
  push bx
  push cx
  push dx
  push ds
  mov ah, DOS_READ
  mov bx, [cs:inputHandle]
  mov cx, INPUT_CAPACITY
  mov dx, UNPACK_TEXT
  mov ds, dx
  mov dx, inputBytes
  int DOS_INT
  mov ax, 0x1
  mov [cs:inputIndex], ax
  mov al, [cs:inputBytes]
  mov [cs:inputValue], al
  mov al, TOKEN_FIRST_BIT
  mov [cs:inputMask], al
  pop ds
  pop dx
  pop cx
  pop bx
  retf

; DH holds the source byte and DL walks from bit 7 to bit 0.
; ZF is set for a zero bit, even when this call refills the buffer.
readTokenBit:
  mov_r al, dh
  and_r al, dl
  shr dl, 1
  jz .advanceByte
  and_r al, al
  ret
.advanceByte:
  mov dl, TOKEN_FIRST_BIT
  mov bx, [cs:inputIndex]
  cmp bx, strict word INPUT_CAPACITY
  jz .refillBuffer
  mov dh, [word cs:bx+inputBytes]
  inc word [cs:inputIndex]
  and_r al, al
  ret
.refillBuffer:
  push ax
  call far _refillInput
  mov dl, TOKEN_FIRST_BIT
  mov dh, [cs:inputValue]
  pop ax
  and_r al, al
  ret

; Accumulate eight bits in CL. The byte can straddle two input blocks.
readTokenByte:
  mov cl, 0x0
  mov ch, TOKEN_FIRST_BIT
.collectBit:
  mov_r al, dh
  and_r al, dl
  shr dl, 1
  jnz .mergeBit
  mov dl, TOKEN_FIRST_BIT
  mov bx, [cs:inputIndex]
  cmp bx, strict word INPUT_CAPACITY
  jnz .advanceByte
  push ax
  call far _refillInput
  mov dl, TOKEN_FIRST_BIT
  mov dh, [cs:inputValue]
  pop ax
  jmp short .mergeBit
.advanceByte:
  mov dh, [word cs:bx+inputBytes]
  inc word [cs:inputIndex]
.mergeBit:
  and_r al, al
  jz .nextBit
  or_r cl, ch
.nextBit:
  shr ch, 1
  jnz .collectBit
  mov_r al, cl
  ret
emitLiteral:
  call readTokenByte
  mov [es:di], al
  inc di
  mov bx, 0x1
  ret

; A zero tag emits one literal. A one tag gives a two-bit length plus
; two, then an eight-bit distance plus one. BX reports bytes produced.
decodeToken:
  call readTokenBit
  jz emitLiteral
  mov cx, 0x0
  push cx
  call readTokenBit
  pop cx
  jz .lowLengthBit
  mov cx, LENGTH_HIGH_BIT
.lowLengthBit:
  push cx
  call readTokenBit
  pop cx
  jz .copyMatch
  inc cx
; Forward MOVSB deliberately allows overlapping matches to repeat.
.copyMatch:
  add cx, byte +MIN_MATCH
  push cx
  call readTokenByte
  mov ah, 0x0
  inc ax
  pop cx
  mov_r si, di
  sub_r si, ax
  push es
  pop ds
  mov_r bx, cx
  cld
  rep movsb
  ret

; Resume with CX:AX bytes left in the member. Stop at a token boundary
; when DI reaches the cache limit. files.c retains 256 history bytes.
_unpackBlock:
  arguments .argPriorCount, .argWriteIndex, .argLimit
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ax, [bp+.argPriorCount]
  mov [cs:initialCount], ax
  mov ax, [bp+.argWriteIndex]
  mov [cs:producedCount], ax
  mov ax, [bp+.argLimit]
  mov [cs:outputLimit], ax
  add ax, [cs:cacheOffset]
  mov [cs:outputEnd], ax
  mov ax, [cs:cacheSegment]
  mov es, ax
  mov di, [cs:cacheOffset]
  mov ax, [bp+.argWriteIndex]
  add_r di, ax
  mov dl, [cs:inputMask]
  mov dh, [cs:inputValue]
  mov ax, [cs:bytesLeftLow]
  mov cx, [cs:bytesLeftHigh]
.nextToken:
  cmp di, [cs:outputEnd]
  jnl .saveProgress
  push ax
  push cx
  call decodeToken
  pop cx
  pop ax
  sub_r ax, bx
  sbb cx, byte +0x0
  jnz .nextToken
  and_r ax, ax
  jnz .nextToken
.saveProgress:
  mov [cs:bytesLeftLow], ax
  mov [cs:bytesLeftHigh], cx
  mov [cs:inputMask], dl
  mov [cs:inputValue], dh
  sub di, [cs:cacheOffset]
  mov [cs:producedCount], di
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

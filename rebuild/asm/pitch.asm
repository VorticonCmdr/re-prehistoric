; Original segment covers load image 1C806h to 1C8D5h
segment PITCH_TEXT public align=1 class=CODE

BEND_CENTER              equ 2000h
BEND_SCALE_SHIFT         equ 5
OPL_BLOCK_SHIFT          equ 2
OPL_ARGUMENT_BYTES       equ 4
MAX_BEND_NOTES           equ 12
FINE_BITS                equ 4
FINE_STEPS               equ 1 << FINE_BITS
LAST_PITCH               equ 96 * FINE_STEPS - 1
FINE_BYTE_MASK           equ 2 * FINE_STEPS - 1
OPL_FREQ_LOW             equ 0a0h
OPL_FREQ_HIGH            equ 0b0h
FREQ_HIGH_MASK           equ 3

; Center the 14-bit wheel at 2000h and scale by the bend range. Each
; semitone has 16 frequency steps. Clamp to 96 notes before indexing.
_writePitch:
  arguments .argChannel, .argNote, .argWheel, .argKeyOn
  push bp
  mov_r bp, sp
  mov ax, [bp+.argWheel]
  sub ax, strict word BEND_CENTER
  jz .addBaseNote
  times BEND_SCALE_SHIFT sar ax, 1
  mov_r cx, ax
  mov bx, [_bendRange wrt DGROUP]
  shl bx, 1
  neg bx
  ; AX supplies one copy. Range one lands after the last two-byte ADD.
  add bx, strict word .addBaseNote + 2
  jmp bx
  nop
  ; The computed jump enters this sequence according to bendRange.
  %rep MAX_BEND_NOTES - 1
    add_r ax, cx
  %endrep
.addBaseNote:
  add ah, [bp+.argNote]
  add ax, strict word (FINE_STEPS/2)
  times FINE_BITS sar ax, 1
  jnl .checkUpperBound
  xor_r ax, ax
  jmp short .lookupPitch
  nop
.checkUpperBound:
  cmp ax, strict word LAST_PITCH
  jl .lookupPitch
  mov ax, LAST_PITCH
.lookupPitch:
  mov_r di, ax
  times FINE_BITS shr di, 1
  mov_r dx, di
  mov bl, [di+noteSemitones wrt DGROUP]
  xor_r bh, bh
  mov_r di, bx
  times (FINE_BITS+1) shl di, 1
  shl ax, 1
  and ax, strict word FINE_BYTE_MASK
  add_r di, ax
  mov ax, [di+fineFrequencies wrt DGROUP]
  mov_r di, dx
  mov bl, [di+noteOctaves wrt DGROUP]
  dec bl
  or_r ax, ax
  jnl .checkLowOctave
  inc bl
.checkLowOctave:
  or_r bl, bl
  jnl .writeFrequency
  inc bl
  sar ax, 1
; A0h gets the low eight F-number bits. B0h combines the high two
; with the octave block and key-on bit.
.writeFrequency:
  push bx
  push ax
  xor_r ah, ah
  push ax
  mov al, OPL_FREQ_LOW
  add al, [bp+.argChannel]
  push ax
  call far _writeOpl
  add sp, byte +OPL_ARGUMENT_BYTES
  pop ax
  pop bx
  mov_r al, ah
  and al, FREQ_HIGH_MASK
  times OPL_BLOCK_SHIFT shl bl, 1
  add_r al, bl
  add al, [bp+.argKeyOn]
  xor_r ah, ah
  push ax
  push ax
  mov ax, OPL_FREQ_HIGH
  add ax, [bp+.argChannel]
  push ax
  call far _writeOpl
  add sp, byte +OPL_ARGUMENT_BYTES
  pop ax
  pop bp
  retf

; Original segment covers load image 1C8D6h to 1CA26h
segment TIMER_TEXT public align=1 class=CODE

PIT_SQUARE_LO_HI         equ 36h
DOS_GET_VECTOR           equ 35h
DOS_SET_VECTOR           equ 25h
TIMER_VECTOR             equ 8
PIC_COMMAND              equ 20h
PIC_END_IRQ              equ 20h

; CS storage survives the interrupt entry with the caller's DS.
pitFullPeriod: dw 0
pitDivisor:    dw 0
pitFraction:   dw 0
oldTimer:      dd 0
gameDS:        dw 0
savedSS:       dw 0
savedSP:       dw 0
countdown:     dw 0
insideTick:    db 0

; AX is the channel 0 divisor. Write the low byte first in square-wave
; mode. A zero word stands for a full 65536-clock interval.
programPit:
  push ax
  mov al, PIT_SQUARE_LO_HI
  out PIT_CONTROL, al
  pop ax
  out PIT_CHANNEL_0, al
  xchg al, ah
  out PIT_CHANNEL_0, al
  xchg al, ah
  retf

setInterruptFlag:
  arguments .argEnabled
  push bp
  mov_r bp, sp
  cmp word [bp+.argEnabled], byte +0x0
  jnz .enable
  cli
  jmp short .done
  nop
.enable:
  sti
.done:
  pop bp
  retf

; CMP sets carry only for divisor zero. Save that extra bit separately
; so a full interval always causes a BIOS tick.
_setPitDivisor:
  arguments .argDivisor
  push bp
  mov_r bp, sp
  mov ax, [bp+.argDivisor]
  pushf
  cli
  mov [cs:pitDivisor], ax
  cmp ax, strict word 0x1
  mov word [cs:pitFullPeriod], 0x0
  adc word [cs:pitFullPeriod], byte +0x0
  call far programPit
  popf
  pop bp
  retf

_installTimer:
  push ax
  push dx
  xor_r ax, ax
  call far programPit
  mov word [cs:pitFullPeriod], 0x1
  mov [cs:pitDivisor], ax
  mov [cs:pitFraction], ax
  mov byte [cs:insideTick], 0x0
  mov ax, ds
  mov [cs:gameDS], ax
  push es
  mov ah, DOS_GET_VECTOR
  mov al, TIMER_VECTOR
  int DOS_INT
  mov [cs:oldTimer], bx
  mov [cs:oldTimer+2], es
  pop es
  push ds
  mov ah, DOS_SET_VECTOR
  mov al, TIMER_VECTOR
  mov dx, timerIsr
  mov bx, cs
  mov ds, bx
  int DOS_INT
  pop ds
  pop dx
  pop ax
  retf

_restoreTimer:
  xor_r ax, ax
  call far programPit
  push ds
  mov ah, DOS_SET_VECTOR
  mov al, TIMER_VECTOR
  lds dx, [cs:oldTimer]
  int DOS_INT
  pop ds
  retf

_setCountdown:
  arguments .argTicks
  push bp
  mov_r bp, sp
  pushf
  cli
  mov ax, [bp+.argTicks]
  mov [cs:countdown], ax
  popf
  pop bp
  retf

timerIsr:
  ; Carry from the fractional counter chains to the previous BIOS handler.
  push ax
  mov ax, [cs:pitDivisor]
  add [cs:pitFraction], ax
  mov ax, [cs:pitFullPeriod]
  adc ax, strict word 0x0
  jnz .chainBios
  mov al, PIC_END_IRQ
  out PIC_COMMAND, al
  jmp short .tickCountdown
  nop
.chainBios:
  pushf
  call far [cs:oldTimer]
.tickCountdown:
  dec word [cs:countdown]
  jnz .returnFromIrq
  cmp byte [cs:insideTick], 0x0
  jnz .returnFromIrq
  push bx
  push cx
  push dx
  push ds
  push es
  push si
  push di
  push bp
  mov [cs:savedSS], ss
  mov [cs:savedSP], sp
  mov ax, [cs:gameDS]
  mov es, ax
  mov ds, ax
  ; Run the C music callback on its private stack in DGROUP.
  mov ss, ax
  mov sp, musicStackTop wrt DGROUP
; The callback returns a delay in AX. Interrupts can advance countdown
; during the call. Catch up on overdue events before restoring SS:SP.
.serviceMusic:
  inc byte [cs:insideTick]
  sti
  call far _musicTick
  cli
  dec byte [cs:insideTick]
  mov bx, [cs:countdown]
  neg bx
  cmp_r bx, ax
  jc .scheduleNext
  mov word [cs:countdown], 0x0
  jmp short .serviceMusic
.scheduleNext:
  add [cs:countdown], ax
  mov bx, [cs:savedSS]
  mov ss, bx
  mov sp, [cs:savedSP]
  sti
  pop bp
  pop di
  pop si
  pop es
  pop ds
  pop dx
  pop cx
  pop bx
.returnFromIrq:
  pop ax
  iret

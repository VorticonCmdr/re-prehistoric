; Original segment covers load image 1C7CAh to 1C805h
segment OPL_TEXT public align=1 class=CODE

OPL_ADDRESS_READS        equ 6
OPL_DATA_READS           equ 35

; The address and data share a register latch. Reads after each OUT
; provide the different address and data settling delays.
_writeOpl:
  arguments .argReg, .argValue
  push bp
  mov_r bp, sp
  mov dx, [_oplPort wrt DGROUP]
  mov ax, [bp+.argReg]
  out dx, al
  times OPL_ADDRESS_READS in al, dx  ; OPL write delay
  inc dx
  mov ax, [bp+.argValue]
  out dx, al
  dec dx
  times OPL_DATA_READS in al, dx  ; OPL write delay
  pop bp
  retf

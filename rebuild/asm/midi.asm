; Original segment covers load image 10AD8h to 10B0Bh
segment MIDI_TEXT public align=1 class=CODE

MPU_BUSY                 equ 40h
MPU_UART                 equ 3fh

; MPU-401 status bit 6 stays high while the host must wait. Command 3Fh
; selects UART mode. Consume the acknowledgement on the data port.
enterMidiUart:
  arguments .argIoPort
  push bp
  mov_r bp, sp
  push dx
  mov dx, [bp+.argIoPort]
  inc dx
.waitCommandReady:
  in al, dx
  and al, MPU_BUSY
  jnz .waitCommandReady
  cli
  mov dx, [bp+.argIoPort]
  inc dx
  mov al, MPU_UART
  out dx, al
  dec dx
  in al, dx
  sti
  pop dx
  pop bp
  retf

_sendMidi:
  arguments .argValue, .argIoPort
  push bp
  mov_r bp, sp
  push dx
  push cx
  mov cx, [bp+.argValue]
  mov dx, [bp+.argIoPort]
  inc dx
.waitDataReady:
  in al, dx
  and al, MPU_BUSY
  jnz .waitDataReady
  mov_r al, cl
  dec dx
  out dx, al
  pop cx
  pop dx
  pop bp
  retf

; Original segment covers load image 107D0h to 108FBh
segment DISPATCH_TEXT public align=1 class=CODE

CT_PORT                  equ 1
CT_IRQ                   equ 2
CT_INIT                  equ 3
CT_SPEAKER               equ 4
CT_STATUS                equ 5
CT_PLAY                  equ 6
CT_STOP                  equ 8
CT_EXIT                  equ 9

; Transfer to the paragraph-aligned driver entry at DS:0000.
; The driver returns directly to the wrapper that called this routine.
callVoiceDriver:
  mov cx, ds
  push cx
  mov cx, 0x0
  push cx
  retf

; All wrappers load DS from the driver image and pass the CT-VOICE
; function number in BX. Keep the saved game DS on the caller stack.
_driverPort:
  arguments .argDriverSeg, .argDriverOff, .argIoPort
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov ax, [bp+.argIoPort]
  mov bx, CT_PORT
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverIrq:
  arguments .argDriverSeg, .argDriverOff, .argIrqNumber
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov ax, [bp+.argIrqNumber]
  mov bx, CT_IRQ
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverInit:
  arguments .argDriverSeg, .argDriverOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov ax, [bp+.argDriverOff]
  mov si, 0x0
  mov ax, 0x0
  mov bx, CT_INIT
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverSpeaker:
  arguments .argDriverSeg, .argDriverOff, .argEnabled
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov ax, [bp+.argDriverOff]
  mov si, 0x0
  mov ax, [bp+.argEnabled]
  mov bx, CT_SPEAKER
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverStatus:
  arguments .argDriverSeg, .argDriverOff, .argStatusSeg, .argStatusOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov es, [bp+.argStatusSeg]
  mov ax, [bp+.argStatusOff]
  mov_r di, ax
  mov si, 0x0
  mov bx, CT_STATUS
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverPlay:
  arguments .argDriverSeg, .argDriverOff, .argVoiceSeg, .argVoiceOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov es, [bp+.argVoiceSeg]
  mov ax, [bp+.argVoiceOff]
  mov_r di, ax
  mov si, 0x0
  mov bx, CT_PLAY
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverStop:
  arguments .argDriverSeg, .argDriverOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov si, 0x0
  mov bx, CT_STOP
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

_driverExit:
  arguments .argDriverSeg, .argDriverOff
  push bp
  mov_r bp, sp
  push es
  push ds
  push di
  push si
  push bx
  push cx
  push dx
  mov ds, [bp+.argDriverSeg]
  mov si, 0x0
  mov bx, CT_EXIT
  call far callVoiceDriver
  pop dx
  pop cx
  pop bx
  pop si
  pop di
  pop ds
  pop es
  pop bp
  retf

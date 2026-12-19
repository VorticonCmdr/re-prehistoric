; Original segment covers load image 0AC7Ah to 0AD54h
segment JOYSTICK_TEXT public align=1 class=CODE

PROBE_TIMEOUT            equ 40000
STICK_ONE_X              equ 1
STICK_ONE_Y              equ 2
STICK_TWO_Y              equ 8
SECOND_STICK             equ 2
BUTTON_SHIFT             equ 4

axisX: dw 0
axisY: dw 0

; Writing to port 201h starts the game port timers. A transition before
; CX expires indicates a connected axis. The second probe uses bit 3.
_pollJoystick:
  push bx
  push cx
  push dx
  mov dx, GAME_PORT
  mov cx, PROBE_TIMEOUT
  mov al, 0x0
  out dx, al
  jmp short .sampleInitial
.sampleInitial:
  mov bx, 0x1
  in al, dx
  and al, STICK_ONE_X
  mov_r ah, al
.waitForEdge:
  in al, dx
  and al, STICK_ONE_X
  cmp_r al, ah
  jnz .returnPresence
  dec cx
  jnz .waitForEdge
  mov bx, 0x0
.returnPresence:
  mov_r ax, bx
  pop dx
  pop cx
  pop bx
  retf

_probeSecondJoystick:
  push bx
  push cx
  push dx
  mov dx, GAME_PORT
  mov cx, PROBE_TIMEOUT
  mov al, 0x0
  out dx, al
  jmp short .sampleInitial
.sampleInitial:
  mov bx, 0x1
  in al, dx
  and al, STICK_TWO_Y
  mov_r ah, al
.waitForEdge:
  in al, dx
  and al, STICK_TWO_Y
  cmp_r al, ah
  jnz .returnPresence
  dec cx
  jnz .waitForEdge
  mov bx, 0x0
.returnPresence:
  mov_r ax, bx
  pop dx
  pop cx
  pop bx
  retf

; BL and BH select the X and Y timer bits. Count how many reads each
; stays high. The C input routine compares these counts to the center.
_readAxes:
  arguments .argStick
  push bp
  mov_r bp, sp
  push bx
  push cx
  push dx
  mov bl, STICK_ONE_X
  mov bh, STICK_ONE_Y
  mov ax, [bp+.argStick]
  cmp al, SECOND_STICK
  jnz .startMeasurement
  add_r bl, bl
  add_r bl, bl
  add_r bh, bh
  add_r bh, bh
.startMeasurement:
  mov cx, 0x0
  mov [cs:axisX], cx
  mov [cs:axisY], cx
  mov_r cl, bl
  or_r cl, bh
  mov dx, GAME_PORT
  mov al, 0x0
  out dx, al
  jmp short .pollAxes
.pollAxes:
  in al, dx
  test bl, al
  jz .testVertical
  inc word [cs:axisX]
.testVertical:
  test bh, al
  jz .checkDischarge
  inc word [cs:axisY]
.checkDischarge:
  test cl, al
  jnz .pollAxes
  pop dx
  pop cx
  pop bx
  pop bp
  retf

_joystickX:
  mov ax, [cs:axisX]
  retf

_joystickY:
  mov ax, [cs:axisY]
  retf

; The button inputs are active low in bits 4 through 7.
_joystickButton:
  arguments .argButton, .argStick
  push bp
  mov_r bp, sp
  push dx
  push cx
  mov ax, [bp+.argButton]
  mov cl, BUTTON_SHIFT
  shl al, cl
  mov_r cl, al
  mov ax, [bp+.argStick]
  cmp al, SECOND_STICK
  jnz .readButtons
  add_r cl, cl
  add_r cl, cl
.readButtons:
  mov dx, GAME_PORT
  in al, dx
  and_r al, cl
  jnz .released
  mov ax, 0x1
  jmp short .done
.released:
  mov ax, 0x0
.done:
  pop cx
  pop dx
  pop bp
  retf

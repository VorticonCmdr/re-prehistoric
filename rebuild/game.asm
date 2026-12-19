bits 16
cpu 8086
%include "encoding.inc"

; Large-model far calls leave saved BP, return IP and return CS before the
; first argument. Each name below describes one word in that stack frame.
; Local EQU symbols give every routine its own argument names at zero cost.
%macro arguments 1-*
  %assign %%offset 6
  %rep %0
    %1 equ %%offset
    %assign %%offset %%offset+2
    %rotate 1
  %endrep
%endmacro

; Device ports shared by the low-level routines.
PIT_CHANNEL_0            equ 040h
PIT_CONTROL              equ 043h
GAME_PORT                equ 201h
SEQ_INDEX                equ 3c4h
DAC_WRITE_INDEX          equ 3c8h
GC_INDEX                 equ 3ceh
CRTC_INDEX               equ 3d4h
VIDEO_STATUS             equ 3dah

DOS_INT                  equ 21h
SPEAKER_PORT             equ 61h

; Packed displays use the same visible area with different row layouts.
SCREEN_WIDTH             equ 320
SCREEN_ROWS              equ 200
CURSOR_PIXELS            equ 16
BANK_BYTES               equ 8192
CGA_PITCH                equ SCREEN_WIDTH / 4
TANDY_PITCH              equ SCREEN_WIDTH / 2
PLANE_PITCH              equ SCREEN_WIDTH / 8
PLANE_BYTES              equ PLANE_PITCH * SCREEN_ROWS
COLOR_PLANES             equ 4
PALETTE_SIZE             equ 16
SINGLE_BYTE_RECT         equ 7777h
RETRACE_BIT              equ 08h

; Each CGA byte holds four pixels, high pair first. Masked sprites
; carry a mask byte and a color byte, so shifts use both halves of AX.
CGA_FIRST                equ 0c0h
CGA_SECOND               equ 030h
CGA_THIRD                equ 00ch
CGA_LAST                 equ 003h
CGA_LEFT_PAIR            equ CGA_FIRST | CGA_SECOND
CGA_RIGHT_PAIR           equ CGA_THIRD | CGA_LAST
CGA_LEFT_THREE           equ CGA_LEFT_PAIR | CGA_THIRD
CGA_RIGHT_THREE          equ CGA_RIGHT_PAIR | CGA_SECOND
CGA_PAGE_WORDS           equ 2 * BANK_BYTES / 2
TANDY_PAGE_WORDS         equ 4 * BANK_BYTES / 2
TANDY_LEFT_PIXEL         equ 0f0h
TANDY_RIGHT_PIXEL        equ 0fh
MASKED_PAIR_BYTES        equ 2
BITS_PER_BYTE            equ 8
%define BOTH_BYTES(mask) ((mask) * 0101h)

global _blockCga
global _blockPlanar
global _blockTandy
global _cgaMask
global _cgaRow
global _clearCga
global _clearDiskError
global _clearPlanes
global _clearTandy
global _clearVga
global _clipVga
global _copyCga
global _copyPlanes
global _copyStrip
global _copyTandy
global _copyVga
global _criticalError
global _blitCgaSprite
global _blitPlanarSprite
global _cursorTandyBlit
global _blitVgaSprite
global _diskError
global _duplicateMonoBank
global _displayStart
global _driverExit
global _driverInit
global _driverIrq
global _driverPlay
global _driverPort
global _driverSpeaker
global _driverStatus
global _driverStop
global _fillPlanes
global _flipPacked
global _flipPlanes
global _flipTandy
global _unpackedByteCount
global _glyphCga
global _glyphPlanar
global _glyphTandy
global _glyphVga
global _initMirrorTables
global _installTimer
global _joystickButton
global _joystickX
global _joystickY
global _linesCga
global _linesPlanar
global _linesTandy
global _linesVga
global _outputSample
global _pollJoystick
global _probeSecondJoystick
global _readAxes
global _reboot
global _rectCga
global _rectTandy
global _rectVga
global _refillInput
global _restoreCga
global _restorePacked
global _restorePlanar
global _restoreTandy
global _restoreTimer
global _saveCga
global _savePacked
global _savePlanar
global _saveTandy
global _sendMidi
global _setCountdown
global _setPitDivisor
global _setRemap
global _setupUnpacker
global _shiftCgaSprite
global _shiftPlanes
global _shiftTandySprite
global _blitTandySprite
global _stampCga
global _stampPlanar
global _stampTandy
global _stripCga
global _stripMono
global _stripTandy
global _tandyMask
global _tandyRow
global _unpackBlock
global _writeDac
global _writeOpl
global _writePitch

extern _diskFailure
extern _musicTick

%include "asm/cga.asm"
%include "asm/joystick.asm"
%include "asm/planar.asm"
%include "asm/tandy.asm"
%include "asm/vga.asm"
%include "asm/dispatch.asm"
segment SPEAKER_TEXT public align=1 class=CODE
  db 0 ; word alignment after the C module
%include "asm/midi.asm"
%include "asm/unpack.asm"
segment CAMPAIGN_TEXT public align=1 class=CODE
  db 0 ; word alignment after the C module
%include "asm/opl.asm"
%include "asm/pitch.asm"
%include "asm/timer.asm"
%include "data.asm"

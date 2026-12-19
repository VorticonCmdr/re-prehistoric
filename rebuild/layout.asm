; Declare segments in link order before C and assembly contribute code.
segment SAMPLES_TEXT public align=1 class=CODE
segment VIDEO_TEXT public align=1 class=CODE
segment DIALOG_TEXT public align=1 class=CODE
segment FILES_TEXT public align=1 class=CODE
segment IRQ_TEXT public align=1 class=CODE
segment CGA_TEXT public align=1 class=CODE
segment JOYSTICK_TEXT public align=1 class=CODE
segment BLIT_TEXT public align=1 class=CODE
segment TANDY_TEXT public align=1 class=CODE
segment VGA_TEXT public align=1 class=CODE
segment SETUP_TEXT public align=1 class=CODE
segment SEQUENCE_TEXT public align=1 class=CODE
segment MUSIC_TEXT public align=1 class=CODE
segment ADLIB_TEXT public align=1 class=CODE
segment DISPATCH_TEXT public align=1 class=CODE
segment VOICE_TEXT public align=1 class=CODE
segment SPEAKER_TEXT public align=1 class=CODE
segment MIDI_TEXT public align=1 class=CODE
segment UNPACK_TEXT public align=1 class=CODE
segment MAIN_TEXT public align=1 class=CODE
segment LEVEL1_TEXT public align=1 class=CODE
segment LEVEL5_TEXT public align=1 class=CODE
segment LEVEL3_TEXT public align=1 class=CODE
segment LEVEL2_TEXT public align=1 class=CODE
segment LEVEL4_TEXT public align=1 class=CODE
segment LEVEL6_TEXT public align=1 class=CODE
segment LEVEL7_TEXT public align=1 class=CODE
segment SPRITES_TEXT public align=1 class=CODE
segment HUD_TEXT public align=1 class=CODE
segment PALETTE_TEXT public align=1 class=CODE
segment WORLD_TEXT public align=1 class=CODE
segment UPDATE_TEXT public align=1 class=CODE
segment CAMPAIGN_TEXT public align=1 class=CODE
segment OPL_TEXT public align=1 class=CODE
segment PITCH_TEXT public align=1 class=CODE
segment TIMER_TEXT public align=1 class=CODE
segment ATEXIT_TEXT public align=1 class=CODE
segment BIOSEQU_TEXT public align=1 class=CODE
segment CHDIR_TEXT public align=1 class=CODE
segment CHMODA_TEXT public align=1 class=CODE
segment CLOSE_TEXT public align=1 class=CODE
segment CLOSEA_TEXT public align=1 class=CODE
segment DELAY_TEXT public align=16 class=CODE
segment EXIT_TEXT public align=1 class=CODE
segment FBRK_TEXT public align=1 class=CODE
segment FCORELFT_TEXT public align=1 class=CODE
segment FFREE_TEXT public align=1 class=CODE

; DGROUP begins with the early tables before the driver signature in files.c.
segment _DATA public align=2 class=DATA
group DGROUP _DATA
%include "local/early.inc"

; These 8086 sources use register-destination encodings (D=1).
; The suffix _r selects the register-destination form.
%define code_al 0
%define size_al 0
%define code_cl 1
%define size_cl 0
%define code_dl 2
%define size_dl 0
%define code_bl 3
%define size_bl 0
%define code_ah 4
%define size_ah 0
%define code_ch 5
%define size_ch 0
%define code_dh 6
%define size_dh 0
%define code_bh 7
%define size_bh 0
%define code_ax 0
%define size_ax 1
%define code_cx 1
%define size_cx 1
%define code_dx 2
%define size_dx 1
%define code_bx 3
%define size_bx 1
%define code_sp 4
%define size_sp 1
%define code_bp 5
%define size_bp 1
%define code_si 6
%define size_si 1
%define code_di 7
%define size_di 1

%macro add_r 2
  db 0x02 + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro or_r 2
  db 0x0a + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro and_r 2
  db 0x22 + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro sub_r 2
  db 0x2a + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro xor_r 2
  db 0x32 + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro cmp_r 2
  db 0x3a + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

%macro mov_r 2
  db 0x8a + size_%+%1, 0xc0 + 8 * code_%+%1 + code_%+%2
%endmacro

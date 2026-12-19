; The C startup object precedes our initialized globals and CL.LIB follows.
segment _DATA public align=2 class=DATA
segment _BSS public align=2 class=BSS
group DGROUP _DATA _BSS
%include "local/data.inc"

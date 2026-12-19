/* Borland int86 exchanges the registers as eight consecutive words. */
struct regs {
  word ax, bx, cx, dx, si, di, carry, flags;
};
extern int int86(int interruptNumber, struct regs *input, struct regs *output);

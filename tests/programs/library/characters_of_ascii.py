# Only on Unix: Windows has no `curses`.
from curses import ascii

for number in [*range(-2, 260)]:
    print(
        number, ascii.isalnum(number), ascii.isalpha(number), ascii.isascii(number), ascii.isblank(number),
        ascii.iscntrl(number), ascii.isdigit(number), ascii.isgraph(number), ascii.islower(number),
        ascii.isprint(number), ascii.ispunct(number), ascii.isspace(number), ascii.isupper(number),
        ascii.isxdigit(number), ascii.isctrl(number), ascii.ismeta(number), ascii.unctrl(number),
        ascii.ascii(number), ascii.ctrl(number), ascii.alt(number),
    )  # fmt: skip
for letter in "aZ5 \t\n[~é":
    print(repr(letter), ascii.isalpha(letter), ascii.isspace(letter), ascii.ismeta(letter), ascii.unctrl(letter))
    print(repr(ascii.ascii(letter)), repr(ascii.ctrl(letter)), repr(ascii.alt(letter)))
print(ascii.controlnames, ascii.ESC, ascii.DEL, ascii.NL, ascii.LF, ascii.TAB)

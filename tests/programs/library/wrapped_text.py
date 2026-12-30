"""Everything in `textwrap`, also for random texts."""

import textwrap
from textwrap import TextWrapper, dedent, fill, indent, shorten, wrap

TEXT = "The quick-brown fox -- a well-known animal --jumped over the lazy dog's back.  It didn't look back! Did it?"
print(fill(TEXT, 30))
print(fill(TEXT, width=24, initial_indent="* ", subsequent_indent="  "))
print(wrap("supercalifragilistic word", 8), wrap("supercalifragilistic word", 8, break_long_words=False))
print(
    wrap("", 10),
    repr(fill("  a\tb  ", 10)),
    wrap(TEXT, 20, max_lines=2),
    wrap(TEXT, 20, max_lines=2, placeholder="..."),
)
print(shorten("Hello   world!", 12), shorten("Hello   world!", 11), shorten("Hello world", width=10, placeholder="..."))
print(dedent("""
    def f():
        return 1

    # done
    """))
print(dedent("\ta\n\t  b\n \t\n"), repr(dedent("  a\n b\nc")))
print(indent("a\n\n  b\nc", "> "), indent("a\n\nb\n", "+", lambda line: True))
wrapper = TextWrapper(width=20)
wrapper.initial_indent = "- "
wrapper.max_lines = 3
print(wrapper.fill(TEXT), wrapper.wrap("one two"))
try:
    wrap("abc", 0)
except ValueError as error:
    print(error)
try:
    textwrap.shorten("abc def", 3)
except ValueError as error:
    print(error)

seed = 12345


def rand(n: int) -> int:
    global seed
    seed = (seed * 1103515245 + 12345) % 2147483648
    return (seed >> 8) % n


LETTERS = "abcXY1__  \t\n----.!?'\",&é()/ \x0b"
for i in range(400):
    text = "".join([LETTERS[rand(len(LETTERS))] for _ in range(rand(60))])
    print(repr(textwrap.wrap(text, rand(15) + 1)))
    print(
        repr(textwrap.dedent(text)),
        repr(textwrap.indent(text, "> ")),
        repr(textwrap.indent(text, "+", lambda line: "a" in line)),
    )
    wrapper = TextWrapper(
        rand(20) + 6,
        "*" * rand(3),
        " " * rand(3),
        rand(2) == 0,
        rand(2) == 0,
        rand(2) == 0,
        rand(2) == 0,
        rand(2) == 0,
        rand(2) == 0,
        rand(9),
        max_lines=rand(4) + 1,
        placeholder=" [..]"[rand(5):],
    )
    print(repr(wrapper.wrap(text)))
    try:
        print(repr(textwrap.shorten(text, rand(20) + 1)), repr(textwrap.fill(text, 10, max_lines=2)))
    except ValueError as error:
        print(error)

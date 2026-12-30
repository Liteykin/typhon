import shlex
import sys
from random import Random

numbers = Random(int(sys.argv[1]))
PIECES = [*"ab1 \t\n'\"\\#;|&<>()=-.,$é_/", "ab", "  ", "x y", "\\\n", "''", '""', "#c\n"]

for _ in range(400):
    text = "".join([numbers.choice(PIECES) for _ in range(numbers.randrange(14))])
    for posix in (True, False):
        for comments in (True, False):
            try:
                print(shlex.split(text, comments, posix))
            except ValueError as error:
                print(repr(text), error)
        for signs in ("", "();<>|&", "a=", "$ "):
            words = shlex.shlex(text, posix=posix, punctuation_chars=signs)
            words.whitespace_split = numbers.random() < 0.5
            try:
                while (word := words.get_token()) != words.eof:
                    print(repr(word), words.lineno, end=" ")
                    if numbers.random() < 0.1:
                        words.push_token("pushed")
                print(words.lineno, len(words.pushback))
            except ValueError as error:
                print(repr(text), error, words.lineno)
    parts = [text, *text.split()]
    print(shlex.join(parts), shlex.split(shlex.join(parts)) == parts)

import shlex
from io import StringIO

texts = [
    "ls -l 'my file' \"a b\"", "a\\ b c\\\\d", '"a\\"b" "c\\d" "e\\\\f"', "'a\\b'", "a'b'c\"d\"", "", "   ", "''", 'a "" b',
    "one # two\nthree", "a#b\nc d", "a;b|c&&d (e)", "x=1 y='2 3'", "é ß naïve", "a\nb\n\nc", "Do\"Not\"Separate",
    "\"Do\"Separate", "a,b.c", "~/x *.py a?b", "a\\\nb", "@host:/path-to_x", "'open", "a\\", '"a\\', "a 'b",
]  # fmt: skip
for text in texts:
    for posix in (True, False):
        for comments in (False, True):
            try:
                print(text.encode(), posix, comments, shlex.split(text, comments, posix))
            except ValueError as error:
                print(text.encode(), posix, comments, error)
        for signs in (False, True):
            words = shlex.shlex(text, posix=posix, punctuation_chars=signs)
            try:
                found = list(words)
                print(found, words.lineno, repr(words.get_token()), repr(words.eof))
            except ValueError as error:
                print(error, words.lineno)

for word in ("", "a", "a b", "a'b", "$HOME", "a@%+=:,./-_9", "~", "é", "a\nb"):
    quoted = shlex.quote(word)
    print(quoted, shlex.split(quoted) == [word])
print(shlex.join(["echo", "it's", "a b", ""]), shlex.join(iter(["a", "b;c"])))

reader = shlex.shlex(StringIO("key = value; other='x y'\nlast"), "settings.ini")
reader.wordchars += "."
reader.whitespace += ";"
reader.push_token("first")
while (token := reader.get_token()) != reader.eof:
    print(token, reader.lineno, reader.error_leader())
print(reader.error_leader("x", 5), reader.infile)
strict = shlex.shlex("a <<b && c-d", posix=True, punctuation_chars="<>")
strict.whitespace_split = True
strict.commenters = ""
print(strict.punctuation_chars, list(strict))

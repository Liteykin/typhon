import configparser
import io
import sys
from random import Random

numbers = Random(int(sys.argv[1]))
LINES = [
    "[a]", "[b]", "[a]", "[DEFAULT]", "[ c ]", "[", "[]", "[a]]x", " [b]", "x = 1", "x=2", "y : %(x)s!", "y = ${x}", "z = ${a:x}", "z=${b:y}-${q:r}",
    "w = %(w)s", "v = 5%", "v = 5%% $$", "u = %(x", "u = $x ${", "t", "=3", " : 4", "X=UP", "s = a ; b # c", "# note", "; note", "   # note", "",
    "   ", "  more", "    even more", "\tmore = 1", " [no]", "é = ü", "r = = : =", "long name = with  spaces  ", "k=${a:b:c}", "q = %(y)s%(y)s",
]


def make(has_empty: bool) -> configparser.RawConfigParser:
    kind = numbers.randrange(5)
    is_strict, has_blanks = numbers.random() < 0.3, numbers.random() < 0.8
    inline = numbers.choice([None, None, ("#", ";"), ("#",)])
    if kind == 0:
        return configparser.RawConfigParser(
            allow_no_value=has_empty, strict=is_strict, empty_lines_in_values=has_blanks, inline_comment_prefixes=inline
        )
    if kind == 1:
        extended = configparser.ExtendedInterpolation()
        return configparser.ConfigParser(allow_no_value=has_empty, strict=is_strict, interpolation=extended, inline_comment_prefixes=inline)
    if kind == 2:
        return configparser.ConfigParser({"x": "0", "Zero": "%%"}, strict=is_strict, default_section="b", allow_no_value=has_empty)
    if kind == 3:
        return configparser.ConfigParser(delimiters=("=",), comment_prefixes=("#", "//"), strict=is_strict, interpolation=None)
    return configparser.ConfigParser(allow_no_value=has_empty, strict=is_strict, empty_lines_in_values=has_blanks)


for _ in range(1200):
    has_empty = numbers.random() < 0.3
    parser = make(has_empty)
    text = "\n".join([numbers.choice(LINES) for _ in range(numbers.randrange(12))])
    if numbers.random() < 0.8:
        text = "[a]\n" + text
    print(repr(text))
    try:
        parser.read_string(text)
    except configparser.Error as error:
        print(type(error).__name__, error)
    print(parser.sections(), parser.defaults())
    for section in parser:
        options = parser.options(section) if section in parser.sections() else list(parser.defaults())
        for option in options:
            # An option without a value has none that is a text.
            if not has_empty:
                try:
                    print(section, option, repr(parser.get(section, option)), repr(parser.get(section, option, raw=True)))
                except configparser.InterpolationError as error:
                    print(type(error).__name__, error)
    out = io.StringIO()
    try:
        parser.write(out, numbers.random() < 0.5)
    except configparser.InvalidWriteError as error:
        print(error)
    print(repr(out.getvalue()))

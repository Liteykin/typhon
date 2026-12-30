"""`re` with random patterns and texts, also with damaged ones."""

import re

state = 4242


def rand(n: int) -> int:
    global state
    state = (state * 1103515245 + 12345) % 2147483648
    return state // 65536 % n


ATOMS = [
    "a", "b", "ab", "c", ".", "\\d", "\\w", "\\s", "[ab]", "[^a]", "[a-c1]", "\\b", "\\B", "^", "$",
    "\\A", "\\Z", "é", "1", " ", "[^\\W1]", "[\\s\\d]", "\\W", "\\S", "\\D", "\n", "€", "[é-ü]",
    "[^é]", "\\.", "[]a]", "[a-]", "\\x61", "\\061", "\\u20ac",
]
REPEATS = ["*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,1}?", "{,2}", "{2,}", "*+", "++", "?+", "{1,2}+"]
GROUPS = ["(", "(?:", "(?=", "(?!", "(?>", "(?i:", "(?P<n>", "(?s:", "(?m:", "(?<=", "(?<!", "(?a:", "(?-i:", "(?x: "]


def make(depth: int) -> str:
    out = ""
    for _ in range(1 + rand(3)):
        kind = rand(12)
        if kind < 6 or depth == 0:
            out += ATOMS[rand(len(ATOMS))]
        elif kind < 10:
            out += GROUPS[rand(len(GROUPS)) if rand(2) else 0] + make(depth - 1) + ")"
        elif kind == 10:
            out += make(depth - 1) + "|" + make(depth - 1)
        else:
            out += ["\\1", "\\2", "(?(1)a|b)", "(?P=n)", "(?(1)b)"][rand(5)]
        if rand(3) == 0:
            out += REPEATS[rand(len(REPEATS))]
    return out


def broken(text: str) -> str:
    at = rand(len(text) + 1)
    if rand(2):
        return text[:at] + text[at + 1:]
    return text[:at] + "()[]{}?*+|\\^$-<>=!:P1,ix#"[rand(25)] + text[at:]


def subject() -> str:
    letters = "aabbc1 \né€A_."
    return "".join([letters[rand(len(letters))] for _ in range(rand(9))])


count = 0
for turn in range(400):
    text = make(2)
    if rand(4) == 0:
        text = broken(text)
    if rand(12) == 0:
        text = "(?" + ["i", "m", "s", "x", "a", "im", "u", "L", "au", "i-", "z"][rand(11)] + ")" + text
    flags = [0, 0, 0, 2, 8, 16, 64, 256, 2 | 256, 32 | 256][rand(10)]
    print(turn, repr(text), flags)
    try:
        pattern = re.compile(text, flags)
    except re.PatternError as error:
        print("   ", error, error.pos, error.lineno, error.colno)
        continue
    except ValueError as error:
        print("   ", error)
        continue
    except OverflowError as error:
        print("   ", error)
        continue
    print("   ", pattern.groups, pattern.groupindex, pattern.flags, pattern)
    count += 1
    for _ in range(3):
        s = subject()
        print("  ", repr(s))
        for m in [
            pattern.search(s), pattern.match(s), pattern.fullmatch(s), pattern.search(s, 2), pattern.search(s, 1, 4)
        ]:
            if m is None:
                print("    -")
            else:
                print(
                    "   ",
                    m,
                    m.lastindex,
                    m.lastgroup,
                    [m.span(g) for g in range(pattern.groups + 1)],
                    [m.group(g) for g in range(pattern.groups + 1)],
                    m.groupdict(),
                )
        print("   ", [m.span() for m in pattern.finditer(s)])
        if pattern.groups < 2:
            print("   ", pattern.findall(s))
        try:
            print("   ", repr(pattern.sub("<\\g<0>>", s)), pattern.subn("-", s, 2))
            if pattern.groups > 0:
                print("   ", repr(pattern.sub("<\\1>", s)))
            else:
                print("   ", pattern.split(s), pattern.split(s, 1))
        except re.PatternError as error:
            print("   ", error)
print(count)

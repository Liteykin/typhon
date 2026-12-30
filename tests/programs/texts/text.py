"""Texts every day: letters, slices, f-strings, `split`, `join` and `find`."""


def greet(name: str, times: int = 1) -> str:
    return ("Hello, " + name + "! ") * times


def letters(text: str) -> int:
    count = 0
    for c in text:
        if c in "aeiou":
            count += 1
    return count


def reverse(text: str) -> str:
    out = ""
    for c in text:
        out = c + out
    return out


def build(n: int) -> str:
    out = ""
    for i in range(n):
        out += str(i)
        out += ","
    return out


s = "héllo wörld"
print(s, len(s), s[0], s[1], s[-1], s[1:4], s[::-1], s[::2])
print(greet("Mark"), greet("you", 3))
print(letters("the quick brown fox"), reverse(s), build(12))
print(s == "héllo wörld", s != "x", s < "z", "a" < "b", "abc" >= "abd", "ör" in s, "x" not in s)
print(s.upper(), s.title(), s.capitalize(), s.swapcase(), "ß".casefold(), "ABC".lower())
print("  a b  ".strip() + "|", "  a b  ".lstrip() + "|", "  a b  ".rstrip() + "|", "xxaxx".strip("x"))
print("a,b,c".split(","), " a  b c ".split(), "a,b,c".split(",", 1), "a,b,c".rsplit(",", 1), "a\nb\r\nc".splitlines())
print("a-b-c".partition("-"), "a-b-c".rpartition("-"), "abc".partition("x"), "abc".rpartition("x"))
print(", ".join(["x", "y", "z"]), "-".join("abc"), "".join(str(i) for i in range(5)), "+".join(("a", "b")))
print("banana".replace("an", "[]"), "banana".replace("a", "o", 2), "abc".replace("", "-"))
print(
    "banana".find("an"),
    "banana".rfind("an"),
    "banana".find("x"),
    "banana".index("n"),
    "banana".count("a"),
    "banana".find("an", 2),
    "banana".count("a", 2, 5),
)
print(
    "banana".startswith("ba"), "banana".endswith("na"), "banana".startswith(("x", "b")), "banana".startswith("nan", 2)
)
print("7".rjust(3) + "|" + "7".ljust(3) + "|" + "7".center(4) + "|" + "7".zfill(4), "-7".zfill(4), "ab".center(7, "*"))
print(
    "abc1".isalnum(),
    "abc".isalpha(),
    "123".isdigit(),
    " \t".isspace(),
    "Abc".istitle(),
    "ABC".isupper(),
    "abc".islower(),
    "a1_".isidentifier(),
)
print(ord("a"), chr(98), ord("é"), chr(8364), hex(255), oct(8), bin(5), hex(-255))
print(
    str(12), str(1.5), str(True), str(None), str([1, 2]), repr("it's"), repr('say "hi"'), ascii("é"), repr("a\nb\x01")
)
print(int("42"), int(" -17 "), int("ff", 16), int("0x1f", 0), int("1_000"), float("2.5"), float("1e3"), float("inf"))
n, x, name = 42, 3.14159, "bob"
print(
    f"{n} {x} {name}", f"{n:5d}|{n:<5}|{n:>5}|{n:^5}|{n:05}", f"{x:.2f} {x:8.3f} {x:e} {x:g}", f"{name!r:>8} {name:_^9}"
)
print(f"{n:x} {n:X} {n:#x} {n:b} {n:o} {n:,} {1234567:,} {1234567.891:,.2f} {n:+d} {-n: d} {0.256:.1%}")
print(f"{n=} {x=:.1f} {name = }", f"{{}} {n:{n // 8}d}", f"{'nested'} {[1, 2]} {(1, 'a')} {None}")
print(["a", "b"], ("x", 1), [s], ["it's"])
words = "the cat sat on the mat".split()
words.sort()
print(
    words,
    sorted(words, reverse=True),
    sorted(words, key=len),
    max(words),
    min(words),
    words.index("mat"),
    "cat" in words,
    words.count("the"),
)
print(max("hello"), min("hello"), sorted("hello"), list("abc"), sum(ord(c) for c in "abc"))
print("a", "b", sep="-", end="!\n")
sep = "+"
print(1, 2, 3, sep=sep, end=sep + "\n")
t = ""
if not t:
    print("empty", bool(t), bool("x"))
for i, c in enumerate("xyz"):
    print(i, c, end=" ")
print()
for a, b in zip("abc", "xyz"):
    print(a + b, end=" ")
print()
for c in reversed("abc"):
    print(c, end="")
print()

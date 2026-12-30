"""Short texts are compared, hashed, cut and read as numbers eight bytes at a time. Whatever is next
to them, after them, or at the edge of such a step must not matter.
"""


def number(text: str) -> str:
    try:
        return str(int(text))
    except ValueError as error:
        return str(error)


# Parts of all sizes, so that separators are everywhere in a block of 64 bytes.
for size in range(0, 20):
    parts = [chr(97 + (i * 7 + size) % 26) * ((i * 5 + size) % 21) for i in range(size * 5 + 1)]
    for separator in [",", "\0", "--", "é", " "]:
        whole = separator.join(parts)
        assert whole.split(separator) == parts, (size, separator)
        assert whole.rsplit(separator) == parts
        assert whole.split(separator, 3) == parts[:3] + [separator.join(parts[3:])] or len(parts) <= 3
    spaced = " \t".join(parts) + "\n" * (size % 3)
    assert spaced.split() == [part for part in parts if part], size
    for end in ["\n", "\r\n", "\r", "\x1c", "\v"]:
        lines = end.join(parts)
        wanted = parts if parts[-1] else parts[:-1]
        assert lines.splitlines() == wanted, (size, end)
        assert "".join(lines.splitlines(keepends=True)) == lines
print("a\n\r\n\rb\r\n".splitlines(), "a\r\nb".splitlines(True), "\r\n".splitlines(), "".splitlines())
print("é,ü,".split(","), " é  ü\u2003x ".split(), "a\x85b\u2028c".splitlines(), ("x" * 63 + "\r\ny").splitlines())
print("a b\x1cc\x1fd\x1be".split(), "".split(), "  ".split(), "".split(","), ",".split(","), "abc".split("abc"))

# Numbers with every count of digits, and with what is right before and after the digits.
for digits in ["1", "90", "123", "9999", "00001", "123456", "9876543", "12345678", "123456789"]:
    print(int(digits), int("-" + digits), int("+" + digits), int(digits * 2), int(f" {digits}\n"))
for text in [
    "", "-", "+", "1/", "1:", ":", "/", "1\0", "\0", "--1", "1-", "1_0", "_1", "1__0", "0x1",
    "12345678a", "٣٤", "1٣", "é", "1 2",
]:
    print(repr(text), number(text))
print(
    int("9223372036854775807"), int("-9223372036854775808"), int("9223372036854775808"), int("7f", 16), int("0b11", 0)
)

# Keys that only differ in their size, or after the first eight bytes.
words = ["", "\0", "\0\0", "a", "a\0", "a\0\0", "abcdefgh", "abcdefgh\0", "abcdefghi", "abcdefghj"]
words += ["abcdefgh" + "x" * n + end for n in range(0, 30, 3) for end in ["y", "z"]]
words += [f"{'ab' * (n % 13)}{n}" for n in range(500)] + ["ä", "a\u0308", "日本", "日本語日本語日本語"]
places = {word: index for index, word in enumerate(words)}
print(len(words), len(places), len(set(words)))
assert [places[word[:1] + word[1:]] for word in words] == list(range(len(words)))
assert [word for word in words if "".join([word, "!"]) in places] == []
for index, word in enumerate(words):
    if index % 3 > 0:
        del places[word]
assert all((word in places) == (index % 3 == 0) for index, word in enumerate(words))
for index, word in enumerate(reversed(words)):
    places[word + ""] = index
assert [places[word] for word in words] == list(range(len(words)))[::-1]
assert sorted(places) == sorted(words) and list(places)[:3] == ["", "a", "abcdefgh"]
print("abc" == "ab" + "c", "abc" == "abd", "abcdefghi"[:8] == "abcdefgh", "a" * 17 == "a" * 16 + "b", "a\0" == "a")
numbers = {n * n % 1009 * 1024: n for n in range(2000)}
print(len(numbers), sum(numbers.values()), [n for n in range(0, 9000, 512) if n in numbers])

# Letters in every place, also those next to `a` and `z`.
letters = "".join([chr(n) for n in range(128)])
print(repr(letters.upper()), repr(letters.lower()))
print(letters.upper().lower() == letters.lower(), "straße é".upper(), "ÉA".lower(), "".upper() == "")
print([len(text) for text in ["é" * n + "x" * (n % 5) + "日" * (n % 3) for n in range(20)]])

# Counting a single letter, at every place around the ends of the 64 bytes looked at together.
row = "".join("x" if i % 3 == 0 or i in (62, 64, 65) else "é" if i % 50 == 49 else "-" for i in range(200))
print([row[:n].count("x") for n in (0, 1, 2, 60, 61, 62, 63, 64, 65, 66, 100, 127, 128, 129, 200)])
print([row.count("x", n, -n) for n in range(1, 100, 9)], row.count("é"), row.count("xé"), row.count(""))
print("".count("x"), "x".count("x"), "aaa".count("a", 1), "aaa".count("aa"), "a\0b\0".count("\0"), "ab".count("a", 5))

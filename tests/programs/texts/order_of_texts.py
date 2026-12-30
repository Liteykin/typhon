"""The order of texts of every length, also with zeros in them and outside of ASCII."""

import sys

ONE = len(sys.argv)
PARTS = ["", "\0", "\0\0", "a", "a\0", "a\0b", "b", "ab", "abcdefg", "abcdefgh", "abcdefgh\0", "abcdefghi", "abcdefgi"]
PARTS += ["abcdefg\0", "abcdefg\0\0", "é", "éa", "ß", "\x7f", "\x80", "🐍", "\uffff", "日本語テキスト", "日本語テキスツ", "日本"]
PARTS += ["abcdefghabcdefgh", "abcdefghabcdefghi", "abcdefghabcdefgi", "abcdefghabcdefg", "Z", "z", " ", "\t"]


def signs(texts: list[str]) -> list[str]:
    rows: list[str] = []
    for a in texts:
        row = ""
        for b in texts:
            row += "<" if a < b else ">" if a > b else "="
            if (a <= b) != (a < b or a == b) or (a >= b) != (not a < b):
                row += "!"
        rows.append(row)
    return rows


def between(text: str, low: str, high: str) -> int:
    return sum(1 for char in text if low <= char <= high)


texts = [part * ONE for part in PARTS]
print("\n".join(signs(texts)))
print([ascii(text) for text in sorted(texts)])
print(ascii(max(texts)), ascii(min(texts, key=lambda text: (text[-1:], text))))
print(sorted([(text, i) for i, text in enumerate(texts)], reverse=True)[:5])
print((texts[4], 1) < (texts[3], 2), [texts[8], "x"] < [texts[13], "a"])
print(between("Some 7 Letters é 0\0", "a", "z"), between("0é9 zß", "0", "é"), between("abc", "ab", "c"))

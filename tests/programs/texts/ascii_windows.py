"""Look up and slice across ASCII runs, multibyte boundaries and text changes."""

import sys


def walk(text: str) -> None:
    total = 0
    for i in range(len(text)):
        c = text[i]
        total += ord(c)
        assert c == text[i] == text[i - len(text)]
        assert text[i:i+1] == c
        assert text[max(i - 5, 0):i + 1].endswith(c)
    print(total, text[-6:], text[::7], text[::-11])
    for i in range(len(text) - 1, -1, -3):
        print(text[i], text[i:i + 4])


for size in [0, 1, 7, 8, 63, 64, 65, 130]:
    block = "a" * (size * len(sys.argv))
    walk(block + "é😺" + block + "ß" + block + "e\u0301")
    walk("中文" * size)
    left = block + "🌳" + block
    right = "Ω" + block + "z" * size
    for i in range(len(left)):
        print(left[i], right[i])
    for k in range(8):
        print(left[-1], left[:3])
        left += "é" + block

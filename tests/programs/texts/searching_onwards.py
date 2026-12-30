"""Searches in a text with letters outside of ASCII go on from where the last one was."""

import sys

for word in ("plain ", "plaïn ", "日本 ", "🙂🙃"):
    text = word * (2_000 // len(sys.argv))
    print(len(text), sum(text.startswith(word[:2], at) for at in range(0, len(text), len(word))))
    at, places = text.find(word[1]), 0
    while at >= 0:
        places += at
        at = text.find(word[1], at + 1)
    print(places, text.rfind(word[0], 0, len(text) - 1), text[-3:], text[len(text) // 2], text[-1])
    print([text[at] for at in (0, 7, len(text) - 2, 3, len(text) - 9, 1)], text.count(word[1], 5, -5))

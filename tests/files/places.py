"""Places in text files, whatever ends their lines."""

import random

TEXTS = [
    "one\r\ntwo\r\nthree\r\n\r\nfour", "a\rb\rc\n\r\n\r\r\nd\r", "é\r\n€uro\r\n😀😀\r\nx\n", "\r\n" * 9000, "x" * 8190 + "\r\nab\r\ncd",
    "x" * 8191 + "\r\nab\r\ncd", "é" * 4096 + "\r\n" + "y\r\n" * 5000, "plain\ntext\n" * 2000,
]


def seen(text: str, newline: str | None, seed: int) -> None:
    rng = random.Random(seed)
    with open("places.txt", "w", newline="") as f:
        f.write(text)
    said: list[str] = []
    with open("places.txt", newline=newline) as f:
        for step in range(40):
            what = rng.randrange(5)
            if what == 0:
                part = f.read(rng.randrange(1, 9))
            elif what == 1:
                part = f.read(rng.randrange(1, 5000))
            else:
                part = f.readline()
            place = f.tell()
            if what == 4:
                f.seek(place)
                said.append(repr(f.read(2)))
                f.seek(place)
            said.append(f"{len(part)}:{place}")
    print(repr(text[:9]), repr(newline), seed, *said)


# In all others, CPython gives a number for a place in the middle of a line end.
for case in [
    0, 1, 3, 4, 5, 6, 8, 9, 10, 11, 12, 14, 15, 16, 17, 18, 20, 21, 22, 24, 25, 26, 27, 28,
    30, 31, 32, 33, 36, 37, 38, 40, 41, 42, 43, 44, 46, 47, 51, 82, 114, 179,
]:
    seen(TEXTS[case // 2 % 8], None if case % 2 == 0 else "", case)

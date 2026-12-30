"""Loops whose test changes what it looks at, with nothing else to do."""

import sys


class Reader:
    def __init__(self, parts: list[str]) -> None:
        self.parts = parts
        self.text = ""
        self.count = 0

    def more(self) -> bool:
        if not self.parts:
            return False
        self.text += self.parts.pop(0)
        return True

    def step(self) -> int:
        self.count += 1
        return self.count

    def read(self, size: int) -> str:
        while len(self.text) < size and self.more():
            pass
        text, self.text = self.text[:size], self.text[size:]
        return text


def grow(items: list[int]) -> bool:
    items.append(len(items))
    return True


n = len(sys.argv)
reader = Reader(["a", "bc", "def"] * n)
print(reader.read(2), reader.read(1), reader.read(5), reader.read(9), repr(reader.text))
while reader.count < 3 * n and reader.step():
    pass
print(reader.count)
while reader.step() < 7 * n:
    pass
print(reader.count)
while reader.step() < 9 * n or reader.count < 12 * n:
    ...
else:
    print("end", reader.count)
items = [n]
while len(items) < 4 and grow(items):
    pass
print(items)
while not (len(items) > 6) and (last := items[-1]) and grow(items):
    pass
print(items, last)
print([reader.count for _ in range(3) if reader.step() and reader.count % 2 == 0])
for _ in range(3):
    pass
while items and items.pop() > 1:
    pass
print(items)
while True:
    if reader.count > 20 * n or not reader.step():
        break
print(reader.count)

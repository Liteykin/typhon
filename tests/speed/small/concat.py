"""A text of two million letters that grows bit by bit."""


def build(count: int) -> str:
    out = ""
    for i in range(count):
        out += "ab"
        if i % 100 == 0:
            out += str(i)
    return out


total = 0
for _ in range(20):
    total += len(build(1_000_000))
print(total)

"""Files that are larger than all buffers."""

import sys


def texts() -> list[str]:
    return [
        "", "a", "é", "€uro", "\n", "\r", "x" * 70000, "ab\r\n" * 20000, "日本\n" * 30000, "😀" * 20000 + "\r\n", "q\r"
    ]


def check(text: str, chunk: int) -> None:
    with open("big.txt", "w", newline="") as f:
        f.write(text)
    with open("big.txt") as f:
        whole = f.read()
    print(len(text), chunk, len(whole), whole == text.replace("\r\n", "\n").replace("\r", "\n"), end=" ")
    with open("big.txt", newline="") as f:
        print(f.read() == text, end=" ")
    parts: list[str] = []
    with open("big.txt") as f:
        part = f.read(chunk)
        while part:
            parts.append(part)
            part = f.read(chunk)
    print("".join(parts) == whole, len(parts), end=" ")
    with open("big.txt") as f:
        lines = f.readlines()
    print("".join(lines) == whole, len(lines), end=" ")
    with open("big.txt", newline="") as f:
        lines = [line for line in f]
    print("".join(lines) == text, len(lines), end=" ")
    with open("big.txt", newline="\r\n") as f:
        lines = [line for line in f]
    print("".join(lines) == text, len(lines))


for text in texts():
    for chunk in [1000, 65536, 99999]:
        check(text, chunk)
with open("big.txt", "w") as f:
    for i in range(50000):
        f.write(str(i))
        f.write("\n")
total = 0
with open("big.txt") as f:
    for line in f:
        total += int(line)
print(total)
with open("big.txt") as f:
    print(sum(int(line) for line in f))
with open("big.txt") as f:
    print(f.read(11).split(), f.tell(), f.readline(), f.tell())
    f.seek(100)
    print(f.readline(), f.readline())
with open("big.txt") as f:
    print(len(f.read().splitlines()))
sys.exit("the end")

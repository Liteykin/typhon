"""Writes a text file and reads it line by line."""


def fill(path: str, count: int) -> None:
    with open(path, "w") as f:
        for i in range(count):
            f.write(f"line {i} has {i * 7 % 1000} points\n")


def total(path: str) -> int:
    points = 0
    with open(path) as f:
        for line in f:
            if line.startswith("line 1"):
                points += len(line)
    return points


path = "target/speed/lines.txt"
fill(path, 1_000_000)
print(total(path), total(path))

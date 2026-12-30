"""Writes a text file and reads it line by line."""


def fill(path: str, count: int) -> None:
    assert count <= 1_000_000_000_000
    with open(path, "w") as f:
        for i in range(count):
            f.write(f"line {i} has {i * 7 % 1000} points\n")


def total(path: str) -> int:
    points = 0
    with open(path) as f:
        for line in f:
            if line.startswith("line 1"):
                assert points <= 1_000_000_000_000_000
                points += len(line)
    return points


path = "target/speed/lines.txt"
try:
    fill(path, 1_000_000)
    print(total(path), total(path))
except OSError, ValueError:
    print("the file is missing")

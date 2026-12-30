"""One name for several variables of different types."""

import os
import tempfile


def split_up(line: str) -> list[int]:
    parts = line.split(",")
    print(parts)
    parts = [int(part) for part in parts]
    return parts


def again(line: str) -> list[str]:
    line: list[str] = line.split(",")
    line.append("end")
    return line


def in_a_loop(lines: list[str]) -> int:
    total = 0
    for line in lines:
        number = line.strip()
        number = len(number)
        total += number
    for line in range(3):
        total += line
    return total


def in_branches(count: int) -> str:
    if count > 2:
        value = count * 2
        text = str(value)
    else:
        value = "few"
        text = value
    value = [text]
    return value[0]


def left_early(words: list[str]) -> str:
    found: str | None = None
    for word in words:
        if word.startswith("b"):
            found = word
            break
    else:
        return "nothing"
    return found or ""


def caught(text: str) -> str:
    try:
        value = int(text)
        value = value * 2
        return str(value)
    except ValueError as error:
        value = str(error)
    finally:
        print("done")
    return value


def swap(a: int, b: str) -> str:
    c, d = a, b
    c, d = d, c
    return c + str(d)


def three() -> tuple[int, str, float]:
    return 1, "b", 2.5


def files() -> None:
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "words")
        with open(path, "w") as file:
            file.write("some words")
        with open(path, "rb") as file:
            data = file.read()
        data = data.decode()
        print(data.upper())


print(split_up("1,2,3"), again("a,b"), in_a_loop(["one", " two "]))
print(in_branches(1), in_branches(5), left_early(["a", "b"]), left_early(["a"]))
print(caught("4"), caught("four"), swap(1, "x"))
_, name, _ = three()
print(name)
for x in range(2):
    print(x)
for x in ["a", "b"]:
    print(x.upper())
x = len(name) + 0.5
print(x)
files()

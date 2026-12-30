import io
from io import TextIOWrapper as Text


class Own(io.TextIOWrapper):
    pass


with open("a.txt", "rb") as file:
    print(file.raw, open("b.txt").newlines)
print(open("a.txt", opener=lambda path, flags: 3).read())

"""A method sets an attribute, but nobody has called it yet."""

import sys


class Reader:
    def __init__(self, text: str) -> None:
        self.text = text

    def open(self) -> None:
        self.at = 0

    def read(self) -> str:
        self.at += 1
        return self.text[self.at - 1]


reader = Reader("ab")
if len(sys.argv) > 5:
    reader.open()
print(reader.text)
print(reader.read())

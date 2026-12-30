"""A method or a class can't stand behind a `;` in the body of a class."""


class Box:
    size = 1; def area(self) -> int:
        return self.size


class Bag:
    size = 1
    ; count = 2

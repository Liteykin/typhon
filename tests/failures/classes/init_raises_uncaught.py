"""Nobody catches it, and the object has only some of its attributes, inside of a list that has only
some of its items.
"""


class Part:
    def __init__(self, n: int, text: str) -> None:
        self.n = n
        if n > 3:
            raise KeyError(f"left {n}")
        self.text = text
        self.more = [text] * n


class Special(Part):
    pass


def make(n: int) -> Part:
    return Special(n, "a" * n) if n % 2 else Part(n, "b" * n)


# So that the memory that comes next was used before.
print(sum(len(make(k % 4).more) for k in range(100)))
used = [str(k) * 3 for k in range(50)]
print(len(used))
used = []
parts = [make(k) for k in range(40)]
print(len(parts))

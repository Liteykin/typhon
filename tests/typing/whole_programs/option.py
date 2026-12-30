"""A value that may be missing, with a `map` that can change what is in it."""


class Option:
    def __init__(self, value):
        self.value = value

    def map(self, f):
        if self.value is None:
            return Option(None)
        return Option(f(self.value))

    def or_else(self, other):
        return other if self.value is None else self.value

    def __repr__(self):
        return "Nothing" if self.value is None else f"Some({self.value!r})"


print(Option(3).map(lambda x: x * 2).map(lambda x: f"<{x}>"))
print(Option(None).map(str).or_else("none"))
print(Option("abc").map(len).or_else(0) + 1)
